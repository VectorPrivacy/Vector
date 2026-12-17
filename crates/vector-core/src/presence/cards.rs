//! Community grant cards. Each member posts one card per Community it shows presence to: its
//! Communities (or Dot) view key inside an event the member signs, sealed under the Community's
//! epoch key and tagged `z = H(epoch_key, member)`, so a viewer fetches the cards for the member
//! rows it shows in one `#z` REQ, and nobody can post a card for someone else.
//!
//! A Community holding someone this account hides from (or blocks) gets a restricted card
//! instead: a separate key, wrapped per member under the conversation key, minus the hidden.
//! Members are spread over up to 256 buckets so each viewer fetches one small event.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nostr_sdk::prelude::*;

use crate::event_ext::FinalizeOnClock;

use super::config::Show;
use super::keys::{self, Audience, ViewKey};
use super::store::{self, Card};
use super::wire::{self, Grant};
use crate::community::v2::community::CommunityV2;

/// A card is re-posted this often, so its 30-day expiry never lapses while the member stays.
const REFRESH_SECS: u64 = 7 * 86_400;
const CARD_TTL_SECS: u64 = 30 * 86_400;
/// After an epoch change, members spread their re-posts over this long.
const EPOCH_JITTER_SECS: u64 = 3_600;
/// A card looked for and not found is looked for again after this long.
const MISS_RETRY_SECS: u64 = 30 * 60;
/// Member lists are re-read this often.
const ROSTER_TTL_MS: u64 = 5 * 60 * 1000;
const RECONCILE_EVERY: Duration = Duration::from_secs(10 * 60);
const MAX_Z_PER_REQ: usize = 200;
/// A restricted card is re-posted for newly joined members at most this often.
const RCARD_REPOST_SECS: u64 = 3_600;
/// Members per bucket a restricted card aims for.
const RCARD_PER_BUCKET: usize = 64;
const RCARD_D: &str = "rcard";

struct Wake;

pub(crate) fn wake() {
    super::waker::<Wake>().notify_one();
}

#[derive(Default)]
struct Rosters(Mutex<HashMap<String, (u64, Arc<HashSet<PublicKey>>)>>);
struct RosterKey;

fn rosters() -> Arc<Rosters> {
    crate::db::current_session().scoped::<RosterKey, _>()
}

fn held() -> Arc<crate::community::v2::realtime::HeldV2> {
    crate::community::v2::realtime::load_held_v2_cached()
}

/// Every held Community, by id.
pub(crate) fn held_ids() -> Vec<String> {
    held().communities().iter().map(|c| c.id().to_hex()).collect()
}

/// A Community's members, or none when they can't be read: nothing is posted there then.
fn roster(c: &CommunityV2) -> Option<Arc<HashSet<PublicKey>>> {
    let id = c.id().to_hex();
    let now = super::now_ms();
    let r = rosters();
    if let Some((at, set)) = r.0.lock().unwrap_or_else(|e| e.into_inner()).get(&id) {
        if now < at + ROSTER_TTL_MS {
            return Some(Arc::clone(set));
        }
    }
    let set: Arc<HashSet<PublicKey>> = match crate::community::v2::service::stored_memberlist(c) {
        Ok(m) => Arc::new(m.into_iter().collect()),
        Err(e) => {
            crate::log_debug!("[Presence] member list of {id} unreadable: {e}");
            return None;
        }
    };
    r.0.lock().unwrap_or_else(|e| e.into_inner()).insert(id, (now, Arc::clone(&set)));
    Some(set)
}

/// Everyone this account's status is kept from: hidden contacts and blocked people.
pub(super) fn excluded(cfg: &super::Config) -> HashSet<PublicKey> {
    let blocks = crate::synced_prefs::load_blocks();
    cfg.hide.iter().chain(blocks.ids.iter()).filter_map(|n| PublicKey::parse(n).ok()).collect()
}

#[derive(Default)]
struct Classes(Mutex<HashMap<String, bool>>);
struct ClassKey;

fn classes() -> Arc<Classes> {
    crate::db::current_session().scoped::<ClassKey, _>()
}

/// Held Communities last found to hold someone excluded, so their slots use the restricted keys.
pub(crate) fn restricted_ids() -> HashSet<String> {
    classes().0.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|(_, r)| **r).map(|(id, _)| id.clone()).collect()
}

/// Whether `c` holds anyone in `excluded`, or none when its members can't be read.
fn is_restricted(c: &CommunityV2, excluded: &HashSet<PublicKey>) -> Option<(Arc<HashSet<PublicKey>>, bool)> {
    let roster = roster(c)?;
    let restricted = roster.iter().any(|m| excluded.contains(m));
    classes().0.lock().unwrap_or_else(|e| e.into_inner()).insert(c.id().to_hex(), restricted);
    Some((roster, restricted))
}

/// Who a restricted card grants, and their fingerprint: a new member means a re-post.
fn granted(roster: &HashSet<PublicKey>, excluded: &HashSet<PublicKey>, me: &PublicKey) -> (Vec<PublicKey>, u64) {
    let mut out: Vec<PublicKey> = roster.iter().filter(|m| *m != me && !excluded.contains(*m)).copied().collect();
    out.sort_unstable();
    let mut h = <sha2::Sha256 as sha2::Digest>::new();
    for m in &out {
        sha2::Digest::update(&mut h, m.to_bytes());
    }
    let d: [u8; 32] = sha2::Digest::finalize(h).into();
    (out, u64::from_be_bytes(d[..8].try_into().unwrap()))
}

/// The bucket count for `n` granted members.
fn buckets_for(n: usize) -> u32 {
    keys::RCARD_BUCKETS.into_iter().find(|b| n <= *b as usize * RCARD_PER_BUCKET).unwrap_or(256)
}

/// The view keys of the cards cached for `npub`, in Communities still held at the same epoch.
pub(super) fn cached_keys(npub: &str) -> Vec<ViewKey> {
    let held = held();
    store::with(|s| {
        held.communities()
            .iter()
            .filter_map(|c| {
                let card = s.cards.get(&store::card_key(&c.id().to_hex(), npub))?;
                (card.epoch == c.root_epoch.0).then(|| card.grant.view()).flatten()
            })
            .collect()
    })
}

/// Fetch the cards of `npubs` in the Communities shared with them, where not cached and fresh:
/// each member's shared card and this viewer's bucket of their restricted card, in one REQ.
pub(super) async fn fetch(npubs: &[String]) {
    let now_s = super::now_secs();
    let held = held();
    let Some(me) = crate::state::my_public_key() else { return };
    // community index → (z tag → (npub, restricted))
    let mut wanted: HashMap<usize, HashMap<String, (String, bool)>> = HashMap::new();
    for npub in npubs {
        let Ok(pk) = PublicKey::parse(npub) else { continue };
        for (i, c) in held.communities().iter().enumerate() {
            if !roster(c).is_some_and(|r| r.contains(&pk)) {
                continue;
            }
            let key = store::card_key(&c.id().to_hex(), npub);
            let skip = store::with(|s| {
                s.cards.get(&key).is_some_and(|card| card.epoch == c.root_epoch.0 && now_s < card.fetched + store::CARD_TTL_SECS)
                    || s.no_card.get(&key).is_some_and(|at| now_s < at + MISS_RETRY_SECS)
            });
            if skip {
                continue;
            }
            let tags = wanted.entry(i).or_default();
            tags.insert(keys::card_tag(&c.community_root, &pk), (npub.clone(), false));
            for b in keys::RCARD_BUCKETS {
                let bucket = keys::rcard_bucket(&c.community_root, &pk, &me, b);
                tags.insert(keys::rcard_tag(&c.community_root, &pk, b, bucket), (npub.clone(), true));
            }
        }
    }
    if wanted.is_empty() {
        return;
    }
    let Some(client) = super::watch_client().await else { return };
    let mut convs: HashMap<String, Option<nostr_sdk::prelude::nip44::v2::ConversationKey>> = HashMap::new();
    for (i, tags) in wanted {
        let c = &held.communities()[i];
        super::ensure_relays(&client, &c.relays, 10).await;
        let cid = c.id().to_hex();
        let ck = keys::card_key(&c.community_root);
        let zs: Vec<String> = tags.keys().cloned().collect();
        let mut found: HashSet<String> = HashSet::new();
        for chunk in zs.chunks(MAX_Z_PER_REQ) {
            let filter = Filter::new().kind(Kind::Custom(wire::KIND)).custom_tags(SingleLetterTag::LOWERCASE_Z, chunk.to_vec());
            let timeout = crate::relay_request_timeout(Duration::from_secs(6));
            let target: Vec<(String, Vec<Filter>)> = c.relays.iter().map(|u| (u.clone(), vec![filter.clone()])).collect();
            let events = match client.fetch_events(target).timeout(timeout).await {
                Ok(e) => e,
                Err(e) => {
                    crate::log_debug!("[Presence] card fetch failed: {e}");
                    continue;
                }
            };
            // The newest card per member wins, shared or restricted: a switch leaves the other behind.
            let mut best: HashMap<String, (u64, Grant)> = HashMap::new();
            for ev in events.iter() {
                let Some(z) = wire::tag_value(ev, "z") else { continue };
                let Some((npub, restricted)) = tags.get(z) else { continue };
                let grant = if *restricted {
                    let conv = convs.entry(npub.clone()).or_insert_with(|| {
                        let pk = PublicKey::parse(npub).ok()?;
                        crate::state::MY_SECRET_KEY.with_keys(|k| keys::conversation_key(k.secret_key(), &pk)).flatten()
                    });
                    let Some(conv) = conv.as_ref() else { continue };
                    open_rcard(ev, &ck, conv, &cid)
                } else {
                    open_card(ev, &ck, npub, &cid)
                };
                let Some(grant) = grant else { continue };
                let at = ev.created_at.as_secs();
                if best.get(npub).is_none_or(|(t, _)| at > *t) {
                    best.insert(npub.clone(), (at, grant));
                }
            }
            store::update(|s| {
                for (npub, (_, grant)) in best {
                    let key = store::card_key(&cid, &npub);
                    s.no_card.remove(&key);
                    s.cards.insert(key, Card { grant, epoch: c.root_epoch.0, fetched: now_s });
                    found.insert(npub);
                }
            });
        }
        store::update(|s| {
            for (npub, _) in tags.values().filter(|(n, _)| !found.contains(n)) {
                s.no_card.insert(store::card_key(&cid, npub), now_s);
            }
        });
    }
}

/// A restricted card's grant for this viewer, under `conv`, its conversation key with the poster.
/// The entry's seal is the proof of who posted it: only the two ends of `conv` can make one.
fn open_rcard(
    ev: &Event,
    ck: &nostr_sdk::prelude::nip44::v2::ConversationKey,
    conv: &nostr_sdk::prelude::nip44::v2::ConversationKey,
    cid: &str,
) -> Option<Grant> {
    if ev.content.len() > 96 * 1024 {
        return None;
    }
    let body = wire::open(ck, &ev.content)?;
    let found = wire::rcard_find(&body, conv, cid)?;
    let aud = if found.dot { Audience::Dot } else { Audience::Communities };
    Grant { aud, gen: found.generation, key: found.key.to_hex(), relays: found.relays }.sanitized()
}

/// A key this device read from a card was retired: read the card again once the new one is up.
pub(super) fn rekeyed(npub: &str) {
    if store::with(|s| s.grants.contains_key(npub)) {
        return;
    }
    let npub = npub.to_string();
    super::spawn(async move {
        crate::rt::time::sleep(super::reseed::COALESCE).await;
        let suffix = format!("/{npub}");
        store::update(|s| {
            s.cards.retain(|k, _| !k.ends_with(&suffix));
            s.no_card.retain(|k, _| !k.ends_with(&suffix));
        });
        super::watch::reresolve(&npub);
    });
}

/// A card's grant, if `member` signed it for Community `cid`.
fn open_card(ev: &Event, ck: &nostr_sdk::prelude::nip44::v2::ConversationKey, member: &str, cid: &str) -> Option<Grant> {
    if ev.content.len() > 8 * 1024 {
        return None;
    }
    let plain = wire::open(ck, &ev.content)?;
    let inner = crate::event_json::event(std::str::from_utf8(&plain).ok()?).ok()?;
    inner.verify().ok()?;
    if inner.pubkey.to_bech32().ok()? != member || wire::tag_value(&inner, "c") != Some(cid) {
        return None;
    }
    let grant = wire::parse_grant(&inner.content)?;
    matches!(grant.aud, Audience::Communities | Audience::Dot).then_some(grant)
}

/// A Community's setting changed: post, swap or withdraw this account's card there.
pub(super) fn on_changed(before: Show, after: Show) {
    // Anyone who held the old card keeps deriving its key, so leaving an audience re-seeds it.
    match before {
        Show::Show if after != Show::Show => {
            super::reseed::request(Audience::Communities);
            super::reseed::request(Audience::Restricted);
        }
        Show::Dot if after != Show::Dot => {
            super::reseed::request(Audience::Dot);
            super::reseed::request(Audience::RestrictedDot);
        }
        _ => {}
    }
    wake();
}

pub(super) fn start() {
    super::spawn(async {
        let wake = super::waker::<Wake>();
        while super::started() && !crate::db::session_stopped() {
            super::settled().await;
            reconcile().await;
            let _ = crate::rt::time::timeout(RECONCILE_EVERY, wake.notified()).await;
            crate::rt::time::sleep(Duration::from_secs(2)).await;
        }
    });
}

/// Post the cards this account owes, and re-seed for Communities it left.
async fn reconcile() {
    let Some(cfg) = super::config::load() else { return };
    let held = held();
    let held_ids: HashSet<String> = held.communities().iter().map(|c| c.id().to_hex()).collect();
    // A Community left (or now hidden) while it held a card: its members could still derive us.
    let gone: Vec<String> = store::with(|s| {
        s.posted.keys().filter(|id| !held_ids.contains(*id) || cfg.show_for(id) == Show::Hide).cloned().collect()
    });
    if !gone.is_empty() {
        store::update(|s| {
            for id in &gone {
                s.posted.remove(id);
                s.posted_r.remove(id);
            }
        });
        for a in [Audience::Communities, Audience::Dot, Audience::Restricted, Audience::RestrictedDot] {
            super::reseed::request(a);
        }
        return;
    }
    let Some(me) = crate::state::my_public_key() else { return };
    let excluded = excluded(&cfg);
    let now_s = super::now_secs();
    for c in held.communities() {
        if crate::db::session_stopped() {
            return;
        }
        let cid = c.id().to_hex();
        let show = cfg.show_for(&cid);
        if show == Show::Hide {
            continue;
        }
        let Some((roster, restricted)) = is_restricted(c, &excluded) else { continue };
        let dot = show == Show::Dot;
        let aud = Audience::for_community(dot, restricted);
        let generation = cfg.gen(aud);
        let (posted, was) = store::with(|s| (s.posted.get(&cid).copied(), s.posted_r.get(&cid).copied()));
        let shared = Audience::for_community(dot, false);
        if shared_card_exposed(restricted, posted, was, cfg.gen(shared)) {
            super::reseed::request(shared);
        }
        let fingerprint = restricted.then(|| granted(&roster, &excluded, &me).1);
        let due = due_in(posted, was, fingerprint, generation, c.root_epoch.0, now_s);
        let Some(delay) = due else { continue };
        if delay > 0 {
            let cid2 = cid.clone();
            super::spawn(async move {
                crate::rt::time::sleep(Duration::from_secs(delay)).await;
                if let Some(c) = held_by_id(&cid2) {
                    post(&c).await;
                }
            });
            continue;
        }
        post(c).await;
    }
}

/// A shared card at the live generation sits in a Community that now holds someone excluded.
fn shared_card_exposed(restricted: bool, posted: Option<(u64, u32, u64)>, was: Option<u64>, shared_gen: u32) -> bool {
    restricted && was.is_none() && posted.is_some_and(|(_, g, _)| g == shared_gen)
}

/// When this Community's card is due, in seconds from now, or none. `fingerprint` is who a
/// restricted card would grant now; none for a shared card.
fn due_in(posted: Option<(u64, u32, u64)>, was: Option<u64>, fingerprint: Option<u64>, generation: u32, epoch: u64, now_s: u64) -> Option<u64> {
    match posted {
        None => Some(0),
        Some(_) if was.is_some() != fingerprint.is_some() => Some(0),
        Some((_, g, _)) if g != generation => Some(0),
        // Every member re-posts after an epoch change: spread them over the hour.
        Some((e, _, _)) if e != epoch => Some(jitter()),
        Some((_, _, at)) if now_s >= at + REFRESH_SECS => Some(0),
        Some((_, _, at)) if was != fingerprint && now_s >= at + RCARD_REPOST_SECS => Some(0),
        _ => None,
    }
}

fn jitter() -> u64 {
    let mut b = [0u8; 8];
    rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut b);
    u64::from_be_bytes(b) % EPOCH_JITTER_SECS
}

fn held_by_id(cid: &str) -> Option<CommunityV2> {
    held().communities().iter().find(|c| c.id().to_hex() == cid).cloned()
}

/// Post this account's card in `c`, deciding shared or restricted from the members now.
async fn post(c: &CommunityV2) {
    let Some(cfg) = super::config::load() else { return };
    let Some(me) = crate::state::my_public_key() else { return };
    let cid = c.id().to_hex();
    let show = cfg.show_for(&cid);
    if show == Show::Hide {
        return;
    }
    let excluded = excluded(&cfg);
    let Some((roster, restricted)) = is_restricted(c, &excluded) else { return };
    let aud = Audience::for_community(show == Show::Dot, restricted);
    let Some(seed) = cfg.seed(aud) else { return };
    let generation = cfg.gen(aud);
    let now_s = super::now_secs();
    let relays = super::home_relays().await;
    let (events, fingerprint) = if restricted {
        let (members, fingerprint) = granted(&roster, &excluded, &me);
        match restricted_events(c, &cid, aud, generation, &seed, &me, &members, &relays, now_s) {
            Some(evs) => (evs, Some(fingerprint)),
            None => return,
        }
    } else {
        match shared_event(c, &cid, aud, generation, &seed, &me, relays, now_s).await {
            Some(ev) => (vec![ev], None),
            None => return,
        }
    };
    let Some(client) = super::pub_client().await else { return };
    super::ensure_relays(&client, &c.relays, 10).await;
    for ev in &events {
        match crate::transport_aware(client.send_event(ev)).to(c.relays.clone()).await {
            Ok(out) if !out.success.is_empty() => {}
            Ok(_) => {
                crate::log_debug!("[Presence] no relay took the card for {cid}");
                return;
            }
            Err(e) => {
                crate::log_debug!("[Presence] card post failed: {e}");
                return;
            }
        }
    }
    store::update(|s| {
        s.posted.insert(cid.clone(), (c.root_epoch.0, generation, now_s));
        match fingerprint {
            Some(f) => s.posted_r.insert(cid, f),
            None => s.posted_r.remove(&cid),
        };
    });
}

/// The shared card: the grant in an event this account signs, sealed under the epoch key.
#[allow(clippy::too_many_arguments)]
async fn shared_event(
    c: &CommunityV2,
    cid: &str,
    aud: Audience,
    generation: u32,
    seed: &keys::Seed,
    me: &PublicKey,
    relays: Vec<String>,
    now_s: u64,
) -> Option<Event> {
    let grant = Grant { aud, gen: generation, key: seed.view().to_hex(), relays };
    let inner = EventBuilder::new(Kind::Custom(wire::KIND), wire::grant_content(&grant)).tag(Tag::custom("c", [cid.to_string()]));
    let inner = crate::sign_builder(inner).await.map_err(|e| crate::log_debug!("[Presence] signing a card failed: {e}")).ok()?;
    let sealed = wire::seal(&keys::card_key(&c.community_root), inner.as_json().as_bytes())
        .map_err(|e| crate::log_warn!("[Presence] sealing a card failed: {e}"))
        .ok()?;
    // A stable key per Community and generation, so a re-post replaces the card.
    let card_keys = seed.sub_keys(&format!("card/{cid}"));
    EventBuilder::new(Kind::Custom(wire::KIND), sealed)
        .tag(Tag::identifier(wire::CARD_D))
        .tag(Tag::custom("z", [keys::card_tag(&c.community_root, me)]))
        .tag(Tag::expiration(Timestamp::from_secs(now_s + CARD_TTL_SECS)))
        .finalize_on_clock(&card_keys)
        .map_err(|e| crate::log_warn!("[Presence] building a card failed: {e}"))
        .ok()
}

/// The restricted card: one event per bucket (or part of one), each entry wrapped for one member.
/// None for an account whose signer can't hand over conversation keys: it posts no card there.
#[allow(clippy::too_many_arguments)]
fn restricted_events(
    c: &CommunityV2,
    cid: &str,
    aud: Audience,
    generation: u32,
    seed: &keys::Seed,
    me: &PublicKey,
    members: &[PublicKey],
    relays: &[String],
    now_s: u64,
) -> Option<Vec<Event>> {
    crate::state::MY_SECRET_KEY
        .with_keys(|k| rcard_events(k, &c.community_root, cid, aud, generation, seed, me, members, relays, now_s))
        .flatten()
}

#[allow(clippy::too_many_arguments)]
fn rcard_events(
    signer: &Keys,
    epoch_key: &[u8; 32],
    cid: &str,
    aud: Audience,
    generation: u32,
    seed: &keys::Seed,
    me: &PublicKey,
    members: &[PublicKey],
    relays: &[String],
    now_s: u64,
) -> Option<Vec<Event>> {
    let n = buckets_for(members.len());
    let mut convs: Vec<Vec<nostr_sdk::prelude::nip44::v2::ConversationKey>> = vec![Vec::new(); n as usize];
    for m in members {
        if let Some(ck) = keys::conversation_key(signer.secret_key(), m) {
            convs[keys::rcard_bucket(epoch_key, me, m, n) as usize].push(ck);
        }
    }
    let view = seed.view();
    let ck = keys::card_key(epoch_key);
    let card_keys = seed.sub_keys(&format!("card/{cid}"));
    let mut out = Vec::new();
    for (b, convs) in convs.iter().enumerate() {
        let parts: Vec<&[nostr_sdk::prelude::nip44::v2::ConversationKey]> =
            if convs.is_empty() { vec![&[]] } else { convs.chunks(wire::RCARD_ENTRIES_PER_EVENT).collect() };
        for (p, part) in parts.into_iter().enumerate() {
            let body = wire::rcard_body(cid, aud.is_dot(), generation, &view, relays, part);
            let sealed = wire::seal(&ck, &body).map_err(|e| crate::log_warn!("[Presence] sealing a card failed: {e}")).ok()?;
            let d = if p == 0 { format!("{RCARD_D}:{b}") } else { format!("{RCARD_D}:{b}:{p}") };
            let ev = EventBuilder::new(Kind::Custom(wire::KIND), sealed)
                .tag(Tag::identifier(d))
                .tag(Tag::custom("z", [keys::rcard_tag(epoch_key, me, n, b as u32)]))
                .tag(Tag::expiration(Timestamp::from_secs(now_s + CARD_TTL_SECS)))
                .finalize_on_clock(&card_keys)
                .map_err(|e| crate::log_warn!("[Presence] building a card failed: {e}"))
                .ok()?;
            out.push(ev);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presence::keys::Root;

    #[test]
    fn a_card_opens_only_for_its_member_and_community() {
        let member = Keys::generate();
        let epoch_key = [9u8; 32];
        let grant = Grant { aud: Audience::Communities, gen: 1, key: Root::generate().seed(Audience::Communities, 1).view().to_hex(), relays: vec![] };
        let inner = EventBuilder::new(Kind::Custom(wire::KIND), wire::grant_content(&grant))
            .tag(Tag::custom("c", ["cid"]))
            .finalize(&member)
            .unwrap();
        let ck = keys::card_key(&epoch_key);
        let sealed = wire::seal(&ck, inner.as_json().as_bytes()).unwrap();
        let outer = EventBuilder::new(Kind::Custom(wire::KIND), sealed).finalize(&Keys::generate()).unwrap();
        let npub = member.public_key().to_bech32().unwrap();
        assert_eq!(open_card(&outer, &ck, &npub, "cid"), Some(grant));
        assert_eq!(open_card(&outer, &ck, &npub, "other"), None, "bound to its Community");
        let someone = Keys::generate().public_key().to_bech32().unwrap();
        assert_eq!(open_card(&outer, &ck, &someone, "cid"), None, "nobody posts a card for someone else");
        assert_eq!(open_card(&outer, &keys::card_key(&[1u8; 32]), &npub, "cid"), None, "the epoch key opens it");
    }

    /// What a viewer's fetch does for one member's restricted card: ask for its bucket under
    /// every bucket count, then open whichever event answers.
    fn view_rcard(events: &[Event], epoch_key: &[u8; 32], cid: &str, poster: &PublicKey, viewer: &Keys) -> Option<Grant> {
        let ck = keys::card_key(epoch_key);
        let conv = keys::conversation_key(viewer.secret_key(), poster).unwrap();
        let wanted: HashSet<String> = keys::RCARD_BUCKETS
            .into_iter()
            .map(|b| keys::rcard_tag(epoch_key, poster, b, keys::rcard_bucket(epoch_key, poster, &viewer.public_key(), b)))
            .collect();
        events
            .iter()
            .filter(|e| wire::tag_value(e, "z").is_some_and(|z| wanted.contains(z)))
            .find_map(|e| open_rcard(e, &ck, &conv, cid))
    }

    fn rcard_case(members: usize) {
        let me = Keys::generate();
        let epoch_key = [7u8; 32];
        let seed = Root::generate().seed(Audience::Restricted, 2);
        let people: Vec<Keys> = (0..members).map(|_| Keys::generate()).collect();
        let hidden = &people[0];
        let excluded: HashSet<PublicKey> = [hidden.public_key()].into();
        let roster: HashSet<PublicKey> = people.iter().map(|k| k.public_key()).chain([me.public_key()]).collect();
        let (granted, _) = granted(&roster, &excluded, &me.public_key());
        assert_eq!(granted.len(), members - 1, "everyone but the hidden one and me");
        let relays = vec!["wss://relay.example".to_string()];
        let events = rcard_events(&me, &epoch_key, "cid", Audience::Restricted, 2, &seed, &me.public_key(), &granted, &relays, 1_000).unwrap();
        assert_eq!(events.len(), buckets_for(granted.len()) as usize);
        for e in &events {
            assert!(e.as_json().len() < 64 * 1024, "every bucket fits a relay's event cap");
        }
        let want = seed.view().to_hex();
        for viewer in &people[1..] {
            let g = view_rcard(&events, &epoch_key, "cid", &me.public_key(), viewer).expect("a granted member reads the key");
            assert_eq!((g.key.as_str(), g.aud, g.gen, g.relays.clone()), (want.as_str(), Audience::Communities, 2, relays.clone()));
        }
        assert_eq!(view_rcard(&events, &epoch_key, "cid", &me.public_key(), hidden), None, "the hidden member reads nothing");
        let stranger = Keys::generate();
        assert_eq!(view_rcard(&events, &epoch_key, "cid", &me.public_key(), &stranger), None);
        assert_eq!(view_rcard(&events, &epoch_key, "other", &me.public_key(), &people[1]), None, "bound to its Community");
        assert_eq!(view_rcard(&events, &[8u8; 32], "cid", &me.public_key(), &people[1]), None, "the epoch key opens it");
    }

    #[test]
    fn a_restricted_card_leaves_out_exactly_the_hidden() {
        rcard_case(5);
        rcard_case(300);
    }

    #[test]
    fn a_big_community_spreads_over_buckets_and_parts() {
        assert_eq!(buckets_for(1), 1);
        assert_eq!(buckets_for(64), 1);
        assert_eq!(buckets_for(65), 4);
        assert_eq!(buckets_for(5_000), 256);
        assert_eq!(buckets_for(1_000_000), 256);
        rcard_case(2_500);
    }

    #[test]
    fn a_dot_restricted_card_says_dot() {
        let me = Keys::generate();
        let viewer = Keys::generate();
        let seed = Root::generate().seed(Audience::RestrictedDot, 0);
        let evs = rcard_events(&me, &[1; 32], "c", Audience::RestrictedDot, 0, &seed, &me.public_key(), &[viewer.public_key()], &[], 1).unwrap();
        assert_eq!(view_rcard(&evs, &[1; 32], "c", &me.public_key(), &viewer).unwrap().aud, Audience::Dot);
    }

    #[test]
    fn a_hidden_member_in_a_shared_card_community_forces_a_new_key() {
        let shared = Some((5u64, 3u32, 100u64));
        assert!(shared_card_exposed(true, shared, None, 3), "a live shared card where someone hidden reads it");
        assert!(!shared_card_exposed(true, shared, None, 4), "already rotated");
        assert!(!shared_card_exposed(false, shared, None, 3), "nobody excluded there");
        assert!(!shared_card_exposed(true, shared, Some(9), 3), "the card there is restricted");
        assert!(!shared_card_exposed(true, None, None, 3), "no card posted");
    }

    #[test]
    fn a_card_is_reposted_when_its_kind_or_members_change() {
        let posted = Some((5u64, 3u32, 1_000u64));
        assert_eq!(due_in(None, None, None, 3, 5, 1_000), Some(0));
        assert_eq!(due_in(posted, None, Some(1), 3, 5, 1_000), Some(0), "shared to restricted at once");
        assert_eq!(due_in(posted, Some(1), None, 3, 5, 1_000), Some(0), "restricted to shared at once");
        assert_eq!(due_in(posted, None, None, 4, 5, 1_000), Some(0), "a new generation");
        assert_eq!(due_in(posted, None, None, 3, 5, 1_001), None);
        assert_eq!(due_in(posted, Some(1), Some(2), 3, 5, 1_001), None, "new members wait for the hourly re-post");
        assert_eq!(due_in(posted, Some(1), Some(2), 3, 5, 1_000 + RCARD_REPOST_SECS), Some(0));
        assert!(due_in(posted, None, None, 3, 6, 1_001).is_some(), "an epoch change");
    }

}

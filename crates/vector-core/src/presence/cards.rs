//! Community grant cards. Each member posts one card per Community it shows presence to: its
//! Communities (or Dot) view key inside an event the member signs, sealed under the Community's
//! epoch key and tagged `z = H(epoch_key, member)`, so a viewer fetches the cards for the member
//! rows it shows in one `#z` REQ, and nobody can post a card for someone else.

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

fn roster(c: &CommunityV2) -> Arc<HashSet<PublicKey>> {
    let id = c.id().to_hex();
    let now = super::now_ms();
    let r = rosters();
    if let Some((at, set)) = r.0.lock().unwrap_or_else(|e| e.into_inner()).get(&id) {
        if now < at + ROSTER_TTL_MS {
            return Arc::clone(set);
        }
    }
    let set: Arc<HashSet<PublicKey>> =
        Arc::new(crate::community::v2::service::stored_memberlist(c).unwrap_or_default().into_iter().collect());
    r.0.lock().unwrap_or_else(|e| e.into_inner()).insert(id, (now, Arc::clone(&set)));
    set
}

/// The Communities held with `npub` in them, by name.
pub(crate) fn shared_communities(npub: &str) -> Vec<serde_json::Value> {
    let Ok(pk) = PublicKey::parse(npub) else { return Vec::new() };
    held()
        .communities()
        .iter()
        .filter(|c| roster(c).contains(&pk))
        .map(|c| serde_json::json!({ "id": c.id().to_hex(), "name": c.name }))
        .collect()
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

/// Fetch the cards of `npubs` in the Communities shared with them, where not cached and fresh.
pub(super) async fn fetch(npubs: &[String]) {
    let now_s = super::now_secs();
    let held = held();
    // community index → (z tag → npub)
    let mut wanted: HashMap<usize, HashMap<String, String>> = HashMap::new();
    for npub in npubs {
        let Ok(pk) = PublicKey::parse(npub) else { continue };
        for (i, c) in held.communities().iter().enumerate() {
            if !roster(c).contains(&pk) {
                continue;
            }
            let key = store::card_key(&c.id().to_hex(), npub);
            let skip = store::with(|s| {
                s.cards.get(&key).is_some_and(|card| card.epoch == c.root_epoch.0 && now_s < card.fetched + store::CARD_TTL_SECS)
                    || s.no_card.get(&key).is_some_and(|at| now_s < at + MISS_RETRY_SECS)
            });
            if !skip {
                wanted.entry(i).or_default().insert(keys::card_tag(&c.community_root, &pk), npub.clone());
            }
        }
    }
    if wanted.is_empty() {
        return;
    }
    let Some(client) = super::watch_client().await else { return };
    for (i, tags) in wanted {
        let c = &held.communities()[i];
        super::ensure_relays(&client, &c.relays, 10).await;
        let cid = c.id().to_hex();
        let ck = keys::card_key(&c.community_root);
        let zs: Vec<String> = tags.keys().cloned().collect();
        let mut found: HashSet<String> = HashSet::new();
        for chunk in zs.chunks(MAX_Z_PER_REQ) {
            let filter = Filter::new()
                .kind(Kind::Custom(wire::KIND))
                .identifier(wire::CARD_D)
                .custom_tags(SingleLetterTag::LOWERCASE_Z, chunk.to_vec());
            let timeout = crate::relay_request_timeout(Duration::from_secs(6));
            let target: Vec<(String, Vec<Filter>)> = c.relays.iter().map(|u| (u.clone(), vec![filter.clone()])).collect();
            let events = match client.fetch_events(target).timeout(timeout).await {
                Ok(e) => e,
                Err(e) => {
                    crate::log_debug!("[Presence] card fetch failed: {e}");
                    continue;
                }
            };
            let mut best: HashMap<String, (u64, Grant)> = HashMap::new();
            for ev in events.iter() {
                let Some(z) = wire::tag_value(ev, "z") else { continue };
                let Some(npub) = tags.get(z) else { continue };
                let Some(grant) = open_card(ev, &ck, npub, &cid) else { continue };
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
            for npub in tags.values().filter(|n| !found.contains(*n)) {
                s.no_card.insert(store::card_key(&cid, npub), now_s);
            }
        });
    }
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
        Show::Show if after != Show::Show => super::reseed::request(Audience::Communities),
        Show::Dot if after != Show::Dot => super::reseed::request(Audience::Dot),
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
    let gone: Vec<(String, u32)> = store::with(|s| {
        s.posted
            .iter()
            .filter(|(id, _)| !held_ids.contains(*id) || cfg.show_for(id) == Show::Hide)
            .map(|(id, (_, generation, _))| (id.clone(), *generation))
            .collect()
    });
    if !gone.is_empty() {
        store::update(|s| {
            for (id, _) in &gone {
                s.posted.remove(id);
            }
        });
        super::reseed::request(Audience::Communities);
        super::reseed::request(Audience::Dot);
        return;
    }
    let now_s = super::now_secs();
    for c in held.communities() {
        if crate::db::session_stopped() {
            return;
        }
        let cid = c.id().to_hex();
        let aud = match cfg.show_for(&cid) {
            Show::Show => Audience::Communities,
            Show::Dot => Audience::Dot,
            Show::Hide => continue,
        };
        let generation = cfg.gen(aud);
        let posted = store::with(|s| s.posted.get(&cid).copied());
        let epoch = c.root_epoch.0;
        let due = match posted {
            None => Some(0),
            Some((_, g, _)) if g != generation => Some(0),
            // Every member re-posts after an epoch change: spread them over the hour.
            Some((e, _, _)) if e != epoch => Some(jitter()),
            Some((_, _, at)) if now_s >= at + REFRESH_SECS => Some(0),
            _ => None,
        };
        let Some(delay) = due else { continue };
        if delay > 0 {
            let cid2 = cid.clone();
            super::spawn(async move {
                crate::rt::time::sleep(Duration::from_secs(delay)).await;
                if let Some(c) = held_by_id(&cid2) {
                    post(&c, aud).await;
                }
            });
            continue;
        }
        post(c, aud).await;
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

async fn post(c: &CommunityV2, aud: Audience) {
    let Some(cfg) = super::config::load() else { return };
    let Some(seed) = cfg.seed(aud) else { return };
    let Some(me) = crate::state::my_public_key() else { return };
    let cid = c.id().to_hex();
    let generation = cfg.gen(aud);
    let grant = Grant { aud, gen: generation, key: seed.view().to_hex(), relays: super::home_relays().await };
    let inner = EventBuilder::new(Kind::Custom(wire::KIND), wire::grant_content(&grant)).tag(Tag::custom("c", [cid.clone()]));
    let inner = match crate::sign_builder(inner).await {
        Ok(e) => e,
        Err(e) => {
            crate::log_debug!("[Presence] signing a card failed: {e}");
            return;
        }
    };
    let now_s = super::now_secs();
    let sealed = match wire::seal(&keys::card_key(&c.community_root), inner.as_json().as_bytes()) {
        Ok(s) => s,
        Err(e) => {
            crate::log_warn!("[Presence] sealing a card failed: {e}");
            return;
        }
    };
    // A stable key per Community and generation, so a re-post replaces the card.
    let card_keys = seed.sub_keys(&format!("card/{cid}"));
    let ev = match EventBuilder::new(Kind::Custom(wire::KIND), sealed)
        .tag(Tag::identifier(wire::CARD_D))
        .tag(Tag::custom("z", [keys::card_tag(&c.community_root, &me)]))
        .tag(Tag::expiration(Timestamp::from_secs(now_s + CARD_TTL_SECS)))
        .finalize_on_clock(&card_keys)
    {
        Ok(e) => e,
        Err(e) => {
            crate::log_warn!("[Presence] building a card failed: {e}");
            return;
        }
    };
    let Some(client) = super::pub_client().await else { return };
    super::ensure_relays(&client, &c.relays, 10).await;
    match crate::transport_aware(client.send_event(&ev)).to(c.relays.clone()).await {
        Ok(out) if !out.success.is_empty() => {
            store::update(|s| s.posted.insert(cid, (c.root_epoch.0, generation, now_s)));
        }
        Ok(_) => crate::log_debug!("[Presence] no relay took the card for {cid}"),
        Err(e) => crate::log_debug!("[Presence] card post failed: {e}"),
    }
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
}

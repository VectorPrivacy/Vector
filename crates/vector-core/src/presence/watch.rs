//! The viewport watch set: people on or near the screen, plus a warm LRU pool, followed in one
//! live REQ per relay (`limit: 0`, so nothing stored is resent), with a one-shot snapshot for
//! newcomers whose cached state has lapsed.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};

use crate::community::v2::community::{ChannelView, CommunityV2};

use super::keys::{self, ViewKey};
use super::wire::{self, Activity, Content, St};
use super::{now_ms, now_secs};

/// Authors per filter: keeps a snapshot's answer under strfry's 500-event `max_limit`.
const AUTHORS_PER_FILTER: usize = 200;
/// Slots kept per person; more are dropped.
const MAX_SLOTS: usize = 8;
/// One live event per slot this often; faster ones are dropped.
const MIN_EVENT_GAP_MS: u64 = 2_000;
/// Newcomers are gathered this long into one snapshot.
const BATCH: Duration = Duration::from_millis(250);
/// The live REQ is replaced at most this often.
const RESUB_GAP_MS: u64 = 1_000;
/// And re-sent this often even unchanged, in case a relay dropped it.
const RESUB_EVERY_MS: u64 = 5 * 60 * 1000;
const SWEEP: Duration = Duration::from_secs(15);
/// A clock this far ahead on the publisher's side still counts as live.
const SKEW_MS: u64 = 60_000;
const LIVE_SUB: &str = "vector-presence";

/// Where someone's voice activity is, when this viewer can tell.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceAt {
    pub community_id: Option<String>,
    pub channel_id: Option<String>,
}

/// A person's merged presence across their devices.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    /// False when this device holds no grant for them: unknown, not offline.
    pub known: bool,
    /// None is offline.
    pub st: Option<St>,
    /// Every live slot is a phone.
    pub mobile: bool,
    /// The kinds of device they're live on (`desktop`, `handheld`, `phone`, `web`, `bot`), each
    /// once, the one in use first.
    #[serde(default)]
    pub devices: Vec<String>,
    pub act: Vec<Activity>,
    pub voice: Option<VoiceAt>,
    /// In a one-to-one call.
    #[serde(default)]
    pub call: bool,
    /// When the oldest live device came online (ms).
    pub since: Option<u64>,
    /// The custom status line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// `[shortcode, url]` for each custom emoji in `text`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emoji: Vec<[String; 2]>,
}

impl View {
    pub fn status_str(&self) -> &'static str {
        match (self.known, self.st) {
            (false, _) => "unknown",
            (true, None) => "offline",
            (true, Some(st)) => st.as_str(),
        }
    }
}

struct Slot {
    n: u64,
    created: u64,
    content: Content,
    expires_ms: u64,
    last_ms: u64,
    key: usize,
    day: u64,
}

#[derive(Default)]
struct Person {
    /// View keys this device holds for them: one contact grant, or their Community cards.
    keys: Vec<ViewKey>,
    slots: HashMap<String, Slot>,
    view: View,
    /// Whether the re-seed envelope tagged with their key was looked for this session.
    z_checked: bool,
    resolved: bool,
}

#[derive(Default)]
struct Watch {
    on_screen: HashSet<String>,
    pinned: HashSet<String>,
    /// npub → last tick wanted.
    pool: HashMap<String, u64>,
    tick: u64,
    people: HashMap<String, Person>,
    authors: HashMap<PublicKey, (String, usize, u64)>,
    pending: HashSet<String>,
    background: bool,
    live: Vec<PublicKey>,
    live_sent_ms: u64,
    days: Option<keys::smallvec_days::Days>,
}

struct Key;
struct Wake;

fn watch() -> Arc<Mutex<Watch>> {
    crate::db::current_session().scoped::<Key, _>()
}

pub(crate) fn wake() {
    super::waker::<Wake>().notify_one();
}

pub(super) fn start() {
    super::spawn(run());
}

pub(super) fn set_background(bg: bool) {
    let w = watch();
    let mut g = w.lock().unwrap_or_else(|e| e.into_inner());
    if g.background == bg {
        return;
    }
    g.background = bg;
    if !bg {
        // The screen is as it was, but the live feed missed whatever changed meanwhile.
        let pooled: Vec<String> = g.pool.keys().cloned().collect();
        g.pending.extend(pooled);
        g.live.clear();
    }
    drop(g);
    wake();
}

/// Replace the on-screen and pinned sets; the pool keeps whoever fits.
pub(super) fn set_wanted(on_screen: Vec<String>, pinned: Vec<String>) {
    let cap = super::device().pool_cap();
    let w = watch();
    let mut g = w.lock().unwrap_or_else(|e| e.into_inner());
    let me = crate::state::my_public_key().and_then(|p| p.to_bech32().ok()).unwrap_or_default();
    let on: HashSet<String> = on_screen.into_iter().filter(|n| *n != me && n.starts_with("npub1")).collect();
    let pin: HashSet<String> = pinned.into_iter().filter(|n| *n != me && n.starts_with("npub1")).collect();
    if on == g.on_screen && pin == g.pinned {
        return;
    }
    g.tick += 1;
    let tick = g.tick;
    let mut grew = false;
    for n in on.iter().chain(pin.iter()) {
        if g.pool.insert(n.clone(), tick).is_none() {
            grew = true;
            let lapsed = g.people.get(n).is_none_or(|p| p.slots.is_empty());
            if lapsed {
                g.pending.insert(n.clone());
            }
        }
    }
    g.on_screen = on;
    g.pinned = pin;
    let mut shrank = false;
    if g.pool.len() > cap {
        let mut order: Vec<(u64, String)> = g
            .pool
            .iter()
            .filter(|(n, _)| !g.on_screen.contains(*n) && !g.pinned.contains(*n))
            .map(|(n, t)| (*t, n.clone()))
            .collect();
        order.sort_unstable();
        let excess = g.pool.len() - cap;
        for (_, n) in order.into_iter().take(excess) {
            g.pool.remove(&n);
            shrank = true;
        }
    }
    drop(g);
    if grew || shrank {
        wake();
    }
}

/// A person's merged presence.
pub(super) fn view(npub: &str) -> View {
    let w = watch();
    let g = w.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = g.people.get(npub) {
        let mut v = p.view.clone();
        v.known = !p.keys.is_empty();
        return v;
    }
    View { known: super::store::with(|s| s.grants.contains_key(npub)), ..Default::default() }
}

pub(super) fn scoped_for(npub: &str, id: &str) -> Vec<String> {
    let w = watch();
    let g = w.lock().unwrap_or_else(|e| e.into_inner());
    let Some(p) = g.people.get(npub) else { return Vec::new() };
    let days = keys::watch_days(now_secs());
    p.keys.iter().flat_map(|k| days.iter().map(move |d| k.scoped(id, d))).collect()
}

/// Every person watched now: the pool.
fn watched(g: &Watch) -> Vec<String> {
    g.pool.keys().cloned().collect()
}

/// The keys for `npub`: their contact grant, else the cards of Communities we share.
fn keys_for(npub: &str) -> Vec<ViewKey> {
    if let Some(k) = super::store::with(|s| s.grants.get(npub).and_then(|g| g.view())) {
        return vec![k];
    }
    super::cards::cached_keys(npub)
}

fn merge(p: &Person, now: u64) -> View {
    let mut live: Vec<&Slot> = p.slots.values().filter(|s| s.expires_ms > now && !s.content.off).collect();
    live.sort_by_key(|s| std::cmp::Reverse(s.created));
    let devices: Vec<&&Slot> = live.iter().filter(|s| s.content.st.is_some()).collect();
    let st = devices.iter().filter_map(|s| s.content.st).max_by_key(|s| s.rank());
    let mut view = View { known: !p.keys.is_empty(), st, ..Default::default() };
    if st.is_none() {
        return view;
    }
    // Order says which is in use, so it is kept: newest slot first.
    let mut kinds: Vec<String> = Vec::new();
    for s in &devices {
        let listed = if s.content.devs.is_empty() { s.content.dev.as_slice() } else { &s.content.devs };
        for k in listed {
            if !kinds.contains(k) {
                kinds.push(k.clone());
            }
        }
    }
    view.mobile = !kinds.is_empty() && kinds.iter().all(|k| k == "phone");
    view.devices = kinds;
    view.since = devices.iter().filter_map(|s| s.content.since).min();
    let mut seen_kinds = HashSet::new();
    // Delegates' activities show only beside a live device: they never make anyone look online.
    for s in &live {
        for a in &s.content.act {
            if seen_kinds.insert(a.kind()) {
                view.act.push(a.clone());
            }
        }
    }
    view.call = devices.iter().any(|s| s.content.call);
    if let Some(s) = devices.iter().find(|s| s.content.txt.is_some()) {
        view.text = s.content.txt.clone();
        view.emoji = s.content.emo.clone();
    }
    view.voice = devices.iter().find_map(|s| {
        let h = s.content.voice.as_deref()?;
        let key = p.keys.get(s.key)?;
        Some(resolve_voice(key, s.day, h))
    });
    view
}

fn resolve_voice(key: &ViewKey, day: u64, h: &str) -> VoiceAt {
    let held = crate::community::v2::realtime::load_held_v2_cached();
    held.communities().iter().find_map(|c| voice_in(c, key, day, h)).unwrap_or_default()
}

fn voice_in(c: &CommunityV2, key: &ViewKey, day: u64, h: &str) -> Option<VoiceAt> {
    c.channels.iter().filter(|ch| ch.view() == ChannelView::Voice).find_map(|ch| {
        let id = crate::simd::hex::bytes_to_hex_32(&ch.id.0);
        (key.scoped(&id, day) == h).then(|| VoiceAt { community_id: Some(c.id().to_hex()), channel_id: Some(id) })
    })
}

fn emit(npub: &str, view: &View) {
    crate::traits::emit_event_json(
        "presence_update",
        serde_json::json!({ "npub": npub, "view": view, "status": view.status_str() }),
    );
}

/// Take one event from a relay. `live` is the live feed, where the per-slot rate limit applies.
fn ingest(ev: &Event, live: bool) -> Option<(String, PublicKey, ViewKey, Event)> {
    if ev.kind.as_u16() != wire::KIND {
        return None;
    }
    let now = now_ms();
    let w = watch();
    let mut g = w.lock().unwrap_or_else(|e| e.into_inner());
    let d = ev.tags.identifier().unwrap_or_default().to_string();
    let Some((npub, key_idx, day)) = g.authors.get(&ev.pubkey).cloned() else {
        return if d.starts_with(wire::RESEED_D) { old_envelope(&g, ev, now / 1000) } else { None };
    };
    if d.starts_with(wire::RESEED_D) {
        let key = g.people.get(&npub)?.keys.get(key_idx)?.clone();
        let pk = PublicKey::parse(&npub).ok()?;
        return Some((npub, pk, key, ev.clone()));
    }
    if d.is_empty() || d.len() > 32 || d == wire::CARD_D || d.starts_with("rcard:") {
        return None;
    }
    let exp = wire::expiration(ev)?;
    if exp * 1000 + SKEW_MS <= now || ev.content.len() > wire::MAX_CONTENT_B64 {
        return None;
    }
    let n = wire::counter(ev);
    let created = ev.created_at.as_secs();
    let expires_ms = (now + wire::EXPIRY_SECS * 1000).min(exp * 1000 + SKEW_MS);
    let person = g.people.get_mut(&npub)?;
    if let Some(slot) = person.slots.get_mut(&d) {
        if created < slot.created {
            return None;
        }
        if live && now < slot.last_ms + MIN_EVENT_GAP_MS && slot.n != n {
            return None;
        }
        if slot.n == n && slot.key == key_idx && slot.day == day {
            // A heartbeat: nothing changed, nothing to decrypt or redraw.
            slot.expires_ms = expires_ms;
            slot.created = created;
            slot.last_ms = now;
            return None;
        }
    } else if person.slots.len() >= MAX_SLOTS {
        return None;
    }
    let key = person.keys.get(key_idx)?;
    let plain = wire::open(&key.content_key(day), &ev.content)?;
    let content = Content::parse(&plain)?;
    crate::log_trace!("[Presence] {npub} slot {d} n={n} st={:?} off={} live={live}", content.st, content.off);
    let rekeyed = content.off && content.rk;
    person.slots.insert(d, Slot { n, created, content, expires_ms, last_ms: now, key: key_idx, day });
    let view = merge(person, now);
    let changed = view != person.view;
    if changed {
        person.view = view.clone();
    }
    drop(g);
    if changed {
        emit(&npub, &view);
    }
    if rekeyed {
        super::cards::rekeyed(&npub);
    }
    None
}

/// A re-seed envelope signed on a day this device no longer watches: it stays on the relays for
/// [`super::reseed::ENVELOPE_TTL_SECS`], and a viewer who was away that long must still follow it.
fn old_envelope(g: &Watch, ev: &Event, now_s: u64) -> Option<(String, PublicKey, ViewKey, Event)> {
    if wire::expiration(ev).is_some_and(|exp| exp <= now_s) {
        return None;
    }
    let z = wire::tag_value(ev, "z")?;
    let signed = keys::day_of(ev.created_at.as_secs());
    let today = keys::day_of(now_s);
    if signed > today + 1 || today - signed.min(today) > super::reseed::ENVELOPE_TTL_SECS / 86_400 + 1 {
        return None;
    }
    for (npub, p) in &g.people {
        for key in p.keys.iter().filter(|k| k.id() == z) {
            if (signed.saturating_sub(1)..=signed + 1).any(|d| key.pubkey(d) == ev.pubkey) {
                let pk = PublicKey::parse(npub).ok()?;
                return Some((npub.clone(), pk, key.clone(), ev.clone()));
            }
        }
    }
    None
}

/// Drop lapsed slots and tell the UI who went offline.
fn sweep() {
    let now = now_ms();
    let mut changed = Vec::new();
    {
        let w = watch();
        let mut g = w.lock().unwrap_or_else(|e| e.into_inner());
        let pooled: HashSet<String> = g.pool.keys().cloned().collect();
        g.people.retain(|npub, p| {
            p.slots.retain(|_, s| s.expires_ms > now && !s.content.off);
            let view = merge(p, now);
            if view != p.view {
                p.view = view.clone();
                changed.push((npub.clone(), view));
            }
            pooled.contains(npub) || !p.slots.is_empty()
        });
    }
    for (npub, view) in changed {
        emit(&npub, &view);
    }
}

pub(super) fn listen(client: Client) {
    super::spawn(async move {
        let mut notes = client.notifications();
        while let Some(n) = futures_util::StreamExt::next(&mut notes).await {
            if crate::db::session_stopped() {
                break;
            }
            let ClientNotification::Event { event, .. } = n else { continue };
            if let Some((npub, pk, key, ev)) = ingest(&event, true) {
                super::reseed::received(npub, pk, key, ev);
            }
        }
    });
}

/// Rebuild who is watched under which keys, fetch snapshots for newcomers, and replace the live REQ.
async fn pass(client: &Client) {
    let now = now_ms();
    let days = keys::watch_days(now / 1000);
    let (people, pending, background) = {
        let w = watch();
        let g = w.lock().unwrap_or_else(|e| e.into_inner());
        (watched(&g), g.pending.clone(), g.background)
    };
    if background {
        let _ = client.unsubscribe(&SubscriptionId::new(LIVE_SUB)).await;
        let w = watch();
        w.lock().unwrap_or_else(|e| e.into_inner()).live.clear();
        return;
    }
    // Cards for people met only in Communities, fetched before their keys are needed.
    let unresolved: Vec<String> = {
        let w = watch();
        let g = w.lock().unwrap_or_else(|e| e.into_inner());
        people.iter().filter(|n| g.people.get(*n).is_none_or(|p| !p.resolved)).cloned().collect()
    };
    let no_grant: Vec<String> = unresolved.iter().filter(|n| !super::store::with(|s| s.grants.contains_key(*n))).cloned().collect();
    if !no_grant.is_empty() {
        super::cards::fetch(&no_grant).await;
    }
    let mut relays: Vec<String> = Vec::new();
    let mut snapshot: Vec<PublicKey> = Vec::new();
    let mut zs: Vec<String> = Vec::new();
    let live: Vec<PublicKey> = {
        let w = watch();
        let mut g = w.lock().unwrap_or_else(|e| e.into_inner());
        g.days = Some(days);
        for n in &people {
            let p = g.people.entry(n.clone()).or_default();
            if !p.resolved {
                p.keys = keys_for(n);
                p.resolved = true;
            }
        }
        let mut authors = HashMap::new();
        for n in &people {
            let Some(p) = g.people.get_mut(n) else { continue };
            for (i, k) in p.keys.iter().enumerate() {
                for d in days.iter() {
                    authors.insert(k.pubkey(d), (n.clone(), i, d));
                }
            }
            if !p.z_checked && pending.contains(n) && !p.keys.is_empty() {
                p.z_checked = true;
                zs.extend(p.keys.iter().map(ViewKey::id));
            }
        }
        for n in &pending {
            if let Some(p) = g.people.get(n) {
                for k in &p.keys {
                    snapshot.extend(days.iter().map(|d| k.pubkey(d)));
                }
            }
        }
        g.pending.clear();
        g.authors = authors;
        let mut live: Vec<PublicKey> = g.authors.keys().copied().collect();
        live.sort_unstable();
        live
    };
    for n in &people {
        if let Some(r) = super::store::with(|s| s.grants.get(n).map(|g| g.relays.clone())) {
            relays.extend(r);
        }
    }
    super::ensure_relays(client, &relays, 6).await;

    if !snapshot.is_empty() || !zs.is_empty() {
        let mut filters: Vec<Filter> = snapshot
            .chunks(AUTHORS_PER_FILTER)
            .map(|c| Filter::new().kind(Kind::Custom(wire::KIND)).authors(c.iter().copied()))
            .collect();
        if !zs.is_empty() {
            filters.push(Filter::new().kind(Kind::Custom(wire::KIND)).custom_tags(SingleLetterTag::LOWERCASE_Z, zs));
        }
        let timeout = crate::relay_request_timeout(Duration::from_secs(6));
        match client.fetch_events(filters).timeout(timeout).await {
            Ok(events) => {
                for ev in events.iter() {
                    if let Some((npub, pk, key, ev)) = ingest(ev, false) {
                        super::reseed::received(npub, pk, key, ev);
                    }
                }
            }
            Err(e) => crate::log_debug!("[Presence] snapshot failed: {e}"),
        }
    }

    let resend = {
        let w = watch();
        let g = w.lock().unwrap_or_else(|e| e.into_inner());
        g.live != live || now >= g.live_sent_ms + RESUB_EVERY_MS
    };
    if resend {
        // The SDK refuses a REQ under an id it already holds: close it, then ask again.
        let id = SubscriptionId::new(LIVE_SUB);
        let _ = client.unsubscribe(&id).await;
        if !live.is_empty() {
            let filters: Vec<Filter> = live
                .chunks(AUTHORS_PER_FILTER)
                .map(|c| Filter::new().kind(Kind::Custom(wire::KIND)).authors(c.iter().copied()).limit(0))
                .collect();
            match client.subscribe(filters).with_id(id).await {
                Ok(out) if out.failed.is_empty() => crate::log_debug!("[Presence] watching {} keys live", live.len()),
                Ok(out) => crate::log_debug!("[Presence] live subscription refused: {:?}", out.failed),
                Err(e) => crate::log_debug!("[Presence] live subscription failed: {e}"),
            }
        }
        let w = watch();
        let mut g = w.lock().unwrap_or_else(|e| e.into_inner());
        g.live = live;
        g.live_sent_ms = now;
    }
}

/// Forget resolved keys (a grant or card arrived) so the next pass reads them again.
pub(super) fn reresolve(npub: &str) {
    {
        let w = watch();
        let mut g = w.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(p) = g.people.get_mut(npub) {
            p.resolved = false;
            p.z_checked = false;
        }
        if g.pool.contains_key(npub) {
            g.pending.insert(npub.to_string());
        }
    }
    wake();
}

async fn run() {
    let Some(client) = super::watch_client().await else { return };
    let wake = super::waker::<Wake>();
    let mut last_pass = 0u64;
    while super::started() && !crate::db::session_stopped() {
        let woke = crate::rt::time::timeout(SWEEP, wake.notified()).await.is_ok();
        sweep();
        let now = now_ms();
        let day_moved = {
            let w = watch();
            let g = w.lock().unwrap_or_else(|e| e.into_inner());
            g.days != Some(keys::watch_days(now / 1000))
        };
        if woke || day_moved || now >= last_pass + RESUB_EVERY_MS {
            crate::rt::time::sleep(BATCH.max(Duration::from_millis(RESUB_GAP_MS.saturating_sub(now.saturating_sub(last_pass))))).await;
            pass(&client).await;
            last_pass = now_ms();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presence::keys::{Audience, Root};

    #[test]
    fn a_voice_view_channel_is_named_from_its_hash() {
        use crate::community::v2::{control, community::ChannelV2};
        use crate::community::{ChannelId, Epoch};
        let owner = Keys::generate();
        let meta = control::CommunityMetadata { name: "T".into(), ..Default::default() };
        let g = control::genesis(&owner, meta, 1_000).unwrap();
        let mut c = CommunityV2::from_genesis(&g, "T", None, vec!["wss://r".into()], 0);
        let mut meta_extra = serde_json::Map::new();
        meta_extra.insert("view".into(), "voice".into());
        c.channels.push(ChannelV2 { id: ChannelId([6; 32]), name: "Team".into(), private: false, key: None, epoch: Epoch(0), voice: None, meta_custom: None, meta_extra, writers: None, sealed: None });
        let key = Root::generate().seed(Audience::Communities, 0).view();
        let id = crate::simd::hex::bytes_to_hex_32(&[6; 32]);
        let at = voice_in(&c, &key, 3, &key.scoped(&id, 3)).expect("named");
        assert_eq!(at.channel_id, Some(id.clone()));
        assert!(voice_in(&c, &key, 4, &key.scoped(&id, 3)).is_none());
    }

    fn slot(st: Option<St>, dev: &str, created: u64, act: Vec<Activity>) -> Slot {
        Slot {
            n: 1,
            created,
            content: Content { v: 1, st, dev: Some(dev.into()), act, ..Default::default() },
            expires_ms: u64::MAX,
            last_ms: 0,
            key: 0,
            day: 0,
        }
    }

    fn game() -> Activity {
        Activity::Playing { name: "Chess".into(), app: None, store: None, details: None, state: None, start: None, end: None, party: None, loc: None, join: None, steam: None, sid: None }
    }

    #[test]
    fn devices_merge_dnd_first_and_delegates_never_show_online() {
        let mut p = Person { keys: vec![Root::generate().seed(Audience::Contacts, 0).view()], ..Default::default() };
        p.slots.insert("bot".into(), slot(None, "bot", 5, vec![game()]));
        assert_eq!(merge(&p, 1).st, None, "a delegate alone is offline");
        assert!(merge(&p, 1).act.is_empty());
        p.slots.insert("phone".into(), slot(Some(St::Idle), "phone", 1, vec![]));
        let v = merge(&p, 1);
        assert_eq!(v.st, Some(St::Idle));
        assert!(v.mobile);
        assert_eq!(v.act.len(), 1, "the delegate's game shows beside a live device");
        p.slots.insert("desk".into(), slot(Some(St::Dnd), "desktop", 2, vec![]));
        let v = merge(&p, 1);
        assert_eq!(v.st, Some(St::Dnd));
        assert!(!v.mobile);
    }

    #[test]
    fn an_envelope_signed_days_ago_is_still_followed() {
        use crate::event_ext::FinalizeOnClock;
        let seed = Root::generate().seed(Audience::Contacts, 0);
        let key = seed.view();
        let owner = Keys::generate().public_key().to_bech32().unwrap();
        let mut g = Watch::default();
        g.people.insert(owner.clone(), Person { keys: vec![key.clone()], ..Default::default() });
        let now_s = now_secs();
        let envelope = |age_days: u64, tag: &str| {
            let at = now_s - age_days * 86_400;
            EventBuilder::new(Kind::Custom(wire::KIND), "body")
                .tag(Tag::identifier(wire::RESEED_D))
                .tag(Tag::custom("z", [tag.to_string()]))
                .tag(Tag::expiration(Timestamp::from_secs(at + super::super::reseed::ENVELOPE_TTL_SECS)))
                .custom_created_at(Timestamp::from_secs(at))
                .finalize_on_clock(&seed.day_keys(seed.publish_day(at)))
                .unwrap()
        };
        let found = old_envelope(&g, &envelope(9, &key.id()), now_s).expect("nine days old, still live");
        assert_eq!(found.0, owner);
        assert!(found.2 == key);
        assert!(old_envelope(&g, &envelope(9, "other"), now_s).is_none(), "another key's tag");
        assert!(old_envelope(&g, &envelope(31, &key.id()), now_s).is_none(), "expired");
        let stranger = Root::generate().seed(Audience::Contacts, 0);
        let forged = EventBuilder::new(Kind::Custom(wire::KIND), "body")
            .tag(Tag::identifier(wire::RESEED_D))
            .tag(Tag::custom("z", [key.id()]))
            .tag(Tag::expiration(Timestamp::from_secs(now_s + 86_400)))
            .custom_created_at(Timestamp::from_secs(now_s - 86_400))
            .finalize_on_clock(&stranger.day_keys(stranger.publish_day(now_s - 86_400)))
            .unwrap();
        assert!(old_envelope(&g, &forged, now_s).is_none(), "signed by a key that isn't theirs");
    }

    /// A phone app dropping to the background and back keeps who is on screen, and reads them
    /// afresh: the live feed was closed meanwhile.
    #[test]
    fn coming_back_from_the_background_rewatches_the_screen() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(async {
            let who = "npub1someoneonscreen".to_string();
            set_wanted(vec![who.clone()], Vec::new());
            watch().lock().unwrap().pending.clear();
            set_background(true);
            set_background(false);
            let g = watch();
            let g = g.lock().unwrap();
            assert!(g.pool.contains_key(&who) && g.on_screen.contains(&who), "still watched");
            assert!(g.pending.contains(&who), "snapshotted again");
        });
    }

    #[test]
    fn unknown_is_not_offline() {
        let v = View::default();
        assert_eq!(v.status_str(), "unknown");
        assert_eq!(View { known: true, ..Default::default() }.status_str(), "offline");
    }
}

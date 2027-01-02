//! This account's other devices. Each publishes a claim under the own-devices seed, which is
//! never granted, so every device sees the account whole, and all of them agree, with nothing
//! sent between them, on the one that speaks to the audiences.
//!
//! The leader publishes the account's merged state in one slot ([`wire::ACCOUNT_D`]); the rest
//! keep only their claim fresh. When the leader idles or quits, the next device writes the same
//! slot, so viewers see one update, never a flicker through Offline.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};

use super::keys::{self, Seed, ViewKey};
use super::publish::{Inputs, Playing};
use super::wire::{self, Activity};
use super::{now_ms, now_secs};

const SUB: &str = "vector-presence-own";
/// The claim subscription is re-sent this often, in case a relay dropped it.
const RESUB_EVERY: Duration = Duration::from_secs(5 * 60);

/// What one device reports to the account's other devices: its raw inputs, before any audience
/// filters them. Only the account's own devices can read it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    #[serde(default)]
    pub dev: String,
    #[serde(default)]
    pub since: u64,
    /// When the device was last picked up (after a pause, from idle, or the background), ms.
    #[serde(default)]
    pub woke: u64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub idle: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bg: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub playing: Option<ClaimPlaying>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listening: Option<Activity>,
    /// The voice channel's id, unscoped: the leader scopes it per audience.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub call: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimPlaying {
    pub activity: Activity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    pub app: String,
}

impl Claim {
    pub fn of(inputs: &Inputs, dev: &str) -> Claim {
        Claim {
            dev: dev.to_string(),
            since: inputs.since_ms,
            woke: inputs.woke_ms,
            idle: inputs.idle,
            bg: inputs.background,
            playing: inputs.playing.as_ref().map(|p| ClaimPlaying {
                activity: p.activity.clone(),
                topic: p.topic.clone(),
                app: p.app_id.clone(),
            }),
            listening: inputs.listening.clone(),
            voice: inputs.voice.clone(),
            call: inputs.dm_call,
            off: false,
        }
    }

    fn parse(bytes: &[u8]) -> Option<Claim> {
        if bytes.len() > wire::MAX_PLAINTEXT {
            return None;
        }
        let mut c: Claim = serde_json::from_slice(bytes).ok()?;
        c.dev = wire::clean(&c.dev, 12);
        c.playing = c.playing.and_then(|mut p| {
            p.activity = p.activity.sanitized()?;
            p.topic = p.topic.map(|t| wire::clean(&t, 128));
            p.app = wire::clean(&p.app, 80);
            Some(p)
        });
        c.listening = c.listening.and_then(Activity::sanitized);
        c.voice = c.voice.map(|v| wire::clean(&v, 64));
        Some(c)
    }

    fn rich(&self) -> bool {
        self.playing.is_some() || self.listening.is_some() || self.voice.is_some() || self.call
    }

    fn away(&self) -> bool {
        self.idle || self.bg
    }
}

/// The order devices are ranked in: in the foreground, then with an activity, then awake, then
/// back in use most recently. The slot breaks a tie, so every device ranks the same way.
fn rank(c: &Claim, slot: &str) -> (bool, bool, bool, u64, String) {
    (!c.bg, c.rich(), !c.idle, c.woke, slot.to_string())
}

struct Held {
    claim: Claim,
    created: u64,
    expires_ms: u64,
}

#[derive(Default)]
struct State {
    /// Other devices' live claims, by slot.
    claims: HashMap<String, Held>,
    /// The own-devices key subscribed under, and when.
    subscribed: Option<(Vec<PublicKey>, u64)>,
}

struct Key;
struct Wake;

fn state() -> Arc<Mutex<State>> {
    crate::db::current_session().scoped::<Key, _>()
}

pub(crate) fn wake() {
    super::waker::<Wake>().notify_one();
}

/// The account's state across its devices: this one's `local` inputs merged with every live
/// claim. Also whether this device leads, and the kinds of device live.
pub(crate) fn merge(local: &Inputs, mine: &str, now: u64) -> Merged {
    let me = Claim::of(local, super::device().as_str());
    let s = state();
    let g = s.lock().unwrap_or_else(|e| e.into_inner());
    let others: Vec<(&str, &Claim)> =
        g.claims.iter().filter(|(slot, h)| h.expires_ms > now && !h.claim.off && *slot != mine).map(|(s, h)| (s.as_str(), &h.claim)).collect();
    merge_claims(local, &me, mine, &others)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Merged {
    pub inputs: Inputs,
    pub lead: bool,
    /// Each kind once: in use before Away, then the most recently picked up first.
    pub devs: Vec<String>,
    /// Another device is live.
    pub siblings: bool,
}

pub(crate) fn merge_claims(local: &Inputs, me: &Claim, mine: &str, others: &[(&str, &Claim)]) -> Merged {
    let mut all: Vec<(&str, &Claim)> = Vec::with_capacity(others.len() + 1);
    all.push((mine, me));
    all.extend_from_slice(others);
    // Most recently back in use first: its activity wins where two devices have one.
    all.sort_by(|a, b| b.1.woke.cmp(&a.1.woke).then_with(|| b.0.cmp(a.0)));
    let lead = all.iter().max_by(|a, b| rank(a.1, a.0).cmp(&rank(b.1, b.0))).is_none_or(|(slot, _)| *slot == mine);
    let inputs = Inputs {
        // Away only when every device is: one in use keeps the account Online.
        idle: all.iter().all(|(_, c)| c.away()),
        background: local.background,
        since_ms: all.iter().map(|(_, c)| c.since).filter(|s| *s > 0).min().unwrap_or(local.since_ms),
        woke_ms: local.woke_ms,
        dm_call: all.iter().any(|(_, c)| c.call),
        voice: all.iter().find_map(|(_, c)| c.voice.clone()),
        playing: all.iter().find_map(|(_, c)| {
            c.playing.as_ref().map(|p| Playing { activity: p.activity.clone(), topic: p.topic.clone(), app_id: p.app.clone() })
        }),
        // A track playing beats one paused elsewhere.
        listening: all
            .iter()
            .filter_map(|(_, c)| c.listening.as_ref())
            .min_by_key(|t| matches!(t, Activity::Listening { paused: true, .. }))
            .cloned(),
        devs: Vec::new(),
    };
    // Stable: `all` is already most recent first.
    all.sort_by_key(|(_, c)| c.away());
    let mut devs: Vec<String> = Vec::new();
    for (_, c) in &all {
        if !c.dev.is_empty() && !devs.contains(&c.dev) {
            devs.push(c.dev.clone());
        }
    }
    Merged { inputs, lead, devs, siblings: !others.is_empty() }
}

/// The own-devices seed, when settings are synced.
pub(crate) fn seed() -> Option<Seed> {
    Some(super::config::load()?.root_key()?.own_seed())
}

/// This device's claim for day `day`.
pub(crate) fn claim_event(seed: &Seed, day: u64, slot: &str, claim: &Claim, now_s: u64, ttl: u64) -> Result<Event, String> {
    let json = serde_json::to_vec(claim).map_err(|e| e.to_string())?;
    if json.len() > wire::MAX_PLAINTEXT {
        return Err(wire::OVER_CAP.into());
    }
    let view = seed.view();
    let sealed = wire::seal(&view.content_key(day), &json)?;
    use crate::event_ext::FinalizeOnClock;
    EventBuilder::new(Kind::Custom(wire::KIND), sealed)
        .tag(Tag::identifier(slot))
        .tag(Tag::expiration(Timestamp::from_secs(now_s + ttl)))
        .custom_created_at(Timestamp::from_secs(now_s))
        .finalize_on_clock(&seed.day_keys(day))
        .map_err(|e| e.to_string())
}

/// Take a claim from a relay. True when what the account's devices say changed.
pub(crate) fn ingest(ev: &Event, view: &ViewKey, mine: &str) -> bool {
    if ev.kind.as_u16() != wire::KIND || ev.content.len() > wire::MAX_CONTENT_B64 {
        return false;
    }
    let now = now_ms();
    let days = keys::watch_days(now / 1000);
    let Some(day) = days.iter().find(|d| view.pubkey(*d) == ev.pubkey) else { return false };
    let slot = ev.tags.identifier().unwrap_or_default();
    if slot.is_empty() || slot.len() > 32 || slot == mine {
        return false;
    }
    let Some(exp) = wire::expiration(ev) else { return false };
    if exp * 1000 <= now {
        return false;
    }
    let created = ev.created_at.as_secs();
    let s = state();
    let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
    if g.claims.get(slot.as_str()).is_some_and(|h| created < h.created) {
        return false;
    }
    let Some(plain) = wire::open(&view.content_key(day), &ev.content) else { return false };
    let Some(claim) = Claim::parse(&plain) else { return false };
    let expires_ms = (now + wire::EXPIRY_SECS * 1000).min(exp * 1000);
    let changed = g.claims.get(slot.as_str()).is_none_or(|h| h.claim != claim);
    g.claims.insert(slot.to_string(), Held { claim, created, expires_ms });
    changed
}

/// Whether any other device's claim is live now.
pub(crate) fn any_live(mine: &str) -> bool {
    let now = now_ms();
    let s = state();
    let g = s.lock().unwrap_or_else(|e| e.into_inner());
    g.claims.iter().any(|(slot, h)| slot != mine && h.expires_ms > now && !h.claim.off)
}

pub(super) fn start() {
    super::spawn(run());
}

/// Follow the account's own claims: stored ones first, then live.
async fn run() {
    let Some(client) = super::pub_client().await else { return };
    let mine = super::store::with(|s| s.slot.clone());
    let listener = client.clone();
    let mine_l = mine.clone();
    super::spawn(async move {
        let mut notes = listener.notifications();
        while let Some(n) = futures_util::StreamExt::next(&mut notes).await {
            if crate::db::session_stopped() {
                break;
            }
            let ClientNotification::Event { event, .. } = n else { continue };
            if event.kind.as_u16() != wire::KIND {
                continue;
            }
            let Some(view) = seed().map(|s| s.view()) else { continue };
            if ingest(&event, &view, &mine_l) {
                super::publish::self_changed();
                super::publish::wake();
            }
        }
    });
    let wake = super::waker::<Wake>();
    while super::started() && !crate::db::session_stopped() {
        if let Some(view) = seed().map(|s| s.view()) {
            let authors: Vec<PublicKey> = keys::watch_days(now_secs()).iter().map(|d| view.pubkey(d)).collect();
            let due = {
                let s = state();
                let g = s.lock().unwrap_or_else(|e| e.into_inner());
                g.subscribed.as_ref().is_none_or(|(a, at)| *a != authors || now_ms() >= at + RESUB_EVERY.as_millis() as u64)
            };
            if due {
                let id = SubscriptionId::new(SUB);
                let _ = client.unsubscribe(&id).await;
                let filter = Filter::new().kind(Kind::Custom(wire::KIND)).authors(authors.clone());
                if let Err(e) = client.subscribe(filter).with_id(id).await {
                    crate::log_debug!("[Presence] own claims subscription failed: {e}");
                }
                let s = state();
                s.lock().unwrap_or_else(|e| e.into_inner()).subscribed = Some((authors, now_ms()));
            }
        }
        let _ = crate::rt::time::timeout(Duration::from_secs(60), wake.notified()).await;
    }
}

/// Re-subscribe now: the phone is back from the background, or the settings arrived.
pub(crate) fn resubscribe() {
    {
        let s = state();
        s.lock().unwrap_or_else(|e| e.into_inner()).subscribed = None;
    }
    wake();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claim(dev: &str, woke: u64) -> Claim {
        Claim { dev: dev.into(), since: 100 + woke, woke, ..Default::default() }
    }

    fn track(title: &str, paused: bool) -> Activity {
        Activity::Listening {
            title: title.into(),
            artist: None,
            album: None,
            dur: 1,
            anchor: 0,
            pos: 0,
            paused,
            art: None,
            src: None,
            player: None,
            link: None,
        }
    }

    fn game() -> ClaimPlaying {
        ClaimPlaying {
            activity: Activity::Playing {
                name: "Snek".into(),
                app: None,
                store: None,
                details: None,
                state: None,
                start: None,
                end: None,
                party: None,
                loc: None,
                join: None,
                steam: None,
                sid: None,
            },
            topic: Some("t".into()),
            app: "sha".into(),
        }
    }

    #[test]
    fn a_game_on_the_desktop_shows_on_the_phone() {
        let phone = Inputs { since_ms: 50, woke_ms: 50, ..Default::default() };
        let me = Claim::of(&phone, "phone");
        let desk = Claim { playing: Some(game()), ..claim("desktop", 10) };
        let m = merge_claims(&phone, &me, "p", &[("d", &desk)]);
        assert!(m.inputs.playing.is_some(), "the desktop's game is the account's");
        assert!(!m.lead, "the device with the activity publishes it");
        assert_eq!(m.devs, vec!["phone".to_string(), "desktop".to_string()], "the one picked up last first");
        assert_eq!(m.inputs.since_ms, 50);
    }

    #[test]
    fn away_only_when_every_device_is() {
        let local = Inputs { idle: true, ..Default::default() };
        let me = Claim::of(&local, "desktop");
        let phone = claim("phone", 5);
        assert!(!merge_claims(&local, &me, "a", &[("b", &phone)]).inputs.idle);
        let asleep = Claim { bg: true, ..phone };
        assert!(merge_claims(&local, &me, "a", &[("b", &asleep)]).inputs.idle);
    }

    #[test]
    fn the_device_in_hand_is_listed_first() {
        let order = |me: &Claim, others: &[(&str, &Claim)]| merge_claims(&Inputs::default(), me, "a", others).devs.join(" ");
        let deck = claim("handheld", 20);
        let desk = claim("desktop", 10);
        assert_eq!(order(&desk, &[("b", &deck)]), "handheld desktop", "picked up since the desktop was");
        // A game left running doesn't keep an unused device in front.
        let left = Claim { idle: true, playing: Some(game()), ..claim("desktop", 30) };
        assert_eq!(order(&deck, &[("b", &left)]), "handheld desktop");
        let asleep = Claim { idle: true, ..deck.clone() };
        assert_eq!(order(&asleep, &[("b", &Claim { idle: true, ..desk })]), "handheld desktop", "all Away: the last one used first");
        assert_eq!(order(&left, &[("b", &claim("desktop", 5)), ("c", &deck)]), "handheld desktop", "each kind once, by its best device");
    }

    #[test]
    fn every_device_elects_the_same_leader() {
        let a = claim("desktop", 10);
        let b = claim("phone", 20);
        let c = Claim { bg: true, ..claim("phone", 30) };
        let lead_of = |me: (&str, &Claim), others: &[(&str, &Claim)]| merge_claims(&Inputs::default(), me.1, me.0, others).lead;
        assert!(!lead_of(("a", &a), &[("b", &b), ("c", &c)]));
        assert!(lead_of(("b", &b), &[("a", &a), ("c", &c)]), "foreground, most recently back in use");
        assert!(!lead_of(("c", &c), &[("a", &a), ("b", &b)]), "a backgrounded phone never leads a live desktop");
        assert!(lead_of(("a", &a), &[]), "alone, a device leads");
    }

    #[test]
    fn a_playing_track_beats_a_paused_one() {
        let local = Inputs { listening: Some(track("Paused", true)), woke_ms: 99, ..Default::default() };
        let me = Claim::of(&local, "desktop");
        let phone = Claim { listening: Some(track("Live", false)), ..claim("phone", 1) };
        let m = merge_claims(&local, &me, "a", &[("b", &phone)]);
        assert!(matches!(m.inputs.listening, Some(Activity::Listening { ref title, .. }) if title == "Live"));
    }

    #[test]
    fn claims_round_trip_only_under_the_own_seed() {
        let root = keys::Root::generate();
        let seed = root.own_seed();
        let view = seed.view();
        let c = Claim { playing: Some(game()), voice: Some("v".into()), ..claim("desktop", 7) };
        let now_s = now_secs();
        let day = keys::day_of(now_s);
        let ev = claim_event(&seed, day, "other", &c, now_s, wire::EXPIRY_SECS).unwrap();
        assert!(!ingest(&ev, &view, "other"), "a device's own claim is never a sibling");
        assert!(ingest(&ev, &view, "mine"));
        assert!(!ingest(&ev, &view, "mine"), "a repeat changes nothing");
        assert!(any_live("mine"));
        let contacts = root.seed(keys::Audience::Contacts, 0).view();
        assert!(!ingest(&ev, &contacts, "x"), "a grantee's key reads no claim");
        assert_ne!(contacts.pubkey(day), view.pubkey(day));
    }
}

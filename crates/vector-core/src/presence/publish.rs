//! This device's slots: one per active audience, re-signed every 5 minutes with a 12-minute
//! expiry, and at once (rate-limited to one per 4 s) when what they say changes.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nostr_sdk::prelude::*;

use super::config::{Config, Manual};
use super::keys::{Audience, Seed};
use super::wire::{self, Activity, Content, St};
use super::{now_ms, now_secs};

pub const HEARTBEAT: Duration = Duration::from_secs(5 * 60);
/// At most one publish per slot this often; the latest state wins.
pub const MIN_GAP_MS: u64 = 4_000;
/// How often polled inputs (the voice channel) are read.
const POLL: Duration = Duration::from_secs(15);
/// A paused track counts as stopped after this long.
const PAUSED_STOPS_MS: u64 = 10 * 60 * 1000;

/// The Mini App being played.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Playing {
    pub activity: Activity,
    /// The instance's realtime topic, hashed per viewer key into `loc`.
    pub topic: Option<String>,
    /// For the per-app privacy switch.
    pub app_id: String,
}

/// What the device reports, before the audience filters it.
#[derive(Clone, Debug, Default)]
pub struct Inputs {
    pub idle: bool,
    pub background: bool,
    pub playing: Option<Playing>,
    pub listening: Option<Activity>,
    pub voice: Option<String>,
    /// In a one-to-one call.
    pub dm_call: bool,
    pub since_ms: u64,
}

#[derive(Default)]
struct SlotState {
    /// The key last published under: (seed bytes, day).
    under: Option<([u8; 32], u64)>,
    content: Option<Content>,
    n: u64,
    last_ms: u64,
}

#[derive(Default)]
struct State {
    inputs: Inputs,
    slots: HashMap<Audience, SlotState>,
    /// Keys whose slot must be replaced with a short expiry once their grace is up: (audience,
    /// seed, day, due ms).
    retire: Vec<(Audience, [u8; 32], u64, u64)>,
}

struct Key;
struct Wake;

fn state() -> Arc<Mutex<State>> {
    crate::db::current_session().scoped::<Key, _>()
}

pub(crate) fn wake() {
    super::waker::<Wake>().notify_one();
}

/// Change the inputs and publish what that changes.
pub(crate) fn update(f: impl FnOnce(&mut Inputs)) {
    {
        let s = state();
        let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut g.inputs);
    }
    self_changed();
    wake();
}

#[cfg(test)]
pub(crate) fn inputs() -> Inputs {
    state().lock().unwrap_or_else(|e| e.into_inner()).inputs.clone()
}

/// Tell the UI this account's own presence moved, so its own dot and activity redraw.
pub(crate) fn self_changed() {
    crate::traits::emit_event_json("presence_self", serde_json::json!({}));
}

/// This account's presence as its Contacts see it: nothing at all while Invisible.
pub fn my_view() -> super::View {
    let Some(cfg) = super::config::load() else { return super::View::default() };
    let inputs = state().lock().unwrap_or_else(|e| e.into_inner()).inputs.clone();
    let now = now_ms();
    let Some(st) = status_of(&cfg, &inputs, now / 1000) else {
        return super::View { known: true, ..Default::default() };
    };
    let any = |r: super::config::Reach| r.contacts || r.communities;
    let mut act = Vec::new();
    if let Some(p) = inputs.playing.as_ref().filter(|p| any(cfg.act.playing) && !cfg.apps_off.contains(&p.app_id)) {
        act.push(p.activity.clone());
    }
    if let Some(track) = inputs.listening.as_ref().filter(|_| any(cfg.act.listening)) {
        act.push(track.clone());
    }
    let voice = inputs.voice.as_ref().filter(|_| any(cfg.act.voice)).map(|ch| super::watch::VoiceAt {
        community_id: None,
        channel_id: Some(ch.clone()),
    });
    super::View {
        known: true,
        st: Some(st),
        mobile: super::device() == super::Device::Phone,
        devices: if cfg.hide_device { Vec::new() } else { vec![super::device().as_str().to_string()] },
        act,
        voice,
        call: inputs.dm_call && any(cfg.act.dm_call),
        since: Some(inputs.since_ms),
    }
}

pub(super) fn start() {
    {
        let s = state();
        let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
        g.inputs.since_ms = now_ms();
    }
    super::spawn(run());
}

#[cfg(feature = "calls")]
fn voice_channel() -> Option<String> {
    crate::calls::voice::snapshot().map(|v| v.channel_id)
}

#[cfg(not(feature = "calls"))]
fn voice_channel() -> Option<String> {
    None
}

#[cfg(feature = "calls")]
fn in_dm_call() -> bool {
    use crate::calls::session::Phase;
    crate::calls::session::snapshot().is_some_and(|c| matches!(c.phase, Phase::Connecting | Phase::Active))
}

#[cfg(not(feature = "calls"))]
fn in_dm_call() -> bool {
    false
}

/// The status this device shows, or none for Invisible.
pub fn status_of(c: &Config, inputs: &Inputs, now_secs: u64) -> Option<St> {
    match c.status_at(now_secs) {
        Manual::Invisible => None,
        Manual::Dnd => Some(St::Dnd),
        Manual::Idle => Some(St::Idle),
        Manual::Auto if inputs.idle || inputs.background => Some(St::Idle),
        Manual::Auto => Some(St::Online),
    }
}

/// What audience `a` is told, under the view key it reads with, on `day`.
pub fn content_for(c: &Config, inputs: &Inputs, a: Audience, view: &super::keys::ViewKey, day: u64, now: u64) -> Option<Content> {
    let st = status_of(c, inputs, now / 1000)?;
    let mut content = Content {
        v: 1,
        st: Some(st),
        dev: (!c.hide_device).then(|| super::device().as_str().to_string()),
        since: Some(inputs.since_ms),
        ..Default::default()
    };
    if a == Audience::Dot {
        return Some(content);
    }
    let reach = |r: super::config::Reach| if a == Audience::Contacts { r.contacts } else { r.communities };
    if reach(c.act.voice) {
        content.voice = inputs.voice.as_deref().map(|ch| view.scoped(ch, day));
    }
    content.call = inputs.dm_call && reach(c.act.dm_call);
    if let Some(p) = inputs.playing.as_ref().filter(|p| reach(c.act.playing) && !c.apps_off.contains(&p.app_id)) {
        let mut act = p.activity.clone();
        if let Activity::Playing { loc, join, .. } = &mut act {
            *loc = p.topic.as_deref().map(|t| view.scoped(t, day));
            if loc.is_none() {
                *join = None;
            }
        }
        content.act.push(act);
    }
    if let Some(track @ Activity::Listening { paused, anchor, player, .. }) = inputs.listening.as_ref() {
        let stopped = *paused && now.saturating_sub(*anchor) > PAUSED_STOPS_MS;
        let removed = player.as_ref().is_some_and(|p| c.players_off.contains(p));
        if reach(c.act.listening) && !stopped && !removed {
            content.act.push(track.clone());
        }
    }
    Some(content)
}

/// Which audiences this account publishes to now.
fn active(c: &Config) -> Vec<Audience> {
    let mut out = vec![Audience::Contacts];
    let held = super::cards::held_ids();
    if held.iter().any(|id| c.show_for(id) == super::Show::Show) {
        out.push(Audience::Communities);
    }
    if held.iter().any(|id| c.show_for(id) == super::Show::Dot) {
        out.push(Audience::Dot);
    }
    out
}

async fn send(client: &Client, ev: &Event) {
    let relays = super::home_relays().await;
    if let Err(e) = crate::transport_aware(client.send_event(ev)).to(relays).await {
        crate::log_debug!("[Presence] publish failed: {e}");
    }
}

fn gone(seed: &Seed, day: u64, slot: &str, n: u64, now_s: u64) -> Option<Event> {
    let content = Content { v: 1, off: true, ..Default::default() };
    wire::slot_event(&seed.day_keys(day), &seed.view(), day, slot, n, &content, now_s, wire::GONE_SECS).ok()
}

/// One pass: publish what is due, and say when the next thing falls due.
async fn tick(client: &Client) -> Duration {
    let Some(cfg) = super::config::ensure() else {
        // A read that failed at boot leaves the document unhydrated: nothing mints a root, so
        // nothing publishes or grants, until it is read again.
        if !crate::synced_prefs::is_hydrated(crate::synced_prefs::Pref::Presence) {
            if let Some(main) = crate::state::nostr_client() {
                crate::synced_prefs::hydrate_one(&main, crate::synced_prefs::Pref::Presence).await;
            }
            if super::config::ensure().is_some() {
                super::config_changed();
                return Duration::from_millis(250);
            }
            return Duration::from_secs(30);
        }
        return Duration::from_secs(5);
    };
    let slot = super::store::with(|s| s.slot.clone());
    let voice = voice_channel();
    let dm_call = in_dm_call();
    let now = now_ms();
    let now_s = now / 1000;
    let mut next = HEARTBEAT;
    let mut out: Vec<Event> = Vec::new();
    {
        let s = state();
        let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
        if g.inputs.voice != voice || g.inputs.dm_call != dm_call {
            g.inputs.voice = voice;
            g.inputs.dm_call = dm_call;
            self_changed();
        }
        let inputs = g.inputs.clone();
        let active = active(&cfg);
        let invisible = status_of(&cfg, &inputs, now_s).is_none();
        for a in super::Audience::ALL {
            let Some(seed) = cfg.seed(a) else { continue };
            let day = seed.publish_day(now_s);
            let slot_state = g.slots.entry(a).or_default();
            let live = active.contains(&a) && !invisible;
            if !live {
                // Leaving an audience (or going Invisible): replace the slot once, then stay quiet.
                if let Some((bytes, d)) = slot_state.under.take() {
                    slot_state.n += 1;
                    out.extend(gone(&Seed::from_bytes(bytes), d, &slot, slot_state.n, now_s));
                    slot_state.content = None;
                }
                continue;
            }
            let view = seed.view();
            let content = content_for(&cfg, &inputs, a, &view, day, now);
            let key_moved = slot_state.under != Some((*seed.as_bytes(), day));
            let changed = slot_state.content != content;
            let heartbeat_due = !inputs.background && now >= slot_state.last_ms + HEARTBEAT.as_millis() as u64;
            if !(key_moved || changed || heartbeat_due) {
                next = next.min(Duration::from_millis((slot_state.last_ms + HEARTBEAT.as_millis() as u64).saturating_sub(now)));
                continue;
            }
            // The latest state wins; a heartbeat never stacks on a pending change.
            let gap_left = (slot_state.last_ms + MIN_GAP_MS).saturating_sub(now);
            if gap_left > 0 && !key_moved {
                next = next.min(Duration::from_millis(gap_left));
                continue;
            }
            if let Some(old) = slot_state.under.filter(|(b, _)| b != seed.as_bytes()) {
                // A new generation: the old key's slot goes once the envelope has had time to land.
                g.retire.push((a, old.0, old.1, now + super::reseed::GRACE.as_millis() as u64));
            }
            let slot_state = g.slots.entry(a).or_default();
            if changed || key_moved {
                slot_state.n += 1;
            }
            let Some(content) = content else { continue };
            match build_slot(&seed, &view, day, &slot, slot_state.n, &content, now_s) {
                Ok(ev) => out.push(ev),
                Err(e) => crate::log_warn!("[Presence] building a slot failed: {e}"),
            }
            slot_state.under = Some((*seed.as_bytes(), day));
            slot_state.content = Some(content);
            slot_state.last_ms = now;
        }
        let retire = std::mem::take(&mut g.retire);
        for (a, bytes, day, due) in retire {
            if due <= now {
                let n = g.slots.get(&a).map(|s| s.n + 1).unwrap_or(1);
                out.extend(gone(&Seed::from_bytes(bytes), day, &slot, n, now_s));
            } else {
                next = next.min(Duration::from_millis(due - now));
                g.retire.push((a, bytes, day, due));
            }
        }
    }
    for ev in &out {
        send(client, ev).await;
    }
    next.max(Duration::from_millis(250))
}

/// A slot for `content`; one too big for the cap drops its activities rather than going unsent,
/// so the dot stays live whatever an app put in its details.
fn build_slot(seed: &Seed, view: &super::keys::ViewKey, day: u64, slot: &str, n: u64, content: &Content, now_s: u64) -> Result<Event, String> {
    let build = |c: &Content| wire::slot_event(&seed.day_keys(day), view, day, slot, n, c, now_s, wire::EXPIRY_SECS);
    let Err(e) = build(content) else { return build(content) };
    if content.act.is_empty() {
        return Err(e);
    }
    crate::log_warn!("[Presence] {e}: sent without activities");
    build(&Content { act: Vec::new(), ..content.clone() })
}

async fn run() {
    let Some(client) = super::pub_client().await else { return };
    let wake = super::waker::<Wake>();
    while super::started() && !crate::db::session_stopped() {
        super::settled().await;
        let due = tick(&client).await;
        let wait = due.min(POLL);
        let _ = crate::rt::time::timeout(wait, wake.notified()).await;
    }
}

/// Replace every live slot with a 30 s expiry and wait (briefly) for the relays to take it.
pub(super) async fn go_offline() {
    let Some(client) = super::pub_client().await else { return };
    let slot = super::store::with(|s| s.slot.clone());
    let now_s = now_secs();
    let evs: Vec<Event> = {
        let s = state();
        let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
        g.slots
            .values_mut()
            .filter_map(|st| {
                let (bytes, day) = st.under.take()?;
                st.n += 1;
                st.content = None;
                gone(&Seed::from_bytes(bytes), day, &slot, st.n, now_s)
            })
            .collect()
    };
    crate::log_debug!("[Presence] going offline: {} slots", evs.len());
    let relays = super::home_relays().await;
    let sends = evs.iter().map(|ev| async { crate::transport_aware(client.send_event(ev)).to(relays.clone()).await });
    let _ = crate::rt::time::timeout(Duration::from_secs(3), futures_util::future::join_all(sends)).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presence::config::Reach;

    /// Online is the automatic mode: only it turns Away when idle and back on input. A chosen
    /// Away, Do Not Disturb or Invisible stays put whatever the input does.
    /// An app's oversized text is capped before it's sent, and a slot over the size cap still
    /// goes out, without its activities, so the device never reads offline over it.
    #[test]
    fn oversized_activities_degrade_not_silence() {
        let big = "x".repeat(3000);
        let capped = Activity::Playing {
            name: big.clone(),
            app: None,
            store: None,
            details: Some(big.clone()),
            state: Some(big.clone()),
            start: Some(u64::MAX),
            end: Some(1),
            party: Some([9, 4]),
            loc: None,
            join: None,
        }
        .sanitized()
        .unwrap();
        let Activity::Playing { name, details, start, end, party, .. } = &capped else { unreachable!() };
        assert!(name.chars().count() <= 64 && details.as_ref().unwrap().chars().count() <= 64);
        assert_eq!((*start, *end, *party), (None, Some(1), None));

        let seed = crate::presence::keys::Root::generate().seed(Audience::Contacts, 0);
        let view = seed.view();
        // Even unsanitised, a slot over 2 KB is sent bare rather than not at all.
        let raw = Activity::Listening {
            title: big.clone(),
            artist: None,
            album: None,
            dur: 1,
            anchor: 0,
            pos: 0,
            paused: false,
            art: None,
            src: None,
            player: None,
            link: None,
        };
        let content = Content { v: 1, st: Some(St::Online), act: vec![raw], ..Default::default() };
        let ev = build_slot(&seed, &view, 3, "slot", 1, &content, 1_000).expect("degrades, still sends");
        let plain = wire::open(&view.content_key(3), &ev.content).unwrap();
        let back = Content::parse(&plain).unwrap();
        assert_eq!(back.st, Some(St::Online));
        assert!(back.act.is_empty());
    }

    #[test]
    fn a_hidden_device_kind_is_never_sent() {
        let seed = crate::presence::keys::Root::generate().seed(Audience::Contacts, 0);
        let view = seed.view();
        let shown = Config::fresh();
        let hidden = Config { hide_device: true, ..shown.clone() };
        let inputs = Inputs::default();
        assert!(content_for(&shown, &inputs, Audience::Contacts, &view, 1, 0).unwrap().dev.is_some());
        for a in [Audience::Contacts, Audience::Communities, Audience::Dot] {
            assert_eq!(content_for(&hidden, &inputs, a, &view, 1, 0).unwrap().dev, None);
        }
    }

    #[test]
    fn only_online_follows_idle() {
        let idle = Inputs { idle: true, ..Default::default() };
        let busy = Inputs::default();
        let with = |m: Manual| Config { status: m, ..Config::fresh() };
        assert_eq!(status_of(&with(Manual::Auto), &busy, 0), Some(St::Online));
        assert_eq!(status_of(&with(Manual::Auto), &idle, 0), Some(St::Idle));
        for inputs in [&busy, &idle] {
            assert_eq!(status_of(&with(Manual::Idle), inputs, 0), Some(St::Idle));
            assert_eq!(status_of(&with(Manual::Dnd), inputs, 0), Some(St::Dnd));
            assert_eq!(status_of(&with(Manual::Invisible), inputs, 0), None);
        }
    }

    fn playing() -> Playing {
        Playing {
            activity: Activity::Playing {
                name: "Chess".into(),
                app: Some("sha".into()),
                store: None,
                details: None,
                state: None,
                start: Some(1),
                end: None,
                party: None,
                loc: None,
                join: Some("members".into()),
            },
            topic: Some("topic".into()),
            app_id: "sha".into(),
        }
    }

    #[test]
    fn audiences_see_only_what_they_are_allowed() {
        let mut c = Config::fresh();
        let view = c.seed(Audience::Contacts).unwrap().view();
        let inputs = Inputs { playing: Some(playing()), voice: Some("chan".into()), ..Default::default() };
        let full = content_for(&c, &inputs, Audience::Contacts, &view, 3, 10_000).unwrap();
        assert_eq!(full.st, Some(St::Online));
        assert_eq!(full.act.len(), 1);
        assert_eq!(full.voice, Some(view.scoped("chan", 3)));
        let Activity::Playing { loc, .. } = &full.act[0] else { panic!() };
        assert_eq!(loc.as_deref(), Some(view.scoped("topic", 3).as_str()));

        let dot = content_for(&c, &inputs, Audience::Dot, &view, 3, 10_000).unwrap();
        assert!(dot.act.is_empty() && dot.voice.is_none());

        c.act.playing = Reach { contacts: true, communities: false };
        assert!(content_for(&c, &inputs, Audience::Communities, &view, 3, 10_000).unwrap().act.is_empty());
        c.apps_off.insert("sha".into());
        assert!(content_for(&c, &inputs, Audience::Contacts, &view, 3, 10_000).unwrap().act.is_empty());
    }

    #[test]
    fn listening_stays_off_until_turned_on() {
        let mut c = Config::fresh();
        let view = c.seed(Audience::Contacts).unwrap().view();
        let track = Activity::Listening { title: "T".into(), artist: None, album: None, dur: 1, anchor: 0, pos: 0, paused: false, art: None, src: None, player: Some("com.spotify.client".into()), link: None };
        let inputs = Inputs { listening: Some(track), ..Default::default() };
        assert!(content_for(&c, &inputs, Audience::Contacts, &view, 1, 5).unwrap().act.is_empty());
        c.act.listening.contacts = true;
        assert_eq!(content_for(&c, &inputs, Audience::Contacts, &view, 1, 5).unwrap().act.len(), 1);
        c.players_off.insert("com.spotify.client".into());
        assert!(content_for(&c, &inputs, Audience::Contacts, &view, 1, 5).unwrap().act.is_empty());
    }

    #[test]
    fn statuses_follow_the_picker_and_idle() {
        let mut c = Config::fresh();
        let idle = Inputs { idle: true, ..Default::default() };
        assert_eq!(status_of(&c, &idle, 0), Some(St::Idle));
        c.status = Manual::Dnd;
        assert_eq!(status_of(&c, &idle, 0), Some(St::Dnd));
        c.status = Manual::Invisible;
        assert_eq!(status_of(&c, &idle, 0), None);
    }
}

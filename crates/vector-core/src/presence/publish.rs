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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inputs {
    pub idle: bool,
    pub background: bool,
    pub playing: Option<Playing>,
    pub listening: Option<Activity>,
    pub voice: Option<String>,
    /// In a one-to-one call.
    pub dm_call: bool,
    pub since_ms: u64,
    /// When this device was last picked up: after a pause, from idle, or the background (ms).
    pub woke_ms: u64,
    /// Every kind of device the account is live on, the one in use first; empty for this one alone.
    pub devs: Vec<String>,
}

#[derive(Default)]
struct SlotState {
    /// The key last published under: (seed bytes, day).
    under: Option<([u8; 32], u64)>,
    content: Option<Content>,
    last_ms: u64,
}

#[derive(Default)]
struct State {
    inputs: Inputs,
    slots: HashMap<Audience, SlotState>,
    /// Keys whose slot must be replaced with a short expiry once their grace is up: (audience,
    /// seed, day, due ms).
    retire: Vec<(Audience, [u8; 32], u64, u64)>,
    /// This device's claim to the account's other devices: (day, claim, last sent ms).
    claim: Option<(u64, super::siblings::Claim, u64)>,
    /// The account's merged state as last drawn, so a sibling's change redraws it once.
    merged: Option<super::siblings::Merged>,
    /// The public music status last sent, while leading: `None` inside is a cleared one.
    public_music: Option<Option<String>>,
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
pub(super) fn here() -> bool {
    let s = state();
    let g = s.lock().unwrap_or_else(|e| e.into_inner());
    !g.inputs.idle && !g.inputs.background
}

pub(crate) fn update(f: impl FnOnce(&mut Inputs)) {
    {
        let s = state();
        let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
        let away = g.inputs.idle || g.inputs.background;
        f(&mut g.inputs);
        if away && !(g.inputs.idle || g.inputs.background) {
            g.inputs.woke_ms = now_ms();
        }
    }
    self_changed();
    wake();
}

/// Somebody came back to this device after a pause, short of going idle.
pub(super) fn picked_up() {
    update(|i| i.woke_ms = now_ms());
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
    let now = now_ms();
    let local = state().lock().unwrap_or_else(|e| e.into_inner()).inputs.clone();
    let slot = super::store::with(|s| s.slot.clone());
    let merged = super::siblings::merge(&local, &slot, now);
    let inputs = merged.inputs;
    let Some(st) = status_of(&cfg, &inputs, now / 1000) else {
        return super::View { known: true, ..Default::default() };
    };
    let any = |r: super::config::Reach| r.contacts || r.communities;
    let mut act = Vec::new();
    if let Some(p) = inputs.playing.as_ref().filter(|p| any(cfg.act.playing) && !cfg.apps_off.contains(&p.app_id)) {
        let mut a = p.activity.clone();
        if let Activity::Playing { sid, join, .. } = &mut a {
            if !cfg.steam_profile {
                *sid = None;
                if join.as_deref() == Some("steam") {
                    *join = None;
                }
            }
        }
        act.push(a);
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
        mobile: !cfg.hide_device && !merged.devs.is_empty() && merged.devs.iter().all(|d| d == "phone"),
        devices: if cfg.hide_device { Vec::new() } else { merged.devs },
        act,
        voice,
        call: inputs.dm_call && any(cfg.act.dm_call),
        since: Some(inputs.since_ms),
        text: status_text(&cfg).map(|(t, _)| t),
        emoji: status_text(&cfg).map(|(_, e)| e).unwrap_or_default(),
    }
}

/// The custom status line as a slot carries it, with its emoji.
fn status_text(c: &Config) -> Option<(String, Vec<[String; 2]>)> {
    let txt = wire::clean(c.text.as_deref()?, wire::STATUS_TEXT_CAP);
    if txt.is_empty() {
        return None;
    }
    let emo = wire::status_emoji(&txt, c.text_emoji.iter().map(|t| [t.shortcode.clone(), t.url.clone()]));
    Some((txt, emo))
}

pub(super) fn start() {
    {
        let s = state();
        let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
        g.inputs.since_ms = now_ms();
        g.inputs.woke_ms = g.inputs.since_ms;
        g.inputs.playing = super::current_game();
    }
    super::spawn(run());
}

#[cfg(feature = "calls")]
fn voice_channel() -> Option<String> {
    crate::calls::voice::channel_snapshot().map(|v| v.channel_id)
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
        dev: (!c.hide_device).then(|| inputs.devs.first().cloned().unwrap_or_else(|| super::device().as_str().to_string())),
        devs: if c.hide_device || inputs.devs.len() < 2 { Vec::new() } else { inputs.devs.clone() },
        since: Some(inputs.since_ms),
        ..Default::default()
    };
    if a.is_dot() {
        return Some(content);
    }
    if let Some((txt, emo)) = status_text(c) {
        content.txt = Some(txt);
        content.emo = emo;
    }
    let reach = |r: super::config::Reach| if a == Audience::Contacts { r.contacts } else { r.communities };
    if reach(c.act.voice) {
        content.voice = inputs.voice.as_deref().map(|ch| view.scoped(ch, day));
    }
    content.call = inputs.dm_call && reach(c.act.dm_call);
    if let Some(p) = inputs.playing.as_ref().filter(|p| reach(c.act.playing) && !c.apps_off.contains(&p.app_id)) {
        let mut act = p.activity.clone();
        if let Activity::Playing { loc, join, sid, .. } = &mut act {
            *loc = p.topic.as_deref().map(|t| view.scoped(t, day));
            if !c.steam_profile {
                *sid = None;
            }
            let steam_join = join.as_deref() == Some("steam") && sid.is_some();
            if loc.is_none() && !steam_join {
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

/// Which audiences this account publishes to now. A Community not yet sorted counts as shared:
/// a slot reaches only those its key was handed to, and cards decide that.
fn active(c: &Config) -> Vec<Audience> {
    let mut out = vec![Audience::Contacts];
    let restricted = super::cards::restricted_ids();
    for id in super::cards::held_ids() {
        let dot = match c.show_for(&id) {
            super::Show::Show => false,
            super::Show::Dot => true,
            super::Show::Hide => continue,
        };
        let a = Audience::for_community(dot, restricted.contains(&id));
        if !out.contains(&a) {
            out.push(a);
        }
    }
    out
}

async fn send(client: &Client, ev: &Event) {
    let relays = super::home_relays().await;
    if let Err(e) = crate::transport_aware(client.send_event(ev)).to(relays).await {
        crate::log_debug!("[Presence] publish failed: {e}");
    }
}

/// The slot that replaces a key's last one. `rk`: the key was retired for a new generation.
fn gone(seed: &Seed, day: u64, n_salt: u64, now_s: u64, rk: bool) -> Option<Event> {
    let content = Content { v: 1, off: true, rk, ..Default::default() };
    let n = wire::content_n(&content) ^ n_salt;
    wire::slot_event(&seed.day_keys(day), &seed.view(), day, wire::ACCOUNT_D, n, &content, now_s, wire::GONE_SECS).ok()
}

/// This device's claim, when it changed or its heartbeat is due.
fn claim_due(g: &mut State, local: &Inputs, slot: &str, now: u64, next: &mut Duration) -> Option<Event> {
    let seed = super::siblings::seed()?;
    let now_s = now / 1000;
    let day = seed.publish_day(now_s);
    let claim = super::siblings::Claim::of(local, super::device().as_str());
    let (changed, last) = match &g.claim {
        Some((d, c, at)) => (*d != day || *c != claim, *at),
        None => (true, 0),
    };
    let heartbeat_due = !local.background && now >= last + HEARTBEAT.as_millis() as u64;
    if !changed && !heartbeat_due {
        *next = (*next).min(Duration::from_millis((last + HEARTBEAT.as_millis() as u64).saturating_sub(now)));
        return None;
    }
    let gap_left = (last + MIN_GAP_MS).saturating_sub(now);
    if gap_left > 0 {
        *next = (*next).min(Duration::from_millis(gap_left));
        return None;
    }
    let ev = super::siblings::claim_event(&seed, day, slot, &claim, now_s, wire::EXPIRY_SECS);
    g.claim = Some((day, claim, now));
    ev.map_err(|e| crate::log_warn!("[Presence] building the claim failed: {e}")).ok()
}

/// The public music status for `track`: the text, or empty for none.
fn public_music_text(cfg: &Config, track: Option<&Activity>, invisible: bool) -> Option<Option<String>> {
    if !cfg.music_public || !(cfg.act.listening.contacts || cfg.act.listening.communities) {
        return None;
    }
    let track = track.filter(|_| !invisible).filter(|t| match t {
        Activity::Listening { player: Some(p), .. } => !cfg.players_off.contains(p),
        _ => true,
    });
    Some(match track {
        Some(Activity::Listening { title, artist, paused: false, .. }) => Some(match artist {
            Some(a) => format!("{title} – {a}"),
            None => title.clone(),
        }),
        _ => None,
    })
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
                super::siblings::resubscribe();
                return Duration::from_millis(250);
            }
            return Duration::from_secs(30);
        }
        return Duration::from_secs(5);
    };
    crate::profile::sync::retire_public_statuses().await;
    let slot = super::store::with(|s| s.slot.clone());
    let voice = voice_channel();
    let dm_call = in_dm_call();
    let now = now_ms();
    let now_s = now / 1000;
    let mut next = HEARTBEAT;
    let mut out: Vec<Event> = Vec::new();
    let mut music: Option<(Option<String>, Option<Activity>)> = None;
    {
        let s = state();
        let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
        if g.inputs.voice != voice || g.inputs.dm_call != dm_call {
            g.inputs.voice = voice;
            g.inputs.dm_call = dm_call;
        }
        let local = g.inputs.clone();
        out.extend(claim_due(&mut g, &local, &slot, now, &mut next));
        let merged = super::siblings::merge(&local, &slot, now);
        if g.merged.as_ref() != Some(&merged) {
            g.merged = Some(merged.clone());
            self_changed();
        }
        let lead = merged.lead;
        let inputs = Inputs { devs: merged.devs, ..merged.inputs };
        let active = active(&cfg);
        let invisible = status_of(&cfg, &inputs, now_s).is_none();
        for a in super::Audience::ALL {
            let Some(seed) = cfg.seed(a) else { continue };
            let day = seed.publish_day(now_s);
            let slot_state = g.slots.entry(a).or_default();
            if !lead {
                // Another device speaks for the account and writes over this slot: nothing to clear.
                slot_state.under = None;
                slot_state.content = None;
                slot_state.last_ms = 0;
                continue;
            }
            if !active.contains(&a) || invisible {
                // Leaving an audience (or going Invisible): replace the slot once, then stay quiet.
                if let Some((bytes, d)) = slot_state.under.take() {
                    out.extend(gone(&Seed::from_bytes(bytes), d, 0, now_s, false));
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
            let Some(content) = content else { continue };
            match build_slot(&seed, &view, day, &content, now_s) {
                Ok(ev) => out.push(ev),
                Err(e) => crate::log_warn!("[Presence] building a slot failed: {e}"),
            }
            let slot_state = g.slots.entry(a).or_default();
            slot_state.under = Some((*seed.as_bytes(), day));
            slot_state.content = Some(content);
            slot_state.last_ms = now;
        }
        // Only the leader writes the account's public track, so two devices never fight over it.
        let want = public_music_text(&cfg, inputs.listening.as_ref(), invisible);
        if !lead || want.is_none() {
            g.public_music = None;
        } else if g.public_music != want {
            g.public_music = want.clone();
            music = want.map(|w| (w, inputs.listening.clone()));
        }
        let retire = std::mem::take(&mut g.retire);
        for (a, bytes, day, due) in retire {
            if due <= now {
                out.extend(gone(&Seed::from_bytes(bytes), day, a as u64 + 1, now_s, true));
            } else {
                next = next.min(Duration::from_millis(due - now));
                g.retire.push((a, bytes, day, due));
            }
        }
    }
    for ev in &out {
        send(client, ev).await;
    }
    if let Some((text, track)) = music {
        send_public_music(text, track, now_s).await;
    }
    next.max(Duration::from_millis(250))
}

/// NIP-38 `d=music`, so other Nostr clients show the track, expiring when it ends; empty clears it.
async fn send_public_music(text: Option<String>, track: Option<Activity>, now: u64) {
    let Some(client) = crate::state::nostr_client() else { return };
    let mut b = EventBuilder::new(Kind::Custom(30315), text.clone().unwrap_or_default()).tag(Tag::identifier("music"));
    if let (Some(_), Some(Activity::Listening { dur, pos, .. })) = (&text, &track) {
        if *dur > 0 {
            let left = dur.saturating_sub(*pos) / 1000;
            b = b.tag(Tag::expiration(Timestamp::from_secs(now + left + 5)));
        }
    }
    let b = b.tag(Tag::custom("client", ["vector"]));
    if let Err(e) = crate::signer::unprompted(crate::sign_and_send(&client, b)).await {
        crate::log_debug!("[Presence] public music status failed: {e}");
    }
}

/// A slot for `content`; one too big for the cap drops its activities rather than going unsent,
/// so the dot stays live whatever an app put in its details.
fn build_slot(seed: &Seed, view: &super::keys::ViewKey, day: u64, content: &Content, now_s: u64) -> Result<Event, String> {
    let build = |c: &Content| wire::slot_event(&seed.day_keys(day), view, day, wire::ACCOUNT_D, wire::content_n(c), c, now_s, wire::EXPIRY_SECS);
    let Err(e) = build(content) else { return build(content) };
    if !content.act.is_empty() {
        crate::log_warn!("[Presence] {e}: sent without activities");
        let lean = Content { act: Vec::new(), ..content.clone() };
        if let Ok(ev) = build(&lean) {
            return Ok(ev);
        }
    }
    if content.emo.is_empty() {
        return Err(e);
    }
    build(&Content { act: Vec::new(), emo: Vec::new(), ..content.clone() })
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

/// Replace every live slot with a 30 s expiry and wait (briefly) for the relays to take it. While
/// another of the account's devices is live, it takes the account's slot over instead.
pub(super) async fn go_offline() {
    let Some(client) = super::pub_client().await else { return };
    let slot = super::store::with(|s| s.slot.clone());
    let siblings = super::siblings::any_live(&slot);
    let now_s = now_secs();
    let mut evs: Vec<Event> = {
        let s = state();
        let mut g = s.lock().unwrap_or_else(|e| e.into_inner());
        let mut evs: Vec<Event> = g
            .slots
            .values_mut()
            .filter_map(|st| {
                let (bytes, day) = st.under.take()?;
                st.content = None;
                if siblings { None } else { gone(&Seed::from_bytes(bytes), day, 0, now_s, false) }
            })
            .collect();
        if g.claim.take().is_some() {
            if let Some(seed) = super::siblings::seed() {
                let off = super::siblings::Claim { off: true, ..Default::default() };
                evs.extend(super::siblings::claim_event(&seed, seed.publish_day(now_s), &slot, &off, now_s, wire::GONE_SECS).ok());
            }
        }
        evs
    };
    crate::log_debug!("[Presence] going offline: {} events", evs.len());
    let relays = super::home_relays().await;
    let sends = evs.drain(..).map(|ev| {
        let relays = relays.clone();
        let client = client.clone();
        async move { crate::transport_aware(client.send_event(&ev)).to(relays).await }
    });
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
            steam: None,
            sid: None,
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
        let ev = build_slot(&seed, &view, 3, &content, 1_000).expect("degrades, still sends");
        let plain = wire::open(&view.content_key(3), &ev.content).unwrap();
        let back = Content::parse(&plain).unwrap();
        assert_eq!(back.st, Some(St::Online));
        assert!(back.act.is_empty());
    }

    #[test]
    fn the_status_line_reaches_full_audiences_only_and_unset_sends_none() {
        let seed = crate::presence::keys::Root::generate().seed(Audience::Contacts, 0);
        let view = seed.view();
        let tag = |c: &str| crate::types::EmojiTag { shortcode: c.into(), url: format!("https://e.x/{c}.png") };
        let cfg = Config { text: Some("brb  :cat:\n coffee".into()), text_emoji: vec![tag("cat"), tag("dog")], ..Config::fresh() };
        let inputs = Inputs::default();
        let full = content_for(&cfg, &inputs, Audience::Contacts, &view, 1, 0).unwrap();
        assert_eq!(full.txt.as_deref(), Some("brb :cat: coffee"));
        assert_eq!(full.emo, vec![["cat".to_string(), "https://e.x/cat.png".to_string()]], "only emoji the line names");
        assert_eq!(content_for(&cfg, &inputs, Audience::Communities, &view, 1, 0).unwrap().txt, full.txt);
        assert_eq!(content_for(&cfg, &inputs, Audience::Dot, &view, 1, 0).unwrap().txt, None, "a dot is only a dot");
        for text in [None, Some(String::new()), Some("   ".into())] {
            let c = Config { text, ..cfg.clone() };
            let out = content_for(&c, &inputs, Audience::Contacts, &view, 1, 0).unwrap();
            assert!(out.txt.is_none() && out.emo.is_empty());
        }
        let invisible = Config { status: Manual::Invisible, ..cfg };
        assert!(content_for(&invisible, &inputs, Audience::Contacts, &view, 1, 0).is_none());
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

    fn steam_game() -> Playing {
        Playing {
            activity: Activity::Playing {
                name: "Barony".into(),
                app: None,
                store: None,
                details: None,
                state: None,
                start: Some(5),
                end: None,
                party: None,
                loc: None,
                join: Some("steam".into()),
                steam: Some(371970),
                sid: Some("76561197960287930".into()),
            },
            topic: None,
            app_id: crate::presence::steam::game_id(371970),
        }
    }

    fn played(c: &Config, inputs: &Inputs) -> Option<Activity> {
        let seed = crate::presence::keys::Root::generate().seed(Audience::Contacts, 0);
        content_for(c, inputs, Audience::Contacts, &seed.view(), 1, 0).unwrap().act.into_iter().find(|a| matches!(a, Activity::Playing { .. }))
    }

    #[test]
    fn a_steam_id_goes_out_only_when_the_player_shares_it() {
        let inputs = Inputs { playing: Some(steam_game()), ..Default::default() };
        let private = Config::fresh();
        let Some(Activity::Playing { steam, sid, join, .. }) = played(&private, &inputs) else { panic!("the game still shows") };
        assert_eq!((steam, sid, join), (Some(371970), None, None));
        let shared = Config { steam_profile: true, ..Config::fresh() };
        let Some(Activity::Playing { sid, join, .. }) = played(&shared, &inputs) else { panic!() };
        assert_eq!((sid.as_deref(), join.as_deref()), (Some("76561197960287930"), Some("steam")));
    }

    #[test]
    fn a_hidden_steam_game_is_not_sent() {
        let inputs = Inputs { playing: Some(steam_game()), ..Default::default() };
        let mut c = Config::fresh();
        c.apps_off.insert("steam:371970".into());
        assert!(played(&c, &inputs).is_none());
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
                steam: None,
                sid: None,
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

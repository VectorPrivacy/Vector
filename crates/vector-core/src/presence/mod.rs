//! Live presence: Online, Away, DND, Playing, Listening and In voice, sealed so only the
//! contacts and Communities the user grants can read it.
//!
//! Each device publishes one addressable slot (kind 30316) per audience under a key that changes
//! every UTC day and can't be tied to the npub; a heartbeat every 5 minutes keeps it alive for 12.
//! Viewers derive the day's key from a grant (by DM for contacts, a card for Communities) and
//! watch only the people on or near their screen. See `docs/presence.md`.
//!
//! The runtime lives on the session: [`start`] it after the synced prefs are reconciled, feed it
//! idle, activity and watch-set changes, and [`shutdown`] it on quit or account swap.

pub mod cards;
pub mod config;
pub mod grants;
pub mod keys;
pub mod publish;
pub mod reseed;
pub mod store;
pub mod watch;
pub mod wire;

use std::sync::{Arc, Mutex};

use nostr_sdk::prelude::*;

pub use config::{Config, Manual, Mode, Show};
pub use keys::Audience;
pub use watch::View;
pub use wire::{Activity, Art, St};

/// The pool cap: people kept subscribed after they leave the screen.
pub const POOL_DESKTOP: usize = 150;
pub const POOL_PHONE: usize = 60;

/// Which kind of device this is, published so viewers can show a phone badge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Desktop,
    Phone,
    Web,
    Bot,
}

impl Device {
    pub fn as_str(self) -> &'static str {
        match self {
            Device::Desktop => "desktop",
            Device::Phone => "phone",
            Device::Web => "web",
            Device::Bot => "bot",
        }
    }

    pub fn pool_cap(self) -> usize {
        if self == Device::Phone { POOL_PHONE } else { POOL_DESKTOP }
    }
}

/// A session-scoped wake-up for one of the runtime's loops.
pub(crate) fn waker<K: 'static>() -> Arc<tokio::sync::Notify> {
    crate::db::current_session().scoped::<K, _>()
}

/// Session-scoped runtime handles.
#[derive(Default)]
pub(crate) struct Runtime {
    pub started: bool,
    pub device: Option<Device>,
    /// Signs and publishes this account's slots, cards and envelopes.
    pub pub_client: Option<Client>,
    /// Reads other people's: a separate connection, so a relay can't pair the two by socket.
    pub watch_client: Option<Client>,
}

struct RuntimeKey;

pub(crate) fn runtime() -> Arc<Mutex<Runtime>> {
    crate::db::current_session().scoped::<RuntimeKey, _>()
}

pub(crate) fn device() -> Device {
    runtime().lock().unwrap_or_else(|e| e.into_inner()).device.unwrap_or(Device::Desktop)
}

pub(crate) fn now_ms() -> u64 {
    crate::clock::now_ms()
}

pub(crate) fn now_secs() -> u64 {
    crate::clock::now_secs()
}

/// Relays presence goes to by default: Vector's trusted set, which every Vector client holds open.
pub(crate) async fn home_relays() -> Vec<String> {
    crate::state::active_trusted_relays().await.into_iter().take(3).map(str::to_string).collect()
}

async fn build_client() -> Client {
    // Never authenticated as the npub: a relay that saw one connection both publish as a
    // presence key and identify would learn who that key is.
    let c = crate::apply_transport(ClientBuilder::new(), crate::transport::Lane::Shared).build();
    for r in home_relays().await {
        let _ = c.add_relay(r.as_str()).await;
    }
    c.connect().await;
    c
}

pub(crate) async fn pub_client() -> Option<Client> {
    if let Some(c) = runtime().lock().unwrap_or_else(|e| e.into_inner()).pub_client.clone() {
        return Some(c);
    }
    let c = build_client().await;
    let rt = runtime();
    let mut g = rt.lock().unwrap_or_else(|e| e.into_inner());
    Some(g.pub_client.get_or_insert(c).clone())
}

pub(crate) async fn watch_client() -> Option<Client> {
    if let Some(c) = runtime().lock().unwrap_or_else(|e| e.into_inner()).watch_client.clone() {
        return Some(c);
    }
    let c = build_client().await;
    let (c, fresh) = {
        let rt = runtime();
        let mut g = rt.lock().unwrap_or_else(|e| e.into_inner());
        match &g.watch_client {
            Some(held) => (held.clone(), false),
            None => {
                g.watch_client = Some(c.clone());
                (c, true)
            }
        }
    };
    if fresh {
        watch::listen(c.clone());
    }
    Some(c)
}

/// Add `relays` to `client` and connect any that are new. At most `cap` relays in all, so a
/// flood of grants naming relays can't fan the client out.
pub(crate) async fn ensure_relays(client: &Client, relays: &[String], cap: usize) {
    let held = client.relays().await.len();
    let mut room = cap.saturating_sub(held);
    for r in relays {
        if room == 0 {
            break;
        }
        let Ok(url) = RelayUrl::parse(r) else { continue };
        if client.relays().await.contains_key(&url) {
            continue;
        }
        if client.add_relay(url.as_str()).await.unwrap_or(false) {
            let _ = client.connect_relay(url.as_str()).await;
            room -= 1;
        }
    }
}

/// Start presence for the live session. Idempotent. Call once the synced prefs are reconciled.
pub fn start(device: Device) {
    {
        let rt = runtime();
        let mut g = rt.lock().unwrap_or_else(|e| e.into_inner());
        if g.started {
            return;
        }
        g.started = true;
        g.device = Some(device);
    }
    if config::ensure().is_none() {
        crate::log_warn!("[Presence] settings not synced yet: starting without them");
    }
    store::update(|_| ());
    publish::start();
    watch::start();
    grants::start();
    cards::start();
}

pub fn started() -> bool {
    runtime().lock().unwrap_or_else(|e| e.into_inner()).started
}

/// Go offline at once: every slot replaced with a 30 s expiry. Call before quitting or swapping
/// accounts; a crash instead lets the slots lapse within 12 minutes.
pub async fn shutdown() {
    if !started() {
        return;
    }
    publish::go_offline().await;
    let (p, w) = {
        let rt = runtime();
        let mut g = rt.lock().unwrap_or_else(|e| e.into_inner());
        g.started = false;
        (g.pub_client.take(), g.watch_client.take())
    };
    for c in [p, w].into_iter().flatten() {
        c.shutdown().await;
    }
}

/// The synced presence document changed (an edit here or on another device).
pub fn config_changed() {
    config::invalidate();
    publish::wake();
    watch::wake();
    grants::wake();
    cards::wake();
}

// ============================================================================
// What this device reports
// ============================================================================

/// No input for a while, the screen locked, or the system asleep.
pub fn set_idle(idle: bool) {
    publish::update(|i| i.idle = idle);
}

/// A phone app went to the background (or came back): idle, no heartbeats, no live watching.
pub fn set_background(background: bool) {
    publish::update(|i| {
        i.background = background;
        if background {
            i.idle = true;
        }
    });
    watch::set_background(background);
}

/// The Mini App in focus, or none. `topic` is its instance's realtime topic, so members can Join.
pub fn set_playing(playing: Option<publish::Playing>) {
    publish::update(|i| i.playing = playing);
}

/// The track a music player reports, or none. Only reported when Listening is on.
pub fn set_listening(track: Option<Activity>) {
    publish::update(|i| i.listening = track);
}

/// Re-read anything polled (the voice channel), now.
pub fn nudge() {
    publish::wake();
}

/// Pick a status. `until` lapses it back to Auto.
pub fn set_status(status: Manual, until: Option<u64>) -> Result<(), String> {
    config::edit(|c| {
        c.status = status;
        c.status_until = until.filter(|_| status != Manual::Auto);
    })?;
    publish::wake();
    Ok(())
}

/// This device's own merged state, as its viewers would see it on this device.
pub fn my_status() -> Manual {
    config::load().map(|c| c.status_at(now_secs())).unwrap_or_default()
}

// ============================================================================
// Watching
// ============================================================================

/// The people now on screen (and half a screen either side), and those pinned (the open DM
/// partner, everyone in the current call). Cheap: call it whenever what's laid out changes.
pub fn watch(on_screen: Vec<String>, pinned: Vec<String>) {
    watch::set_wanted(on_screen, pinned);
}

/// A person's merged presence, if this device can see it.
pub fn view(npub: &str) -> View {
    watch::view(npub)
}

/// `H(id, day)` under each key this device holds for `npub`: compare with an activity's `loc`.
pub fn scoped_for(npub: &str, id: &str) -> Vec<String> {
    watch::scoped_for(npub, id)
}

// ============================================================================
// Audience changes that must cut people off
// ============================================================================

/// A block (or unblock) landed. Blocked people never see live presence.
pub fn on_blocked(npub: &str, blocked: bool) {
    if blocked && store::with(|s| s.sent.contains_key(npub) || s.grants.contains_key(npub)) {
        reseed::request(Audience::Contacts);
        let shared = cards::shared_communities(npub);
        if !shared.is_empty() {
            crate::traits::emit_event_json(
                "presence_block_shared",
                serde_json::json!({ "npub": npub, "communities": shared }),
            );
        }
    }
    watch::wake();
}

/// Hide (or show) this account's presence from one contact.
pub fn set_hidden_from(npub: &str, hidden: bool) -> Result<(), String> {
    config::edit(|c| {
        if hidden {
            c.hide.insert(npub.to_string());
        } else {
            c.hide.remove(npub);
        }
    })?;
    if hidden {
        reseed::request(Audience::Contacts);
    } else {
        grants::wake();
    }
    Ok(())
}

/// One Community's setting: Show, Dot only, or Hide.
pub fn set_community(community_id: &str, show: Show) -> Result<(), String> {
    let before = config::load().map(|c| c.show_for(community_id));
    config::edit(|c| {
        c.communities.insert(community_id.to_string(), show);
    })?;
    if before.is_some_and(|b| b != show) {
        cards::on_changed(before.unwrap_or_default(), show);
    }
    Ok(())
}

/// Public mode (contacts and Communities) or Private mode (contacts only).
pub fn set_mode(mode: Mode) -> Result<(), String> {
    let before = config::load().map(|c| c.mode);
    config::edit(|c| c.mode = mode)?;
    if before == Some(Mode::Public) && mode == Mode::Private {
        reseed::request(Audience::Communities);
        reseed::request(Audience::Dot);
    }
    cards::wake();
    publish::wake();
    Ok(())
}

/// Cut everyone off and re-grant the current audience: for a seed that leaked.
pub fn reset_all() {
    for a in Audience::ALL {
        reseed::request(a);
    }
}

/// Edit any other presence setting (activity reach, bots, apps, players, public music).
pub fn edit(f: impl FnOnce(&mut Config)) -> Result<Config, String> {
    let c = config::edit(f)?;
    publish::wake();
    grants::wake();
    Ok(c)
}

// ============================================================================
// Inbound app data
// ============================================================================

/// A d=vector app-data rumor arrived in a DM from `sender`. Returns true when it was a grant.
pub fn on_app_data(sender: &PublicKey, content: &str) -> bool {
    let npub = sender.to_bech32().unwrap_or_default();
    match wire::parse_grant(content) {
        Some(grant) => {
            grants::received(&npub, grant);
            true
        }
        None => {
            if store::mark_peer(&npub) {
                grants::wake();
            }
            false
        }
    }
}

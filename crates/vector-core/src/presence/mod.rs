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
pub mod delegate;
pub mod grants;
pub mod hello;
pub mod keys;
pub mod music;
pub mod publish;
pub mod reseed;
pub mod siblings;
pub mod steam;
pub mod store;
pub mod watch;
pub mod wire;

use std::sync::{Arc, Mutex};

use nostr_sdk::prelude::*;

use crate::event_ext::FinalizeOnClock;

pub use config::{Config, Manual, Mode, Show};
pub use keys::Audience;
pub use publish::my_view;
pub use watch::{View, VoiceAt};
pub use wire::{Activity, Art, St};

/// The pool cap: people kept subscribed after they leave the screen.
pub const POOL_DESKTOP: usize = 150;
pub const POOL_PHONE: usize = 60;

/// Which kind of device this is, published so viewers can badge it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Desktop,
    Phone,
    Web,
    /// A handheld gaming PC: a desktop build with a controller around its screen.
    Handheld,
    Bot,
}

impl Device {
    pub fn as_str(self) -> &'static str {
        match self {
            Device::Desktop => "desktop",
            Device::Phone => "phone",
            Device::Web => "web",
            Device::Handheld => "handheld",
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

/// The runtime presence started on: its setters are called from UI threads too.
#[cfg(not(target_arch = "wasm32"))]
static HANDLE: Mutex<Option<&'static tokio::runtime::Handle>> = Mutex::new(None);

/// Inside presence's runtime for as long as the guard lives, when called from outside one. Every
/// setter apps call takes one: what they touch (settings saves, wake-ups) may spawn.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn enter() -> Option<tokio::runtime::EnterGuard<'static>> {
    if crate::rt::can_spawn() {
        return None;
    }
    let handle = (*HANDLE.lock().unwrap_or_else(|e| e.into_inner()))?;
    Some(handle.enter())
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn enter() -> Option<()> {
    None
}

/// Every setter apps call starts here. Presence work belongs on the backend, never a UI thread:
/// debug builds stop on a call from outside a runtime, so a UI handler that calls a setter
/// directly fails its first test rather than a user's click. Release builds enter presence's
/// runtime instead.
fn on_backend(what: &str) -> impl Sized {
    debug_assert!(crate::rt::can_spawn(), "presence::{what} was called off the backend (a UI thread?): send it there");
    let _ = what;
    enter()
}

/// Start presence work from any thread. Apps call the setters from their UI thread, where a bare
/// tokio spawn panics, and a panic inside a click handler aborts the whole app. False when there
/// is no runtime to start it on yet (presence hasn't started): the work is dropped.
pub(crate) fn spawn<F>(fut: F) -> bool
where
    F: std::future::Future<Output = ()> + crate::rt::MaybeSend + 'static,
{
    #[cfg(not(target_arch = "wasm32"))]
    if !crate::rt::can_spawn() {
        let Some(handle) = *HANDLE.lock().unwrap_or_else(|e| e.into_inner()) else {
            crate::log_warn!("[Presence] no runtime yet: dropped background work");
            return false;
        };
        let _inside = handle.enter();
        crate::db::spawn_bound(fut);
        return true;
    }
    crate::db::spawn_bound(fut);
    true
}

/// Settings change in bursts (a run of ticks, a menu tapped through): the publishing, granting
/// and card work they set off waits until none has come for this long, then runs once.
pub const SETTLE: std::time::Duration = std::time::Duration::from_secs(3);

static SETTLE_UNTIL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A settings edit landed: hold the work it sets off for [`SETTLE`] more.
pub(crate) fn unsettle() {
    SETTLE_UNTIL.store(now_ms() + SETTLE.as_millis() as u64, std::sync::atomic::Ordering::Relaxed);
}

/// Returns once no settings edit has landed for [`SETTLE`]; at once when none is pending.
pub(crate) async fn settled() {
    loop {
        let until = SETTLE_UNTIL.load(std::sync::atomic::Ordering::Relaxed);
        let now = now_ms();
        if now >= until {
            return;
        }
        crate::rt::time::sleep(std::time::Duration::from_millis(until - now)).await;
    }
}

pub(crate) fn now_ms() -> u64 {
    crate::clock::now_ms()
}

pub(crate) fn now_secs() -> u64 {
    crate::clock::now_secs()
}

/// Relays presence goes to: up to three of Vector's trusted set, each probed first.
pub(crate) async fn home_relays() -> Vec<String> {
    #[derive(Default)]
    struct Probed(tokio::sync::Mutex<Option<Vec<String>>>);
    struct ProbedKey;
    let cell = crate::db::current_session().scoped::<ProbedKey, Probed>();
    let mut held = cell.0.lock().await;
    if let Some(r) = held.as_ref() {
        return r.clone();
    }
    let candidates: Vec<String> = crate::state::active_trusted_relays().await.into_iter().map(str::to_string).collect();
    let c = raw_client(&candidates).await;
    let checks = candidates.iter().map(|r| probe(&c, r));
    let passed: Vec<String> = futures_util::future::join_all(checks)
        .await
        .into_iter()
        .zip(&candidates)
        .filter_map(|(ok, r)| ok.then(|| r.clone()))
        .take(3)
        .collect();
    c.shutdown().await;
    crate::log_info!("[Presence] relays: {passed:?}");
    // None passing (offline at boot): fall back to the set unprobed, and probe again next session.
    if passed.is_empty() {
        return candidates.into_iter().take(3).collect();
    }
    *held = Some(passed.clone());
    passed
}

/// Whether `relay` stores a kind 30316 from a pubkey it has never seen and serves it back by
/// author: what presence needs. A relay that allow-lists kinds refuses it outright.
pub async fn probe(client: &Client, relay: &str) -> bool {
    let keys = Keys::generate();
    let now = now_secs();
    let Ok(ev) = EventBuilder::new(Kind::Custom(wire::KIND), "probe")
        .tag(Tag::identifier("probe"))
        .tag(Tag::expiration(Timestamp::from_secs(now + 60)))
        .custom_created_at(Timestamp::from_secs(now))
        .finalize_on_clock(&keys)
    else {
        return false;
    };
    let took = matches!(crate::transport_aware(client.send_event(&ev)).to([relay]).await, Ok(out) if out.success.iter().next().is_some());
    if !took {
        return false;
    }
    let filter = Filter::new().kind(Kind::Custom(wire::KIND)).author(keys.public_key());
    let timeout = crate::relay_request_timeout(std::time::Duration::from_secs(5));
    let target = vec![(relay.to_string(), vec![filter])];
    client.fetch_events(target).timeout(timeout).await.is_ok_and(|evs| evs.iter().any(|e| e.id == ev.id))
}

async fn raw_client(relays: &[String]) -> Client {
    // Never authenticated as the npub: a relay that saw one connection both publish as a
    // presence key and identify would learn who that key is.
    let c = crate::apply_transport(ClientBuilder::new(), crate::transport::Lane::Shared).build();
    // No reconcile loop drives this client, so the pool keeps its own retry.
    for r in relays {
        let _ = c.add_relay(r.as_str()).reconnect(true).await;
    }
    c.connect().await;
    c
}

async fn build_client() -> Client {
    raw_client(&home_relays().await).await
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
        if client.add_relay(url.as_str()).reconnect(true).await.unwrap_or(false) {
            let _ = client.connect_relay(url.as_str()).await;
            room -= 1;
        }
    }
}

/// Start presence for the live session. Idempotent. Call once the synced prefs are reconciled.
pub fn start(device: Device) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        // Leaked once per start (an account swap starts again): guards borrow it for 'static.
        let mut held = HANDLE.lock().unwrap_or_else(|e| e.into_inner());
        if held.is_none_or(|h| h.id() != handle.id()) {
            *held = Some(Box::leak(Box::new(handle)));
        }
    }
    {
        let rt = runtime();
        let mut g = rt.lock().unwrap_or_else(|e| e.into_inner());
        if g.started {
            return;
        }
        g.started = true;
        g.device = Some(device);
    }
    store::update(|_| ());
    spawn(async {
        // Clients that never reconcile every synced list (bots) still need this one before
        // minting a root, or two devices could each mint their own.
        if !crate::synced_prefs::is_hydrated(crate::synced_prefs::Pref::Presence) {
            if let Some(client) = crate::state::nostr_client() {
                crate::synced_prefs::hydrate_one(&client, crate::synced_prefs::Pref::Presence).await;
            }
        }
        if config::ensure().is_none() {
            crate::log_warn!("[Presence] settings not synced yet: starting without them");
        }
        publish::start();
        siblings::start();
        watch::start();
        grants::start();
        cards::start();
        reseed::resume();
        // The app's own dot and status draw from here on boot, not at the first change.
        publish::self_changed();
    });
}

pub fn started() -> bool {
    runtime().lock().unwrap_or_else(|e| e.into_inner()).started
}

/// Go offline at once: every slot replaced with a 30 s expiry. Call before quitting or swapping
/// accounts; a crash instead lets the slots lapse within 12 minutes.
pub async fn shutdown() {
    // Phones are let go whether or not presence ever started.
    crate::community::bells::busy::release().await;
    crate::push_desk::release().await;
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
    let _rt = on_backend("config_changed");
    config::invalidate();
    siblings::resubscribe();
    publish::self_changed();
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
    let _rt = on_backend("set_idle");
    publish::update(|i| i.idle = idle);
}

/// Input again after a pause: this is now the device the account shows, where it has another.
pub fn picked_up() {
    let _rt = on_backend("picked_up");
    if siblings::any_live(&store::with(|s| s.slot.clone())) {
        publish::picked_up();
    }
}

/// Whether somebody is at this device.
pub fn in_use() -> bool {
    publish::here()
}

/// A phone app went to the background (or came back): Away, no heartbeats, no live watching.
/// Kept apart from idle, which the app reports on its own, so coming back is Online again.
pub fn set_background(background: bool) {
    let _rt = on_backend("set_background");
    publish::update(|i| i.background = background);
    watch::set_background(background);
    if !background {
        siblings::resubscribe();
    }
}

/// A DM was answered or accepted: who this account grants may have grown. Callable from any
/// thread; it only wakes the grant loop.
pub fn audience_changed() {
    grants::wake();
}

/// The request from `npub` was accepted on this device: greet them, and tell our other devices.
pub fn on_accepted(npub: &str) {
    let _rt = on_backend("on_accepted");
    hello::accepted(npub.to_string());
}

/// Our own d=vector app data to `npub` came back from another of our devices. True when it was
/// a hello, which means that device accepted their request.
pub fn on_own_app_data(npub: &str, content: &str) -> bool {
    if !hello::is_hello(content) {
        return false;
    }
    hello::from_sibling(npub.to_string());
    true
}

/// The games this device reports: [Mini App, detected outside Vector]. Device facts, kept across
/// account swaps so a new session starts with what is already running.
static GAMES: Mutex<[Option<publish::Playing>; 2]> = Mutex::new([None, None]);

/// The game shown: a Mini App in focus outranks a game detected outside Vector.
pub(crate) fn current_game() -> Option<publish::Playing> {
    let g = GAMES.lock().unwrap_or_else(|e| e.into_inner());
    g[0].clone().or_else(|| g[1].clone())
}

fn set_game(slot: usize, playing: Option<publish::Playing>) {
    // Capped here as viewers cap it: an app's oversized text must not cost the slot.
    let playing = playing.and_then(|mut p| {
        p.activity = p.activity.sanitized()?;
        Some(p)
    });
    GAMES.lock().unwrap_or_else(|e| e.into_inner())[slot] = playing;
    let shown = current_game();
    publish::update(|i| i.playing = shown);
}

/// The Mini App in focus, or none. `topic` is its instance's realtime topic, so members can Join.
pub fn set_playing(playing: Option<publish::Playing>) {
    let _rt = on_backend("set_playing");
    set_game(0, playing);
}

/// A game running outside Vector (Steam, or one the user added), or none.
pub fn set_external_playing(playing: Option<publish::Playing>) {
    let _rt = on_backend("set_external_playing");
    set_game(1, playing);
}

/// The track a music player reports, or none. Only reported when Listening is on.
pub fn set_listening(track: Option<Activity>) {
    let _rt = on_backend("set_listening");
    let track = track.and_then(Activity::sanitized);
    publish::update(|i| i.listening = track);
}

/// Re-read anything polled (the voice channel), now.
pub fn nudge() {
    let _rt = on_backend("nudge");
    publish::wake();
}

/// Pick a status. `until` lapses it back to Auto.
pub fn set_status(status: Manual, until: Option<u64>) -> Result<(), String> {
    let _rt = on_backend("set_status");
    config::edit(|c| {
        c.status = status;
        c.status_until = until.filter(|_| status != Manual::Auto);
    })?;
    publish::wake();
    Ok(())
}

/// The custom status line changed: republish now and redraw our own.
pub fn status_text_changed() {
    let _rt = on_backend("status_text_changed");
    publish::wake();
    publish::self_changed();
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
    let _rt = on_backend("watch");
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
pub fn on_blocked(_npub: &str, blocked: bool) {
    let _rt = on_backend("on_blocked");
    if blocked {
        cut_off();
    } else {
        cards::wake();
    }
    watch::wake();
}

/// Someone joined the excluded: every key they could hold moves on. A shared Community key may
/// have reached them in a Community they share or once shared, so it rotates too.
fn cut_off() {
    for a in Audience::ALL {
        reseed::request(a);
    }
}

/// Grant `npub` now, without waiting to see them run Vector (a bot allowed by its owner).
pub fn grant_now(npub: &str) {
    let _rt = on_backend("grant_now");
    store::update(|s| s.peers.insert(npub.to_string()));
    grants::wake();
}

/// A token for a delegate process: see [`delegate`].
pub fn delegate_token() -> Option<String> {
    delegate::token()
}

/// Hide (or show) this account's presence from one contact.
pub fn set_hidden_from(npub: &str, hidden: bool) -> Result<(), String> {
    let _rt = on_backend("set_hidden_from");
    config::edit(|c| {
        if hidden {
            c.hide.insert(npub.to_string());
        } else {
            c.hide.remove(npub);
        }
    })?;
    if hidden {
        cut_off();
    } else {
        grants::wake();
        cards::wake();
    }
    Ok(())
}

/// One Community's setting: Show, Dot only, or Hide.
pub fn set_community(community_id: &str, show: Show) -> Result<(), String> {
    let _rt = on_backend("set_community");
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
    let _rt = on_backend("set_mode");
    let before = config::load().map(|c| c.mode);
    config::edit(|c| c.mode = mode)?;
    if before == Some(Mode::Public) && mode == Mode::Private {
        for a in [Audience::Communities, Audience::Dot, Audience::Restricted, Audience::RestrictedDot] {
            reseed::request(a);
        }
    }
    cards::wake();
    publish::wake();
    Ok(())
}

/// Cut everyone off and re-grant the current audience: for a seed that leaked.
pub fn reset_all() {
    let _rt = on_backend("reset_all");
    for a in Audience::ALL {
        reseed::request(a);
    }
}

/// Edit any other presence setting (activity reach, bots, apps, players, public music).
pub fn edit(f: impl FnOnce(&mut Config)) -> Result<Config, String> {
    let _rt = on_backend("edit");
    let c = config::edit(f)?;
    publish::wake();
    grants::wake();
    Ok(c)
}

// ============================================================================
// Inbound app data
// ============================================================================

/// A d=vector app-data rumor arrived in a DM from `sender`. Returns true when it was a grant or
/// a hello, which need nothing further.
pub fn on_app_data(sender: &PublicKey, content: &str) -> bool {
    let npub = sender.to_bech32().unwrap_or_default();
    if hello::is_hello(content) {
        if store::mark_peer(&npub) {
            grants::wake();
        }
        return true;
    }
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

// ============================================================================
// Gaming: Join
// ============================================================================

/// A Mini App instance this device holds that someone's game matches.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct JoinTarget {
    pub chat_id: String,
    pub message_id: String,
    pub topic: String,
    /// The package on disk, once downloaded.
    pub path: Option<String>,
    /// The package's content hash: the attachment's id, and its key in the media store.
    pub hash: String,
    /// The chat whose message carries the package, to show it in place: for a guest seat the
    /// invite's chat, `None` when this device no longer holds that message.
    pub shown_in: Option<String>,
}

/// Where `npub`'s joinable game is, if it's an instance this device already holds: its `loc` is
/// matched against every Mini App message here, so a private game never shows a Join to anyone
/// outside it.
pub fn join_target(npub: &str) -> Option<JoinTarget> {
    let v = view(npub);
    let loc = v.act.iter().find_map(|a| match a {
        Activity::Playing { loc: Some(loc), join: Some(_), .. } => Some(loc.clone()),
        _ => None,
    })?;
    let conn = crate::db::get_db_connection_guard_static().ok()?;
    let mut stmt = conn
        .prepare(
            "SELECT unpack(a.event_id), a.webxdc_topic, a.path, a.downloaded, show(c.chat_identifier), unpack(a.hash)
             FROM attachments a JOIN events e ON e.id = a.event_id JOIN chats c ON c.id = e.chat_id
             WHERE a.webxdc_topic IS NOT NULL AND a.webxdc_topic != ''",
        )
        .ok()?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
            ))
        })
        .ok()?;
    for (message_id, topic, path, downloaded, chat_id, hash) in rows.flatten() {
        if scoped_for(npub, &topic).iter().any(|h| *h == loc) {
            let path = (downloaded != 0 && !path.is_empty()).then_some(path);
            return Some(JoinTarget { shown_in: Some(chat_id.clone()), chat_id, message_id, topic, path, hash });
        }
    }
    drop(stmt);
    // A game this account plays as an invited guest.
    let guests: Vec<(String, String)> = {
        let mut stmt = conn.prepare("SELECT topic, message_id FROM xdc_guest").ok()?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).ok()?;
        rows.flatten().collect()
    };
    for (topic, message_id) in guests {
        if scoped_for(npub, &topic).iter().any(|h| *h == loc) {
            let (path, hash, shown_in) = conn
                .query_row(
                    "SELECT a.path, a.downloaded, unpack(a.hash), show(c.chat_identifier)
                     FROM attachments a JOIN events e ON e.id = a.event_id JOIN chats c ON c.id = e.chat_id
                     WHERE a.event_id = pack(?1) ORDER BY a.att_index LIMIT 1",
                    [&message_id],
                    |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)),
                )
                .map(|(path, downloaded, hash, chat)| ((downloaded != 0 && !path.is_empty()).then_some(path), hash, Some(chat)))
                .unwrap_or_default();
            return Some(JoinTarget { chat_id: crate::xdc_state::invite::guest_chat(&topic), message_id, topic, path, hash, shown_in });
        }
    }
    None
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// A focus blip on a phone (a system dialog, the notification shade) must not leave it Away.
    #[test]
    fn back_from_the_background_is_not_left_idle() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(async {
            set_background(true);
            assert!(publish::inputs().background);
            set_background(false);
            let i = publish::inputs();
            assert!(!i.background && !i.idle, "online again");
        });
    }

    /// Switching "Who sees your status" from the UI thread aborted the app: the re-seed it asks
    /// for spawned with no runtime there, and a panic in a click handler can't unwind.
    #[test]
    fn setters_from_a_ui_thread_never_panic() {
        assert!(!crate::rt::can_spawn(), "the test thread stands in for a UI thread");
        *HANDLE.lock().unwrap() = None;
        assert!(!spawn(async {}), "before presence starts, work is dropped, not a panic");
        reseed::request(Audience::Communities);

        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        *HANDLE.lock().unwrap() = Some(Box::leak(Box::new(rt.handle().clone())));
        let (tx, rx) = std::sync::mpsc::channel();
        assert!(spawn(async move {
            let _ = tx.send(());
        }));
        rx.recv_timeout(std::time::Duration::from_secs(5)).expect("ran on presence's runtime");
        // Setting Away crashed the same way: a settings save scheduled its publish with a spawn.
        {
            let _rt = enter();
            assert!(crate::rt::can_spawn(), "a setter's guard puts the UI thread inside the runtime");
        }
        assert!(!crate::rt::can_spawn());
        reseed::resume();
        reseed::request(Audience::Dot);
        *HANDLE.lock().unwrap() = None;
    }

    /// A burst of settings edits holds the work they set off, then lets it run once.
    #[test]
    fn a_burst_of_edits_settles_once() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(async {
            let start = now_ms();
            for _ in 0..5 {
                unsettle();
            }
            settled().await;
            let waited = now_ms() - start;
            assert!(waited + 50 >= SETTLE.as_millis() as u64, "held for the settle window ({waited} ms)");
            assert!(waited < SETTLE.as_millis() as u64 + 1000, "and only once ({waited} ms)");
            let t = now_ms();
            settled().await;
            assert!(now_ms() - t < 50, "nothing pending: no wait");
        });
    }

    /// The rule the crashes taught: a setter called from a UI thread is a bug, caught in tests.
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "called off the backend")]
    fn setters_refuse_a_ui_thread_in_debug() {
        set_idle(true);
    }
}

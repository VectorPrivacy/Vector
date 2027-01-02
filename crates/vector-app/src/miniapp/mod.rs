//! Mini Apps (WebXDC): a package launched into an OS webview window of its own, its bridge
//! answered here, its realtime channel on the account's Iroh node. The core (packages, the
//! `webxdc://` scheme, the bridge script, realtime) is the desktop client's own, from `media/`.

use std::path::PathBuf;
use std::sync::Arc;

use nostr_sdk::prelude::ToBech32;
use serde::Deserialize;
use vector_media::miniapps::{self as core, realtime, state};

#[cfg(target_os = "linux")]
#[path = "host_proc.rs"]
mod host;
#[cfg(target_os = "linux")]
pub(crate) use host::helper as picker_command;

mod xdc;
pub mod presence;
pub mod voice;
pub use xdc::{imported, ImportFilter};

#[cfg(target_os = "linux")]
mod wire;

#[cfg(target_os = "linux")]
pub mod overlay;

#[cfg(target_os = "macos")]
#[path = "overlay_mac.rs"]
pub mod overlay;

#[cfg(windows)]
#[path = "overlay_win.rs"]
pub mod overlay;

#[cfg(windows)]
pub(crate) mod capture_win;

#[cfg(windows)]
pub(crate) mod view_win;

#[cfg(target_os = "macos")]
mod pointer_lock;

#[cfg(not(any(target_os = "linux", target_os = "android")))]
#[path = "host_view.rs"]
mod host;
#[cfg(target_os = "macos")]
pub use host::overlay_of;

#[cfg(target_os = "android")]
#[path = "host_android.rs"]
mod host;

#[cfg(target_os = "linux")]
pub use host::on_glib;

// Type-checked where it can't run, so a Linux build catches its breakage.
#[cfg(all(test, target_os = "linux"))]
#[allow(dead_code)]
mod host_view;

/// Mini App windows that GPUI itself opens need its loop; a no-op where GTK hosts them.
pub fn attach(_cx: &mut gpui::App) {
    #[cfg(not(target_os = "linux"))]
    host::attach(_cx);
}

/// A window to open.
pub struct Spec {
    pub label: String,
    pub title: String,
    pub url: String,
    pub init: String,
    /// Where a first close sends the page, so its unload handlers run.
    pub farewell: String,
    /// The sink every request is pointed at: the app has no network.
    pub proxy: Option<(String, u16)>,
    pub isolated: Option<Isolated>,
    /// The package's hash: what the user granted it is kept under this.
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    pub hash: String,
}

/// An app served from its loopback host, in a data store of its own.
pub struct Isolated {
    pub id: u64,
    pub port: u16,
    pub boot_url: String,
    pub data_dir: PathBuf,
    /// The null proxy's URI; the app's own origin and the realtime socket bypass it.
    pub sink: String,
}

/// What a window reports.
pub enum Event {
    Ipc(String, String),
    Closed(String),
    Failed(String, String),
    /// The player window's page: `{ vectorPlayer: 'ended' | 'error', code }`.
    Player(String),
    /// The same news from the player inside the main window: [`inline_open`].
    #[cfg_attr(not(any(target_os = "macos", target_os = "android", windows)), allow(dead_code))]
    Inline(String),
    /// A page asked for a new window: it opens in the browser instead.
    Browse(String),
    /// The floating button over a Mini App on a phone: the overlay opens (or closed) over it.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    Overlay(String, bool),
    /// Back stepped out of the Mini App, which sleeps behind Vector: how long it has been played,
    /// in milliseconds. None once it is back in front, or gone.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    Parked(String, Option<u64>),
}

/// What the main window hears: a Mini App window came or went, or the player's news.
pub enum Notice {
    /// A phone's overlay button was pressed over game `.0`, or the overlay over it closed.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    Overlay(String, bool),
    /// Game `.0` sleeps behind Vector, or no longer does: [`Event::Parked`].
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    Parked(String, Option<u64>),
    Opened,
    Closed,
    Failed(String),
    /// YouTube refused to play message `.0`'s video here, with its error code.
    Refused(String, i64),
    Browse(String),
    /// `sendToChat`: stage `text` and `file` in chat `chat` (the one on screen when empty).
    SendToChat { chat: String, text: Option<String>, file: Option<PathBuf> },
    /// `importFiles`: a picker whose choice goes to [`imported`] under `id`.
    ImportFiles { id: u64, filter: ImportFilter },
    /// The app asked to make its game Public: the player confirms first.
    AskPublic(presence::Game),
    /// Game `name` in window `label` asked to start a voice party.
    #[cfg_attr(target_os = "android", allow(dead_code))]
    AskVoice { label: String, name: String },
    /// `npub` is talking in the party of window `label`, where we arrived muted.
    VoiceNudge { label: String, npub: String },
    /// The SoundCloud widget's news: a Widget API event and its value.
    Sc(String, serde_json::Value),
    /// The SoundCloud widget's webview is gone, or never came.
    ScGone,
    /// The video playing inside the main window ended, failed or was closed.
    InlineGone,
    /// The inline video's page entered or left fullscreen.
    InlineFullscreen(bool),
}

/// The link cards' player window: the loopback page that frames the video, at `size`.
/// A hidden one is the headless SoundCloud widget, never shown.
pub struct PlayerSpec {
    pub label: &'static str,
    pub title: String,
    pub url: String,
    pub size: (f32, f32),
    pub hidden: bool,
}

/// The provider frames a player page embeds: besides the page's own origin, the only
/// navigation its webview allows.
pub const PLAYER_FRAMES: [&str; 2] = ["www.youtube-nocookie.com", "w.soundcloud.com"];

/// Whether a player webview may load `url`, its page being at `page`: the page's own origin,
/// or a provider's embed over https.
pub fn player_may_load(url: &str, page: &str) -> bool {
    let (Ok(u), Ok(p)) = (url::Url::parse(url), url::Url::parse(page)) else { return false };
    u.origin() == p.origin() || (u.scheme() == "https" && u.host_str().is_some_and(|h| PLAYER_FRAMES.contains(&h)))
}

/// The window the link cards play in.
pub const PLAYER: &str = "player";
/// The hidden webview the SoundCloud widget plays in, under the app's own player.
pub const SC: &str = "scplayer";

static PLAYING: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Message `msg`'s video or track in the player window, in place of whatever plays there.
pub fn play(msg: String, title: String, url: String, audio: bool) -> Result<(), String> {
    if let Ok(mut p) = PLAYING.lock() {
        *p = Some(msg);
    }
    let title = if title.is_empty() { crate::t::miniapp_player().to_string() } else { title };
    host::player(PlayerSpec { label: PLAYER, title, url, size: if audio { (520., 166.) } else { (640., 360.) }, hidden: false })
}

/// The SoundCloud widget at `url`, playing in the hidden webview in place of what played there.
pub fn sc_open(url: String) -> Result<(), String> {
    host::player(PlayerSpec { label: SC, title: String::new(), url, size: (320., 166.), hidden: true })
}

/// A Widget API call on the hidden widget: `method` with a JSON `value`.
pub fn sc_send(method: &str, value: serde_json::Value) {
    let call = format!("window.__sc&&window.__sc({},{value})", serde_json::Value::from(method)); // i18n-exempt: script
    host::eval(SC, call);
}

pub fn sc_close() {
    host::destroy(SC);
}

/// The webview a link card's video plays in inside the main window, below its drawing.
pub const INLINE: &str = "inline";
/// Its native view id in the main window: [`gpui::Window::paint_native_view`].
pub const INLINE_VIEW: u32 = 1;

static INLINE_MSG: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Whether a link card's video can play inside the main window here: elsewhere it pops out.
pub fn inline_supported() -> bool {
    cfg!(any(target_os = "macos", target_os = "android", windows)) && std::env::var_os("VECTOR_INLINE_PLAYER").is_none_or(|v| v != "0")
}

/// Message `msg`'s video at `url`, in the webview below `window`'s drawing, in place of what
/// played there. It shows only where a frame paints its hole: [`inline_hole`].
pub fn inline_open(msg: String, url: String, window: gpui::AnyWindowHandle) -> Result<(), String> {
    if let Ok(mut m) = INLINE_MSG.lock() {
        *m = Some(msg);
    }
    #[cfg(any(target_os = "macos", windows))]
    return host::inline(url, window);
    #[cfg(target_os = "android")]
    {
        let _ = window;
        host::inline(&url)
    }
    #[cfg(not(any(target_os = "macos", target_os = "android", windows)))]
    {
        let _ = (url, window);
        Err(crate::t::miniapp_unsupported().to_string())
    }
}

/// Pauses the video playing inside the main window: it may not play out of sight.
pub fn inline_pause() {
    // i18n-exempt: script
    let js = r#"(function(){var f=document.querySelector('iframe');if(f)f.contentWindow.postMessage('{"event":"command","func":"pauseVideo","args":""}','https://www.youtube-nocookie.com')})()"#;
    host::eval(INLINE, js.to_string());
}

pub fn inline_close() {
    host::destroy(INLINE);
}

/// Where the inline video shows: fills its parent, rounded by the clip around it.
pub fn inline_hole() -> gpui::AnyElement {
    use gpui::{Styled, IntoElement};
    gpui::canvas(
        |_, _, _| {},
        |bounds, _, window, _| {
            let _ = window.paint_native_view(INLINE_VIEW, bounds, gpui::Corners::default());
        },
    )
    .size_full()
    .into_any_element()
}

/// Leaves the inline video's page fullscreen.
pub fn inline_exit_fullscreen() {
    // i18n-exempt: script
    host::eval(INLINE, "document.exitFullscreen()".to_string());
}

fn on_inline(body: &str) {
    let Ok(news) = serde_json::from_str::<serde_json::Value>(body) else { return };
    if news.get("vectorPlayer").and_then(|v| v.as_str()) == Some("fullscreen") {
        notify(Notice::InlineFullscreen(news.get("on").and_then(|v| v.as_bool()).unwrap_or(false)));
        return;
    }
    let msg = INLINE_MSG.lock().ok().and_then(|m| m.clone());
    if news.get("vectorPlayer").and_then(|v| v.as_str()) == Some("error")
        && let Some(msg) = msg
    {
        notify(Notice::Refused(msg, news.get("code").and_then(|c| c.as_i64()).unwrap_or(0)));
    }
    inline_close();
}

/// Listens for the player's `ended` and `error` relays, which post to the page's own window.
const PLAYER_SHIM: &str = "addEventListener('message',function(e){var d=e.data;if(d&&(d.vectorPlayer==='ended'||d.vectorPlayer==='error'||d.vectorPlayer==='sc'))window.ipc.postMessage(JSON.stringify(d))});"; // i18n-exempt: script

fn on_player(body: &str) {
    let Ok(news) = serde_json::from_str::<serde_json::Value>(body) else { return };
    if news.get("vectorPlayer").and_then(|v| v.as_str()) == Some("sc") {
        let ev = news.get("ev").and_then(|e| e.as_str()).unwrap_or_default().to_string();
        notify(Notice::Sc(ev, news.get("v").cloned().unwrap_or_default()));
        return;
    }
    let msg = PLAYING.lock().ok().and_then(|p| p.clone());
    if news.get("vectorPlayer").and_then(|v| v.as_str()) == Some("error")
        && let Some(msg) = msg
    {
        notify(Notice::Refused(msg, news.get("code").and_then(|c| c.as_i64()).unwrap_or(0)));
    }
    host::close(PLAYER);
}

/// `window.__TAURI__.core` over wry's message port: the desktop bridge script speaks it as is.
/// Configurable, so the init script can lock it behind its command filter.
// i18n-exempt: script
const IPC_SHIM: &str = r#"(function () {
    if (window.__TAURI__) return;
    var pending = new Map(), channels = new Map(), next = 1;
    function Channel() { this.id = next++; this.onmessage = function () {}; channels.set(this.id, this); }
    Channel.prototype.toJSON = function () { return '__CHANNEL__:' + this.id; };
    function invoke(cmd, args) {
        return new Promise(function (resolve, reject) {
            var id = next++;
            pending.set(id, [resolve, reject]);
            window.ipc.postMessage(JSON.stringify({ id: id, cmd: cmd, args: args || {} }));
        });
    }
    Object.defineProperty(window, '__vectorIpc', { value: Object.freeze({
        done: function (id, ok, v) { var p = pending.get(id); if (!p) return; pending.delete(id); p[ok ? 0 : 1](v); },
        chan: function (id, v) { var c = channels.get(id); if (c) c.onmessage(v); },
    }) });
    Object.defineProperty(window, '__TAURI__', { configurable: true, value: Object.freeze({
        core: Object.freeze({ invoke: invoke, Channel: Channel }),
    }) });
})();
"#;

static NOTICES: std::sync::OnceLock<Box<dyn Fn(Notice) + Send + Sync>> = std::sync::OnceLock::new();

fn notify(n: Notice) {
    if let Some(f) = NOTICES.get() {
        f(n);
    }
}

/// Wires the windows to the bridge; `notices` reaches the main window.
pub fn init(notices: impl Fn(Notice) + Send + Sync + 'static) {
    let _ = NOTICES.set(Box::new(notices));
    core::apps();
    vector_core::xdc_state::invite::on_ads(|_chat, npub, topic| {
        let (npub, topic) = (npub.to_string(), topic.to_string());
        // spawn-detached: the lobby is process-wide, like the windows it follows.
        tauri::async_runtime::spawn(async move { lobby(&npub, &topic, true).await });
    });
    host::start(|e| match e {
        Event::Ipc(label, body) if body.starts_with("{\"vectorAudio\"") => {
            if crate::capture::heard(&label, &body) {
                host::eval(&label, crate::capture::tap_js(true));
            }
        }
        Event::Ipc(label, body) => {
            // spawn-detached: an IPC call from a Mini App window is a command, unbound as one.
            tauri::async_runtime::spawn(answer(label, body));
        }
        Event::Closed(label) if label == PLAYER => {}
        Event::Closed(label) | Event::Failed(label, _) if label == SC => notify(Notice::ScGone),
        Event::Closed(label) if label == INLINE => notify(Notice::InlineGone),
        Event::Failed(label, e) if label == INLINE => {
            notify(Notice::InlineGone);
            notify(Notice::Failed(e));
        }
        Event::Closed(label) => {
            // spawn-detached: unbound, as the desktop's window-destroyed handler.
            tauri::async_runtime::spawn(async move {
                teardown(&label).await;
                notify(Notice::Closed);
            });
        }
        Event::Failed(label, e) if label == PLAYER => notify(Notice::Failed(e)),
        Event::Failed(label, e) => {
            // spawn-detached: unbound, as the desktop's window-destroyed handler.
            tauri::async_runtime::spawn(async move { teardown(&label).await });
            notify(Notice::Failed(e));
        }
        Event::Player(body) => on_player(&body),
        Event::Inline(body) => on_inline(&body),
        Event::Browse(url) => notify(Notice::Browse(url)),
        Event::Overlay(label, open) => notify(Notice::Overlay(label, open)),
        Event::Parked(label, played) => notify(Notice::Parked(label, played)),
    });
}

fn md5_hash(input: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    input.hash(&mut h);
    h.finish()
}

fn icon_dir() -> Option<PathBuf> {
    let dir = vector_core::get_app_data_dir().ok()?.join("cache").join("miniapp_icons");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// Browser storage keys on origin, so the partition is the origin's host: the desktop client's
/// exactly, or an app's storage stays behind with it. A Nexus app keys on its id, surviving updates.
async fn partition(file_hash: &str) -> String {
    let reserved = core::marketplace::MARKETPLACE_STATE.read().await.get_app_by_hash(file_hash).map(|a| a.id.clone());
    match reserved {
        Some(id) if core::marketplace::is_safe_app_id(&id) => {
            let mut sanitized: String = id
                .to_ascii_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect();
            sanitized.truncate(24);
            let sanitized = sanitized.trim_matches('-');
            let tag = vector_core::crypto::sha256_hex(id.as_bytes());
            if sanitized.is_empty() {
                format!("app-{}", &tag[..8])
            } else {
                format!("{}-{}", sanitized, &tag[..8])
            }
        }
        _ => file_hash[..32.min(file_hash.len())].to_ascii_lowercase(),
    }
}

/// `miniapp_open`: one window per message (or per package, solo), focused when already open.
pub async fn open(
    file_path: String,
    chat_id: String,
    message_id: String,
    href: Option<String>,
    topic_id: Option<String>,
) -> Result<(), String> {
    vector_core::db::scoped(async move {
        let opened = file_path.clone();
        let file_path = package_path(&file_path).await?;
        let path = PathBuf::from(&file_path);
        let id = format!("miniapp_{:x}", md5_hash(&file_path));
        let label = if chat_id == "solo" || (chat_id.is_empty() && message_id.is_empty()) {
            format!("miniapp:solo:{id}")
        } else {
            format!("miniapp:{chat_id}:{message_id}")
        };
        let apps = core::apps();
        if let Some(existing) = apps.get_instance(&label).await {
            let to = match &href {
                Some(h) => Some(format!(
                    "{}{}",
                    base_url(&partition(&existing.package.hash_hex()).await),
                    h.trim_start_matches('/')
                )),
                None => None,
            };
            host::focus(&label, to);
            presence::opened(&label, &existing.package.name, &existing.package.hash_hex(), topic_id.clone(), presence::Seat {
                chat_id: &chat_id,
                message_id: &message_id,
                multiplayer: existing.package.uses_realtime || existing.package.uses_state,
            });
            return Ok(());
        }
        let Some(_opening) = apps.begin_opening(&label) else {
            return Ok(());
        };
        let package = vector_core::rt::time::timeout(
            std::time::Duration::from_secs(15),
            apps.get_or_load_package(&id, path, icon_dir()),
        )
        .await
        .map_err(|_| crate::t::miniapp_load_timeout().to_string())?
        .map_err(|e| e.to_string())?;
        let store = partition(&package.hash_hex()).await;
        if package.uses_loopback()
            && let Some(other) = core::isolated::window_for_partition(&store, &label)
        {
            host::focus(&other, None);
            return Ok(());
        }
        let realtime_topic = topic_id.as_deref().and_then(|t| realtime::decode_topic_id(t).ok());
        let instance = state::MiniAppInstance {
            package: Arc::clone(&package),
            chat_id: chat_id.clone(),
            message_id: message_id.clone(),
            window_label: label.clone(),
            realtime_topic,
            instance_id: state::next_instance_id(),
            archive: Default::default(),
        };
        apps.add_instance(instance.clone()).await;

        // Preconnect: a realtime app's session is joined while the page loads.
        let (pc_tx, pc_rx) = tokio::sync::watch::channel(false);
        apps.set_preconnect_signal(&label, pc_rx).await;
        {
            let instance = instance.clone();
            vector_core::db::spawn_bound(async move {
                if !instance.package.uses_realtime {
                    drop(pc_tx);
                    return;
                }
                if let Err(e) = start_realtime(&instance, None).await {
                    vector_core::log_warn!("[WEBXDC] Preconnect failed: {e}");
                    return;
                }
                let _ = pc_tx.send(true);
            });
        }

        let isolated = if package.uses_loopback() {
            match start_isolated(&label, &store, href.as_deref()).await {
                Ok(Some(i)) => Some(i),
                Ok(None) => {
                    apps.remove_instance_if(&label, instance.instance_id).await;
                    return Ok(());
                }
                Err(e) => {
                    apps.remove_instance_if(&label, instance.instance_id).await;
                    return Err(format!("Mini App loopback host: {e}")); // i18n-exempt: developer error
                }
            }
        } else {
            None
        };
        let base = match &isolated {
            Some(i) => format!("{}/", core::isolated::origin(i.port)),
            None => base_url(&store),
        };
        let url = match &href {
            Some(h) => format!("{base}{}", h.trim_start_matches('/')),
            None => base.clone(),
        };
        #[cfg(target_os = "linux")]
        let proxy = {
            let Some(sink) = core::network_sink() else {
                apps.remove_instance_if(&label, instance.instance_id).await;
                return Err(crate::t::miniapp_no_isolation().into());
            };
            Some((
                sink.host_str().unwrap_or("127.0.0.1").to_string(),
                sink.port().unwrap_or(0),
            ))
        };
        #[cfg(not(target_os = "linux"))]
        let proxy = None;
        apps.realtime.ensure_ws_started();
        let init = core::INIT_SCRIPT.replace("__VECTOR_DEBUG_BRIDGE__", "false");
        let spec = Spec {
            label: label.clone(),
            title: package.name.to_string(),
            url,
            init: format!(
                "{}\n{IPC_SHIM}\n{}\n{}\n{init}",
                crate::capture::AUDIO_TAP,
                presence::VECTOR_API,
                if crate::pad::SUPPORTED { crate::overlay::pads_js() } else { String::new() },
            ),
            farewell: format!("{base}webxdc.js"),
            proxy,
            isolated,
            hash: package.hash_hex(),
        };
        let isolated_id = spec.isolated.as_ref().map(|i| i.id);
        if let Err(e) = host::open(spec) {
            if let Some(id) = isolated_id {
                core::isolated::stop_if(&label, id);
            }
            apps.remove_instance_if(&label, instance.instance_id).await;
            return Err(e);
        }
        presence::opened(&label, &package.name, &package.hash_hex(), topic_id.clone(), presence::Seat {
            chat_id: &chat_id,
            message_id: &message_id,
            multiplayer: package.uses_realtime || package.uses_state,
        });
        notify(Notice::Opened);
        // Guests and their hosts meet through the game's log, so it runs from the start.
        if package.uses_realtime && !(chat_id.is_empty() || chat_id == "solo") {
            let label = label.clone();
            vector_core::db::spawn_bound(async move {
                if let Err(e) = xdc_ready(&label).await {
                    vector_core::log_warn!("[WEBXDC] Log start failed: {e}");
                }
            });
        }
        if let Err(e) = vector_core::db::miniapps::record_miniapp_opened(
            package.name.to_string(),
            opened.clone(),
            opened,
        ) {
            vector_core::log_warn!("Failed to record Mini App to history: {e}");
        }
        Ok(())
    })
    .await
}

/// Starts the app's loopback host; None when another window already serves its store.
async fn start_isolated(label: &str, store: &str, href: Option<&str>) -> Result<Option<Isolated>, String> {
    let app = *vector_media::TAURI_APP.get().ok_or_else(|| crate::t::miniapp_not_ready().to_string())?;
    #[cfg(target_os = "linux")]
    let sink = core::network_sink().ok_or_else(|| crate::t::miniapp_no_isolation().to_string())?.to_string();
    #[cfg(not(target_os = "linux"))]
    let sink = String::new();
    let data_dir = tauri::Manager::path(&app)
        .app_data_dir()
        .map_err(|e| e.0)?
        .join("miniapp-isolated")
        .join(store);
    match core::isolated::start(&app, label, store, href).await {
        Ok(s) => Ok(Some(Isolated { id: s.id, port: s.port, boot_url: s.boot_url.to_string(), data_dir, sink })),
        Err(core::isolated::StartError::AlreadyOpen(other)) => {
            host::focus(&other, None);
            Ok(None)
        }
        Err(core::isolated::StartError::Failed(e)) => Err(e),
    }
}

fn base_url(partition: &str) -> String {
    // WebView2 serves a custom scheme as `http://<scheme>.<host>`; Android's WebView takes no
    // custom scheme, and `*.localhost` is a secure context the Tauri client's storage sits under.
    if cfg!(target_os = "android") {
        format!("http://{partition}.localhost/")
    } else if cfg!(windows) {
        format!("http://webxdc.{partition}.host/")
    } else {
        format!("webxdc://{partition}.host/")
    }
}

#[derive(Deserialize)]
struct Call {
    id: u64,
    cmd: String,
    #[serde(default)]
    args: serde_json::Value,
}

#[derive(Deserialize)]
struct ChatFile {
    name: String,
    base64: String,
}

fn channel_id(channel: Option<&serde_json::Value>) -> Option<u64> {
    channel
        .and_then(|c| c.as_str())
        .and_then(|c| c.strip_prefix("__CHANNEL__:")) // i18n-exempt: reply to the Mini App's script
        .and_then(|c| c.parse::<u64>().ok())
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum MiniAppCall {
    GetUpdates {
        #[serde(default)]
        last_known_serial: u64,
    },
    SendUpdate {
        update: serde_json::Value,
    },
    SendToChat {
        text: Option<String>,
        file: Option<ChatFile>,
    },
    ImportFiles(ImportFilter),
    JoinRealtimeChannel,
    LeaveRealtimeChannel,
    PresenceSet(presence::Rich),
    PresenceClear,
    VoiceJoin {
        unplaced: Option<String>,
    },
    VoiceChange {
        change: vector_core::calls::party::Change,
    },
    VoiceLeave,
    SendRealtimeData {
        data: Vec<u8>,
    },
    GrantedPermissions,
}

/// One bridge call from window `label`, answered into its page.
async fn answer(label: String, body: String) {
    let Ok(call) = serde_json::from_str::<Call>(&body) else {
        return;
    };
    let result = if call.cmd == "miniapp_call" {
        match serde_json::from_value::<MiniAppCall>(call.args["call"].clone()) {
            Ok(c) => dispatch(&label, c, call.args.get("channel")).await,
            Err(e) => Err(e.to_string()),
        }
    } else {
        Err(format!("Command {} not allowed by ACL", call.cmd)) // i18n-exempt: reply to the Mini App's script
    };
    let (ok, value) = match result {
        Ok(v) => (true, v),
        Err(e) => (false, serde_json::Value::String(e)),
    };
    host::eval(
        &label,
        format!("window.__vectorIpc.done({}, {ok}, {value})", call.id), // i18n-exempt: reply to the Mini App's script
    );
}

async fn dispatch(
    label: &str,
    call: MiniAppCall,
    channel: Option<&serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let apps = core::apps();
    match call {
        MiniAppCall::GetUpdates { last_known_serial } => {
            xdc_ready(label).await?;
            xdc::get_updates(label, last_known_serial, channel_id(channel))
        }
        MiniAppCall::SendUpdate { update } => {
            xdc_ready(label).await?;
            xdc::send_update(label, update)
        }
        MiniAppCall::SendToChat { text, file } => {
            use base64::Engine;
            let instance = apps.get_instance(label).await.ok_or("Could not find Mini App instance")?; // i18n-exempt: reply to the Mini App's script
            let file = match file {
                Some(f) => {
                    let bytes = base64::engine::general_purpose::STANDARD.decode(f.base64).map_err(|e| e.to_string())?;
                    let name = vector_core::crypto::sanitize_filename(&f.name);
                    Some(crate::backend::pasted::hold_named(bytes, &name))
                }
                None => None,
            };
            let chat = presence::chat_of(&instance.chat_id).unwrap_or_default().to_string();
            notify(Notice::SendToChat { chat, text: text.filter(|t| !t.is_empty()), file });
            Ok(serde_json::Value::Null)
        }
        MiniAppCall::ImportFiles(filter) => Ok(xdc::import_files(filter, |id, filter| notify(Notice::ImportFiles { id, filter })).await),
        MiniAppCall::PresenceSet(rich) => {
            presence::set(label, Some(rich));
            Ok(serde_json::Value::Null)
        }
        MiniAppCall::PresenceClear => {
            presence::set(label, None);
            Ok(serde_json::Value::Null)
        }
        MiniAppCall::VoiceJoin { unplaced } => vector_core::db::scoped_result(voice::join(label, unplaced.as_deref())).await,
        MiniAppCall::VoiceChange { change } => voice::change(label, change),
        MiniAppCall::VoiceLeave => voice::leave(label).await,
        MiniAppCall::GrantedPermissions => {
            let instance = apps
                .get_instance(label)
                .await
                .ok_or("Could not find Mini App instance")?; // i18n-exempt: reply to the Mini App's script
            vector_core::db::miniapps::get_miniapp_granted_permissions(&instance.package.hash_hex())
                .map(serde_json::Value::String)
        }
        MiniAppCall::LeaveRealtimeChannel => {
            apps.realtime.detach(label).await;
            Ok(serde_json::Value::Null)
        }
        MiniAppCall::SendRealtimeData { data } => {
            if data.len() > 128_000 {
                return Err(format!("Data too large: {} bytes", data.len())); // i18n-exempt: reply to the Mini App's script
            }
            apps.realtime
                .send(label, data)
                .await
                .map(|_| serde_json::Value::Null)
                .map_err(|e| e.to_string())
        }
        MiniAppCall::JoinRealtimeChannel => {
            let id = channel_id(channel).ok_or("joining needs a channel")?; // i18n-exempt: reply to the Mini App's script
            join(label, id).await
        }
    }
}

/// Window `label`'s state, joined on its first call.
async fn xdc_ready(label: &str) -> Result<(), String> {
    if xdc::registered(label) {
        return Ok(());
    }
    let instance = core::apps().get_instance(label).await.ok_or("Mini App instance not found")?; // i18n-exempt: reply to the Mini App's script
    let mode = if instance.chat_id.is_empty() || instance.chat_id == "solo" {
        xdc::Mode::Solo(partition(&instance.package.hash_hex()).await)
    } else if let Some(topic) = vector_core::xdc_state::invite::guest_topic(&instance.chat_id) {
        match vector_core::xdc_state::app::Opened::guest(topic) {
            Ok(o) => xdc::Mode::Shared(o),
            Err(_) => xdc::Mode::Unshared,
        }
    } else {
        let topic = presence::topic_of(label);
        match vector_core::xdc_state::app::Opened::open_at(&instance.chat_id, &instance.message_id, topic.as_deref()).await {
            Ok(o) => xdc::Mode::Shared(o),
            Err(_) => xdc::Mode::Unshared,
        }
    };
    xdc::register(label, mode, xdc_sink(label));
    Ok(())
}

fn xdc_sink(label: &str) -> xdc::Sink {
    let to = label.to_string();
    Arc::new(move |id, list| host::eval(&to, format!("window.__vectorIpc.chan({id}, {list})"))) // i18n-exempt: reply to the Mini App's script
}

/// Open window `label`'s game, played alone, to friends: it moves onto a hosted instance seeded
/// with its solo save. Returns the chat it plays under now.
pub async fn host_solo(label: &str, name: &str, store: Option<&str>) -> Result<String, String> {
    use vector_core::xdc_state::{app::Opened, host as hosting, invite};
    let apps = core::apps();
    let inst = apps.get_instance(label).await.ok_or_else(|| crate::t::miniapp_gone().to_string())?;
    let path = inst.package.path.to_path_buf();
    let bytes = vector_core::rt::spawn_blocking(move || vector_core::vcache::read(&path))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|_| crate::t::miniapp_gone().to_string())?;
    let key = partition(&inst.package.hash_hex()).await;
    let hosted = hosting::host_solo(&key, name, store, &bytes).await?;
    let topic = hosted.topic.clone();
    let chat = invite::guest_chat(&topic);
    let msg = format!("{}{}", hosting::HOSTED, hosted.id);
    let opened = Opened::guest(&topic)?;
    if !xdc::reseat(label, opened.clone()) {
        xdc::register(label, xdc::Mode::Shared(opened), xdc_sink(label));
    }
    let seated = apps.reseat_instance(label, &chat, &msg, realtime::decode_topic_id(&topic).ok()).await;
    presence::reseated(label, &chat, &msg, &topic);
    if let Some(seated) = seated.filter(|s| s.package.uses_realtime) {
        if let Err(e) = move_realtime(inst.instance_id, &seated).await {
            vector_core::log_warn!("[WEBXDC] Realtime move failed, restarting the app: {e}");
            host::eval(label, "location.reload()".into());
        }
    }
    Ok(chat)
}

/// Carry the window's realtime channel from instance `from` to the one it now plays.
async fn move_realtime(from: u64, seated: &state::MiniAppInstance) -> Result<(), String> {
    let apps = core::apps();
    apps.remove_realtime_channel_if(&seated.window_label, from).await;
    if let Some(topic) = seated.realtime_topic {
        let window = realtime::WindowSession {
            label: &seated.window_label,
            instance_id: seated.instance_id,
            chat_id: &seated.chat_id,
            topic,
            advertise: true,
        };
        apps.realtime.reseat(from, window).await.map_err(|e| e.to_string())?;
    }
    // Attaches to the moved session, or joins one, and seats the lobby.
    start_realtime(seated, None).await.map(|_| ())
}

/// The realtime topic window `label` plays, joining its channel if the game hasn't: a party
/// finds its members through that channel's adverts.
async fn voice_topic(label: &str) -> Result<String, String> {
    let instance = core::apps().get_instance(label).await.ok_or("Mini App instance not found")?; // i18n-exempt: reply to the Mini App's script
    if presence::is_solo(&instance.chat_id) {
        return Err("Invite someone to the game first".into()); // i18n-exempt: reply to the Mini App's script
    }
    let topic = start_realtime(&instance, None).await?;
    Ok(realtime::encode_topic_id(&topic))
}

/// The microphone asked for before the party opens it.
async fn prepare_voice() -> VoiceAudio {
    crate::mic_access::ask().await;
    VoiceAudio
}

struct VoiceAudio;

impl VoiceAudio {
    fn failed(self) {}
}

/// The live mic sign over the game. On desktop the game overlay's roster is it.
#[cfg_attr(not(target_os = "android"), allow(unused_variables))]
fn voice_mic(label: &str, mic: voice::Mic) {
    #[cfg(target_os = "android")]
    host::mic(label, mic as i32);
}

fn voice_push(label: &str, state: serde_json::Value) {
    host::eval(label, format!("window.__vectorVoice && window.__vectorVoice({state})")); // i18n-exempt: script for the Mini App's page
}

/// Ask the player whether window `label`'s game may start a voice party; answered through
/// [`voice::answer`].
fn ask_voice(label: &str, name: &str) {
    #[cfg(target_os = "android")]
    host::ask(label, &crate::t::miniapp_voice_title(name), &voice::ask_text(label), &crate::t::miniapp_voice_confirm(), &crate::t::dialog_cancel());
    #[cfg(not(target_os = "android"))]
    notify(Notice::AskVoice { label: label.to_string(), name: name.to_string() });
}

/// Just allowed, and muted among strangers. On desktop the overlay's Voice tab says so.
#[cfg_attr(not(target_os = "android"), allow(unused_variables))]
fn voice_arrived_muted(label: &str) {
    #[cfg(target_os = "android")]
    host::voice_card(label, &crate::t::voice_nobody_hears_yet(), "", &crate::t::start_unmute());
}

fn voice_nudge(label: &str, npub: &str) {
    notify(Notice::VoiceNudge { label: label.to_string(), npub: npub.to_string() });
}

/// Whether the mouse is held out of sight, as a game that looks around with it does.
pub fn pointer_hidden() -> bool {
    #[cfg(target_os = "macos")]
    {
        #[link(name = "CoreGraphics", kind = "framework")]
        unsafe extern "C" {
            fn CGCursorIsVisible() -> std::ffi::c_int;
        }
        // SAFETY: a read of window-server state, taking nothing.
        unsafe { CGCursorIsVisible() == 0 }
    }
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{CURSOR_SHOWING, CURSORINFO, GetCursorInfo};
        let mut info = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
        // SAFETY: a read into a local of the size it states.
        unsafe { GetCursorInfo(&mut info) }.is_ok() && info.flags.0 & CURSOR_SHOWING.0 == 0
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    false
}

/// A card over the game's page with an Unmute button, which the page can't press.
#[cfg(target_os = "android")]
pub fn voice_card(label: &str, title: &str, body: &str, button: &str) {
    host::voice_card(label, title, body, button);
}

/// `miniapp_join_realtime_channel`: the window's session delivers to its JS channel from now.
async fn join(label: &str, channel: u64) -> Result<serde_json::Value, String> {
    vector_core::db::scoped(async move {
        let apps = core::apps();
        let instance = apps.get_instance(label).await.ok_or("Mini App instance not found")?; // i18n-exempt: reply to the Mini App's script
        if let Some(mut rx) = apps.take_preconnect_signal(label).await {
            let _ = vector_core::rt::time::timeout(std::time::Duration::from_secs(10), rx.wait_for(|r| *r)).await;
        }
        if apps.get_instance(label).await.map(|i| i.instance_id) != Some(instance.instance_id) {
            return Err("Mini App instance not found".to_string()); // i18n-exempt: reply to the Mini App's script
        }
        apps.realtime.ensure_ws_started();
        let to = label.to_string();
        let sink = tauri::ipc::Channel::new(move |v: serde_json::Value| {
            host::eval(&to, format!("window.__vectorIpc.chan({channel}, {v})")); // i18n-exempt: reply to the Mini App's script
            true
        });
        let topic = start_realtime(&instance, Some(realtime::EventTarget::TauriChannel(sink))).await?;
        Ok(serde_json::json!({
            "topic": realtime::encode_topic_id(&topic),
            "ws_url": apps.realtime.ws_url_for(label),
        }))
    })
    .await
}

/// `start_realtime`: join the window's session (or attach to it) and enter the topic's lobby.
async fn start_realtime(
    instance: &state::MiniAppInstance,
    target: Option<realtime::EventTarget>,
) -> Result<realtime::TopicId, String> {
    let apps = core::apps();
    let still_open = || async {
        apps.get_instance(&instance.window_label).await.map(|i| i.instance_id) == Some(instance.instance_id)
    };
    if !still_open().await {
        return Err("the Mini App closed before joining".into()); // i18n-exempt: reply to the Mini App's script
    }
    let topic = instance.realtime_topic.unwrap_or_else(|| {
        realtime::derive_topic_id(&instance.package.name, &instance.chat_id, &instance.message_id)
    });
    let window = realtime::WindowSession {
        label: &instance.window_label,
        instance_id: instance.instance_id,
        chat_id: &instance.chat_id,
        topic,
        advertise: !(instance.chat_id.is_empty() || instance.chat_id == "solo"),
    };
    apps.realtime.open(window, target).await.map_err(|e| e.to_string())?;
    apps.set_realtime_channel(
        &instance.window_label,
        state::RealtimeChannelState {
            topic,
            active: true,
            instance_id: instance.instance_id,
        },
    )
    .await;
    if !still_open().await {
        apps.remove_realtime_channel_if(&instance.window_label, instance.instance_id).await;
        apps.realtime.close(&instance.window_label, instance.instance_id).await;
        return Err("the Mini App closed while joining".into()); // i18n-exempt: reply to the Mini App's script
    }
    let encoded = realtime::encode_topic_id(&topic);
    let me = vector_core::my_public_key()
        .and_then(|pk| pk.to_bech32().ok())
        .unwrap_or_default();
    if let Ok(records) =
        vector_core::db::miniapps::get_active_peer_advertisements_in(&encoded, &instance.chat_id, &me, 32)
    {
        for record in records {
            apps.add_session_peer(topic, record.npub).await;
        }
    }
    if !me.is_empty() {
        apps.add_session_peer(topic, me).await;
    }
    let peers = apps.get_session_peers(&topic).await;
    emit_lobby(&encoded, peers, true);
    Ok(topic)
}

/// `teardown_window`: the instance, its session (announcing the departure), our lobby seat.
async fn teardown(label: &str) {
    voice::closed(label).await;
    presence::closed(label);
    let apps = core::apps();
    xdc::close(label);
    let Some(instance) = apps.get_instance(label).await else {
        return;
    };
    let id = instance.instance_id;
    let instance = apps.remove_instance_if(label, id).await;
    let channel = apps.remove_realtime_channel_if(label, id).await;
    apps.realtime.close(label, id).await;
    let topic = channel
        .as_ref()
        .map(|c| c.topic)
        .or_else(|| instance.as_ref().and_then(|i| i.realtime_topic));
    if let Some(topic) = topic {
        let still_playing = apps.has_realtime_channel_for_topic(&topic).await;
        let peers = if channel.is_some() {
            if !still_playing
                && let Some(me) = vector_core::my_public_key().and_then(|pk| pk.to_bech32().ok())
            {
                apps.remove_session_peer(&topic, &me).await;
            }
            apps.get_session_peers(&topic).await
        } else {
            Vec::new()
        };
        emit_lobby(&realtime::encode_topic_id(&topic), peers, still_playing);
    }
}

/// An account swap: every session ends while the outgoing client can still say so.
pub async fn end_for_account_swap() {
    let apps = core::apps();
    apps.realtime.end_all().await;
    for (label, _) in apps.open_instances().await {
        host::destroy(&label);
        teardown(&label).await;
    }
}

/// A Mini App window is open: what happens in it never reaches this window's input clock.
pub async fn any_open() -> bool {
    !core::apps().open_instances().await.is_empty()
}

#[cfg(feature = "devctl")]
/// Runs `js` in game `label`'s page.
#[cfg(feature = "devctl")]
pub fn eval_in(label: &str, js: String) {
    host::eval(label, js);
}

/// Every open game learns the controller buttons that open its overlay now.
#[cfg(any(target_os = "linux", windows, target_os = "macos"))]
pub fn pads_rebound() {
    // spawn-detached: open games belong to the window, whichever account is live.
    tauri::async_runtime::spawn(async {
        for label in open_labels().await {
            host::eval(&label, crate::overlay::pads_combo_js());
        }
    });
}

pub async fn open_labels() -> Vec<String> {
    core::apps().open_instances().await.into_iter().map(|(l, _)| l).collect()
}

pub fn close(label: &str) {
    host::close(label);
}

/// Whether anything is unread, which lights the edge tab over a phone's Mini App.
pub fn unread(any: bool) {
    #[cfg(target_os = "android")]
    host::unread(any);
    #[cfg(not(target_os = "android"))]
    let _ = any;
}

/// Brings window `label` back in front.
pub fn resume(label: &str) {
    host::focus(label, None);
}

/// The overlay over `label` is on screen: its page can step aside.
#[cfg(target_os = "android")]
pub fn overlay_shown(label: &str) {
    host::overlay_shown(label);
}

/// The overlay over `label` closed: its page resumes.
#[cfg(target_os = "android")]
pub fn overlay_closed(label: &str) {
    host::overlay_closed(label);
}

/// The overlay over `label` closed onto Vector: its page is minimised.
#[cfg(target_os = "android")]
pub fn overlay_parked(label: &str) {
    host::overlay_parked(label);
}

#[cfg(target_os = "android")]
static PHONE_UP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A Mini App fills the phone's screen with its overlay closed: notices show over it.
#[cfg(target_os = "android")]
pub fn set_phone_up(up: bool) {
    PHONE_UP.store(up, std::sync::atomic::Ordering::Relaxed);
}

pub fn phone_up() -> bool {
    #[cfg(target_os = "android")]
    return PHONE_UP.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(not(target_os = "android"))]
    false
}

/// A message notice over game `label`'s page, which a tap turns into the overlay on its chat.
#[cfg(target_os = "android")]
pub fn phone_toast(label: &str, title: &str, body: &str, avatar: &str, cx: &gpui::App) {
    let faces = vector_core::db::current_session().scoped::<Faces, std::sync::Mutex<Option<(String, std::sync::Arc<Face>)>>>();
    let [label, title, body, avatar] = [label, title, body, avatar].map(str::to_string);
    cx.background_executor()
        .spawn(async move {
            let held = faces.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|(p, _)| *p == avatar).map(|(_, f)| f.clone());
            let face = held.or_else(|| {
                let bytes = vector_core::vcache::read(std::path::Path::new(&avatar)).ok()?;
                let face = std::sync::Arc::new(Face::of(&bytes)?);
                *faces.lock().unwrap_or_else(|e| e.into_inner()) = Some((avatar, face.clone()));
                Some(face)
            });
            host::toast(&label, &title, &body, face.as_deref());
        })
        .detach();
}

/// The last notice's sender, kept for their next message.
#[cfg(target_os = "android")]
struct Faces;

/// A sender's picture as the edge tab draws it.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) struct Face {
    /// Rows of 0xAARRGGBB.
    pub argb: Vec<i32>,
    pub width: i32,
}

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
impl Face {
    /// In any format Vector draws, which is more than Android itself reads.
    pub fn of(bytes: &[u8]) -> Option<Self> {
        let (image, _, _) = crate::media::decode_as(bytes, crate::formats::sniff(bytes)?, (160, 160), true)?;
        let argb = image.as_bytes(0)?.as_chunks::<4>().0.iter().map(|p| i32::from_le_bytes(*p)).collect();
        Some(Self { argb, width: image.size(0).width.0 })
    }
}

/// Saves what game `label` showed when its overlay opened. Blocking.
#[cfg(target_os = "android")]
pub fn save_shot(label: &str, path: &std::path::Path) -> bool {
    path.parent().is_some_and(|p| std::fs::create_dir_all(p).is_ok()) && host::save_shot(label, &path.to_string_lossy())
}

/// The instance's app message expired or was deleted: its windows close.
pub fn close_instance(topic: Option<&str>, message_id: Option<&str>) {
    for label in xdc::labels_of(topic, message_id) {
        host::close(&label);
    }
}

/// `VECTOR_XDC_WARM=1`: WebKit's one-time setup, about 90 ms on GPUI's thread, runs at a quiet
/// moment after a Mini App comes into view instead of inside the first open.
pub fn warm_soon() {
    #[cfg(target_os = "macos")]
    host::warm_soon();
}

/// A peer's realtime signal, from a DM or a Community channel: core persists it and dials the
/// peer into our session; the lobby follows who is playing now.
pub async fn on_peer_signal(chat_id: &str, npub: &str, topic_id: &str, node_addr: Option<&str>, event_id: &str, created_at: u64) {
    let Some(sig) = vector_core::xdc::on_signal(chat_id, npub, topic_id, node_addr, event_id, created_at).await else {
        vector_core::log_warn!("[WEBXDC] Dropped a malformed peer signal for topic {}", topic_id);
        return;
    };
    // History stays persisted; a replayed or out-of-order signal must not move the lobby.
    if !sig.current {
        return;
    }
    lobby(npub, &sig.topic, node_addr.is_some()).await;
}

/// `npub` joined (or left) the session on `topic_id`: the app hears of it and the lobby follows.
async fn lobby(npub: &str, topic_id: &str, joined: bool) {
    let Ok(topic) = realtime::decode_topic_id(topic_id) else { return };
    let apps = core::apps();
    let me = vector_core::my_public_key().and_then(|pk| pk.to_bech32().ok()).unwrap_or_default();
    if joined && npub != me {
        // `window.vector.presence.onJoin`: someone came in, from a profile's Join or the chat.
        let addr = serde_json::Value::String(npub.to_string());
        for label in presence::labels_for(topic_id) {
            // i18n-exempt: script for the Mini App's page
            host::eval(&label, format!("window.__vectorPresenceJoin && window.__vectorPresenceJoin({{ addr: {addr} }})"));
        }
    }
    if joined {
        apps.add_session_peer(topic, npub.to_string()).await;
    } else {
        apps.remove_session_peer(&topic, npub).await;
    }
    let playing = apps.has_realtime_channel_for_topic(&topic).await;
    let peers = apps.get_session_peers(&topic).await;
    emit_lobby(topic_id, peers, playing);
}

fn emit_lobby(topic: &str, peers: Vec<String>, is_active: bool) {
    vector_core::traits::emit_event_json(
        "miniapp_realtime_status",
        serde_json::json!({
            "topic": topic,
            "peer_count": peers.len(),
            "has_pending_peers": !peers.is_empty(),
            "peers": peers,
            "is_active": is_active,
        }),
    );
}

/// A package Vector holds (no file of its own) written out sealed, as the desktop keeps one.
async fn held_package(hash: [u8; 32]) -> Result<String, String> {
    #[cfg(target_os = "android")]
    let root = crate::android::cache_dir().cloned();
    #[cfg(not(target_os = "android"))]
    let root = dirs::cache_dir();
    let dir = root
        .ok_or_else(|| crate::t::miniapp_no_cache().to_string())?
        .join("io.vectorapp")
        .join("exports")
        .join("apps");
    let file = dir.join(format!("{}.xdc", vector_core::simd::hex::bytes_to_hex_string(&hash)));
    if !file.is_file() {
        let bytes = crate::backend::attachments::bytes(Some(hash), String::new())
            .await
            .ok_or_else(|| crate::t::miniapp_gone().to_string())?;
        std::fs::create_dir_all(&dir).map_err(|e| crate::t::miniapp_prepare_failed(e.to_string()).to_string())?;
        vector_core::vcache::write(&file, &bytes).map_err(|e| crate::t::miniapp_prepare_failed(e.to_string()).to_string())?;
    }
    Ok(file.to_string_lossy().into_owned())
}

/// What a package's card shows.
#[derive(Clone)]
pub struct Info {
    pub name: String,
    pub icon: Option<PathBuf>,
    pub uses_realtime: bool,
    pub hash: String,
    pub description: String,
    pub version: String,
    pub source: Option<String>,
}

/// `miniapp_load_info`: the package's listing, read once and kept by the package cache.
pub async fn info(file_path: String) -> Result<Info, String> {
    if file_path.is_empty() {
        return Err(crate::t::miniapp_no_path().into());
    }
    let file_path = package_path(&file_path).await?;
    let path = PathBuf::from(&file_path);
    if !tokio::fs::try_exists(&path).await.unwrap_or(false) {
        return Err(crate::t::miniapp_file_missing(&*file_path).to_string());
    }
    let id = format!("miniapp_{:x}", md5_hash(&file_path));
    let dir = icon_dir();
    let package = vector_core::rt::time::timeout(
        std::time::Duration::from_secs(10),
        core::apps().get_or_load_package(&id, path, dir.clone()),
    )
    .await
    .map_err(|_| crate::t::miniapp_read_timeout().to_string())?
    .map_err(|e| e.to_string())?;
    vector_core::rt::spawn_blocking(move || Info {
        name: crate::kit::one_line(&package.name).into_owned(),
        icon: dir.and_then(|d| package.icon_path(&d)),
        uses_realtime: package.uses_realtime,
        hash: package.hash_hex(),
        description: package.description.to_string(),
        version: package.version.to_string(),
        source: package.source_code_url.as_deref().map(str::to_string),
    })
    .await
    .map_err(|e| e.to_string())
}

/// The icon an opened package left in the icon cache, by its content hash in hex.
pub fn cached_icon(hash_hex: &str) -> Option<PathBuf> {
    let hash = vector_core::simd::hex::hex_to_bytes_32_checked(hash_hex)?;
    state::known_icon(&icon_dir()?, &hash).flatten()
}

/// A listing's icon (`Some(None)`: it has none), known by content hash when a held package
/// needn't be read; None when the package can't be read now.
pub async fn grid_icon(src: String) -> Option<Option<PathBuf>> {
    if let Some(vector_core::media::MediaRef::Held(hash)) = vector_core::media::MediaRef::parse(&src) {
        if let Some(known) = icon_dir().and_then(|d| state::known_icon(&d, &hash)) {
            return Some(known);
        }
    }
    info(src).await.ok().map(|i| i.icon)
}

/// A file, or a `vmedia:` ref to a package Vector holds, as a file the package loader reads.
async fn package_path(path_or_ref: &str) -> Result<String, String> {
    match vector_core::media::MediaRef::parse(path_or_ref).ok_or_else(|| crate::t::miniapp_unknown_file().to_string())? {
        vector_core::media::MediaRef::File(p) => Ok(p),
        vector_core::media::MediaRef::Held(h) => held_package(h).await,
    }
}

#[cfg(test)]
mod player_tests {
    use super::player_may_load;

    #[test]
    fn a_player_page_loads_itself_and_its_provider_frame_only() {
        let page = "http://localhost:4000/youtube/abc";
        assert!(player_may_load("http://localhost:4000/other", page));
        assert!(player_may_load("https://www.youtube-nocookie.com/embed/abc?autoplay=1", page));
        assert!(player_may_load("https://w.soundcloud.com/player/?url=x", page));
        assert!(!player_may_load("http://www.youtube-nocookie.com/embed/abc", page));
        assert!(!player_may_load("https://evil.example/embed", page));
        assert!(!player_may_load("http://localhost:4001/", page));
        assert!(!player_may_load("about:blank", page));
    }
}

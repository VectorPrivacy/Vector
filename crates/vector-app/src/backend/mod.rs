//! The live account, on vector-core. Core runs on its own tokio runtime; the UI hears back
//! through [`UiEvent`]s and awaits each call's result through a one-shot channel.

pub mod account;
pub mod actions;
#[cfg(not(target_family = "wasm"))]
pub mod archive;
#[cfg(target_family = "wasm")]
#[allow(unused, clippy::all)]
pub mod archive {
    include!(concat!(env!("OUT_DIR"), "/webstub/backend__archive.rs"));
}
pub mod pasted;
#[cfg(target_family = "wasm")]
pub mod webpick;
pub mod attachments;
pub mod chatlist;
pub mod badges;
pub mod botui;
pub mod bunker;
pub mod embedvideo;
#[cfg(not(target_family = "wasm"))]
pub mod stream;
#[cfg(target_family = "wasm")]
#[path = "stream_web.rs"]
pub mod stream;
pub mod xdcurl;
pub mod calls;
pub mod community;
pub mod community_files;
pub mod forum;
pub mod outbox;
pub mod device;
pub mod autoupdate;
pub mod events;
#[cfg(target_os = "linux")]
mod flatpak_update;
pub mod gameinvite;
pub mod gifs;
pub mod images;
pub mod inline;
#[cfg(not(target_family = "wasm"))]
pub mod market;
#[cfg(target_family = "wasm")]
#[path = "market_web.rs"]
pub mod market;
#[cfg(not(target_family = "wasm"))]
pub mod mediaport;
#[cfg(target_family = "wasm")]
#[allow(unused, clippy::all)]
pub mod mediaport {
    include!(concat!(env!("OUT_DIR"), "/webstub/backend__mediaport.rs"));
}
pub mod oldwallet;
pub mod rail;
pub mod voice;
pub mod messaging;
pub mod mic;
pub mod musicrefs;
pub mod steamapps;
pub mod network;
pub mod notify;
pub mod packs;
pub mod prefs;
pub mod read_sync;
#[cfg(not(target_family = "wasm"))]
pub mod push;
#[cfg(target_family = "wasm")]
#[path = "webpush.rs"]
pub mod push;
pub mod security;
#[cfg(not(target_family = "wasm"))]
pub mod keystore;
#[cfg(not(target_family = "wasm"))]
pub mod biometric;
#[cfg(target_family = "wasm")]
#[allow(unused, clippy::all)]
pub mod biometric {
    include!(concat!(env!("OUT_DIR"), "/webstub/backend__biometric.rs"));
}
#[cfg(not(target_family = "wasm"))]
pub mod nip55;
#[cfg(target_family = "wasm")]
#[path = "nip55_web.rs"]
pub mod nip55;
pub mod selfsync;
#[cfg(not(target_family = "wasm"))]
pub mod sound;
#[cfg(target_family = "wasm")]
#[path = "websound.rs"]
pub mod sound;
#[cfg(target_os = "android")]
mod shade;
#[cfg(target_os = "android")]
#[cfg(not(target_family = "wasm"))]
mod standby;
#[cfg(target_os = "android")]
#[cfg(target_family = "wasm")]
#[allow(unused, clippy::all)]
mod standby {
    include!(concat!(env!("OUT_DIR"), "/webstub/backend__standby.rs"));
}
#[cfg(not(target_family = "wasm"))]
pub mod storage;
#[cfg(target_family = "wasm")]
#[path = "storage_web.rs"]
pub mod storage;
#[cfg(speech)]
pub mod transcribe;
#[cfg(not(speech))]
#[path = "transcribe_off.rs"]
pub mod transcribe;
pub mod translate;
pub mod vision;
pub mod sync;
pub mod transfer;
pub mod transport;
pub mod hls;
pub mod sitevideo;
pub mod streamable;
pub mod xpost;
pub mod linkvideo;
pub mod unfurl;
#[cfg(not(target_family = "wasm"))]
pub mod install;
#[cfg(target_family = "wasm")]
#[allow(unused, clippy::all)]
pub mod install {
    include!(concat!(env!("OUT_DIR"), "/webstub/backend__install.rs"));
}
pub mod langpacks;
pub mod hub;
#[cfg(not(target_family = "wasm"))]
pub mod updates;
#[cfg(target_family = "wasm")]
mod web;
#[cfg(target_family = "wasm")]
mod webvfs;
#[cfg(target_family = "wasm")]
pub use web::*;
#[cfg(target_family = "wasm")]
#[allow(unused, clippy::all)]
pub mod updates {
    include!(concat!(env!("OUT_DIR"), "/webstub/backend__updates.rs"));
}
pub mod upload;

use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use futures::channel::{mpsc, oneshot};
use vector_core::{SerializableChat, SlimProfile};

#[cfg(not(target_family = "wasm"))]
static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
static SINK: OnceLock<mpsc::UnboundedSender<UiEvent>> = OnceLock::new();

/// A boxed backend future: `Send` natively, where core runs on a thread pool.
#[cfg(not(target_family = "wasm"))]
pub type BoxFuture<T> = std::pin::Pin<Box<dyn Future<Output = T> + Send>>;
#[cfg(target_family = "wasm")]
pub type BoxFuture<T> = std::pin::Pin<Box<dyn Future<Output = T>>>;

/// What the backend tells the UI.
pub enum UiEvent {
    /// An event core (or this backend) emitted, by the name the Tauri frontend listens for.
    Core(String, serde_json::Value),
    /// The account's chats and profiles, loaded from its database: the list can paint.
    Booted(Boot),
}

pub struct Boot {
    pub npub: String,
    pub chats: Vec<SerializableChat>,
    pub profiles: Vec<SlimProfile>,
    /// The rail's Communities, read before any sync can hold the database.
    pub communities: Vec<serde_json::Value>,
    pub hidden_banners: Vec<String>,
    /// Each Community's icon and banner already on disk, by id.
    pub art: Vec<(String, crate::data::Art)>,
}

pub(crate) fn send(ev: UiEvent) {
    if let Some(tx) = SINK.get() {
        let _ = tx.unbounded_send(ev);
    }
}

/// For events this shell emits itself rather than through core.
pub(crate) fn emit(event: &str, payload: impl serde::Serialize) {
    if let Ok(v) = serde_json::to_value(payload) {
        send(UiEvent::Core(event.to_string(), v));
    }
}

struct Emitter;

impl vector_core::EventEmitter for Emitter {
    fn emit(&self, event: &str, payload: serde_json::Value) {
        // Every way a message leaves a chat ends in `message_removed`.
        if event == "message_removed"
            && let Some(id) = payload.get("id").and_then(|v| v.as_str())
        {
            notify::deleted(id);
        }
        if event == "unread_counts_stale" {
            notify::recount();
        }
        match event {
            "xdc_expired" => crate::miniapp::close_instance(payload.as_str(), None),
            "message_removed" => crate::miniapp::close_instance(None, payload.get("id").and_then(|v| v.as_str())),
            #[cfg(target_family = "wasm")]
            "xdc_notify" => {
                vector_core::db::spawn_bound(notify::app(payload.clone()));
            }
            #[cfg(not(target_family = "wasm"))]
            "xdc_notify" => {
                let n = payload.clone();
                if let Some(rt) = RT.get() {
                    let _guard = rt.enter();
                    vector_core::db::spawn_bound(notify::app(n));
                }
            }
            _ => {}
        }
        send(UiEvent::Core(event.to_string(), payload));
    }
}

#[cfg(not(target_family = "wasm"))]
/// Where accounts live: the Tauri client's own folder (its app_data_dir), so either client
/// resumes the other's accounts. `--data-dir` points it anywhere else.
pub fn default_data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    if let Some(dir) = crate::android::data_dir() {
        return dir.clone();
    }
    dirs::data_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("io.vectorapp")
}

#[cfg(not(target_family = "wasm"))]
/// Core and its runtime, once per process: on Android a push can start the process, and open
/// its account, before there is a window.
pub(crate) fn core(data_dir: PathBuf) -> &'static tokio::runtime::Runtime {
    static CORE: OnceLock<()> = OnceLock::new();
    CORE.get_or_init(|| {
        // Every session starts blocked until its stored network is loaded, as on desktop.
        vector_core::transport::strict_boot();
        vector_core::net::set_app_version(env!("CARGO_PKG_VERSION"));
        vector_core::db::set_app_version(env!("CARGO_PKG_VERSION").to_string());
        #[cfg(not(target_os = "android"))]
        if let Some(dl) = dirs::download_dir() {
            vector_core::db::set_download_dir(dl.join("vector"));
        }
        // The Tauri client's folders: the app's media folder, and Download/Vector from Android 11.
        #[cfg(target_os = "android")]
        {
            use vector_media::android::storage;
            if let Some(dir) = storage::external_media_dir() {
                vector_core::db::set_download_dir(dir.into());
            }
            if let Some(dir) = storage::public_dir() {
                vector_core::db::set_public_dir(dir.into());
            }
        }
        let _ = std::fs::create_dir_all(&data_dir);
        device::init(Some(data_dir.clone()));
        crate::tradeoffs::apply();
        vector_core::VectorCore::init(vector_core::CoreConfig {
            data_dir,
            event_emitter: Some(Box::new(Emitter)),
        })
        .expect("vector-core init");
        vector_core::requests::enable_shield();
    });
    let rt = RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .thread_name("vector-core")
            .enable_all()
            .build()
            .expect("tokio runtime")
    });
    tauri::async_runtime::set(rt.handle().clone());
    rt
}

#[cfg(not(target_family = "wasm"))]
/// Start core: the runtime, the emitter, the profile processor and the remembered account.
pub fn start(data_dir: PathBuf) -> mpsc::UnboundedReceiver<UiEvent> {
    let (tx, rx) = mpsc::unbounded();
    let _ = SINK.set(tx);
    let rt = core(data_dir);
    tauri::set_local_data_dir(models_home());
    if let Ok(dir) = vector_core::db::get_app_data_dir() {
        tauri::set_data_dir(dir.clone());
    }
    let _ = vector_media::TAURI_APP.set(tauri::AppHandle::new(engine_sink));
    notify::install();
    {
        let _guard = rt.enter();
        // Calls take the engine as they find it and register for device changes once, here.
        vector_media::audio_engine::AudioEngine::init();
        crate::calls::session::install();
    }
    crate::miniapp::init(|n| match n {
        crate::miniapp::Notice::Failed(e) => emit("show_toast", serde_json::Value::String(e)),
        crate::miniapp::Notice::Refused(msg, code) => emit("player_refused", serde_json::json!({ "msg": msg, "code": code })),
        crate::miniapp::Notice::Browse(url) => emit("player_browse", serde_json::Value::String(url)),
        crate::miniapp::Notice::SendToChat { chat, text, file } => {
            emit("xdc_send_to_chat", serde_json::json!({ "chat": chat, "text": text, "file": file }))
        }
        crate::miniapp::Notice::ImportFiles { id, filter } => {
            emit("xdc_import", serde_json::json!({ "id": id, "filter": filter }))
        }
        crate::miniapp::Notice::AskPublic(g) => emit(
            "miniapp_ask_public",
            serde_json::json!({ "label": g.label, "name": g.name, "chat": g.chat_id, "msg": g.message_id, "topic": g.topic, "store": g.store }),
        ),
        crate::miniapp::Notice::AskVoice { label, name } => emit("miniapp_ask_voice", serde_json::json!({ "label": label, "name": name })),
        crate::miniapp::Notice::VoiceNudge { label, npub } => emit("miniapp_voice_nudge", serde_json::json!({ "label": label, "npub": npub })),
        crate::miniapp::Notice::Opened | crate::miniapp::Notice::Closed => emit("miniapp_games", serde_json::Value::Null),
        crate::miniapp::Notice::Overlay(label, open) => emit("miniapp_overlay", serde_json::json!({ "label": label, "open": open })),
        crate::miniapp::Notice::Parked(label, played) => emit("miniapp_parked", serde_json::json!({ "label": label, "played": played })),
        crate::miniapp::Notice::Sc(ev, v) => emit("sc_widget", serde_json::json!({ "ev": ev, "v": v })),
        crate::miniapp::Notice::ScGone => emit("sc_widget", serde_json::json!({ "ev": "gone" })),
        crate::miniapp::Notice::InlineFullscreen(on) => emit("inline_player", serde_json::json!({ "ev": "fullscreen", "on": on })),
        crate::miniapp::Notice::InlineGone => emit("inline_player", serde_json::json!({ "ev": "gone" })),
    });
    {
        let _guard = rt.enter();
        transport::spawn_ready_listener();
        crate::quitguard::watch();
    }
    // spawn-detached: the sweep expires messages for whichever account is live, as on desktop.
    rt.spawn(vector_core::self_destruct::run_sweeper_loop());
    // spawn-detached: the processor serves whichever account is live, as on desktop.
    rt.spawn(vector_core::profile::sync::start_profile_sync_processor(
        Arc::new(sync::ProfileHandler),
    ));
    // spawn-detached: housekeeping for whichever account is live, on the desktop's 45 s beat.
    rt.spawn(async {
        let mut beat = vector_core::rt::time::interval(std::time::Duration::from_secs(45));
        loop {
            beat.tick().await;
            maintenance().await;
        }
    });
    rx
}

#[cfg(not(target_family = "wasm"))]
/// Retry profiles that never loaded, then let go of what sat idle: decoded sounds, the
/// Whisper model, and messages of chats the timeline isn't showing (it pages from the
/// database, so core keeps only each chat's tail).
async fn maintenance() {
    vector_core::profile::sync::sync_all_profiles().await;
    let mut freed = false;
    if let Ok(engine) = vector_media::audio_engine::AudioEngine::get() {
        freed |= engine.evict_idle() > 0;
    }
    #[cfg(speech)]
    {
        freed |= vector_media::whisper::check_ctx_ttl();
    }
    freed |= vector_core::STATE.lock().await.trim_unheld_chats() > 0;
    if freed {
        crate::trim::soon();
    }
}

#[cfg(not(target_family = "wasm"))]
fn engine_sink(event: &str, payload: serde_json::Value) {
    if (event.starts_with("audio_") && event != "audio_devices_changed") || event.starts_with("whisper_") {
        crate::audio::engine_event(event, payload);
    } else {
        emit(event, payload);
    }
}

#[cfg(not(target_family = "wasm"))]
/// Without core (fixtures), the shared audio engine still needs a runtime and its events.
pub fn fixture_runtime() {
    static AUDIO_RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    let rt = AUDIO_RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("vector-audio")
            .enable_all()
            .build()
            .expect("tokio runtime")
    });
    tauri::async_runtime::set(rt.handle().clone());
    tauri::set_local_data_dir(models_home());
    tauri::set_data_dir(std::env::temp_dir().join("vector-app-fixtures"));
    let _ = vector_media::TAURI_APP.set(tauri::AppHandle::new(crate::audio::engine_event));
}

#[cfg(not(target_family = "wasm"))]
/// The desktop client's local data folder: Whisper models live under it, so one download
/// serves both clients.
fn models_home() -> PathBuf {
    #[cfg(target_os = "android")]
    if let Some(dir) = crate::android::data_dir() {
        return dir.clone();
    }
    dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("io.vectorapp")
}

/// Run `fut` on core's runtime; the receiver resolves with its output. Like a Tauri command,
/// the call is unbound: account work it starts binds itself with `db::spawn_bound`. Without a
/// backend (fixtures) the receiver closes unanswered.
#[cfg(target_family = "wasm")]
pub fn run<T: 'static, F: Future<Output = T> + 'static>(fut: F) -> oneshot::Receiver<T> {
    let (tx, rx) = oneshot::channel();
    // spawn-detached: an unbound UI call, the equivalent of a Tauri command.
    wasm_bindgen_futures::spawn_local(async move {
        let _ = tx.send(fut.await);
    });
    rx
}

/// `Send` where the work runs on another thread; the page runs everything on its own.
#[cfg(not(target_family = "wasm"))]
pub trait MaybeSend: Send {}
#[cfg(not(target_family = "wasm"))]
impl<T: Send> MaybeSend for T {}
#[cfg(target_family = "wasm")]
pub trait MaybeSend {}
#[cfg(target_family = "wasm")]
impl<T> MaybeSend for T {}

#[cfg(not(target_family = "wasm"))]
pub fn run<T, F>(fut: F) -> oneshot::Receiver<T>
where
    T: Send + 'static,
    F: Future<Output = T> + Send + 'static,
{
    let (tx, rx) = oneshot::channel();
    if let Some(rt) = RT.get() {
        // spawn-detached: an unbound UI call, the equivalent of a Tauri command.
        rt.spawn(async move {
            let _ = tx.send(fut.await);
        });
    } else if cfg!(feature = "devctl") && (std::env::var_os("VECTOR_GIF_DIR").is_some() || std::env::var_os("VECTOR_VISION_BASE").is_some()) {
        // Fixtures have no runtime; the offline GIF source and a local Vector Vision server still need their futures run.
        crate::thread::spawn(move || {
            if let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() {
                let _ = tx.send(rt.block_on(fut));
            }
        });
    }
    rx
}

/// Whether this device can record: a browser keeps the microphone off outside a secure context,
/// and Tor Browser leaves it out entirely.
#[cfg(target_family = "wasm")]
pub fn mic_available() -> bool {
    thread_local! {
        static AVAILABLE: bool = {
            use js_sys::Reflect;
            let nav = Reflect::get(&js_sys::global(), &"navigator".into()).unwrap_or_default();
            let media = Reflect::get(&nav, &"mediaDevices".into()).unwrap_or_default();
            media.is_object() && Reflect::get(&media, &"getUserMedia".into()).is_ok_and(|f| f.is_function())
        };
    }
    AVAILABLE.with(|a| *a)
}

#[cfg(not(target_family = "wasm"))]
pub fn mic_available() -> bool {
    true
}

/// The core's copy of a profile's detail for [`crate::data::details`]; `Err` while the core is busy.
pub fn profile_detail(npub: &str) -> Result<Option<crate::data::ProfileDetail>, ()> {
    let state = vector_core::STATE.try_lock().map_err(|_| ())?;
    Ok(state.get_profile(npub).map(|p| crate::data::ProfileDetail::from_slim(vector_core::SlimProfile::from_profile(p, &state.interner))))
}

/// Sends a profile the core was too busy to read as a profile update, once it is free.
pub fn fetch_profile_detail(npub: &str) {
    let npub = npub.to_string();
    let _ = run(async move {
        let slim = {
            let state = vector_core::STATE.lock().await;
            state.get_profile(&npub).map(|p| vector_core::SlimProfile::from_profile(p, &state.interner))
        };
        if let Some(slim) = slim {
            vector_core::emit_event("profile_update", &slim);
        }
    });
}

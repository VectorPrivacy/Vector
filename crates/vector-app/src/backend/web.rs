//! Core in the browser: no tokio runtime (vector-core's `rt` drives tasks on the event loop),
//! databases in the browser's SQLite VFS, and the page's storage instead of folders.

use std::path::PathBuf;
use std::sync::Arc;

use futures::channel::mpsc;
use sqlite_wasm_rs::WasmOsCallback;
use sqlite_wasm_vfs::relaxed_idb::{self, RelaxedIdbCfg};

use super::{Emitter, SINK, UiEvent, sync};

const APP_DATA: &str = "/vector";

pub fn default_data_dir() -> PathBuf {
    PathBuf::from(APP_DATA)
}

/// How long the browser keeps what Vector stores, as the storage worker found it (`web/pool.js`):
/// "persistent" (OPFS), "session" (IndexedDB, a private window) or "memory".
pub fn storage_level() -> String {
    js_sys::Reflect::get(&js_sys::global(), &"__vectorPool".into())
        .and_then(|p| js_sys::Reflect::get(&p, &"level".into()))
        .ok()
        .and_then(|l| l.as_string())
        .unwrap_or_else(|| "memory".into())
}

/// Mount the databases where the Tauri web build keeps them, so either build opens the other's
/// accounts: its OPFS pool, or IndexedDB in a private window, or memory.
async fn mount_storage() -> String {
    let level = storage_level();
    // Neither the page's mirror nor IndexedDB syncs to disk, and neither shares memory for WAL.
    vector_core::db::set_relaxed_durability(true);
    let mounted = match level.as_str() {
        "persistent" => super::webvfs::install::<WasmOsCallback>(),
        "session" => relaxed_idb::install::<WasmOsCallback>(&RelaxedIdbCfg::default(), true)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string()),
        _ => Ok(()),
    };
    match mounted {
        Ok(()) => level,
        Err(e) => format!("memory ({level} failed: {e})"), // i18n-exempt: storage log
    }
}

/// Start core: storage, the emitter, the profile processor and the remembered account. Done
/// before the window opens, so the UI boots onto a ready core as it does natively.
pub async fn start_web(data_dir: PathBuf) -> Result<mpsc::UnboundedReceiver<UiEvent>, String> {
    let (tx, rx) = mpsc::unbounded();
    let _ = SINK.set(tx);
    {
        let storage = mount_storage().await;
        vector_core::log_info!("[Web] storage: {storage}");
        vector_core::requests::enable_shield();
        vector_core::net::set_app_version(env!("CARGO_PKG_VERSION"));
        vector_core::db::set_app_version(env!("CARGO_PKG_VERSION").to_string());
        vector_core::db::set_download_dir(PathBuf::from("/downloads"));
        super::device::init(Some(data_dir.clone()));
        crate::tradeoffs::apply();
        let key_dir = data_dir.clone();
        vector_core::VectorCore::init(vector_core::CoreConfig { data_dir, event_emitter: Some(Box::new(Emitter)) })
            .map_err(|e| format!("vector-core init: {e}"))?; // i18n-exempt: developer error
        cache_key(&key_dir).await;
        serve_files();
        vector_media::audio_engine::set_sink(crate::audio::engine_event);
        crate::calls::session::install();
        vector_media::whisper::install(crate::audio::engine_event).await;
        super::translate::init_web().await;
        crate::miniapp::init(|n| match n {
            crate::miniapp::Notice::Failed(e) => super::emit("show_toast", serde_json::Value::String(e)),
            crate::miniapp::Notice::SendToChat { chat, text, file } => {
                super::emit("xdc_send_to_chat", serde_json::json!({ "chat": chat, "text": text, "file": file }))
            }
            crate::miniapp::Notice::ImportFiles { id, filter } => {
                super::emit("xdc_import", serde_json::json!({ "id": id, "filter": filter }))
            }
            crate::miniapp::Notice::AskPublic(g) => super::emit(
                "miniapp_ask_public",
                serde_json::json!({ "label": g.label, "name": g.name, "chat": g.chat_id, "msg": g.message_id, "topic": g.topic, "store": g.store }),
            ),
            crate::miniapp::Notice::VoiceNudge { label, npub } => super::emit("miniapp_voice_nudge", serde_json::json!({ "label": label, "npub": npub })),
            crate::miniapp::Notice::Overlay(label, open) => super::emit("miniapp_overlay", serde_json::json!({ "label": label, "open": open })),
            crate::miniapp::Notice::Parked(label, played) => super::emit("miniapp_parked", serde_json::json!({ "label": label, "played": played })),
            crate::miniapp::Notice::Opened | crate::miniapp::Notice::Closed => super::emit("miniapp_games", serde_json::Value::Null),
            _ => {}
        });
        gpui::web_files::set_drop_holder(|name, bytes| {
            super::pasted::hold_named(bytes, &vector_core::crypto::sanitize_filename(name))
        });
        gpui::web_files::set_path_prompt(|options| {
            let (tx, rx) = futures::channel::oneshot::channel();
            if !options.files {
                let _ = tx.send(Ok(None));
                return rx;
            }
            let accept: Vec<String> = options
                .filters
                .iter()
                .flatten()
                .flat_map(|(_, exts)| exts.iter().map(|e| format!(".{e}")))
                .collect();
            let picking = super::webpick::files(options.multiple, &accept.join(","));
            // spawn-detached: hands the picked files back; owns no account state.
            wasm_bindgen_futures::spawn_local(async move {
                let paths = picking.await;
                let _ = tx.send(Ok((!paths.is_empty()).then_some(paths)));
            });
            rx
        });
        // spawn-detached: lists the shared picture cache, keyed by URL; owns no account state.
        vector_core::rt::spawn(super::images::store::index());
        super::notify::install();
        // spawn-detached: the processor serves whichever account is live, as on desktop.
        vector_core::rt::spawn(vector_core::profile::sync::start_profile_sync_processor(Arc::new(sync::ProfileHandler)));
        // spawn-detached: the sweep expires messages for whichever account is live, as on desktop.
        vector_core::rt::spawn(vector_core::self_destruct::run_sweeper_loop());
        crate::quitguard::watch();
        // spawn-detached: housekeeping for whichever account is live, on the desktop's 45 s beat.
        vector_core::rt::spawn(async {
            let mut beat = vector_core::rt::time::interval(std::time::Duration::from_secs(45));
            loop {
                beat.tick().await;
                vector_core::profile::sync::sync_all_profiles().await;
                if vector_core::STATE.lock().await.trim_unheld_chats() > 0 {
                    crate::trim::soon();
                }
            }
        });
    }
    Ok(rx)
}

/// The install's Vector Cache key, kept in the browser's store beside the databases.
async fn cache_key(dir: &std::path::Path) {
    let path = dir.join("vcache.key");
    let key: [u8; 32] = match vector_core::webfiles::read(&path).await.ok().and_then(|b| b.try_into().ok()) {
        Some(key) => key,
        None => {
            let key = rand::random::<[u8; 32]>();
            if let Err(e) = vector_core::webfiles::write(&path, &key).await {
                vector_core::log_warn!("[Web] cache key not kept: {}", e);
                return;
            }
            key
        }
    };
    vector_core::vcache::install_key(key);
}

type FileAsk = (PathBuf, futures::channel::oneshot::Sender<Result<Vec<u8>, String>>);
static FILE_ASKS: std::sync::OnceLock<mpsc::UnboundedSender<FileAsk>> = std::sync::OnceLock::new();

/// Pictures GPUI names by path, read from the browser's store. Asset loads run on worker
/// threads, and only this thread reaches the store, so each read is posted here.
fn serve_files() {
    let (tx, mut rx) = mpsc::unbounded::<FileAsk>();
    if FILE_ASKS.set(tx).is_err() {
        return;
    }
    // spawn-detached: reads files for the renderer; owns no account state.
    wasm_bindgen_futures::spawn_local(async move {
        use futures::StreamExt;
        while let Some((path, reply)) = rx.next().await {
            // spawn-detached: one file read; owns no account state.
            wasm_bindgen_futures::spawn_local(async move {
                let out = vector_core::webfiles::read(&path)
                    .await
                    .and_then(|bytes| vector_core::vcache::unseal(bytes).map(|mut b| std::mem::take(&mut *b)));
                let _ = reply.send(out);
            });
        }
    });
    gpui::web_files::set_reader(|name| ask_file(name.strip_prefix(crate::pic::SEALED).unwrap_or(name)));
}

/// A stored file's plaintext, from any thread; `None` for a name that is no path.
pub fn ask_file(path: &str) -> Option<futures::channel::oneshot::Receiver<Result<Vec<u8>, String>>> {
    if !path.starts_with('/') {
        return None;
    }
    let (tx, rx) = futures::channel::oneshot::channel();
    FILE_ASKS.get()?.unbounded_send((PathBuf::from(path), tx)).ok()?;
    Some(rx)
}

/// Fixtures need nothing started on the web.
pub fn fixture_runtime() {}

/// With no account left, what this browser kept for any of them goes too.
pub async fn forget_last_account() {
    if let Ok(data) = vector_core::db::get_app_data_dir() {
        vector_core::webfiles::remove(&data.join("cache")).await;
        super::images::store::forget_all();
    }
    vector_core::webfiles::remove(&vector_core::db::get_download_dir()).await;
    if let Some(store) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = store.remove_item("vector-web"); // i18n-exempt: storage key
    }
}

/// The flag vectorapp.io/go's probe reads: this browser has signed in to Vector Web.
pub fn mark_signed_in() {
    use wasm_bindgen::JsCast;
    let global = js_sys::global();
    let Ok(store) = js_sys::Reflect::get(&global, &"localStorage".into()) else { return };
    if let Ok(set) = js_sys::Reflect::get(&store, &"setItem".into())
        && let Ok(set) = set.dyn_into::<js_sys::Function>()
    {
        let _ = set.call2(&store, &"vector-web".into(), &"1".into());
    }
}

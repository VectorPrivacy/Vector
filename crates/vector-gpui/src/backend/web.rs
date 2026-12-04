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
        vector_core::VectorCore::init(vector_core::CoreConfig { data_dir, event_emitter: Some(Box::new(Emitter)) })
            .map_err(|e| format!("vector-core init: {e}"))?; // i18n-exempt: developer error
        super::notify::install();
        // spawn-detached: the processor serves whichever account is live, as on desktop.
        vector_core::rt::spawn(vector_core::profile::sync::start_profile_sync_processor(Arc::new(sync::ProfileHandler)));
        // spawn-detached: the sweep expires messages for whichever account is live, as on desktop.
        vector_core::rt::spawn(vector_core::self_destruct::run_sweeper_loop());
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

/// Fixtures need nothing started on the web.
pub fn fixture_runtime() {}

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

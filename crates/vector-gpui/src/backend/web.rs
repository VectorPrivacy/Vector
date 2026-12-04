//! Core in the browser: no tokio runtime (vector-core's `rt` drives tasks on the event loop),
//! databases in the browser's SQLite VFS, and the page's storage instead of folders.

use std::path::PathBuf;
use std::sync::Arc;

use futures::channel::mpsc;
use sqlite_wasm_rs::WasmOsCallback;
use sqlite_wasm_vfs::relaxed_idb::{self, RelaxedIdbCfg};
use sqlite_wasm_vfs::sahpool::{self, OpfsSAHPoolCfgBuilder};

use super::{Emitter, SINK, UiEvent, sync};

const APP_DATA: &str = "/vector";

/// One slot per database file and per journal; the default six run out by the fifth account.
const POOL_SLOTS: u32 = 48;

pub fn default_data_dir() -> PathBuf {
    PathBuf::from(APP_DATA)
}

/// Mount OPFS where this thread may (a worker), else IndexedDB (databases held in memory and
/// mirrored there), else memory alone.
async fn mount_storage() -> &'static str {
    let cfg = OpfsSAHPoolCfgBuilder::new().directory("vector-gpui").build();
    if let Ok(pool) = sahpool::install::<WasmOsCallback>(&cfg, true).await
        && pool.reserve_minimum_capacity(POOL_SLOTS).await.is_ok()
    {
        return "opfs";
    }
    // Neither IndexedDB mirroring nor memory syncs to disk, and neither shares memory for WAL.
    vector_core::db::set_relaxed_durability(true);
    let idb = RelaxedIdbCfg { vfs_name: "vector-gpui-idb".into(), ..RelaxedIdbCfg::default() };
    match relaxed_idb::install::<WasmOsCallback>(&idb, true).await {
        Ok(_) => "indexeddb",
        Err(_) => "memory",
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
            .map_err(|e| format!("vector-core init: {e}"))?;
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

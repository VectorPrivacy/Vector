//! Steam games by AppID: name and picture URLs from Steam's keyless store lookup, asked once per
//! game in batches (through the media proxy when it's on) and kept sealed on disk for 30 days.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use vector_core::presence::steam::{self, StoreInfo};

/// A lookup's answer stays good this long.
const KEEP_SECS: u64 = 30 * 24 * 3600;
/// A failed lookup is tried again after this long.
const RETRY_MS: u64 = 10 * 60 * 1000;
/// AppIDs asked for within this window go out in one lookup.
const BATCH_MS: u64 = 250;

enum Entry {
    Known(StoreInfo),
    /// Asked for, or failed at this time (ms).
    Pending(u64),
}

/// Public store data: the same for every account, so held per process.
static KNOWN: Mutex<Option<HashMap<u32, Entry>>> = Mutex::new(None);
static QUEUE: Mutex<Option<HashSet<u32>>> = Mutex::new(None);

/// What the store says about `app`, if known. The first ask queues a lookup; `steam_info`
/// announces the answer.
/// Whether the store calls `app` a game; true until it has said.
pub fn is_game(app: u32) -> bool {
    if let Some(Some(Entry::Known(i))) = KNOWN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|m| m.get(&app)) {
        return i.is_game();
    }
    info(app).is_none_or(|i| i.is_game())
}

pub fn info(app: u32) -> Option<StoreInfo> {
    if !steam::app_ok(app) {
        return None;
    }
    let now = vector_core::clock::now_ms();
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let map = known.get_or_insert_with(HashMap::new);
    match map.get(&app) {
        Some(Entry::Known(i)) => return Some(i.clone()),
        Some(Entry::Pending(at)) if now.saturating_sub(*at) < RETRY_MS => return None,
        _ => {}
    }
    if let Some(info) = read_disk(app) {
        map.insert(app, Entry::Known(info.clone()));
        return Some(info);
    }
    map.insert(app, Entry::Pending(now));
    drop(known);
    let first = {
        let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        let q = q.get_or_insert_with(HashSet::new);
        let first = q.is_empty();
        q.insert(app);
        first
    };
    if first {
        let _ = super::run(async {
            vector_core::rt::time::sleep(std::time::Duration::from_millis(BATCH_MS)).await;
            flush().await;
        });
    }
    None
}

async fn flush() {
    let apps: Vec<u32> = QUEUE.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default().into_iter().collect();
    for chunk in apps.chunks(steam::ITEMS_BATCH) {
        let Ok(v) = get_json(&steam::items_url(chunk)).await else { continue };
        let items = steam::parse_items(&v);
        {
            let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
            let map = known.get_or_insert_with(HashMap::new);
            for i in &items {
                map.insert(i.app, Entry::Known(i.clone()));
            }
        }
        for i in &items {
            write_disk(i);
        }
        if !items.is_empty() {
            vector_core::emit_event("steam_info", &serde_json::json!({}));
        }
    }
}

async fn get_json(url: &str) -> Result<serde_json::Value, ()> {
    let client = vector_core::net::shared_http_client();
    let resp = vector_core::net::proxied_request(&client, reqwest::Method::GET, url).await.send().await.map_err(|_| ())?;
    if !resp.status().is_success() || resp.content_length().is_some_and(|n| n > 1024 * 1024) {
        return Err(());
    }
    resp.json().await.map_err(|_| ())
}

#[cfg(not(target_family = "wasm"))]
fn disk_path(app: u32) -> Option<std::path::PathBuf> {
    let dir = vector_core::db::get_app_data_dir().ok()?.join("cache").join("steam_apps");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join(format!("{app}.json")))
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Disk {
    at: u64,
    info: StoreInfo,
}

#[cfg(not(target_family = "wasm"))]
fn read_disk(app: u32) -> Option<StoreInfo> {
    let path = disk_path(app)?;
    let plain = vector_core::vcache::read(&path).ok()?;
    let d: Disk = serde_json::from_slice(&plain).ok()?;
    let fresh = vector_core::clock::now_secs().saturating_sub(d.at) < KEEP_SECS;
    if !fresh {
        let _ = std::fs::remove_file(&path);
    }
    (fresh && d.info.app == app).then_some(d.info)
}

#[cfg(not(target_family = "wasm"))]
fn write_disk(info: &StoreInfo) {
    let Some(path) = disk_path(info.app) else { return };
    let Ok(json) = serde_json::to_vec(&Disk { at: vector_core::clock::now_secs(), info: info.clone() }) else { return };
    let _ = vector_core::vcache::write(&path, &json);
}

#[cfg(target_family = "wasm")]
fn read_disk(_app: u32) -> Option<StoreInfo> {
    None
}

#[cfg(target_family = "wasm")]
fn write_disk(_info: &StoreInfo) {}

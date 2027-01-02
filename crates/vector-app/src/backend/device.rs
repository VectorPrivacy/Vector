//! This device's own preferences (the Tauri client keeps these in `localStorage`): a JSON
//! map in the data directory, never synced and never per account.

use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::{Map, Value};

static STORE: Mutex<Option<(Option<PathBuf>, Map<String, Value>)>> = Mutex::new(None);

/// Load the map from `dir`; without one (fixtures) it lives in memory only.
pub fn init(dir: Option<PathBuf>) {
    let path = dir.map(|d| d.join("device.json"));
    let map = path
        .as_ref()
        .and_then(|p| read(p))
        .and_then(|b| serde_json::from_slice::<Map<String, Value>>(&b).ok())
        .unwrap_or_default();
    *STORE.lock().unwrap_or_else(|e| e.into_inner()) = Some((path, map));
}

pub fn get(key: &str) -> Option<String> {
    let guard = STORE.lock().unwrap_or_else(|e| e.into_inner());
    guard
        .as_ref()?
        .1
        .get(key)
        .and_then(|v| v.as_str())
        .map(String::from)
}

pub fn set(key: &str, value: impl Into<String>) {
    let mut guard = STORE.lock().unwrap_or_else(|e| e.into_inner());
    let (path, map) = guard.get_or_insert_with(|| (None, Map::new()));
    map.insert(key.to_string(), Value::String(value.into()));
    save(path.as_deref(), map);
}

/// Drop what was kept under a removed account's name.
pub fn forget_account(npub: &str) {
    let mut guard = STORE.lock().unwrap_or_else(|e| e.into_inner());
    let Some((path, map)) = guard.as_mut() else { return };
    let before = map.len();
    map.retain(|key, _| !key.contains(npub));
    if map.len() != before {
        save(path.as_deref(), map);
    }
}

fn save(path: Option<&std::path::Path>, map: &Map<String, Value>) {
    if let Some(path) = path {
        if let Ok(bytes) = serde_json::to_vec(map) {
            write(path, &bytes);
        }
    }
}

#[cfg(not(target_family = "wasm"))]
fn read(path: &std::path::Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
}

#[cfg(not(target_family = "wasm"))]
fn write(path: &std::path::Path, bytes: &[u8]) {
    let _ = std::fs::write(path, bytes);
}

/// The browser has no files the page can read at once, so these live in `localStorage`.
#[cfg(target_family = "wasm")]
fn read(path: &std::path::Path) -> Option<Vec<u8>> {
    let store = web_sys::window()?.local_storage().ok()??;
    store.get_item(&path.to_string_lossy()).ok()?.map(String::into_bytes)
}

#[cfg(target_family = "wasm")]
fn write(path: &std::path::Path, bytes: &[u8]) {
    let Some(store) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else { return };
    let _ = store.set_item(&path.to_string_lossy(), &String::from_utf8_lossy(bytes));
}

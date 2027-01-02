//! A window's WebXDC state: `setUpdateListener` / `sendUpdate` over core's live instance, an app
//! played alone (synced to this account's other devices), or memory only for an app message with
//! no shared state.
//! Each host hands over how to reach its page.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use serde_json::Value;
use vector_core::xdc_state::app::{Opened, Solo};
use vector_core::xdc_state::live::Live;

/// Delivers a list of updates to the page's listener channel `.0`.
pub type Sink = Arc<dyn Fn(u64, Value) + Send + Sync>;

type Listener = Arc<Mutex<Option<u64>>>;

/// What a window's updates go through.
pub enum Mode {
    Shared(Opened),
    /// Played alone: the app's storage key, its App Store id or file hash.
    Solo(String),
    /// An app message that carries no shared state.
    Unshared,
}

enum Store {
    Live(Live),
    Memory(Vec<Value>),
}

struct Window {
    store: Store,
    listener: Listener,
    sink: Sink,
}

static WINDOWS: LazyLock<Mutex<HashMap<String, Window>>> = LazyLock::new(Default::default);

fn windows() -> std::sync::MutexGuard<'static, HashMap<String, Window>> {
    WINDOWS.lock().unwrap_or_else(|e| e.into_inner())
}

fn push(sink: &Sink, listener: &Listener, list: Vec<Value>) {
    if list.is_empty() {
        return;
    }
    if let Some(id) = *listener.lock().unwrap_or_else(|e| e.into_inner()) {
        sink(id, Value::Array(list));
    }
}

#[cfg_attr(target_family = "wasm", allow(dead_code))]
pub fn registered(label: &str) -> bool {
    windows().contains_key(label)
}

/// Window `label` plays `opened` from now on, its listener kept; false when it has no state yet.
pub fn reseat(label: &str, opened: Opened) -> bool {
    let mut all = windows();
    let Some(w) = all.get_mut(label) else { return false };
    let (s, l) = (w.sink.clone(), w.listener.clone());
    w.store = Store::Live(Live::start(opened, move |list| push(&s, &l, list)));
    true
}

/// Window `label` runs in `mode`; the first registration stands.
pub fn register(label: &str, mode: Mode, sink: Sink) {
    let mut all = windows();
    if all.contains_key(label) {
        return;
    }
    let listener: Listener = Arc::default();
    let store = match mode {
        Mode::Shared(o) => {
            let (s, l) = (sink.clone(), listener.clone());
            Store::Live(Live::start(o, move |list| push(&s, &l, list)))
        }
        Mode::Solo(key) => {
            let (s, l) = (sink.clone(), listener.clone());
            Store::Live(Live::solo(Solo::open(&key), move |list| push(&s, &l, list)))
        }
        Mode::Unshared => Store::Memory(Vec::new()),
    };
    all.insert(label.to_string(), Window { store, listener, sink });
}

fn stamp(mut update: Value, serial: usize, max: usize) -> Value {
    if let Some(o) = update.as_object_mut() {
        o.insert("serial".into(), serial.into());
        o.insert("max_serial".into(), max.into());
    }
    update
}

const GONE: &str = "Mini App instance not found"; // i18n-exempt: reply to the Mini App's script

/// `setUpdateListener(cb, serial)`: what the store holds above `serial`; later updates go to `channel`.
pub fn get_updates(label: &str, serial: u64, channel: Option<u64>) -> Result<Value, String> {
    let all = windows();
    let w = all.get(label).ok_or(GONE)?;
    if channel.is_some() {
        *w.listener.lock().unwrap_or_else(|e| e.into_inner()) = channel;
    }
    let list = match &w.store {
        Store::Live(live) => live.driven.updates_after(serial)?,
        Store::Memory(kept) => {
            let max = kept.len();
            kept.iter().enumerate().skip(serial as usize).map(|(i, u)| stamp(u.clone(), i + 1, max)).collect()
        }
    };
    Ok(Value::Array(list))
}

/// `sendUpdate(update)`: stored, echoed to this window's listener, and sent on the next flush.
pub fn send_update(label: &str, update: Value) -> Result<Value, String> {
    let (echo, sink, listener) = {
        let mut all = windows();
        let w = all.get_mut(label).ok_or(GONE)?;
        let echo = match &mut w.store {
            Store::Live(live) => live.send(&update)?,
            Store::Memory(kept) => {
                kept.push(update);
                let n = kept.len();
                kept.last().cloned().map(|u| stamp(u, n, n))
            }
        };
        (echo, w.sink.clone(), w.listener.clone())
    };
    push(&sink, &listener, echo.into_iter().collect());
    Ok(Value::Null)
}

/// The window closed: its unsent updates still go.
pub fn close(label: &str) {
    let gone = windows().remove(label);
    drop(gone);
}

/// Windows showing instance `topic`, or app message `message_id`.
pub fn labels_of(topic: Option<&str>, message_id: Option<&str>) -> Vec<String> {
    windows()
        .iter()
        .filter(|(_, w)| {
            matches!(&w.store, Store::Live(l) if l.opened().is_some_and(|o|
                topic.is_some_and(|t| o.topic == t) || message_id.is_some_and(|m| o.message_id == m)))
        })
        .map(|(k, _)| k.clone())
        .collect()
}

/// `importFiles`' filter: any listed extension or MIME type (`type/*` covers the type), or
/// anything when it lists neither.
pub fn accepts(extensions: &[String], mime_types: &[String], ext: &str, mime: &str) -> bool {
    if extensions.is_empty() && mime_types.is_empty() {
        return true;
    }
    extensions.iter().any(|e| e.trim_start_matches('.').eq_ignore_ascii_case(ext))
        || mime_types.iter().any(|m| match m.strip_suffix("/*") {
            Some(kind) => mime.split('/').next().is_some_and(|k| k.eq_ignore_ascii_case(kind)),
            None => m.eq_ignore_ascii_case(mime),
        })
}

/// What an `importFiles` picker offers.
#[derive(Clone, Debug, Default, serde::Deserialize, serde::Serialize)]
pub struct ImportFilter {
    #[serde(default)]
    pub extensions: Vec<String>,
    #[serde(default)]
    pub mime_types: Vec<String>,
    #[serde(default)]
    pub multiple: bool,
}

type Picked = futures::channel::oneshot::Sender<Vec<std::path::PathBuf>>;

static IMPORTS: LazyLock<Mutex<HashMap<u64, Picked>>> = LazyLock::new(Default::default);

/// The `importFiles` picker `id` closed on `paths` (none when cancelled).
pub fn imported(id: u64, paths: Vec<std::path::PathBuf>) {
    if let Some(tx) = IMPORTS.lock().unwrap_or_else(|e| e.into_inner()).remove(&id) {
        let _ = tx.send(paths);
    }
}

/// `importFiles(filter)`: `ask` opens picker `id`; what the person picks comes back as
/// `{ name, mime, base64 }`.
pub async fn import_files(filter: ImportFilter, ask: impl FnOnce(u64, ImportFilter)) -> Value {
    use base64::Engine;
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (tx, rx) = futures::channel::oneshot::channel();
    IMPORTS.lock().unwrap_or_else(|e| e.into_inner()).insert(id, tx);
    ask(id, filter.clone());
    let mut out = Vec::new();
    for path in rx.await.unwrap_or_default() {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let mime = vector_core::crypto::mime_from_extension(&ext).to_string();
        if !accepts(&filter.extensions, &filter.mime_types, &ext, &mime) {
            continue;
        }
        let read = vector_core::rt::spawn_blocking(move || crate::backend::pasted::read(&path)).await;
        let Ok(Ok(bytes)) = read else { continue };
        out.push(serde_json::json!({ "name": name, "mime": mime, "base64": base64::engine::general_purpose::STANDARD.encode(&bytes[..]) }));
        if !filter.multiple {
            break;
        }
    }
    Value::Array(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_import_filter_takes_extensions_and_mime_kinds() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(accepts(&[], &[], "zip", "application/zip"));
        assert!(accepts(&s(&[".PNG"]), &[], "png", "image/png"));
        assert!(accepts(&[], &s(&["image/*"]), "jpg", "image/jpeg"));
        assert!(!accepts(&s(&["txt"]), &s(&["image/*"]), "zip", "application/zip"));
    }

    #[test]
    fn an_unshared_app_hears_its_own_updates_in_serial_order() {
        let heard = Arc::new(Mutex::new(Vec::new()));
        let h = heard.clone();
        register("solo-test", Mode::Unshared, Arc::new(move |id, v| h.lock().unwrap().push((id, v))));
        send_update("solo-test", serde_json::json!({ "payload": 1 })).unwrap();
        let first = get_updates("solo-test", 0, Some(7)).unwrap();
        assert_eq!(first[0]["serial"], 1);
        send_update("solo-test", serde_json::json!({ "payload": 2 })).unwrap();
        let got = heard.lock().unwrap().clone();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].0, 7);
        assert_eq!(got[0].1[0]["serial"], 2);
        assert_eq!(got[0].1[0]["max_serial"], 2);
        assert_eq!(get_updates("solo-test", 1, None).unwrap().as_array().unwrap().len(), 1);
        close("solo-test");
    }
}

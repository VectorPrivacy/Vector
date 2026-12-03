//! On-device translation: the models folder, the worker that runs them, and downloads. Models
//! are public files pinned by hash, fetched on the shared lane from Blossom by that hash first,
//! so a download names a language pair, never whose device asked.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};

use vector_translate::catalog::{self, Direction, File};
use vector_translate::store::{self, Sink, Store};
use vector_translate::{Need, Translator};

pub use vector_translate::Outcome;

/// The device key for the language messages are translated into.
const TARGET_KEY: &str = "translate_to";

static TR: OnceLock<Translator> = OnceLock::new();
/// Directions installed, and whether the detector is: read from disk once, then kept as
/// downloads and removals change them, since Settings asks for every language each frame.
static READY: Mutex<Option<(HashSet<String>, bool)>> = Mutex::new(None);

fn with_ready<T>(f: impl FnOnce(&mut (HashSet<String>, bool)) -> T) -> Option<T> {
    let store = store()?;
    let mut g = READY.lock().unwrap_or_else(|e| e.into_inner());
    let r = g.get_or_insert_with(|| (store.installed_all().iter().map(|d| d.id()).collect(), store.has_lid()));
    Some(f(r))
}

fn ready(d: &Direction) -> bool {
    with_ready(|r| r.0.contains(&d.id())).unwrap_or(false)
}

fn has_lid() -> bool {
    with_ready(|r| r.1).unwrap_or(false)
}

/// Starts the worker over `dir`. Fixtures have none: a devctl build reads models from
/// `VECTOR_TRANSLATE_DIR` so translations can be shown.
pub fn init(dir: Option<PathBuf>) {
    let dir = dir.or_else(|| {
        if cfg!(feature = "devctl") { std::env::var_os("VECTOR_TRANSLATE_DIR").map(PathBuf::from) } else { None }
    });
    let Some(dir) = dir else { return };
    let store = Store::new(dir);
    for stale in store.stale() {
        let _ = std::fs::remove_dir_all(stale);
    }
    let _ = TR.set(Translator::spawn(store, phone()));
}

fn auto_key(chat: &str) -> String {
    format!("translate_auto:{chat}")
}

/// Where there's no account database (fixtures), Auto Translate's switches live here.
static AUTO_HELD: Mutex<Option<std::collections::HashMap<String, bool>>> = Mutex::new(None);

/// Whether `chat` translates incoming messages as they arrive: an account setting per chat.
pub fn auto(chat: &str) -> bool {
    if let Some(on) = AUTO_HELD.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(chat).copied()) {
        return on;
    }
    vector_core::db::get_sql_setting(auto_key(chat)).ok().flatten().is_some()
}

pub fn set_auto(chat: &str, on: bool) {
    let saved = if on { vector_core::db::set_sql_setting(auto_key(chat), "1".into()) } else { vector_core::db::remove_setting(&auto_key(chat)) };
    if saved.is_err() {
        AUTO_HELD.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default).insert(chat.to_string(), on);
    }
}

pub fn translator() -> Option<&'static Translator> {
    TR.get()
}

pub fn store() -> Option<&'static Store> {
    TR.get().map(|t| t.store())
}

/// Phones take Firefox's Android builds and keep fewer models loaded.
pub fn phone() -> bool {
    cfg!(target_os = "android")
}

/// The language messages translate into: the chosen one, else the app's own.
pub fn target() -> String {
    if let Some(t) = super::device::get(TARGET_KEY).filter(|t| catalog::known(t)) {
        return t;
    }
    let ui = vector_i18n::language();
    if catalog::known(&ui) {
        return ui;
    }
    let base = ui.split(['-', '_']).next().unwrap_or("en");
    if catalog::known(base) { base.to_string() } else { catalog::PIVOT.to_string() }
}

pub fn set_target(lang: &str) {
    super::device::set(TARGET_KEY, lang);
}

/// Every language some model reads, by its name, the target excluded.
pub fn languages() -> &'static [&'static str] {
    catalog::languages()
}

/// The directions reading `lang` into `to` needs, in order.
pub fn route(lang: &str, to: &str) -> Option<Vec<&'static Direction>> {
    catalog::route(lang, to, phone())
}

/// Bytes on disk for `lang` read into `to`, once every direction it needs is here.
pub fn installed_size(lang: &str, to: &str) -> Option<u64> {
    let r = route(lang, to)?;
    r.iter().all(|d| ready(d)).then(|| r.iter().map(|d| d.size()).sum())
}

/// The languages ready to translate from into `to`.
pub fn ready_from(to: &str) -> Vec<&'static str> {
    languages().iter().copied().filter(|l| *l != to && installed_size(l, to).is_some()).collect()
}

/// What reading `lang` into `to` would download.
pub fn need_for(lang: &str, to: &str) -> Option<Need> {
    store()?;
    let directions: Vec<_> = route(lang, to)?.into_iter().filter(|d| !ready(d)).collect();
    Some(Need { lid: !has_lid(), directions })
}

/// What `need` downloads, in bytes.
pub fn need_bytes(need: &Need) -> u64 {
    let lid = if need.lid { store::LID.size } else { 0 };
    lid + need.directions.iter().map(|d| d.size()).sum::<u64>()
}

/// Removes the models only `lang` into `to` uses; English's own direction stays while another
/// language still pivots through it.
pub fn remove(lang: &str, to: &str) {
    let (Some(tr), Some(r)) = (translator(), route(lang, to)) else { return };
    let others: Vec<&Direction> = ready_from(to).into_iter().filter(|l| *l != lang).filter_map(|l| route(l, to)).flatten().collect();
    for d in r {
        if !others.iter().any(|o| std::ptr::eq(*o, d)) {
            tr.forget(d);
            let _ = tr.store().remove(d);
            with_ready(|r| r.0.remove(&d.id()));
        }
    }
}

/// Fetches what `need` names. `progress` runs 0 to 1000 across all of it.
pub async fn download(need: Need, progress: Arc<AtomicU32>) -> Result<(), String> {
    let store = store().ok_or_else(|| crate::t::translate_unsaved().to_string())?.clone();
    let total = need.bytes(&store).max(1);

    let mut done = 0u64;
    if need.lid && !store.has_lid() {
        fetch(&store::LID, &|| store.lid_sink(), Some(store::LID_URL.to_string()), &progress, &mut done, total).await?;
        with_ready(|r| r.1 = true);
    }
    for d in need.directions {
        for f in store.missing(d) {
            fetch(f, &|| store.sink(d, f), Some(f.mozilla_url()), &progress, &mut done, total).await?;
        }
        store.seal(d).map_err(|e| e.to_string())?;
        with_ready(|r| r.0.insert(d.id()));
    }
    progress.store(1000, Ordering::Relaxed);
    Ok(())
}

/// One file, from the first source that has it whole.
async fn fetch(
    f: &'static File,
    sink: &(dyn Fn() -> std::io::Result<Sink> + Sync),
    fallback: Option<String>,
    progress: &AtomicU32,
    done: &mut u64,
    total: u64,
) -> Result<(), String> {
    let sources = vector_core::blossom_servers::DEFAULT_BLOSSOM_SERVERS
        .iter()
        .map(|s| format!("{}/{}", s.trim_end_matches('/'), f.sha256))
        .chain(fallback);
    let mut last = String::new();
    for url in sources {
        let mut s = sink().map_err(|e| e.to_string())?;
        let got = match fetch_one(&url, &mut s, progress, *done, total).await {
            Ok(()) => s.finish().map_err(|_| crate::t::translate_mismatch().to_string()),
            Err(e) => Err(e),
        };
        match got {
            Ok(()) => {
                *done += f.size;
                return Ok(());
            }
            Err(e) => {
                vector_core::log_debug!("[Translate] {url}: {e}");
                last = e;
            }
        }
    }
    Err(last)
}

async fn fetch_one(url: &str, sink: &mut Sink, progress: &AtomicU32, done: u64, total: u64) -> Result<(), String> {
    let client = vector_core::net::build_http_client_with_options(None, Some(vector_core::net::transfer_stall()), true)?;
    let mut resp = client.get(url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(resp.status().to_string());
    }
    while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
        sink.write(&chunk).map_err(|e| e.to_string())?;
        progress.store(((done + sink.written()) * 1000 / total).min(999) as u32, Ordering::Relaxed);
    }
    Ok(())
}

/// Translates on the worker, detecting with `writer`'s other messages; the receiver resolves
/// with the outcome. `asked`: the reader asked, rather than the chat's Auto Translate.
pub fn translate(text: String, writer: vector_translate::Writer, asked: bool, from: Option<String>, to: String) -> futures::channel::oneshot::Receiver<Outcome> {
    let (tx, rx) = futures::channel::oneshot::channel();
    match translator() {
        Some(t) => t.translate(text, writer, asked, from, to, Box::new(move |o| {
            let _ = tx.send(o);
        })),
        None => {
            let _ = tx.send(Outcome::Failed(crate::t::translate_unsaved().to_string()));
        }
    }
    rx
}

/// A language's name, as the app shows Whisper's.
pub fn name(lang: &str) -> String {
    crate::langnames::name(lang).unwrap_or_else(|| lang.to_string())
}

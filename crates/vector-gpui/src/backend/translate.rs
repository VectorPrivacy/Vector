//! On-device translation: the models folder, the worker that runs them, and downloads. Models
//! are public files pinned by hash, fetched on the shared lane from Blossom by that hash first,
//! so a download names a language pair, never whose device asked.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};

use vector_translate::catalog::{self, Direction, File};
use vector_translate::store::{self, Sink, Store};
use vector_translate::{Need, Translator, hy};

pub use vector_translate::Outcome;

/// The device key for the language messages are translated into.
const TARGET_KEY: &str = "translate_to";
/// Hy-MT3 switched on: "1".
const HY_KEY: &str = "translate_hy";
/// Hy's measured decode speed here, tokens a second.
const HY_SPEED_KEY: &str = "translate_hy_speed";
/// Where Hy measured fastest here: `gpu` or `cpu`.
const HY_DEVICE_KEY: &str = "translate_hy_device";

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
    for stale in store.stale().into_iter().chain(store.stale_hy()) {
        let _ = std::fs::remove_dir_all(&stale).or_else(|_| std::fs::remove_file(&stale));
    }
    let _ = TR.set(Translator::spawn(store, phone()));
    apply_hy();
}

/// Where Hy would run here, if this device is one it may run on at all.
pub fn hy_candidate() -> Option<hy::Device> {
    static C: OnceLock<Option<hy::Device>> = OnceLock::new();
    *C.get_or_init(|| {
        if cfg!(feature = "devctl") && std::env::var_os("VECTOR_HY").is_some_and(|v| v == "0") {
            return None;
        }
        hy::candidate(super::transcribe::memory_mb(), phone())
    })
}

/// How fast Hy measured here, once its model was fetched.
pub fn hy_fit() -> Option<hy::Fit> {
    super::device::get(HY_SPEED_KEY).and_then(|v| v.parse::<f32>().ok()).map(hy::Fit::of)
}

pub fn hy_installed() -> bool {
    store().is_some_and(|s| s.has_hy())
}

/// Hy-MT3 picked as the engine here, whether or not it can run yet.
pub fn hy_chosen() -> bool {
    super::device::get(HY_KEY).as_deref() == Some("1")
}

/// Hy can translate here: as the engine, or standing in where Firefox can't.
pub fn hy_on() -> bool {
    translator().is_some_and(|t| t.hy())
}

/// Picks Hy-MT3 (true) or Firefox Translations as the engine.
pub fn choose_hy(on: bool) {
    super::device::set(HY_KEY, if on { "1" } else { "0" });
    apply_hy();
}

/// Where Hy runs here: the device measured fastest, else the first it may run on.
fn hy_device() -> Option<hy::Device> {
    let first = hy_candidate()?;
    Some(match super::device::get(HY_DEVICE_KEY).as_deref() {
        Some("gpu") => hy::Device::Gpu,
        Some("cpu") => hy::Device::Cpu { threads: hy::cpu_threads(phone()) },
        _ => first,
    })
}

fn apply_hy() {
    let Some(tr) = translator() else { return };
    let config = match (hy_device(), hy_installed() && hy_fit().is_some_and(|f| f != hy::Fit::No)) {
        (Some(device), true) => Some(hy::service::Config { path: tr.store().hy_path(), device }),
        _ => None,
    };
    tr.set_hy(config);
    tr.set_prefer_hy(hy_chosen());
}

/// Fetches Hy's model, measures this device on it, and switches Hy on where it's fast enough.
pub async fn hy_download(progress: Arc<AtomicU32>) -> Result<(), String> {
    let store = store().ok_or_else(|| crate::t::translate_unsaved().to_string())?.clone();
    hy_candidate().ok_or_else(|| crate::t::translate_unsaved().to_string())?;
    let devices = hy::devices(super::transcribe::memory_mb(), phone());
    if !store.has_hy() {
        let mut done = 0;
        fetch(&hy::FILE, &|| store.hy_sink(), Some(hy::url()), &progress, &mut done, hy::FILE.size).await?;
    }
    progress.store(1000, Ordering::Relaxed);
    let (tx, rx) = futures::channel::oneshot::channel();
    let path = store.hy_path();
    let measured = std::thread::Builder::new().name("translate-hy-measure".into()).spawn(move || {
        let speeds: Vec<(hy::Device, Result<f32, String>)> = devices.into_iter().map(|d| (d, hy::measure(&path, d))).collect();
        let _ = tx.send(speeds);
    });
    measured.map_err(|e| e.to_string())?;
    let speeds = rx.await.map_err(|_| crate::t::translate_unsaved().to_string())?;
    for (d, s) in &speeds {
        vector_core::log_info!("[Translate] Hy-MT3 on {d:?}: {s:?} tokens/s");
    }
    let (device, speed) = speeds
        .into_iter()
        .filter_map(|(d, s)| s.ok().map(|s| (d, s)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .ok_or_else(|| crate::t::translate_unsaved().to_string())?;
    super::device::set(HY_DEVICE_KEY, if device == hy::Device::Gpu { "gpu" } else { "cpu" });
    super::device::set(HY_SPEED_KEY, format!("{speed:.1}"));
    choose_hy(hy::Fit::of(speed) != hy::Fit::No);
    Ok(())
}

/// Removes Hy's model; the speed measured stays, as it's the device's.
pub fn hy_remove() {
    let Some(tr) = translator() else { return };
    tr.set_hy(None);
    tr.set_prefer_hy(false);
    let _ = tr.store().remove_hy();
    super::device::set(HY_KEY, "0");
}

/// Whether `from` into `to` goes to Hy-MT3 here, chosen and able.
pub fn hy_translates(from: &str, to: &str) -> bool {
    translator().is_some_and(|t| t.hy_translates(from, to))
}

/// Whether `from` can be translated into `to` here, with models to download or without.
pub fn supported(from: &str, to: &str) -> bool {
    translator().map_or_else(|| route(from, to).is_some(), |t| t.supported(from, to))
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
    let known = |l: &str| translator().map_or_else(|| catalog::known(l), |t| t.known(l));
    if let Some(t) = super::device::get(TARGET_KEY).filter(|t| known(t)) {
        return t;
    }
    let ui = vector_i18n::language();
    if known(&ui) {
        return ui;
    }
    let base = ui.split(['-', '_']).next().unwrap_or("en");
    if known(base) { base.to_string() } else { catalog::PIVOT.to_string() }
}

pub fn set_target(lang: &str) {
    super::device::set(TARGET_KEY, lang);
}

/// Every language the Firefox models read.
pub fn languages() -> &'static [&'static str] {
    catalog::languages()
}

/// Every language messages may be translated into: Hy's too while it's on.
pub fn targets() -> &'static [&'static str] {
    static BOTH: OnceLock<Vec<&'static str>> = OnceLock::new();
    if !hy_on() {
        return catalog::languages();
    }
    BOTH.get_or_init(|| {
        let mut v: Vec<&str> = catalog::languages().iter().chain(hy::languages()).copied().collect();
        v.sort_unstable();
        v.dedup();
        v
    })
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
                vector_core::log_warn!("[Translate] {url}: {e}");
                last = e;
            }
        }
    }
    Err(last)
}

/// A large body over a flaky path loses its connection now and then: the rest is asked for from
/// where it stopped, a few times, before the download fails.
async fn fetch_one(url: &str, sink: &mut Sink, progress: &AtomicU32, done: u64, total: u64) -> Result<(), String> {
    const RESUMES: u32 = 6;
    let client = vector_core::net::build_http_client_with_options(None, Some(vector_core::net::transfer_stall()), true)?;
    let mut resumes = 0;
    loop {
        let from = sink.written();
        let mut req = vector_core::net::proxied_request(&client, reqwest::Method::GET, url).await;
        if from > 0 {
            req = req.header(reqwest::header::RANGE, format!("bytes={from}-"));
        }
        let err = match req.send().await {
            Ok(mut resp) => {
                let ok = if from > 0 { resp.status() == reqwest::StatusCode::PARTIAL_CONTENT } else { resp.status().is_success() };
                if !ok {
                    return Err(resp.status().to_string());
                }
                loop {
                    match resp.chunk().await {
                        Ok(Some(chunk)) => {
                            sink.write(&chunk).map_err(|e| e.to_string())?;
                            progress.store(((done + sink.written()) * 1000 / total).min(999) as u32, Ordering::Relaxed);
                        }
                        Ok(None) => return Ok(()),
                        Err(e) => break e,
                    }
                }
            }
            Err(e) if from == 0 => return Err(e.to_string()),
            Err(e) => e,
        };
        vector_core::log_warn!("[Translate] {url}: {err} at {} bytes", sink.written());
        if sink.written() > from {
            resumes = 0;
        }
        resumes += 1;
        if resumes > RESUMES {
            return Err(err.to_string());
        }
        if err.is_transient() {
            vector_core::net::wait_after(&err).await?;
        } else {
            tokio::time::sleep(std::time::Duration::from_secs(2 * resumes as u64)).await;
        }
    }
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

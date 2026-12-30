//! On-device translation: the models folder, the worker that runs them, and downloads. Models
//! are public files pinned by hash, fetched on the shared lane from Blossom by that hash first,
//! so a download names a language pair, never whose device asked.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};

use vector_translate::catalog::{self, Direction, File};
use vector_translate::store::{self, Sink, Store};
#[cfg(not(target_family = "wasm"))]
use vector_translate::hy;
use vector_translate::{Need, Translator};

pub use vector_translate::Outcome;

/// The device key for the language messages are translated into.
const TARGET_KEY: &str = "translate_to";
/// Hy-MT3 switched on: "1".
#[cfg_attr(target_family = "wasm", allow(dead_code))]
const HY_KEY: &str = "translate_hy";
/// Hy's measured decode speed here, tokens a second.
#[cfg_attr(target_family = "wasm", allow(dead_code))]
const HY_SPEED_KEY: &str = "translate_hy_speed";
/// Where Hy measured fastest here: `gpu` or `cpu`.
#[cfg_attr(target_family = "wasm", allow(dead_code))]
const HY_DEVICE_KEY: &str = "translate_hy_device";
/// The Highest Quality model used when there's room for it: "1".
#[cfg_attr(target_family = "wasm", allow(dead_code))]
const BEST_KEY: &str = "translate_hy_best";
/// Its decode speed here, tokens a second.
#[cfg_attr(target_family = "wasm", allow(dead_code))]
const BEST_SPEED_KEY: &str = "translate_hy_best_speed";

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

pub(crate) fn has_lid() -> bool {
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
    #[cfg(not(target_family = "wasm"))]
    let stale_hy = store.stale_hy();
    #[cfg(target_family = "wasm")]
    let stale_hy = Vec::new();
    #[cfg(not(target_family = "wasm"))]
    let _ = hy::DISK_ROOM.set(vector_core::diskspace::free_bytes);
    #[cfg(not(target_family = "wasm"))]
    store.sweep_hy();
    for stale in store.stale().into_iter().chain(stale_hy) {
        let _ = std::fs::remove_dir_all(&stale).or_else(|_| std::fs::remove_file(&stale));
    }
    let _ = TR.set(Translator::spawn(store, phone()));
    apply_hy();
}

/// The browser's models folder, `translate/` in the page's file store, read before the worker
/// starts on one of the page's threads.
#[cfg(target_family = "wasm")]
pub async fn init_web() {
    let disk = webdisk::WebDisk::open(std::path::Path::new("translate")).await;
    let store = Store::with_disk("translate", std::sync::Arc::new(disk));
    for stale in store.stale() {
        let _ = store.disk().remove_dir(&stale);
    }
    let _ = TR.set(Translator::spawn_with(store, phone(), |work| {
        // spawn-detached: the translation worker owns only models, no account state.
        crate::thread::spawn(work);
    }));
}

#[cfg(not(target_family = "wasm"))]
/// Whether this device is one Hy may run on at all.
pub fn hy_offered() -> bool {
    static C: OnceLock<bool> = OnceLock::new();
    *C.get_or_init(|| {
        let off = cfg!(feature = "devctl") && std::env::var_os("VECTOR_HY").is_some_and(|v| v == "0");
        !off && hy::runs(super::transcribe::memory_mb(), phone())
    })
}

#[cfg(not(target_family = "wasm"))]
/// Where Hy would run here before it's measured. Loads the graphics driver, so never at launch.
pub fn hy_candidate() -> Option<hy::Device> {
    static C: OnceLock<Option<hy::Device>> = OnceLock::new();
    *C.get_or_init(|| hy_offered().then(|| hy::candidate(super::transcribe::memory_mb(), phone())).flatten())
}

#[cfg(not(target_family = "wasm"))]
/// Asks after the graphics card off the UI thread, ahead of a Settings page that shows what it can run.
pub fn look_ahead() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let _ = std::thread::Builder::new().name("translate-devices".into()).spawn(hy_best_offered);
    });
}

#[cfg(not(target_family = "wasm"))]
/// How fast Hy measured here, once its model was fetched.
pub fn hy_fit() -> Option<hy::Fit> {
    let speed = super::device::get(HY_SPEED_KEY).and_then(|v| v.parse::<f32>().ok())?;
    Some(hy::Fit::of(speed, hy_device()?, phone()))
}

#[cfg(not(target_family = "wasm"))]
pub fn hy_installed() -> bool {
    store().is_some_and(|s| s.has_hy())
}

#[cfg(not(target_family = "wasm"))]
/// Hy-MT3 picked as the engine here, whether or not it can run yet.
pub fn hy_chosen() -> bool {
    super::device::get(HY_KEY).as_deref() == Some("1")
}

#[cfg(not(target_family = "wasm"))]
/// Hy can translate here: as the engine, or standing in where Firefox can't.
pub fn hy_on() -> bool {
    translator().is_some_and(|t| t.hy())
}

#[cfg(not(target_family = "wasm"))]
/// Picks Hy-MT3 (true) or Firefox Translations as the engine.
pub fn choose_hy(on: bool) {
    super::device::set(HY_KEY, if on { "1" } else { "0" });
    apply_hy();
}

#[cfg(not(target_family = "wasm"))]
/// Where Hy runs here: the device measured fastest, else the first it may run on.
fn hy_device() -> Option<hy::Device> {
    if !hy_offered() {
        return None;
    }
    match super::device::get(HY_DEVICE_KEY).as_deref() {
        Some("gpu") => Some(hy::Device::Gpu),
        Some("cpu") => Some(hy::Device::Cpu { threads: hy::cpu_threads(phone()) }),
        _ => hy_candidate(),
    }
}

#[cfg(not(target_family = "wasm"))]
fn apply_hy() {
    let Some(tr) = translator() else { return };
    let standard = hy_installed() && hy_fit().is_some_and(|f| f != hy::Fit::No);
    let best = hy_chosen() && hy_best_ready();
    let config = (standard || best).then(hy_device).flatten().map(|device| hy::service::Config {
        path: standard.then(|| tr.store().hy_path()),
        device,
        best: best.then(|| tr.store().hy_best_path()),
    });
    tr.set_hy(config);
    tr.set_prefer_hy(hy_chosen());
}

#[cfg(not(target_family = "wasm"))]
/// Whether to fetch Hy unasked now: a capable desktop where no engine was ever picked and Hy
/// was never measured, even if a run closed with the model fetched. Answers true once a run, so
/// a failed fetch waits for the next launch.
pub fn hy_auto_due() -> bool {
    static ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let due = hy_offered()
        && super::device::get(HY_KEY).is_none()
        && super::device::get(HY_SPEED_KEY).is_none()
        && !hy_best_installed()
        && (hy::worth_fetching(super::transcribe::memory_mb(), phone())
            || cfg!(feature = "devctl") && std::env::var_os("VECTOR_HY").is_some_and(|v| v == "auto"));
    due && !ASKED.swap(true, Ordering::Relaxed)
}

#[cfg(target_family = "wasm")]
pub fn hy_auto_due() -> bool {
    false
}

#[cfg(not(target_family = "wasm"))]
/// Fetches Hy's model and measures this device on it. Asked for, Hy goes on wherever it runs at
/// all; fetched unasked (`auto`), only at [`hy::recommended`] speed, and otherwise the model is
/// deleted again and Firefox stays the engine.
pub async fn hy_download(progress: Arc<AtomicU32>, auto: bool) -> Result<(), String> {
    let store = store().ok_or_else(|| crate::t::translate_unsaved().to_string())?.clone();
    if !hy_offered() {
        return Err(crate::t::translate_unsaved().to_string());
    }
    let devices = hy::devices(super::transcribe::memory_mb(), phone());
    if !store.has_hy() {
        let mut done = 0;
        fetch(&hy::FILE, &|| store.hy_sink(), Some(hy::url(&hy::FILE)), &progress, &mut done, hy::FILE.size).await?;
    }
    progress.store(1000, Ordering::Relaxed);
    let (tx, rx) = futures::channel::oneshot::channel();
    let path = store.hy_path();
    let measured = std::thread::Builder::new().name("translate-hy-measure".into()).spawn(move || {
        // The only one it could run on reads the file as it will be kept, not a copy in memory.
        if let [cpu @ hy::Device::Cpu { .. }] = devices[..] {
            let _ = hy::prepare(&path, cpu);
        }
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
        // A device that clears its bar first: a weak GPU can be the faster and still miss its own.
        .max_by(|a, b| {
            let clears = |x: &(hy::Device, f32)| hy::Fit::of(x.1, x.0, phone()) == hy::Fit::Recommended;
            clears(a).cmp(&clears(b)).then(a.1.total_cmp(&b.1))
        })
        .ok_or_else(|| crate::t::translate_unsaved().to_string())?;
    super::device::set(HY_DEVICE_KEY, if device == hy::Device::Gpu { "gpu" } else { "cpu" });
    super::device::set(HY_SPEED_KEY, format!("{speed:.1}"));
    let fit = hy::Fit::of(speed, device, phone());
    let kept = if auto { fit == hy::Fit::Recommended } else { fit != hy::Fit::No };
    if kept && device != hy::Device::Gpu {
        let (tx, rx) = futures::channel::oneshot::channel();
        let path = store.hy_path();
        let prepared = std::thread::Builder::new().name("translate-hy-prepare".into()).spawn(move || {
            let _ = tx.send(hy::prepare(&path, device));
        });
        prepared.map_err(|e| e.to_string())?;
        // A failure here shows at the first message, which tries again.
        let _ = rx.await;
    }
    if !auto {
        // Fetched as something to step down to, the choice of Highest Quality stands.
        if hy_chosen() && hy_best_ready() {
            apply_hy();
        } else {
            super::device::set(BEST_KEY, "0");
            choose_hy(fit != hy::Fit::No);
        }
    } else if fit == hy::Fit::Recommended {
        choose_hy(true);
    } else {
        store.remove_hy();
        apply_hy();
    }
    Ok(())
}

#[cfg(not(target_family = "wasm"))]
/// Removes High Quality's model; the speed measured stays, as it's the device's.
pub fn hy_remove() {
    let Some(tr) = translator() else { return };
    tr.set_hy(None);
    tr.store().remove_hy();
    // Highest Quality carries on without it, where that was the choice.
    if !hy_best_ready() {
        super::device::set(HY_KEY, "0");
    }
    apply_hy();
}

#[cfg(not(target_family = "wasm"))]
/// Whether this device has the memory for the Highest Quality model.
pub fn hy_best_offered() -> bool {
    static C: OnceLock<bool> = OnceLock::new();
    *C.get_or_init(|| {
        let forced = cfg!(feature = "devctl") && std::env::var_os("VECTOR_HY").is_some_and(|v| v == "best");
        hy_offered() && (forced || hy::best_fits(super::transcribe::memory_mb()))
    })
}

#[cfg(not(target_family = "wasm"))]
pub fn hy_best_installed() -> bool {
    store().is_some_and(|s| s.has_hy_best())
}

#[cfg(not(target_family = "wasm"))]
/// Switched on; whether it runs right now still depends on the memory free.
pub fn hy_best_on() -> bool {
    super::device::get(BEST_KEY).as_deref() == Some("1")
}

#[cfg(not(target_family = "wasm"))]
pub fn hy_best_fit() -> Option<hy::Fit> {
    super::device::get(BEST_SPEED_KEY).and_then(|v| v.parse::<f32>().ok()).map(|s| hy::Fit::of(s, hy::Device::Gpu, phone()))
}

#[cfg(not(target_family = "wasm"))]
/// Highest Quality can be the engine here: offered, downloaded, on and fast enough.
pub fn hy_best_ready() -> bool {
    hy_best_on() && hy_best_installed() && hy_best_fit() != Some(hy::Fit::No) && hy_best_offered()
}

#[cfg(not(target_family = "wasm"))]
pub fn choose_hy_best(on: bool) {
    super::device::set(BEST_KEY, if on { "1" } else { "0" });
    apply_hy();
}

#[cfg(not(target_family = "wasm"))]
/// Fetches the Highest Quality model, times it if the GPU has room now, and switches it on.
pub async fn hy_best_download(progress: Arc<AtomicU32>) -> Result<(), String> {
    let store = store().ok_or_else(|| crate::t::translate_unsaved().to_string())?.clone();
    if !store.has_hy_best() {
        let mut done = 0;
        fetch(&hy::BEST, &|| store.hy_best_sink(), Some(hy::url(&hy::BEST)), &progress, &mut done, hy::BEST.size).await?;
    }
    progress.store(1000, Ordering::Relaxed);
    if hy::best_room() {
        let (tx, rx) = futures::channel::oneshot::channel();
        let path = store.hy_best_path();
        let measured = std::thread::Builder::new().name("translate-hy-measure".into()).spawn(move || {
            let _ = tx.send(hy::measure(&path, hy::Device::Gpu));
        });
        measured.map_err(|e| e.to_string())?;
        let speed = rx.await.map_err(|_| crate::t::translate_unsaved().to_string())?;
        vector_core::log_info!("[Translate] Hy-MT3 7B: {speed:?} tokens/s");
        if let Ok(speed) = speed {
            super::device::set(BEST_SPEED_KEY, format!("{speed:.1}"));
        }
    }
    super::device::set(BEST_KEY, "1");
    choose_hy(true);
    Ok(())
}

#[cfg(not(target_family = "wasm"))]
/// Removes the Highest Quality model; High Quality carries on where it's here.
pub fn hy_best_remove() {
    choose_hy_best(false);
    if let Some(tr) = translator() {
        tr.store().remove_hy_best();
    }
    if !hy_installed() {
        choose_hy(false);
    }
}

#[cfg(not(target_family = "wasm"))]
/// Whether `from` into `to` goes to Hy-MT3 here, chosen and able.
pub fn hy_translates(from: &str, to: &str) -> bool {
    translator().is_some_and(|t| t.hy_translates(from, to))
}

#[cfg(target_family = "wasm")]
pub fn hy_on() -> bool {
    false
}

#[cfg(target_family = "wasm")]
pub fn choose_hy(_: bool) {}

#[cfg(target_family = "wasm")]
fn apply_hy() {}

#[cfg(target_family = "wasm")]
pub async fn hy_download(_: Arc<AtomicU32>, _: bool) -> Result<(), String> {
    Err(crate::t::translate_unsaved().to_string())
}

#[cfg(target_family = "wasm")]
pub fn hy_remove() {}

#[cfg(target_family = "wasm")]
pub fn choose_hy_best(_: bool) {}

#[cfg(target_family = "wasm")]
pub async fn hy_best_download(_: Arc<AtomicU32>) -> Result<(), String> {
    Err(crate::t::translate_unsaved().to_string())
}

#[cfg(target_family = "wasm")]
pub fn hy_best_remove() {}

#[cfg(target_family = "wasm")]
pub fn hy_translates(_: &str, _: &str) -> bool {
    false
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
    crate::captions::touch();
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
    #[cfg(target_family = "wasm")]
    return BOTH.get_or_init(Vec::new);
    #[cfg(not(target_family = "wasm"))]
    BOTH.get_or_init(|| {
        let mut v: Vec<&str> = catalog::languages().iter().chain(hy::languages()).copied().collect();
        v.sort_unstable();
        v.dedup();
        v
    })
}

/// `codes` with their names, in the order a list shows them.
pub fn by_name(codes: &[&'static str]) -> Vec<(String, &'static str)> {
    let mut v: Vec<_> = codes.iter().map(|&l| (name(l), l)).collect();
    v.sort();
    v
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
        fetch(&store::LID, &|| store.lid_sink(), Some(lid_url()), &progress, &mut done, total).await?;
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

/// fastText's own host sends no CORS headers, so the browser takes the copy Vector Web serves.
fn lid_url() -> String {
    #[cfg(target_family = "wasm")]
    if let Some(origin) = web_sys::window().and_then(|w| w.location().origin().ok()) {
        return format!("{origin}/models/translate/{}", store::LID.name);
    }
    store::LID_URL.to_string()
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
            Ok(resp) => {
                let ok = if from > 0 { resp.status() == reqwest::StatusCode::PARTIAL_CONTENT } else { resp.status().is_success() };
                if !ok {
                    return Err(resp.status().to_string());
                }
                use futures::StreamExt as _;
                let mut body = resp.bytes_stream();
                loop {
                    match body.next().await {
                        Some(Ok(chunk)) => {
                            sink.write(&chunk).map_err(|e| e.to_string())?;
                            progress.store(((done + sink.written()) * 1000 / total).min(999) as u32, Ordering::Relaxed);
                        }
                        None => return Ok(()),
                        Some(Err(e)) => break e,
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
            vector_core::rt::time::sleep(std::time::Duration::from_secs(2 * resumes as u64)).await;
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

/// The languages `writer` writes, and in what shares.
pub fn writes(writer: vector_translate::Writer) -> futures::channel::oneshot::Receiver<Vec<(String, f32)>> {
    let (tx, rx) = futures::channel::oneshot::channel();
    if let Some(t) = translator() {
        t.languages(writer, Box::new(move |shares| {
            let _ = tx.send(shares);
        }));
    }
    rx
}

/// A language's name, as the app shows Whisper's.
pub fn name(lang: &str) -> String {
    crate::langnames::name(lang).unwrap_or_else(|| lang.to_string())
}

/// The models folder in the page's file store. The page's thread may never wait, so sizes and
/// the small `ready` marks are known up front and writes land in the background; the worker's
/// thread may, so a model it loads is read by the page while it waits.
#[cfg(target_family = "wasm")]
mod webdisk {
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex, MutexGuard};

    use futures::StreamExt as _;
    use vector_core::webfiles;
    use vector_translate::store::{Disk, Part};

    /// Kept in memory once read: the `ready` marks.
    const SMALL: usize = 4096;

    enum Op {
        Read(PathBuf, std::sync::mpsc::Sender<std::io::Result<Vec<u8>>>),
        Write(PathBuf, Arc<Vec<u8>>),
        Remove(PathBuf),
    }

    struct Inner {
        /// Every file under the folder, by size.
        sizes: Mutex<HashMap<PathBuf, u64>>,
        /// Small files, and large ones until their write lands.
        held: Mutex<HashMap<PathBuf, Arc<Vec<u8>>>>,
        ops: futures::channel::mpsc::UnboundedSender<Op>,
    }

    thread_local! {
        static PAGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// A lock the page's thread takes without ever waiting on the futex it may not use.
    fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
        loop {
            match m.try_lock() {
                Ok(g) => return g,
                Err(std::sync::TryLockError::Poisoned(e)) => return e.into_inner(),
                Err(std::sync::TryLockError::WouldBlock) => std::hint::spin_loop(),
            }
        }
    }

    #[derive(Clone)]
    pub struct WebDisk(Arc<Inner>);

    impl WebDisk {
        pub async fn open(root: &Path) -> WebDisk {
            PAGE.with(|p| p.set(true));
            let mut sizes = HashMap::new();
            let mut held = HashMap::new();
            for (name, size) in webfiles::tree(root, true).await {
                let path = root.join(&name);
                if name.ends_with(".part") {
                    webfiles::remove(&path).await;
                    continue;
                }
                if (size as usize) <= SMALL
                    && let Ok(bytes) = webfiles::read(&path).await
                {
                    held.insert(path.clone(), Arc::new(bytes));
                }
                sizes.insert(path, size);
            }
            let (tx, mut rx) = futures::channel::mpsc::unbounded::<Op>();
            let disk = WebDisk(Arc::new(Inner { sizes: Mutex::new(sizes), held: Mutex::new(held), ops: tx }));
            let weak = Arc::downgrade(&disk.0);
            // spawn-detached: the device's models folder, no account state.
            wasm_bindgen_futures::spawn_local(async move {
                while let Some(op) = rx.next().await {
                    match op {
                        Op::Read(path, reply) => {
                            let r = webfiles::read(&path).await.map_err(std::io::Error::other);
                            let _ = reply.send(r);
                        }
                        Op::Write(path, bytes) => {
                            if let Err(e) = webfiles::write(&path, &bytes).await {
                                vector_core::log_warn!("[Translate] {e}");
                            }
                            if bytes.len() > SMALL
                                && let Some(d) = weak.upgrade()
                            {
                                let mut held = lock(&d.held);
                                if held.get(&path).is_some_and(|b| Arc::ptr_eq(b, &bytes)) {
                                    held.remove(&path);
                                }
                            }
                        }
                        Op::Remove(path) => {
                            webfiles::remove(&path).await;
                        }
                    }
                }
            });
            disk
        }

        fn send(&self, op: Op) {
            let _ = self.0.ops.unbounded_send(op);
        }
    }

    struct WebPart {
        disk: WebDisk,
        path: PathBuf,
        bytes: Vec<u8>,
    }

    impl Part for WebPart {
        fn write(&mut self, chunk: &[u8]) -> std::io::Result<()> {
            self.bytes.extend_from_slice(chunk);
            Ok(())
        }

        fn commit(self: Box<Self>) -> std::io::Result<()> {
            let WebPart { disk, path, bytes } = *self;
            disk.write(&path, &bytes)
        }
    }

    impl Disk for WebDisk {
        fn len(&self, path: &Path) -> Option<u64> {
            lock(&self.0.sizes).get(path).copied()
        }

        fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
            if let Some(b) = lock(&self.0.held).get(path) {
                return Ok(b.to_vec());
            }
            if !lock(&self.0.sizes).contains_key(path) {
                return Err(std::io::ErrorKind::NotFound.into());
            }
            if PAGE.with(|p| p.get()) {
                return Err(std::io::ErrorKind::WouldBlock.into());
            }
            let (tx, rx) = std::sync::mpsc::channel();
            self.send(Op::Read(path.to_path_buf(), tx));
            rx.recv().map_err(|_| std::io::Error::from(std::io::ErrorKind::BrokenPipe))?
        }

        fn write(&self, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
            let bytes = Arc::new(bytes.to_vec());
            lock(&self.0.held).insert(path.to_path_buf(), bytes.clone());
            lock(&self.0.sizes).insert(path.to_path_buf(), bytes.len() as u64);
            self.send(Op::Write(path.to_path_buf(), bytes));
            Ok(())
        }

        fn remove_file(&self, path: &Path) {
            lock(&self.0.held).remove(path);
            if lock(&self.0.sizes).remove(path).is_some() {
                self.send(Op::Remove(path.to_path_buf()));
            }
        }

        fn remove_dir(&self, dir: &Path) -> std::io::Result<()> {
            let gone: Vec<PathBuf> = lock(&self.0.sizes).keys().filter(|p| p.starts_with(dir)).cloned().collect();
            for p in gone {
                self.remove_file(&p);
            }
            Ok(())
        }

        fn list(&self, dir: &Path) -> Vec<String> {
            let mut names: Vec<String> = lock(&self.0.sizes)
                .keys()
                .filter_map(|p| p.strip_prefix(dir).ok()?.components().next())
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            names.sort_unstable();
            names.dedup();
            names
        }

        fn part(&self, path: &Path) -> std::io::Result<Box<dyn Part>> {
            Ok(Box::new(WebPart { disk: self.clone(), path: path.to_path_buf(), bytes: Vec::new() }))
        }
    }
}

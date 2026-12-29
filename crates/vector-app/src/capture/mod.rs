//! A game's captures: instant replay held encoded in memory and written as a clip only when
//! asked, and screenshots. Memory is taken only while replay is on for an open game, and every
//! byte of it goes when either ends.

// Linux encodes in the Mini App helper, which builds this file on its own.
#[cfg(not(target_family = "wasm"))]
#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
pub mod replay;

// The helper builds this one too, for a game's window; here it is a call's shared screen.
#[cfg(target_os = "linux")]
#[allow(dead_code)]
pub mod cast_linux;

use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::overlay::layout;

/// Whether this platform's games can be held in instant replay.
pub const REPLAY: bool = cfg!(any(target_os = "linux", target_os = "macos", windows));

/// A game held in replay: since when its ring has been filling, at what quality and length.
struct Held {
    since: Instant,
    picture: (u32, u32),
    secs: u32,
}

thread_local! {
    static RECORDING: RefCell<HashMap<String, Held>> = RefCell::new(HashMap::new());
}

/// What [`layout::Replay`] asks of an encoder: pictures scaled to fit, never up.
#[cfg(not(target_family = "wasm"))]
#[cfg_attr(not(any(target_os = "linux", target_os = "macos", windows)), allow(dead_code))]
pub fn spec(cfg: &layout::Replay) -> replay::Spec {
    let (w, h, fps) = cfg.size();
    replay::Spec { secs: cfg.secs, max: (w, h), fps, kbps: (cfg.bitrate() / 1000) as u32 }
}

/// Starts, retunes or stops game `label`'s replay to match `cfg`.
pub fn configure(label: &str, cfg: &layout::Replay) {
    if !REPLAY {
        return;
    }
    // Every recording starts here, so this is where the free limit holds.
    let cfg = &cfg.effective(layout::premium());
    let was = RECORDING.with(|r| r.borrow().contains_key(label));
    if !cfg.on && !was {
        return;
    }
    RECORDING.with(|r| {
        let mut r = r.borrow_mut();
        if !cfg.on {
            r.remove(label);
            return;
        }
        let now = Instant::now();
        let held = r.entry(label.to_string()).or_insert(Held { since: now, picture: (cfg.height, cfg.fps), secs: cfg.secs });
        // A new quality starts the ring over; a longer length keeps only what the shorter held.
        if held.picture != (cfg.height, cfg.fps) {
            held.since = now;
        } else if cfg.secs > held.secs {
            held.since = now - now.duration_since(held.since).min(Duration::from_secs(u64::from(held.secs)));
        }
        held.picture = (cfg.height, cfg.fps);
        held.secs = cfg.secs;
    });
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    host_replay(label, cfg.on.then(|| spec(cfg)));
}

/// The page script that hears a game's own audio for its replay, where clips carry sound.
#[cfg(any(target_os = "macos", windows))]
pub const AUDIO_TAP: &str = include_str!("audio_tap.js");
#[cfg(not(any(target_os = "macos", windows)))]
pub const AUDIO_TAP: &str = "";

#[cfg(any(target_os = "macos", windows))]
static EARS: std::sync::Mutex<Option<HashMap<String, std::sync::Weak<replay::Replay>>>> = std::sync::Mutex::new(None);

/// Game `label`'s page audio goes to `replay` from now on, or nowhere.
#[cfg(any(target_os = "macos", windows))]
pub fn hear(label: &str, replay: Option<&std::sync::Arc<replay::Replay>>) {
    if let Ok(mut e) = EARS.lock() {
        let e = e.get_or_insert_with(HashMap::new);
        match replay {
            Some(r) => {
                e.insert(label.to_string(), std::sync::Arc::downgrade(r));
            }
            None => {
                e.remove(label);
            }
        }
    }
}

/// A page's audio message into its game's replay. Malformed or unheard messages are dropped.
/// True when the page has just loaded and its tap needs turning on.
pub fn heard(label: &str, body: &str) -> bool {
    #[cfg(any(target_os = "macos", windows))]
    {
        use base64::Engine as _;
        #[derive(serde::Deserialize)]
        struct Chunk {
            /// The page's AudioContext this came from.
            #[serde(rename = "vectorAudio")]
            source: u32,
            rate: u32,
            pcm: String,
        }
        let Some(r) = EARS.lock().ok().and_then(|e| e.as_ref()?.get(label)?.upgrade()) else { return false };
        let Ok(c) = serde_json::from_str::<Chunk>(body) else {
            return serde_json::from_str::<serde_json::Value>(body).is_ok_and(|v| v["ready"] == true);
        };
        let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(c.pcm) else { return false };
        // A tenth of a second at most per message: a page can't flood the ring.
        if bytes.len() > 48_000 * 4 || !(8_000..=96_000).contains(&c.rate) {
            return false;
        }
        let pcm: Vec<i16> = bytes.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
        r.push_audio(c.source, c.rate, &pcm);
        false
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = (label, body);
        false
    }
}

/// The page script call that turns a game's audio tap on or off.
pub fn tap_js(on: bool) -> String {
    format!("window.__vectorAudio&&window.__vectorAudio.on({on})") // i18n-exempt: page script
}

/// Whether game `label` is held in replay now.
pub fn recording(label: &str) -> bool {
    RECORDING.with(|r| r.borrow().contains_key(label))
}

/// How much of game `label` a clip would hold now: what has been recorded, up to the length
/// asked. None when replay is off.
pub fn held(label: &str) -> Option<Duration> {
    RECORDING.with(|r| r.borrow().get(label).map(|h| h.since.elapsed().min(Duration::from_secs(u64::from(h.secs)))))
}

/// Game `label` closed: its replay memory goes.
pub fn stop(label: &str) {
    if RECORDING.with(|r| r.borrow_mut().remove(label).is_some()) {
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        host_replay(label, None);
    }
}

/// The replay of a Mini App window or, on Windows, a program.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn host_replay(label: &str, spec: Option<replay::Spec>) {
    #[cfg(any(windows, target_os = "macos"))]
    if crate::programs::is_program(label) {
        return crate::programs::replay(label, spec);
    }
    crate::miniapp::overlay::replay(label, spec);
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub(crate) fn host_save_clip(label: &str, path: &std::path::Path) -> futures::channel::oneshot::Receiver<Result<u32, String>> {
    #[cfg(any(windows, target_os = "macos"))]
    if crate::programs::is_program(label) {
        return crate::programs::save_clip(label, path);
    }
    crate::miniapp::overlay::save_clip(label, path)
}

/// Writes the replay held for game `label` (called `name`) as an MP4: where, and how long.
pub fn save_clip(label: &str, name: &str) -> impl Future<Output = Option<(PathBuf, u32)>> + use<> {
    let path = clip_path(name);
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    let rx = recording(label).then(|| host_save_clip(label, &path));
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    let rx: Option<futures::channel::oneshot::Receiver<Result<u32, String>>> = {
        let _ = label;
        None
    };
    async move {
        match rx?.await {
            Ok(Ok(secs)) => Some((path, secs)),
            Ok(Err(e)) => {
                log::warn!("clip not saved: {e}");
                None
            }
            Err(_) => None,
        }
    }
}

/// Where a test copy's captures go: never beside, nor listing, those of the person whose computer it is.
#[cfg(feature = "devctl")]
pub static APART: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Videos (Movies on macOS) › Vector Clips. The folder keeps its name in every language.
pub fn clips_dir() -> PathBuf {
    #[cfg(target_family = "wasm")]
    return PathBuf::new();
    #[cfg(all(feature = "devctl", not(target_family = "wasm")))]
    if let Some(dir) = APART.get() {
        return dir.join("clips");
    }
    #[cfg(not(target_family = "wasm"))]
    // i18n-exempt: folder names
    dirs::video_dir().or_else(|| dirs::home_dir().map(|h| h.join(if cfg!(target_os = "macos") { "Movies" } else { "Videos" }))).unwrap_or_default().join("Vector Clips")
}

/// Pictures › Vector Screenshots.
#[cfg_attr(not(any(target_os = "linux", target_os = "macos", windows)), allow(dead_code))]
pub fn shots_dir() -> PathBuf {
    #[cfg(target_family = "wasm")]
    return PathBuf::new();
    #[cfg(all(feature = "devctl", not(target_family = "wasm")))]
    if let Some(dir) = APART.get() {
        return dir.join("shots");
    }
    #[cfg(target_os = "android")]
    // i18n-exempt: folder names
    return vector_core::db::get_public_dir().join("Screenshots");
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    // i18n-exempt: folder names
    dirs::picture_dir().or_else(|| dirs::home_dir().map(|h| h.join("Pictures"))).unwrap_or_default().join("Vector Screenshots")
}

pub fn clip_path(game: &str) -> PathBuf {
    clips_dir().join(format!("{} {}.mp4", file_stem(game), stamp())) // i18n-exempt: file name
}

#[cfg_attr(not(any(target_os = "linux", target_os = "macos", windows)), allow(dead_code))]
pub fn shot_path(game: &str) -> PathBuf {
    shots_dir().join(format!("{} {}.png", file_stem(game), stamp())) // i18n-exempt: file name
}

fn file_stem(game: &str) -> String {
    let clean = vector_core::crypto::sanitize_filename(game.trim());
    if clean.is_empty() { crate::t::overlay_untitled_game().to_string() } else { clean }
}

/// A PNG at `path` from premultiplied BGRA rows `stride` bytes apart.
#[cfg(any(target_os = "macos", windows))]
pub fn write_png_bgra(path: &std::path::Path, bgra: &[u8], w: usize, h: usize, stride: usize) -> Result<(), String> {
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for p in bgra[y * stride..y * stride + w * 4].chunks_exact(4) {
            let a = u32::from(p[3].max(1));
            let un = |c: u8| ((u32::from(c) * 255 + a / 2) / a).min(255) as u8;
            rgba.extend_from_slice(&[un(p[2]), un(p[1]), un(p[0]), p[3]]);
        }
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(&rgba).map_err(|e| e.to_string())
}

fn stamp() -> String {
    // device-clock: a file name for the person, in their own time
    chrono::Local::now().format("%Y-%m-%d %H.%M.%S").to_string()
}

#[cfg(all(test, any(target_os = "macos", windows)))]
mod ear_tests {
    use super::*;

    #[test]
    fn a_page_that_loads_during_replay_is_switched_on_again() {
        const HELLO: &str = r#"{"vectorAudio":0,"ready":true}"#;
        let replay = replay::Replay::new(replay::Spec { secs: 30, max: (1280, 720), fps: 30, kbps: 4000 });
        assert!(!heard("ear-test", HELLO), "no replay, no tap");
        hear("ear-test", Some(&replay));
        assert!(heard("ear-test", HELLO));
        assert!(!heard("ear-test", r#"{"vectorAudio":1,"rate":48000,"pcm":"AAAAAA=="}"#));
        hear("ear-test", None);
        assert!(!heard("ear-test", HELLO));
    }
}

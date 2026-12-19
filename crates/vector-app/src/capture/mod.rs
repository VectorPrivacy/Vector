//! A game's captures: instant replay held encoded in memory and written as a clip only when
//! asked, and screenshots. Memory is taken only while replay is on for an open game, and every
//! byte of it goes when either ends.

#[cfg(not(target_family = "wasm"))]
pub mod replay;

use std::cell::RefCell;
use std::collections::HashSet;
use std::future::Future;
use std::path::PathBuf;

use crate::overlay::layout;

thread_local! {
    static RECORDING: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

/// What [`layout::Replay`] asks of an encoder: pictures scaled to fit, never up.
#[cfg(not(target_family = "wasm"))]
pub fn spec(cfg: &layout::Replay) -> replay::Spec {
    let (w, h, fps) = cfg.size();
    replay::Spec { secs: cfg.secs, max: (w, h), fps, kbps: (cfg.bitrate() / 1000) as u32 }
}

/// Starts, retunes or stops game `label`'s replay to match `cfg`.
pub fn configure(label: &str, cfg: &layout::Replay) {
    let was = RECORDING.with(|r| r.borrow().contains(label));
    if !cfg.on && !was {
        return;
    }
    RECORDING.with(|r| {
        let mut r = r.borrow_mut();
        if cfg.on {
            r.insert(label.to_string());
        } else {
            r.remove(label);
        }
    });
    #[cfg(target_os = "linux")]
    crate::miniapp::overlay::replay(label, cfg.on.then(|| spec(cfg)));
}

/// Whether game `label` is held in replay now.
pub fn recording(label: &str) -> bool {
    RECORDING.with(|r| r.borrow().contains(label))
}

/// Game `label` closed: its replay memory goes.
pub fn stop(label: &str) {
    if RECORDING.with(|r| r.borrow_mut().remove(label)) {
        #[cfg(target_os = "linux")]
        crate::miniapp::overlay::replay(label, None);
    }
}

/// Writes the replay held for game `label` (called `name`) as an MP4: where, and how long.
pub fn save_clip(label: &str, name: &str) -> impl Future<Output = Option<(PathBuf, u32)>> + use<> {
    let path = clip_path(name);
    #[cfg(target_os = "linux")]
    let rx = recording(label).then(|| crate::miniapp::overlay::save_clip(label, &path));
    #[cfg(not(target_os = "linux"))]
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

/// Videos (Movies on macOS) › Vector Clips.
pub fn clips_dir() -> PathBuf {
    dirs::video_dir().or_else(|| dirs::home_dir().map(|h| h.join(if cfg!(target_os = "macos") { "Movies" } else { "Videos" }))).unwrap_or_default().join("Vector Clips")
}

/// Pictures › Vector Screenshots.
pub fn shots_dir() -> PathBuf {
    dirs::picture_dir().or_else(|| dirs::home_dir().map(|h| h.join("Pictures"))).unwrap_or_default().join("Vector Screenshots")
}

pub fn clip_path(game: &str) -> PathBuf {
    clips_dir().join(format!("{} {}.mp4", file_stem(game), stamp()))
}

pub fn shot_path(game: &str) -> PathBuf {
    shots_dir().join(format!("{} {}.png", file_stem(game), stamp()))
}

fn file_stem(game: &str) -> String {
    let clean = vector_core::crypto::sanitize_filename(game.trim());
    if clean.is_empty() { "Game".into() } else { clean }
}

fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H.%M.%S").to_string()
}

//! Programs: games outside Vector that the overlay goes over, picked by their executable. Nothing
//! is loaded into a program: its window is found and followed from outside, and the overlay is a
//! window of Vector's own drawn above it, so anti-cheat sees no hook and no foreign module.

#![cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]

use std::path::Path;
use std::sync::Mutex;

#[cfg(windows)]
mod win;
#[cfg(target_os = "macos")]
mod capture_mac;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac as platform;
#[cfg(windows)]
use win as platform;
#[cfg(windows)]
pub use win::{hotkey_mods, mask_alt, vk_of};

/// Every program's overlay label starts so; the rest is its path, lowercased.
pub const PREFIX: &str = "program:";
const STORE_KEY: &str = "overlay_programs";

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Program {
    /// The executable, as picked.
    pub path: String,
    pub name: String,
}

impl Program {
    pub fn label(&self) -> String {
        label_of(&self.path)
    }
}

pub fn label_of(path: &str) -> String {
    format!("{PREFIX}{}", path.to_lowercase())
}

pub fn is_program(label: &str) -> bool {
    label.starts_with(PREFIX)
}

/// Whether this platform can follow a program's window.
pub const SUPPORTED: bool = cfg!(any(windows, target_os = "macos"));

static LIST: Mutex<Option<Vec<Program>>> = Mutex::new(None);

/// The programs picked on this device.
pub fn list() -> Vec<Program> {
    let mut l = LIST.lock().unwrap_or_else(|e| e.into_inner());
    l.get_or_insert_with(|| crate::backend::device::get(STORE_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()).clone()
}

fn store(programs: Vec<Program>) {
    if let Ok(s) = serde_json::to_string(&programs) {
        crate::backend::device::set(STORE_KEY, s);
    }
    *LIST.lock().unwrap_or_else(|e| e.into_inner()) = Some(programs);
    #[cfg(any(windows, target_os = "macos"))]
    platform::rescan();
}

/// Adds the executable at `path`; the one already there when it was picked before.
pub fn add(path: &Path) -> Option<Program> {
    let shown = path.to_string_lossy().into_owned();
    // An executable on Windows; an app bundle on macOS.
    let is_exe = path.extension().is_some_and(|e| e.eq_ignore_ascii_case(if cfg!(target_os = "macos") { "app" } else { "exe" }));
    if !is_exe || is_vector(path) {
        return None;
    }
    let mut all = list();
    if let Some(p) = all.iter().find(|p| p.path.eq_ignore_ascii_case(&shown)) {
        return Some(p.clone());
    }
    let p = Program { path: shown, name: name_of(path) };
    all.push(p.clone());
    store(all);
    Some(p)
}

pub fn remove(path: &str) {
    let mut all = list();
    all.retain(|p| !p.path.eq_ignore_ascii_case(path));
    store(all);
}

/// Vector itself is never a game: its own windows are the overlay.
fn is_vector(path: &Path) -> bool {
    std::env::current_exe().is_ok_and(|me| me.file_name() == path.file_name() || me.starts_with(path))
}

/// What the executable calls itself: its version resource's name, else its file name.
fn name_of(path: &Path) -> String {
    #[cfg(windows)]
    if let Some(n) = win::version_name(path) {
        return n;
    }
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Starts watching for the picked programs.
pub fn start(cx: &mut gpui::App) {
    #[cfg(any(windows, target_os = "macos"))]
    {
        // The Steam game gets an overlay whether or not Playing is shared.
        crate::steam::start();
        platform::start(cx);
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = cx;
}

/// Games with no Mini App window behind them that get an overlay: the running Steam game.
pub fn games() -> Vec<crate::overlay::Game> {
    #[cfg(any(windows, target_os = "macos"))]
    return platform::games();
    #[cfg(not(any(windows, target_os = "macos")))]
    Vec::new()
}

/// Matches the program overlays to the games open now: whether any is up.
pub fn sync(games: &[crate::overlay::Game], cx: &mut gpui::App) -> bool {
    #[cfg(any(windows, target_os = "macos"))]
    return platform::sync(games, cx);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (games, cx);
        false
    }
}

/// The program overlays' shortcuts changed.
pub fn rebind() {
    #[cfg(any(windows, target_os = "macos"))]
    platform::rebind();
}

#[cfg(windows)]
pub use win::{replay, save_clip};
#[cfg(target_os = "macos")]
pub use mac::{replay, save_clip};

/// The overlays' state, for devctl.
pub fn state() -> serde_json::Value {
    #[cfg(target_os = "macos")]
    return mac::state();
    #[cfg(not(target_os = "macos"))]
    serde_json::Value::Null
}

/// The labels of the programs running now.
pub fn running() -> Vec<String> {
    #[cfg(any(windows, target_os = "macos"))]
    return platform::running();
    #[cfg(not(any(windows, target_os = "macos")))]
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_ignores_the_paths_case() {
        assert_eq!(label_of(r"C:\Games\Foo.EXE"), label_of(r"c:\games\foo.exe"));
        assert!(is_program(&label_of(r"C:\Games\Foo.exe")));
        assert!(!is_program("miniapp:solo:abc"));
    }
}

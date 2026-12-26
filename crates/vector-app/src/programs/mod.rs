//! Programs: games outside Vector that the overlay goes over, picked by their executable. Nothing
//! is loaded into a program: its window is found and followed from outside, and the overlay is a
//! window of Vector's own drawn above it, so anti-cheat sees no hook and no foreign module.

#![cfg_attr(not(any(windows, target_os = "macos", target_os = "linux")), allow(dead_code))]

use std::path::Path;
use std::sync::Mutex;

#[cfg(windows)]
mod audio_win;
#[cfg(windows)]
mod backdrop_win;
#[cfg(windows)]
mod win;
#[cfg(windows)]
pub mod zorder_win;
#[cfg(target_os = "macos")]
mod backdrop_mac;
#[cfg(target_os = "macos")]
mod capture_mac;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac as platform;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "linux")]
mod shortcuts_linux;
#[cfg(target_os = "linux")]
pub(crate) mod wayland_linux;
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
pub const SUPPORTED: bool = cfg!(any(windows, target_os = "macos", target_os = "linux"));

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
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    platform::rescan();
}

/// Adds the executable at `path`; the one already there when it was picked before.
pub fn add(path: &Path) -> Option<Program> {
    let shown = path.to_string_lossy().into_owned();
    // An executable on Windows; an app bundle on macOS; any executable file on Linux.
    #[cfg(target_os = "linux")]
    let is_exe = {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    #[cfg(not(target_os = "linux"))]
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
    crate::overlay::forget_game(&label_of(path));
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

/// A minimised game, or one on another desktop, is still running: it keeps its place, and so its
/// overlay and replay, unless another window of its own is up.
#[cfg_attr(not(windows), allow(dead_code))]
fn keep_parked<T: Clone>(last: &[T], found: &mut Vec<T>, label: impl Fn(&T) -> &str, parked: impl Fn(&T) -> bool) {
    for was in last {
        if !found.iter().any(|f| label(f) == label(was)) && parked(was) {
            found.push(was.clone());
        }
    }
}

/// Starts watching for the picked programs.
pub fn start(cx: &mut gpui::App) {
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    {
        // The Steam game gets an overlay whether or not Playing is shared.
        crate::steam::start();
        platform::start(cx);
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    let _ = cx;
}

/// Games with no Mini App window behind them that get an overlay: the running Steam game.
pub fn games() -> Vec<crate::overlay::Game> {
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    return platform::games();
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    Vec::new()
}

/// Matches the program overlays to the games open now: whether any is up.
pub fn sync(games: &[crate::overlay::Game], cx: &mut gpui::App) -> bool {
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    return platform::sync(games, cx);
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = (games, cx);
        false
    }
}

/// Reports which overlaid game is in front from now on, for hosts without watchers of their own.
#[cfg(windows)]
pub fn watch_front() {
    win::global_hooks();
    win::refresh();
}

/// The program overlays' shortcuts changed.
pub fn rebind() {
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    platform::rebind();
}

#[cfg(windows)]
pub use win::{replay, save_clip};
#[cfg(target_os = "macos")]
pub use mac::{replay, save_clip};

/// The overlays' state, for devctl.
pub fn state() -> serde_json::Value {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    return platform::state();
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    serde_json::Value::Null
}

/// The programs' overlay helper exited: the overlays are placed again in a new one.
#[cfg(target_os = "linux")]
pub fn helper_gone() {
    linux::helper_gone();
}

/// The labels of the programs running now.
pub fn running() -> Vec<String> {
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    return platform::running();
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    Vec::new()
}

/// The overlay helper couldn't grab the shortcut at `which` in the overlay's keys.
#[cfg(target_os = "linux")]
pub fn key_taken(which: usize) {
    linux::key_taken(which);
}

/// Why the desktop won't give Vector `key`, as last looked.
pub fn key_trouble(key: &crate::overlay::layout::Hotkey) -> Option<Trouble> {
    #[cfg(target_os = "linux")]
    return platform::key_trouble(key);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = key;
        None
    }
}

/// Why a shortcut doesn't reach the overlay.
#[derive(Clone, Debug, PartialEq)]
pub enum Trouble {
    /// Something else holds it, by its own name where that is known.
    Taken(Option<String>),
    /// The desktop registers no shortcut for Vector.
    Refused,
}

impl Trouble {
    /// What to tell the person about `key`.
    pub fn message(&self, key: &crate::overlay::layout::Hotkey) -> gpui::SharedString {
        let chord = key.caps().join(" + ");
        match self {
            Trouble::Taken(Some(by)) => crate::t::keys_taken(by.clone(), chord),
            Trouble::Taken(None) => crate::t::keys_taken_app(chord),
            Trouble::Refused => crate::t::keys_unavailable(chord),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_minimised_game_keeps_its_place_until_another_window_of_its_is_up() {
        let last = [("a", 1), ("b", 2), ("c", 3)];
        let mut found = vec![("b", 20)];
        keep_parked(&last, &mut found, |f| f.0, |f| f.0 != "c");
        assert_eq!(found, [("b", 20), ("a", 1)]);
    }

    #[test]
    fn a_label_ignores_the_paths_case() {
        assert_eq!(label_of(r"C:\Games\Foo.EXE"), label_of(r"c:\games\foo.exe"));
        assert!(is_program(&label_of(r"C:\Games\Foo.exe")));
        assert!(!is_program("miniapp:solo:abc"));
    }
}

//! Programs: games outside Vector that the overlay goes over, picked by their executable. Nothing
//! is loaded into a program: its window is found and followed from outside, and the overlay is a
//! window of Vector's own drawn above it, so anti-cheat sees no hook and no foreign module.

#![cfg_attr(not(windows), allow(dead_code))]

use std::path::Path;
use std::sync::Mutex;

#[cfg(windows)]
mod win;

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
pub const SUPPORTED: bool = cfg!(windows);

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
    #[cfg(windows)]
    win::rescan();
}

/// Adds the executable at `path`; the one already there when it was picked before.
pub fn add(path: &Path) -> Option<Program> {
    let shown = path.to_string_lossy().into_owned();
    let is_exe = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));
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
    std::env::current_exe().is_ok_and(|me| me.file_name() == path.file_name())
}

/// What the executable calls itself: its product name, else its file name.
fn name_of(path: &Path) -> String {
    #[cfg(windows)]
    if let Some(n) = win::product_name(path) {
        return n;
    }
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Starts watching for the picked programs.
pub fn start(cx: &mut gpui::App) {
    #[cfg(windows)]
    win::start(cx);
    #[cfg(not(windows))]
    let _ = cx;
}

/// Matches the program overlays to the games open now: whether any is up.
pub fn sync(games: &[crate::overlay::Game], cx: &mut gpui::App) -> bool {
    #[cfg(windows)]
    return win::sync(games, cx);
    #[cfg(not(windows))]
    {
        let _ = (games, cx);
        false
    }
}

/// The program overlays' shortcuts changed.
pub fn rebind() {
    #[cfg(windows)]
    win::rebind();
}

#[cfg(windows)]
pub use win::{replay, save_clip};

/// The labels of the programs running now.
pub fn running() -> Vec<String> {
    #[cfg(windows)]
    return win::running();
    #[cfg(not(windows))]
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

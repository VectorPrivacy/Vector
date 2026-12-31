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
/// Characters a chosen name holds: as many as friends' Playing status carries.
pub const NAME_MAX: usize = vector_core::presence::wire::TEXT_CAP;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Program {
    /// The executable, as picked.
    pub path: String,
    pub name: String,
    /// The executable's own name, kept while another was chosen over it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,
}

impl Program {
    pub fn label(&self) -> String {
        label_of(&self.path)
    }

    /// The executable's own name, whether or not another was chosen.
    pub fn own_name(&self) -> &str {
        self.original.as_deref().unwrap_or(&self.name)
    }

    /// Takes `chosen` as its name, or its own again when that's blank: whether anything changed.
    fn set_name(&mut self, chosen: &str) -> bool {
        // Kept as it is, an executable's own name may run past what a chosen one can.
        if chosen == self.name {
            return false;
        }
        let chosen = vector_core::presence::wire::clean(chosen, NAME_MAX);
        let own = self.own_name().to_string();
        let name = if chosen.is_empty() { own.clone() } else { chosen };
        if name == self.name {
            return false;
        }
        self.original = (name != own).then_some(own);
        self.name = name;
        true
    }
}

pub fn label_of(path: &str) -> String {
    format!("{PREFIX}{}", path.to_lowercase())
}

pub fn is_program(label: &str) -> bool {
    label.starts_with(PREFIX)
}

/// The overlay over program `label` opened or closed: on some desktops its game loses the focus
/// meanwhile.
#[cfg(target_os = "linux")]
pub fn set_opened(label: &str, open: bool) {
    linux::set_opened(label, open);
}

/// Whether this platform can follow a program's window.
pub fn supported() -> bool {
    // Sandboxed, a program's window is only visible through X11.
    // Gamescope shows no other app's window over a game, and an unseen overlay would still take
    // the controller.
    cfg!(any(windows, target_os = "macos", target_os = "linux")) && !crate::steam::game_mode() && (!crate::flatpak::sandboxed() || std::env::var_os("DISPLAY").is_some())
}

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

/// Why a file isn't taken as a program, or one didn't start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Refused {
    NotProgram,
    /// The file is no longer where it was picked.
    Missing,
    /// A program the system won't run until it's marked executable.
    NotExecutable,
    /// A Windows program on a Linux without Wine.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    NeedsWine,
    Failed,
}

/// Whether `path` is something this computer can run: an `.exe` on Windows, an app bundle on
/// macOS, and on Linux whatever the file itself turns out to be.
fn check(path: &Path) -> Result<(), Refused> {
    #[cfg(target_os = "linux")]
    return linux::check(path).map(|_| ());
    #[cfg(not(target_os = "linux"))]
    {
        let wanted = if cfg!(target_os = "macos") { "app" } else { "exe" };
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case(wanted)) { Ok(()) } else { Err(Refused::NotProgram) }
    }
}

/// Adds the program at `path`; the one already there when it was picked before.
pub fn add(path: &Path) -> Result<Program, Refused> {
    check(path)?;
    if is_vector(path) {
        return Err(Refused::NotProgram);
    }
    let shown = path.to_string_lossy().into_owned();
    let mut all = list();
    if let Some(p) = all.iter().find(|p| if cfg!(target_os = "linux") { p.path == shown } else { p.path.eq_ignore_ascii_case(&shown) }) {
        return Ok(p.clone());
    }
    let p = Program { path: shown, name: name_of(path), original: None };
    all.push(p.clone());
    store(all);
    Ok(p)
}

/// Starts the program at `path`. The receiver hears if it gives up straight away, which is all a
/// missing library or runtime shows of itself.
pub fn launch(path: &Path) -> Result<futures::channel::oneshot::Receiver<()>, Refused> {
    if !path.exists() {
        return Err(Refused::Missing);
    }
    let (failed, heard) = futures::channel::oneshot::channel();
    #[cfg(target_os = "linux")]
    let mut cmd = linux::command(path)?;
    // An app bundle is a folder: `open` starts what is in it.
    #[cfg(target_os = "macos")]
    let mut cmd = {
        check(path)?;
        let mut cmd = std::process::Command::new("/usr/bin/open");
        cmd.arg(path);
        cmd
    };
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    let mut cmd = {
        let mut cmd = std::process::Command::new(path);
        if let Some(dir) = path.parent() {
            cmd.current_dir(dir);
        }
        cmd
    };
    let child = cmd.spawn().map_err(|e| {
        log::warn!("program didn't start: {e}");
        Refused::Failed
    })?;
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    watch(child, failed);
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    drop((child, failed));
    Ok(heard)
}

/// Waits on a started program so it doesn't linger as a zombie, telling of an early failure.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn watch(mut child: std::process::Child, failed: futures::channel::oneshot::Sender<()>) {
    const EARLY: std::time::Duration = std::time::Duration::from_secs(3);
    let waiter = move || {
        let started = std::time::Instant::now();
        let status = child.wait();
        if started.elapsed() < EARLY && status.is_ok_and(|s| !s.success()) {
            let _ = failed.send(());
        }
    };
    if let Err(e) = std::thread::Builder::new().name("vector-program-wait".into()).spawn(waiter) {
        log::warn!("program not waited on: {e}");
    }
}

/// Names the program at `path`; a blank name gives it back its own.
pub fn rename(path: &str, name: &str) {
    let mut all = list();
    let Some(p) = all.iter_mut().find(|p| p.path == path) else { return };
    if !p.set_name(name) {
        return;
    }
    let (label, name) = (p.label(), p.name.clone());
    store(all);
    crate::miniapp::presence::renamed(&label, &name);
}

pub fn remove(path: &str) {
    let mut all = list();
    all.retain(|p| !p.path.eq_ignore_ascii_case(path));
    crate::overlay::forget_game(&label_of(path));
    store(all);
}

/// Vector itself is never a game: its own windows are the overlay.
fn is_vector(path: &Path) -> bool {
    // Run as an AppImage, the executable is inside its mount and the file picked is the image.
    std::env::current_exe().is_ok_and(|me| me.file_name() == path.file_name() || me.starts_with(path))
        || std::env::var_os("APPIMAGE").is_some_and(|image| image == path.as_os_str())
}

/// What the executable calls itself: its version resource's name, else its file name.
fn name_of(path: &Path) -> String {
    #[cfg(windows)]
    if let Some(n) = win::version_name(path) {
        return n;
    }
    #[cfg(target_os = "linux")]
    return linux::name_of(path);
    #[cfg(not(target_os = "linux"))]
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
        if !crate::steam::game_mode() {
            platform::start(cx);
        }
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

/// Asks the running program `label` to close, as its window's close button would. It is never
/// killed: a game may stop to ask about saving, or ignore this.
pub fn quit(label: &str) {
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    platform::quit(label);
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    let _ = label;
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
    fn a_chosen_name_keeps_the_programs_own_to_go_back_to() {
        let mut p = Program { path: "/games/th08".into(), name: "th08".into(), original: None };
        assert!(p.set_name("  Imperishable\n Night \u{202E}"));
        assert_eq!((p.name.as_str(), p.own_name()), ("Imperishable Night", "th08"));
        assert!(p.set_name("Touhou 8"));
        assert_eq!(p.original.as_deref(), Some("th08"));
        assert!(!p.set_name("Touhou 8"));
        assert!(p.set_name("   "));
        assert_eq!((p.name.as_str(), p.original.as_deref()), ("th08", None));
        assert!(!p.set_name("th08"));
    }

    #[test]
    fn a_chosen_name_is_no_longer_than_friends_are_shown() {
        let mut p = Program { path: "/games/a".into(), name: "a".into(), original: None };
        assert!(p.set_name(&"é".repeat(NAME_MAX * 2)));
        assert_eq!(p.name.chars().count(), NAME_MAX);
        assert_eq!(vector_core::presence::wire::clean(&p.name, NAME_MAX), p.name);
    }

    #[test]
    fn a_list_saved_before_names_could_change_still_loads() {
        let l: Vec<Program> = serde_json::from_str(r#"[{"path":"/games/th08","name":"th08"}]"#).unwrap();
        assert_eq!(l[0].own_name(), "th08");
    }

    #[test]
    fn a_label_ignores_the_paths_case() {
        assert_eq!(label_of(r"C:\Games\Foo.EXE"), label_of(r"c:\games\foo.exe"));
        assert!(is_program(&label_of(r"C:\Games\Foo.exe")));
        assert!(!is_program("miniapp:solo:abc"));
    }
}

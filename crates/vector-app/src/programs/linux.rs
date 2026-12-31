//! Programs on Linux, and the Steam game running. Game windows come from the X server's client
//! list (XWayland's, under Wayland); a game on Wayland itself has none and is found by its process
//! (`wayland_linux`). Nothing is opened or hooked: only window properties, the executable's name,
//! its environment and the libraries it mapped are read. The overlay itself is drawn by the
//! programs' helper over the game; this side finds it and says where it is.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;
use std::sync::{LazyLock, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::App;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, MapState, Window};
use x11rb::rust_connection::RustConnection;

use super::{Refused, Trouble, wayland_linux as wayland};
use crate::overlay::layout::Hotkey;
use crate::overlay::{Game, Toast, ToastKind, toast_key};

/// A game's window, as the scan last found it.
#[derive(Clone, Debug, PartialEq)]
struct Found {
    label: String,
    name: String,
    pid: u32,
    xid: u32,
    /// x, y, w, h on the root window: the window's content, without the window manager's frame.
    frame: [i32; 4],
    steam: Option<u32>,
    /// The lowest other window over the game, 0 for none.
    under: u32,
    /// Has the keyboard, itself or through the overlay over it.
    front: bool,
}

impl Found {
    /// On Wayland itself: no X window, `xid` 0.
    fn native(&self) -> bool {
        self.xid == 0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Seen {
    found: Vec<Found>,
    /// The active window.
    active: u32,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
    /// Programs whose overlay the helper holds.
    static LIVE: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

static WATCHER: Mutex<Option<std::thread::Thread>> = Mutex::new(None);

const RECHECK: Duration = Duration::from_secs(5);

thread_local! {
    static CHECKED: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
    /// The trouble last told of, so each is said once.
    static TOLD: RefCell<Option<(Hotkey, Trouble)>> = const { RefCell::new(None) };
}

/// One of Vector's own windows has the keyboard: no game on Wayland itself can be in front.
static OWN_FOCUS: AtomicBool = AtomicBool::new(false);

const SLOW: Duration = Duration::from_secs(2);
const FAST: Duration = Duration::from_millis(250);
/// Programs whose overlay is open, or since when it has been closed.
static OPENED: LazyLock<Mutex<HashMap<String, Option<std::time::Instant>>>> = LazyLock::new(Default::default);
/// How long after an overlay closes its game still counts as in front: focus is on its way back.
const RETURNING: Duration = Duration::from_secs(1);

/// The overlay over `label` opened or closed.
pub fn set_opened(label: &str, open: bool) {
    let mut opened = OPENED.lock().unwrap_or_else(|e| e.into_inner());
    if open {
        opened.insert(label.to_string(), None);
    } else if let Some(closed) = opened.get_mut(label) {
        closed.get_or_insert_with(std::time::Instant::now);
    }
    drop(opened);
    rescan();
}

/// Hyprland gives an open overlay's input to a surface of its own, so focus says nothing of its
/// game: it is in front for as long as it is on screen.
fn keep_front(found: &mut [Found]) {
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_none() {
        return;
    }
    let mut opened = OPENED.lock().unwrap_or_else(|e| e.into_inner());
    opened.retain(|_, closed| closed.is_none_or(|at| at.elapsed() < RETURNING));
    if !found.iter().any(|f| opened.contains_key(&f.label)) {
        return;
    }
    let Some(tree) = wayland::hypr_tree() else { return };
    for f in found.iter_mut().filter(|f| opened.contains_key(&f.label)) {
        f.front = wayland::hypr_on_screen(&tree, f.pid);
    }
}

/// A window smaller than this is a launcher or a splash, not the game.
const MIN_SIDE: u16 = 200;

struct Atoms {
    stacking: u32,
    active: u32,
    pid: u32,
    steam_game: u32,
    role: u32,
    shadow: u32,
}

struct X {
    conn: RustConnection,
    root: Window,
    atoms: Atoms,
}

impl X {
    fn open() -> Option<X> {
        std::env::var_os("DISPLAY")?;
        let (conn, n) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots[n].root;
        let atom = |name: &str| conn.intern_atom(false, name.as_bytes()).ok()?.reply().ok().map(|r| r.atom);
        let atoms = Atoms {
            stacking: atom("_NET_CLIENT_LIST_STACKING")?, // i18n-exempt: X11 atom
            active: atom("_NET_ACTIVE_WINDOW")?,          // i18n-exempt: X11 atom
            pid: atom("_NET_WM_PID")?,                    // i18n-exempt: X11 atom
            steam_game: atom("STEAM_GAME")?,              // i18n-exempt: X11 atom
            role: atom("WM_WINDOW_ROLE")?,                // i18n-exempt: X11 atom
            shadow: atom("_GTK_FRAME_EXTENTS")?,          // i18n-exempt: X11 atom
        };
        Some(X { conn, root, atoms })
    }

    fn cardinal(&self, w: Window, prop: u32) -> Option<u32> {
        let r = self.conn.get_property(false, w, prop, AtomEnum::ANY, 0, 1).ok()?.reply().ok()?;
        r.value32()?.next()
    }

    /// Asks `w` to close: through the window manager where it takes that, else by the window's
    /// own close protocol. `None` when neither is there to ask.
    fn close(&self, w: Window) -> Option<()> {
        let atom = |name: &str| self.conn.intern_atom(false, name.as_bytes()).ok()?.reply().ok().map(|r| r.atom);
        let list = |of: Window, prop: u32| -> Vec<u32> {
            let r = self.conn.get_property(false, of, prop, AtomEnum::ATOM, 0, 4096).ok().and_then(|c| c.reply().ok());
            r.and_then(|r| r.value32().map(Iterator::collect)).unwrap_or_default()
        };
        let close = atom("_NET_CLOSE_WINDOW")?; // i18n-exempt: X11 atom
        if list(self.root, atom("_NET_SUPPORTED")?).contains(&close) { // i18n-exempt: X11 atom
            // Source 2: a pager, so the window manager doesn't weigh it as focus stealing.
            let event = ClientMessageEvent::new(32, w, close, [0u32, 2, 0, 0, 0]);
            self.conn.send_event(false, self.root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, event).ok()?;
        } else {
            let protocols = atom("WM_PROTOCOLS")?; // i18n-exempt: X11 atom
            let delete = atom("WM_DELETE_WINDOW")?; // i18n-exempt: X11 atom
            if !list(w, protocols).contains(&delete) {
                return None;
            }
            let event = ClientMessageEvent::new(32, w, protocols, [delete, 0, 0, 0, 0]);
            self.conn.send_event(false, w, EventMask::NO_EVENT, event).ok()?;
        }
        self.conn.flush().ok()
    }

    /// The window's WM_CLASS: its instance and class names, lowercased.
    fn class(&self, w: Window) -> Vec<String> {
        let reply = self.conn.get_property(false, w, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 64).ok().and_then(|c| c.reply().ok());
        let raw = reply.map(|r| r.value).unwrap_or_default();
        raw.split(|&b| b == 0).filter(|s| !s.is_empty()).map(|s| String::from_utf8_lossy(s).to_lowercase()).collect()
    }

    fn windows(&self, prop: u32) -> Vec<Window> {
        let Some(r) = self.conn.get_property(false, self.root, prop, AtomEnum::WINDOW, 0, 4096).ok().and_then(|c| c.reply().ok()) else { return Vec::new() };
        r.value32().map(|v| v.collect()).unwrap_or_default()
    }

    /// Whether `w` is the helper's window that takes keys for an overlay over a native game.
    fn is_keys_window(&self, w: Window) -> bool {
        w != 0
            && self.conn.get_property(false, w, self.atoms.role, AtomEnum::ANY, 0, 16).ok().and_then(|c| c.reply().ok()).is_some_and(|r| r.value == wayland::KEYS_ROLE.as_bytes())
    }

    /// The primary monitor, or the first: where a native game is taken to be when nothing says.
    fn monitor(&self) -> Option<[i32; 4]> {
        let all = self.conn.randr_get_monitors(self.root, true).ok()?.reply().ok()?.monitors;
        let m = all.iter().find(|m| m.primary).or_else(|| all.first())?;
        Some([i32::from(m.x), i32::from(m.y), i32::from(m.width), i32::from(m.height)])
    }

    /// The monitor RandR knows as `name`, in X pixels.
    fn monitor_named(&self, name: &str) -> Option<[i32; 4]> {
        let all = self.conn.randr_get_monitors(self.root, true).ok()?.reply().ok()?.monitors;
        let m = all.iter().find(|m| self.conn.get_atom_name(m.name).ok().and_then(|c| c.reply().ok()).is_some_and(|r| r.name == name.as_bytes()))?;
        Some([i32::from(m.x), i32::from(m.y), i32::from(m.width), i32::from(m.height)])
    }

    /// The lowest window of another program seen over `game`, 0 for none.
    fn over(&self, stacking: &[Window], game: &Found) -> Window {
        let [gx, gy, gw, gh] = game.frame;
        let above = stacking.iter().skip_while(|&&w| w != game.xid).skip(1);
        above
            .copied()
            .find(|&w| {
                self.cardinal(w, self.atoms.pid) != Some(game.pid)
                    && self.area(w).is_some_and(|[x, y, w, h]| x < gx + gw && x + w > gx && y < gy + gh && y + h > gy)
            })
            .unwrap_or(0)
    }

    /// A shown window's content on the root window, however small.
    fn area(&self, w: Window) -> Option<[i32; 4]> {
        let attrs = self.conn.get_window_attributes(w).ok()?.reply().ok()?;
        if attrs.map_state != MapState::VIEWABLE {
            return None;
        }
        let g = self.conn.get_geometry(w).ok()?.reply().ok()?;
        let at = self.conn.translate_coordinates(w, self.root, 0, 0).ok()?.reply().ok()?;
        Some([i32::from(at.dst_x), i32::from(at.dst_y), i32::from(g.width), i32::from(g.height)])
    }

    /// The content of a window big enough to be a game, less any shadow it draws itself.
    fn frame(&self, w: Window) -> Option<[i32; 4]> {
        let shadow = self.conn.get_property(false, w, self.atoms.shadow, AtomEnum::CARDINAL, 0, 4).ok().and_then(|c| c.reply().ok());
        let shadow: Vec<u32> = shadow.and_then(|r| r.value32().map(Iterator::collect)).unwrap_or_default();
        self.area(w).map(|f| inset(f, &shadow)).filter(|f| f[2] >= i32::from(MIN_SIDE) && f[3] >= i32::from(MIN_SIDE))
    }
}

/// `frame` without the margins `_GTK_FRAME_EXTENTS` gives: left, right, top, bottom.
fn inset([x, y, w, h]: [i32; 4], margins: &[u32]) -> [i32; 4] {
    let &[l, r, t, b] = margins else { return [x, y, w, h] };
    let [l, r, t, b] = [l, r, t, b].map(|m| i32::try_from(m).unwrap_or(0).clamp(0, 512));
    [x + l, y + t, w - l - r, h - t - b]
}

/// What a picked file is, told by its first bytes: Linux programs rarely have an extension.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Binary,
    AppImage,
    Script,
    /// A Windows program, run through Wine.
    Windows,
}

fn sniff(path: &Path) -> Option<Kind> {
    let mut head = [0u8; 11];
    let mut file = std::fs::File::open(path).ok()?;
    let n = std::io::Read::read(&mut file, &mut head).ok()?;
    let head = &head[..n];
    let exe = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));
    if head.starts_with(b"\x7fELF") {
        let image = matches!(head.get(8..11), Some([b'A', b'I', 1 | 2]));
        Some(if image { Kind::AppImage } else { Kind::Binary })
    } else if head.starts_with(b"#!") {
        Some(Kind::Script)
    } else {
        (exe && head.starts_with(b"MZ")).then_some(Kind::Windows)
    }
}

/// Whether a window of `class` is the program at `path`, going by its name: Wine names a window
/// for its `.exe`, and most games name theirs for their binary.
fn class_is(class: &[String], path: &str) -> bool {
    let file = Path::new(path).file_name().map(|f| f.to_string_lossy().to_lowercase()).unwrap_or_default();
    let name = name_of(Path::new(path)).to_lowercase();
    class.iter().any(|c| *c == file || *c == name)
}

/// The names a Steam game's window may carry where its process can't be read: Proton's, and
/// those of the programs in its folder.
fn steam_classes(app: u32) -> Vec<String> {
    let mut out = vec![format!("steam_app_{app}")]; // i18n-exempt: window class
    let Some(game) = crate::steam::installed().into_iter().find(|g| g.app == app && !g.installdir.is_empty()) else { return out };
    let dir = game.library.join("steamapps").join("common").join(&game.installdir);
    for file in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if file.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0) {
            out.push(name_of(&file.path()).to_lowercase());
            out.push(file.file_name().to_string_lossy().to_lowercase());
        }
    }
    out
}

/// Whether `path` can be added: Wine runs a `.exe` without the executable bit, nothing else does.
pub(super) fn check(path: &Path) -> Result<Kind, Refused> {
    let meta = std::fs::metadata(path).ok().filter(std::fs::Metadata::is_file).ok_or(Refused::NotProgram)?;
    let kind = sniff(path).ok_or(Refused::NotProgram)?;
    if kind != Kind::Windows && meta.permissions().mode() & 0o111 == 0 {
        return Err(Refused::NotExecutable);
    }
    Ok(kind)
}

/// Set on what a script starts, which is otherwise nothing like the file picked.
const MARK: &str = "VECTOR_PROGRAM"; // i18n-exempt: environment name

fn real(path: &str) -> String {
    std::fs::canonicalize(path).map_or_else(|_| path.to_string(), |p| p.to_string_lossy().into_owned())
}

fn on_path(name: &str) -> Option<std::path::PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join(name)).find(|p| p.is_file())
}

/// The program a script's first line names to run it.
fn interpreter(path: &str) -> Option<String> {
    let mut head = [0u8; 256];
    let n = std::io::Read::read(&mut std::fs::File::open(path).ok()?, &mut head).ok()?;
    let line = head[2.min(n)..n].split(|&b| b == b'\n').next()?;
    let line = String::from_utf8_lossy(line);
    let mut words = line.split_whitespace();
    let mut run = words.next()?.to_string();
    if run.ends_with("/env") {
        run = on_path(words.find(|w| !w.starts_with('-') && !w.contains('='))?)?.to_string_lossy().into_owned();
    }
    Some(real(&run))
}

/// A picked program, as its processes are told apart.
#[derive(Debug)]
pub(super) struct Target {
    path: String,
    /// `path` with links followed, as `/proc` names files.
    real: String,
    kind: Kind,
    /// A script's interpreter.
    interpreter: Option<String>,
}

impl Target {
    fn of(path: &str) -> Target {
        let kind = sniff(Path::new(path)).unwrap_or(Kind::Binary);
        let interpreter = (kind == Kind::Script).then(|| interpreter(path)).flatten();
        Target { path: path.to_string(), real: real(path), kind, interpreter }
    }
}

/// What a process says about itself, each part read when first asked for.
struct Proc {
    pid: u32,
    exe: Option<String>,
    env: OnceCell<Env>,
}

/// The Steam game, AppImage or script a process runs as.
#[derive(Default)]
struct Env {
    appimage: Option<String>,
    steam: Option<u32>,
    mark: Option<String>,
}

fn link(path: String) -> Option<String> {
    std::fs::read_link(path).ok().map(|p| p.to_string_lossy().into_owned())
}

fn args(pid: u32) -> Vec<String> {
    let raw = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    raw.split(|&b| b == 0).filter(|a| !a.is_empty()).map(|a| String::from_utf8_lossy(a).into_owned()).collect()
}

fn parent(pid: u32) -> Option<u32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok().filter(|&p| p > 1)
}

impl Proc {
    fn new(pid: u32) -> Proc {
        Proc { pid, exe: link(format!("/proc/{pid}/exe")), env: OnceCell::new() }
    }

    fn env(&self) -> &Env {
        self.env.get_or_init(|| {
            let env = std::fs::read(format!("/proc/{}/environ", self.pid)).unwrap_or_default();
            let mut out = Env::default();
            for kv in env.split(|&b| b == 0) {
                let kv = String::from_utf8_lossy(kv);
                let Some((key, v)) = kv.split_once('=') else { continue };
                match key {
                    "SteamAppId" | "SteamGameId" => out.steam = out.steam.or_else(|| v.parse().ok().filter(|&a| a != 0)), // i18n-exempt: environment names
                    "APPIMAGE" => out.appimage = Some(v.to_string()), // i18n-exempt: environment name
                    MARK => out.mark = Some(v.to_string()),
                    _ => {}
                }
            }
            out
        })
    }

    /// Whether it may be part of an AppImage, going by where it runs from.
    fn from_image(&self, t: &Target) -> bool {
        self.exe.as_deref().is_some_and(|e| e == t.real || e.contains("/.mount_") || e.contains("/appimage_extracted_"))
    }

    fn is(&self, t: &Target) -> bool {
        let Some(exe) = self.exe.as_deref() else { return false };
        if exe == t.real {
            return true;
        }
        match t.kind {
            Kind::Binary => false,
            Kind::AppImage => self.env().appimage.as_deref().is_some_and(|a| a == t.real || a == t.path),
            Kind::Script => self.env().mark.as_deref() == Some(t.real.as_str()) || self.under_script(t),
            Kind::Windows => {
                let name = exe.rsplit('/').next().unwrap_or(exe);
                name.starts_with("wine") && args(self.pid).first().is_some_and(|a| wine_runs(a, link(format!("/proc/{}/cwd", self.pid)).as_deref(), &t.real))
            }
        }
    }

    /// Whether it, or a process that started it, is the script's interpreter running it.
    fn under_script(&self, t: &Target) -> bool {
        let Some(interpreter) = t.interpreter.as_deref() else { return false };
        std::iter::successors(Some(self.pid), |&p| parent(p)).take(8).any(|pid| {
            if link(format!("/proc/{pid}/exe")).as_deref() != Some(interpreter) {
                return false;
            }
            let Some(script) = args(pid).into_iter().skip(1).find(|a| !a.starts_with('-')) else { return false };
            let script = match link(format!("/proc/{pid}/cwd")) {
                Some(cwd) => Path::new(&cwd).join(script),
                None => script.into(),
            };
            real(&script.to_string_lossy()) == t.real
        })
    }
}

/// Whether a Wine process's first argument is the file at `target`: a Windows path, or what
/// `wine` was given, from `cwd`. `Z:` is the whole filesystem; a game installed on another drive
/// matches by its folder and name.
fn wine_runs(arg: &str, cwd: Option<&str>, target: &str) -> bool {
    let windows = arg.replace('\\', "/").to_lowercase();
    let lower = target.to_lowercase();
    match windows.split_once(':') {
        Some(("z", path)) => path == lower,
        Some((drive, _)) if drive.len() == 1 => {
            let tail = |p: &str| p.rsplit('/').take(2).map(str::to_string).collect::<Vec<_>>();
            tail(&windows) == tail(&lower)
        }
        _ => {
            let full = Path::new(cwd.unwrap_or("/")).join(arg).components().collect::<std::path::PathBuf>();
            real(&full.to_string_lossy()).to_lowercase() == lower
        }
    }
}

/// The command that starts the program at `path`, in its own folder.
pub(super) fn command(path: &Path) -> Result<Command, Refused> {
    let kind = check(path)?;
    let mut cmd = match (kind, on_path("wine")) {
        (Kind::Windows, Some(wine)) => {
            let mut cmd = Command::new(wine);
            cmd.arg(path);
            cmd
        }
        // Without Wine on the path, only a system set up to run `.exe` files itself can.
        (Kind::Windows, None) if std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o111 == 0) => return Err(Refused::NeedsWine),
        _ => Command::new(path),
    };
    if let Some(dir) = path.parent() {
        cmd.current_dir(dir);
    }
    // Its own group: a signal to Vector's, such as Ctrl+C in a terminal, isn't the game's.
    std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
    cmd.stdin(std::process::Stdio::null());
    if let Some(appdir) = std::env::var("APPDIR").ok().filter(|d| !d.is_empty()) {
        unbundle(&mut cmd, std::env::vars(), &appdir);
    }
    if kind == Kind::Script {
        cmd.env(MARK, real(&path.to_string_lossy()));
    }
    Ok(cmd)
}

/// Run as an AppImage, Vector's environment points into its own bundle: a program started with
/// that would load Vector's libraries in place of the system's.
fn unbundle(cmd: &mut Command, vars: impl Iterator<Item = (String, String)>, appdir: &str) {
    for (key, value) in vars {
        // The first four say what is running; the GTK two are forced by the bundle's launcher.
        if matches!(key.as_str(), "APPDIR" | "APPIMAGE" | "ARGV0" | "OWD" | "GDK_BACKEND" | "GTK_THEME") {
            cmd.env_remove(&key);
        } else if value.contains(appdir) {
            let kept: Vec<&str> = value.split(':').filter(|v| !v.is_empty() && !v.starts_with(appdir)).collect();
            if kept.is_empty() {
                cmd.env_remove(&key);
            } else {
                cmd.env(&key, kept.join(":"));
            }
        }
    }
}

/// The file's name without what packaging adds to it: an AppImage's version and architecture.
pub(super) fn name_of(path: &Path) -> String {
    let file = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let Some((stem, ext)) = file.rsplit_once('.').filter(|(stem, _)| !stem.is_empty()) else { return file };
    let ext = ext.to_ascii_lowercase();
    if ext == "appimage" {
        return unversioned(stem).to_string();
    }
    let known = matches!(ext.as_str(), "sh" | "exe" | "x86" | "x86_64" | "bin" | "run" | "elf");
    if known { stem.to_string() } else { file }
}

fn unversioned(mut name: &str) -> &str {
    const BUILD: [&str; 10] = ["x86_64", "x86-64", "amd64", "aarch64", "arm64", "armhf", "i386", "i686", "linux", "x86"];
    loop {
        let lower = name.to_ascii_lowercase();
        let build = BUILD.iter().find(|b| lower.ends_with(*b)).map(|b| name.len() - b.len());
        let version = name.rfind(['-', '_']).map(|i| i + 1).filter(|&i| {
            let v = &name[i..];
            let digits = v.strip_prefix(['v', 'V']).unwrap_or(v);
            digits.starts_with(|c: char| c.is_ascii_digit()) && (v.len() != digits.len() || digits.contains('.'))
        });
        let Some(at) = build.or(version) else { return name };
        let Some(rest) = name[..at].strip_suffix(['-', '_', '.', ' ']).filter(|r| !r.is_empty()) else { return name };
        name = rest;
    }
}

fn steam_label(app: u32) -> String {
    format!("{}steam:{app}", super::PREFIX)
}

/// What the looks for native games keep between them.
#[derive(Default)]
struct Natives {
    /// Each game's process, by label.
    known: HashMap<String, u32>,
    searched: Option<std::time::Instant>,
}

/// Whether no X window has the keyboard. GNOME never says none: with a Wayland window focused it
/// names a hidden window of its own, one missing from the client list.
fn no_x_window(active: Window, clients: &[Window], gnome: bool) -> bool {
    active == 0 || (gnome && !clients.contains(&active))
}

/// Whether a game on Wayland itself has the keyboard, as far as can be told. `ours` is the
/// overlay holding it for the game. Sway and Hyprland say which window is focused; elsewhere it's
/// taken to be the game whenever neither an X window nor Vector is, so another Wayland app counts
/// too.
fn native_front(ours: bool, own: bool, told: Option<bool>, no_x: bool) -> bool {
    ours || (!own && told.unwrap_or(no_x))
}

/// The games among `programs` and Steam's that are on Wayland itself, so have no window in `found`.
fn natives(x: &X, programs: &[(super::Program, Target)], steam: Option<u32>, active: Window, clients: &[Window], found: &[Found], kept: &mut Natives) -> Vec<Found> {
    let mut want: Vec<(String, String, Option<&Target>, Option<u32>)> = Vec::new();
    if let Some(app) = steam {
        let name = crate::steam::name_of(app).unwrap_or_else(|| format!("Steam {app}")); // i18n-exempt: fallback name
        want.push((steam_label(app), name, None, Some(app)));
    }
    want.extend(programs.iter().map(|(p, target)| (p.label(), p.name.clone(), Some(target), None)));
    want.retain(|(label, ..)| !found.iter().any(|f| &f.label == label));
    kept.known.retain(|label, _| want.iter().any(|(l, ..)| l == label));
    if want.is_empty() {
        return Vec::new();
    }
    // Looked for no more often than the slow scan, however fast the scan runs for another game.
    let search = kept.searched.is_none_or(|t| t.elapsed() >= SLOW);
    if search {
        kept.searched = Some(std::time::Instant::now());
    }
    let mut tree = None;
    let mut hypr = None;
    let ours = x.is_keys_window(active);
    let own = OWN_FOCUS.load(Ordering::Relaxed);
    let no_x = no_x_window(active, clients, wayland::gnome());
    let mut out = Vec::new();
    for (label, name, program, app) in want {
        let is_game = |pid| match (program, app) {
            // Every process is looked at here: an AppImage's own run from its mount.
            (Some(t), _) => {
                let proc = Proc::new(pid);
                (t.kind != Kind::AppImage || proc.from_image(t)) && proc.is(t)
            }
            (None, app) => Proc::new(pid).env().steam == app,
        };
        let Some(pid) = wayland::find(kept.known.get(&label).copied(), search, is_game) else { continue };
        kept.known.insert(label.clone(), pid);
        // Sway and Hyprland say where the window is; elsewhere it's taken to fill the screen.
        let placed = tree
            .get_or_insert_with(wayland::sway_tree)
            .as_ref()
            .and_then(|t| wayland::sway_window(t, pid))
            .or_else(|| hypr.get_or_insert_with(wayland::hypr_tree).as_ref().and_then(|t| wayland::hypr_window(t, pid)));
        let at = placed.as_ref().map(|p| match p.output.as_ref().and_then(|(name, from)| Some((*from, x.monitor_named(name)?))) {
            Some((from, to)) => wayland::onto_x(p.frame, from, to),
            None => p.frame,
        });
        let Some(frame) = at.or_else(|| x.monitor()) else { continue };
        let front = native_front(ours, own, placed.map(|p| p.focused), no_x);
        out.push(Found { label, name, pid, xid: 0, frame, steam: app, under: 0, front });
    }
    out
}

fn scan(x: &X, programs: &[(super::Program, Target)], steam: Option<u32>, procs: &mut HashMap<u32, Rc<Proc>>, kept: &mut Natives, classes: &[String]) -> Seen {
    // A sandbox's /proc holds none of the host's processes: windows are told apart by class.
    let boxed = crate::flatpak::sandboxed();
    let me = std::process::id();
    let active = x.cardinal(x.root, x.atoms.active).unwrap_or(0);
    let mut found: Vec<Found> = Vec::new();
    let mut alive = HashSet::new();
    let stacking = x.windows(x.atoms.stacking);
    // Top of the stack first: each game's topmost big window is the one followed.
    for &w in stacking.iter().rev() {
        let Some(pid) = x.cardinal(w, x.atoms.pid).filter(|&p| p != 0 && p != me) else { continue };
        alive.insert(pid);
        let Some(frame) = x.frame(w) else { continue };
        let class = if boxed { x.class(w) } else { Vec::new() };
        let proc = (!boxed).then(|| procs.entry(pid).or_insert_with(|| Rc::new(Proc::new(pid))).clone());
        let tagged = x.cardinal(w, x.atoms.steam_game);
        let of_steam = |a: u32| match &proc {
            Some(p) => tagged == Some(a) || p.env().steam == Some(a),
            None => tagged == Some(a) || class.iter().any(|c| classes.contains(c)),
        };
        if let Some(app) = steam.filter(|&a| of_steam(a)) {
            let label = steam_label(app);
            if !found.iter().any(|f| f.label == label) {
                let name = crate::steam::name_of(app).unwrap_or_else(|| format!("Steam {app}")); // i18n-exempt: fallback name
                found.push(Found { label, name, pid, xid: w, frame, steam: Some(app), under: 0, front: w == active });
            }
            continue;
        }
        let picked = programs.iter().find(|(p, t)| match &proc {
            Some(proc) => proc.is(t),
            None => class_is(&class, &p.path),
        });
        let Some((p, _)) = picked else { continue };
        if !found.iter().any(|f| f.label == p.label()) {
            found.push(Found { label: p.label(), name: p.name.clone(), pid, xid: w, frame, steam: None, under: 0, front: w == active });
        }
    }
    procs.retain(|pid, _| alive.contains(pid));
    for f in &mut found {
        f.under = x.over(&stacking, f);
    }
    if wayland::session() && !boxed {
        let native = natives(x, programs, steam, active, &stacking, &found, kept);
        found.extend(native);
    }
    keep_front(&mut found);
    found.sort_by(|a, b| a.label.cmp(&b.label));
    Seen { found, active }
}

/// The desktop's shortcut was pressed: the summon key, for the native game in front.
fn pressed() {
    let front = SEEN.with(|s| s.borrow().found.iter().find(|f| f.native() && f.front).map(|f| f.label.clone()));
    let which = crate::overlay::keys().iter().position(|(k, _)| *k == crate::overlay::Key::Summon);
    if let (Some(label), Some(which)) = (front, which) {
        crate::miniapp::overlay::hotkey(label, which as u8);
    }
}

/// Holds the desktop's shortcut while a native game is in front.
fn hold_shortcut() {
    let native = SEEN.with(|s| s.borrow().found.iter().any(|f| f.native() && f.front));
    let key = native.then(|| crate::overlay::keys().into_iter().find(|(k, _)| *k == crate::overlay::Key::Summon).map(|(_, h)| h)).flatten();
    wayland::bind(key.as_ref());
}

/// Why `key` won't reach the overlay. Looks again if it has been a while, as the desktop's
/// shortcuts can change under us.
pub fn key_trouble(key: &Hotkey) -> Option<Trouble> {
    if CHECKED.with(|c| c.get().is_none_or(|at| at.elapsed() > RECHECK)) {
        check_keys();
    }
    wayland::trouble(key)
}

/// Asks the desktop whether it already uses any of the overlay's keys.
fn check_keys() {
    CHECKED.with(|c| c.set(Some(std::time::Instant::now())));
    wayland::check(crate::overlay::keys().into_iter().map(|(_, h)| h).filter(|h| !h.code.is_empty()).collect());
}

pub fn key_taken(which: usize) {
    if let Some((_, key)) = crate::overlay::keys().get(which)
        && wayland::trouble(key).is_none()
    {
        wayland::set_trouble(key, Some(Trouble::Taken(None)));
    }
}

/// Says, once, that the summon key won't work: over the game if an overlay is up, else as a
/// system notification.
fn tell_trouble(cx: &mut App) {
    // Only where an overlay was wanted: a game with its own switched off needs no word.
    if LIVE.with(|l| l.borrow().is_empty()) {
        return;
    }
    let key = crate::overlay::hotkey();
    let Some(trouble) = wayland::trouble(&key) else { return };
    if TOLD.with(|t| t.replace(Some((key.clone(), trouble.clone())))) == Some((key.clone(), trouble.clone())) {
        return;
    }
    let (title, body) = (crate::t::keys_taken_title(), trouble.message(&key));
    let toast = Toast { key: toast_key(), npub: None, title: title.clone(), body: body.clone(), chat: None, msg: None, direct: true, kind: ToastKind::Info, at: web_time::Instant::now(), file: None };
    if !crate::overlay::toast_all(toast, cx) {
        crate::backend::notify::device(title.to_string(), body.to_string());
    }
}

/// Lets the desktop's shortcut go as the app quits, before it exits.
pub fn stop() {
    wayland::bind(None);
    wayland::apply();
}

pub fn start(cx: &mut App) {
    let (changed_tx, mut changed) = mpsc::unbounded::<()>();
    wayland::on_trouble(move || {
        let _ = changed_tx.unbounded_send(());
    });
    cx.spawn(async move |cx| {
        while changed.next().await.is_some() {
            cx.update(|cx| {
                cx.refresh_windows();
                tell_trouble(cx);
            });
        }
    })
    .detach();
    check_keys();
    if wayland::session() {
        wayland::forget_stale();
        let (press_tx, mut presses) = mpsc::unbounded::<()>();
        wayland::serve(move || {
            let _ = press_tx.unbounded_send(());
        });
        // Wayland tells only Vector when its own window takes the keyboard: looked for as often
        // as the scan runs, while a native game does.
        cx.spawn(async move |cx| {
            loop {
                let native = SEEN.with(|s| s.borrow().found.iter().any(Found::native));
                cx.background_executor().timer(if native { FAST } else { SLOW }).await;
                let own = cx.update(|cx| cx.active_window().is_some());
                if OWN_FOCUS.swap(own, Ordering::Relaxed) != own && native {
                    rescan();
                }
            }
        })
        .detach();
        cx.spawn(async move |cx| {
            while presses.next().await.is_some() {
                cx.update(|_| pressed());
            }
        })
        .detach();
        cx.on_app_quit(|_| {
            stop();
            async {}
        })
        .detach();
    }
    let (tx, mut rx) = mpsc::unbounded::<Seen>();
    cx.spawn(async move |cx| {
        while let Some(seen) = rx.next().await {
            cx.update(|cx| {
                on_seen(seen);
                // A new game's overlay takes a moment: a word said before it is up is said to nobody.
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(SLOW).await;
                    cx.update(tell_trouble);
                })
                .detach();
            });
        }
    })
    .detach();
    let thread = std::thread::Builder::new().name("vector-programs".into()).spawn(move || {
        let Some(x) = X::open() else {
            log::info!("program overlays need an X11 display (XWayland under Wayland)");
            return;
        };
        let mut last = Seen::default();
        let mut procs: HashMap<u32, Rc<Proc>> = HashMap::new();
        let mut targets: Vec<(super::Program, Target)> = Vec::new();
        let mut kept = Natives::default();
        let mut classes: (Option<u32>, Vec<String>) = (None, Vec::new());
        loop {
            let programs = super::list();
            // What each file is gets read once, when the list changes.
            if !programs.iter().eq(targets.iter().map(|(p, _)| p)) {
                targets = programs.into_iter().map(|p| { let t = Target::of(&p.path); (p, t) }).collect();
            }
            let steam = crate::steam::running();
            if classes.0 != steam && crate::flatpak::sandboxed() {
                classes = (steam, steam.map(steam_classes).unwrap_or_default());
            }
            let seen = if targets.is_empty() && steam.is_none() { Seen::default() } else { scan(&x, &targets, steam, &mut procs, &mut kept, &classes.1) };
            let busy = !seen.found.is_empty();
            if seen != last || RESEND.load(Ordering::Relaxed) {
                if tx.unbounded_send(seen.clone()).is_err() {
                    return;
                }
                last = seen;
            }
            std::thread::park_timeout(if busy { FAST } else { SLOW });
        }
    });
    if let Ok(t) = thread {
        *WATCHER.lock().unwrap_or_else(|e| e.into_inner()) = Some(t.thread().clone());
    }
}

/// The list changed: look again now.
pub fn rescan() {
    if let Some(t) = WATCHER.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        t.unpark();
    }
}

/// The helper restarted, holding no overlays: the next scan places them all again.
pub fn helper_gone() {
    OPENED.lock().unwrap_or_else(|e| e.into_inner()).clear();
    RESEND.store(true, Ordering::Relaxed);
    rescan();
}

static RESEND: AtomicBool = AtomicBool::new(false);

pub fn running() -> Vec<String> {
    SEEN.with(|s| s.borrow().found.iter().map(|f| f.label.clone()).collect())
}

pub fn quit(label: &str) {
    let Some((xid, pid)) = SEEN.with(|s| s.borrow().found.iter().find(|f| f.label == label).map(|f| (f.xid, f.pid))) else { return };
    let asked = match xid {
        // On Wayland itself only the compositor can ask.
        0 => wayland::close_window(pid),
        _ => X::open().is_some_and(|x| x.close(xid).is_some()),
    };
    if !asked {
        log::warn!("program not asked to close");
    }
}

/// The Steam game running: an overlay game of its own, as no Mini App window stands for it.
pub fn games() -> Vec<Game> {
    SEEN.with(|s| {
        s.borrow()
            .found
            .iter()
            .filter_map(|f| {
                let app = f.steam?;
                Some(Game {
                    label: f.label.clone(),
                    name: f.name.clone(),
                    app_id: vector_core::presence::steam::game_id(app),
                    multiplayer: false,
                    chat_id: String::new(),
                    message_id: String::new(),
                    topic: None,
                    store: None,
                    steam: Some(app),
                })
            })
            .collect()
    })
}

fn on_seen(now: Seen) {
    let before = SEEN.with(|s| std::mem::replace(&mut *s.borrow_mut(), now.clone()));
    let mut changed = false;
    for gone in before.found.iter().filter(|b| !now.found.iter().any(|n| n.label == b.label)) {
        if gone.steam.is_none() {
            crate::miniapp::presence::closed(&gone.label);
        }
        changed = true;
    }
    for f in &now.found {
        match before.found.iter().find(|b| b.label == f.label) {
            None => {
                log::info!("program running: {}", f.name);
                check_keys();
                if f.steam.is_none() {
                    let seat = crate::miniapp::presence::Seat { chat_id: "", message_id: "", multiplayer: false };
                    crate::miniapp::presence::opened(&f.label, &f.name, &f.label, None, seat);
                }
                changed = true;
            }
            // A new process or window for the same game: the helper follows the new one.
            Some(_) => {}
        }
    }
    hold_shortcut();
    report_front();
    if changed {
        crate::overlay::host::changed();
    }
    if place_all(&before) {
        // Its frames and keys go to the new helper too.
        crate::miniapp::overlay::rebind();
    }
}

/// Tells the helper where each live overlay's game is, and whether it's the active window:
/// whether it was all sent again to a new helper.
fn place_all(before: &Seen) -> bool {
    let resend = RESEND.swap(false, std::sync::atomic::Ordering::Relaxed);
    SEEN.with(|s| {
        let s = s.borrow();
        LIVE.with(|l| {
            for label in l.borrow().iter() {
                let Some(f) = s.found.iter().find(|f| &f.label == label) else { continue };
                let was = before.found.iter().find(|b| b.label == f.label).map(|b| (b.xid, b.frame, b.front, b.under));
                if resend || was != Some((f.xid, f.frame, f.front, f.under)) {
                    crate::miniapp::overlay::place_program(label, f.xid, f.frame, f.front, f.under);
                }
            }
        });
    });
    resend
}

/// Puts an overlay over each running program in `games` and takes it off the rest.
pub fn sync(games: &[Game], _cx: &mut App) -> bool {
    let found = SEEN.with(|s| s.borrow().clone());
    let live: Vec<String> = LIVE.with(|l| l.borrow().iter().cloned().collect());
    for label in &live {
        if !games.iter().any(|g| &g.label == label) || !found.found.iter().any(|f| &f.label == label) {
            LIVE.with(|l| l.borrow_mut().remove(label));
            OPENED.lock().unwrap_or_else(|e| e.into_inner()).remove(label);
            crate::miniapp::overlay::program_gone(label);
        }
    }
    for f in &found.found {
        if games.iter().any(|g| g.label == f.label) && LIVE.with(|l| l.borrow_mut().insert(f.label.clone())) {
            crate::miniapp::overlay::place_program(&f.label, f.xid, f.frame, f.front, f.under);
        }
    }
    report_front();
    LIVE.with(|l| !l.borrow().is_empty())
}

fn report_front() {
    let front = SEEN.with(|s| LIVE.with(|l| s.borrow().found.iter().find(|f| f.front && l.borrow().contains(&f.label)).map(|f| f.label.clone())));
    crate::overlay::front::program(front);
}

pub fn rebind() {
    check_keys();
    hold_shortcut();
}

/// Each overlay's state, for devctl.
pub fn state() -> serde_json::Value {
    let seen = SEEN.with(|s| s.borrow().clone());
    let live: Vec<serde_json::Value> = seen
        .found
        .iter()
        .map(|f| {
            serde_json::json!({
                "label": f.label, "pid": f.pid, "xid": f.xid, "frame": f.frame,
                "front": f.front, "live": LIVE.with(|l| l.borrow().contains(&f.label)),
            })
        })
        .collect();
    serde_json::json!({ "active": seen.active, "live": live })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_window_class_names_its_program() {
        let class = |c: &str| vec![c.to_string()];
        assert!(class_is(&class("game.exe"), "/run/doc/1/Game.exe"));
        assert!(class_is(&class("game"), "/games/Game.x86_64"));
        assert!(class_is(&class("tool"), "/games/Tool-1.2-x86_64.AppImage"));
        assert!(!class_is(&class("game"), "/games/Game2.x86_64"));
    }

    #[test]
    fn a_process_environment_names_its_steam_game_and_appimage() {
        let me = Proc::new(std::process::id());
        assert!(me.exe.is_some());
        assert_eq!(steam_label(371970), format!("{}steam:371970", super::super::PREFIX));
    }

    #[test]
    fn gnomes_hidden_window_counts_as_no_x_window() {
        let clients = [0x1800008, 0x1a00003];
        assert!(no_x_window(0x400003, &clients, true));
        assert!(no_x_window(0x400003, &[], true));
        assert!(!no_x_window(0x1800008, &clients, true));
        // Elsewhere only a plain none says so.
        assert!(!no_x_window(0x400003, &clients, false));
        assert!(no_x_window(0, &clients, false));
    }

    #[test]
    fn a_native_game_is_not_in_front_while_vector_is() {
        assert!(native_front(false, false, None, true));
        assert!(!native_front(false, true, None, true));
        assert!(!native_front(false, false, None, false));
        assert!(native_front(false, false, Some(true), false));
        assert!(!native_front(false, false, Some(false), true));
        assert!(!native_front(false, true, Some(true), true));
        // The overlay holding the keys for the game.
        assert!(native_front(true, false, None, false));
    }

    fn put(dir: &Path, name: &str, body: &[u8], mode: u32) -> std::path::PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, body).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        path
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("vector-programs-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::canonicalize(dir).unwrap()
    }

    /// Starts `cmd`: another test forking can hold a just-written program open for a moment.
    fn start(cmd: &mut Command) -> std::process::Child {
        loop {
            match cmd.spawn() {
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => std::thread::sleep(Duration::from_millis(5)),
                other => return other.unwrap(),
            }
        }
    }

    fn launched(path: &Path) -> futures::channel::oneshot::Receiver<()> {
        loop {
            match super::super::launch(path) {
                Err(Refused::Failed) => std::thread::sleep(Duration::from_millis(5)),
                other => return other.unwrap(),
            }
        }
    }

    /// Waits for `seen`, as a program takes a moment to become itself after it starts.
    fn soon(seen: impl Fn() -> bool) -> bool {
        (0..100).any(|_| seen() || {
            std::thread::sleep(Duration::from_millis(20));
            false
        })
    }

    #[test]
    fn a_file_is_told_by_what_is_in_it_not_its_name() {
        let dir = scratch("kinds");
        let elf = b"\x7fELF\x02\x01\x01\x00\x00\x00\x00rest";
        let image = b"\x7fELF\x02\x01\x01\x00AI\x02rest";
        assert_eq!(check(&put(&dir, "game", elf, 0o755)), Ok(Kind::Binary));
        assert_eq!(check(&put(&dir, "Game.AppImage", image, 0o755)), Ok(Kind::AppImage));
        assert_eq!(check(&put(&dir, "no-suffix", image, 0o755)), Ok(Kind::AppImage));
        assert_eq!(check(&put(&dir, "start", b"#!/bin/sh\n", 0o755)), Ok(Kind::Script));
        assert_eq!(check(&put(&dir, "game.exe", b"MZ\x90", 0o644)), Ok(Kind::Windows));
        assert_eq!(check(&put(&dir, "Locked.AppImage", image, 0o644)), Err(Refused::NotExecutable));
        assert_eq!(check(&put(&dir, "locked", elf, 0o644)), Err(Refused::NotExecutable));
        assert_eq!(check(&put(&dir, "photo.png", b"\x89PNG", 0o755)), Err(Refused::NotProgram));
        assert_eq!(check(&put(&dir, "notes", b"hello", 0o755)), Err(Refused::NotProgram));
        assert_eq!(check(&dir), Err(Refused::NotProgram));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_started_binary_and_script_are_known_by_their_processes() {
        let dir = scratch("running");
        let binary = dir.join("game");
        std::fs::copy("/bin/sleep", &binary).unwrap();
        let mut child = start(command(&binary).unwrap().arg("30"));
        let t = Target::of(&binary.to_string_lossy());
        assert!(soon(|| Proc::new(child.id()).is(&t)));
        child.kill().unwrap();
        child.wait().unwrap();

        // A script that waits on the game: found by the interpreter above it, marked or not.
        let script = put(&dir, "start", b"#!/usr/bin/env sh\nsleep 30 &\nwait\n", 0o755);
        let t = Target::of(&script.to_string_lossy());
        let kid = |of: u32| std::fs::read_to_string(format!("/proc/{of}/task/{of}/children")).ok().and_then(|c| c.split_whitespace().next()?.parse().ok());
        for marked in [true, false] {
            let mut cmd = if marked { command(&script).unwrap() } else { Command::new(&script) };
            let mut child = start(&mut cmd);
            assert!(soon(|| kid(child.id()).is_some_and(|k| Proc::new(k).is(&t))), "marked: {marked}");
            let game: u32 = kid(child.id()).unwrap();
            child.kill().unwrap();
            child.wait().unwrap();
            let _ = Command::new("kill").arg(game.to_string()).status();
        }
        assert!(!Proc::new(std::process::id()).is(&t));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_wine_process_is_matched_by_its_windows_path() {
        let real = "/home/a/Games/Snek/Snek.exe";
        let runs = |arg: &str| wine_runs(arg, Some("/home/a/Games/Snek"), real);
        assert!(runs(r"Z:\home\a\Games\Snek\Snek.exe"));
        assert!(runs(r"C:\Program Files\Snek\snek.exe"));
        assert!(runs(real));
        assert!(runs("Snek.exe"));
        assert!(runs("./Snek.exe"));
        assert!(!runs(r"Z:\home\b\Games\Snek\Snek.exe"));
        assert!(!runs(r"C:\Other\Snek.exe"));
        assert!(!runs(r"C:\windows\system32\winedevice.exe"));
        assert!(!wine_runs("Snek.exe", Some("/home/a/Other"), real));
    }

    #[test]
    fn an_appimage_is_named_without_its_version_and_architecture() {
        for (file, name) in [
            ("Cool-Game-1.4.2-x86_64.AppImage", "Cool-Game"),
            ("SuperTuxKart-1.4-linux-x86_64.AppImage", "SuperTuxKart"),
            ("osu.AppImage", "osu"),
            ("Half-Life-2.AppImage", "Half-Life-2"),
            ("App_v3_amd64.appimage", "App"),
            ("game.x86_64", "game"),
            ("start.sh", "start"),
            ("org.foo.Game", "org.foo.Game"),
            ("supertux2", "supertux2"),
        ] {
            assert_eq!(name_of(Path::new(file)), name, "{file}");
        }
    }

    #[test]
    fn a_program_started_from_an_appimage_gets_none_of_its_environment() {
        let mut cmd = Command::new("true");
        let vars = [("APPDIR", "/tmp/.mount_V"), ("LD_LIBRARY_PATH", "/tmp/.mount_V/usr/lib"), ("PATH", "/tmp/.mount_V/usr/bin:/usr/bin"), ("HOME", "/home/a")];
        unbundle(&mut cmd, vars.iter().map(|(k, v)| (k.to_string(), v.to_string())), "/tmp/.mount_V");
        let set: HashMap<_, _> = cmd.get_envs().map(|(k, v)| (k.to_str().unwrap(), v.and_then(|v| v.to_str()))).collect();
        assert_eq!(set.get("APPDIR"), Some(&None));
        assert_eq!(set.get("LD_LIBRARY_PATH"), Some(&None));
        assert_eq!(set.get("PATH"), Some(&Some("/usr/bin")));
        assert!(!set.contains_key("HOME"));
    }

    #[test]
    fn paths_with_spaces_and_other_alphabets_start_and_are_followed() {
        let dir = scratch("spaces").join("Mes Jeux — ゲーム");
        std::fs::create_dir_all(&dir).unwrap();
        let game = dir.join("Schlängeln Spiel");
        std::fs::copy("/bin/sleep", &game).unwrap();
        let mut child = start(command(&game).unwrap().arg("30"));
        let t = Target::of(&game.to_string_lossy());
        assert!(soon(|| Proc::new(child.id()).is(&t)));
        child.kill().unwrap();
        child.wait().unwrap();
        // Picked through a link, followed by the file it names.
        let link = dir.join("lien");
        std::os::unix::fs::symlink(&game, &link).unwrap();
        let mut child = start(command(&link).unwrap().arg("30"));
        let t = Target::of(&link.to_string_lossy());
        assert!(soon(|| Proc::new(child.id()).is(&t)));
        child.kill().unwrap();
        child.wait().unwrap();
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_program_that_dies_at_once_is_told_of_and_a_missing_one_refused() {
        let dir = scratch("dies");
        let crash = put(&dir, "crash", b"#!/bin/sh\nkill -SEGV $$\n", 0o755);
        assert!(futures::executor::block_on(launched(&crash)).is_ok());
        let fine = put(&dir, "fine", b"#!/bin/sh\nexit 0\n", 0o755);
        assert!(futures::executor::block_on(launched(&fine)).is_err());
        std::fs::remove_file(&fine).unwrap();
        assert_eq!(super::super::launch(&fine).err(), Some(Refused::Missing));
        std::fs::remove_dir_all(dir).unwrap();
    }
}

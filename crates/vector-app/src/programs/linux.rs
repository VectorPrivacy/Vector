//! Programs on Linux, and the Steam game running. Game windows come from the X server's client
//! list (XWayland's, under Wayland); a game on Wayland itself has none and is found by its process
//! (`wayland_linux`). Nothing is opened or hooked: only window properties, the executable's name,
//! its environment and the libraries it mapped are read. The overlay itself is drawn by the
//! programs' helper over the game; this side finds it and says where it is.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::App;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, MapState, Window};
use x11rb::rust_connection::RustConnection;

use super::{Trouble, wayland_linux as wayland};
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

/// What a process says about itself: its executable, and the Steam game or AppImage it runs as.
#[derive(Clone, Default)]
struct Proc {
    exe: Option<String>,
    appimage: Option<String>,
    steam: Option<u32>,
}

fn proc_of(pid: u32) -> Proc {
    let exe = std::fs::read_link(format!("/proc/{pid}/exe")).ok().map(|p| p.to_string_lossy().into_owned());
    let env = std::fs::read(format!("/proc/{pid}/environ")).unwrap_or_default();
    let mut out = Proc { exe, ..Default::default() };
    for kv in env.split(|&b| b == 0) {
        let kv = String::from_utf8_lossy(kv);
        if let Some(v) = kv.strip_prefix("SteamAppId=").or_else(|| kv.strip_prefix("SteamGameId=")) {
            out.steam = out.steam.or_else(|| v.parse().ok().filter(|&a| a != 0));
        } else if let Some(v) = kv.strip_prefix("APPIMAGE=") { // i18n-exempt: environment name
            out.appimage = Some(v.to_string());
        }
    }
    out
}

fn steam_label(app: u32) -> String {
    format!("{}steam:{app}", super::PREFIX)
}

fn is_program(proc: &Proc, p: &super::Program) -> bool {
    proc.exe.as_deref() == Some(p.path.as_str()) || proc.appimage.as_deref() == Some(p.path.as_str())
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
fn natives(x: &X, programs: &[super::Program], steam: Option<u32>, active: Window, clients: &[Window], found: &[Found], kept: &mut Natives) -> Vec<Found> {
    let mut want: Vec<(String, String, Option<&super::Program>, Option<u32>)> = Vec::new();
    if let Some(app) = steam {
        let name = crate::steam::name_of(app).unwrap_or_else(|| format!("Steam {app}")); // i18n-exempt: fallback name
        want.push((steam_label(app), name, None, Some(app)));
    }
    want.extend(programs.iter().map(|p| (p.label(), p.name.clone(), Some(p), None)));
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
            // The executable alone settles most, without reading the environment.
            (Some(p), _) => std::fs::read_link(format!("/proc/{pid}/exe")).is_ok_and(|e| e.as_os_str() == p.path.as_str()) || (p.path.ends_with(".AppImage") && is_program(&proc_of(pid), p)),
            (None, app) => proc_of(pid).steam == app,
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

fn scan(x: &X, programs: &[super::Program], steam: Option<u32>, procs: &mut HashMap<u32, Proc>, kept: &mut Natives) -> Seen {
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
        let proc = procs.entry(pid).or_insert_with(|| proc_of(pid)).clone();
        let tagged = x.cardinal(w, x.atoms.steam_game);
        if let Some(app) = steam.filter(|&a| tagged == Some(a) || proc.steam == Some(a)) {
            let label = steam_label(app);
            if !found.iter().any(|f| f.label == label) {
                let name = crate::steam::name_of(app).unwrap_or_else(|| format!("Steam {app}")); // i18n-exempt: fallback name
                found.push(Found { label, name, pid, xid: w, frame, steam: Some(app), under: 0, front: w == active });
            }
            continue;
        }
        let Some(p) = programs.iter().find(|p| is_program(&proc, p)) else { continue };
        if !found.iter().any(|f| f.label == p.label()) {
            found.push(Found { label: p.label(), name: p.name.clone(), pid, xid: w, frame, steam: None, under: 0, front: w == active });
        }
    }
    procs.retain(|pid, _| alive.contains(pid));
    for f in &mut found {
        f.under = x.over(&stacking, f);
    }
    if wayland::session() {
        let native = natives(x, programs, steam, active, &stacking, &found, kept);
        found.extend(native);
    }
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
        let mut procs: HashMap<u32, Proc> = HashMap::new();
        let mut kept = Natives::default();
        loop {
            let programs = super::list();
            let steam = crate::steam::running();
            let seen = if programs.is_empty() && steam.is_none() { Seen::default() } else { scan(&x, &programs, steam, &mut procs, &mut kept) };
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
    RESEND.store(true, Ordering::Relaxed);
    rescan();
}

static RESEND: AtomicBool = AtomicBool::new(false);

pub fn running() -> Vec<String> {
    SEEN.with(|s| s.borrow().found.iter().map(|f| f.label.clone()).collect())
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
    let front = SEEN.with(|s| LIVE.with(|l| s.borrow().found.iter().any(|f| f.front && l.borrow().contains(&f.label))));
    crate::overlay::front::set(crate::overlay::front::PROGRAMS, front);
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

    #[test]
    fn a_process_environment_names_its_steam_game_and_appimage() {
        let me = proc_of(std::process::id());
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
}

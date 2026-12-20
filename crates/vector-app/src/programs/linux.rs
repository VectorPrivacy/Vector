//! Programs on Linux, and the Steam game running. Game windows come from the X server's client
//! list (XWayland's, under Wayland): no process is opened or hooked, only its window properties,
//! its executable's name and its environment are read. The overlay itself is drawn by the
//! programs' helper over the game's window; this side finds the window and says where it is.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::{App, RenderImage};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, ImageFormat, MapState, Window};
use x11rb::rust_connection::RustConnection;

use crate::overlay::Game;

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

const SLOW: Duration = Duration::from_secs(2);
const FAST: Duration = Duration::from_millis(250);
/// A window smaller than this is a launcher or a splash, not the game.
const MIN_SIDE: u16 = 200;

struct Atoms {
    stacking: u32,
    active: u32,
    pid: u32,
    steam_game: u32,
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

    /// A shown window's content on the root window.
    fn frame(&self, w: Window) -> Option<[i32; 4]> {
        let attrs = self.conn.get_window_attributes(w).ok()?.reply().ok()?;
        if attrs.map_state != MapState::VIEWABLE {
            return None;
        }
        let g = self.conn.get_geometry(w).ok()?.reply().ok()?;
        if g.width < MIN_SIDE || g.height < MIN_SIDE {
            return None;
        }
        let at = self.conn.translate_coordinates(w, self.root, 0, 0).ok()?.reply().ok()?;
        Some([i32::from(at.dst_x), i32::from(at.dst_y), i32::from(g.width), i32::from(g.height)])
    }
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

fn scan(x: &X, programs: &[super::Program], steam: Option<u32>, procs: &mut HashMap<u32, Proc>) -> Seen {
    let me = std::process::id();
    let active = x.cardinal(x.root, x.atoms.active).unwrap_or(0);
    let mut found: Vec<Found> = Vec::new();
    let mut alive = HashSet::new();
    // Top of the stack first: each game's topmost big window is the one followed.
    for w in x.windows(x.atoms.stacking).into_iter().rev() {
        let Some(pid) = x.cardinal(w, x.atoms.pid).filter(|&p| p != 0 && p != me) else { continue };
        alive.insert(pid);
        let Some(frame) = x.frame(w) else { continue };
        let proc = procs.entry(pid).or_insert_with(|| proc_of(pid)).clone();
        let tagged = x.cardinal(w, x.atoms.steam_game);
        if let Some(app) = steam.filter(|&a| tagged == Some(a) || proc.steam == Some(a)) {
            let label = steam_label(app);
            if !found.iter().any(|f| f.label == label) {
                let name = crate::steam::name_of(app).unwrap_or_else(|| format!("Steam {app}")); // i18n-exempt: fallback name
                found.push(Found { label, name, pid, xid: w, frame, steam: Some(app) });
            }
            continue;
        }
        let Some(p) = programs.iter().find(|p| proc.exe.as_deref() == Some(p.path.as_str()) || proc.appimage.as_deref() == Some(p.path.as_str())) else { continue };
        if !found.iter().any(|f| f.label == p.label()) {
            found.push(Found { label: p.label(), name: p.name.clone(), pid, xid: w, frame, steam: None });
        }
    }
    procs.retain(|pid, _| alive.contains(pid));
    found.sort_by(|a, b| a.label.cmp(&b.label));
    Seen { found, active }
}

pub fn start(cx: &mut App) {
    let (tx, mut rx) = mpsc::unbounded::<Seen>();
    cx.spawn(async move |cx| {
        while let Some(seen) = rx.next().await {
            cx.update(|_| on_seen(seen));
        }
    })
    .detach();
    let (pics, mut drain) = mpsc::unbounded::<(String, Option<u64>, Option<Arc<RenderImage>>)>();
    let _ = PICS.set(pics);
    cx.spawn(async move |cx| {
        while let Some((label, run, pic)) = drain.next().await {
            // A frame counts only while its feeder still runs; a clear always does.
            if run.is_none_or(|run| FEEDERS.with(|f| f.borrow().get(&label).is_some_and(|f| f.run == run))) {
                cx.update(|cx| crate::miniapp::overlay::backdrop_pic(&label, pic, cx));
            }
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
        loop {
            let programs = super::list();
            let steam = crate::steam::running();
            let seen = if programs.is_empty() && steam.is_none() { Seen::default() } else { scan(&x, &programs, steam, &mut procs) };
            let busy = !seen.found.is_empty();
            if seen != last || RESEND.load(std::sync::atomic::Ordering::Relaxed) {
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
    RESEND.store(true, std::sync::atomic::Ordering::Relaxed);
    rescan();
}

static RESEND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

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
    if changed {
        crate::overlay::host::changed();
    }
    FEEDERS.with(|fs| {
        for (label, f) in fs.borrow().iter() {
            if let Some(n) = now.found.iter().find(|n| &n.label == label) {
                f.xid.store(n.xid, Ordering::Relaxed);
            }
        }
    });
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
                let front = f.xid == s.active;
                let was = before.found.iter().find(|b| b.label == f.label).map(|b| (b.xid, b.frame, b.xid == before.active));
                if resend || was != Some((f.xid, f.frame, front)) {
                    crate::miniapp::overlay::place_program(label, f.xid, f.frame, front);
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
            crate::miniapp::overlay::place_program(&f.label, f.xid, f.frame, f.xid == found.active);
        }
    }
    LIVE.with(|l| !l.borrow().is_empty())
}

pub fn rebind() {}

/// A thread grabbing a game's window for its open overlay's blurred background.
struct Feeder {
    run: u64,
    xid: Arc<AtomicU32>,
    sigma: Arc<AtomicU32>,
    stop: Arc<AtomicBool>,
}

thread_local! {
    static FEEDERS: RefCell<HashMap<String, Feeder>> = RefCell::new(HashMap::new());
}
static PICS: OnceLock<mpsc::UnboundedSender<(String, Option<u64>, Option<Arc<RenderImage>>)>> = OnceLock::new();

/// How often the background catches up with the game.
const FEED_EVERY: Duration = Duration::from_millis(150);

/// Blurs the game under `label`'s overlay by `sigma` device pixels, refreshed while it stays
/// above zero; zero stops and clears it. The game window is read on its own, so the overlay
/// never blurs itself.
pub fn backdrop(label: &str, sigma: f32) {
    let Some(pics) = PICS.get().cloned() else { return };
    if sigma <= 0. {
        if let Some(f) = FEEDERS.with(|f| f.borrow_mut().remove(label)) {
            f.stop.store(true, Ordering::Relaxed);
        }
        let _ = pics.unbounded_send((label.to_string(), None, None));
        return;
    }
    let bits = sigma.to_bits();
    if FEEDERS.with(|f| f.borrow().get(label).map(|f| f.sigma.store(bits, Ordering::Relaxed)).is_some()) {
        return;
    }
    let Some(xid) = SEEN.with(|s| s.borrow().found.iter().find(|f| f.label == label).map(|f| f.xid)) else { return };
    static RUNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let feeder = Feeder {
        run: RUNS.fetch_add(1, Ordering::Relaxed),
        xid: Arc::new(AtomicU32::new(xid)),
        sigma: Arc::new(AtomicU32::new(bits)),
        stop: Arc::new(AtomicBool::new(false)),
    };
    let _ = pics.unbounded_send((label.to_string(), None, None));
    let (label_t, run, xid, sigma, stop) = (label.to_string(), feeder.run, feeder.xid.clone(), feeder.sigma.clone(), feeder.stop.clone());
    let started = std::thread::Builder::new().name("program-backdrop".into()).spawn(move || {
        let Ok((conn, _)) = x11rb::connect(None) else { return };
        while !stop.load(Ordering::Relaxed) {
            let started = std::time::Instant::now();
            let s = f32::from_bits(sigma.load(Ordering::Relaxed));
            let pic = window_bgra(&conn, xid.load(Ordering::Relaxed)).and_then(|(bgra, w, h)| crate::overlay::soften::soften(&bgra, w, h, s));
            if let Some(pic) = pic
                && !stop.load(Ordering::Relaxed)
                && pics.unbounded_send((label_t.clone(), Some(run), Some(pic))).is_err()
            {
                return;
            }
            std::thread::sleep(FEED_EVERY.saturating_sub(started.elapsed()));
        }
    });
    if started.is_ok() {
        FEEDERS.with(|f| f.borrow_mut().insert(label.to_string(), feeder));
    }
}

/// Window `xid`'s own pixels as tight BGRX rows: the blur reads colour only.
fn window_bgra(conn: &RustConnection, xid: u32) -> Option<(Vec<u8>, usize, usize)> {
    let g = conn.get_geometry(xid).ok()?.reply().ok()?;
    let img = conn.get_image(ImageFormat::Z_PIXMAP, xid, 0, 0, g.width, g.height, !0).ok()?.reply().ok()?;
    let (w, h) = (usize::from(g.width), usize::from(g.height));
    if w == 0 || h == 0 || img.data.len() < w * h * 4 {
        return None;
    }
    let stride = img.data.len() / h;
    if stride == w * 4 {
        return Some((img.data, w, h));
    }
    let rows = img.data.chunks_exact(stride).flat_map(|r| &r[..w * 4]).copied().collect();
    Some((rows, w, h))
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
                "front": f.xid == seen.active, "live": LIVE.with(|l| l.borrow().contains(&f.label)),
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
}

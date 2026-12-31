//! Programs on macOS, and the Steam game running. Game windows come from the window server's list:
//! no process is opened, read or hooked, so anti-cheat sees nothing. The overlay is a
//! non-activating panel of Vector's own on every Space (fullscreen games included), framed to the
//! game's window, shown only while the game is in front and click-through while shut. Its
//! shortcuts are Carbon hotkeys, held only while the game is in front.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::StreamExt;
use futures::channel::mpsc;
use gpui::{App, AppContext, Bounds, Window, WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind, WindowOptions, point, px, size};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};

use super::capture_mac;
use crate::capture::replay::{Replay, Spec};
use crate::overlay::{Game, Host, Key, Overlay};

/// A window's frame as the window server gives it: points, top-left origin on the main display.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// A game's window, as the scan last found it.
#[derive(Clone, Debug, PartialEq)]
struct Found {
    label: String,
    name: String,
    pid: u32,
    /// The window server's number for its window.
    window: u32,
    frame: Frame,
    /// The Steam game this is: its presence comes from Steam, not from here.
    steam: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Seen {
    found: Vec<Found>,
    /// The process owning the frontmost ordinary window.
    front: u32,
}

struct Live {
    pid: u32,
    overlay: WindowHandle<Overlay>,
    /// Its `NSWindow`.
    panel: usize,
    frame: Cell<Option<Frame>>,
    shown: Cell<bool>,
    open: Cell<bool>,
    /// Closing because the player went elsewhere: the game isn't brought back to the front.
    leaving: Cell<bool>,
}

type Job = Box<dyn FnOnce(&mut App)>;

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::new(Seen::default());
    static LIVE: RefCell<HashMap<String, Live>> = RefCell::new(HashMap::new());
    static JOBS: RefCell<Option<mpsc::UnboundedSender<Job>>> = const { RefCell::new(None) };
    /// The overlay holding the hotkeys now, whether only the summon key is held, and their refs.
    static HOTKEYS: RefCell<Option<(String, bool, Vec<*mut c_void>)>> = const { RefCell::new(None) };
    static TYPING: Cell<bool> = const { Cell::new(false) };
    static HANDLER: Cell<bool> = const { Cell::new(false) };
    /// Each program held in instant replay: its ring, and the window being captured into it.
    static REPLAYS: RefCell<HashMap<String, (Arc<Replay>, Option<(u32, capture_mac::Held)>)>> = RefCell::new(HashMap::new());
}

static WATCHER: Mutex<Option<std::thread::Thread>> = Mutex::new(None);

/// While nothing runs, a look every few seconds; while a game does, often enough to follow it.
const SLOW: Duration = Duration::from_secs(2);
const FAST: Duration = Duration::from_millis(250);
/// A window smaller than this is a launcher or a splash, not the game.
const MIN_SIDE: f64 = 200.;

type SendJob = Box<dyn FnOnce(&mut App) + Send>;

/// Jobs from other threads (capture queues, timers).
static UI_JOBS: Mutex<Option<futures::channel::mpsc::UnboundedSender<SendJob>>> = Mutex::new(None);

/// Runs `job` on the UI thread, from any thread.
pub(super) fn on_ui_from_any(job: impl FnOnce(&mut App) + Send + 'static) {
    if let Some(tx) = UI_JOBS.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = tx.unbounded_send(Box::new(job));
    }
}

fn on_ui(job: impl FnOnce(&mut App) + 'static) {
    JOBS.with(|j| {
        if let Some(tx) = j.borrow().as_ref() {
            let _ = tx.unbounded_send(Box::new(job));
        }
    });
}

pub fn start(cx: &mut App) {
    let (jobs, mut job_rx) = mpsc::unbounded::<Job>();
    JOBS.with(|j| *j.borrow_mut() = Some(jobs));
    cx.spawn(async move |cx| {
        while let Some(job) = job_rx.next().await {
            cx.update(job);
        }
    })
    .detach();
    let (any, mut any_rx) = mpsc::unbounded::<SendJob>();
    *UI_JOBS.lock().unwrap_or_else(|e| e.into_inner()) = Some(any);
    cx.spawn(async move |cx| {
        while let Some(job) = any_rx.next().await {
            cx.update(job);
        }
    })
    .detach();
    let (tx, mut rx) = mpsc::unbounded::<Seen>();
    cx.spawn(async move |cx| {
        while let Some(seen) = rx.next().await {
            cx.update(|cx| on_seen(seen, cx));
        }
    })
    .detach();
    let thread = std::thread::Builder::new().name("vector-programs".into()).spawn(move || {
        let mut last = Seen::default();
        let mut paths: HashMap<u32, Option<String>> = HashMap::new();
        let keys = Keys::new();
        loop {
            let programs = super::list();
            let steam = crate::steam::running().zip(crate::steam::running_pid());
            let seen = if programs.is_empty() && steam.is_none() {
                Seen::default()
            } else {
                objc2::rc::autoreleasepool(|_| scan(&keys, &programs, steam, &mut paths))
            };
            let busy = !seen.found.is_empty();
            if seen != last {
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

pub fn running() -> Vec<String> {
    SEEN.with(|s| s.borrow().found.iter().map(|f| f.label.clone()).collect())
}

/// Each overlay's state, for devctl: shown, open, and the frame it was last given.
pub fn state() -> serde_json::Value {
    let front = SEEN.with(|s| s.borrow().front);
    let hotkeys = HOTKEYS.with(|h| h.borrow().as_ref().map(|(l, s, r)| (l.clone(), *s, r.len())));
    let live: Vec<serde_json::Value> = LIVE.with(|l| {
        l.borrow()
            .iter()
            .map(|(label, l)| {
                let f = l.frame.get();
                serde_json::json!({ "label": label, "pid": l.pid, "shown": l.shown.get(), "open": l.open.get(), "frame": f.map(|f| [f.x, f.y, f.w, f.h]) })
            })
            .collect()
    });
    serde_json::json!({ "front_pid": front, "hotkeys": hotkeys, "live": live })
}

/// The Steam games running: overlay games of their own, as no Mini App window stands for them.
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

fn steam_label(app: u32) -> String {
    format!("{}steam:{app}", super::PREFIX)
}

/// The window server's names for the fields read here.
struct Keys {
    pid: Retained<NSString>,
    number: Retained<NSString>,
    layer: Retained<NSString>,
    bounds: Retained<NSString>,
    x: Retained<NSString>,
    y: Retained<NSString>,
    w: Retained<NSString>,
    h: Retained<NSString>,
}

impl Keys {
    fn new() -> Self {
        let s = NSString::from_str;
        Keys {
            pid: s("kCGWindowOwnerPID"),        // i18n-exempt: window server key
            number: s("kCGWindowNumber"),       // i18n-exempt: window server key
            layer: s("kCGWindowLayer"),         // i18n-exempt: window server key
            bounds: s("kCGWindowBounds"),       // i18n-exempt: window server key
            x: s("X"),                          // i18n-exempt: window server key
            y: s("Y"),                          // i18n-exempt: window server key
            w: s("Width"),                      // i18n-exempt: window server key
            h: s("Height"),                     // i18n-exempt: window server key
        }
    }
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> *mut AnyObject;
}

const ON_SCREEN_ONLY: u32 = 1 << 0;
const EXCLUDE_DESKTOP: u32 = 1 << 4;

/// Ordinary on-screen windows, front to back: owner, number and frame. Titles and pixels are
/// never read.
fn windows(keys: &Keys) -> Vec<(u32, u32, Frame)> {
    let mut out = Vec::new();
    // SAFETY: the window server's list is a CFArray of CFDictionaries, toll-free bridged to
    // NSArray/NSDictionary; it is released at the end, and nothing read outlives it.
    unsafe {
        let list = CGWindowListCopyWindowInfo(ON_SCREEN_ONLY | EXCLUDE_DESKTOP, 0);
        if list.is_null() {
            return out;
        }
        let count: usize = msg_send![list, count];
        let num = |d: *mut AnyObject, k: &NSString| -> Option<f64> {
            let v: *mut AnyObject = msg_send![d, objectForKey: k];
            (!v.is_null()).then(|| msg_send![v, doubleValue])
        };
        for i in 0..count {
            let d: *mut AnyObject = msg_send![list, objectAtIndex: i];
            if num(d, &keys.layer) != Some(0.) {
                continue;
            }
            let (Some(pid), Some(number)) = (num(d, &keys.pid), num(d, &keys.number)) else { continue };
            let b: *mut AnyObject = msg_send![d, objectForKey: &*keys.bounds];
            if b.is_null() {
                continue;
            }
            let (Some(x), Some(y), Some(w), Some(h)) = (num(b, &keys.x), num(b, &keys.y), num(b, &keys.w), num(b, &keys.h)) else { continue };
            out.push((pid as u32, number as u32, Frame { x, y, w, h }));
        }
        let _: () = msg_send![list, release];
    }
    out
}

/// A process's executable path: a name lookup, no handle to the process.
fn image_path(pid: u32) -> Option<String> {
    let mut buf = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    // SAFETY: the buffer is the size passed.
    let n = unsafe { libc::proc_pidpath(pid as i32, buf.as_mut_ptr().cast(), buf.len() as u32) };
    (n > 0).then(|| String::from_utf8_lossy(&buf[..n as usize]).into_owned())
}

fn scan(keys: &Keys, programs: &[super::Program], steam: Option<(u32, u32)>, paths: &mut HashMap<u32, Option<String>>) -> Seen {
    let all = windows(keys);
    let me = std::process::id();
    let front = all.first().map_or(0, |(pid, _, _)| *pid);
    let big = |f: &Frame| f.w >= MIN_SIDE && f.h >= MIN_SIDE;
    // Each process's largest window: its game window.
    let mut largest: HashMap<u32, (u32, Frame)> = HashMap::new();
    for (pid, id, f) in &all {
        if *pid == me || !big(f) {
            continue;
        }
        largest.entry(*pid).and_modify(|l| {
            if f.w * f.h > l.1.w * l.1.h {
                *l = (*id, *f);
            }
        }).or_insert((*id, *f));
    }
    paths.retain(|pid, _| largest.contains_key(pid));
    let mut found = Vec::new();
    if let Some((app, pid)) = steam
        && let Some(&(window, frame)) = largest.get(&pid)
    {
        let name = crate::steam::name_of(app).unwrap_or_else(|| format!("Steam {app}")); // i18n-exempt: fallback name
        found.push(Found { label: steam_label(app), name, pid, window, frame, steam: Some(app) });
    }
    if !programs.is_empty() {
        for (pid, &(window, frame)) in &largest {
            if found.iter().any(|f| f.pid == *pid) {
                continue;
            }
            let Some(path) = paths.entry(*pid).or_insert_with(|| image_path(*pid)).clone() else { continue };
            let Some(p) = matching(programs, &path) else { continue };
            if !found.iter().any(|f| f.label == p.label()) {
                found.push(Found { label: p.label(), name: p.name.clone(), pid: *pid, window, frame, steam: None });
            }
        }
    }
    found.sort_by(|a, b| a.label.cmp(&b.label));
    Seen { found, front }
}

/// The picked program an executable belongs to: its bundle holds it, or it is the file picked.
fn matching<'a>(programs: &'a [super::Program], path: &str) -> Option<&'a super::Program> {
    let lower = path.to_lowercase();
    programs.iter().find(|p| {
        let p = p.path.to_lowercase();
        let p = p.trim_end_matches('/');
        lower == p || lower.starts_with(&format!("{p}/"))
    })
}

/// The scan's answer, on the UI thread: games starting and ending are games opening and closing.
fn on_seen(now: Seen, cx: &mut App) {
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
            // A new process for the same game (a launcher handing over): the overlay moves to it.
            Some(b) if b.pid != f.pid => {
                close(&f.label, cx);
                changed = true;
            }
            Some(_) => {}
        }
    }
    if changed {
        crate::overlay::host::changed();
    }
    refresh(cx);
    follow_replays();
}

/// Puts an overlay over each running program in `games` and takes it off the rest.
pub fn sync(games: &[Game], cx: &mut App) -> bool {
    let found = SEEN.with(|s| s.borrow().found.clone());
    let live: Vec<String> = LIVE.with(|l| l.borrow().keys().cloned().collect());
    for label in &live {
        if !games.iter().any(|g| &g.label == label) || !found.iter().any(|f| &f.label == label) {
            close(label, cx);
        }
    }
    for g in games.iter().filter(|g| super::is_program(&g.label)) {
        let Some(f) = found.iter().find(|f| f.label == g.label) else { continue };
        let open = LIVE.with(|l| l.borrow().get(&g.label).map(|l| l.overlay));
        match open {
            Some(o) => {
                let _ = o.update(cx, |o, _, cx| {
                    if o.game != *g {
                        o.game = g.clone();
                        cx.notify();
                    }
                });
            }
            None => open_over(f, g.clone(), cx),
        }
    }
    refresh(cx);
    LIVE.with(|l| !l.borrow().is_empty())
}

fn ns_window(window: &Window) -> Option<usize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let RawWindowHandle::AppKit(h) = HasWindowHandle::window_handle(window).ok()?.as_raw() else { return None };
    let view = h.ns_view.as_ptr() as *mut AnyObject;
    // SAFETY: GPUI's own content view, asked for its window.
    let w: *mut AnyObject = unsafe { msg_send![view, window] };
    (!w.is_null()).then_some(w as usize)
}

fn open_over(f: &Found, game: Game, cx: &mut App) {
    let c = content(f.frame, &screens().1);
    let options = WindowOptions {
        kind: WindowKind::PopUp,
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(c.x as f32), px(c.y as f32)), size(px(c.w as f32), px(c.h as f32))))),
        titlebar: None,
        focus: false,
        show: false,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    let label = f.label.clone();
    let overlay = match cx.open_window(options, |_, cx| cx.new(|cx| Overlay::new(game, cx))) {
        Ok(h) => h,
        Err(e) => {
            log::warn!("program overlay window failed: {e:#}");
            return;
        }
    };
    let Ok(Some(panel)) = overlay.update(cx, |o, window, _| {
        o.set_host(Rc::new(ProgramHost { label: label.clone() }));
        ns_window(window)
    }) else {
        return;
    };
    // SAFETY: our own panel, on the main thread.
    unsafe {
        let p = panel as *mut AnyObject;
        let _: () = msg_send![p, setIgnoresMouseEvents: Bool::YES];
        let _: () = msg_send![p, setHasShadow: Bool::NO];
        let _: () = msg_send![p, setHidesOnDeactivate: Bool::NO];
    }
    let replay = crate::overlay::saved().borrow().replay.clone();
    crate::capture::configure(&label, &replay);
    LIVE.with(|l| {
        l.borrow_mut().insert(
            label,
            Live { pid: f.pid, overlay, panel, frame: Cell::new(None), shown: Cell::new(false), open: Cell::new(false), leaving: Cell::new(false) },
        )
    });
    hotkey_handler();
}

/// Program `label`'s overlay panel: its `NSWindow`.
pub(super) fn overlay_panel(label: &str) -> Option<usize> {
    LIVE.with(|l| l.borrow().get(label).map(|l| l.panel))
}

fn close(label: &str, cx: &mut App) {
    super::backdrop_mac::stop(label);
    let Some(l) = LIVE.with(|l| l.borrow_mut().remove(label)) else { return };
    crate::overlay::front::program(LIVE.with(|l| l.borrow().iter().find(|(_, l)| l.shown.get()).map(|(k, _)| k.clone())));
    if HOTKEYS.with(|h| h.borrow().as_ref().is_some_and(|(w, _, _)| w == label)) {
        release_hotkeys();
    }
    let _ = l.overlay.update(cx, |_, window, _| window.remove_window());
    crate::capture::stop(label);
}

pub fn quit(label: &str) {
    let Some(pid) = SEEN.with(|s| s.borrow().found.iter().find(|f| f.label == label).map(|f| f.pid)) else { return };
    // SAFETY: a running app's handle, on the main thread. `terminate` is its own Quit, not a kill.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSRunningApplication), runningApplicationWithProcessIdentifier: pid as i32];
        if app.is_null() {
            return;
        }
        let asked: Bool = msg_send![app, terminate];
        if !asked.as_bool() {
            log::warn!("program not asked to close");
        }
    }
}

/// The main display's height and every screen's frame, top-left origin like the window server's.
fn screens() -> (f64, Vec<Frame>) {
    // SAFETY: AppKit on the main thread; the first screen is the one at the origin.
    unsafe {
        let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
        let n: usize = msg_send![screens, count];
        let rects: Vec<NSRect> = (0..n)
            .map(|i| {
                let s: *mut AnyObject = msg_send![screens, objectAtIndex: i];
                msg_send![s, frame]
            })
            .collect();
        let main = rects.first().map_or(0., |r| r.size.height);
        let frames = rects.iter().map(|r| Frame { x: r.origin.x, y: main - r.origin.y - r.size.height, w: r.size.width, h: r.size.height }).collect();
        (main, frames)
    }
}

/// A standard title bar's height on this macOS.
fn title_height() -> f64 {
    thread_local!(static H: Cell<Option<f64>> = const { Cell::new(None) });
    H.with(|h| {
        *h.get().get_or_insert_with(|| {
            let inner = NSRect::new(NSPoint::new(0., 0.), NSSize::new(100., 100.));
            const TITLED: usize = 1;
            // SAFETY: a class method doing arithmetic on the rect passed.
            let outer: NSRect = unsafe { msg_send![class!(NSWindow), frameRectForContentRect: inner, styleMask: TITLED] };
            (outer.size.height - inner.size.height).max(0.)
        })
    })
}

/// The part of a game's window it draws in. The window server gives neither the style nor the
/// content rect, so a window filling a screen (fullscreen, borderless) is taken whole and any other
/// loses a standard title bar.
fn content(f: Frame, screens: &[Frame]) -> Frame {
    let fills = screens.iter().any(|s| (s.x - f.x).abs() < 1. && (s.y - f.y).abs() < 1. && (s.w - f.w).abs() < 1. && (s.h - f.h).abs() < 1.);
    if fills {
        return f;
    }
    let t = title_height().min(f.h);
    Frame { y: f.y + t, h: f.h - t, ..f }
}

fn place(l: &Live, f: Frame) {
    if l.frame.get() == Some(f) {
        return;
    }
    l.frame.set(Some(f));
    let (main, screens) = screens();
    let c = content(f, &screens);
    let r = NSRect::new(NSPoint::new(c.x, main - c.y - c.h), NSSize::new(c.w, c.h));
    // SAFETY: our own panel, on the main thread.
    unsafe {
        let _: () = msg_send![l.panel as *mut AnyObject, setFrame: r, display: Bool::YES];
    }
}

/// Shows each overlay whose game is in front, hides the rest, and moves the hotkeys to the one
/// shown. An open overlay left for another app closes.
fn refresh(cx: &mut App) {
    let seen = SEEN.with(|s| s.borrow().clone());
    let mut front: Option<String> = None;
    let mut leaving: Vec<WindowHandle<Overlay>> = Vec::new();
    LIVE.with(|l| {
        for (label, l) in l.borrow().iter() {
            let f = seen.found.iter().find(|f| &f.label == label);
            let ahead = f.is_some_and(|f| seen.front == f.pid);
            if let Some(f) = f
                && ahead
            {
                front = Some(label.clone());
                place(l, f.frame);
            } else if l.open.get() {
                l.leaving.set(true);
                leaving.push(l.overlay);
            }
            if ahead != l.shown.get() {
                l.shown.set(ahead);
                // SAFETY: our own panel, on the main thread.
                unsafe {
                    let p = l.panel as *mut AnyObject;
                    if ahead {
                        let _: () = msg_send![p, orderFrontRegardless];
                    } else {
                        let _: () = msg_send![p, orderOut: std::ptr::null::<AnyObject>()];
                    }
                }
            }
        }
    });
    let panels: Vec<(String, usize)> = LIVE.with(|l| l.borrow().iter().map(|(k, l)| (k.clone(), l.panel)).collect());
    for (label, panel) in panels {
        super::backdrop_mac::follow(&label, panel);
    }
    for o in leaving {
        let _ = o.update(cx, |o, window, cx| o.set_open(false, window, cx));
    }
    crate::overlay::front::program(front.clone());
    let want = front.map(|label| (label, TYPING.with(|t| t.get())));
    let held = HOTKEYS.with(|h| h.borrow().as_ref().map(|(l, s, _)| (l.clone(), *s)));
    if held != want {
        release_hotkeys();
        if let Some((label, summon_only)) = want {
            hold_hotkeys(label, summon_only);
        }
    }
}

// Carbon's hotkeys: global, delivered to this app whichever app is in front, and needing no
// Accessibility or Input Monitoring permission.
#[repr(C)]
struct EventTypeSpec {
    class: u32,
    kind: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct EventHotKeyId {
    signature: u32,
    id: u32,
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetApplicationEventTarget() -> *mut c_void;
    fn InstallEventHandler(
        target: *mut c_void,
        handler: extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i32,
        count: u32,
        list: *const EventTypeSpec,
        data: *mut c_void,
        out: *mut *mut c_void,
    ) -> i32;
    fn RegisterEventHotKey(code: u32, mods: u32, id: EventHotKeyId, target: *mut c_void, options: u32, out: *mut *mut c_void) -> i32;
    fn UnregisterEventHotKey(hotkey: *mut c_void) -> i32;
    fn GetEventParameter(event: *mut c_void, name: u32, kind: u32, actual: *mut u32, size: usize, actual_size: *mut usize, out: *mut c_void) -> i32;
}

const fn four(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

const SIGNATURE: u32 = four(b"VCTR");
const KEY_IDS: [(Key, u32); 3] = [(Key::Summon, 1), (Key::Clip, 2), (Key::Shot, 3)];
const CMD_KEY: u32 = 1 << 8;
const SHIFT_KEY: u32 = 1 << 9;
const OPTION_KEY: u32 = 1 << 11;
const CONTROL_KEY: u32 = 1 << 12;

fn hotkey_handler() {
    if HANDLER.with(|h| h.replace(true)) {
        return;
    }
    let spec = EventTypeSpec { class: four(b"keyb"), kind: 5 };
    let mut out = std::ptr::null_mut();
    // SAFETY: a handler kept for the process's life, on the main thread's event target.
    let status = unsafe { InstallEventHandler(GetApplicationEventTarget(), on_hotkey, 1, &spec, std::ptr::null_mut(), &mut out) };
    if status != 0 {
        log::warn!("program overlay hotkeys unavailable: {status}");
    }
}

extern "C" fn on_hotkey(_next: *mut c_void, event: *mut c_void, _data: *mut c_void) -> i32 {
    let mut id = EventHotKeyId { signature: 0, id: 0 };
    // SAFETY: reads the hotkey id into a buffer of its size.
    let status = unsafe {
        GetEventParameter(event, four(b"----"), four(b"hkid"), std::ptr::null_mut(), std::mem::size_of::<EventHotKeyId>(), std::ptr::null_mut(), (&mut id as *mut EventHotKeyId).cast())
    };
    if status != 0 || id.signature != SIGNATURE {
        return -9874; // eventNotHandledErr
    }
    let Some((key, _)) = KEY_IDS.iter().find(|(_, i)| *i == id.id) else { return -9874 };
    let key = *key;
    let overlay = HOTKEYS.with(|h| h.borrow().as_ref().map(|(l, _, _)| l.clone())).and_then(|l| LIVE.with(|live| live.borrow().get(&l).map(|l| l.overlay)));
    if let Some(o) = overlay {
        on_ui(move |cx| {
            let _ = o.update(cx, |o, window, cx| o.key(key, window, cx));
        });
    }
    0
}

/// A macOS virtual key code by W3C `code`.
fn mac_key(code: &str) -> Option<u32> {
    (0u16..128).find(|&k| crate::overlay::keys::mac_code(k) == Some(code)).map(u32::from)
}

fn hold_hotkeys(label: String, summon_only: bool) {
    let mut refs = Vec::new();
    for ((key, hk), (_, id)) in crate::overlay::keys().into_iter().zip(KEY_IDS) {
        // While an overlay field has the keyboard, the capture keys type there instead.
        if summon_only && key != Key::Summon {
            continue;
        }
        let Some(code) = mac_key(&hk.code) else { continue };
        let mut mods = 0;
        for (on, m) in [(hk.shift, SHIFT_KEY), (hk.ctrl, CONTROL_KEY), (hk.alt, OPTION_KEY), (hk.cmd, CMD_KEY)] {
            if on {
                mods |= m;
            }
        }
        let mut r = std::ptr::null_mut();
        // SAFETY: released in `release_hotkeys`.
        let status = unsafe { RegisterEventHotKey(code, mods, EventHotKeyId { signature: SIGNATURE, id }, GetApplicationEventTarget(), 0, &mut r) };
        if status == 0 {
            refs.push(r);
        } else {
            log::warn!("program overlay hotkey {key:?} unavailable: {status}");
        }
    }
    HOTKEYS.with(|h| *h.borrow_mut() = Some((label, summon_only, refs)));
}

fn release_hotkeys() {
    if let Some((_, _, refs)) = HOTKEYS.with(|h| h.borrow_mut().take()) {
        for r in refs {
            // SAFETY: a hotkey this module registered.
            unsafe { UnregisterEventHotKey(r) };
        }
    }
}

pub fn rebind() {
    if let Some((label, summon_only)) = HOTKEYS.with(|h| h.borrow().as_ref().map(|(l, s, _)| (l.clone(), *s))) {
        release_hotkeys();
        hold_hotkeys(label, summon_only);
    }
}

/// The window a program's overlay stands over now: its number, and its content as captured.
pub(super) fn window_of(label: &str) -> Option<(u32, capture_mac::Area)> {
    let (id, f) = SEEN.with(|s| s.borrow().found.iter().find(|f| f.label == label).map(|f| (f.window, f.frame)))?;
    let c = content(f, &screens().1);
    Some((id, capture_mac::Area { top: c.y - f.y, w: c.w, h: c.h }))
}

/// Starts, retunes or (with `None`) stops program `label`'s instant replay.
pub fn replay(label: &str, spec: Option<Spec>) {
    let had = REPLAYS.with(|r| r.borrow_mut().remove(label));
    let Some(spec) = spec else { return };
    let r = match had {
        Some((r, _)) => {
            r.set_spec(spec);
            r
        }
        None => Replay::new(spec),
    };
    // A new spec may change the picture size: the capture starts over to match.
    let held = window_of(label).map(|(id, area)| (id, capture_mac::replay(id, area, r.clone())));
    REPLAYS.with(|m| m.borrow_mut().insert(label.to_string(), (r, held)));
}

/// A program whose window was remade (fullscreen toggled, say) is captured from the new one.
fn follow_replays() {
    let stale: Vec<(String, Arc<Replay>, u32, capture_mac::Area)> = REPLAYS.with(|m| {
        m.borrow()
            .iter()
            .filter_map(|(label, (r, held))| {
                let (id, area) = window_of(label)?;
                (held.as_ref().map(|h| h.0) != Some(id)).then(|| (label.clone(), r.clone(), id, area))
            })
            .collect()
    });
    for (label, r, id, area) in stale {
        let held = capture_mac::replay(id, area, r.clone());
        REPLAYS.with(|m| m.borrow_mut().insert(label, (r, Some((id, held)))));
    }
}

/// Writes program `label`'s replay to `path`: its length in seconds.
pub fn save_clip(label: &str, path: &std::path::Path) -> futures::channel::oneshot::Receiver<Result<u32, String>> {
    let (tx, rx) = futures::channel::oneshot::channel();
    let r = REPLAYS.with(|r| r.borrow().get(label).map(|(r, _)| r.clone()));
    let path = path.to_path_buf();
    match r {
        Some(r) => {
            std::thread::spawn(move || {
                let _ = tx.send(r.save(&path));
            });
        }
        None => {
            let _ = tx.send(Err("instant replay is off".into())); // i18n-exempt: log only
        }
    }
    rx
}

struct ProgramHost {
    label: String,
}

impl Host for ProgramHost {
    fn quit(&self, _: &mut App) {
        quit(&self.label);
    }

    fn opened(&self, open: bool, window: &mut Window, cx: &mut App) {
        let _ = window;
        let Some((panel, pid, leaving)) = LIVE.with(|l| {
            l.borrow().get(&self.label).map(|l| {
                l.open.set(open);
                (l.panel, l.pid, l.leaving.replace(false))
            })
        }) else {
            return;
        };
        // Key and order changes send GPUI events: run them once the App is free.
        cx.spawn(async move |_| {
            // SAFETY: our own panel and a running app's handle, on the main thread.
            unsafe {
                let p = panel as *mut AnyObject;
                let _: () = msg_send![p, setIgnoresMouseEvents: Bool::new(!open)];
                if open {
                    // A non-activating panel takes the keyboard without pulling Vector to the
                    // front, so a fullscreen game's Space stays put.
                    let _: () = msg_send![p, makeKeyAndOrderFront: std::ptr::null::<AnyObject>()];
                } else {
                    let _: () = msg_send![p, resignKeyWindow];
                    if !leaving {
                        let app: *mut AnyObject = msg_send![class!(NSRunningApplication), runningApplicationWithProcessIdentifier: pid as i32];
                        if !app.is_null() {
                            let _: Bool = msg_send![app, activateWithOptions: 0usize];
                        }
                    }
                }
            }
        })
        .detach();
    }

    fn typing(&self, on: bool) {
        TYPING.with(|t| t.set(on));
        on_ui(refresh);
    }

    fn backdrop(&self, px: u8, instant: bool) {
        super::backdrop_mac::set(&self.label, px, instant);
    }

    fn captures_backdrop(&self) -> bool {
        false
    }

    fn screenshot(&self, game: &str, done: Box<dyn FnOnce(Option<std::path::PathBuf>)>, cx: &mut App) {
        let Some((id, area)) = window_of(&self.label) else { return done(None) };
        let path = crate::capture::shot_path(game);
        let (tx, rx) = futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            let saved = capture_mac::grab(id, area).and_then(|p| {
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                crate::capture::write_png_bgra(&path, &p.bgra, p.w, p.h, p.stride).map_err(|e| log::warn!("program screenshot not saved: {e}")).ok().map(|_| path)
            });
            let _ = tx.send(saved);
        });
        cx.spawn(async move |_| done(rx.await.ok().flatten())).detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_filling_a_screen_keeps_its_frame_and_others_lose_the_title_bar() {
        let screen = Frame { x: 0., y: 0., w: 1512., h: 982. };
        assert_eq!(content(screen, &[screen]), screen);
        let windowed = Frame { x: 0., y: 33., w: 1512., h: 886. };
        let c = content(windowed, &[screen]);
        let t = title_height();
        assert!(t > 0.);
        assert_eq!(c, Frame { x: 0., y: 33. + t, w: 1512., h: 886. - t });
    }

    #[test]
    fn a_bundle_owns_the_executables_inside_it() {
        let p = vec![super::super::Program { path: "/Applications/Some Game.app".into(), name: "Some Game".into(), original: None }];
        assert!(matching(&p, "/Applications/Some Game.app/Contents/MacOS/Some Game").is_some());
        assert!(matching(&p, "/applications/some game.app/Contents/MacOS/x").is_some());
        assert!(matching(&p, "/Applications/Some Game.app2/Contents/MacOS/x").is_none());
        assert_eq!(mac_key("Backquote"), Some(50));
    }
}

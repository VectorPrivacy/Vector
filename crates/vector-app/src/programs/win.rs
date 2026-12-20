//! Programs on Windows. Their windows are found by enumeration and followed with out-of-context
//! WinEvents, which run here and load nothing into the game. The overlay is a see-through,
//! topmost window of Vector's own over the game's client area, shown only while the game or the
//! overlay is in front; its shortcuts are hotkeys registered only for that time.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::StreamExt;
use futures::channel::{mpsc, oneshot};
use gpui::{App, AppContext, Bounds, Window, WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind, WindowOptions, point, px, size};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, MAPVK_VSC_TO_VK, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT,
    MOD_WIN, MapVirtualKeyW, RegisterHotKey, SendInput, SetFocus, UnregisterHotKey, VIRTUAL_KEY,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, EnumWindows,
    GA_ROOTOWNER, GW_OWNER, GWL_EXSTYLE, GetAncestor, GetClientRect, GetForegroundWindow, GetWindow, GetWindowLongW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, OBJID_WINDOW, SW_HIDE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOOWNERZORDER,
    SWP_NOZORDER, SetForegroundWindow, SetWindowPos, ShowWindow, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_HOTKEY, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, HSTRING, PWSTR};

use crate::capture::replay::{Replay, Spec};
use crate::miniapp::capture_win::{self, Capture};
use crate::overlay::{Game, Host, Key, Overlay};

/// A program's game window, as the scan last found it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Found {
    label: String,
    name: String,
    hwnd: isize,
    pid: u32,
    /// A Steam game, found through Steam rather than picked: Steam's own watcher shows it as Playing.
    steam: Option<u32>,
}

/// A program's replay ring, the pictures feeding it and its sound.
type Held = (Arc<Replay>, Option<Capture>, Option<super::audio_win::Loopback>);

fn pid_of(hwnd: isize) -> Option<u32> {
    let mut pid = 0u32;
    // SAFETY: a read of window state.
    unsafe { GetWindowThreadProcessId(HWND(hwnd as *mut _), Some(&mut pid)) };
    (pid != 0).then_some(pid)
}

struct Live {
    game: isize,
    overlay: WindowHandle<Overlay>,
    overlay_hwnd: isize,
    hook: isize,
    shown: Cell<bool>,
    open: Cell<bool>,
    /// Closing because the player went elsewhere: the game isn't brought back to the front.
    leaving: Cell<bool>,
}

type Job = Box<dyn FnOnce(&mut App)>;

thread_local! {
    static FOUND: RefCell<Vec<Found>> = const { RefCell::new(Vec::new()) };
    static LIVE: RefCell<HashMap<String, Live>> = RefCell::new(HashMap::new());
    static JOBS: RefCell<Option<mpsc::UnboundedSender<Job>>> = const { RefCell::new(None) };
    static GLOBAL_HOOKS: Cell<bool> = const { Cell::new(false) };
    /// The overlay window holding the hotkeys now, and whether only the summon key is held.
    static HOTKEYS: Cell<Option<(isize, bool)>> = const { Cell::new(None) };
    static TYPING: Cell<bool> = const { Cell::new(false) };
    static REPLAYS: RefCell<HashMap<String, Held>> = RefCell::new(HashMap::new());
    static FEEDS: RefCell<HashMap<String, Feed>> = RefCell::new(HashMap::new());
}

/// The watcher's thread, woken early by [`rescan`].
static WATCHER: Mutex<Option<std::thread::Thread>> = Mutex::new(None);

const SCAN_EVERY: Duration = Duration::from_secs(2);
/// A window smaller than this is a launcher or a splash, not the game.
const MIN_SIDE: i32 = 200;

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
    let (tx, mut rx) = mpsc::unbounded::<Vec<Found>>();
    cx.spawn(async move |cx| {
        while let Some(found) = rx.next().await {
            cx.update(|cx| seen(found, cx));
        }
    })
    .detach();
    let thread = std::thread::Builder::new().name("vector-programs".into()).spawn(move || {
        let mut last: Vec<Found> = Vec::new();
        let mut paths: HashMap<u32, Option<String>> = HashMap::new();
        let mut steam_dirs: HashMap<u32, Option<String>> = HashMap::new();
        loop {
            let programs = super::list();
            let steam = crate::steam::running().and_then(|app| Some((app, steam_dir(app, &mut steam_dirs)?)));
            let found = if programs.is_empty() && steam.is_none() { Vec::new() } else { scan(&programs, steam.as_ref(), &mut paths) };
            if found != last {
                if tx.unbounded_send(found.clone()).is_err() {
                    return;
                }
                last = found;
            }
            std::thread::park_timeout(SCAN_EVERY);
        }
    });
    if let Ok(t) = thread {
        *WATCHER.lock().unwrap_or_else(|e| e.into_inner()) = Some(t.thread().clone());
    }
}

/// The list changed, or a game window went: look again now.
pub fn rescan() {
    if let Some(t) = WATCHER.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        t.unpark();
    }
}

pub fn running() -> Vec<String> {
    FOUND.with(|f| f.borrow().iter().map(|f| f.label.clone()).collect())
}

/// The scan's answer, on the UI thread: games starting and ending are games opening and closing.
fn seen(now: Vec<Found>, cx: &mut App) {
    let before = FOUND.with(|f| std::mem::replace(&mut *f.borrow_mut(), now.clone()));
    for gone in before.iter().filter(|b| b.steam.is_none() && !now.iter().any(|n| n.label == b.label)) {
        crate::miniapp::presence::closed(&gone.label);
    }
    for f in &now {
        match before.iter().find(|b| b.label == f.label) {
            None if f.steam.is_some() => log::info!("Steam game in front of the overlay: {}", f.name),
            None => {
                log::info!("program running: {}", f.name);
                let seat = crate::miniapp::presence::Seat { chat_id: "", message_id: "", multiplayer: false };
                crate::miniapp::presence::opened(&f.label, &f.name, &f.label, None, seat);
            }
            // A new main window (a launcher handing over, or a mode switch): the overlay moves to it.
            Some(b) if b.hwnd != f.hwnd => {
                close(&f.label, cx);
                crate::overlay::host::changed();
            }
            Some(_) => {}
        }
    }
    // A Steam game comes and goes without presence telling the overlays.
    crate::overlay::host::changed();
    // The Library marks what is running.
    if let Some(app) = crate::overlay::app().and_then(|a| a.upgrade()) {
        app.update(cx, |_, cx| cx.notify());
    }
}

/// Every program's largest plain window, among the top-level windows on screen.
fn scan(programs: &[super::Program], steam: Option<&(u32, String)>, paths: &mut HashMap<u32, Option<String>>) -> Vec<Found> {
    let mut windows: Vec<(isize, u32, i64)> = Vec::new();
    unsafe extern "system" fn each(hwnd: HWND, out: LPARAM) -> BOOL {
        // SAFETY: `out` is the Vec handed to EnumWindows below, alive for the call.
        let out = unsafe { &mut *(out.0 as *mut Vec<(isize, u32, i64)>) };
        if let Some(w) = candidate(hwnd) {
            out.push(w);
        }
        true.into()
    }
    // SAFETY: the callback only reads window state and pushes into the Vec it is given.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut windows as *mut _ as isize)) };
    let me = std::process::id();
    paths.retain(|pid, _| windows.iter().any(|w| w.1 == *pid));
    let mut best: HashMap<String, Found> = HashMap::new();
    let mut areas: HashMap<String, i64> = HashMap::new();
    for (hwnd, pid, area) in windows {
        if pid == me {
            continue;
        }
        let Some(path) = paths.entry(pid).or_insert_with(|| image_path(pid)).clone() else { continue };
        let (label, name, app) = match steam.filter(|(_, dir)| under(&path, dir)) {
            Some((app, _)) => (steam_label(*app), crate::steam::name_of(*app).unwrap_or_else(|| format!("Steam {app}")), Some(*app)), // i18n-exempt: fallback name
            None => match matching(programs, &path) {
                Some(p) => (p.label(), p.name.clone(), None),
                None => continue,
            },
        };
        if areas.get(&label).is_some_and(|a| *a >= area) {
            continue;
        }
        areas.insert(label.clone(), area);
        best.insert(label.clone(), Found { label, name, hwnd, pid, steam: app });
    }
    let mut v: Vec<Found> = best.into_values().collect();
    v.sort_by(|a, b| a.label.cmp(&b.label));
    v
}

/// The picked program a running executable is: by its full path, else by its file name.
fn matching<'a>(programs: &'a [super::Program], path: &str) -> Option<&'a super::Program> {
    programs.iter().find(|p| p.path.eq_ignore_ascii_case(path)).or_else(|| {
        let name = Path::new(path).file_name()?;
        programs.iter().find(|p| Path::new(&p.path).file_name().is_some_and(|n| n.eq_ignore_ascii_case(name)))
    })
}

/// A visible, unowned, uncloaked application window of a useful size: its process and area.
fn candidate(hwnd: HWND) -> Option<(isize, u32, i64)> {
    // SAFETY: reads of another window's state, valid from any thread.
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        if GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid()) {
            return None;
        }
        if GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0 {
            return None;
        }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut _, 4).is_ok() && cloaked != 0 {
            return None;
        }
        let mut r = RECT::default();
        GetClientRect(hwnd, &mut r).ok()?;
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        if w < MIN_SIDE || h < MIN_SIDE {
            return None;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        (pid != 0).then_some((hwnd.0 as isize, pid, i64::from(w) * i64::from(h)))
    }
}

/// A process's executable, asked with the least access Windows has: no handle that could read
/// or write its memory is ever opened.
fn image_path(pid: u32) -> Option<String> {
    // SAFETY: a query-only handle, closed when dropped by the wrapper below.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
        let _ = windows::Win32::Foundation::CloseHandle(h);
        ok.then(|| String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// The name in the executable's version resource: its description first, as a product name can name a whole suite.
pub fn version_name(path: &Path) -> Option<String> {
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    let file = HSTRING::from(path.as_os_str());
    // SAFETY: the buffer is sized as Windows asks, and every pointer read stays inside it.
    unsafe {
        let n = GetFileVersionInfoSizeW(&file, None);
        if n == 0 {
            return None;
        }
        let mut data = vec![0u8; n as usize];
        GetFileVersionInfoW(&file, None, n, data.as_mut_ptr().cast()).ok()?;
        let mut tr: *mut std::ffi::c_void = std::ptr::null_mut();
        let mut tr_len = 0u32;
        let langs: Vec<(u16, u16)> = if VerQueryValueW(data.as_ptr().cast(), &HSTRING::from("\\VarFileInfo\\Translation"), &mut tr, &mut tr_len).as_bool() && tr_len >= 4 {
            std::slice::from_raw_parts(tr as *const u16, (tr_len / 2) as usize).chunks_exact(2).map(|c| (c[0], c[1])).collect()
        } else {
            vec![(0x0409, 0x04b0)]
        };
        for key in ["FileDescription", "ProductName"] {
            for (lang, cp) in &langs {
                let q = HSTRING::from(format!("\\StringFileInfo\\{lang:04x}{cp:04x}\\{key}"));
                let mut v: *mut std::ffi::c_void = std::ptr::null_mut();
                let mut v_len = 0u32;
                if VerQueryValueW(data.as_ptr().cast(), &q, &mut v, &mut v_len).as_bool() && v_len > 1 {
                    let s = String::from_utf16_lossy(std::slice::from_raw_parts(v as *const u16, v_len as usize));
                    let s = s.trim_end_matches('\0').trim();
                    if !s.is_empty() {
                        return Some(vector_core::presence::wire::clean(s, 64));
                    }
                }
            }
        }
        None
    }
}

/// The running Steam game as an overlay's game: Steam names it, and shows it as Playing itself.
pub fn games() -> Vec<Game> {
    FOUND.with(|f| {
        f.borrow()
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

/// Where Steam installed `app`, looked up once per game: its windows are the ones run from there.
fn steam_dir(app: u32, cache: &mut HashMap<u32, Option<String>>) -> Option<String> {
    cache
        .entry(app)
        .or_insert_with(|| {
            let g = crate::steam::installed().into_iter().find(|g| g.app == app)?;
            (!g.installdir.is_empty()).then(|| g.library.join("steamapps").join("common").join(&g.installdir).to_string_lossy().into_owned())
        })
        .clone()
}

/// Whether `path` lies inside folder `dir`, case aside.
fn under(path: &str, dir: &str) -> bool {
    let (p, d) = (path.to_lowercase().replace('/', "\\"), dir.to_lowercase().replace('/', "\\"));
    p.strip_prefix(d.trim_end_matches('\\')).is_some_and(|rest| rest.starts_with('\\'))
}

/// Puts an overlay over each running program in `games` and takes it off the rest.
pub fn sync(games: &[Game], cx: &mut App) -> bool {
    let found = FOUND.with(|f| f.borrow().clone());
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
    LIVE.with(|l| !l.borrow().is_empty())
}

fn hwnd_of(window: &Window) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

fn open_over(f: &Found, game: Game, cx: &mut App) {
    let options = WindowOptions {
        kind: WindowKind::PopUp,
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(480.), px(640.))))),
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
    let Ok(Some(overlay_hwnd)) = overlay.update(cx, |o, window, _| {
        o.set_host(Rc::new(ProgramHost { label: label.clone() }));
        window.set_hit_through(true);
        hwnd_of(window)
    }) else {
        return;
    };
    global_hooks();
    // SAFETY: an out-of-context hook on the game's process: its events are posted to this
    // thread, and nothing is loaded into the game.
    let hook = unsafe {
        SetWinEventHook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE, None, Some(on_event), f.pid, 0, WINEVENT_OUTOFCONTEXT)
    };
    LIVE.with(|l| {
        l.borrow_mut().insert(
            label.clone(),
            Live {
                game: f.hwnd,
                overlay,
                overlay_hwnd,
                hook: hook.0 as isize,
                shown: Cell::new(false),
                open: Cell::new(false),
                leaving: Cell::new(false),
            },
        )
    });
    // Window moves send the overlay's own events back into GPUI: run them once the App is free.
    cx.spawn(async move |_| {
        // SAFETY: the overlay is this thread's own window.
        unsafe {
            let _ = SetWindowSubclass(HWND(overlay_hwnd as *mut _), Some(on_overlay_msg), SUBCLASS, 0);
        }
        refresh();
    })
    .detach();
    let replay = crate::overlay::saved().borrow().replay.clone();
    crate::capture::configure(&label, &replay);
}

fn close(label: &str, cx: &mut App) {
    let Some(l) = LIVE.with(|l| l.borrow_mut().remove(label)) else { return };
    FEEDS.with(|f| f.borrow_mut().remove(label));
    if HOTKEYS.with(|h| h.get()).is_some_and(|(w, _)| w == l.overlay_hwnd) {
        release_hotkeys();
    }
    // SAFETY: our own hook and window; a window already gone makes these calls fail harmlessly.
    unsafe {
        let _ = UnhookWinEvent(HWINEVENTHOOK(l.hook as *mut _));
        let _ = RemoveWindowSubclass(HWND(l.overlay_hwnd as *mut _), Some(on_overlay_msg), SUBCLASS);
    }
    let _ = l.overlay.update(cx, |_, window, _| window.remove_window());
    crate::capture::stop(label);
}

/// Foreground and minimise changes anywhere: which overlay shows, and which holds the hotkeys.
fn global_hooks() {
    if GLOBAL_HOOKS.with(|g| g.replace(true)) {
        return;
    }
    // SAFETY: out-of-context hooks, left for the process's life; this thread pumps messages.
    unsafe {
        SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(on_event), 0, 0, WINEVENT_OUTOFCONTEXT);
        SetWinEventHook(EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND, None, Some(on_event), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
    }
}

unsafe extern "system" fn on_event(_hook: HWINEVENTHOOK, event: u32, hwnd: HWND, object: i32, _child: i32, _thread: u32, _time: u32) {
    match event {
        EVENT_SYSTEM_FOREGROUND | EVENT_SYSTEM_MINIMIZESTART | EVENT_SYSTEM_MINIMIZEEND => refresh(),
        EVENT_OBJECT_LOCATIONCHANGE if object == OBJID_WINDOW.0 => {
            let ours = LIVE.with(|l| l.borrow().values().find(|l| l.game == hwnd.0 as isize).map(|l| (l.game, l.overlay_hwnd, l.shown.get())));
            if let Some((game, overlay, true)) = ours {
                place(game, overlay);
            }
        }
        EVENT_OBJECT_DESTROY if object == OBJID_WINDOW.0 && LIVE.with(|l| l.borrow().values().any(|l| l.game == hwnd.0 as isize)) => rescan(),
        _ => {}
    }
}

/// The game's client area on screen, in device pixels.
fn client_rect(game: isize) -> Option<RECT> {
    let hwnd = HWND(game as *mut _);
    let mut r = RECT::default();
    // SAFETY: reads of a window's geometry.
    unsafe {
        GetClientRect(hwnd, &mut r).ok()?;
        let mut at = POINT { x: 0, y: 0 };
        if !ClientToScreen(hwnd, &mut at).as_bool() {
            return None;
        }
        Some(RECT { left: at.x, top: at.y, right: at.x + r.right, bottom: at.y + r.bottom })
    }
}

fn place(game: isize, overlay: isize) {
    let Some(r) = client_rect(game) else { return };
    // SAFETY: the overlay is this thread's own window.
    unsafe {
        let mut now = RECT::default();
        if GetWindowRect(HWND(overlay as *mut _), &mut now).is_ok() && now == r {
            return;
        }
        let _ = SetWindowPos(HWND(overlay as *mut _), None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER);
    }
}

/// Shows each overlay whose game (or the overlay itself) is in front, hides the rest, and moves
/// the hotkeys to the one shown. An open overlay left for another window closes.
fn refresh() {
    // SAFETY: reads of window state.
    let fg = unsafe { GetForegroundWindow() }.0 as isize;
    let root = |w: isize| unsafe { GetAncestor(HWND(w as *mut _), GA_ROOTOWNER) }.0 as isize;
    let mut front: Option<(String, isize)> = None;
    let mut leaving: Vec<String> = Vec::new();
    LIVE.with(|l| {
        for (label, l) in l.borrow().iter() {
            // SAFETY: reads of window state.
            let alive = unsafe { IsWindow(Some(HWND(l.game as *mut _))).as_bool() && !IsIconic(HWND(l.game as *mut _)).as_bool() };
            let ahead = alive && (fg == l.game || fg == l.overlay_hwnd || root(fg) == l.game || root(fg) == l.overlay_hwnd);
            if ahead {
                front = Some((label.clone(), l.overlay_hwnd));
                place(l.game, l.overlay_hwnd);
            } else if l.open.get() {
                l.leaving.set(true);
                leaving.push(label.clone());
            }
            if ahead != l.shown.get() {
                l.shown.set(ahead);
                // SAFETY: the overlay is this thread's own window.
                let _ = unsafe { ShowWindow(HWND(l.overlay_hwnd as *mut _), if ahead { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
            }
        }
    });
    for label in leaving {
        on_ui(move |cx| {
            if let Some(o) = LIVE.with(|l| l.borrow().get(&label).map(|l| l.overlay)) {
                let _ = o.update(cx, |o, window, cx| o.set_open(false, window, cx));
            }
        });
    }
    let want = front.map(|(_, w)| (w, TYPING.with(|t| t.get())));
    if HOTKEYS.with(|h| h.get()) != want {
        release_hotkeys();
        if let Some((w, summon_only)) = want {
            hold_hotkeys(w, summon_only);
        }
    }
}

const SUBCLASS: usize = 0x5650_5247;
/// Hotkey ids: one per entry of [`crate::overlay::keys`], counting from this.
const KEY_BASE: i32 = 0x5601;
const KEY_COUNT: i32 = 8;

/// The Windows virtual key of a W3C key `code`, through its scan code on this keyboard.
pub fn vk_of(code: &str) -> Option<u32> {
    let scan = (1..0x80).find(|&s| crate::overlay::keys::scan_code(s) == Some(code))?;
    // SAFETY: a pure table lookup.
    let vk = unsafe { MapVirtualKeyW(scan, MAPVK_VSC_TO_VK) };
    (vk != 0).then_some(vk)
}

/// A hotkey's modifiers, never repeating while held.
pub fn hotkey_mods(hk: &crate::overlay::layout::Hotkey) -> HOT_KEY_MODIFIERS {
    let mut mods = MOD_NOREPEAT;
    for (on, m) in [(hk.shift, MOD_SHIFT), (hk.ctrl, MOD_CONTROL), (hk.alt, MOD_ALT), (hk.cmd, MOD_WIN)] {
        if on {
            mods |= m;
        }
    }
    HOT_KEY_MODIFIERS(mods.0)
}

/// A hotkey swallows its key but not Alt, so the window sees Alt pressed and released alone,
/// which opens its menu bar. An unassigned key in between makes it a chord.
pub fn mask_alt() {
    let key = |up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0xE8), dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, ..Default::default() },
        },
    };
    // SAFETY: two plain key events, sized as SendInput asks.
    let _ = unsafe { SendInput(&[key(false), key(true)], std::mem::size_of::<INPUT>() as i32) };
}

fn hold_hotkeys(overlay: isize, summon_only: bool) {
    for (i, (key, hk)) in crate::overlay::keys().into_iter().enumerate() {
        if summon_only && key != Key::Summon {
            continue;
        }
        let Some(vk) = vk_of(&hk.code) else { continue };
        // SAFETY: our own window; the hotkey is released in `release_hotkeys`.
        if let Err(e) = unsafe { RegisterHotKey(Some(HWND(overlay as *mut _)), KEY_BASE + i as i32, hotkey_mods(&hk), vk) } {
            log::warn!("program overlay hotkey {key:?} unavailable: {e}");
        }
    }
    HOTKEYS.with(|h| h.set(Some((overlay, summon_only))));
}

fn release_hotkeys() {
    if let Some((w, _)) = HOTKEYS.with(|h| h.take()) {
        for id in KEY_BASE..KEY_BASE + KEY_COUNT {
            // SAFETY: our own window; an id never registered fails harmlessly.
            let _ = unsafe { UnregisterHotKey(Some(HWND(w as *mut _)), id) };
        }
    }
}

pub fn rebind() {
    if let Some((w, summon_only)) = HOTKEYS.with(|h| h.get()) {
        release_hotkeys();
        hold_hotkeys(w, summon_only);
    }
}

unsafe extern "system" fn on_overlay_msg(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, _id: usize, _data: usize) -> LRESULT {
    if msg == WM_HOTKEY
        && let Some((key, hk)) = (wparam.0 as i32).checked_sub(KEY_BASE).and_then(|i| crate::overlay::keys().into_iter().nth(i as usize))
    {
        if hk.alt {
            mask_alt();
        }
        let overlay = LIVE.with(|l| l.borrow().values().find(|l| l.overlay_hwnd == hwnd.0 as isize).map(|l| l.overlay));
        if let Some(o) = overlay {
            on_ui(move |cx| {
                let _ = o.update(cx, |o, window, cx| o.key(key, window, cx));
            });
        }
        return LRESULT(0);
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

struct ProgramHost {
    label: String,
}

impl ProgramHost {
    fn windows(&self) -> Option<(isize, isize)> {
        LIVE.with(|l| l.borrow().get(&self.label).map(|l| (l.game, l.overlay_hwnd)))
    }
}

/// The blurred picture under an open overlay: the game grabbed a few times a second (the overlay
/// left out), softened, and handed to the overlay. It runs only while the overlay is open.
struct Feed {
    px: Arc<AtomicU8>,
    stop: Arc<AtomicBool>,
}

impl Drop for Feed {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

/// The blurred picture follows the game at most this often.
const FEED_EVERY: Duration = Duration::from_millis(50);
/// The pause between whole grabs where the screen can't be duplicated.
const FEED_FALLBACK: Duration = Duration::from_millis(250);

fn feed(label: &str, px: u8) {
    if px == 0 {
        FEEDS.with(|f| f.borrow_mut().remove(label));
        return;
    }
    if let Some(f) = FEEDS.with(|f| f.borrow().get(label).map(|f| f.px.clone())) {
        f.store(px, Ordering::Relaxed);
        return;
    }
    let Some((game, overlay, handle)) = LIVE.with(|l| l.borrow().get(label).map(|l| (l.game, l.overlay_hwnd, l.overlay))) else { return };
    let (level, stop) = (Arc::new(AtomicU8::new(px)), Arc::new(AtomicBool::new(false)));
    let (tx, mut rx) = mpsc::unbounded::<Arc<gpui::RenderImage>>();
    let (lv, st) = (level.clone(), stop.clone());
    let spawned = std::thread::Builder::new().name("vector-overlay-backdrop".into()).spawn(move || {
        // SAFETY: a read of the overlay's DPI; 0 for a window already gone.
        let scale = unsafe { GetDpiForWindow(HWND(overlay as *mut _)) }.max(96) as f32 / 96.;
        // SAFETY: balanced below on this thread.
        let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
        let mut peek = capture_win::Peek::new(game, overlay);
        let mut last = std::time::Instant::now();
        let mut shown: ((usize, usize, u32), Vec<u8>) = ((0, 0, 0), Vec::new());
        while !st.load(Ordering::Acquire) {
            let sigma = f32::from(lv.load(Ordering::Relaxed)) * scale;
            // The card shrinks the game to what the blur leaves visible, and to a few hundred pixels
            // across at most; the little blur left is done here.
            let wide = client_rect(game).map_or(0, |r| (r.right - r.left).max(0) as u32);
            let gpu = ((sigma / 2.).ceil() as u32).max(wide.div_ceil(crate::overlay::soften::WIDEST as u32)).max(1).next_power_of_two();
            let shot = match peek.next(gpu, 100) {
                Some(s) => Some((s, sigma / gpu as f32)),
                // A screen another capture holds, or none to duplicate: whole grabs, a few a second.
                None if !peek.duplicating() => {
                    std::thread::sleep(FEED_FALLBACK);
                    capture_win::grab(game, overlay).map(|s| (s, sigma))
                }
                None => None,
            };
            let Some(((bgra, w, h), sigma)) = shot else { continue };
            last = std::time::Instant::now();
            // The overlay's own redraws make new screens too: an unchanged game sends nothing.
            if (w, h, sigma.to_bits()) == shown.0 && crate::overlay::soften::alike(&bgra, &shown.1) {
                std::thread::sleep(FEED_EVERY);
                continue;
            }
            let pic = crate::overlay::soften::soften(&bgra, w, h, sigma);
            shown = ((w, h, sigma.to_bits()), bgra);
            if let Some(pic) = pic
                && tx.unbounded_send(pic).is_err()
            {
                break;
            }
            std::thread::sleep(FEED_EVERY.saturating_sub(last.elapsed()));
        }
        drop(peek);
        if com {
            // SAFETY: balances the initialisation above.
            unsafe { CoUninitialize() };
        }
    });
    if spawned.is_err() {
        return;
    }
    FEEDS.with(|f| f.borrow_mut().insert(label.to_string(), Feed { px: level, stop }));
    on_ui(move |cx| {
        let _ = handle.update(cx, |o, window, cx| o.set_backdrop_pic(None, window, cx));
        cx.spawn(async move |cx| {
            while let Some(pic) = rx.next().await {
                cx.update(|cx| {
                    let _ = handle.update(cx, |o, window, cx| o.set_backdrop_pic(Some(pic), window, cx));
                });
            }
        })
        .detach();
    });
}

impl Host for ProgramHost {
    fn backdrop(&self, px: u8, _instant: bool) {
        feed(&self.label, px);
    }

    fn opened(&self, open: bool, window: &mut Window, cx: &mut App) {
        window.set_hit_through(!open);
        let Some((game, overlay, leaving)) = LIVE.with(|l| {
            l.borrow().get(&self.label).map(|l| {
                l.open.set(open);
                (l.game, l.overlay_hwnd, l.leaving.replace(false))
            })
        }) else {
            return;
        };
        // Focus moves send events back into GPUI: run them once the App is free.
        cx.spawn(async move |_| {
            // SAFETY: a hotkey just reached this process, which lets it take the foreground.
            unsafe {
                if open {
                    let _ = SetForegroundWindow(HWND(overlay as *mut _));
                    let _ = SetFocus(Some(HWND(overlay as *mut _)));
                } else if !leaving {
                    let _ = SetForegroundWindow(HWND(game as *mut _));
                }
            }
        })
        .detach();
    }

    fn screenshot(&self, game: &str, done: Box<dyn FnOnce(Option<PathBuf>)>, cx: &mut App) {
        let Some((page, overlay)) = self.windows() else { return done(None) };
        let path = crate::capture::shot_path(game);
        let (tx, rx) = oneshot::channel();
        std::thread::spawn(move || {
            let saved = capture_win::grab(page, overlay).and_then(|(bgra, w, h)| {
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                crate::capture::write_png_bgra(&path, &bgra, w, h, w * 4).map_err(|e| log::warn!("program screenshot not saved: {e}")).ok().map(|_| path)
            });
            let _ = tx.send(saved);
        });
        cx.spawn(async move |_| done(rx.await.ok().flatten())).detach();
    }

    fn typing(&self, on: bool) {
        TYPING.with(|t| t.set(on));
        // Called mid-update: showing and hiding windows sends GPUI their events.
        on_ui(|_| refresh());
    }

    fn captures_backdrop(&self) -> bool {
        false
    }
}

/// Starts, retunes or (with `None`) stops program `label`'s instant replay.
pub fn replay(label: &str, spec: Option<Spec>) {
    let had = REPLAYS.with(|r| r.borrow_mut().remove(label));
    let Some(spec) = spec else { return };
    let held = match had {
        Some(held) => {
            held.0.set_spec(spec);
            held
        }
        None => {
            let r = Replay::new(spec);
            let windows = LIVE.with(|l| l.borrow().get(label).map(|l| (l.game, l.overlay_hwnd)));
            let c = windows.and_then(|(game, overlay)| capture_win::start(game, overlay, r.clone()));
            let sound = windows.and_then(|(game, _)| super::audio_win::start(pid_of(game)?, Arc::downgrade(&r)));
            (r, c, sound)
        }
    };
    REPLAYS.with(|r| r.borrow_mut().insert(label.to_string(), held));
}

/// Writes program `label`'s replay to `path`: its length in seconds.
pub fn save_clip(label: &str, path: &Path) -> oneshot::Receiver<Result<u32, String>> {
    let (tx, rx) = oneshot::channel();
    let r = REPLAYS.with(|r| r.borrow().get(label).map(|(r, _, _)| r.clone()));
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

#[cfg(test)]
mod tests {
    use super::under;

    #[test]
    fn a_game_lies_under_its_install_folder_and_nowhere_else() {
        let dir = r"D:\Steam\steamapps\common\Game";
        assert!(under(r"d:\steam\steamapps\common\game\bin\Game.exe", dir));
        assert!(under("D:/Steam/steamapps/common/Game/Game.exe", &format!("{dir}\\")));
        assert!(!under(r"D:\Steam\steamapps\common\Game2\Game.exe", dir), "a sibling sharing the prefix is another game");
        assert!(!under(dir, dir));
    }
}

//! The game overlay over a Windows Mini App window: a borderless, see-through GPUI window owned by
//! the game's and moved with its client area in the same message that moves the game. At rest
//! presses fall through it to the game; open, it takes the keyboard. Shortcuts are hotkeys of the
//! page window while it is in front, and come off this thread's own queue while the overlay has the
//! keyboard.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use futures::channel::oneshot;
use gpui::{
    App, AppContext, Bounds, Window, WindowBackgroundAppearance, WindowBounds, WindowHandle, WindowKind, WindowOptions, point, px,
    size,
};
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{ClientToScreen, ScreenToClient};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetFocus, RegisterHotKey, SetFocus, UnregisterHotKey, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GA_ROOT, GWLP_HWNDPARENT, GetAncestor, GetClientRect, GetCursorPos, GetForegroundWindow, GetWindowRect, HC_ACTION, HHOOK, HWND_NOTOPMOST, IsIconic, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, SetWindowsHookExW, WH_KEYBOARD, WINDOWPOS,
    WA_INACTIVE, WM_ACTIVATE, WM_HOTKEY, WM_NCDESTROY, WM_WINDOWPOSCHANGED,
};

use super::capture_win::Capture;
use crate::capture::replay::{Replay, Spec};
use crate::overlay::{Game, Host, Overlay};

/// A game's replay ring and the capture feeding it.
type Held = (Arc<Replay>, Option<Capture>);

const SHIFT: u8 = 1;
const CTRL: u8 = 2;
const ALT: u8 = 4;
const WIN: u8 = 8;

struct Page {
    page_hwnd: isize,
    overlay: WindowHandle<Overlay>,
    overlay_hwnd: isize,
    controller: ICoreWebView2Controller,
    webview: ICoreWebView2,
    /// The page key handler's registration.
    keys_token: i64,
}

thread_local! {
    static PAGES: RefCell<HashMap<String, Page>> = RefCell::new(HashMap::new());
    /// The shortcuts, in [`crate::overlay::keys`]'s order: code and modifiers.
    static KEYS: RefCell<Vec<(String, u8)>> = const { RefCell::new(Vec::new()) };
    static HOOK: Cell<isize> = const { Cell::new(0) };
    /// The shortcut key whose press was kept from the page: its release is kept too.
    static HELD: Cell<u32> = const { Cell::new(0) };
    static REPLAYS: RefCell<HashMap<String, Held>> = RefCell::new(HashMap::new());
    /// Buttons showing over a closed overlay, in its window's pixels.
    static PRESS: RefCell<HashMap<String, [f32; 4]>> = RefCell::new(HashMap::new());
    /// The page window holding the shortcuts as hotkeys while it is in front.
    static HOTKEYS: Cell<isize> = const { Cell::new(0) };
}

/// Puts an overlay over each open game's window and takes it off the rest: whether any is up.
pub fn sync(games: Vec<Game>, cx: &mut App) -> bool {
    super::host::overlays(games, cx)
}

/// A shortcut changed.
pub fn rebind() {
    KEYS.with(|k| {
        *k.borrow_mut() = crate::overlay::keys()
            .iter()
            .map(|(_, h)| (h.code.clone(), (if h.shift { SHIFT } else { 0 }) | (if h.ctrl { CTRL } else { 0 }) | (if h.alt { ALT } else { 0 }) | (if h.cmd { WIN } else { 0 })))
            .collect()
    });
    let page = HOTKEYS.with(|h| h.get());
    if page != 0 {
        hold_hotkeys(page);
    }
}

/// Starts, retunes or (with `None`) stops game `label`'s instant replay.
pub fn replay(label: &str, spec: Option<Spec>) {
    let had = REPLAYS.with(|r| r.borrow_mut().remove(label));
    super::host::eval(label, crate::capture::tap_js(spec.is_some()));
    let Some(spec) = spec else {
        crate::capture::hear(label, None);
        return;
    };
    let held = match had {
        Some((r, c)) => {
            r.set_spec(spec);
            (r, c)
        }
        None => {
            let r = Replay::new(spec);
            let windows = PAGES.with(|p| p.borrow().get(label).map(|pg| (pg.page_hwnd, pg.overlay_hwnd)));
            let c = windows.and_then(|(page, overlay)| super::capture_win::start(page, overlay, r.clone()));
            (r, c)
        }
    };
    crate::capture::hear(label, Some(&held.0));
    REPLAYS.with(|r| r.borrow_mut().insert(label.to_string(), held));
}

/// Writes game `label`'s replay to `path`: its length in seconds.
pub fn save_clip(label: &str, path: &std::path::Path) -> oneshot::Receiver<Result<u32, String>> {
    let (tx, rx) = oneshot::channel();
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

fn hwnd_of(window: &Window) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

/// The page window's client area on screen, in device pixels.
fn client_rect(page: isize) -> Option<RECT> {
    let hwnd = HWND(page as *mut _);
    let mut r = RECT::default();
    // SAFETY: a live window of this thread's.
    unsafe {
        GetClientRect(hwnd, &mut r).ok()?;
        let mut at = POINT { x: 0, y: 0 };
        let _ = ClientToScreen(hwnd, &mut at);
        Some(RECT { left: at.x, top: at.y, right: at.x + r.right, bottom: at.y + r.bottom })
    }
}

fn place(page: isize, overlay: isize) {
    let Some(r) = client_rect(page) else { return };
    // SAFETY: both windows are this thread's.
    unsafe {
        if IsIconic(HWND(page as *mut _)).as_bool() {
            return;
        }
        let mut now = RECT::default();
        if GetWindowRect(HWND(overlay as *mut _), &mut now).is_ok() && now == r {
            return;
        }
        let _ = SetWindowPos(
            HWND(overlay as *mut _),
            None,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER,
        );
    }
}

const FOLLOW: usize = 0x5645_4f56;

/// The overlay follows the page inside the page's own move, so the two never part for a frame.
unsafe extern "system" fn follow(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, _id: usize, overlay: usize) -> LRESULT {
    let r = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
    if msg == WM_WINDOWPOSCHANGED {
        // SAFETY: the message's own WINDOWPOS.
        let pos = unsafe { &*(lparam.0 as *const WINDOWPOS) };
        if !pos.flags.contains(SWP_NOMOVE) || !pos.flags.contains(SWP_NOSIZE) {
            place(hwnd.0 as isize, overlay as isize);
        }
    } else if msg == WM_ACTIVATE {
        if (wparam.0 & 0xffff) as u32 == WA_INACTIVE {
            release_hotkeys();
        } else {
            hold_hotkeys(hwnd.0 as isize);
        }
    } else if msg == WM_HOTKEY && (HOTKEY_BASE..HOTKEY_BASE + HOTKEY_COUNT).contains(&(wparam.0 as i32)) {
        let page = hwnd.0 as isize;
        let label = PAGES.with(|p| p.try_borrow().ok()?.iter().find(|(_, pg)| pg.page_hwnd == page).map(|(l, _)| l.clone()));
        let which = (wparam.0 as i32 - HOTKEY_BASE) as usize;
        if crate::overlay::keys().get(which).is_some_and(|(_, hk)| hk.alt) {
            crate::programs::mask_alt();
        }
        if let Some(label) = label {
            fire(label, which);
        }
    } else if msg == WM_NCDESTROY {
        if HOTKEYS.with(|h| h.get()) == hwnd.0 as isize {
            release_hotkeys();
        }
        let _ = unsafe { RemoveWindowSubclass(hwnd, Some(follow), FOLLOW) };
    }
    r
}

const HOTKEY_BASE: i32 = 0x5701;
const HOTKEY_COUNT: i32 = 8;

/// WebView2 reports only Ctrl, Alt and non-character keys before the page: the shortcuts are
/// hotkeys of the page window while it is in front.
fn hold_hotkeys(page: isize) {
    release_hotkeys();
    for (i, (_, hk)) in crate::overlay::keys().into_iter().enumerate() {
        let Some(vk) = crate::programs::vk_of(&hk.code) else { continue };
        // SAFETY: our own window; released in `release_hotkeys`.
        if let Err(e) = unsafe { RegisterHotKey(Some(HWND(page as *mut _)), HOTKEY_BASE + i as i32, crate::programs::hotkey_mods(&hk), vk) } {
            log::warn!("Mini App overlay hotkey {} unavailable: {e}", hk.as_str());
        }
    }
    HOTKEYS.with(|h| h.set(page));
}

fn release_hotkeys() {
    let page = HOTKEYS.with(|h| h.replace(0));
    if page != 0 {
        for id in HOTKEY_BASE..HOTKEY_BASE + HOTKEY_COUNT {
            // SAFETY: our own window; an id never registered fails harmlessly.
            let _ = unsafe { UnregisterHotKey(Some(HWND(page as *mut _)), id) };
        }
    }
}

/// Puts an overlay over game `label`'s page window, owned by it so it stays above it, minimises
/// with it and leaves the taskbar alone.
pub fn open<T: 'static>(label: &str, view: &wry::WebView, game: Game, page_window: &mut Window, cx: &mut gpui::Context<T>) {
    use wry::WebViewExtWindows;
    let Some(page_hwnd) = hwnd_of(page_window) else { return };
    let options = WindowOptions {
        kind: WindowKind::PopUp,
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(480.), px(640.))))),
        titlebar: None,
        focus: false,
        show: true,
        is_movable: false,
        is_resizable: false,
        is_minimizable: false,
        window_background: WindowBackgroundAppearance::Transparent,
        ..Default::default()
    };
    let overlay = match cx.open_window(options, |_, cx| cx.new(|cx| Overlay::new(game, cx))) {
        Ok(h) => h,
        Err(e) => {
            log::warn!("game overlay window failed: {e:#}");
            return;
        }
    };
    let Ok(Some(overlay_hwnd)) = overlay.update(cx, |o, window, _| {
        o.set_host(Rc::new(WinHost { label: label.to_string() }));
        window.set_hit_through(true);
        hwnd_of(window)
    }) else {
        return;
    };
    // Window moves send the overlay's own events back into GPUI: run them once the App is free.
    cx.spawn(async move |_, _| {
        // SAFETY: both windows are this thread's; an owner keeps its owned window above it.
        unsafe {
            SetWindowLongPtrW(HWND(overlay_hwnd as *mut _), GWLP_HWNDPARENT, page_hwnd);
            let _ = SetWindowPos(
                HWND(overlay_hwnd as *mut _),
                Some(HWND_NOTOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
            );
            let _ = SetWindowSubclass(HWND(page_hwnd as *mut _), Some(follow), FOLLOW, overlay_hwnd as usize);
        }
        crate::programs::zorder_win::watch(page_hwnd, overlay_hwnd);
        crate::programs::watch_front();
        // SAFETY: a read of window state.
        if unsafe { GetForegroundWindow() }.0 as isize == page_hwnd {
            hold_hotkeys(page_hwnd);
        }
        place(page_hwnd, overlay_hwnd);
    })
    .detach();
    let controller = view.controller();
    let webview = view.webview();
    let keys_token = watch_page_keys(label, &controller);
    watch_own_keys();
    PAGES.with(|p| {
        p.borrow_mut().insert(label.to_string(), Page { page_hwnd, overlay, overlay_hwnd, controller, webview, keys_token });
    });
    let replay = crate::overlay::saved().borrow().replay.clone();
    crate::capture::configure(label, &replay);
}

/// Game `label` closed, or its overlay is no longer wanted.
pub fn close(label: &str, cx: &mut App) {
    // Turned off with its game still up: shut first, so the page resumes.
    if let Some(overlay) = has(label) {
        let _ = overlay.update(cx, |o, window, cx| o.set_open(false, window, cx));
    }
    if let Some(p) = PAGES.with(|p| p.borrow_mut().remove(label)) {
        // SAFETY: our own controller, on the UI thread; the page's keys are its own again.
        let _ = unsafe { p.controller.remove_AcceleratorKeyPressed(p.keys_token) };
        // SAFETY: the page window is this thread's, or gone, which the call reports.
        let _ = unsafe { RemoveWindowSubclass(HWND(p.page_hwnd as *mut _), Some(follow), FOLLOW) };
        crate::programs::zorder_win::unwatch(p.overlay_hwnd);
        if HOTKEYS.with(|h| h.get()) == p.page_hwnd {
            release_hotkeys();
        }
        let _ = p.overlay.update(cx, |_, window, _| window.remove_window());
    }
    crate::overlay::front::set(label, false);
    crate::capture::stop(label);
}

/// `fg` came to the front: each game reports whether that is it, or its overlay.
pub fn front_changed(fg: isize) {
    PAGES.with(|p| {
        let Ok(p) = p.try_borrow() else { return };
        for (label, pg) in p.iter() {
            // SAFETY: a read of window state.
            let shown = !unsafe { IsIconic(HWND(pg.page_hwnd as *mut _)) }.as_bool();
            crate::overlay::front::set(label, shown && (fg == pg.page_hwnd || fg == pg.overlay_hwnd));
        }
    });
}

pub fn has(label: &str) -> Option<WindowHandle<Overlay>> {
    PAGES.with(|p| p.borrow().get(label).map(|p| p.overlay))
}

fn mods_now() -> u8 {
    // SAFETY: reads the keyboard's state; no handles involved.
    let down = |vk: u16| unsafe { GetAsyncKeyState(i32::from(vk)) } as u16 & 0x8000 != 0;
    (if down(VK_SHIFT.0) { SHIFT } else { 0 })
        | (if down(VK_CONTROL.0) { CTRL } else { 0 })
        | (if down(VK_MENU.0) { ALT } else { 0 })
        | (if down(VK_LWIN.0) || down(VK_RWIN.0) { WIN } else { 0 })
}

/// Which shortcut a key with `scan` (set 1) is, with the modifiers held now.
fn which(scan: u32) -> Option<usize> {
    let code = crate::overlay::keys::scan_code(scan)?;
    let mods = mods_now();
    KEYS.with(|k| k.borrow().iter().position(|(c, m)| c == code && *m == mods))
}

fn fire(label: String, which: usize) {
    super::host::overlay_key(label, which);
}

/// The page's keys pass this first: a shortcut never reaches it.
fn watch_page_keys(label: &str, controller: &ICoreWebView2Controller) -> i64 {
    if KEYS.with(|k| k.borrow().is_empty()) {
        rebind();
    }
    let label = label.to_string();
    let handler = webview2_com::AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else { return Ok(()) };
        let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
        let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
        // SAFETY: the event's own arguments, read during the event.
        unsafe {
            args.KeyEventKind(&mut kind)?;
            args.PhysicalKeyStatus(&mut status)?;
        }
        let down = kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN || kind == COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN;
        let up = kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_UP || kind == COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_UP;
        if status.IsExtendedKey.as_bool() {
            return Ok(());
        }
        if up && HELD.with(|h| h.get()) == status.ScanCode {
            HELD.with(|h| h.set(0));
            unsafe { args.SetHandled(true)? };
            return Ok(());
        }
        if down && let Some(w) = which(status.ScanCode) {
            HELD.with(|h| h.set(status.ScanCode));
            unsafe { args.SetHandled(true)? };
            if !status.WasKeyDown.as_bool() {
                fire(label.clone(), w);
            }
        }
        Ok(())
    }));
    let mut token = 0i64;
    // SAFETY: our own controller, on the UI thread; it holds the handler for its life.
    let _ = unsafe { controller.add_AcceleratorKeyPressed(&handler, &mut token) };
    token
}

/// While an overlay has the keyboard, its shortcuts come off this thread's queue before GPUI's.
fn watch_own_keys() {
    if HOOK.with(|h| h.get()) != 0 {
        return;
    }
    // SAFETY: a hook on this thread only, left in place for the process.
    let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD, Some(on_key), None, windows::Win32::System::Threading::GetCurrentThreadId()) };
    if let Ok(h) = hook {
        HOOK.with(|c| c.set(h.0 as isize));
    }
}

unsafe extern "system" fn on_key(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let next = || unsafe { CallNextHookEx(Some(HHOOK(HOOK.with(|h| h.get()) as *mut _)), code, wparam, lparam) };
    if code != HC_ACTION as i32 {
        return next();
    }
    let bits = lparam.0 as u32;
    let scan = (bits >> 16) & 0xff;
    let extended = bits & (1 << 24) != 0;
    let released = bits & (1 << 31) != 0;
    let repeat = bits & (1 << 30) != 0 && !released;
    if extended {
        return next();
    }
    // Only for a window of an overlay's: the main window's keys are its own.
    // GA_ROOT, not GetParent: the overlay is owned by the page, and GetParent climbs to an owner.
    let top = unsafe { GetAncestor(GetFocus(), GA_ROOT) };
    let label = PAGES.with(|p| p.borrow().iter().find(|(_, pg)| pg.overlay_hwnd == top.0 as isize).map(|(l, _)| l.clone()));
    let Some(label) = label else { return next() };
    if released {
        if HELD.with(|h| h.get()) == scan {
            HELD.with(|h| h.set(0));
            return LRESULT(1);
        }
        return next();
    }
    match which(scan) {
        Some(w) => {
            HELD.with(|h| h.set(scan));
            if !repeat {
                fire(label, w);
            }
            LRESULT(1)
        }
        None => next(),
    }
}

struct WinHost {
    label: String,
}

impl Host for WinHost {
    fn quit(&self, _: &mut App) {
        super::close(&self.label);
    }

    fn backdrop(&self, px: u8, instant: bool) {
        super::host::eval(&self.label, crate::overlay::backdrop_js(px, instant));
    }

    fn press_area(&self, area: Option<Bounds<gpui::Pixels>>, window: &mut Window, cx: &mut App) {
        let Some(a) = area else {
            if PRESS.with(|p| p.borrow_mut().remove(&self.label)).is_some() {
                window.set_hit_through(true);
            }
            return;
        };
        let k = window.scale_factor();
        let area = [f32::from(a.origin.x) * k, f32::from(a.origin.y) * k, f32::from(a.size.width) * k, f32::from(a.size.height) * k];
        let watched = PRESS.with(|p| p.borrow_mut().insert(self.label.clone(), area)).is_some();
        let Some(hwnd) = hwnd_of(window).filter(|_| !watched) else { return };
        // A window that lets presses through hears nothing of the pointer, so it is looked for.
        let (label, handle) = (self.label.clone(), window.window_handle());
        cx.spawn(async move |cx| {
            while let Some([left, top, w, h]) = PRESS.with(|p| p.borrow().get(&label).copied()) {
                let mut at = POINT::default();
                // SAFETY: reads of the pointer against our own window.
                let found = unsafe { GetCursorPos(&mut at).is_ok() && ScreenToClient(HWND(hwnd as *mut _), &mut at).as_bool() };
                let over = found && (at.x as f32) >= left && (at.y as f32) >= top && (at.x as f32) < left + w && (at.y as f32) < top + h;
                if handle.update(cx, |_, window, _| window.set_hit_through(!over)).is_err() {
                    break;
                }
                cx.background_executor().timer(std::time::Duration::from_millis(40)).await;
            }
        })
        .detach();
    }

    fn opened(&self, open: bool, window: &mut Window, cx: &mut App) {
        PRESS.with(|p| p.borrow_mut().remove(&self.label));
        window.set_hit_through(!open);
        let Some((page_hwnd, overlay_hwnd, controller, webview)) =
            PAGES.with(|p| p.borrow().get(&self.label).map(|p| (p.page_hwnd, p.overlay_hwnd, p.controller.clone(), p.webview.clone())))
        else {
            return;
        };
        // Focus moves send events back into GPUI: run them once the App is free.
        cx.spawn(async move |_| {
            // SAFETY: our own windows and webview, on the UI thread.
            unsafe {
                if open {
                    let _ = SetForegroundWindow(HWND(overlay_hwnd as *mut _));
                    let _ = SetFocus(Some(HWND(overlay_hwnd as *mut _)));
                } else {
                    let _ = SetForegroundWindow(HWND(page_hwnd as *mut _));
                    let _ = controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
                }
                let js = if open { [crate::overlay::PAGE_PAUSE_JS, crate::overlay::PADS_HOLD_JS] } else { [crate::overlay::PAGE_RESUME_JS, crate::overlay::PADS_FREE_JS] }.join(";");
                let js = windows::core::HSTRING::from(js);
                let none: Option<&ICoreWebView2ExecuteScriptCompletedHandler> = None;
                let _ = webview.ExecuteScript(&js, none);
            }
        })
        .detach();
    }

    fn screenshot(&self, game: &str, done: Box<dyn FnOnce(Option<PathBuf>)>, cx: &mut App) {
        let path = crate::capture::shot_path(game);
        let Some(webview) = PAGES.with(|p| p.borrow().get(&self.label).map(|p| p.webview.clone())) else { return done(None) };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        cx.spawn(async move |_| {
            let (tx, rx) = oneshot::channel::<bool>();
            // SAFETY: a file stream handed to the webview, released when its capture completes.
            let started = unsafe {
                use windows::Win32::System::Com::{STGM_CREATE, STGM_READWRITE};
                use windows::Win32::UI::Shell::SHCreateStreamOnFileEx;
                match SHCreateStreamOnFileEx(&windows::core::HSTRING::from(path.as_os_str()), (STGM_CREATE | STGM_READWRITE).0, 0x80, true, None) {
                    Ok(stream) => {
                        let keep = stream.clone();
                        let mut tx = Some(tx);
                        let finished = webview2_com::CapturePreviewCompletedHandler::create(Box::new(move |r| {
                            drop(keep);
                            if let Some(tx) = tx.take() {
                                let _ = tx.send(r.is_ok());
                            }
                            Ok(())
                        }));
                        webview.CapturePreview(COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG, &stream, &finished).is_ok()
                    }
                    Err(_) => false,
                }
            };
            let ok = started && rx.await.unwrap_or(false);
            done(ok.then_some(path));
        })
        .detach();
    }
}

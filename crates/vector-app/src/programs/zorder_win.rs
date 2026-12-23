//! Keeps an overlay exactly one layer above its game: any other window the player has over the
//! game is over the overlay and its blur too, never between them.

use std::cell::{Cell, RefCell};

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_REORDER, EVENT_OBJECT_SHOW, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND, GA_ROOTOWNER, GW_HWNDPREV,
    GWL_EXSTYLE, GetAncestor, GetClassNameW, GetWindow, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, HWND_NOTOPMOST,
    HWND_TOPMOST, IsIconic, IsWindowVisible, OBJID_WINDOW, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE,
    SetWindowPos, KillTimer, SetTimer, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WS_EX_TOPMOST,
};

/// The blur's window class: it belongs under the overlay.
pub const BACKDROP_CLASS: &str = "VectorOverlayBackdrop";

thread_local! {
    /// Each overlay with its game.
    static PAIRS: RefCell<Vec<(isize, isize)>> = const { RefCell::new(Vec::new()) };
    static HOOKS: Cell<[isize; 3]> = const { Cell::new([0; 3]) };
    /// The pending re-seat: its timer and step.
    static SETTLE: Cell<(usize, usize)> = const { Cell::new((0, 0)) };
}

/// When to seat again after a focus change. A game raises itself on its own thread, which can
/// be a frame or more after the notice, and nothing reliably reports that raise.
const SETTLE_MS: [u32; 3] = [50, 200, 800];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Stay,
    /// Directly below this window.
    Under(isize),
    /// Top of the ordinary windows, from there or from below.
    Top,
    /// Out of the always-on-top band.
    Demote,
    /// Top of the always-on-top band.
    Topmost,
}

/// Where the overlay goes, given the windows above the game from nearest to furthest:
/// each with whether it is another program's in the way, and whether it is always on top.
fn slot(above: impl Iterator<Item = (isize, bool, bool)>, overlay: isize, overlay_topmost: bool, game_topmost: bool) -> Slot {
    for (w, in_the_way, topmost) in above {
        if w == overlay {
            return match (overlay_topmost, game_topmost) {
                (true, false) => Slot::Demote,
                (false, true) => Slot::Topmost,
                _ => Slot::Stay,
            };
        }
        if !in_the_way {
            continue;
        }
        return match (topmost && !game_topmost, overlay_topmost) {
            (false, _) => Slot::Under(w),
            (true, true) => Slot::Demote,
            (true, false) => Slot::Top,
        };
    }
    match (game_topmost, overlay_topmost) {
        (true, _) => Slot::Topmost,
        (false, true) => Slot::Demote,
        (false, false) => Slot::Top,
    }
}

fn hwnd(w: isize) -> HWND {
    HWND(w as *mut _)
}

fn topmost(w: isize) -> bool {
    // SAFETY: a read of window state.
    (unsafe { GetWindowLongW(hwnd(w), GWL_EXSTYLE) }) as u32 & WS_EX_TOPMOST.0 != 0
}

fn pid(w: isize) -> u32 {
    let mut pid = 0;
    // SAFETY: a read of window state.
    unsafe { GetWindowThreadProcessId(hwnd(w), Some(&mut pid)) };
    pid
}

fn root_owner(w: isize) -> isize {
    // SAFETY: a read of window state.
    unsafe { GetAncestor(hwnd(w), GA_ROOTOWNER) }.0 as isize
}

/// The windows above `w`, nearest first. Bounded, as the order can change mid-walk.
fn above(w: isize) -> impl Iterator<Item = isize> {
    // SAFETY: a read of the window order.
    let prev = |w: isize| unsafe { GetWindow(hwnd(w), GW_HWNDPREV) }.ok().map(|h| h.0 as isize).filter(|&h| h != 0);
    std::iter::successors(prev(w), move |&w| prev(w)).take(4096)
}

/// Whether `w` is seen over the game and is neither part of it nor of the overlay.
fn in_the_way(w: isize, game: isize, overlay: isize, area: &RECT) -> bool {
    // SAFETY: reads of window state into buffers of the sizes passed.
    unsafe {
        if !IsWindowVisible(hwnd(w)).as_bool() || IsIconic(hwnd(w)).as_bool() {
            return false;
        }
        let mut r = RECT::default();
        if GetWindowRect(hwnd(w), &mut r).is_err() || r.left >= area.right || r.right <= area.left || r.top >= area.bottom || r.bottom <= area.top {
            return false;
        }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(hwnd(w), DWMWA_CLOAKED, &mut cloaked as *mut u32 as *mut _, 4).is_ok() && cloaked != 0 {
            return false;
        }
        let root = root_owner(w);
        if root == root_owner(game) || root == overlay {
            return false;
        }
        // The game's own popups; a Mini App's game is Vector itself, whose other windows do count.
        let by = pid(w);
        if by == pid(game) && by != std::process::id() {
            return false;
        }
        let mut class = [0u16; 64];
        let n = GetClassNameW(hwnd(w), &mut class).max(0) as usize;
        !(by == std::process::id() && String::from_utf16_lossy(&class[..n]) == BACKDROP_CLASS)
    }
}

/// Puts `overlay` directly above `game`, under everything else that was over the game.
pub fn seat(game: isize, overlay: isize) {
    let mut area = RECT::default();
    // SAFETY: reads of window state.
    if unsafe { !IsWindowVisible(hwnd(overlay)).as_bool() || IsIconic(hwnd(game)).as_bool() || GetWindowRect(hwnd(game), &mut area).is_err() } {
        return;
    }
    let walk = above(game).map(|w| (w, w != overlay && in_the_way(w, game, overlay, &area), topmost(w)));
    let after: &[HWND] = match slot(walk, overlay, topmost(overlay), topmost(game)) {
        Slot::Stay => return,
        Slot::Under(w) => &[hwnd(w)],
        // A program in the background can't raise a window over the one in front with HWND_TOP.
        Slot::Top => &[HWND_TOPMOST, HWND_NOTOPMOST],
        Slot::Demote => &[HWND_NOTOPMOST],
        Slot::Topmost => &[HWND_TOPMOST],
    };
    for &after in after {
        // SAFETY: a reorder of this thread's own window.
        let _ = unsafe { SetWindowPos(hwnd(overlay), Some(after), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOOWNERZORDER) };
    }
}

fn seat_all() {
    let pairs = PAIRS.with(|p| p.borrow().clone());
    for (overlay, game) in pairs {
        seat(game, overlay);
    }
}

unsafe extern "system" fn on_order(_hook: HWINEVENTHOOK, event: u32, _hwnd: HWND, object: i32, child: i32, _thread: u32, _time: u32) {
    // Carets, menus' items and child controls raise the same events: only whole windows move.
    if event == EVENT_SYSTEM_FOREGROUND || (object == OBJID_WINDOW.0 && child == 0) {
        seat_all();
    }
    if event == EVENT_SYSTEM_FOREGROUND {
        settle(0);
    }
}

/// Arms step `step` of the re-seats, replacing any still pending.
fn settle(step: usize) {
    stop_settling();
    if let Some(&ms) = SETTLE_MS.get(step) {
        // SAFETY: a thread timer, run by this thread's message loop.
        let id = unsafe { SetTimer(None, 0, ms, Some(on_settle)) };
        SETTLE.with(|s| s.set((id, step)));
    }
}

fn stop_settling() {
    let (id, _) = SETTLE.with(|s| s.take());
    if id != 0 {
        // SAFETY: a timer this thread set.
        let _ = unsafe { KillTimer(None, id) };
    }
}

unsafe extern "system" fn on_settle(_hwnd: HWND, _msg: u32, id: usize, _time: u32) {
    let (pending, step) = SETTLE.with(|s| s.get());
    if id == pending {
        seat_all();
        settle(step + 1);
    }
}

/// Holds `overlay` above `game` from now until [`unwatch`]. Its thread must pump messages.
pub fn watch(game: isize, overlay: isize) {
    PAIRS.with(|p| {
        let mut p = p.borrow_mut();
        p.retain(|(o, _)| *o != overlay);
        p.push((overlay, game));
    });
    if HOOKS.with(|h| h.get()) == [0; 3] {
        let hook = |first, last, flags| {
            // SAFETY: out-of-context hooks, which load nothing into other processes.
            unsafe { SetWinEventHook(first, last, None, Some(on_order), 0, 0, flags) }.0 as isize
        };
        HOOKS.with(|h| {
            h.set([
                hook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, WINEVENT_OUTOFCONTEXT),
                // Our own reorders raise these too: skipping them keeps a move from answering itself.
                hook(EVENT_OBJECT_SHOW, EVENT_OBJECT_REORDER, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS),
                hook(EVENT_OBJECT_UNCLOAKED, EVENT_OBJECT_UNCLOAKED, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS),
            ])
        });
    }
}

pub fn unwatch(overlay: isize) {
    let empty = PAIRS.with(|p| {
        let mut p = p.borrow_mut();
        p.retain(|(o, _)| *o != overlay);
        p.is_empty()
    });
    if empty {
        stop_settling();
        for h in HOOKS.with(|h| h.replace([0; 3])) {
            if h != 0 {
                // SAFETY: a hook this thread set.
                let _ = unsafe { UnhookWinEvent(HWINEVENTHOOK(h as *mut _)) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, SW_SHOWNOACTIVATE, ShowWindow, WS_EX_TOOLWINDOW, WS_POPUP};
    use windows::core::w;

    #[test]
    fn the_overlay_goes_under_whatever_is_over_the_game() {
        const OVERLAY: isize = 9;
        let walk = |v: &[(isize, bool, bool)], overlay_topmost, game_topmost| slot(v.iter().copied(), OVERLAY, overlay_topmost, game_topmost);
        assert_eq!(walk(&[(OVERLAY, false, false), (5, true, false)], false, false), Slot::Stay);
        assert_eq!(walk(&[(3, false, false), (5, true, false), (OVERLAY, false, false)], false, false), Slot::Under(5));
        assert_eq!(walk(&[(5, true, false), (OVERLAY, false, true)], true, false), Slot::Under(5));
        assert_eq!(walk(&[(OVERLAY, false, true)], true, false), Slot::Demote);
        assert_eq!(walk(&[(7, true, true), (OVERLAY, false, true)], true, false), Slot::Demote);
        assert_eq!(walk(&[(7, true, true)], false, false), Slot::Top);
        assert_eq!(walk(&[], false, false), Slot::Top);
        assert_eq!(walk(&[], false, true), Slot::Topmost);
        assert_eq!(walk(&[(7, true, true), (OVERLAY, false, true)], true, true), Slot::Under(7));
    }

    /// A shown window far off every screen.
    fn window(x: i32, topmost: bool) -> isize {
        let ex = if topmost { WS_EX_TOOLWINDOW | WS_EX_TOPMOST } else { WS_EX_TOOLWINDOW };
        // SAFETY: a plain system-class window, destroyed by the test.
        unsafe {
            let w = CreateWindowExW(ex, w!("Static"), w!(""), WS_POPUP, x, -30000, 300, 300, None, None, None, None).expect("window");
            let _ = ShowWindow(w, SW_SHOWNOACTIVATE);
            w.0 as isize
        }
    }

    fn raise(w: isize) {
        for after in [HWND_TOPMOST, HWND_NOTOPMOST] {
            // SAFETY: the test's own window.
            unsafe { SetWindowPos(hwnd(w), Some(after), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE) }.expect("raise");
        }
    }

    fn order(game: isize, ours: &[isize]) -> Vec<isize> {
        above(game).filter(|w| ours.contains(w)).collect()
    }

    #[test]
    fn a_game_raising_itself_after_the_focus_notice_is_seated_again() {
        let game = window(-30000, false);
        let overlay = window(-30000, false);
        PAIRS.with(|p| p.borrow_mut().push((overlay, game)));
        seat(game, overlay);
        settle(0);
        raise(game);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while std::time::Instant::now() < until && SETTLE.with(|s| s.get().0) != 0 {
            let mut msg = MSG::default();
            // SAFETY: this thread's own message queue.
            while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
                unsafe { DispatchMessageW(&msg) };
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(order(game, &[overlay]), [overlay]);
        assert_eq!(SETTLE.with(|s| s.get().0), 0, "the re-seats end");
        unwatch(overlay);
        for w in [game, overlay] {
            // SAFETY: the test's own windows.
            let _ = unsafe { DestroyWindow(hwnd(w)) };
        }
    }

    #[test]
    fn a_window_between_the_game_and_its_overlay_ends_up_over_both() {
        let game = window(-30000, false);
        let overlay = window(-30000, true);
        let other = window(-30000, false);
        let aside = window(-20000, false);
        let ours = [overlay, other, aside];
        raise(other);
        raise(aside);
        seat(game, overlay);
        assert!(!topmost(overlay), "the overlay leaves the always-on-top band");
        assert_eq!(order(game, &ours), [overlay, other, aside]);
        // The overlay comes forward, as when it takes the keyboard.
        raise(overlay);
        seat(game, overlay);
        assert_eq!(order(game, &ours), [overlay, other, aside]);
        // The game raises itself over its overlay.
        raise(game);
        seat(game, overlay);
        assert_eq!(order(game, &ours).first(), Some(&overlay));
        for w in [game, overlay, other, aside] {
            // SAFETY: the test's own windows.
            let _ = unsafe { DestroyWindow(hwnd(w)) };
        }
    }
}

//! The notification-area icon: `Shell_NotifyIconW` on a hidden window of GPUI's thread, whose
//! messages GPUI's own loop dispatches.

use std::cell::RefCell;

use futures::channel::mpsc::UnboundedSender;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NOTIFYICON_VERSION_4, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconFromResourceEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyMenu, DestroyWindow, HICON,
    LR_DEFAULTCOLOR, MF_GRAYED, MF_SEPARATOR, MF_STRING, PostMessageW, RegisterClassW, RegisterWindowMessageW, SM_CXSMICON, SetForegroundWindow,
    TPM_BOTTOMALIGN, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenuEx, WINDOW_EX_STYLE, WM_APP, WM_CONTEXTMENU, WM_NULL,
    WM_SETTINGCHANGE, WNDCLASSW, WS_OVERLAPPED,
};
use windows::core::{PCWSTR, w};

use super::icon::{self, Ink};
use super::{Backend, Event, Look};

const CALLBACK: u32 = WM_APP + 0x51;
const ICON_ID: u32 = 1;
/// `NIN_SELECT` and `NIN_KEYSELECT` under `NOTIFYICON_VERSION_4`.
const NIN_SELECT: u32 = 0x0400;
const NIN_KEYSELECT: u32 = 0x0401;
const CMD_OPEN: usize = 1;
const CMD_QUIT: usize = 2;

struct Shared {
    hwnd: HWND,
    events: UnboundedSender<Event>,
    look: Option<Look>,
    icon: Option<HICON>,
    added: bool,
    taskbar_created: u32,
}

thread_local! {
    static SHARED: RefCell<Option<Shared>> = const { RefCell::new(None) };
}

struct Tray;

pub(super) fn create(events: UnboundedSender<Event>) -> Option<Box<dyn Backend>> {
    // SAFETY: plain Win32 on GPUI's thread; the window lives until the tray is dropped.
    unsafe {
        let instance = GetModuleHandleW(None).ok()?;
        let class = w!("VectorTrayWindow");
        let wc = WNDCLASSW { lpfnWndProc: Some(wnd_proc), hInstance: instance.into(), lpszClassName: class, ..Default::default() };
        // Registering twice fails harmlessly: the class from the first tray stays.
        RegisterClassW(&wc);
        // A top-level window, never shown: message-only windows miss Explorer's "TaskbarCreated".
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), class, w!(""), WS_OVERLAPPED, 0, 0, 0, 0, None, None, Some(instance.into()), None).ok()?;
        let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
        SHARED.with(|s| *s.borrow_mut() = Some(Shared { hwnd, events, look: None, icon: None, added: false, taskbar_created }));
    }
    Some(Box::new(Tray))
}

impl Backend for Tray {
    fn update(&mut self, look: &Look) {
        SHARED.with(|s| {
            if let Some(s) = s.borrow_mut().as_mut() {
                s.look = Some(look.clone());
                apply(s);
            }
        });
    }

    fn shown(&self) -> bool {
        SHARED.with(|s| s.borrow().as_ref().is_some_and(|s| s.added))
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        // At exit, thread-locals go in no set order: SHARED may be gone already, having
        // cleaned up after itself.
        let shared = SHARED.try_with(|s| s.borrow_mut().take()).ok().flatten();
        drop(shared);
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        // SAFETY: removing the icon and window this tray made, on their thread.
        unsafe {
            let data = base(self.hwnd);
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
            if let Some(icon) = self.icon {
                let _ = DestroyIcon(icon);
            }
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

fn base(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: ICON_ID, ..Default::default() }
}

/// Whether the taskbar is light, so a monochrome mark goes dark on it.
fn light_taskbar() -> bool {
    let mut value: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: a DWORD read into a DWORD-sized buffer.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut _),
            Some(&mut size),
        )
    };
    read.is_ok() && value == 1
}

/// Puts the look on the icon: added the first time (and after Explorer restarts), modified after.
fn apply(s: &mut Shared) {
    let Some(look) = s.look.as_ref() else { return };
    // SAFETY: Win32 on the tray window's thread; the icon handle is ours until replaced.
    unsafe {
        let px = GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem()).clamp(16, 64) as u32;
        let picture = icon::picture(Ink::of(look.style, light_taskbar()), look.unread > 0, px);
        let png = picture.png();
        let Ok(hicon) = CreateIconFromResourceEx(&png, true, 0x0003_0000, px as i32, px as i32, LR_DEFAULTCOLOR) else { return };
        let mut data = base(s.hwnd);
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
        data.uCallbackMessage = CALLBACK;
        data.hIcon = hicon;
        let tip = if look.unread_line.is_empty() { look.title.clone() } else { format!("{} · {}", look.title, look.unread_line) };
        for (slot, unit) in data.szTip.iter_mut().zip(tip.encode_utf16().take(127)) {
            *slot = unit;
        }
        if s.added {
            s.added = Shell_NotifyIconW(NIM_MODIFY, &data).as_bool();
        }
        if !s.added && Shell_NotifyIconW(NIM_ADD, &data).as_bool() {
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
            s.added = true;
        }
        if let Some(old) = s.icon.replace(hicon) {
            let _ = DestroyIcon(old);
        }
    }
}

fn send(event: Event) {
    let _ = SHARED.try_with(|s| {
        if let Some(s) = s.borrow().as_ref() {
            let _ = s.events.unbounded_send(event);
        }
    });
}

/// The context menu at the click, answered before it returns.
fn menu(hwnd: HWND, x: i32, y: i32) {
    let Some(look) = SHARED.try_with(|s| s.borrow().as_ref().and_then(|s| s.look.clone())).ok().flatten() else { return };
    let wide = |t: &str| t.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (unread, open, quit) = (wide(&look.unread_line), wide(&look.open), wide(&look.quit));
    // SAFETY: a menu made, tracked and destroyed within this call, on the window's thread.
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        if !look.unread_line.is_empty() {
            let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, PCWSTR(unread.as_ptr()));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        }
        let _ = AppendMenuW(menu, MF_STRING, CMD_OPEN, PCWSTR(open.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, CMD_QUIT, PCWSTR(quit.as_ptr()));
        // Foreground first, or the menu won't close when clicking elsewhere.
        let _ = SetForegroundWindow(hwnd);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN;
        let picked = TrackPopupMenuEx(menu, flags.0, x, y, hwnd, None).0 as usize;
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        match picked {
            CMD_OPEN => send(Event::Open),
            CMD_QUIT => send(Event::Quit),
            _ => {}
        }
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == CALLBACK {
        let event = (lparam.0 as u32) & 0xffff;
        match event {
            NIN_SELECT | NIN_KEYSELECT => send(Event::Activate),
            WM_CONTEXTMENU => {
                let x = (wparam.0 & 0xffff) as u16 as i16 as i32;
                let y = ((wparam.0 >> 16) & 0xffff) as u16 as i16 as i32;
                menu(hwnd, x, y);
            }
            _ => {}
        }
        return LRESULT(0);
    }
    // Messages can still arrive while the thread's locals are torn down at exit.
    let restarted = SHARED
        .try_with(|s| s.try_borrow().is_ok_and(|s| s.as_ref().is_some_and(|s| s.taskbar_created != 0 && msg == s.taskbar_created)))
        .unwrap_or(false);
    if restarted || msg == WM_SETTINGCHANGE {
        let _ = SHARED.try_with(|s| {
            if let Ok(mut s) = s.try_borrow_mut()
                && let Some(s) = s.as_mut()
            {
                if restarted {
                    s.added = false;
                }
                apply(s);
            }
        });
        return LRESULT(0);
    }
    // SAFETY: the default handling for everything else.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

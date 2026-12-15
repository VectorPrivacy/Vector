// No console: a tampered file is reported in a dialog, a silent run through its exit code.
#![cfg_attr(windows, windows_subsystem = "windows")]

//! The Vector setup file: this small program and, appended to it, Vector packed with its release
//! signature. It checks Vector against that signature, unpacks it to Temp and runs it with
//! `--setup`: Vector installs, repairs and removes itself.

use std::path::{Path, PathBuf};
use std::process::Command;

use vector_installer::{args, payload};

fn main() {
    std::process::exit(run());
}

fn run() -> i32 {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let silent = args::parse(&argv).silent;
    // Checking and unpacking take a few seconds: a window shows at once, where setup's will open.
    #[cfg(windows)]
    if !silent {
        return splash::over(move || {
            let code = prepare(&argv, false);
            splash::close();
            code
        });
    }
    prepare(&argv, silent)
}

fn prepare(argv: &[String], silent: bool) -> i32 {
    let Ok(file) = std::env::current_exe().and_then(std::fs::read) else {
        return 1;
    };
    let unpacked = payload::find(&file).and_then(|p| Ok((p.open(payload::trusted_key())?, p)));
    let (exe, payload) = match unpacked {
        Ok(found) => found,
        Err(_) => {
            if !silent {
                #[cfg(windows)]
                splash::close();
                warn_tampered();
            }
            return 2;
        }
    };
    let Some(dir) = workspace() else {
        return 1;
    };
    let code = launch(&dir, &exe, &payload, argv).unwrap_or(1);
    drop(exe);
    clean(&dir);
    code
}

/// A folder in Temp of its own. One fixed name, so Windows keeps one Prefetch entry for it.
fn workspace() -> Option<PathBuf> {
    let temp = std::env::temp_dir();
    let fixed = temp.join("vector-setup");
    let _ = std::fs::remove_dir_all(&fixed);
    if std::fs::create_dir(&fixed).is_ok() {
        return Some(fixed);
    }
    // Another setup is running from it.
    let spare = temp.join(format!("vector-setup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&spare);
    std::fs::create_dir(&spare).ok().map(|_| spare)
}

fn launch(dir: &Path, exe: &[u8], payload: &payload::Payload<'_>, argv: &[String]) -> Option<i32> {
    let app = dir.join(vector_installer::engine::APP_EXE);
    std::fs::write(&app, exe).ok()?;
    std::fs::write(dir.join(payload::SIG_FILE), payload.signature()).ok()?;
    std::fs::write(dir.join(payload::MANIFEST_FILE), serde_json::to_vec(&payload.manifest).ok()?).ok()?;
    // Held while Vector runs: nothing can swap the checked file for another.
    let _hold = hold(&app)?;
    // `/D=` stays last: the rest of the line is its path.
    let mut child = Command::new(&app).arg("--setup").args(argv).current_dir(dir).spawn().ok()?;
    #[cfg(windows)]
    splash::close_when_shown(&child);
    let status = child.wait().ok()?;
    Some(status.code().unwrap_or(1))
}

#[cfg(windows)]
fn hold(path: &Path) -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(path).ok()
}

#[cfg(not(windows))]
fn hold(path: &Path) -> Option<std::fs::File> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).ok()?;
    std::fs::File::open(path).ok()
}

/// Vector's file can stay open a while after it exits (an antivirus scan): retry for up to a minute.
fn clean(dir: &Path) {
    for _ in 0..120 {
        if std::fs::remove_dir_all(dir).is_ok() || !dir.exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
}

#[cfg(not(windows))]
fn warn_tampered() {
    let s = vector_installer::strings::ALL[0].1;
    eprintln!("{}\n{}", s.tampered, s.tampered_sub);
}

#[cfg(windows)]
fn warn_tampered() {
    use windows::Win32::UI::Controls::{
        TASKDIALOG_BUTTON, TASKDIALOGCONFIG, TD_ERROR_ICON, TDCBF_CLOSE_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION, TDF_RTL_LAYOUT,
        TaskDialogIndirect,
    };
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{PCWSTR, w};

    let (code, s) = vector_installer::strings::ALL[vector_installer::strings::for_locale(&vector_installer::sys::locale_tag())];
    let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (title, main, body, download) = (wide("Vector Setup"), wide(s.tampered), wide(s.tampered_sub), wide(s.download));
    const DOWNLOAD: i32 = 100;
    let buttons = [TASKDIALOG_BUTTON { nButtonID: DOWNLOAD, pszButtonText: PCWSTR(download.as_ptr()) }];
    let mut flags = TDF_ALLOW_DIALOG_CANCELLATION;
    if matches!(code, "ar" | "fa" | "he" | "ur") {
        flags |= TDF_RTL_LAYOUT;
    }
    let mut config = TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        dwFlags: flags,
        dwCommonButtons: TDCBF_CLOSE_BUTTON,
        pszWindowTitle: PCWSTR(title.as_ptr()),
        pszMainInstruction: PCWSTR(main.as_ptr()),
        pszContent: PCWSTR(body.as_ptr()),
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: DOWNLOAD,
        ..Default::default()
    };
    config.Anonymous1.pszMainIcon = TD_ERROR_ICON;
    let mut pressed = 0;
    unsafe {
        if TaskDialogIndirect(&config, Some(&mut pressed), None, None).is_ok() && pressed == DOWNLOAD {
            ShellExecuteW(None, w!("open"), w!("https://vectorapp.io"), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
        }
    }
}

/// A plain window the size and colour of setup's, with Vector's icon, until setup's own shows.
#[cfg(windows)]
mod splash {
    use std::os::windows::io::AsRawHandle;
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

    use windows::Win32::Foundation::{COLORREF, HANDLE, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};
    use windows::Win32::Graphics::Gdi::{BeginPaint, CreateSolidBrush, EndPaint, FillRect, PAINTSTRUCT};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::HiDpi::GetDpiForSystem;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{PCWSTR, w};

    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    static DONE: AtomicBool = AtomicBool::new(false);
    /// setup's window, in logical pixels.
    const W: i32 = 720;
    const H: i32 = 480;
    const ICON: i32 = 96;
    const BG: u32 = 0x090909;

    /// Runs `work` on a thread while the splash shows; its result.
    pub fn over(work: impl FnOnce() -> i32 + Send + 'static) -> i32 {
        let worker = std::thread::spawn(work);
        unsafe { show() };
        worker.join().unwrap_or(1)
    }

    pub fn close() {
        DONE.store(true, Ordering::SeqCst);
        let hwnd = WINDOW.swap(0, Ordering::SeqCst);
        if hwnd != 0 {
            unsafe {
                let _ = PostMessageW(Some(HWND(hwnd as _)), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }

    /// Closes once `child` is ready for input, which is when its window is up.
    pub fn close_when_shown(child: &std::process::Child) {
        unsafe {
            windows::Win32::System::Threading::WaitForInputIdle(HANDLE(child.as_raw_handle()), 15_000);
        }
        // The first frame lands a moment after the window is idle.
        std::thread::sleep(std::time::Duration::from_millis(150));
        close();
    }

    unsafe fn show() {
        unsafe {
            let instance = GetModuleHandleW(None).unwrap_or_default();
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance.into(),
                lpszClassName: w!("VectorSetupSplash"),
                hCursor: LoadCursorW(None, IDC_APPSTARTING).unwrap_or_default(),
                ..Default::default()
            };
            RegisterClassW(&class);
            let scale = GetDpiForSystem() as i32;
            let (w, h) = (W * scale / 96, H * scale / 96);
            // Centred on the work area, as GPUI centres setup's window.
            let mut work = RECT::default();
            let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut work as *mut RECT as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
            let (sw, sh) = (work.right - work.left, work.bottom - work.top);
            let Ok(hwnd) = CreateWindowExW(
                WS_EX_APPWINDOW,
                w!("VectorSetupSplash"),
                w!("Vector Setup"),
                WS_POPUP | WS_VISIBLE,
                work.left + (sw - w) / 2,
                // GPUI centres the frame with its 8 px of resize border below the client area.
                work.top + (sh - h - 8 * scale / 96) / 2,
                w,
                h,
                None,
                None,
                Some(instance.into()),
                None,
            ) else {
                return;
            };
            let round = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as _, size_of_val(&round) as u32);
            WINDOW.store(hwnd.0 as isize, Ordering::SeqCst);
            // The work may have finished before the window existed.
            if DONE.load(Ordering::SeqCst) {
                close();
            }
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        unsafe {
            match msg {
                WM_PAINT => {
                    let mut ps = PAINTSTRUCT::default();
                    let dc = BeginPaint(hwnd, &mut ps);
                    let mut rect = RECT::default();
                    let _ = GetClientRect(hwnd, &mut rect);
                    // COLORREF is 0x00BBGGRR.
                    let bgr = ((BG & 0xff) << 16) | (BG & 0xff00) | ((BG >> 16) & 0xff);
                    let brush = CreateSolidBrush(COLORREF(bgr));
                    FillRect(dc, &rect, brush);
                    let scale = GetDpiForSystem() as i32;
                    let size = ICON * scale / 96;
                    let instance = GetModuleHandleW(None).unwrap_or_default();
                    if let Ok(icon) = LoadImageW(Some(instance.into()), PCWSTR(1 as _), IMAGE_ICON, size, size, LR_DEFAULTCOLOR) {
                        let _ = DrawIconEx(dc, (rect.right - size) / 2, (rect.bottom - size) / 2, HICON(icon.0), size, size, 0, None, DI_NORMAL);
                    }
                    let _ = EndPaint(hwnd, &ps);
                    LRESULT(0)
                }
                // Not closable by hand: setup's own window takes over in a moment.
                WM_CLOSE => {
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
                WM_DESTROY => {
                    PostQuitMessage(0);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wp, lp),
            }
        }
    }
}

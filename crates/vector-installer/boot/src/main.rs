// No console: a tampered file is reported in a dialog, a silent run through its exit code.
#![cfg_attr(windows, windows_subsystem = "windows")]

//! The Vector setup file: this small program and, appended to it, Vector packed with its release
//! signature. It checks Vector against that signature, unpacks it to Temp and runs it with
//! `--setup`: Vector installs, repairs and removes itself.

use std::path::{Path, PathBuf};
#[cfg(not(windows))]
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
    let unpacked = payload::find(&file).and_then(|p| {
        progress::TOTAL.store(p.manifest.exe_len, std::sync::atomic::Ordering::Relaxed);
        Ok((p.open_counting(payload::trusted_key(), &progress::DONE)?, p))
    });
    progress::set(progress::Phase::Writing);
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
    progress::set(progress::Phase::Opening);
    run_setup(dir, &app, argv)
}

#[cfg(not(windows))]
fn run_setup(dir: &Path, app: &Path, argv: &[String]) -> Option<i32> {
    let status = Command::new(app).arg("--setup").args(argv).current_dir(dir).status().ok()?;
    Some(status.code().unwrap_or(1))
}

/// Runs setup with the busy cursor off: the splash already shows that something is happening.
#[cfg(windows)]
fn run_setup(dir: &Path, app: &Path, argv: &[String]) -> Option<i32> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::*;
    use windows::core::{HSTRING, PWSTR};

    // `/D=` stays last: the rest of the line is its path.
    let mut line = quote(&app.to_string_lossy());
    for arg in std::iter::once("--setup").chain(argv.iter().map(String::as_str)) {
        line.push(' ');
        line.push_str(&quote(arg));
    }
    let mut wide: Vec<u16> = line.encode_utf16().chain([0]).collect();
    let startup = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, dwFlags: STARTF_FORCEOFFFEEDBACK, ..Default::default() };
    let mut info = PROCESS_INFORMATION::default();
    unsafe {
        CreateProcessW(
            &HSTRING::from(app.as_os_str()),
            Some(PWSTR(wide.as_mut_ptr())),
            None,
            None,
            false,
            PROCESS_CREATION_FLAGS(0),
            None,
            &HSTRING::from(dir.as_os_str()),
            &startup,
            &mut info,
        )
        .ok()?;
        let _ = CloseHandle(info.hThread);
        splash::fade_when_shown(info.hProcess);
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 1u32;
        let _ = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        Some(code as i32)
    }
}

/// One argument as the C runtime reads it back.
#[cfg(windows)]
fn quote(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '"']) {
        return arg.to_string();
    }
    let mut out = String::from('"');
    let mut slashes = 0;
    for c in arg.chars() {
        if c == '"' {
            out.extend(std::iter::repeat_n('\\', slashes + 1));
        }
        slashes = if c == '\\' { slashes + 1 } else { 0 };
        out.push(c);
    }
    out.extend(std::iter::repeat_n('\\', slashes));
    out.push('"');
    out
}

/// What the splash shows: how much of Vector is unpacked, and which step is running.
mod progress {
    use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

    pub static DONE: AtomicU64 = AtomicU64::new(0);
    pub static TOTAL: AtomicU64 = AtomicU64::new(0);
    static PHASE: AtomicU8 = AtomicU8::new(0);

    #[derive(Clone, Copy, PartialEq)]
    pub enum Phase {
        Unpacking,
        Writing,
        Opening,
    }

    pub fn set(phase: Phase) {
        PHASE.store(phase as u8, Ordering::Relaxed);
    }

    pub fn phase() -> Phase {
        match PHASE.load(Ordering::Relaxed) {
            0 => Phase::Unpacking,
            1 => Phase::Writing,
            _ => Phase::Opening,
        }
    }

    /// The bar's goal, 0 to 1: unpacking fills most of it, writing and opening the rest.
    #[allow(dead_code)]
    pub fn goal() -> f32 {
        let total = TOTAL.load(Ordering::Relaxed).max(1) as f32;
        match phase() {
            Phase::Unpacking => 0.85 * (DONE.load(Ordering::Relaxed) as f32 / total).min(1.0),
            Phase::Writing => 0.95,
            Phase::Opening => 1.0,
        }
    }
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

/// A window the size and colour of setup's, where setup's will open: Vector's icon, a progress
/// bar and what is happening. It fades out over setup's window once that is up.
#[cfg(windows)]
mod splash {
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

    use windows::Win32::Foundation::{COLORREF, HANDLE, HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute};
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::HiDpi::GetDpiForSystem;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{PCWSTR, w};

    use super::progress::{self, Phase};

    static WINDOW: AtomicIsize = AtomicIsize::new(0);
    static DONE: AtomicBool = AtomicBool::new(false);
    /// setup's window, in logical pixels.
    const W: i32 = 720;
    const H: i32 = 480;
    const ICON: i32 = 88;
    const BAR_W: i32 = 200;
    const BAR_H: i32 = 4;
    const BG: u32 = 0x090909;
    const TRACK: u32 = 0x1e1e1e;
    const ACCENT: u32 = 0x59fcb3;
    const MUTED: u32 = 0x8a8a8a;
    const TICK: usize = 1;
    const FRAME_MS: u32 = 16;
    const FADE_MS: f32 = 220.0;
    /// Posted by the worker: setup's window is up, start fading.
    const WM_FADE: u32 = WM_APP + 1;

    struct View {
        shown: f32,
        fade_from: Option<std::time::Instant>,
        unpacking: Vec<u16>,
        opening: Vec<u16>,
        rtl: bool,
    }

    thread_local! {
        static VIEW: std::cell::RefCell<View> = const { std::cell::RefCell::new(View { shown: 0.0, fade_from: None, unpacking: Vec::new(), opening: Vec::new(), rtl: false }) };
    }

    /// Runs `work` on a thread while the splash shows; its result.
    pub fn over(work: impl FnOnce() -> i32 + Send + 'static) -> i32 {
        let worker = std::thread::spawn(work);
        unsafe { show() };
        worker.join().unwrap_or(1)
    }

    /// Closes at once: nothing comes after it (a refusal, or setup failed to start).
    pub fn close() {
        DONE.store(true, Ordering::SeqCst);
        let hwnd = WINDOW.swap(0, Ordering::SeqCst);
        if hwnd != 0 {
            unsafe {
                let _ = PostMessageW(Some(HWND(hwnd as _)), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
    }

    /// Once `process` is ready for input, which is when its window is up, fades out over it.
    pub fn fade_when_shown(process: HANDLE) {
        let hwnd = WINDOW.load(Ordering::SeqCst);
        if hwnd != 0 {
            unsafe {
                // Above setup's window as it opens, so the fade reveals it.
                let _ = SetWindowPos(HWND(hwnd as _), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
        let raw = process.0 as isize;
        std::thread::spawn(move || {
            let process = HANDLE(raw as _);
            unsafe {
                windows::Win32::System::Threading::WaitForInputIdle(process, 15_000);
            }
            // The first frame lands a moment after the window is idle.
            std::thread::sleep(std::time::Duration::from_millis(120));
            let hwnd = WINDOW.load(Ordering::SeqCst);
            if hwnd != 0 {
                unsafe {
                    let _ = PostMessageW(Some(HWND(hwnd as _)), WM_FADE, WPARAM(0), LPARAM(0));
                }
            }
        });
    }

    fn scale() -> i32 {
        unsafe { GetDpiForSystem() as i32 }
    }

    fn px(v: i32) -> i32 {
        v * scale() / 96
    }

    /// COLORREF is 0x00BBGGRR.
    fn colour(rgb: u32) -> COLORREF {
        COLORREF(((rgb & 0xff) << 16) | (rgb & 0xff00) | ((rgb >> 16) & 0xff))
    }

    unsafe fn show() {
        unsafe {
            let tag = vector_installer::sys::locale_tag();
            let (code, s) = vector_installer::strings::ALL[vector_installer::strings::for_locale(&tag)];
            VIEW.with_borrow_mut(|v| {
                v.unpacking = s.unpacking.encode_utf16().collect();
                v.opening = s.opening.encode_utf16().collect();
                v.rtl = vector_installer::strings::is_rtl(code);
            });
            let instance = GetModuleHandleW(None).unwrap_or_default();
            let class = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hInstance: instance.into(),
                lpszClassName: w!("VectorSetupSplash"),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                hIcon: LoadIconW(Some(instance.into()), PCWSTR(1 as _)).unwrap_or_default(),
                ..Default::default()
            };
            RegisterClassW(&class);
            let (w, h) = (px(W), px(H));
            // Centred on the work area, as GPUI centres setup's window.
            let mut work = RECT::default();
            let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut work as *mut RECT as _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
            let (sw, sh) = (work.right - work.left, work.bottom - work.top);
            let Ok(hwnd) = CreateWindowExW(
                WS_EX_APPWINDOW | WS_EX_LAYERED,
                w!("VectorSetupSplash"),
                w!("Vector Setup"),
                WS_POPUP,
                work.left + (sw - w) / 2,
                // GPUI centres the frame with its 8 px of resize border below the client area.
                work.top + (sh - h - px(8)) / 2,
                w,
                h,
                None,
                None,
                Some(instance.into()),
                None,
            ) else {
                return;
            };
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
            let round = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as _, size_of_val(&round) as u32);
            let _ = ShowWindow(hwnd, SW_SHOW);
            WINDOW.store(hwnd.0 as isize, Ordering::SeqCst);
            // The work may have finished before the window existed.
            if DONE.load(Ordering::SeqCst) {
                close();
            }
            SetTimer(Some(hwnd), TICK, FRAME_MS, None);
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }

    unsafe fn paint(hwnd: HWND) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let screen = BeginPaint(hwnd, &mut ps);
            let mut rect = RECT::default();
            let _ = GetClientRect(hwnd, &mut rect);
            let (w, h) = (rect.right, rect.bottom);
            // Drawn off screen, then copied in one go: no flicker as the bar moves.
            let dc = CreateCompatibleDC(Some(screen));
            let bitmap = CreateCompatibleBitmap(screen, w, h);
            let old_bitmap = SelectObject(dc, bitmap.into());
            fill(dc, &rect, BG);

            let size = px(ICON);
            let bar = (px(BAR_W), px(BAR_H));
            let gap = (px(34), px(16));
            let text_h = px(18);
            let block = size + gap.0 + bar.1 + gap.1 + text_h;
            let top = (h - block) / 2;
            let instance = GetModuleHandleW(None).unwrap_or_default();
            if let Ok(icon) = LoadImageW(Some(instance.into()), PCWSTR(1 as _), IMAGE_ICON, size, size, LR_DEFAULTCOLOR) {
                let _ = DrawIconEx(dc, (w - size) / 2, top, HICON(icon.0), size, size, 0, None, DI_NORMAL);
                let _ = DestroyIcon(HICON(icon.0));
            }

            let (shown, label, rtl) = VIEW.with_borrow(|v| {
                let label = if progress::phase() == Phase::Opening { v.opening.clone() } else { v.unpacking.clone() };
                (v.shown, label, v.rtl)
            });
            let bar_top = top + size + gap.0;
            let left = (w - bar.0) / 2;
            rounded(dc, RECT { left, top: bar_top, right: left + bar.0, bottom: bar_top + bar.1 }, TRACK);
            let filled = ((bar.0 as f32) * shown).round() as i32;
            if filled > 0 {
                // Fills from the reading side.
                let r = if rtl {
                    RECT { left: left + bar.0 - filled, top: bar_top, right: left + bar.0, bottom: bar_top + bar.1 }
                } else {
                    RECT { left, top: bar_top, right: left + filled, bottom: bar_top + bar.1 }
                };
                rounded(dc, r, ACCENT);
            }

            let font = CreateFontW(
                -px(13),
                0,
                0,
                0,
                FW_NORMAL.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                DEFAULT_PITCH.0 as u32,
                w!("Segoe UI"),
            );
            let old_font = SelectObject(dc, font.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, colour(MUTED));
            let mut text_rect = RECT { left: 0, top: bar_top + bar.1 + gap.1, right: w, bottom: bar_top + bar.1 + gap.1 + text_h };
            let mut label = label;
            let mut flags = DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX;
            if rtl {
                flags |= DT_RTLREADING;
            }
            DrawTextW(dc, &mut label, &mut text_rect, flags);
            SelectObject(dc, old_font);
            let _ = DeleteObject(font.into());

            let _ = BitBlt(screen, 0, 0, w, h, Some(dc), 0, 0, SRCCOPY);
            SelectObject(dc, old_bitmap);
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(dc);
            let _ = EndPaint(hwnd, &ps);
        }
    }

    unsafe fn fill(dc: HDC, rect: &RECT, rgb: u32) {
        unsafe {
            let brush = CreateSolidBrush(colour(rgb));
            FillRect(dc, rect, brush);
            let _ = DeleteObject(brush.into());
        }
    }

    /// A bar with round ends.
    unsafe fn rounded(dc: HDC, r: RECT, rgb: u32) {
        unsafe {
            let brush = CreateSolidBrush(colour(rgb));
            let old_brush = SelectObject(dc, brush.into());
            let old_pen = SelectObject(dc, GetStockObject(NULL_PEN));
            let d = r.bottom - r.top;
            let _ = RoundRect(dc, r.left, r.top, r.right + 1, r.bottom + 1, d, d);
            SelectObject(dc, old_pen);
            SelectObject(dc, old_brush);
            let _ = DeleteObject(brush.into());
        }
    }

    /// One frame: the bar eases toward the work's progress; a fade steps the window's alpha.
    unsafe fn tick(hwnd: HWND) {
        unsafe {
            let goal = progress::goal();
            let (moved, fade) = VIEW.with_borrow_mut(|v| {
                let before = v.shown;
                v.shown += (goal - v.shown) * 0.22;
                if (goal - v.shown).abs() < 0.001 {
                    v.shown = goal;
                }
                (((v.shown - before) * px(BAR_W) as f32).abs() >= 0.5 || v.shown != before, v.fade_from)
            });
            if moved {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            if let Some(from) = fade {
                let t = (from.elapsed().as_secs_f32() * 1000.0 / FADE_MS).min(1.0);
                // Ease out: quick at first, settling into setup's window.
                let alpha = 1.0 - (1.0 - (1.0 - t).powi(3));
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), (alpha * 255.0).round() as u8, LWA_ALPHA);
                if t >= 1.0 {
                    let _ = DestroyWindow(hwnd);
                }
            }
        }
    }

    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        unsafe {
            match msg {
                WM_PAINT => {
                    paint(hwnd);
                    LRESULT(0)
                }
                WM_ERASEBKGND => LRESULT(1),
                WM_TIMER => {
                    tick(hwnd);
                    LRESULT(0)
                }
                WM_FADE => {
                    VIEW.with_borrow_mut(|v| {
                        v.shown = 1.0;
                        v.fade_from.get_or_insert_with(std::time::Instant::now);
                    });
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    LRESULT(0)
                }
                // Not closable by hand: setup's own window takes over in a moment.
                WM_CLOSE => {
                    let _ = DestroyWindow(hwnd);
                    LRESULT(0)
                }
                WM_DESTROY => {
                    WINDOW.store(0, Ordering::SeqCst);
                    PostQuitMessage(0);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, msg, wp, lp),
            }
        }
    }
}

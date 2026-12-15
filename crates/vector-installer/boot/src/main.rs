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
    let Ok(file) = std::env::current_exe().and_then(std::fs::read) else {
        return 1;
    };
    let unpacked = payload::find(&file).and_then(|p| Ok((p.open(payload::trusted_key())?, p)));
    let (exe, payload) = match unpacked {
        Ok(found) => found,
        Err(_) => {
            if !silent {
                warn_tampered();
            }
            return 2;
        }
    };
    let Some(dir) = workspace() else {
        return 1;
    };
    let code = launch(&dir, &exe, &payload, &argv).unwrap_or(1);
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
    let status = Command::new(&app).arg("--setup").args(argv).current_dir(dir).status().ok()?;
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

/// Vector may still be letting go of its file for a moment after it exits.
fn clean(dir: &Path) {
    for _ in 0..20 {
        if std::fs::remove_dir_all(dir).is_ok() || !dir.exists() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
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
        TASKDIALOG_BUTTON, TASKDIALOGCONFIG, TDCBF_CLOSE_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION, TDF_RTL_LAYOUT,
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
    // TD_ERROR_ICON is MAKEINTRESOURCE(-2).
    config.Anonymous1.pszMainIcon = PCWSTR(usize::MAX.wrapping_sub(1) as *const u16);
    let mut pressed = 0;
    unsafe {
        if TaskDialogIndirect(&config, Some(&mut pressed), None, None).is_ok() && pressed == DOWNLOAD {
            ShellExecuteW(None, w!("open"), w!("https://vectorapp.io"), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
        }
    }
}

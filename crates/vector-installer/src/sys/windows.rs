//! The real Windows: per-user folders, HKCU keys and shell links, exactly where the Tauri NSIS
//! installer put them, so an install from either replaces the other in place.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, IPersistFile};
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE, QueryFullProcessImageNameW, TerminateProcess,
    WaitForSingleObject,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_Programs, FOLDERID_RoamingAppData, IShellLinkW, KF_FLAG_DEFAULT, SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify,
    SHGetKnownFolderPath, ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::core::{BOOL, GUID, HSTRING, Interface, PWSTR};
use windows_registry::CURRENT_USER;

use super::{AUMID, DATA_ID, IMAGE_CACHES, Survey};
use crate::engine::{APP_EXE, Host, OLD_UNINSTALLER, Result};
use crate::plan::Existing;

const PRODUCT: &str = "Vector";
/// Shown as the publisher in Apps & Features; Vector.exe's file details carry the same name.
const PUBLISHER: &str = "Vector Privacy";
const PRODUCT_KEY: &str = r"Software\vectorapp\Vector";
const MANUFACTURER_KEY: &str = r"Software\vectorapp";
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Vector";
const LINK_KEY: &str = r"Software\Classes\vector";
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const TOAST_ARG: &str = "-ToastActivated";
/// PKEY_AppUserModel_ID.
const PKEY_AUMID: windows::Win32::Foundation::PROPERTYKEY =
    windows::Win32::Foundation::PROPERTYKEY { fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3), pid: 5 };

pub fn survey(app: Option<crate::payload::Bundle>) -> Survey {
    Survey {
        host: Arc::new(Win),
        app,
        key: crate::payload::trusted_key(),
        shown_size: None,
        existing: existing(),
        default_dir: default_dir(),
        locale: sys_locale_tag(),
    }
}

pub fn sys_locale_tag() -> String {
    use windows::Win32::Globalization::GetUserDefaultLocaleName;
    let mut buf = [0u16; 85];
    let n = unsafe { GetUserDefaultLocaleName(&mut buf) };
    if n > 1 { String::from_utf16_lossy(&buf[..n as usize - 1]) } else { "en-GB".into() }
}

pub fn data_dirs() -> Vec<PathBuf> {
    [&FOLDERID_RoamingAppData, &FOLDERID_LocalAppData].into_iter().filter_map(known).map(|d| d.join(DATA_ID)).collect()
}

fn known(id: &GUID) -> Option<PathBuf> {
    unsafe {
        let p: PWSTR = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let out = PathBuf::from(OsString::from_wide(p.as_wide()));
        CoTaskMemFree(Some(p.0 as *const _));
        Some(out)
    }
}

fn unquote(s: &str) -> &str {
    s.trim().trim_matches('"')
}

/// Where Vector lives and what version, from the keys our per-user installers leave.
fn per_user() -> Option<Existing> {
    let product = CURRENT_USER.open(PRODUCT_KEY).ok().and_then(|k| k.get_string("").ok());
    let uninstall = CURRENT_USER.open(UNINSTALL_KEY).ok();
    let dir = product
        .or_else(|| uninstall.as_ref().and_then(|k| k.get_string("InstallLocation").ok()))
        .or_else(|| uninstall.as_ref().and_then(|k| k.get_string("").ok()))
        .map(|d| unquote(&d).to_string())
        .filter(|d| !d.is_empty())?;
    let version = uninstall.as_ref().and_then(|k| k.get_string("DisplayVersion").ok()).unwrap_or_default();
    let exe = Path::new(&dir).join(APP_EXE);
    let exe_intact = std::fs::File::open(&exe)
        .and_then(|mut f| {
            use std::io::Read;
            let mut head = [0u8; 2];
            f.read_exact(&mut head)?;
            Ok(&head == b"MZ" && f.metadata()?.len() > 1024 * 1024)
        })
        .unwrap_or(false);
    Some(Existing { dir, version, exe_intact, msi: None })
}

/// What is installed: our per-user copy, a Windows Installer copy (installed for every user, out
/// of reach of a per-user install), or both. An .msi copy alone is updated by installing here.
fn existing() -> Option<Existing> {
    let msi = installed_msi();
    match (per_user(), msi) {
        (Some(e), msi) => Some(Existing { msi: msi.map(|m| m.code), ..e }),
        (None, Some(m)) => Some(Existing {
            dir: default_dir().display().to_string(),
            version: m.version,
            exe_intact: true,
            msi: Some(m.code),
        }),
        (None, None) => None,
    }
}

fn default_dir() -> PathBuf {
    known(&FOLDERID_LocalAppData).map(|d| d.join(PRODUCT)).unwrap_or_else(|| PathBuf::from(r"C:\Vector"))
}

struct Msi {
    code: String,
    version: String,
}

/// A Vector the .msi put in: its Apps & Features entry is keyed by product code.
fn installed_msi() -> Option<Msi> {
    const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
    const UNINSTALL_32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
    let roots = [(windows_registry::LOCAL_MACHINE, UNINSTALL), (windows_registry::LOCAL_MACHINE, UNINSTALL_32), (CURRENT_USER, UNINSTALL)];
    roots.into_iter().find_map(|(root, path)| {
        let list = root.open(path).ok()?;
        let names: Vec<String> = list.keys().ok()?.collect();
        names.into_iter().filter(|n| n.starts_with('{')).find_map(|code| {
            let k = list.open(&code).ok()?;
            let ours = k.get_string("DisplayName").ok().as_deref() == Some(PRODUCT)
                && k.get_u32("WindowsInstaller").ok() == Some(1)
                && k.get_string("Publisher").ok().is_none_or(|p| p.eq_ignore_ascii_case("vectorapp") || p == PUBLISHER);
            ours.then(|| Msi { version: k.get_string("DisplayVersion").unwrap_or_default(), code })
        })
    })
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase().replace('/', "\\") == b.to_string_lossy().to_lowercase().replace('/', "\\")
}

pub fn installed_by(dir: &Path) -> Option<super::Installer> {
    // Short names and junctions spell one folder several ways.
    let real = |p: &str| std::fs::canonicalize(unquote(p)).map_or_else(|_| p.to_string(), |c| c.display().to_string());
    let record = |name: &str| get(PRODUCT_KEY, name).map(|p| real(&p));
    let program_files = ["ProgramW6432", "ProgramFiles"].iter().filter_map(std::env::var_os).any(|p| dir.starts_with(p));
    super::installer_of(&real(&dir.display().to_string()), record("").as_deref(), record("InstallDir").as_deref(), program_files)
}

/// Processes whose image is `exe`.
fn processes_of(exe: &Path) -> Vec<(u32, HANDLE)> {
    let mut out = Vec::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snap, &mut entry).is_ok();
        while ok {
            let len = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
            if name.eq_ignore_ascii_case(APP_EXE) {
                if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE | PROCESS_SYNCHRONIZE, false, entry.th32ProcessID) {
                    let mut buf = [0u16; 1024];
                    let mut n = buf.len() as u32;
                    let ours = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n).is_ok()
                        && same_path(Path::new(&String::from_utf16_lossy(&buf[..n as usize])), exe);
                    if ours {
                        out.push((entry.th32ProcessID, h));
                    } else {
                        let _ = CloseHandle(h);
                    }
                }
            }
            ok = Process32NextW(snap, &mut entry).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    out
}

unsafe extern "system" fn close_windows_of(hwnd: HWND, pid: LPARAM) -> BOOL {
    let mut owner = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut owner));
        if owner == pid.0 as u32 {
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    BOOL(1)
}

/// Writes `bytes` to `path` through a sibling file, so a failed write leaves the old file whole
/// and an open copy of the old one (which can be renamed but not replaced) is moved aside.
fn replace_file(path: &Path, bytes: &[u8], progress: &mut dyn FnMut(u64)) -> Result<()> {
    use std::io::Write;
    let fresh = path.with_extension("exe.new");
    let old = path.with_extension("exe.old");
    {
        let mut f = std::fs::File::create(&fresh).map_err(|e| format!("create {}: {e}", fresh.display()))?;
        for (i, chunk) in bytes.chunks(1 << 20).enumerate() {
            f.write_all(chunk).map_err(|e| format!("write {}: {e}", fresh.display()))?;
            progress(((i << 20) + chunk.len()) as u64);
        }
        f.sync_all().map_err(|e| format!("flush {}: {e}", fresh.display()))?;
    }
    let _ = std::fs::remove_file(&old);
    // The copy being replaced may still be closing; a running exe can be renamed, so this
    // mostly waits on antivirus scans holding it.
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let moved = if path.exists() { std::fs::rename(path, &old) } else { Ok(()) };
        match moved.and_then(|()| std::fs::rename(&fresh, path)) {
            Ok(()) => break,
            Err(e) if Instant::now() < deadline => {
                let _ = e;
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(e) => {
                if !path.exists() && old.exists() {
                    let _ = std::fs::rename(&old, path);
                }
                let _ = std::fs::remove_file(&fresh);
                return Err(format!("replace {}: {e}", path.display()));
            }
        }
    }
    // Still in use when the old copy is running: the next install sweeps it.
    let _ = std::fs::remove_file(&old);
    Ok(())
}

fn set(key: &str, name: &str, value: &str) -> Result<()> {
    CURRENT_USER.create(key).and_then(|k| k.set_string(name, value)).map_err(|e| format!("{key}: {e}"))
}

fn set_u32(key: &str, name: &str, value: u32) -> Result<()> {
    CURRENT_USER.create(key).and_then(|k| k.set_u32(name, value)).map_err(|e| format!("{key}: {e}"))
}

fn get(key: &str, name: &str) -> Option<String> {
    CURRENT_USER.open(key).ok()?.get_string(name).ok()
}

fn com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

/// A shell link to `exe` that carries the app's identity, so the taskbar and toasts group
/// under it.
fn make_link(link: &Path, exe: &Path) -> Result<()> {
    com();
    unsafe {
        let sl: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(|e| format!("shell link: {e}"))?;
        sl.SetPath(&HSTRING::from(exe.as_os_str())).map_err(|e| e.to_string())?;
        if let Some(dir) = exe.parent() {
            sl.SetWorkingDirectory(&HSTRING::from(dir.as_os_str())).map_err(|e| e.to_string())?;
        }
        sl.SetIconLocation(&HSTRING::from(exe.as_os_str()), 0).map_err(|e| e.to_string())?;
        sl.SetDescription(&HSTRING::from("Private messaging, calls and games")).map_err(|e| e.to_string())?;
        let store: IPropertyStore = sl.cast().map_err(|e| e.to_string())?;
        store.SetValue(&PKEY_AUMID, &PROPVARIANT::from(AUMID)).map_err(|e| e.to_string())?;
        store.Commit().map_err(|e| e.to_string())?;
        let file: IPersistFile = sl.cast().map_err(|e| e.to_string())?;
        if let Some(parent) = link.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        file.Save(&HSTRING::from(link.as_os_str()), true).map_err(|e| format!("save {}: {e}", link.display()))?;
    }
    Ok(())
}

fn start_menu_link() -> Option<PathBuf> {
    known(&FOLDERID_Programs).map(|d| d.join(format!("{PRODUCT}.lnk")))
}

fn desktop_link() -> Option<PathBuf> {
    known(&FOLDERID_Desktop).map(|d| d.join(format!("{PRODUCT}.lnk")))
}

fn quoted(p: &Path) -> String {
    format!("\"{}\"", p.display())
}

struct Win;

impl Host for Win {
    fn running(&self, dir: &Path) -> bool {
        let found = processes_of(&dir.join(APP_EXE));
        for (_, h) in &found {
            unsafe {
                let _ = CloseHandle(*h);
            }
        }
        !found.is_empty()
    }

    fn close_app(&self, dir: &Path, patience: Duration) -> Result<()> {
        let found = processes_of(&dir.join(APP_EXE));
        for (pid, _) in &found {
            unsafe {
                let _ = EnumWindows(Some(close_windows_of), LPARAM(*pid as isize));
            }
        }
        for (_, h) in found {
            unsafe {
                if WaitForSingleObject(h, patience.as_millis() as u32).0 != 0 {
                    let _ = TerminateProcess(h, 0);
                    let _ = WaitForSingleObject(h, 5000);
                }
                let _ = CloseHandle(h);
            }
        }
        Ok(())
    }

    fn write_app(&self, dir: &Path, exe: &[u8], progress: &mut dyn FnMut(u64)) -> Result<()> {
        std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        replace_file(&dir.join(APP_EXE), exe, progress)?;
        // Earlier builds shipped a separate uninstaller; Vector is its own now.
        let _ = std::fs::remove_file(dir.join(OLD_UNINSTALLER));
        // The Tauri client's sounds: this build carries them in its exe.
        let res = dir.join("resources");
        for f in ["notif-prelude.mp3", "notif-techno.mp3", "claim-badge.mp3"] {
            let _ = std::fs::remove_file(res.join("sounds").join(f));
        }
        let _ = std::fs::remove_dir(res.join("sounds"));
        let _ = std::fs::remove_dir(res);
        Ok(())
    }


    fn shortcuts(&self, dir: &Path, desktop: bool, force: bool) -> Result<()> {
        let exe = dir.join(APP_EXE);
        if let Some(link) = start_menu_link().filter(|l| force || !l.exists()) {
            make_link(&link, &exe)?;
        }
        if desktop {
            if let Some(link) = desktop_link().filter(|l| force || !l.exists()) {
                make_link(&link, &exe)?;
            }
        }
        Ok(())
    }

    fn links(&self, dir: &Path) -> Result<()> {
        let exe = dir.join(APP_EXE);
        set(LINK_KEY, "URL Protocol", "")?;
        set(LINK_KEY, "", &format!("URL:{AUMID} protocol"))?;
        set(&format!(r"{LINK_KEY}\DefaultIcon"), "", &format!("{},0", quoted(&exe)))?;
        set(&format!(r"{LINK_KEY}\shell\open\command"), "", &format!("{} \"%1\"", quoted(&exe)))?;
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
        Ok(())
    }

    fn notifications(&self, dir: &Path) -> Result<()> {
        let clsid = super::toast_clsid(AUMID);
        set(&format!(r"Software\Classes\CLSID\{clsid}\LocalServer32"), "", &format!("{} {TOAST_ARG}", quoted(&dir.join(APP_EXE))))?;
        let id = format!(r"Software\Classes\AppUserModelId\{AUMID}");
        set(&id, "DisplayName", PRODUCT)?;
        set(&id, "CustomActivator", &clsid)
    }

    fn register(&self, dir: &Path, version: &str) -> Result<()> {
        let exe = dir.join(APP_EXE);
        let me = quoted(&exe);
        let d = dir.display().to_string();
        set(PRODUCT_KEY, "", &d)?;
        set(UNINSTALL_KEY, "", &d)?;
        set(UNINSTALL_KEY, "MainBinaryName", APP_EXE)?;
        set(UNINSTALL_KEY, "DisplayName", PRODUCT)?;
        set(UNINSTALL_KEY, "DisplayIcon", &quoted(&exe))?;
        if !version.is_empty() {
            set(UNINSTALL_KEY, "DisplayVersion", version)?;
        }
        set(UNINSTALL_KEY, "Publisher", PUBLISHER)?;
        set(UNINSTALL_KEY, "URLInfoAbout", "https://vectorapp.io")?;
        set(UNINSTALL_KEY, "InstallLocation", &quoted(dir))?;
        // Vector is its own uninstaller.
        set(UNINSTALL_KEY, "UninstallString", &format!("{me} --uninstall"))?;
        set(UNINSTALL_KEY, "QuietUninstallString", &format!("{me} --uninstall /S"))?;
        set(UNINSTALL_KEY, "ModifyPath", &format!("{me} --uninstall /modify"))?;
        set_u32(UNINSTALL_KEY, "NoRepair", 1)?;
        // Left by the NSIS installer; it hides Apps & Features' Modify, which now opens this window.
        if let Ok(k) = CURRENT_USER.create(UNINSTALL_KEY) {
            let _ = k.remove_value("NoModify");
        }
        let kb = std::fs::metadata(&exe).map(|m| m.len()).unwrap_or(0) / 1024;
        set_u32(UNINSTALL_KEY, "EstimatedSize", kb.min(u32::MAX as u64) as u32)?;
        set(UNINSTALL_KEY, "Installed", "1")
    }

    fn startup(&self, dir: &Path, on: bool) -> Result<()> {
        if on {
            set(RUN_KEY, PRODUCT, &quoted(&dir.join(APP_EXE)))
        } else {
            if let Ok(k) = CURRENT_USER.create(RUN_KEY) {
                let _ = k.remove_value(PRODUCT);
            }
            Ok(())
        }
    }

    fn clear_images(&self) -> Result<()> {
        if let Some(root) = known(&FOLDERID_RoamingAppData).map(|d| d.join(DATA_ID).join("cache")) {
            for kind in IMAGE_CACHES {
                let _ = std::fs::remove_dir_all(root.join(kind));
            }
        }
        Ok(())
    }

    fn unregister(&self, dir: &Path) -> Result<()> {
        let exe = dir.join(APP_EXE);
        for link in [start_menu_link(), desktop_link()].into_iter().flatten() {
            let _ = std::fs::remove_file(link);
        }
        // Only our own handler: another app may have claimed vector:// since.
        if get(&format!(r"{LINK_KEY}\shell\open\command"), "").is_some_and(|c| c.to_lowercase().contains(&exe.display().to_string().to_lowercase())) {
            let _ = CURRENT_USER.remove_tree(LINK_KEY);
        }
        let id = format!(r"Software\Classes\AppUserModelId\{AUMID}");
        if let Some(clsid) = get(&id, "CustomActivator").filter(|c| !c.is_empty()) {
            let _ = CURRENT_USER.remove_tree(format!(r"Software\Classes\CLSID\{clsid}"));
        }
        let _ = CURRENT_USER.remove_tree(&id);
        if get(RUN_KEY, PRODUCT).is_some() {
            let _ = self.startup(dir, false);
        }
        let _ = CURRENT_USER.remove_tree(UNINSTALL_KEY);
        let _ = CURRENT_USER.remove_tree(PRODUCT_KEY);
        // What Windows itself records about the app, keyed by its path or identity.
        let _ = CURRENT_USER.remove_tree(format!(r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\{AUMID}"));
        let prefix = dir.display().to_string().to_lowercase();
        for list in [
            r"Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\MuiCache",
            r"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Compatibility Assistant\Store",
            r"Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers",
        ] {
            if let Ok(k) = CURRENT_USER.open(list) {
                let ours: Vec<String> = k.values().map(|v| v.map(|(name, _)| name).filter(|n| n.to_lowercase().starts_with(&prefix)).collect()).unwrap_or_default();
                if let Ok(k) = CURRENT_USER.create(list) {
                    for name in ours {
                        let _ = k.remove_value(&name);
                    }
                }
            }
        }
        if CURRENT_USER.open(MANUFACTURER_KEY).is_ok_and(|k| k.keys().map(|mut it| it.next().is_none()).unwrap_or(false)) {
            let _ = CURRENT_USER.remove_tree(MANUFACTURER_KEY);
        }
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
        Ok(())
    }

    fn remove_app(&self, dir: &Path) -> Result<()> {
        let exe = dir.join(APP_EXE);
        let deadline = Instant::now() + Duration::from_secs(10);
        while exe.exists() {
            match std::fs::remove_file(&exe) {
                Ok(()) => break,
                Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(200)),
                Err(e) => return Err(format!("remove {}: {e}", exe.display())),
            }
        }
        for leftover in ["Vector.exe.old", "Vector.exe.new", OLD_UNINSTALLER, "uninstall.exe.old", "uninstall.exe.new"] {
            let _ = std::fs::remove_file(dir.join(leftover));
        }
        let _ = std::fs::remove_dir(dir);
        Ok(())
    }

    fn remove_data(&self) -> Result<()> {
        // Crash reports and the pre-login work folder sit outside the data folders.
        if let Some(dumps) = known(&FOLDERID_LocalAppData).map(|d| d.join("CrashDumps")) {
            for e in std::fs::read_dir(dumps).into_iter().flatten().flatten() {
                if e.file_name().to_string_lossy().to_lowercase().starts_with("vector.exe.") {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
        let _ = std::fs::remove_dir_all(std::env::temp_dir().join("vector-app-work"));
        // Just after Vector closes, its web views and the virus scanner can hold files a few seconds longer.
        let deadline = Instant::now() + Duration::from_secs(30);
        for d in data_dirs() {
            while d.exists() {
                match std::fs::remove_dir_all(&d) {
                    Ok(()) => break,
                    Err(_) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(500)),
                    Err(e) => return Err(format!("remove {}: {e}", d.display())),
                }
            }
        }
        Ok(())
    }

    fn remove_msi(&self, code: &str) -> Result<()> {
        use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE};
        use windows::Win32::UI::Shell::{SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
        use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
        // An .msi for every user lives in Program Files: removing it needs the permission prompt.
        let for_everyone = !CURRENT_USER.open(format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{code}")).is_ok();
        let verb = HSTRING::from(if for_everyone { "runas" } else { "open" });
        let file = HSTRING::from("msiexec.exe");
        let params = HSTRING::from(format!("/x {code} /qn /norestart"));
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
            lpVerb: windows::core::PCWSTR(verb.as_ptr()),
            lpFile: windows::core::PCWSTR(file.as_ptr()),
            lpParameters: windows::core::PCWSTR(params.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };
        unsafe { ShellExecuteExW(&mut info) }.map_err(|e| format!("remove the old version: {e}"))?;
        if info.hProcess.is_invalid() {
            return Err("remove the old version: msiexec did not start".into());
        }
        let mut code_out = 0u32;
        unsafe {
            WaitForSingleObject(info.hProcess, INFINITE);
            let _ = GetExitCodeProcess(info.hProcess, &mut code_out);
            let _ = CloseHandle(info.hProcess);
        }
        // 1605: already gone; 3010: done, a restart finishes it.
        match code_out {
            0 | 1605 | 3010 => Ok(()),
            n => Err(format!("remove the old version: msiexec exit {n}")),
        }
    }

    fn launch(&self, dir: &Path) -> Result<()> {
        std::process::Command::new(dir.join(APP_EXE)).current_dir(dir).spawn().map(|_| ()).map_err(|e| e.to_string())
    }

    fn app_signature(&self) -> Option<Vec<u8>> {
        get(PRODUCT_KEY, SIGNATURE_VALUE).map(String::into_bytes)
    }

    fn keep_app_signature(&self, signature: &[u8]) -> Result<()> {
        set(PRODUCT_KEY, SIGNATURE_VALUE, std::str::from_utf8(signature).map_err(|e| e.to_string())?)
    }
}

/// The installed app's release signature (the updater's base64 `.sig` text).
const SIGNATURE_VALUE: &str = "AppSignature";

/// The picker keeps its state under this id, so it can be wiped once a folder is chosen.
const PICKER_ID: GUID = GUID::from_u128(0x6f1d2a3b_8c4e_4b7a_9e21_5d3c7a90b4e1);

/// The folder picker, told not to leave the choice in Recent or in the dialogs' shared history.
pub fn pick_folder(title: &str, start: &Path) -> Option<PathBuf> {
    use windows::Win32::UI::Shell::{
        FOS_DONTADDTORECENT, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
    };
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        let _ = dialog.SetClientGuid(&PICKER_ID);
        let options = dialog.GetOptions().ok()?;
        dialog.SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_DONTADDTORECENT | FOS_NOCHANGEDIR).ok()?;
        let _ = dialog.SetTitle(&HSTRING::from(title));
        if let Some(near) = start.ancestors().skip(1).find(|p| p.is_dir()) {
            if let Ok(item) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(near.as_os_str()), None) {
                let _ = dialog.SetFolder(&item);
            }
        }
        let chosen = dialog.Show(None).ok().and_then(|()| dialog.GetResult().ok()).and_then(|item| item.GetDisplayName(SIGDN_FILESYSPATH).ok()).map(|p| {
            let out = PathBuf::from(OsString::from_wide(p.as_wide()));
            CoTaskMemFree(Some(p.0 as *const _));
            out
        });
        let _ = dialog.ClearClientData();
        forget_picker_size();
        chosen
    }
}

/// The picker's window size, which Explorer files under our client id beside every app's.
fn forget_picker_size() {
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\ComDlg32\CIDSizeMRU";
    let Ok(key) = CURRENT_USER.open(KEY) else { return };
    let ours: Vec<u8> = "{6F1D2A3B-8C4E-4B7A-9E21-5D3C7A90B4E1}".encode_utf16().flat_map(u16::to_le_bytes).collect();
    let Ok(values) = key.values() else { return };
    let mine: Vec<String> = values
        .filter(|(name, value)| name.parse::<u32>().is_ok() && value.as_ref().len() >= ours.len() && value.as_ref()[..ours.len()].eq_ignore_ascii_case(&ours))
        .map(|(name, _)| name)
        .collect();
    let Ok(Some(key)) = (!mine.is_empty()).then(|| CURRENT_USER.create(KEY)).transpose() else { return };
    for name in &mine {
        let _ = key.remove_value(name);
    }
    let Ok(order) = key.get_value("MRUListEx") else { return };
    let kept: Vec<u8> = order
        .as_ref()
        .chunks_exact(4)
        .filter(|c| !mine.iter().any(|m| m.parse::<u32>().ok() == Some(u32::from_le_bytes([c[0], c[1], c[2], c[3]]))))
        .flatten()
        .copied()
        .collect();
    let _ = key.set_bytes("MRUListEx", windows_registry::Type::Bytes, &kept);
}


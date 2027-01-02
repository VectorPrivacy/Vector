//! The Steam game this computer is running, shown as Playing, and the games Steam has installed.
//!
//! Read from Steam's own state: the registry on Windows, `registry.vdf` elsewhere. A watcher
//! thread sleeps on a change notification; nothing is read while sharing Playing is off.

use std::path::PathBuf;
use std::sync::Mutex;

use vector_core::presence::steam::{self, Installed, Running, Steam};
use vector_core::presence::{Activity, publish::Playing};

/// Under Gamescope (Steam Deck Game Mode): one window fills the screen, nothing draws a title
/// bar, and there is no taskbar or tray to bring a hidden window back from.
pub fn game_mode() -> bool {
    static ON: std::sync::LazyLock<bool> =
        std::sync::LazyLock::new(|| cfg!(target_os = "linux") && std::env::var_os("GAMESCOPE_WAYLAND_DISPLAY").is_some()); // i18n-exempt: environment name
    *ON
}

/// Brings `window` to the front. Gamescope ignores activation requests and shows its newest
/// window, so there it is mapped afresh.
pub fn raise(window: &mut gpui::Window) {
    if game_mode() {
        window.hide_window();
        window.show_window();
    } else {
        window.activate_window();
    }
}

/// What was last sent: the AppID, and the player's SteamID64 when Steam names them.
static SENT: Mutex<Option<(u32, Option<String>)>> = Mutex::new(None);

/// The Steam game running now, shared or not (0 for none): the Library marks it.
static RUNNING: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn running() -> Option<u32> {
    Some(RUNNING.load(std::sync::atomic::Ordering::Relaxed)).filter(|&a| a != 0)
}

/// The running game's process where Steam names it (macOS's game log): the overlay follows its window.
static RUNNING_PID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn running_pid() -> Option<u32> {
    Some(RUNNING_PID.load(std::sync::atomic::Ordering::Relaxed)).filter(|&p| p != 0)
}

/// The signed-in player's SteamID64 while a Steam game is shown as Playing: what an invite sends.
pub fn sid() -> Option<String> {
    SENT.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|(_, sid)| sid.clone())
}

/// Whether Playing is shared with anyone: until it is, Steam isn't read for presence.
fn wanted() -> bool {
    vector_core::presence::config::load().is_some_and(|c| c.act.playing.contacts || c.act.playing.communities)
}

/// Start watching Steam. Idempotent; a no-op where Steam doesn't run.
pub fn start() {
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    {
        static STARTED: std::sync::Once = std::sync::Once::new();
        STARTED.call_once(|| {
            let _ = crate::thread::Builder::new().name("steam-watch".into()).spawn(platform::watch);
        });
    }
}

/// Steam's data folder, if Steam is installed here. Looked up once: views ask on every draw.
pub fn root() -> Option<PathBuf> {
    static ROOT: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    ROOT.get_or_init(platform::root).clone()
}

/// Every installed Steam game, newest played first. Read on demand: the Library asks when shown.
pub fn installed() -> Vec<Installed> {
    root().map(|r| Steam::at(r).installed()).unwrap_or_default()
}

/// A game's name from its manifest here.
pub fn name_of(app: u32) -> Option<String> {
    root().and_then(|r| Steam::at(r).name_of(app))
}

/// A picture Steam keeps for a game on this computer.
pub fn local_art(app: u32, kind: steam::Art) -> Option<PathBuf> {
    root().and_then(|r| Steam::at(r).local_art(app, kind))
}

/// The picture a game's tile shows, its portrait before its wide header.
pub fn tile_art(app: u32) -> Option<PathBuf> {
    use steam::Art;
    local_art(app, Art::Portrait).or_else(|| local_art(app, Art::Header))
}

/// Act on a fresh read of Steam's state.
fn apply(running: Running, root: Option<&std::path::Path>) {
    let now = running.app.unwrap_or(0);
    if RUNNING.swap(now, std::sync::atomic::Ordering::Relaxed) != now {
        vector_core::emit_event("steam_running", &serde_json::json!({}));
    }
    let app = running.app.filter(|_| wanted());
    let mut sent = SENT.lock().unwrap_or_else(|e| e.into_inner());
    match app {
        None => {
            if sent.take().is_some() {
                crate::presence::send("set_external_playing", || vector_core::presence::set_external_playing(None));
            }
        }
        Some(app) => {
            if sent.as_ref().is_some_and(|(a, _)| *a == app) {
                return;
            }
            let start = vector_core::clock::now_ms();
            let name = root.and_then(|r| Steam::at(r.to_path_buf()).name_of(app)).unwrap_or_else(|| format!("Steam {app}")); // i18n-exempt: wire fallback, viewers show the store's name
            let sid = running.account.or_else(|| root.and_then(steam::last_account)).and_then(steam::sid_of_account);
            *sent = Some((app, sid.clone()));
            let playing = Playing {
                activity: Activity::Playing {
                    name,
                    app: None,
                    store: None,
                    details: None,
                    state: None,
                    start: Some(start),
                    end: None,
                    party: None,
                    loc: None,
                    join: sid.as_ref().map(|_| "steam".to_string()),
                    steam: Some(app),
                    sid,
                },
                topic: None,
                app_id: steam::game_id(app),
            };
            crate::presence::send("set_external_playing", move || vector_core::presence::set_external_playing(Some(playing)));
        }
    }
}

/// How long a watcher sleeps without a change before it looks again: settings may have changed.
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
const RECHECK_MS: u32 = 30_000;

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod platform {
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    use vector_core::presence::steam::{self, Running};

    pub fn root() -> Option<PathBuf> {
        steam::find_root()
    }

    /// The log's last this-many bytes hold every game still running.
    const LOG_TAIL: u64 = 256 * 1024;

    fn read_tail(path: &Path) -> String {
        use std::io::{Read, Seek, SeekFrom};
        let Ok(mut f) = std::fs::File::open(path) else { return String::new() };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        if len > LOG_TAIL {
            let _ = f.seek(SeekFrom::Start(len - LOG_TAIL));
        }
        let mut buf = Vec::new();
        let _ = f.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    }

    fn alive(pid: u32) -> bool {
        let Ok(pid) = i32::try_from(pid) else { return false };
        // SAFETY: signal 0 only checks the process exists.
        unsafe { libc::kill(pid, 0) == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM) }
    }

    /// Re-reads a file only when its modification time moved.
    #[derive(Default)]
    struct Cached {
        at: Option<std::time::SystemTime>,
        text: String,
    }

    impl Cached {
        fn read(&mut self, path: &Path, tail: bool) -> &str {
            let m = std::fs::metadata(path).and_then(|m| m.modified()).ok();
            if m.is_none() || m != self.at {
                self.text = if tail { read_tail(path) } else { std::fs::read_to_string(path).unwrap_or_default() };
                self.at = m;
            }
            &self.text
        }
    }

    pub fn watch() {
        let (mut reg, mut log) = (Cached::default(), Cached::default());
        loop {
            let Some(root) = root() else {
                std::thread::sleep(Duration::from_secs(120));
                continue;
            };
            let registry = steam::registry_file(&root);
            let log_file = root.join("logs").join("gameprocess_log.txt");
            let mut running = registry.as_deref().map(|f| steam::running_from_registry(reg.read(f, false))).unwrap_or_default();
            // macOS writes no RunningAppID: the process log names the game, its PID says if it lives.
            let tracked = steam::tracked_from_log(log.read(&log_file, true)).into_iter().rev().find(|&(_, pid)| alive(pid));
            if running.app.is_none() {
                running = Running { app: tracked.map(|(a, _)| a), account: running.account };
            }
            super::RUNNING_PID.store(tracked.map_or(0, |(_, pid)| pid), std::sync::atomic::Ordering::Relaxed);
            super::apply(running, Some(&root));
            let files: Vec<PathBuf> = registry.into_iter().chain(Some(log_file)).collect();
            wait(&files, tracked.map(|(_, pid)| pid));
        }
    }

    /// Sleeps until one of `files` changes or is replaced, `pid` exits, or the recheck passes.
    #[cfg(target_os = "linux")]
    fn wait(files: &[PathBuf], pid: Option<u32>) {
        use std::os::unix::ffi::OsStrExt;
        let recheck = Duration::from_millis(super::RECHECK_MS as u64);
        // SAFETY: plain inotify / pidfd calls on fds this function owns and closes.
        unsafe {
            let fd = libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK);
            if fd < 0 {
                std::thread::sleep(recheck);
                return;
            }
            let mut dirs: Vec<&Path> = Vec::new();
            for f in files {
                let Some(dir) = f.parent() else { continue };
                if dirs.contains(&dir) {
                    continue;
                }
                dirs.push(dir);
                if let Ok(c) = std::ffi::CString::new(dir.as_os_str().as_bytes()) {
                    libc::inotify_add_watch(fd, c.as_ptr(), libc::IN_CLOSE_WRITE | libc::IN_MODIFY | libc::IN_MOVED_TO | libc::IN_CREATE);
                }
            }
            let pidfd = pid.map_or(-1, |p| libc::syscall(libc::SYS_pidfd_open, p as libc::pid_t, 0) as i32);
            let names: Vec<&[u8]> = files.iter().filter_map(|f| f.file_name()).map(|n| n.as_bytes()).collect();
            let until = std::time::Instant::now() + recheck;
            let mut buf = [0u8; 4096];
            'outer: loop {
                let left = until.saturating_duration_since(std::time::Instant::now());
                if left.is_zero() {
                    break;
                }
                let mut pfds = [libc::pollfd { fd, events: libc::POLLIN, revents: 0 }, libc::pollfd { fd: pidfd, events: libc::POLLIN, revents: 0 }];
                let count = if pidfd >= 0 { 2 } else { 1 };
                if libc::poll(pfds.as_mut_ptr(), count, left.as_millis() as i32) <= 0 {
                    break;
                }
                if count == 2 && pfds[1].revents != 0 {
                    break;
                }
                let n = libc::read(fd, buf.as_mut_ptr().cast(), buf.len());
                if n <= 0 {
                    continue;
                }
                let mut at = 0usize;
                let header = std::mem::size_of::<libc::inotify_event>();
                while at + header <= n as usize {
                    let ev = std::ptr::read_unaligned(buf.as_ptr().add(at) as *const libc::inotify_event);
                    let len = ev.len as usize;
                    let raw = &buf[at + header..(at + header + len).min(n as usize)];
                    let name = raw.split(|&b| b == 0).next().unwrap_or(&[]);
                    if names.contains(&name) {
                        break 'outer;
                    }
                    at += header + len;
                }
            }
            if pidfd >= 0 {
                libc::close(pidfd);
            }
            libc::close(fd);
        }
    }

    /// Sleeps until one of `files` is written, replaced or removed, `pid` exits, or the recheck
    /// passes.
    #[cfg(target_os = "macos")]
    fn wait(files: &[PathBuf], pid: Option<u32>) {
        use std::os::unix::ffi::OsStrExt;
        // SAFETY: plain kqueue calls on fds this function owns and closes.
        unsafe {
            let kq = libc::kqueue();
            if kq < 0 {
                std::thread::sleep(Duration::from_millis(super::RECHECK_MS as u64));
                return;
            }
            let mut fds = Vec::new();
            let mut changes: Vec<libc::kevent> = Vec::new();
            for f in files {
                let Ok(c) = std::ffi::CString::new(f.as_os_str().as_bytes()) else { continue };
                let fd = libc::open(c.as_ptr(), libc::O_EVTONLY);
                if fd < 0 {
                    continue;
                }
                fds.push(fd);
                changes.push(libc::kevent {
                    ident: fd as usize,
                    filter: libc::EVFILT_VNODE,
                    flags: libc::EV_ADD | libc::EV_CLEAR,
                    fflags: libc::NOTE_WRITE | libc::NOTE_EXTEND | libc::NOTE_DELETE | libc::NOTE_RENAME | libc::NOTE_ATTRIB,
                    data: 0,
                    udata: std::ptr::null_mut(),
                });
            }
            if let Some(pid) = pid {
                changes.push(libc::kevent {
                    ident: pid as usize,
                    filter: libc::EVFILT_PROC,
                    flags: libc::EV_ADD | libc::EV_ONESHOT,
                    fflags: libc::NOTE_EXIT,
                    data: 0,
                    udata: std::ptr::null_mut(),
                });
            }
            let mut out: libc::kevent = std::mem::zeroed();
            let ms = super::RECHECK_MS as i64;
            let timeout = libc::timespec { tv_sec: ms / 1000, tv_nsec: (ms % 1000) * 1_000_000 };
            libc::kevent(kq, changes.as_ptr(), changes.len() as i32, &mut out, 1, &timeout);
            // A burst of appends lands as one read.
            std::thread::sleep(Duration::from_millis(150));
            for fd in fds {
                libc::close(fd);
            }
            libc::close(kq);
        }
    }
}

#[cfg(windows)]
mod platform {
    use std::path::PathBuf;
    use std::time::Duration;

    use vector_core::presence::steam::{self, Running};
    use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS};
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_NOTIFY, KEY_READ, REG_NOTIFY_CHANGE_LAST_SET, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegCloseKey,
        RegGetValueW, RegNotifyChangeKeyValue, RegOpenKeyExW,
    };
    use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
    use windows::core::{PCWSTR, w};

    const STEAM: PCWSTR = w!("Software\\Valve\\Steam"); // i18n-exempt: registry key

    fn dword(sub: PCWSTR, value: PCWSTR) -> Option<u32> {
        let mut v: u32 = 0;
        let mut size = std::mem::size_of::<u32>() as u32;
        // SAFETY: a DWORD read into a DWORD-sized buffer.
        let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, sub, value, RRF_RT_REG_DWORD, None, Some(&mut v as *mut u32 as *mut _), Some(&mut size)) };
        (read == ERROR_SUCCESS).then_some(v)
    }

    pub fn root() -> Option<PathBuf> {
        let mut buf = [0u16; 1024];
        let mut size = (buf.len() * 2) as u32;
        // SAFETY: a string read into a buffer of the byte size passed.
        let read = unsafe { RegGetValueW(HKEY_CURRENT_USER, STEAM, w!("SteamPath"), RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr().cast()), Some(&mut size)) };
        if read != ERROR_SUCCESS {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let path = PathBuf::from(String::from_utf16_lossy(&buf[..len]).replace('/', "\\"));
        path.is_dir().then_some(path)
    }

    fn read() -> Running {
        let app = dword(STEAM, w!("RunningAppID")).filter(|&a| steam::app_ok(a) && !steam::is_runtime(a));
        let account = dword(w!("Software\\Valve\\Steam\\ActiveProcess"), w!("ActiveUser")).filter(|&a| a != 0); // i18n-exempt: registry key
        Running { app, account }
    }

    pub fn watch() {
        loop {
            let mut key = HKEY::default();
            // SAFETY: opens a key handle this loop closes.
            let opened = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, STEAM, None, KEY_READ | KEY_NOTIFY, &mut key) };
            if opened != ERROR_SUCCESS {
                std::thread::sleep(Duration::from_secs(120));
                continue;
            }
            // SAFETY: an unnamed auto-reset event, closed below.
            let Ok(event) = (unsafe { CreateEventW(None, false, false, None) }) else {
                // SAFETY: the key opened above.
                unsafe {
                    let _ = RegCloseKey(key);
                }
                std::thread::sleep(Duration::from_secs(120));
                continue;
            };
            let root = root();
            loop {
                // SAFETY: arms a one-shot notification on the open key, signalling `event`.
                let armed = unsafe { RegNotifyChangeKeyValue(key, true, REG_NOTIFY_CHANGE_LAST_SET, Some(event), true) };
                super::apply(read(), root.as_deref());
                if armed != ERROR_SUCCESS {
                    break;
                }
                // SAFETY: waits on the event created above.
                unsafe {
                    WaitForSingleObject(event, super::RECHECK_MS);
                }
            }
            // SAFETY: both handles were opened in this iteration.
            unsafe {
                let _ = CloseHandle(event);
                let _ = RegCloseKey(key);
            }
            std::thread::sleep(Duration::from_secs(30));
        }
    }
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
mod platform {
    pub fn root() -> Option<std::path::PathBuf> {
        None
    }
}

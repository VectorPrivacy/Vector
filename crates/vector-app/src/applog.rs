//! The persistent log (`vector.log`, Settings > Copy Logs), shared with Tauri: vector-core's
//! persisted lines, every `log` error (GPUI's included), and panics with their backtrace.

#[cfg(not(target_family = "wasm"))]
use crate::loglimit::{Limiter, Limits};
#[cfg(not(target_family = "wasm"))]
use std::io::{IsTerminal, Write};
#[cfg(not(target_family = "wasm"))]
use std::path::PathBuf;
#[cfg(not(target_family = "wasm"))]
use std::sync::OnceLock;

#[cfg(not(target_family = "wasm"))]
static FILE: OnceLock<PathBuf> = OnceLock::new();

/// The page has no file to keep: the lines of this visit, trimmed as the file is.
#[cfg(target_family = "wasm")]
static LINES: std::sync::Mutex<std::collections::VecDeque<String>> = std::sync::Mutex::new(std::collections::VecDeque::new());

#[cfg(target_family = "wasm")]
pub fn append(line: &str) {
    // Never wait: the page's main thread traps on a contended lock.
    let Ok(mut lines) = LINES.try_lock() else { return };
    if lines.len() >= 1000 {
        lines.drain(..100);
    }
    lines.push_back(line.to_string());
}

/// Vector Web's log: vector-core's persisted lines and panics, for Copy Logs.
#[cfg(target_family = "wasm")]
pub fn init_web() {
    vector_core::logging::set_persist_sink(append);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        append(&format!("[{} PANIC] {info}", vector_core::logging::timestamp_utc())); // i18n-exempt: log format
        previous(info);
    }));
}

/// What Copy Logs copies, or None when nothing was logged.
pub fn read() -> Option<String> {
    #[cfg(target_family = "wasm")]
    let text = LINES.try_lock().ok()?.iter().map(String::as_str).collect::<Vec<_>>().join("\n");
    #[cfg(not(target_family = "wasm"))]
    let text = String::from_utf8_lossy(&std::fs::read(FILE.get()?).ok()?).into_owned();
    Some(text).filter(|t| !t.trim().is_empty())
}

/// The file's ceiling in bytes, and what a trim leaves of it.
#[cfg(not(target_family = "wasm"))]
const FILE_MAX: usize = 1 << 20;
#[cfg(not(target_family = "wasm"))]
const FILE_KEPT: usize = 768 << 10;

#[cfg(not(target_family = "wasm"))]
const FILE_LIMITS: Limits = Limits { burst: 256 << 10, rate: 1 << 10, total: u64::MAX, line: 64 << 10 };

/// One line, the file trimmed to its last 900 once past 1000 or `FILE_MAX`. A loop logging
/// without end is counted and rationed rather than written.
#[cfg(not(target_family = "wasm"))]
pub fn append(line: &str) {
    write(line, false);
}

#[cfg(not(target_family = "wasm"))]
fn write(line: &str, crash: bool) {
    let Some(path) = FILE.get() else { return };
    // One writer: a trim racing an append drops lines.
    static WRITING: std::sync::Mutex<Option<Limiter>> = std::sync::Mutex::new(None);
    let mut writing = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let now = std::time::Instant::now();
    let limiter = writing.get_or_insert_with(|| Limiter::new(FILE_LIMITS, now));
    let mut out = Vec::new();
    if crash {
        limiter.force(line.as_bytes(), now, &mut out);
    } else {
        limiter.push(line.as_bytes(), now, &mut out);
    }
    if !out.is_empty() {
        add(path, &out);
    }
}

#[cfg(not(target_family = "wasm"))]
fn add(path: &std::path::Path, text: &[u8]) {
    if let Ok(existing) = std::fs::read(path) {
        if let Some(kept) = trimmed(&existing) {
            let _ = std::fs::write(path, kept);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(text);
    }
}

/// The newest lines of an overgrown log.
#[cfg(not(target_family = "wasm"))]
fn trimmed(log: &[u8]) -> Option<&[u8]> {
    // Newlines from the end: the nth one back starts the last n-1 lines.
    let back = |n: usize| log.iter().rposition({
        let mut left = n;
        move |&b| {
            left -= usize::from(b == b'\n');
            left == 0
        }
    });
    let long = back(1001).is_some();
    if !long && log.len() <= FILE_MAX {
        return None;
    }
    let mut from = if long { back(901).map_or(0, |i| i + 1) } else { 0 };
    if log.len() - from > FILE_KEPT {
        let cut = log.len() - FILE_KEPT;
        from = log[cut..].iter().position(|&b| b == b'\n').map_or(cut, |i| cut + i + 1);
    }
    Some(&log[from..])
}

/// A library error can quote a whole relay message: its start and its cause are enough.
#[cfg(not(target_family = "wasm"))]
fn clip(message: String) -> String {
    const HEAD: usize = 240;
    const TAIL: usize = 120;
    let chars = message.chars().count();
    if chars <= HEAD + TAIL {
        return message;
    }
    let at = |n| message.char_indices().nth(n).map_or(message.len(), |(i, _)| i);
    format!("{}…{}", &message[..at(HEAD)], &message[at(chars - TAIL)..])
}

/// How long an identical library error stays out of the file: one dead relay retrying would
/// otherwise push everything else out of it.
#[cfg(not(target_family = "wasm"))]
const REPEAT_HOLD: std::time::Duration = std::time::Duration::from_secs(600);

#[cfg(not(target_family = "wasm"))]
#[derive(Default)]
struct Repeats(std::collections::HashMap<String, std::time::Instant>);

#[cfg(not(target_family = "wasm"))]
impl Repeats {
    fn admit(&mut self, message: &str, now: std::time::Instant) -> bool {
        if self.0.get(message).is_some_and(|at| now.duration_since(*at) < REPEAT_HOLD) {
            return false;
        }
        if self.0.len() >= 256 {
            self.0.retain(|_, at| now.duration_since(*at) < REPEAT_HOLD);
            if self.0.len() >= 256 {
                self.0.clear();
            }
        }
        self.0.insert(message.to_string(), now);
        true
    }
}

/// A desktop or a shell may keep stderr in a file with no size limit.
#[cfg(not(target_family = "wasm"))]
const STDERR_LIMITS: Limits = Limits { burst: 4 << 20, rate: 4 << 10, total: 32 << 20, line: 4 << 10 };

/// env_logger's way to such a stderr: a loop logging without end is counted and rationed.
/// A failed write is ignored, so logging never fails.
#[cfg(not(target_family = "wasm"))]
struct Rationed<W> {
    to: W,
    limiter: Limiter,
}

#[cfg(not(target_family = "wasm"))]
impl<W: Write> Write for Rationed<W> {
    /// One record a call, as env_logger writes them.
    fn write(&mut self, record: &[u8]) -> std::io::Result<usize> {
        let (now, mut out) = (std::time::Instant::now(), Vec::new());
        for line in record.strip_suffix(b"\n").unwrap_or(record).split(|&b| b == b'\n') {
            self.limiter.push(line, now, &mut out);
        }
        let _ = self.to.write_all(&out);
        Ok(record.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let _ = self.to.flush();
        Ok(())
    }
}

/// env_logger on stderr as before, with errors also kept in the file.
#[cfg(not(target_family = "wasm"))]
struct Logger(env_logger::Logger);

#[cfg(not(target_family = "wasm"))]
impl log::Log for Logger {
    fn enabled(&self, meta: &log::Metadata) -> bool {
        meta.level() <= log::Level::Error || self.0.enabled(meta)
    }

    fn log(&self, record: &log::Record) {
        if record.level() <= log::Level::Error {
            static SEEN: std::sync::LazyLock<std::sync::Mutex<Repeats>> = std::sync::LazyLock::new(Default::default);
            let message = clip(format!("{}: {}", record.target(), record.args())); // i18n-exempt: log format
            if SEEN.lock().unwrap_or_else(|e| e.into_inner()).admit(&message, std::time::Instant::now()) {
                append(&format!("[{} ERROR] {message}", vector_core::logging::timestamp_utc())); // i18n-exempt: log format
            }
        }
        if self.0.enabled(record.metadata()) {
            self.0.log(record);
        }
    }

    fn flush(&self) {
        self.0.flush();
    }
}

/// Test phone builds: what was about to run, on disk before it does, since a native crash
/// leaves no report of its own.
#[cfg(not(target_family = "wasm"))]
pub fn crumb(what: std::fmt::Arguments) {
    if cfg!(all(target_os = "android", any(debug_assertions, feature = "test-build"))) {
        append(&format!("[{}] {what}", vector_core::logging::timestamp_utc())); // i18n-exempt: log format
    }
}

/// A crumb now and one when it drops: a log that stops between them names what was running.
#[cfg(not(target_family = "wasm"))]
pub struct Crumbed(Option<String>);

#[cfg(not(target_family = "wasm"))]
impl Crumbed {
    pub fn new(what: std::fmt::Arguments) -> Self {
        let on = cfg!(all(target_os = "android", any(debug_assertions, feature = "test-build")));
        Self(on.then(|| {
            crumb(what);
            what.to_string()
        }))
    }
}

#[cfg(not(target_family = "wasm"))]
impl Drop for Crumbed {
    fn drop(&mut self) {
        if let Some(what) = &self.0 {
            crumb(format_args!("done: {what}")); // i18n-exempt: log format
        }
    }
}

/// The log `name` in the first of `dirs` that takes it: one that looks writable may still refuse
/// a new file.
#[cfg(any(test, all(target_os = "android", any(debug_assertions, feature = "test-build"))))]
fn create_first(dirs: &[PathBuf], name: &str, held: &[u8]) -> Option<(PathBuf, std::fs::File)> {
    dirs.iter().find_map(|dir| {
        std::fs::create_dir_all(dir).ok()?;
        let mut file = std::fs::File::create(dir.join(name)).ok()?;
        file.write_all(held).ok()?;
        Some((dir.clone(), file))
    })
}

#[cfg(not(target_family = "wasm"))]
pub fn init(data_dir: Option<PathBuf>) {
    if let Some(dir) = data_dir {
        let _ = FILE.set(dir.join("vector.log"));
    }
    #[cfg(target_os = "android")]
    logcat::capture();
    #[cfg(all(target_os = "android", any(debug_assertions, feature = "test-build")))]
    {
        use vector_media::android::storage;
        let dirs: Vec<PathBuf> =
            [storage::public_dir(), storage::external_media_dir()].into_iter().flatten().map(PathBuf::from).collect();
        logcat::mirror::into(&dirs);
        // Off the launch path: reading logcat waits on a child process.
        let _ = crate::thread::Builder::new().name("last-crash".into()).spawn(|| {
            if let Some(report) = storage::last_exit() {
                append(&report);
                eprintln!("{report}");
            }
        });
    }
    let mut env = env_logger::Builder::from_default_env();
    // No RUST_LOG on a phone: logcat is the only place a launch that never draws can be read.
    #[cfg(target_os = "android")]
    env.parse_filters(if cfg!(any(debug_assertions, feature = "test-build")) { logcat::TEST_FILTER } else { "warn" });
    // A terminal keeps its colours and every line: its scrollback has a limit of its own, as
    // logcat does.
    if !cfg!(target_os = "android") && !std::io::stderr().is_terminal() {
        let limiter = Limiter::new(STDERR_LIMITS, std::time::Instant::now());
        env.target(env_logger::Target::Pipe(Box::new(Rationed { to: std::io::stderr(), limiter })));
    }
    let env = env.build();
    let max = env.filter().max(log::LevelFilter::Error);
    if log::set_boxed_logger(Box::new(Logger(env))).is_ok() {
        log::set_max_level(max);
    }
    vector_core::logging::set_persist_sink(append);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // A panic escaping the hook aborts on the spot, so the report can never be what kills us.
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let backtrace = std::backtrace::Backtrace::force_capture();
            let report = format!(
                "[{} PANIC] {info}\n\nBacktrace:\n{backtrace}\n", // i18n-exempt: log format
                vector_core::logging::timestamp_utc()
            );
            write(&report, true);
            // The drain thread may not outlive an abort: the report goes to the file from here.
            #[cfg(all(target_os = "android", any(debug_assertions, feature = "test-build")))]
            logcat::mirror::line_now(report.as_bytes());
        }));
        previous(info);
    }));
}

/// Android points stdout and stderr at /dev/null: both go to logcat instead, so core's lines,
/// `log` records and the panic report can be read there.
#[cfg(target_os = "android")]
mod logcat {
    use std::ffi::{c_char, c_int};
    use std::io::{BufRead, BufReader};
    use std::os::fd::FromRawFd;

    pub const TEST_FILTER: &str = "info,wgpu_core=warn,wgpu_hal=warn,naga=warn,arti_client=warn,tor_=warn";

    #[link(name = "log")]
    unsafe extern "C" {
        fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int;
    }

    fn priority(line: &[u8]) -> c_int {
        let head = &line[..line.len().min(48)];
        let has = |word: &[u8]| head.windows(word.len()).any(|w| w == word);
        if has(b"ERROR") || has(b"PANIC") || has(b"panicked") {
            6
        } else if has(b"WARN") {
            5
        } else {
            4
        }
    }

    pub fn capture() {
        let mut fds: [c_int; 2] = [0; 2];
        // SAFETY: a fresh pipe, whose read end the drain owns.
        let read = unsafe {
            if libc::pipe(fds.as_mut_ptr()) != 0 {
                return;
            }
            std::fs::File::from_raw_fd(fds[0])
        };
        let drain = crate::thread::Builder::new().name("logcat".into()).spawn(move || {
            let mut read = BufReader::new(read);
            let mut line = Vec::with_capacity(256);
            while matches!(read.read_until(b'\n', &mut line), Ok(n) if n > 0) {
                if line.last() == Some(&b'\n') {
                    line.pop();
                }
                for b in line.iter_mut().filter(|b| **b == 0) {
                    *b = b' ';
                }
                #[cfg(any(debug_assertions, feature = "test-build"))]
                mirror::line(&line);
                line.push(0);
                // SAFETY: both strings are NUL-terminated and outlive the call.
                unsafe { __android_log_write(priority(&line), c"vector".as_ptr(), line.as_ptr().cast()) };
                line.clear();
            }
        });
        // SAFETY: fds 1 and 2 take the write end only once something drains it; a pipe with no
        // reader would block every write once full.
        unsafe {
            if drain.is_ok() {
                libc::dup2(fds[1], 1);
                libc::dup2(fds[1], 2);
            }
            libc::close(fds[1]);
        }
    }

    /// Test builds also keep a launch's output where the phone's Files app can read it, so a
    /// test build that never draws can be diagnosed without adb.
    #[cfg(any(debug_assertions, feature = "test-build"))]
    pub mod mirror {
        use std::io::Write;
        use std::path::{Path, PathBuf};
        use std::sync::Mutex;
        use crate::loglimit::{Limiter, Limits};

        enum Mirror {
            Waiting(Vec<u8>),
            Open(std::fs::File, Limiter),
            Off,
        }

        const LIMITS: Limits = Limits { burst: 4 << 20, rate: 4 << 10, total: 32 << 20, line: 4 << 10 };

        static MIRROR: Mutex<Mirror> = Mutex::new(Mirror::Waiting(Vec::new()));
        const HELD: usize = 512 * 1024;

        pub(super) fn line(text: &[u8]) {
            let mut mirror = MIRROR.lock().unwrap_or_else(|e| e.into_inner());
            write(&mut mirror, text);
        }

        /// From a panic: a lock held by the panicking thread itself would never come back.
        pub(crate) fn line_now(text: &[u8]) {
            if let Ok(mut mirror) = MIRROR.try_lock() {
                write(&mut mirror, text);
            }
        }

        fn write(mirror: &mut Mirror, text: &[u8]) {
            match mirror {
                Mirror::Waiting(held) if held.len() < HELD => {
                    held.extend_from_slice(text);
                    held.push(b'\n');
                }
                Mirror::Open(file, limiter) => {
                    let mut out = Vec::new();
                    limiter.push(text, std::time::Instant::now(), &mut out);
                    let _ = file.write_all(&out);
                }
                _ => {}
            }
        }

        const PREFIX: &str = "vector-debug-";
        const LEGACY_PREFIX: &str = concat!("vector-", "gpui-debug-");
        const KEPT: usize = 5;

        /// From here on, and everything since launch, into a file of this launch's own in `dirs`:
        /// a crash's log outlives the next launch, and a reinstall, which may not reopen files an
        /// earlier install made, still gets one.
        pub fn into(dirs: &[PathBuf]) {
            let mut mirror = MIRROR.lock().unwrap_or_else(|e| e.into_inner());
            let Mirror::Waiting(held) = &*mirror else { return };
            let stamp: String = vector_core::logging::timestamp_utc().chars().filter(char::is_ascii_digit).collect();
            let name = format!("{PREFIX}{}-{}.log", &stamp[..stamp.len().min(8)], &stamp[stamp.len().min(8)..]); // i18n-exempt: file name
            let dir = match crate::applog::create_first(dirs, &name, held) {
                Some((dir, file)) => {
                    *mirror = Mirror::Open(file, Limiter::new(LIMITS, std::time::Instant::now()));
                    Some(dir)
                }
                None => {
                    *mirror = Mirror::Off;
                    None
                }
            };
            drop(mirror);
            if let Some(dir) = dir {
                prune(&dir);
            }
        }

        /// All but the newest few launches' logs; another install's can't be removed and stay.
        fn prune(dir: &Path) {
            let Ok(entries) = std::fs::read_dir(dir) else { return };
            let mut logs: Vec<_> = entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with(PREFIX) && n.ends_with(".log"))
                .collect();
            logs.sort_unstable_by(|a, b| b.cmp(a));
            for old in logs.iter().skip(KEPT) {
                let _ = std::fs::remove_file(dir.join(old));
            }
            for old in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                if old.file_name().to_string_lossy().starts_with(LEGACY_PREFIX) {
                    let _ = std::fs::remove_file(old.path());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_directory_that_refuses_the_log_falls_back_to_the_next() {
        let root = std::env::temp_dir().join(format!("vector-applog-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        // A file where the directory should be: nothing can be created in it.
        let refusing = root.join("taken");
        std::fs::write(&refusing, b"").unwrap();
        let open = root.join("open");
        let (dir, _) = create_first(&[refusing, open.clone()], "a.log", b"since launch").unwrap();
        assert_eq!(dir, open);
        assert_eq!(std::fs::read(open.join("a.log")).unwrap(), b"since launch");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn a_repeated_error_is_written_once_per_hold() {
        let (mut seen, start) = (Repeats::default(), std::time::Instant::now());
        assert!(seen.admit("relay a: 530", start));
        assert!(!seen.admit("relay a: 530", start + REPEAT_HOLD / 2));
        assert!(seen.admit("relay b: 530", start + REPEAT_HOLD / 2));
        assert!(seen.admit("relay a: 530", start + REPEAT_HOLD));
        for i in 0..1000 {
            seen.admit(&i.to_string(), start + REPEAT_HOLD);
        }
        assert!(seen.0.len() <= 256);
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn an_overgrown_log_keeps_its_newest_lines() {
        assert!(trimmed(b"a\nb\n").is_none());
        let many: String = (0..1001).map(|i| format!("{i}\n")).collect();
        let kept = trimmed(many.as_bytes()).unwrap();
        assert!(kept.starts_with(b"101\n") && kept.ends_with(b"1000\n"));
        let wide = format!("{}\n", "w".repeat(4000)).repeat(600);
        let kept = trimmed(wide.as_bytes()).unwrap();
        assert!(kept.len() <= FILE_KEPT && kept.len() > FILE_KEPT - 4002 && kept.starts_with(b"w"));
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn a_logger_in_a_loop_leaves_a_few_lines_on_stderr() {
        let limiter = Limiter::new(STDERR_LIMITS, std::time::Instant::now());
        let mut stderr = Rationed { to: Vec::new(), limiter };
        for i in 0..100_000 {
            stderr.write_all(format!("[00:00:{:02} ERROR x] broken pipe\n", i % 60).as_bytes()).unwrap();
        }
        stderr.write_all(b"two\nlines\n").unwrap();
        let out = String::from_utf8(stderr.to).unwrap();
        assert!(out.lines().count() == 6 && out.ends_with("repeated 99997 more times\ntwo\nlines\n"), "{out}");
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn a_long_error_keeps_its_start_and_its_cause() {
        assert_eq!(clip("short".into()), "short");
        let out = clip(format!("relay: msg={} error=event expired", "é".repeat(5000)));
        assert!(out.starts_with("relay: msg=é") && out.ends_with("é error=event expired"));
        assert_eq!(out.chars().count(), 361);
    }
}

//! Runtime log-level gate for the `log_*` macros.
//!
//! Levels, low → high: TRACE < DEBUG < INFO < WARN < ERROR < OFF. A message at
//! level L prints iff `L >= threshold`. Default is WARN (warnings + errors),
//! overridable at launch via `VECTOR_LOG=trace|debug|info|warn|error|off` or at
//! runtime via [`set_log_level`]. `log_info!`/`log_debug!`/`log_trace!` remain
//! compiled out entirely in release; the gate only narrows the dev firehose.

use std::sync::atomic::{AtomicU8, Ordering};

pub const LEVEL_TRACE: u8 = 0;
pub const LEVEL_DEBUG: u8 = 1;
pub const LEVEL_INFO: u8 = 2;
pub const LEVEL_WARN: u8 = 3;
pub const LEVEL_ERROR: u8 = 4;
pub const LEVEL_OFF: u8 = 5;

/// Default when `VECTOR_LOG` is unset: warnings + errors only.
const DEFAULT_LEVEL: u8 = LEVEL_WARN;
/// Sentinel = "not yet initialised from the environment".
const UNINIT: u8 = u8::MAX;

static LOG_LEVEL: AtomicU8 = AtomicU8::new(UNINIT);

fn parse_level(s: &str) -> Option<u8> {
    match s.trim().to_ascii_lowercase().as_str() {
        "trace" => Some(LEVEL_TRACE),
        "debug" => Some(LEVEL_DEBUG),
        "info" => Some(LEVEL_INFO),
        "warn" | "warning" => Some(LEVEL_WARN),
        "error" => Some(LEVEL_ERROR),
        "off" | "none" | "silent" => Some(LEVEL_OFF),
        _ => None,
    }
}

/// Active threshold, initialising from `VECTOR_LOG` on first read (benign race:
/// concurrent initialisers all compute the same value).
#[inline]
pub fn log_level() -> u8 {
    match LOG_LEVEL.load(Ordering::Relaxed) {
        UNINIT => {
            let lvl = std::env::var("VECTOR_LOG")
                .ok()
                .and_then(|v| parse_level(&v))
                .unwrap_or(DEFAULT_LEVEL);
            LOG_LEVEL.store(lvl, Ordering::Relaxed);
            lvl
        }
        v => v,
    }
}

/// Whether a message at `level` should print under the active threshold.
#[inline]
pub fn level_enabled(level: u8) -> bool {
    level >= log_level()
}

/// Override the threshold at runtime (e.g. a settings toggle).
pub fn set_log_level(level: u8) {
    LOG_LEVEL.store(level, Ordering::Relaxed);
}

/// Set the threshold by name (`trace|debug|info|warn|error|off`); returns false
/// on an unknown name.
pub fn set_log_level_str(s: &str) -> bool {
    match parse_level(s) {
        Some(l) => {
            set_log_level(l);
            true
        }
        None => false,
    }
}

// ── what a kept log may say ──

/// `line` with every npub, and every 64-digit hex key or id, cut to its first eight characters:
/// enough to tell two apart, and no file then holds anyone's whole address.
pub fn veil(line: &str) -> std::borrow::Cow<'_, str> {
    const KEPT: usize = 8;
    let bytes = line.as_bytes();
    let (mut out, mut copied, mut at) = (String::new(), 0, 0);
    while at < bytes.len() {
        if !bytes[at].is_ascii_alphanumeric() {
            at += 1;
            continue;
        }
        let run = bytes[at..].iter().take_while(|b| b.is_ascii_alphanumeric()).count();
        let word = &bytes[at..at + run];
        let key = (run >= 63 && (word.starts_with(b"npub1") || word.starts_with(b"nprofile1")))
            || (run == 64 && word.iter().all(u8::is_ascii_hexdigit));
        if key {
            let keep = if word[0] == b'n' { word.iter().position(|&b| b == b'1').map_or(KEPT, |p| p + 1 + KEPT / 2) } else { KEPT };
            out.push_str(&line[copied..at + keep]);
            out.push('…');
            copied = at + run;
        }
        at += run;
    }
    if copied == 0 {
        return line.into();
    }
    out.push_str(&line[copied..]);
    out.into()
}

#[cfg(test)]
mod veil_tests {
    use super::veil;

    #[test]
    fn whole_addresses_are_cut_and_the_rest_is_left() {
        let npub = format!("npub1{}", "q".repeat(58));
        let hex = "ab".repeat(32);
        let line = format!("ticket handed to {npub}, event {hex}: ok, é {}", "ab".repeat(20));
        assert_eq!(veil(&line), format!("ticket handed to npub1qqqq…, event abababab…: ok, é {}", "ab".repeat(20)));
        assert!(matches!(veil("nothing here"), std::borrow::Cow::Borrowed(_)));
        let once = veil(&line).into_owned();
        assert_eq!(veil(&once), once);
    }
}

// ── stderr ──

/// Every line to stderr, the crates' own `eprintln!` included: a failed write is ignored, so
/// printing never panics, and [`ration_stderr`] bounds what a loop can leave in a file.
pub fn stderr_line(line: std::fmt::Arguments) {
    stderr_record(format!("{line}\n").as_bytes());
}

/// [`stderr_line`] for bytes that end their own lines, as a logger hands them over.
pub fn stderr_record(record: &[u8]) {
    use std::io::Write;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(limiter) = ration().as_mut() {
        let mut out = Vec::new();
        rationed(limiter, record, web_time::Instant::now(), &mut out);
        let _ = std::io::stderr().write_all(&out);
        return;
    }
    let _ = std::io::stderr().write_all(record);
}

/// For a stderr that may be a file with no size limit: repeats are counted and floods held to
/// 32 MB a run. A GUI turns this on; a command line tool's output is left whole.
#[cfg(not(target_arch = "wasm32"))]
pub fn ration_stderr() {
    ration().get_or_insert_with(|| crate::loglimit::Limiter::new(STDERR_LIMITS, web_time::Instant::now()));
}

/// Writes what the ration still holds: at quit, and ahead of a crash report.
#[cfg(not(target_arch = "wasm32"))]
pub fn flush_stderr() {
    use std::io::Write;
    // Never wait: a panic may come from the thread holding the lock.
    let Ok(mut ration) = STDERR.try_lock() else { return };
    if let Some(limiter) = ration.as_mut() {
        let mut out = Vec::new();
        limiter.finish(&mut out);
        let _ = std::io::stderr().write_all(&out);
    }
}

#[cfg(not(target_arch = "wasm32"))]
const STDERR_LIMITS: crate::loglimit::Limits =
    crate::loglimit::Limits { burst: 4 << 20, rate: 4 << 10, total: 32 << 20, line: 4 << 10 };

#[cfg(not(target_arch = "wasm32"))]
static STDERR: std::sync::Mutex<Option<crate::loglimit::Limiter>> = std::sync::Mutex::new(None);

#[cfg(not(target_arch = "wasm32"))]
fn ration() -> std::sync::MutexGuard<'static, Option<crate::loglimit::Limiter>> {
    STDERR.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(not(target_arch = "wasm32"))]
fn rationed(limiter: &mut crate::loglimit::Limiter, record: &[u8], now: web_time::Instant, out: &mut Vec<u8>) {
    for line in record.strip_suffix(b"\n").unwrap_or(record).split(|&b| b == b'\n') {
        limiter.push(line, now, out);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod stderr_tests {
    use super::*;

    #[test]
    fn a_logger_in_a_loop_leaves_a_few_lines() {
        let (now, mut out) = (web_time::Instant::now(), Vec::new());
        let mut limiter = crate::loglimit::Limiter::new(STDERR_LIMITS, now);
        for i in 0..100_000 {
            rationed(&mut limiter, format!("[00:00:{:02} ERROR x] broken pipe\n", i % 60).as_bytes(), now, &mut out);
        }
        rationed(&mut limiter, b"two\nlines\n", now, &mut out);
        let out = String::from_utf8(out).unwrap();
        assert!(out.lines().count() == 6 && out.ends_with("repeated 99997 more times\ntwo\nlines\n"), "{out}");
    }
}

// ── Persistent-log sink ──────────────────────────────────────────────────
// The GUI keeps a user-copyable log file (Settings > Copy Logs); vector-core
// can't write it directly (no Tauri, no data-dir knowledge), so the shell
// registers a sink at startup and failure-class messages route through it.
// Unregistered (CLI/SDK/tests) = stderr only, exactly as before.

type PersistSink = Box<dyn Fn(&str) + Send + Sync>;

static PERSIST_SINK: std::sync::OnceLock<PersistSink> = std::sync::OnceLock::new();

/// Register the shell's persistent-log writer. First registration wins.
pub fn set_persist_sink(sink: impl Fn(&str) + Send + Sync + 'static) {
    let _ = PERSIST_SINK.set(Box::new(sink));
}

/// Route a pre-formatted line to the persistent log, if a sink is registered.
pub fn persist(line: &str) {
    if let Some(sink) = PERSIST_SINK.get() {
        sink(line);
    }
}

/// `YYYY-MM-DD HH:MM:SSZ` for the current instant, dependency-free (no chrono
/// in the tree). A bare clock time can't tell a support-log reader whether an
/// error predates a fix — the date is the whole point of a persistent log.
pub fn timestamp_utc() -> String {
    // device-clock: log lines keep the time the device showed.
    let secs = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format_unix_utc(secs)
}

/// Civil date from unix seconds (Howard Hinnant's `civil_from_days`).
pub fn format_unix_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let tod = secs % 86_400;
    // Shift the era so March is month 1 — makes the leap day the last day.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}Z",
        y,
        m,
        d,
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    )
}

#[cfg(test)]
mod ts_tests {
    use super::format_unix_utc;

    #[test]
    fn formats_known_instants() {
        assert_eq!(format_unix_utc(0), "1970-01-01 00:00:00Z");
        assert_eq!(format_unix_utc(1_000_000_000), "2001-09-09 01:46:40Z");
        // Leap day, and the last second of a leap year.
        assert_eq!(format_unix_utc(1_709_164_800), "2024-02-29 00:00:00Z");
        assert_eq!(format_unix_utc(1_735_689_599), "2024-12-31 23:59:59Z");
        assert_eq!(format_unix_utc(1_767_225_600), "2026-01-01 00:00:00Z");
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_namespace = console, js_name = log)]
    fn console_log(s: &str);
}

#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
pub fn console_line(line: &str) {
    console_log(line);
}

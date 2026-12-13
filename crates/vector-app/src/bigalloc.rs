//! Diagnostic builds (`alloc-owners`): who holds the process's large blocks. Each live
//! allocation of [`FROM`] bytes or more is kept with the code path that made it, and
//! [`report`] sums them by the first few of the app's own functions. Names and sizes only.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const FROM: usize = 64 << 10;
const DEPTH: usize = 40;

struct Block {
    size: usize,
    frames: [usize; DEPTH],
}

static LIVE: Mutex<Option<HashMap<usize, Block>>> = Mutex::new(None);
/// Bytes in [`LIVE`], and by path what it held when that was largest.
static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: Mutex<(usize, Option<ByPath>)> = Mutex::new((0, None));
/// The peak is written down again only past this much more, so a climb isn't copied per block.
const CLIMB: usize = 4 << 20;

/// Bytes and blocks by the stack that made them.
type ByPath = HashMap<[usize; DEPTH], (usize, usize)>;

fn by_path(live: &HashMap<usize, Block>) -> ByPath {
    let mut by = ByPath::new();
    for b in live.values() {
        let e = by.entry(b.frames).or_default();
        e.0 += b.size;
        e.1 += 1;
    }
    by
}

/// The process's counters when its footprint was largest.
static WORST: Mutex<Option<(f64, serde_json::Value)>> = Mutex::new(None);

/// Watches the footprint four times a second, for [`worst`].
pub fn watch() {
    // spawn-detached: reads the process's own counters for as long as it runs.
    crate::thread::spawn(|| {
        loop {
            let m = crate::memprobe::mem();
            let now = m["footprint"].as_f64().unwrap_or(0.);
            let mut worst = WORST.lock().unwrap_or_else(|e| e.into_inner());
            if worst.as_ref().is_none_or(|(was, _)| now > *was) {
                *worst = Some((now, m));
            }
            drop(worst);
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    });
}

/// The counters at the largest footprint since the last call.
pub fn worst() -> String {
    WORST.lock().unwrap_or_else(|e| e.into_inner()).take().map_or_else(String::new, |(_, m)| m.to_string())
}

/// Forgets the peak, for the next stretch of use to make its own.
pub fn reset_peak() {
    apart(|| *PEAK.lock().unwrap_or_else(|e| e.into_inner()) = (0, None));
}

thread_local! {
    /// The table's own allocations, and the backtrace's, are not recorded.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

fn apart(f: impl FnOnce()) {
    let _ = INSIDE.try_with(|inside| {
        if !inside.replace(true) {
            f();
            inside.set(false);
        }
    });
}

fn add(ptr: *mut u8, size: usize) {
    if ptr.is_null() || size < FROM {
        return;
    }
    apart(|| {
        let mut frames = [0; DEPTH];
        // SAFETY: fills at most DEPTH return addresses of this thread's own stack.
        unsafe { libc::backtrace(frames.as_mut_ptr().cast(), DEPTH as i32) };
        let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        let live = live.get_or_insert_with(HashMap::new);
        let was = live.insert(ptr as usize, Block { size, frames }).map_or(0, |b| b.size);
        let held = HELD.fetch_add(size, Ordering::Relaxed) + size - was;
        HELD.fetch_sub(was, Ordering::Relaxed);
        let mut peak = PEAK.lock().unwrap_or_else(|e| e.into_inner());
        if held > peak.0 + CLIMB {
            *peak = (held, Some(by_path(live)));
        }
    });
}

fn remove(ptr: *mut u8, size: usize) {
    if size < FROM {
        return;
    }
    apart(|| {
        if let Some(live) = LIVE.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            if let Some(b) = live.remove(&(ptr as usize)) {
                HELD.fetch_sub(b.size, Ordering::Relaxed);
            }
        }
    });
}

/// libmalloc's own hook, told of every allocation in the process: the frameworks' and C
/// libraries' as well as Rust's.
type Logger = unsafe extern "C" fn(kind: u32, zone: usize, a: usize, b: usize, result: usize, skip: u32);

unsafe extern "C" {
    static mut malloc_logger: Option<Logger>;
}

const ALLOC: u32 = 2;
const FREE: u32 = 4;

unsafe extern "C" fn logged(kind: u32, _zone: usize, a: usize, b: usize, result: usize, _skip: u32) {
    // Large blocks start on a page, so most frees are told apart without the table.
    let large = |p: usize| p != 0 && p & 0xfff == 0;
    match kind & (ALLOC | FREE) {
        ALLOC => add(result as *mut u8, a),
        FREE if large(a) => remove(a as *mut u8, FROM),
        // A realloc: from, size.
        k if k == ALLOC | FREE => {
            if large(a) {
                remove(a as *mut u8, FROM);
            }
            add(result as *mut u8, b);
        }
        _ => {}
    }
}

/// Starts recording; call before any thread starts.
pub fn start() {
    // SAFETY: set once, before other threads run; `logged` never allocates outside `apart`.
    unsafe { malloc_logger = Some(logged) };
}

fn name(ip: usize) -> Option<String> {
    // SAFETY: dladdr fills `info` for an address in a loaded image; the name is read while it is.
    unsafe {
        let mut info: libc::Dl_info = std::mem::zeroed();
        if libc::dladdr((ip - 1) as *const _, &mut info) == 0 || info.dli_sname.is_null() {
            return None;
        }
        let raw = std::ffi::CStr::from_ptr(info.dli_sname).to_string_lossy();
        let image = std::ffi::CStr::from_ptr(info.dli_fname).to_string_lossy();
        let image = image.rsplit('/').next().unwrap_or_default();
        let name = format!("{:#}", rustc_demangle::demangle(&raw));
        Some(if name.contains("::") { name } else { format!("{image}:{name}") })
    }
}

/// The largest holders now: total, blocks, and the path, innermost first.
pub fn report(most: usize) -> Vec<String> {
    describe(most, || LIVE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(by_path))
}

/// The largest holders when the most was held.
pub fn report_peak(most: usize) -> Vec<String> {
    describe(most, || PEAK.lock().unwrap_or_else(|e| e.into_inner()).1.clone())
}

fn describe(most: usize, by: impl FnOnce() -> Option<ByPath>) -> Vec<String> {
    let mut out = Vec::new();
    apart(|| {
        let by = by().unwrap_or_default();
        let mut names: HashMap<usize, Option<String>> = HashMap::new();
        let mut sums: HashMap<String, (usize, usize)> = HashMap::new();
        let (mut all, mut count) = (0, 0);
        for (frames, (bytes, n)) in by {
            let path: Vec<String> = frames
                .iter()
                .filter(|&&ip| ip > 1)
                .filter_map(|&ip| names.entry(ip).or_insert_with(|| name(ip)).clone())
                .filter(|n| !["alloc::", "core::", "std::", "<alloc", "<core", "<std", "hashbrown", "__r", "backtrace", "_R", "tokio::", "<tokio", "_pthread", "thread_start", "malloc", "_malloc", "calloc", "realloc", "_xzm", "xzm", "default_zone"].iter().any(|p| n.starts_with(p) || n.split_once(':').is_some_and(|(_, f)| f.starts_with(p))) && !n.contains("bigalloc"))
                .take(7)
                .map(|n| n.chars().take(110).collect())
                .collect();
            let e = sums.entry(path.join(" < ")).or_default();
            e.0 += bytes;
            e.1 += n;
            all += bytes;
            count += n;
        }
        let mb = |n: usize| n as f64 / 1048576.;
        out.push(format!("all {:.1} MB in {count} blocks", mb(all))); // i18n-exempt: log line
        let mut rows: Vec<_> = sums.into_iter().collect();
        rows.sort_by(|a, b| b.1.0.cmp(&a.1.0));
        out.extend(rows.into_iter().take(most).map(|(path, (bytes, n))| format!("{:.2} MB {n}x {path}", mb(bytes)))); // i18n-exempt: log line
    });
    out
}

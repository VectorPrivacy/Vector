//! A startup census in vector.log: what a cold boot fans out to (clients, sockets, reads, CPU).
//! Persisted like a network failure because the log file keeps nothing quieter.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Plane connections built: authed per plane key, and open per relay.
pub static PLANE_DIALS: AtomicU64 = AtomicU64::new(0);
pub static OPEN_DIALS: AtomicU64 = AtomicU64::new(0);
/// Relay frames that reached a community read's listener, its own or another read's.
pub static READ_FRAMES: AtomicU64 = AtomicU64::new(0);
/// Events those reads kept.
pub static READ_KEPT: AtomicU64 = AtomicU64::new(0);
/// Community reads listening on a relay now, and the most at once.
pub static READERS: AtomicU64 = AtomicU64::new(0);
pub static READERS_PEAK: AtomicU64 = AtomicU64::new(0);

/// Database connections taken, and the microseconds spent waiting for them.
pub static DB_READS: AtomicU64 = AtomicU64::new(0);
pub static DB_WRITES: AtomicU64 = AtomicU64::new(0);
pub static DB_WAIT_US: AtomicU64 = AtomicU64::new(0);
/// Of that wait, the writers' (queued behind the one write connection).
pub static DB_WRITE_WAIT_US: AtomicU64 = AtomicU64::new(0);
/// Milliseconds the reader's own fetches spent dialling and authenticating plane connections,
/// waiting for a read slot on an open plane socket, and waiting for the write connection.
pub static FOREGROUND_DIAL_MS: AtomicU64 = AtomicU64::new(0);
pub static FOREGROUND_SLOT_MS: AtomicU64 = AtomicU64::new(0);
pub static FOREGROUND_WRITE_WAIT_MS: AtomicU64 = AtomicU64::new(0);

/// The reader's own fetch phases so far: (dialling, read slots, write waits) in milliseconds.
pub fn foreground_phases() -> (u64, u64, u64) {
    (FOREGROUND_DIAL_MS.load(Relaxed), FOREGROUND_SLOT_MS.load(Relaxed), FOREGROUND_WRITE_WAIT_MS.load(Relaxed))
}

/// Connections opened past the pools, and page caches released on a connection's return.
pub static DB_PASSING_READS: AtomicU64 = AtomicU64::new(0);
pub static DB_OWN_WRITES: AtomicU64 = AtomicU64::new(0);
pub static DB_TRIMS: AtomicU64 = AtomicU64::new(0);

/// Whether the census is running: what only it reads is gathered only then.
static OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Each statement's runs, total and longest microseconds, while the census runs.
type Statements = std::collections::HashMap<String, (u64, u64, u64)>;
static STATEMENTS: std::sync::Mutex<Option<Statements>> = std::sync::Mutex::new(None);

/// The first 100 characters of `sql` with its whitespace collapsed.
fn statement_key(sql: &str) -> String {
    let mut key = String::with_capacity(100);
    let chars = sql.split_whitespace().flat_map(|w| std::iter::once(' ').chain(w.chars()));
    key.extend(chars.skip(1).take(100));
    key
}

pub fn census_open() -> bool {
    OPEN.load(Relaxed)
}

/// SQLite's word on a statement it finished: its text (parameters unbound) and its run time.
pub fn note_sql(sql: &str, took: std::time::Duration) {
    if !OPEN.load(Relaxed) {
        return;
    }
    let key = statement_key(sql);
    let us = took.as_micros() as u64;
    let mut all = STATEMENTS.lock().unwrap_or_else(|e| e.into_inner());
    let e = all.get_or_insert_with(Default::default).entry(key).or_default();
    e.0 += 1;
    e.1 += us;
    e.2 = e.2.max(us);
}

#[cfg(test)]
/// How long `f` took and how many statements it ran.
pub(crate) fn counting_statements(f: impl FnOnce()) -> (std::time::Duration, u64) {
    *STATEMENTS.lock().unwrap() = None;
    OPEN.store(true, Relaxed);
    let t = web_time::Instant::now();
    f();
    let took = t.elapsed();
    OPEN.store(false, Relaxed);
    let runs = STATEMENTS.lock().unwrap().take().map_or(0, |m| m.values().map(|v| v.0).sum());
    (took, runs)
}

/// Settings rows written while the census runs, by family: the key with its ids dropped.
static SETTING_WRITES: std::sync::Mutex<Option<std::collections::HashMap<String, (u64, u64)>>> = std::sync::Mutex::new(None);

pub fn note_setting_write(key: &str, bytes: usize) {
    if !OPEN.load(Relaxed) {
        return;
    }
    let family: String = key.split([':', '_']).filter(|p| !p.is_empty() && !p.bytes().all(|b| b.is_ascii_hexdigit() || b.is_ascii_digit())).collect::<Vec<_>>().join("_");
    let mut all = SETTING_WRITES.lock().unwrap_or_else(|e| e.into_inner());
    let e = all.get_or_insert_with(Default::default).entry(family).or_default();
    e.0 += 1;
    e.1 += bytes as u64;
}

/// The five settings families most written, by bytes.
fn setting_writes() -> String {
    let all = SETTING_WRITES.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = all.as_ref() else { return String::new() };
    let mut v: Vec<_> = m.iter().collect();
    v.sort_by(|a, b| b.1 .1.cmp(&a.1 .1));
    v.iter().take(5).map(|(k, (n, bytes))| format!(" {k} x{n} {}KB", bytes / 1000)).collect()
}

/// The five statements that ran longest in all.
fn costliest() -> String {
    let all = STATEMENTS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = all.as_ref() else { return String::new() };
    let mut v: Vec<_> = m.iter().collect();
    v.sort_by(|a, b| b.1 .1.cmp(&a.1 .1));
    v.iter().take(5).map(|(sql, (n, us, max))| format!(" [x{n} {}ms max {}ms: {sql}]", us / 1000, max / 1000)).collect()
}

/// Connections held past `SLOW_HOLD`, by where they were taken: (writer, file, line) to count
/// and total milliseconds.
type Holds = std::collections::HashMap<(bool, &'static str, u32), (u64, u64)>;
static SLOW_HOLDS: std::sync::Mutex<Option<Holds>> = std::sync::Mutex::new(None);

pub fn note_slow_hold(writer: bool, at: &'static std::panic::Location<'static>, held: std::time::Duration) {
    let mut holds = SLOW_HOLDS.lock().unwrap_or_else(|e| e.into_inner());
    let e = holds.get_or_insert_with(Default::default).entry((writer, at.file(), at.line())).or_default();
    e.0 += 1;
    e.1 += held.as_millis() as u64;
}

/// The three call sites that held connections longest in all.
fn slowest() -> String {
    let holds = SLOW_HOLDS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(h) = holds.as_ref() else { return String::new() };
    let mut v: Vec<_> = h.iter().collect();
    v.sort_by(|a, b| b.1 .1.cmp(&a.1 .1));
    v.iter()
        .take(3)
        .map(|((w, f, l), (n, ms))| format!(" {}{}:{} x{} {}ms", if *w { "w " } else { "" }, f.rsplit('/').next().unwrap_or(f), l, n, ms))
        .collect()
}

/// Database pages written and the call site that wrote them, since launch.
type Pages = std::collections::HashMap<(&'static str, u32), (u64, u64)>;
static PAGES: std::sync::Mutex<Option<Pages>> = std::sync::Mutex::new(None);
/// SQLite's default page, which every Vector database uses.
const PAGE_BYTES: u64 = 4096;

pub fn note_pages(at: &'static std::panic::Location<'static>, pages: i32) {
    let Ok(pages @ 1..) = u64::try_from(pages) else { return };
    let mut all = PAGES.lock().unwrap_or_else(|e| e.into_inner());
    let e = all.get_or_insert_with(Default::default).entry((at.file(), at.line())).or_default();
    e.0 += 1;
    e.1 += pages;
}

/// Megabytes written to the database's log since launch, and the five sites that wrote most.
pub fn heaviest_writers() -> String {
    let all = PAGES.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = all.as_ref() else { return "0.0 MB".into() };
    let mb = |pages: u64| (pages * PAGE_BYTES) as f64 / 1e6;
    let mut v: Vec<_> = m.iter().collect();
    v.sort_by(|a, b| b.1 .1.cmp(&a.1 .1));
    let total = mb(v.iter().map(|(_, (_, p))| p).sum());
    let top: String = v.iter().take(5).map(|((f, l), (n, p))| format!(" {}:{l} x{n} {:.1}", f.rsplit('/').next().unwrap_or(f), mb(*p))).collect();
    format!("{total:.1} MB:{top}")
}

pub fn note_db(c: &AtomicU64, asked: web_time::Instant) {
    note(c);
    let us = asked.elapsed().as_micros() as u64;
    DB_WAIT_US.fetch_add(us, Relaxed);
    if std::ptr::eq(c, &DB_WRITES) {
        DB_WRITE_WAIT_US.fetch_add(us, Relaxed);
        if crate::community::cache::is_foreground() {
            FOREGROUND_WRITE_WAIT_MS.fetch_add(us / 1000, Relaxed);
        }
    }
}

/// A read listening until dropped.
pub struct Reader;

impl Reader {
    pub fn new() -> Self {
        let now = READERS.fetch_add(1, Relaxed) + 1;
        READERS_PEAK.fetch_max(now, Relaxed);
        Reader
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        READERS.fetch_sub(1, Relaxed);
    }
}

/// Community reads asked of relays.
pub static FETCHES: AtomicU64 = AtomicU64::new(0);

/// When the latest login began, for the census and the focused pages.
static START: std::sync::Mutex<Option<web_time::Instant>> = std::sync::Mutex::new(None);
/// The census running now: a login's census supersedes the one before, which stops quietly.
static RUN: AtomicU64 = AtomicU64::new(0);

fn start() -> Option<web_time::Instant> {
    *START.lock().unwrap_or_else(|e| e.into_inner())
}

/// A channel opened in the census window has its newest page: how long that took, and since login.
/// `dialled`: connections dialled while it was read, which it may have waited on; `phases`, how
/// long the reader's own fetches spent meanwhile dialling, waiting for a read slot and waiting
/// for the write connection (see [`foreground_phases`]).
pub fn note_focused(took: std::time::Duration, dialled: u64, phases: (u64, u64, u64)) {
    let Some(start) = start() else { return };
    if start.elapsed() > std::time::Duration::from_secs(300) {
        return;
    }
    crate::log_net_fail!(
        "[boot-probe] focused page in {} ms, {} ms after login, plane dials {} ({} during it), its own: dialling {} ms, read slots {} ms, write waits {} ms",
        took.as_millis(),
        start.elapsed().as_millis(),
        PLANE_DIALS.load(Relaxed),
        dialled,
        phases.0,
        phases.1,
        phases.2
    );
}

/// Plane and open connections dialled so far.
pub fn dials() -> u64 {
    PLANE_DIALS.load(Relaxed) + OPEN_DIALS.load(Relaxed)
}

pub fn note(c: &AtomicU64) {
    c.fetch_add(1, Relaxed);
}

/// Planes dialled, told apart: a dial of one already dialled is the pool's churn.
static PLANES_SEEN: std::sync::Mutex<Option<std::collections::HashSet<String>>> = std::sync::Mutex::new(None);

pub fn note_plane(key: &str) {
    note(&PLANE_DIALS);
    let mut seen = PLANES_SEEN.lock().unwrap_or_else(|e| e.into_inner());
    seen.get_or_insert_with(Default::default).insert(key.to_string());
}

fn planes_seen() -> usize {
    PLANES_SEEN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(0, |s| s.len())
}

#[cfg(not(target_arch = "wasm32"))]
/// One line every 10 s for the first 5 minutes after login.
pub async fn run() {
    let start = web_time::Instant::now();
    *START.lock().unwrap_or_else(|e| e.into_inner()) = Some(start);
    let run = RUN.fetch_add(1, Relaxed) + 1;
    OPEN.store(true, Relaxed);
    let mut last = rusage();
    for _ in 0..30 {
        crate::rt::time::sleep(std::time::Duration::from_secs(10)).await;
        if RUN.load(Relaxed) != run {
            return;
        }
        let (pooled, open, mut clients) = crate::community::transport::plane_census();
        if let Some(main) = crate::state::nostr_client() {
            clients.push(main);
        }
        let (mut handles, mut connected) = (0usize, 0usize);
        for c in &clients {
            for r in c.relays().all().await.values() {
                handles += 1;
                connected += usize::from(r.status() == nostr_sdk::prelude::RelayStatus::Connected);
            }
        }
        let now = rusage();
        let tasks = tokio::runtime::Handle::try_current().map_or(0, |h| h.metrics().num_alive_tasks());
        crate::log_net_fail!(
            "[boot-probe] t={}s clients={} (pooled {} open {}) relays={} connected={} dials plane={} ({} distinct) open={} fetches={} frames {} kept {} readers peak {} db r {} w {} wait {}ms (writers {}ms) passing {} own-writes {} wrote {} trims {} slow[{}] sql[{}] settings[{}] tasks={} cpu+10s user={:.1}s sys={:.1}s csw={}",
            start.elapsed().as_secs(),
            clients.len(),
            pooled,
            open,
            handles,
            connected,
            PLANE_DIALS.load(Relaxed),
            planes_seen(),
            OPEN_DIALS.load(Relaxed),
            FETCHES.load(Relaxed),
            READ_FRAMES.load(Relaxed),
            READ_KEPT.load(Relaxed),
            READERS_PEAK.load(Relaxed),
            DB_READS.load(Relaxed),
            DB_WRITES.load(Relaxed),
            DB_WAIT_US.load(Relaxed) / 1000,
            DB_WRITE_WAIT_US.load(Relaxed) / 1000,
            DB_PASSING_READS.load(Relaxed),
            DB_OWN_WRITES.load(Relaxed),
            heaviest_writers(),
            DB_TRIMS.load(Relaxed),
            slowest(),
            costliest(),
            setting_writes(),
            tasks,
            now.0 - last.0,
            now.1 - last.1,
            now.2.saturating_sub(last.2),
        );
        last = now;
    }
    if RUN.load(Relaxed) == run {
        OPEN.store(false, Relaxed);
        *STATEMENTS.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *SETTING_WRITES.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

#[cfg(all(unix, not(target_arch = "wasm32")))]
/// This process's user and system CPU seconds and context switches so far.
fn rusage() -> (f64, f64, u64) {
    let mut u: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: getrusage fills the struct it is given.
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut u) } != 0 {
        return (0., 0., 0);
    }
    let secs = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1e6;
    (secs(u.ru_utime), secs(u.ru_stime), (u.ru_nvcsw + u.ru_nivcsw) as u64)
}

#[cfg(all(not(unix), not(target_arch = "wasm32")))]
fn rusage() -> (f64, f64, u64) {
    (0., 0., 0)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_statement_key_is_collapsed_and_cut() {
        for sql in ["", "  \n ", "SELECT  1", "\n  SELECT a,\n\t b FROM t  ", &"é  x ".repeat(80)] {
            let joined: String = sql.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(100).collect();
            assert_eq!(super::statement_key(sql), joined, "{sql:?}");
        }
    }
}

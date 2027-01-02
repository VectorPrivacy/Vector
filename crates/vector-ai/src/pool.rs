//! Worker threads for kernels too small to pay for a spawn, or a wake, each: they watch for work a
//! moment before sleeping.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;

#[cfg(not(target_family = "wasm"))]
use std::time::Instant;
// A browser has no std clock.
#[cfg(target_family = "wasm")]
use web_time::Instant;

thread_local! {
    static SERIAL: Cell<bool> = const { Cell::new(false) };
}

/// Makes this thread run its kernels on itself: for a caller that already has one thread per
/// task, whose kernels would only queue behind each other's on the shared pool.
pub fn run_serial_here() {
    SERIAL.with(|s| s.set(true));
}

/// Threads a kernel on this thread may split across.
pub fn threads() -> usize {
    if SERIAL.with(Cell::get) { 1 } else { crate::cpu::cores() }
}

/// How long an idle worker keeps watching: longer than the gap between one kernel and the next.
const WATCH: Duration = Duration::from_micros(200);

/// One [`Pool::run`]'s calls.
struct Task {
    /// Borrowed from the caller, who waits for `done` to reach `n`.
    call: *const (dyn Fn(usize) + Sync),
    n: usize,
    next: AtomicUsize,
    done: AtomicUsize,
}

// SAFETY: `call` is `Sync` and outlives every use, and the rest is atomics.
unsafe impl Send for Task {}
unsafe impl Sync for Task {}

impl Task {
    /// Makes calls until none are left to take.
    fn work(&self) {
        loop {
            let i = self.next.fetch_add(1, Ordering::Relaxed);
            if i >= self.n {
                return;
            }
            // Counted even if the call unwinds, or the caller would wait for ever.
            struct Done<'a>(&'a AtomicUsize);
            impl Drop for Done<'_> {
                fn drop(&mut self) {
                    self.0.fetch_add(1, Ordering::Release);
                }
            }
            let _done = Done(&self.done);
            // SAFETY: an index below `n` was taken, so the caller is still waiting.
            let call = unsafe { &*self.call };
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| call(i))).is_err() {
                // The panic hook has reported it; the worker lives on.
            }
        }
    }
}

struct Queue {
    tasks: Vec<Arc<Task>>,
    sleepers: usize,
}

struct Shared {
    queue: Mutex<Queue>,
    /// Bumped for each task, for watchers to see without locking.
    posted: AtomicUsize,
    wake: Condvar,
    closed: AtomicBool,
    /// Workers that are running: a browser starts them only once their parent yields.
    started: AtomicUsize,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn work(&self) {
        loop {
            let (seen, task) = {
                let queue = self.lock();
                let seen = self.posted.load(Ordering::Relaxed);
                let task = queue.tasks.iter().find(|t| t.next.load(Ordering::Relaxed) < t.n).cloned();
                (seen, task)
            };
            if let Some(task) = task {
                task.work();
                continue;
            }
            if self.closed.load(Ordering::Relaxed) {
                return;
            }
            let since = Instant::now();
            let mut spins = 0u32;
            while self.posted.load(Ordering::Relaxed) == seen && !self.closed.load(Ordering::Relaxed) {
                std::hint::spin_loop();
                spins = spins.wrapping_add(1);
                if spins % 64 == 0 && since.elapsed() >= WATCH {
                    let mut queue = self.lock();
                    while self.posted.load(Ordering::Relaxed) == seen && !self.closed.load(Ordering::Relaxed) {
                        queue.sleepers += 1;
                        queue = self.wake.wait(queue).unwrap_or_else(|e| e.into_inner());
                        queue.sleepers -= 1;
                    }
                }
            }
        }
    }
}

pub struct Pool {
    shared: Arc<Shared>,
    workers: usize,
}

impl Pool {
    /// `threads` counting the caller's own. Workers that can't start leave their calls to the
    /// caller.
    pub fn new(threads: usize) -> Pool {
        let shared = Arc::new(Shared {
            queue: Mutex::new(Queue { tasks: Vec::new(), sleepers: 0 }),
            posted: AtomicUsize::new(0),
            wake: Condvar::new(),
            closed: AtomicBool::new(false),
            started: AtomicUsize::new(0),
        });
        let workers = (0..threads.saturating_sub(1))
            .filter(|i| {
                let shared = shared.clone();
                start(format!("ai-worker-{i}"), move || {
                    shared.started.fetch_add(1, Ordering::Relaxed);
                    shared.work();
                })
            })
            .count();
        Pool { shared, workers }
    }

    /// Whether every worker has come up. Until then `run` leaves more to its caller.
    pub fn ready(&self) -> bool {
        self.shared.started.load(Ordering::Relaxed) >= self.workers
    }

    /// Calls `f(0..n)` across the workers and returns when every call is done.
    pub fn run(&self, n: usize, f: impl Fn(usize) + Sync) {
        if n <= 1 || self.workers == 0 || SERIAL.with(Cell::get) {
            (0..n).for_each(f);
            return;
        }
        let call: &(dyn Fn(usize) + Sync) = &f;
        // SAFETY: only the lifetime changes, and this returns after the last call has.
        let call: *const (dyn Fn(usize) + Sync) = unsafe { std::mem::transmute(call) };
        let task = Arc::new(Task { call, n, next: AtomicUsize::new(0), done: AtomicUsize::new(0) });
        {
            let mut queue = self.shared.lock();
            queue.tasks.push(task.clone());
            self.shared.posted.fetch_add(1, Ordering::Relaxed);
            if queue.sleepers > 0 {
                self.shared.wake.notify_all();
            }
        }
        task.work();
        let mut spins = 0u32;
        while task.done.load(Ordering::Acquire) < n {
            spins += 1;
            if spins < 1 << 12 {
                std::hint::spin_loop();
            } else {
                std::thread::yield_now();
            }
        }
        self.shared.lock().tasks.retain(|t| !Arc::ptr_eq(t, &task));
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        let _queue = self.shared.lock();
        self.shared.closed.store(true, Ordering::Relaxed);
        self.shared.wake.notify_all();
    }
}

#[cfg(not(target_family = "wasm"))]
fn start(name: String, work: impl FnOnce() + Send + 'static) -> bool {
    // spawn-detached: compute on bytes in hand, no account state.
    std::thread::Builder::new().name(name).spawn(work).is_ok()
}

#[cfg(target_family = "wasm")]
fn start(_: String, work: impl FnOnce() + Send + 'static) -> bool {
    web::HOST.get().is_some_and(|host| (host.spawn)(Box::new(work)))
}

/// A browser's threads are web workers, which only the page's scripts know how to start.
#[cfg(target_family = "wasm")]
pub mod web {
    pub type Job = Box<dyn FnOnce() + Send>;

    pub(crate) struct Host {
        pub threads: usize,
        pub spawn: fn(Job) -> bool,
    }

    pub(crate) static HOST: std::sync::OnceLock<Host> = std::sync::OnceLock::new();

    /// Gives the pool `threads` to run on, the caller's included: `spawn` runs a job on a new
    /// one and says whether it could. Before the pool's first use.
    pub fn set_threads(threads: usize, spawn: fn(Job) -> bool) {
        let _ = HOST.set(Host { threads: threads.max(1), spawn });
    }
}

static SHARED: Mutex<Option<Arc<Pool>>> = Mutex::new(None);

/// The process's pool, one thread a core, started at first use.
pub fn shared() -> Arc<Pool> {
    let mut held = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    held.get_or_insert_with(|| Arc::new(Pool::new(crate::cpu::cores()))).clone()
}

/// Lets the shared workers exit once the work in flight is done; the next use starts them again.
pub fn release() {
    *SHARED.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_index_runs_once() {
        for threads in [1, 2, 8] {
            let pool = Pool::new(threads);
            for n in [0, 1, 7, 100] {
                let seen: Vec<AtomicUsize> = (0..n).map(|_| AtomicUsize::new(0)).collect();
                pool.run(n, |i| {
                    seen[i].fetch_add(1, Ordering::Relaxed);
                });
                assert!(seen.iter().all(|s| s.load(Ordering::Relaxed) == 1), "{threads} threads, {n} jobs");
            }
        }
    }

    #[test]
    fn callers_share_it_and_sleepers_wake() {
        let pool = Arc::new(Pool::new(4));
        let total = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..3 {
                s.spawn(|| {
                    for round in 0..50 {
                        if round % 10 == 0 {
                            std::thread::sleep(WATCH * 2);
                        }
                        pool.run(9, |_| {
                            total.fetch_add(1, Ordering::Relaxed);
                        });
                    }
                });
            }
        });
        assert_eq!(total.load(Ordering::Relaxed), 3 * 50 * 9);
    }
}

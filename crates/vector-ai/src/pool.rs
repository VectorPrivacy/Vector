//! Worker threads for kernels too small to pay for a spawn each.

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};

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

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct Pool {
    txs: Vec<mpsc::Sender<Job>>,
    next: AtomicUsize,
}

impl Pool {
    /// `threads` counting the caller's own. Workers that can't start leave their jobs to the
    /// caller.
    pub fn new(threads: usize) -> Pool {
        let txs = (0..threads.saturating_sub(1))
            .map(|i| {
                let (tx, rx) = mpsc::channel::<Job>();
                // spawn-detached: compute on bytes in hand, no account state.
                let _ = std::thread::Builder::new().name(format!("ai-worker-{i}")).spawn(move || {
                    while let Ok(job) = rx.recv() {
                        job();
                    }
                });
                tx
            })
            .collect();
        Pool { txs, next: AtomicUsize::new(0) }
    }

    /// Hands one closure to a worker.
    ///
    /// # Safety
    /// Everything `f` borrows must outlive it: the caller waits for it to be dropped.
    unsafe fn submit<'a>(&self, f: impl FnOnce() + Send + 'a) {
        if self.txs.is_empty() {
            f();
            return;
        }
        let i = self.next.fetch_add(1, Ordering::Relaxed) % self.txs.len();
        let job: Box<dyn FnOnce() + Send + 'a> = Box::new(f);
        // SAFETY: only the lifetime changes, and the caller keeps the borrows alive.
        let job: Job = unsafe { std::mem::transmute::<Box<dyn FnOnce() + Send + 'a>, Job>(job) };
        if let Err(e) = self.txs[i].send(job) {
            (e.0)();
        }
    }

    /// Calls `f(0..n)` across the workers and returns when every call is done.
    pub fn run(&self, n: usize, f: impl Fn(usize) + Sync) {
        if n <= 1 || self.txs.is_empty() || SERIAL.with(Cell::get) {
            (0..n).for_each(f);
            return;
        }
        let (tx, rx) = mpsc::channel::<()>();
        for i in 0..n {
            let done = tx.clone();
            let f = &f;
            // SAFETY: the loop below blocks until every job has dropped its sender.
            unsafe {
                self.submit(move || {
                    f(i);
                    drop(done);
                });
            }
        }
        drop(tx);
        for () in rx {}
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
}

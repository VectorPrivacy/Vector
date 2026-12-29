//! Numbered jobs shared between threads.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

/// Runs `work` on up to `extra` threads besides the caller and on the caller, returning once
/// every run has.
pub type Spread = fn(extra: usize, work: &(dyn Fn() + Sync));

static SPREAD: OnceLock<Spread> = OnceLock::new();

/// Replaces how an encode's extra threads are run, for targets where std can't start them.
/// The first call wins.
pub fn set_spread(spread: Spread) {
    let _ = SPREAD.set(spread);
}

fn scoped(extra: usize, work: &(dyn Fn() + Sync)) {
    std::thread::scope(|s| {
        for _ in 0..extra {
            s.spawn(work);
        }
        work();
    });
}

/// Runs `job` for every index on up to `threads` threads, each with state of its own. Returns
/// the results in index order and every thread's state.
pub(crate) fn parallel<T: Send, S: Send>(
    count: usize,
    threads: usize,
    state: impl Fn() -> S + Sync,
    job: impl Fn(&mut S, usize) -> T + Sync,
) -> (Vec<T>, Vec<S>) {
    let extra = threads.min(count).saturating_sub(1);
    let next = AtomicUsize::new(0);
    let finished: Mutex<(Vec<(usize, T)>, Vec<S>)> = Mutex::new((Vec::new(), Vec::new()));
    let work = || {
        let (mut own, mut done) = (state(), Vec::new());
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= count {
                break;
            }
            done.push((i, job(&mut own, i)));
        }
        let mut finished = finished.lock().expect("no job panicked holding it");
        finished.0.append(&mut done);
        finished.1.push(own);
    };
    if extra == 0 {
        work();
    } else {
        SPREAD.get().copied().unwrap_or(scoped)(extra, &work);
    }
    let (mut all, states) = finished.into_inner().expect("every job finished");
    all.sort_unstable_by_key(|(i, _)| *i);
    (all.into_iter().map(|(_, t)| t).collect(), states)
}

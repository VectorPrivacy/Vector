//! Scoped threads over numbered jobs.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Runs `job` for every index on up to `threads` threads, each with state of its own. Returns
/// the results in index order and every thread's state.
pub(crate) fn parallel<T: Send, S: Send>(
    count: usize,
    threads: usize,
    state: impl Fn() -> S + Sync,
    job: impl Fn(&mut S, usize) -> T + Sync,
) -> (Vec<T>, Vec<S>) {
    let threads = threads.min(count);
    let next = AtomicUsize::new(0);
    let worker = || {
        let (mut own, mut done) = (state(), Vec::new());
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= count {
                return (done, own);
            }
            done.push((i, job(&mut own, i)));
        }
    };
    let (mut all, states): (Vec<(usize, T)>, Vec<S>) = std::thread::scope(|s| {
        let others: Vec<_> = (1..threads).map(|_| s.spawn(worker)).collect();
        let (mut all, own) = worker();
        let mut states = vec![own];
        for other in others {
            match other.join() {
                Ok((done, own)) => {
                    all.extend(done);
                    states.push(own);
                }
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        (all, states)
    });
    all.sort_unstable_by_key(|(i, _)| *i);
    (all.into_iter().map(|(_, t)| t).collect(), states)
}

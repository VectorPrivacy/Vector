//! Work that shouldn't be cut short. Whoever does it takes a [`hold`] for as long as it runs; a
//! client watches [`changes`] and asks before it quits. No client can stop a crash or a power cut,
//! so work held here must still finish or undo itself on the next start.

use std::sync::{LazyLock, Mutex};
use tokio::sync::watch;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Work {
    /// A Community moving to new relays, its history included.
    RelayMove,
}

// The process's, not an account's: quitting ends every account's work.
static HELD: LazyLock<(Mutex<Vec<Work>>, watch::Sender<Option<Work>>)> = LazyLock::new(|| (Mutex::new(Vec::new()), watch::channel(None).0));

/// Marks `work` as under way until dropped.
#[must_use]
pub struct Hold(Work);

pub fn hold(work: Work) -> Hold {
    change(|held| held.push(work));
    Hold(work)
}

impl Drop for Hold {
    fn drop(&mut self) {
        change(|held| {
            if let Some(i) = held.iter().position(|w| *w == self.0) {
                held.swap_remove(i);
            }
        });
    }
}

fn change(edit: impl FnOnce(&mut Vec<Work>)) {
    let mut held = HELD.0.lock().unwrap_or_else(|e| e.into_inner());
    edit(&mut held);
    // Sent under the lock, so two changes can't be told out of order.
    let now = held.iter().min().copied();
    HELD.1.send_if_modified(|was| std::mem::replace(was, now) != now);
}

/// The work under way, if any.
pub fn held() -> Option<Work> {
    *HELD.1.borrow()
}

/// Hears each time work starts or the last of it ends.
pub fn changes() -> watch::Receiver<Option<Work>> {
    HELD.1.subscribe()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_is_held_until_the_last_of_it_ends() {
        let _alone = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let mut rx = changes();
        rx.mark_unchanged();
        let a = hold(Work::RelayMove);
        let b = hold(Work::RelayMove);
        assert!(rx.has_changed().unwrap());
        assert_eq!(*rx.borrow_and_update(), Some(Work::RelayMove));
        drop(a);
        assert_eq!(held(), Some(Work::RelayMove));
        assert!(!rx.has_changed().unwrap(), "the same work still runs");
        drop(b);
        assert_eq!((rx.has_changed().unwrap(), held()), (true, None));
    }
}

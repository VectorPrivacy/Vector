//! What a host shows while the database is being brought up to date: whether work is under way,
//! for how long, and how far along. Atomics, read as often as a frame and never waited on.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};

/// Pieces of work open, one inside another.
static OPEN: AtomicU32 = AtomicU32::new(0);
static SINCE_MS: AtomicU64 = AtomicU64::new(0);
static ENDED_MS: AtomicU64 = AtomicU64::new(0);
/// Work beginning this soon after the last is more of the same upgrade, and keeps its clock.
const APART_MS: u64 = 1000;
/// Thousandths done; [`UNKNOWN`] for work that can't tell.
static DONE: AtomicU32 = AtomicU32::new(UNKNOWN);
const UNKNOWN: u32 = u32::MAX;
/// Upgrades begun.
#[cfg(test)]
static SEEN: AtomicU32 = AtomicU32::new(0);

/// An upgrade under way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Progress {
    pub running: std::time::Duration,
    /// How far along, 0 to 1, for work that can tell.
    pub done: Option<f32>,
}

/// The upgrade under way, if any. A small account's takes milliseconds: show one only once it has
/// run a while.
pub fn progress() -> Option<Progress> {
    if OPEN.load(Relaxed) == 0 {
        return None;
    }
    let done = DONE.load(Relaxed);
    Some(Progress {
        running: std::time::Duration::from_millis(now().saturating_sub(SINCE_MS.load(Relaxed))),
        done: (done != UNKNOWN).then(|| done as f32 / 1000.),
    })
}

// device-clock: times a wait shown on screen, and the web's threads share no other clock.
fn now() -> u64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Work reported until dropped.
pub(crate) struct Working(());

pub(crate) fn begin() -> Working {
    if OPEN.fetch_add(1, Relaxed) == 0 {
        let now = now();
        if now.saturating_sub(ENDED_MS.load(Relaxed)) > APART_MS {
            SINCE_MS.store(now, Relaxed);
        }
        #[cfg(test)]
        SEEN.fetch_add(1, Relaxed);
    }
    DONE.store(UNKNOWN, Relaxed);
    Working(())
}

impl Drop for Working {
    fn drop(&mut self) {
        ENDED_MS.store(now(), Relaxed);
        OPEN.fetch_sub(1, Relaxed);
        DONE.store(UNKNOWN, Relaxed);
    }
}

/// Report `done`, 0 to 1. Nothing while no work is open.
pub(crate) fn at(done: f32) {
    if OPEN.load(Relaxed) > 0 {
        DONE.store((done.clamp(0., 1.) * 1000.) as u32, Relaxed);
    }
}

/// What runs from here on can't tell how far along it is.
pub(crate) fn unmeasured() {
    DONE.store(UNKNOWN, Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_upgrade_shows_from_its_start_until_its_last_piece_ends() {
        let (_tmp, _guard) = crate::db::community::test_db();
        assert_eq!(progress(), None);
        at(0.5);
        assert_eq!(progress(), None, "nothing under way");
        let whole = begin();
        assert_eq!(progress().unwrap().done, None);
        at(0.25);
        assert_eq!(progress().unwrap().done, Some(0.25));
        at(7.);
        assert_eq!(progress().unwrap().done, Some(1.));
        unmeasured();
        assert_eq!(progress().unwrap().done, None);
        let part = begin();
        assert_eq!(progress().unwrap().done, None, "a piece that has yet to say");
        drop(part);
        assert!(progress().is_some());
        std::thread::sleep(std::time::Duration::from_millis(30));
        drop(whole);
        assert_eq!(progress(), None);
        let next = begin();
        assert!(progress().unwrap().running.as_millis() >= 30, "one wait, one clock");
        drop(next);
    }

    #[test]
    fn opening_an_older_database_is_an_upgrade_and_a_current_one_is_not() {
        let (_tmp, _guard) = crate::db::community::test_db();
        let account = crate::db::get_current_account().unwrap();
        let path = crate::db::account_dir(&account).unwrap().join("vector.db");
        rusqlite::Connection::open(path).unwrap().execute("DELETE FROM schema_migrations WHERE id >= 141", []).unwrap();
        SEEN.store(0, Relaxed);
        crate::db::close_database();
        crate::db::init_database(&account).unwrap();
        let first = SEEN.swap(0, Relaxed);
        crate::db::close_database();
        crate::db::init_database(&account).unwrap();
        assert_eq!((first, SEEN.load(Relaxed)), (1, 0));
        assert_eq!(progress(), None);
    }
}

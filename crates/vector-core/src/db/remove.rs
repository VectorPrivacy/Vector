//! Taking an account's files off this device. Windows refuses to delete a file that is open, so
//! every connection to the account is closed first, and what still cannot go is owed to a later run.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use super::Session;

/// Every session bound to a database and still referenced: a task may hold an account's session,
/// and so its connections, long after a switch.
static BOUND: Mutex<Vec<Weak<Session>>> = Mutex::new(Vec::new());

/// Suffix of the note, beside the account directories, that one is still to be removed.
const OWED: &str = ".removing";

pub(super) fn track(session: &Arc<Session>) {
    let mut all = BOUND.lock().unwrap_or_else(|e| e.into_inner());
    all.retain(|s| s.strong_count() > 0);
    all.push(Arc::downgrade(session));
}

impl Session {
    pub(super) fn is_sealed(&self) -> bool {
        self.sealed.load(Ordering::SeqCst)
    }

    pub(super) fn refuse_if_sealed(&self) -> Result<(), String> {
        if self.is_sealed() {
            return Err("this account was removed".into()); // i18n-exempt: developer error
        }
        Ok(())
    }

    /// Close the idle connections and refuse new ones; one still out closes as it returns.
    fn seal(&self) {
        self.sealed.store(true, Ordering::SeqCst);
        let readers = std::mem::take(&mut *self.read_pool.lock().unwrap_or_else(|e| e.into_inner()));
        let writer = self.write_conn.lock().unwrap_or_else(|e| e.into_inner()).take();
        drop((readers, writer));
        self.reader_free.notify_all();
        self.writer_free.notify_all();
    }

    fn busy(&self) -> bool {
        self.readers_out.load(Ordering::SeqCst) + self.writers_out.load(Ordering::SeqCst) > 0
    }
}

/// Seal every session open inside `dir`, then give connections still out a moment to return.
fn close_within(dir: &Path) {
    let inside: Vec<Arc<Session>> = BOUND
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .filter_map(Weak::upgrade)
        .filter(|s| s.db_path.as_deref().is_some_and(|p| p.starts_with(dir)))
        .collect();
    inside.iter().for_each(|s| s.seal());
    for _ in 0..100 {
        // The web has one thread: nothing returns while this one sleeps, and it may not.
        if cfg!(target_arch = "wasm32") || !inside.iter().any(|s| s.busy()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Delete `dir`, waiting out a holder that is just letting go (a scanner, a stopping service).
fn delete_dir(dir: &Path) -> std::io::Result<()> {
    let mut tries = 0;
    loop {
        match std::fs::remove_dir_all(dir) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(_) if tries < 20 && !cfg!(target_arch = "wasm32") => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
            done => return done,
        }
    }
}

fn note(app_data: &Path, npub: &str) -> PathBuf {
    app_data.join(format!("{npub}{OWED}"))
}

/// Whether `npub` is logged out here with files still on disk.
pub(super) fn pending(app_data: &Path, npub: &str) -> bool {
    note(app_data, npub).exists()
}

/// Remove `npub`'s database and records from the browser. Its loose files are
/// [`crate::webfiles`]' to remove, which only answers asynchronously.
#[cfg(target_arch = "wasm32")]
pub fn remove_account_files(npub: &str) -> Result<(), String> {
    let dir = super::account_dir(npub)?;
    close_within(&dir);
    super::webfs::delete_db(&dir.join("vector.db"))?;
    super::damaged::delete_aside(&dir)?;
    super::webfs::remove_tree(super::get_app_data_dir()?, &dir)
}

/// Remove everything `npub` keeps in its account directory. Blocks while holders let go.
///
/// Succeeds once the account is gone for good: files that cannot be deleted now are noted and go
/// at a later [`finish_removals`], and until then the account is not listed or opened.
#[cfg(not(target_arch = "wasm32"))]
pub fn remove_account_files(npub: &str) -> Result<(), String> {
    let dir = super::account_dir(npub)?;
    close_within(&dir);
    let Err(e) = delete_dir(&dir) else {
        let _ = std::fs::remove_file(note(super::get_app_data_dir()?, npub));
        return Ok(());
    };
    crate::log_warn!("[db] account files still held, removing them later: {e}");
    std::fs::write(note(super::get_app_data_dir()?, npub), b"").map_err(|_| e.to_string())
}

/// Finish a removal owed for `npub`. An error means its files are still held.
pub(super) fn finish_removal(npub: &str) -> Result<(), String> {
    let app_data = super::get_app_data_dir()?;
    if !pending(app_data, npub) {
        return Ok(());
    }
    let dir = super::account_dir(npub)?;
    close_within(&dir);
    delete_dir(&dir).map_err(|e| format!("Failed to remove account directory: {e}"))?; // i18n-exempt: developer error
    std::fs::remove_file(note(app_data, npub)).map_err(|e| e.to_string())
}

/// Finish every removal an earlier run could not.
pub fn finish_removals() {
    let Ok(app_data) = super::get_app_data_dir() else { return };
    let Ok(entries) = std::fs::read_dir(app_data) else { return };
    for entry in entries.flatten() {
        if let Some(npub) = entry.file_name().to_str().and_then(|n| n.strip_suffix(OWED)) {
            if let Err(e) = finish_removal(npub) {
                crate::log_warn!("[db] {e}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    const NPUB: &str = "npub1rmvrmvrmvrmvrmvrmvrmvrmvrmvrmvrmvrmvrmvrmvrmvrmvrmvrmvrmvr";

    fn held_under(_dir: &Path) -> usize {
        #[cfg(target_os = "linux")]
        return std::fs::read_dir("/proc/self/fd")
            .unwrap()
            .flatten()
            .filter(|f| std::fs::read_link(f.path()).is_ok_and(|p| p.starts_with(_dir)))
            .count();
        #[cfg(not(target_os = "linux"))]
        0
    }

    #[test]
    fn removal_closes_a_session_something_still_holds() {
        let _g = db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        db::set_app_data_dir(db::shared_test_data_dir().to_path_buf());
        db::close_database();
        db::init_database(NPUB).unwrap();
        let held = db::current_session();
        let dir = db::account_dir(NPUB).unwrap();
        let reader = held.acquire_read().unwrap();
        db::close_database();
        drop(reader);
        if cfg!(target_os = "linux") {
            assert!(held_under(&dir) > 0, "the old session keeps its connections");
        }

        remove_account_files(NPUB).unwrap();
        assert!(!dir.exists());
        assert_eq!(held_under(&dir), 0);
        assert!(held.acquire_read().is_err() && held.acquire_write().is_err());
    }

    #[test]
    fn an_owed_removal_hides_the_account_until_it_is_done() {
        let _g = db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        db::set_app_data_dir(db::shared_test_data_dir().to_path_buf());
        db::close_database();
        db::init_database(NPUB).unwrap();
        db::close_database();
        let app_data = db::get_app_data_dir().unwrap();
        std::fs::write(note(app_data, NPUB), b"").unwrap();
        assert!(!db::list_account_npubs().unwrap().iter().any(|n| n == NPUB));
        assert!(!db::get_accounts().unwrap().iter().any(|n| n == NPUB));

        finish_removals();
        assert!(!db::account_dir(NPUB).unwrap().exists());
        assert!(!pending(app_data, NPUB));
    }
}

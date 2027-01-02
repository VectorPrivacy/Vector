//! An account database SQLite refuses to read. Repair sets it aside, never deleting it, and
//! starts a new one with whatever sign-in rows the old one still gives up.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

/// Whether an error is SQLite saying the file itself is broken.
pub fn is_damage(error: &str) -> bool {
    error.contains("database disk image is malformed") || error.contains("file is not a database") // i18n-exempt: SQLite's words, matched
}

/// What a new database needs to open as the same account: who it is, how it unlocks, and which
/// network it may use. History comes back from the relays.
fn carried() -> impl Iterator<Item = &'static str> {
    super::settings::PROTECTED_SETTINGS
        .iter()
        .copied()
        // Half a rekey has nothing to resume in an empty database, and the backfill runs again on it.
        .filter(|k| !matches!(*k, "migration_state" | "community_at_rest_encrypted"))
        // Sealed from its first write, whether or not the backfill ever runs here.
        .chain(["nip55_user_pubkey", "keep_media", super::hide::SEALED_MARK])
}

/// The rows of a damaged database that a repair carries over.
#[derive(Default)]
pub struct Salvage(Vec<(&'static str, String)>);

impl Salvage {
    /// Read them from `db`, each on its own: one unreadable page must not lose the others.
    pub fn read(db: &Path) -> Self {
        let Ok(conn) = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_WRITE) else {
            return Self::default();
        };
        let mut rows = Vec::new();
        for key in carried() {
            let one = |sql: &str| conn.query_row(sql, [key], |r| r.get::<_, String>(0));
            // A scan of the table when its index is what broke.
            let value = one("SELECT value FROM settings WHERE key = ?1")
                .or_else(|_| one("SELECT value FROM settings NOT INDEXED WHERE key = ?1"));
            if let Ok(value) = value {
                rows.push((key, value));
            }
        }
        Self(rows)
    }

    /// Whether the account still opens without its key being typed again.
    pub fn keeps_login(&self) -> bool {
        self.0.iter().any(|(key, _)| matches!(*key, "pkey" | "nip55_user_pubkey"))
    }
}

/// Where a damaged database goes.
pub fn aside_name(db: &Path) -> PathBuf {
    db.with_file_name(format!("vector.damaged-{}.db", crate::clock::now_secs()))
}

/// Move a closed database and its companions to `to`.
#[cfg(not(target_arch = "wasm32"))]
pub fn move_aside(db: &Path, to: &Path) -> Result<(), String> {
    let beside = |path: &Path, suffix: &str| {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        PathBuf::from(name)
    };
    // The database goes last: stopped half way, it is still found damaged and moved again.
    for suffix in ["-wal", "-shm", "-journal", ""] {
        match std::fs::rename(beside(db, suffix), beside(to, suffix)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("Failed to set the damaged database aside: {e}")), // i18n-exempt: developer error
            _ => {}
        }
    }
    Ok(())
}

/// The copies set aside for an account, kept so that logging out removes them too.
#[cfg(target_arch = "wasm32")]
const ASIDE_LIST: &str = "damaged.list";

#[cfg(target_arch = "wasm32")]
pub fn note_aside(to: &Path) -> Result<(), String> {
    let app_data = super::get_app_data_dir()?;
    let list = to.with_file_name(ASIDE_LIST);
    let mut names = super::webfs::read(app_data, &list).unwrap_or_default();
    names.extend_from_slice(to.file_name().and_then(|n| n.to_str()).unwrap_or_default().as_bytes());
    names.push(b'\n');
    super::webfs::write(app_data, &list, &names)
}

#[cfg(target_arch = "wasm32")]
pub(super) fn delete_aside(dir: &Path) -> Result<(), String> {
    let names = super::webfs::read(super::get_app_data_dir()?, &dir.join(ASIDE_LIST)).unwrap_or_default();
    for name in String::from_utf8_lossy(&names).lines().filter(|n| !n.is_empty()) {
        super::webfs::delete_db(&dir.join(name))?;
    }
    Ok(())
}

/// Write a new database where the damaged one was. On its own connection: the account isn't
/// open, and the one on screen may be another.
pub fn start_again(db: &Path, salvage: Salvage) -> Result<(), String> {
    let mut conn = Connection::open(db).map_err(|e| format!("Failed to open database: {e}"))?; // i18n-exempt: developer error
    conn.execute_batch(super::schema::SQL_SCHEMA).map_err(|e| format!("Failed to create schema: {e}"))?; // i18n-exempt: developer error
    super::schema::run_migrations(&mut conn)?;
    let tx = conn.transaction().map_err(|e| format!("Failed to begin tx: {e}"))?; // i18n-exempt: developer error
    for (key, value) in salvage.0 {
        tx.execute("INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)", [key, value.as_str()])
            .map_err(|e| format!("Failed to carry {key} over: {e}"))?; // i18n-exempt: developer error
    }
    // Opening it finds a settings table, and would take it for an account from before this choice.
    tx.execute("INSERT OR IGNORE INTO settings (key, value) VALUES ('keep_media', 'false')", [])
        .map_err(|e| format!("Failed to set keep_media: {e}"))?; // i18n-exempt: developer error
    tx.commit().map_err(|e| format!("Failed to commit tx: {e}")) // i18n-exempt: developer error
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh account's database path, in the directory every test shares.
    fn account() -> (String, PathBuf) {
        use nostr_sdk::prelude::{Keys, ToBech32};
        crate::db::close_database();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        let npub = Keys::generate().public_key().to_bech32().unwrap();
        let db = crate::db::account_dir(&npub).unwrap().join("vector.db");
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        (npub, db)
    }

    /// A database whose history pages are overwritten opens as damaged; set aside and started
    /// again, it is the same account, and the damaged file is still there.
    #[test]
    fn repair_keeps_the_login_and_the_damaged_file() {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let (npub, db) = account();
        {
            let conn = Connection::open(&db).unwrap();
            conn.execute_batch(
                "CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
                 INSERT INTO settings VALUES ('pkey', 'sealed-key'), ('security_type', 'pin'), ('other', 'x');
                 CREATE TABLE history (v BLOB); INSERT INTO history VALUES (zeroblob(100000));",
            )
            .unwrap();
        }
        let mut bytes = std::fs::read(&db).unwrap();
        // The schema's root page: SQLite refuses the file at the first statement that reads it.
        bytes[100..108].fill(0xff);
        std::fs::write(&db, &bytes).unwrap();
        let refused = crate::db::init_database(&npub).unwrap_err();
        assert!(is_damage(&refused), "{refused}");

        let aside = aside_name(&db);
        move_aside(&db, &aside).unwrap();
        start_again(&db, Salvage::default()).unwrap();
        crate::db::init_database(&npub).unwrap();
        assert_eq!(std::fs::read(&aside).unwrap(), bytes);
    }

    #[test]
    fn readable_sign_in_rows_are_carried() {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        let (npub, db) = account();
        Connection::open(&db)
            .unwrap()
            .execute_batch(
                "CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
                 INSERT INTO settings VALUES ('pkey', 'sealed-key'), ('security_type', 'pin'), ('other', 'x'),
                   ('identities_sealed', '1'), ('community_at_rest_encrypted', '11');",
            )
            .unwrap();
        let salvage = Salvage::read(&db);
        assert!(salvage.keeps_login());
        move_aside(&db, &aside_name(&db)).unwrap();
        start_again(&db, salvage).unwrap();
        crate::db::set_current_account(npub.clone()).unwrap();
        crate::db::init_database(&npub).unwrap();
        assert_eq!(crate::db::settings::get_pkey().unwrap().as_deref(), Some("sealed-key"));
        assert_eq!(crate::db::settings::get_sql_setting("security_type".into()).unwrap().as_deref(), Some("pin"));
        assert_eq!(crate::db::settings::get_sql_setting("other".into()).unwrap(), None);
        assert_eq!(crate::db::settings::get_sql_setting(super::super::hide::SEALED_MARK.into()).unwrap().as_deref(), Some("1"));
        assert_eq!(crate::db::settings::get_sql_setting("community_at_rest_encrypted".into()).unwrap(), None);
    }
}

//! The languages each contact has been heard speaking, learnt from their voice messages on this
//! device and sealed with the account. What someone types says little about what they speak.

use std::collections::BTreeMap;

use rusqlite::OptionalExtension as _;

pub(crate) const SETTING: &str = "voice_languages";
/// Clips remembered per contact: enough to hold two languages, few enough to follow a change.
const KEPT: usize = 16;

/// Per contact, the language and seconds of speech of their recent clips, oldest first.
type Clips = BTreeMap<String, Vec<(String, f32)>>;

fn load(conn: &rusqlite::Connection) -> Result<Clips, String> {
    let stored: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [SETTING], |r| r.get(0))
        .optional()
        .map_err(|e| format!("Failed to read voice languages: {e}"))?;
    Ok(stored.and_then(|s| serde_json::from_str(&crate::crypto::maybe_decrypt_text(&s)).ok()).unwrap_or_default())
}

fn change(f: impl FnOnce(&mut Clips) -> bool) -> Result<(), String> {
    let _seal = crate::crypto::gate::sealing();
    let conn = crate::db::get_write_connection_guard_static()?;
    let mut clips = load(&conn)?;
    if !f(&mut clips) {
        return Ok(());
    }
    let json = serde_json::to_string(&clips).map_err(|e| e.to_string())?;
    let stored = crate::crypto::maybe_encrypt_text(&json)?;
    conn.execute("INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)", rusqlite::params![SETTING, stored])
        .map_err(|e| format!("Failed to save voice languages: {e}"))?;
    Ok(())
}

/// The shares of the languages `contact` speaks, by time spoken. Empty before any clip of theirs.
pub fn spoken(contact: &str) -> Vec<(String, f32)> {
    let clips = crate::db::get_db_connection_guard_static().and_then(|c| load(&c)).unwrap_or_default();
    let Some(clips) = clips.get(contact) else { return Vec::new() };
    let mut by: BTreeMap<&str, f32> = BTreeMap::new();
    for (language, seconds) in clips {
        *by.entry(language).or_default() += seconds;
    }
    let total: f32 = by.values().sum();
    if total <= 0.0 {
        return Vec::new();
    }
    by.into_iter().map(|(l, s)| (l.to_string(), s / total)).collect()
}

/// Note a clip of `contact`'s heard clearly in `language`.
pub fn heard(contact: &str, language: &str, seconds: f32) -> Result<(), String> {
    change(|clips| {
        let list = clips.entry(contact.to_string()).or_default();
        list.push((language.to_string(), seconds));
        if list.len() > KEPT {
            list.drain(..list.len() - KEPT);
        }
        true
    })
}

pub fn forget(contact: &str) -> Result<(), String> {
    change(|clips| clips.remove(contact).is_some())
}

#[cfg(test)]
mod tests {
    use super::{forget, heard, spoken, KEPT};

    fn account(n: char) -> (std::sync::MutexGuard<'static, ()>, String) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let account = format!("npub1{}{n}", "q".repeat(57));
        let dir = crate::db::shared_test_data_dir().to_path_buf();
        let _ = std::fs::remove_dir_all(dir.join(&account));
        std::fs::create_dir_all(dir.join(&account)).unwrap();
        crate::db::set_app_data_dir(dir);
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        (guard, account)
    }

    #[test]
    fn shares_follow_the_time_spoken_and_the_latest_clips() {
        let _db = account('p');
        assert!(spoken("bob").is_empty());
        heard("bob", "pt", 9.0).unwrap();
        heard("bob", "en", 3.0).unwrap();
        assert_eq!(spoken("bob"), [("en".to_string(), 0.25), ("pt".to_string(), 0.75)]);
        for _ in 0..KEPT {
            heard("bob", "en", 3.0).unwrap();
        }
        assert_eq!(spoken("bob"), [("en".to_string(), 1.0)]);
        forget("bob").unwrap();
        assert!(spoken("bob").is_empty());
    }

    #[test]
    fn deleting_a_chat_forgets_how_its_contact_speaks() {
        let _db = account('z');
        heard("npub1carol", "de", 4.0).unwrap();
        crate::db::chats::delete_chat("npub1carol").unwrap();
        assert!(spoken("npub1carol").is_empty());
    }
}

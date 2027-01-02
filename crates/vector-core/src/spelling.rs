//! Words the account told the spell checker to accept (Learn Spelling). They are the user's own
//! typing, so they rest sealed like anything else they wrote.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard};

pub(crate) const SETTING: &str = "learned_words";

const MAX_WORDS: usize = 4096;

/// The row last read, and its words: a check asks on every pause in typing.
#[derive(Default)]
struct Live(Mutex<Option<(String, Arc<BTreeSet<String>>)>>);

fn live() -> Arc<Live> {
    crate::db::current_session().scoped::<Live, Live>()
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn learned() -> Arc<BTreeSet<String>> {
    let Some(row) = crate::db::settings::get_sql_setting(SETTING.to_string()).ok().flatten() else {
        return Default::default();
    };
    let live = live();
    let mut held = locked(&live.0);
    match held.as_ref() {
        Some((at, words)) if *at == row => return words.clone(),
        _ => {}
    }
    let words: Arc<BTreeSet<String>> = Arc::new(serde_json::from_str(&crate::crypto::maybe_decrypt_text(&row)).unwrap_or_default());
    // A row that wouldn't open is read again once the key is held.
    if !words.is_empty() {
        *held = Some((row, words.clone()));
    }
    words
}

pub fn learn(word: &str) -> Result<(), String> {
    let _seal = crate::crypto::gate::sealing();
    let mut words = (*learned()).clone();
    if word.is_empty() || words.len() >= MAX_WORDS || !words.insert(word.to_string()) {
        return Ok(());
    }
    let json = serde_json::to_string(&words).map_err(|e| e.to_string())?;
    let sealed = crate::crypto::maybe_encrypt_text(&json)?;
    crate::db::settings::set_sql_setting(SETTING.to_string(), sealed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_learned_word_is_kept_once() {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        let account = nostr_sdk::prelude::ToBech32::to_bech32(&nostr_sdk::prelude::Keys::generate().public_key()).unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        std::fs::create_dir_all(crate::db::shared_test_data_dir().join(&account)).unwrap();
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        assert!(learned().is_empty());
        learn("frobnik").unwrap();
        learn("frobnik").unwrap();
        assert_eq!(learned().iter().collect::<Vec<_>>(), ["frobnik"]);
    }
}

//! What this device knows about other people's presence keys: grants received by DM, Community
//! cards, the grants this account has sent, and which contacts run Vector. Sealed at rest in the
//! account's settings; read once per session.
//!
//! Two rows: the cards are most of it, change in long bursts and can be fetched again, so they are
//! saved apart and behind; the rest is small and written through.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use super::wire::Grant;

const KEY: &str = "presence_store";
const CARDS_KEY: &str = "presence_cards";
/// A Community card is fetched again after this long, in case its owner re-seeded.
pub const CARD_TTL_SECS: u64 = 6 * 3600;
/// A member without a card is looked up again after this long.
pub const MISS_RETRY_SECS: u64 = 30 * 60;
/// A card nobody asked about for this long is let go.
const CARD_KEEP_SECS: u64 = 30 * 24 * 3600;
/// How long card changes gather before one write.
const CARDS_SAVE_AFTER: std::time::Duration = std::time::Duration::from_secs(60);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Card {
    pub grant: Grant,
    /// The Community epoch it was read under.
    pub epoch: u64,
    pub fetched: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Store {
    /// Contact grants received, by npub (newest generation only).
    #[serde(default)]
    pub grants: BTreeMap<String, Grant>,
    /// Community cards, by `community_id/npub`. In their own row; read from this one if an older
    /// build left them here.
    #[serde(default, skip_serializing)]
    pub cards: BTreeMap<String, Card>,
    /// `community_id/npub` pairs whose card was looked for and not found, with when (secs).
    #[serde(default, skip_serializing)]
    pub no_card: BTreeMap<String, u64>,
    /// The Contacts generation each contact was last granted, by npub.
    #[serde(default)]
    pub sent: BTreeMap<String, u32>,
    /// Contacts seen sending Vector app data: they read grants.
    #[serde(default)]
    pub peers: BTreeSet<String>,
    /// Contacts this device greeted, or saw another of our devices greet.
    #[serde(default)]
    pub hello: BTreeSet<String>,
    /// The epoch and generation each Community's card was posted under, and when (secs).
    #[serde(default)]
    pub posted: BTreeMap<String, (u64, u32, u64)>,
    /// Communities whose posted card is restricted, with the fingerprint of who it grants.
    #[serde(default)]
    pub posted_r: BTreeMap<String, u64>,
    /// Every contact was granted again by DM, once: a re-seed envelope can go unread.
    #[serde(default)]
    pub regranted: bool,
    /// The device's own slot id. Never synced: each device owns one.
    #[serde(default)]
    pub slot: String,
}

/// The cards' row.
#[derive(Default, Serialize, Deserialize)]
struct CardsRow {
    #[serde(default)]
    cards: BTreeMap<String, Card>,
    #[serde(default)]
    no_card: BTreeMap<String, u64>,
}

struct HeldKey;

#[derive(Default)]
struct Held {
    store: Option<Store>,
    /// The JSON of [`KEY`] as last written, hashed: an update that changes nothing writes nothing.
    written: Option<u64>,
    cards_due: bool,
}

fn held() -> Arc<Mutex<Held>> {
    crate::db::current_session().scoped::<HeldKey, _>()
}

fn read_row<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
    let raw = crate::db::settings::get_sql_setting(key.to_string()).ok().flatten()?;
    serde_json::from_str(&crate::crypto::maybe_decrypt_text(&raw)).ok()
}

fn write_row(key: &str, json: &str) -> bool {
    let sealed = {
        let _seal = crate::crypto::gate::sealing();
        crate::crypto::maybe_encrypt_text(json)
    };
    match sealed.and_then(|v| crate::db::settings::set_sql_setting(key.to_string(), v)) {
        Ok(()) => true,
        Err(e) => {
            crate::log_warn!("[Presence] saving {key} failed: {e}");
            false
        }
    }
}

fn read_disk() -> Store {
    let mut s: Store = read_row(KEY).unwrap_or_default();
    if let Some(row) = read_row::<CardsRow>(CARDS_KEY) {
        s.cards = row.cards;
        s.no_card = row.no_card;
    }
    if s.slot.len() != 16 {
        let mut b = [0u8; 8];
        rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut b);
        s.slot = crate::simd::hex::bytes_to_hex_string(&b);
    }
    s
}

/// Read the store.
pub fn with<R>(f: impl FnOnce(&Store) -> R) -> R {
    let h = held();
    let mut g = h.lock().unwrap_or_else(|e| e.into_inner());
    f(g.store.get_or_insert_with(read_disk))
}

/// Change the store and write it through, if that changed anything. Cards go through
/// [`update_cards`]: a change to them here is not saved.
pub fn update<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    let h = held();
    let mut g = h.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.store.get_or_insert_with(read_disk);
    let out = f(s);
    let json = serde_json::to_string(&*s).unwrap_or_default();
    let mark = std::hash::BuildHasher::hash_one(&std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default(), &json);
    // Written under the lock, so two updates land in the order they were made.
    if g.written != Some(mark) {
        g.written = write_row(KEY, &json).then_some(mark);
    }
    out
}

/// Change the cards; they are saved together once `CARDS_SAVE_AFTER` has gathered more.
pub fn update_cards<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    let h = held();
    let mut g = h.lock().unwrap_or_else(|e| e.into_inner());
    let out = f(g.store.get_or_insert_with(read_disk));
    let first = !std::mem::replace(&mut g.cards_due, true);
    drop(g);
    if first {
        let spawned = super::spawn(async {
            crate::rt::time::sleep(CARDS_SAVE_AFTER).await;
            save_cards();
        });
        if !spawned {
            save_cards();
        }
    }
    out
}

fn save_cards() {
    let h = held();
    let mut g = h.lock().unwrap_or_else(|e| e.into_inner());
    if !std::mem::take(&mut g.cards_due) {
        return;
    }
    let now = super::now_secs();
    let Some(s) = g.store.as_mut() else { return };
    s.cards.retain(|_, c| now < c.fetched.saturating_add(CARD_KEEP_SECS));
    s.no_card.retain(|_, at| now < at.saturating_add(MISS_RETRY_SECS));
    let row = CardsRow { cards: s.cards.clone(), no_card: s.no_card.clone() };
    drop(g);
    write_row(CARDS_KEY, &serde_json::to_string(&row).unwrap_or_default());
}

pub fn card_key(community: &str, npub: &str) -> String {
    format!("{community}/{npub}")
}

/// Keep `grant` from `npub` unless an equal or newer generation is held.
pub fn take_grant(npub: &str, grant: Grant) -> bool {
    update(|s| {
        s.peers.insert(npub.to_string());
        match s.grants.get(npub) {
            Some(old) if old.aud == grant.aud && old.gen >= grant.gen && old.key == grant.key => false,
            Some(old) if old.aud == grant.aud && old.gen > grant.gen => false,
            _ => {
                s.grants.insert(npub.to_string(), grant);
                true
            }
        }
    })
}

/// `npub` sent Vector app data. True when that is news.
pub fn mark_peer(npub: &str) -> bool {
    if with(|s| s.peers.contains(npub)) {
        return false;
    }
    update(|s| s.peers.insert(npub.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init_test_db() -> std::sync::MutexGuard<'static, ()> {
        use nostr_sdk::prelude::ToBech32;
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let account = nostr_sdk::prelude::Keys::generate().public_key().to_bech32().unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        std::fs::create_dir_all(crate::db::shared_test_data_dir().join(&account)).unwrap();
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        guard
    }

    fn row(key: &str) -> Option<String> {
        crate::db::settings::get_sql_setting(key.to_string()).unwrap().map(|v| crate::crypto::maybe_decrypt_text(&v))
    }

    fn forget() {
        *held().lock().unwrap() = Held::default();
    }

    fn card() -> Card {
        let grant = serde_json::from_value(serde_json::json!({ "aud": "communities", "gen": 1, "key": "00", "relays": [] })).unwrap();
        Card { grant, epoch: 3, fetched: super::super::now_secs() }
    }

    #[test]
    fn a_change_that_changes_nothing_writes_nothing() {
        let _guard = init_test_db();
        update(|s| s.hello.insert("npub1a".into()));
        assert!(row(KEY).unwrap().contains("npub1a"));
        crate::db::settings::set_sql_setting(KEY.to_string(), "untouched".into()).unwrap();
        update(|s| s.hello.insert("npub1a".into()));
        update(|_| ());
        assert_eq!(row(KEY).as_deref(), Some("untouched"));
        update(|s| s.hello.insert("npub1b".into()));
        assert!(row(KEY).unwrap().contains("npub1b"));
    }

    #[test]
    fn cards_live_in_their_own_row_and_survive_a_restart() {
        let _guard = init_test_db();
        update_cards(|s| s.cards.insert("c/npub1a".into(), card()));
        update_cards(|s| s.no_card.insert("c/npub1b".into(), 5));
        save_cards();
        update(|s| s.peers.insert("npub1a".into()));
        assert!(!row(KEY).unwrap().contains("c/npub1a"));
        forget();
        assert!(with(|s| s.cards.contains_key("c/npub1a") && s.peers.contains("npub1a")));
        assert!(with(|s| s.no_card.is_empty()), "a miss due another look isn't kept");
    }

    #[test]
    fn cards_an_older_build_kept_in_the_main_row_are_read() {
        let _guard = init_test_db();
        let old = serde_json::json!({ "cards": { "c/npub1a": card() }, "slot": "0123456789abcdef" }).to_string();
        crate::db::settings::set_sql_setting(KEY.to_string(), old).unwrap();
        forget();
        assert!(with(|s| s.cards.contains_key("c/npub1a") && s.slot == "0123456789abcdef"));
    }
}

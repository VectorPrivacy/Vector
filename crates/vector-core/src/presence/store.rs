//! What this device knows about other people's presence keys: grants received by DM, Community
//! cards, the grants this account has sent, and which contacts run Vector. Sealed at rest in the
//! account's settings; read once per session.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use super::wire::Grant;

const KEY: &str = "presence_store";
/// A Community card is fetched again after this long, in case its owner re-seeded.
pub const CARD_TTL_SECS: u64 = 6 * 3600;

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
    /// Community cards, by `community_id/npub`.
    #[serde(default)]
    pub cards: BTreeMap<String, Card>,
    /// `community_id/npub` pairs whose card was looked for and not found, with when (secs).
    #[serde(default)]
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

struct Held;

fn held() -> Arc<Mutex<Option<Store>>> {
    crate::db::current_session().scoped::<Held, _>()
}

fn read_disk() -> Store {
    let raw = crate::db::settings::get_sql_setting(KEY.to_string()).ok().flatten();
    let mut s: Store = raw
        .map(|r| crate::crypto::maybe_decrypt_text(&r))
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default();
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
    f(g.get_or_insert_with(read_disk))
}

/// Change the store and write it through.
pub fn update<R>(f: impl FnOnce(&mut Store) -> R) -> R {
    let h = held();
    let mut g = h.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(read_disk);
    let out = f(s);
    let json = serde_json::to_string(&*s).unwrap_or_default();
    drop(g);
    let stored = {
        let _seal = crate::crypto::gate::sealing();
        crate::crypto::maybe_encrypt_text(&json)
    };
    match stored {
        Ok(v) => {
            if let Err(e) = crate::db::settings::set_sql_setting(KEY.to_string(), v) {
                crate::log_warn!("[Presence] saving the store failed: {e}");
            }
        }
        Err(e) => crate::log_warn!("[Presence] sealing the store failed: {e}"),
    }
    out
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

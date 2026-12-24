//! Pinned messages in DMs, shared by both people and by each one's devices.
//!
//! Each pin or unpin is its own rumor, merged as a last-write-wins register per message, so two
//! people pinning at once both keep their pin, and replaying history in any order converges.

use nostr_sdk::prelude::{Tag, Timestamp, ToBech32};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

/// Pins shown per chat, as a Community channel allows (CORD-04 §7).
pub const DM_PIN_MAX: usize = 25;
/// Registers kept per chat, unpinned ones included, so a peer can't grow the row without bound.
const KEPT_MAX: usize = 256;
const KEY_PREFIX: &str = "dm_pins:";

/// Serialises the read-modify-write of a chat's row.
static WRITE: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Register {
    id: String,
    on: bool,
    at_ms: u64,
    /// The rumor that set this, breaking a tie between equal stamps.
    by: String,
    /// The pinned message's own expiry (unix secs): the pin goes with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<u64>,
}

/// One pin or unpin, ours or theirs.
#[derive(Debug, Clone)]
pub struct PinOp<'a> {
    pub target: &'a str,
    pub on: bool,
    pub at_ms: u64,
    pub rumor_id: &'a str,
    pub until: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DmPin {
    pub id: String,
    /// When it was pinned.
    pub at_ms: u64,
}

fn load(chat: &str) -> Vec<Register> {
    crate::db::settings::get_sql_setting(format!("{KEY_PREFIX}{chat}"))
        .ok()
        .flatten()
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default()
}

fn expired(until: Option<u64>) -> bool {
    until.is_some_and(|t| t <= crate::clock::now_secs())
}

pub(crate) fn is_message_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Merge one op into the chat's pins. True when it changed what is pinned.
pub fn merge(chat: &str, op: &PinOp) -> Result<bool, String> {
    if !is_message_id(op.target) {
        return Err("not a message id".into()); // i18n-exempt: developer error
    }
    let _write = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = load(chat);
    let next = Register {
        id: op.target.to_ascii_lowercase(),
        on: op.on,
        // A peer's clock can't place a pin where nothing later could undo it.
        at_ms: op.at_ms.min(crate::clock::now_secs().saturating_add(300).saturating_mul(1000)),
        by: op.rumor_id.to_string(),
        until: op.until,
    };
    let changed = match all.iter_mut().find(|r| r.id == next.id) {
        Some(held) => {
            if (next.at_ms, &next.by) <= (held.at_ms, &held.by) {
                return Ok(false);
            }
            let changed = held.on != next.on;
            *held = next;
            changed
        }
        None => {
            let changed = next.on;
            all.push(next);
            changed
        }
    };
    all.retain(|r| !expired(r.until));
    if all.len() > KEPT_MAX {
        // Unpinned registers go first, oldest first.
        all.sort_by_key(|r| (r.on, r.at_ms));
        all.drain(..all.len() - KEPT_MAX);
    }
    let json = serde_json::to_string(&all).map_err(|e| e.to_string())?;
    crate::db::settings::set_sql_setting(format!("{KEY_PREFIX}{chat}"), json)?;
    Ok(changed)
}

/// The stamp a new local op on `target` signs with: later than whatever it replaces.
pub fn next_stamp(chat: &str, target: &str) -> u64 {
    let held = load(chat).iter().find(|r| r.id == target).map_or(0, |r| r.at_ms);
    crate::clock::now_ms().max(held.saturating_add(1))
}

/// Pin or unpin a message for both sides. Fails without changing anything if it can't be sent.
pub async fn set(chat: &str, message_id: &str, on: bool) -> Result<(), String> {
    // One account for the whole publish, whoever logs in meanwhile.
    let (chat, target) = (chat.to_string(), message_id.to_ascii_lowercase());
    crate::db::scoped(async move {
        let shown = pinned(&chat);
        let held = shown.iter().any(|p| p.id == target);
        if on && !held && shown.len() >= DM_PIN_MAX {
            return Err(format!("This chat already holds {DM_PIN_MAX} pins. Unpin one first."));
        }
        if on && crate::db::events::locate_message(&target)?.chat.as_deref() != Some(chat.as_str()) {
            return Err("That message isn't in this chat".to_string()); // i18n-exempt: developer error
        }
        // An unpin of a message already gone has no expiry left to carry.
        let until = match crate::self_destruct::edit_expiry(&target).await {
            Ok(until) => until,
            Err(e) if on => return Err(e),
            Err(_) => None,
        };
        let mut tags = vec![Tag::custom("e", [target.clone()]), Tag::custom("pin", [if on { "1" } else { "0" }])];
        tags.extend(until.map(|t| Tag::expiration(Timestamp::from_secs(t))));
        let at_ms = next_stamp(&chat, &target);
        let rumor = crate::dm_shared::rumor(&chat, crate::dm_shared::PIN_D, tags, at_ms)?;
        let rumor_id = rumor.id.ok_or("Rumor has no id")?.to_hex(); // i18n-exempt: developer error
        crate::dm_shared::deliver(&chat, rumor).await?;
        let me = crate::state::my_public_key()
            .and_then(|pk| pk.to_bech32().ok())
            .ok_or("Not logged in")?; // i18n-exempt: developer error
        apply(&chat, &me, &PinOp { target: &target, on, at_ms, rumor_id: &rumor_id, until }).await;
        Ok(())
    })
    .await
}

/// Take one op, ours or theirs: merge it, note it in the chat and tell the UI.
pub async fn apply(chat: &str, by: &str, op: &PinOp<'_>) {
    if let Err(e) = merge(chat, op) {
        crate::log_warn!("[DM] pin for {chat} failed to apply: {e}");
        return;
    }
    // A line per op, not per change seen: devices replaying history out of order still agree.
    crate::dm_shared::note_line(chat, op.rumor_id, crate::stored_event::SystemEventType::PinsModified, by, op.at_ms, Vec::new()).await;
    crate::traits::emit_event("dm_pins_updated", &serde_json::json!({ "chat_id": chat }));
}

/// The chat's pins, oldest pin first. A message deleted here, or one belonging to another chat,
/// is left out; one this device doesn't hold yet stays.
pub fn pinned(chat: &str) -> Vec<DmPin> {
    let mut on: Vec<Register> = load(chat).into_iter().filter(|r| r.on && !expired(r.until)).collect();
    on.retain(|r| {
        !crate::state::was_message_deleted(&r.id)
            && crate::db::events::locate_message(&r.id).map_or(true, |at| !at.deleted && at.chat.is_none_or(|c| c == chat))
    });
    on.sort_by(|a, b| (a.at_ms, &a.by).cmp(&(b.at_ms, &b.by)));
    let over = on.len().saturating_sub(DM_PIN_MAX);
    on.drain(..over);
    on.into_iter().map(|r| DmPin { id: r.id, at_ms: r.at_ms }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nostr_sdk::prelude::Keys;

    fn fresh_account() -> std::sync::MutexGuard<'static, ()> {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let account = Keys::generate().public_key().to_bech32().unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        std::fs::create_dir_all(crate::db::shared_test_data_dir().join(&account)).unwrap();
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        guard
    }

    fn id(n: usize) -> String {
        format!("{n:064x}")
    }

    fn op<'a>(target: &'a str, on: bool, at_ms: u64, rumor_id: &'a str) -> PinOp<'a> {
        PinOp { target, on, at_ms, rumor_id, until: None }
    }

    fn ids(chat: &str) -> Vec<String> {
        pinned(chat).into_iter().map(|p| p.id).collect()
    }

    #[test]
    fn two_pins_at_once_both_stand_and_any_order_agrees() {
        let _guard = fresh_account();
        let (a, b) = (id(1), id(2));
        let ops = [op(&a, true, 1_000, "a1"), op(&b, true, 1_000, "b1"), op(&a, false, 2_000, "a2"), op(&a, true, 2_000, "a1z")];
        for o in &ops {
            merge("npub1one", o).unwrap();
        }
        for o in ops.iter().rev() {
            merge("npub1two", o).unwrap();
        }
        // The equal-stamp pair on `a` is settled by rumor id: "a2" beats "a1z".
        assert_eq!(ids("npub1one"), vec![b.clone()]);
        assert_eq!(ids("npub1two"), vec![b]);
        crate::db::close_database();
    }

    #[test]
    fn the_newest_pins_show_and_a_bad_target_is_refused() {
        let _guard = fresh_account();
        for n in 0..DM_PIN_MAX + 2 {
            assert!(merge("npub1c", &op(&id(n + 1), true, 1_000 + n as u64, "r")).unwrap());
        }
        let shown = ids("npub1c");
        assert_eq!(shown.len(), DM_PIN_MAX);
        assert_eq!(shown.first(), Some(&id(3)));
        assert!(merge("npub1c", &op("nope", true, 1, "r")).is_err());
        crate::db::close_database();
    }

    #[test]
    fn a_far_future_stamp_can_still_be_undone() {
        let _guard = fresh_account();
        let a = id(7);
        merge("npub1f", &op(&a, true, u64::MAX, "r1")).unwrap();
        let stamp = next_stamp("npub1f", &a);
        merge("npub1f", &op(&a, false, stamp, "r2")).unwrap();
        assert!(ids("npub1f").is_empty());
        crate::db::close_database();
    }

    #[test]
    fn an_expired_pin_is_gone() {
        let _guard = fresh_account();
        let a = id(9);
        merge("npub1e", &PinOp { target: &a, on: true, at_ms: 1_000, rumor_id: "r", until: Some(1) }).unwrap();
        assert!(ids("npub1e").is_empty());
        crate::db::close_database();
    }

    #[tokio::test]
    async fn a_message_of_another_chat_or_a_deleted_one_never_shows() {
        let _guard = fresh_account();
        let (here, there) = (Keys::generate().public_key().to_bech32().unwrap(), Keys::generate().public_key().to_bech32().unwrap());
        let message = |n: usize| crate::types::Message { id: id(n), content: "x".into(), at: 1_700_000_000_000, ..Default::default() };
        crate::db::events::save_message(&there, &message(1)).await.unwrap();
        crate::db::events::save_message(&here, &message(2)).await.unwrap();
        for n in 1..=3 {
            merge(&here, &op(&id(n), true, n as u64, "r")).unwrap();
        }
        assert_eq!(ids(&here), vec![id(2), id(3)], "another chat's stays out, one not held yet stays in");
        crate::db::events::delete_event(&id(2)).await.unwrap();
        crate::db::events::add_message_tombstone(&id(2)).unwrap();
        assert_eq!(ids(&here), vec![id(3)]);
        crate::db::close_database();
    }

    #[tokio::test]
    async fn a_pin_rumor_reads_back_and_leaves_one_line() {
        let _guard = fresh_account();
        let me = Keys::generate();
        crate::state::set_my_public_key(me.public_key());
        let peer = Keys::generate().public_key().to_bech32().unwrap();
        let target = id(5);
        let tags = vec![Tag::custom("e", [target.clone()]), Tag::custom("pin", ["1"])];
        let rumor = crate::dm_shared::rumor(&peer, crate::dm_shared::PIN_D, tags, 1_700_000_000_123).unwrap();
        let change = crate::dm_shared::Change::from_tags(&rumor.tags, rumor.created_at.as_secs()).unwrap();
        assert_eq!(change, crate::dm_shared::Change::Pin { target: target.clone(), on: true, until: None });
        let rumor_id = rumor.id.unwrap().to_hex();
        for _ in 0..2 {
            crate::dm_shared::apply(&peer, &peer, &rumor_id, 1_700_000_000_123, change.clone()).await;
        }
        assert_eq!(ids(&peer), vec![target]);
        assert_eq!(crate::db::events::get_system_events_for_chat(&peer).unwrap().len(), 1);
        crate::db::close_database();
    }
}

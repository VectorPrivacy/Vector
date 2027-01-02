//! Read markers from the account's other devices, applied to this one's chats.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use vector_core::read_sync::{self, Key, Mark};
use vector_core::{Message, STATE, db, synced_prefs};

/// Wire key → chat id, extended as keys miss: hashing every chat per landing would repeat work.
struct Keys;

fn keys() -> Arc<Mutex<HashMap<Key, String>>> {
    db::current_session().scoped::<Keys, _>()
}

async fn chat_for(key: &Key) -> Option<String> {
    if let Some(id) = keys().lock().unwrap_or_else(|e| e.into_inner()).get(key) {
        return Some(id.clone());
    }
    let ids: Vec<String> = STATE.lock().await.chats.iter().map(|c| c.id.clone()).collect();
    let map = keys();
    let mut map = map.lock().unwrap_or_else(|e| e.into_inner());
    if map.len() < ids.len() {
        for id in ids {
            map.entry(read_sync::key_of(&id)).or_insert(id);
        }
    }
    map.get(key).cloned()
}

/// Apply what siblings changed since the last landing.
pub async fn apply_landed() {
    let mut posts = false;
    for (key, mark) in read_sync::take_landed() {
        match chat_for(&key).await {
            Some(chat_id) => apply(&chat_id, mark).await,
            // A thread's or Forum post's own marker, which is judged from the replica itself.
            None => posts = true,
        }
    }
    if posts {
        vector_core::emit_event("post_marks_landed", &serde_json::json!({}));
    }
}

/// Marks made before their messages were stored here (a sibling's, or Mark Read on a
/// notification) take effect once they are.
pub async fn apply_held() {
    for chat_id in db::events::unread_counts().await.unwrap_or_default().into_keys() {
        let mark = read_sync::mark(&chat_id);
        if mark.read > 0 && mark.unread().is_none() {
            apply(&chat_id, mark).await;
        }
    }
    apply_archived().await;
}

/// Archiving reads a chat, so one archived elsewhere, or older history landing under an
/// archive, is read here too: its row is folded away and must not light a dot.
pub async fn apply_archived() {
    let archive = synced_prefs::load_archive();
    if archive.chats.is_empty() {
        return;
    }
    for chat_id in db::events::unread_counts().await.unwrap_or_default().into_keys() {
        let Some(at) = archive.at(&chat_id) else { continue };
        // An explicit Mark as Unread stands.
        if read_sync::mark(&chat_id).unread().is_some()
            || STATE.lock().await.get_chat(&chat_id).is_none_or(|c| c.unread_from != [0u8; 32])
        {
            continue;
        }
        let Ok(Some(id)) = db::events::newest_contact_message_id(&chat_id).await else { continue };
        // Anything said since the archive brings the chat back, still unread.
        if db::events::event_created_at(&id).await.ok().flatten().is_some_and(|secs| secs <= at / 1000) {
            super::messaging::mark_as_read(chat_id, Some(id)).await;
        }
    }
}

/// A message arriving after a sibling already read past it: read here, and never notified.
pub async fn read_elsewhere(chat_id: &str, msg: &Message) -> bool {
    if msg.mine {
        return false;
    }
    if let Some(root) = msg.thread.as_deref().filter(|r| !db::threads::has_row(r)) {
        return vector_core::community::forum::thread_read(root, msg.at);
    }
    if !read_sync::is_read(chat_id, msg.at / 1000) {
        return false;
    }
    apply(chat_id, read_sync::mark(chat_id)).await;
    true
}

async fn apply(chat_id: &str, mark: Mark) {
    let (last_read, unread_from) = {
        let state = STATE.lock().await;
        let Some(c) = state.get_chat(chat_id) else { return };
        let hex = |id: &[u8; 32]| (*id != [0u8; 32]).then(|| vector_core::compact::decode_message_id(id));
        (hex(&c.last_read), hex(&c.unread_from))
    };
    if let Some(from) = mark.unread() {
        let Ok(Some(id)) = db::events::contact_message_at_or_after(chat_id, from as u64).await else { return };
        if unread_from.as_deref() != Some(id.as_str()) {
            let _ = super::chatlist::set_unread_from(chat_id.to_string(), id).await;
        }
        return;
    }
    let held = match &last_read {
        Some(id) => db::events::event_created_at(id).await.ok().flatten().unwrap_or(0),
        None => 0,
    };
    let target = match db::events::contact_message_at_or_before(chat_id, mark.read as u64).await {
        Ok(Some((id, at))) if at > held || last_read.is_none() => Some(id),
        // Nothing newer to read, but a Mark as Unread here was read elsewhere.
        _ if unread_from.is_some() => last_read,
        _ => None,
    };
    if let Some(id) = target {
        super::messaging::mark_as_read(chat_id.to_string(), Some(id)).await;
    }
}

/// Record a read made here, by its marker message.
pub async fn record_read(chat_id: &str, message_id: &str) {
    if let Ok(Some(at)) = db::events::event_created_at(message_id).await {
        read_sync::local_read(chat_id, at);
    }
}

/// Record a Mark as Unread made here, from its first unread message (`None`: the whole chat).
pub async fn record_unread(chat_id: &str, message_id: Option<&str>) {
    let at = match message_id {
        Some(id) => db::events::event_created_at(id).await.ok().flatten(),
        None => Some(1),
    };
    if let Some(at) = at {
        read_sync::local_unread(chat_id, at);
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::*;

    #[tokio::test]
    async fn an_unread_chat_under_an_archive_is_read() {
        crate::bakes::test_data_dir();
        let me = format!("npub1{}", "r".repeat(58));
        db::set_current_account(me.clone()).unwrap();
        db::init_database(&me).unwrap();
        db::scoped(async {
            let [old, spoken, open] = ["s", "t", "u"].map(|c| format!("npub1{}", c.repeat(58)));
            for (n, chat) in [&old, &spoken, &open].into_iter().enumerate() {
                let msg = Message { id: format!("{}", n + 1).repeat(64), content: "hi".into(), at: 2_000_000, ..Default::default() };
                let mut state = STATE.lock().await;
                state.create_dm_chat(chat);
                state.add_message_to_chat(chat, &msg);
                let slim = db::chats::SlimChatDB::from_chat(state.get_chat(chat).unwrap(), &state.interner);
                drop(state);
                db::chats::save_slim_chat(&slim).unwrap();
                db::events::save_message(chat, &msg).await.unwrap();
            }
            let archive = serde_json::json!({ "v": 1, "chats": { old.clone(): 2_000_000u64, spoken.clone(): 1_000_000u64 } });
            synced_prefs::save_local_raw(synced_prefs::Pref::Archive, &archive.to_string()).unwrap();

            apply_archived().await;

            let unread = db::events::unread_counts().await.unwrap();
            assert!(!unread.contains_key(&old));
            assert_eq!(unread.get(&spoken), Some(&1), "said after it was archived");
            assert_eq!(unread.get(&open), Some(&1));
        })
        .await;
    }
}

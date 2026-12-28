//! A one-time hello to each contact whose DM this account answered or accepted: one d=vector
//! app-data rumor (which other clients ignore), so a Vector client there learns we read grants
//! and answers with its own. An accept also wraps a copy to our own inbox, which tells this
//! account's other devices the request was let in.

use std::time::Duration;

use nostr_sdk::prelude::*;

use crate::event_ext::FinalizeUnsignedWithId;

pub const HELLO: &str = "hello";

const PACE: Duration = Duration::from_millis(250);

/// Whether a d=vector app-data rumor's content is a hello.
pub fn is_hello(content: &str) -> bool {
    content == HELLO
}

/// Greet `npub` unless they already run Vector here, plus a copy to our own inbox when `siblings`.
/// True once every wrap it sent landed somewhere.
pub(crate) async fn send(npub: &str, siblings: bool) -> bool {
    let (Some(client), Some(me)) = (crate::state::nostr_client(), crate::state::my_public_key()) else {
        return false;
    };
    let Ok(pk) = PublicKey::parse(npub) else { return false };
    let greet = !super::store::with(|s| s.peers.contains(npub));
    if !greet && !siblings {
        super::store::update(|s| s.hello.insert(npub.to_string()));
        return true;
    }
    let rumor = EventBuilder::new(Kind::ApplicationSpecificData, HELLO)
        .tag(Tag::public_key(pk))
        .tag(Tag::custom("d", ["vector"]))
        .finalize_unsigned_with_id(me);
    let mut ok = true;
    for (to, wanted) in [(pk, greet), (me, siblings)] {
        if !wanted {
            continue;
        }
        ok &= match crate::signer::unprompted(crate::inbox_relays::send_gift_wrap(&client, &to, rumor.clone(), [])).await {
            Ok(out) => !out.success.is_empty(),
            Err(e) => {
                crate::log_debug!("[Presence] hello for {npub} failed: {e}");
                false
            }
        };
    }
    if ok {
        super::store::update(|s| s.hello.insert(npub.to_string()));
    }
    ok
}

/// The request from `npub` was just accepted on this device.
pub(crate) fn accepted(npub: String) {
    super::spawn(async move {
        send(&npub, true).await;
    });
}

/// Our own hello to `npub` arrived from another device: the request was accepted there.
pub(crate) fn from_sibling(npub: String) {
    super::store::update(|s| s.hello.insert(npub.clone()));
    super::spawn(async move {
        if let Err(e) = crate::profile::sync::mark_accepted(npub, true).await {
            crate::log_debug!("[Presence] sibling accept failed: {e}");
        }
    });
}

/// Contacts not greeted yet: answered or accepted DMs, minus blocked people and bots. Each gets
/// at most one wrap here, and an accepted, unanswered one a copy for our other devices.
pub(super) async fn pending() -> Vec<(String, bool)> {
    let blocked = crate::synced_prefs::load_blocks();
    let me = crate::state::my_public_key().and_then(|p| p.to_bech32().ok()).unwrap_or_default();
    let done = super::store::with(|s| s.hello.clone());
    let state = crate::STATE.lock().await;
    state
        .chats
        .iter()
        .filter(|c| c.chat_type == crate::chat::ChatType::DirectMessage && !c.is_unanswered())
        .filter(|c| c.id != me && !done.contains(&c.id) && !blocked.contains(&c.id))
        .filter(|c| {
            let flags = state.get_profile(&c.id).map(|p| p.flags);
            !flags.is_some_and(|f| f.is_blocked() || f.is_bot())
        })
        .map(|c| (c.id.clone(), !c.replied))
        .collect()
}

/// Greet everyone [`pending`] names, paced so a first run doesn't burst.
pub(super) async fn greet_pending() {
    for (npub, siblings) in pending().await {
        if crate::db::session_stopped() {
            return;
        }
        send(&npub, siblings).await;
        crate::rt::time::sleep(PACE).await;
    }
}

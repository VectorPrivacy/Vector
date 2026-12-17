//! Contact grants: the Contacts view key, sent by NIP-17 DM (inside the d=vector app-data rumor
//! typing indicators use, so other clients ignore it) to accepted contacts who run Vector.

use std::time::Duration;

use nostr_sdk::prelude::*;

use crate::event_ext::FinalizeUnsignedWithId;

use super::keys::Audience;
use super::wire::{self, Grant};

const RECONCILE_EVERY: Duration = Duration::from_secs(10 * 60);
/// Between two grants in one pass, so a first run doesn't burst hundreds of wraps.
const PACE: Duration = Duration::from_millis(250);

struct Wake;

pub(crate) fn wake() {
    super::waker::<Wake>().notify_one();
}

pub(super) fn start() {
    super::spawn(async {
        let wake = super::waker::<Wake>();
        while super::started() && !crate::db::session_stopped() {
            super::settled().await;
            super::hello::greet_pending().await;
            reconcile().await;
            let _ = crate::rt::time::timeout(RECONCILE_EVERY, wake.notified()).await;
            // Coalesce a burst of wake-ups (a sync replaying many app-data rumors).
            crate::rt::time::sleep(Duration::from_secs(2)).await;
        }
    });
}

/// A grant from `npub` arrived by DM.
pub(super) fn received(npub: &str, grant: Grant) {
    if crate::synced_prefs::load_blocks().contains(npub) {
        return;
    }
    // Contact grants only; Community keys arrive on cards.
    if grant.aud != Audience::Contacts {
        return;
    }
    if super::store::take_grant(npub, grant) {
        super::watch::reresolve(npub);
    }
    // Answer with ours if they are in our audience and lack it.
    wake();
}

/// The contacts this account grants now: accepted DMs who run Vector, minus anyone blocked,
/// hidden, or a bot not allowed by name.
pub(super) async fn audience(cfg: &super::Config) -> Vec<String> {
    let blocked = crate::synced_prefs::load_blocks();
    let me = crate::state::my_public_key().and_then(|p| p.to_bech32().ok()).unwrap_or_default();
    let peers = super::store::with(|s| s.peers.clone());
    let state = crate::STATE.lock().await;
    state
        .chats
        .iter()
        .filter(|c| c.chat_type == crate::chat::ChatType::DirectMessage && !c.is_unanswered())
        .map(|c| c.id.clone())
        .filter(|id| *id != me && !blocked.contains(id) && !cfg.hide.contains(id) && peers.contains(id))
        .filter(|id| {
            let flags = state.get_profile(id).map(|p| p.flags);
            let bot = flags.is_some_and(|f| f.is_bot());
            !flags.is_some_and(|f| f.is_blocked()) && (!bot || cfg.bots.contains(id))
        })
        .collect()
}

async fn reconcile() {
    let Some(cfg) = super::config::load() else { return };
    let Some(seed) = cfg.seed(Audience::Contacts) else { return };
    let generation = cfg.gen(Audience::Contacts);
    let grant = Grant {
        aud: Audience::Contacts,
        gen: generation,
        key: seed.view().to_hex(),
        relays: super::home_relays().await,
    };
    if generation > 0 && !super::store::with(|s| s.regranted) {
        super::store::update(|s| {
            s.sent.clear();
            s.regranted = true;
        });
    }
    let wanted = audience(&cfg).await;
    let due: Vec<String> = super::store::with(|s| wanted.into_iter().filter(|n| s.sent.get(n) != Some(&generation)).collect());
    if due.is_empty() {
        return;
    }
    let Some(client) = crate::state::nostr_client() else { return };
    let Some(me) = crate::state::my_public_key() else { return };
    let content = wire::grant_content(&grant);
    for npub in due {
        if crate::db::session_stopped() {
            return;
        }
        let Ok(pk) = PublicKey::parse(&npub) else { continue };
        let rumor = EventBuilder::new(Kind::ApplicationSpecificData, content.clone())
            .tag(Tag::public_key(pk))
            .tag(Tag::custom("d", ["vector"]))
            .finalize_unsigned_with_id(me);
        match crate::inbox_relays::send_gift_wrap(&client, &pk, rumor, []).await {
            Ok(out) if !out.success.is_empty() => {
                super::store::update(|s| s.sent.insert(npub.clone(), generation));
            }
            Ok(_) => crate::log_debug!("[Presence] no relay took the grant for {npub}"),
            Err(e) => crate::log_debug!("[Presence] grant to {npub} failed: {e}"),
        }
        crate::rt::time::sleep(PACE).await;
    }
}

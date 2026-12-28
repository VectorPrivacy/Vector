//! Game invites: an open game's instance shared into another chat, and joining one from its card.

use std::sync::Arc;

use nostr_sdk::prelude::*;
use vector_core::sending::SendCallback;
use vector_core::xdc_state::app::Opened;
use vector_core::xdc_state::invite;
use vector_core::{Attachment, Message, STATE};

use super::messaging::Callback;

/// Invite chat `to` (a DM's npub or a Channel id) to the game in window `label`, played from
/// `game_chat`'s message `game_msg` (or, once a send has swapped that id, the one carrying
/// `topic`). A game played alone is hosted first.
pub async fn send(label: String, game_chat: String, game_msg: String, topic: Option<String>, name: String, store: Option<String>, to: String) -> Result<(), String> {
    vector_core::db::scoped(async move {
        let opened = opened_for(&label, game_chat, game_msg, topic, &name, store.as_deref()).await?;
        let (inv, file) = opened.invite(&name, store.as_deref()).await?;
        if !to.starts_with("npub1") {
            return super::community::send_game_invite(to, inv, file).await;
        }
        let me = vector_core::my_public_key().ok_or("Public key not set")?; // i18n-exempt: developer error
        let peer = PublicKey::from_bech32(&to).map_err(|e| format!("Invalid npub: {e}"))?; // i18n-exempt: developer error
        let config = super::messaging::file_send_config(&to);
        let expiration = config.self_destruct_secs.and_then(vector_core::self_destruct::expiry_after).or(config.expiration);
        let ms = vector_core::clock::now_ms();
        let rumor = invite::dm_rumor(me, &peer, &inv, &file, expiration, ms);
        let id = rumor.id.ok_or("Rumor has no id")?.to_hex(); // i18n-exempt: developer error
        let pending = Message {
            id: id.clone(),
            at: ms,
            pending: true,
            mine: true,
            npub: me.to_bech32().ok(),
            attachments: vec![file.to_attachment()],
            xdc_invite: Some(Box::new(inv)),
            expiration,
            ..Default::default()
        };
        vector_core::sending::add_pending(&to, &pending).await;
        Callback.on_pending(&to, &pending);
        vector_core::sending::send_rumor_dm(&to, &id, rumor, &config, Arc::new(Callback)).await.map(|_| ())
    })
    .await
}

/// The instance window `label` plays, hosting a game played alone first.
async fn opened_for(label: &str, game_chat: String, game_msg: String, topic: Option<String>, name: &str, store: Option<&str>) -> Result<Opened, String> {
    let (game_chat, game_msg, topic) = crate::miniapp::presence::seat_of(label).unwrap_or((game_chat, game_msg, topic));
    let game_chat = if crate::miniapp::presence::is_solo(&game_chat) {
        #[cfg(not(target_family = "wasm"))]
        {
            crate::miniapp::host_solo(label, name, store).await?
        }
        #[cfg(target_family = "wasm")]
        {
            let _ = (name, store);
            return Err(crate::t::miniapp_gone().to_string());
        }
    } else {
        game_chat
    };
    match invite::guest_topic(&game_chat) {
        Some(topic) => Opened::guest(topic),
        None => Opened::open_at(&game_chat, &game_msg, topic.as_deref()).await,
    }
}

/// What a Join opens: the app's attachment (downloaded) and where the guest plays.
pub struct Seat {
    pub attachment: Attachment,
    pub chat_id: String,
    pub message_id: String,
    pub topic: String,
}

/// Join the game invite `msg_id` in `chat`: fetch its app if needed and keep its keys.
pub async fn join(chat: String, msg_id: String) -> Result<Seat, String> {
    vector_core::db::scoped(async move {
        let find = || async {
            STATE.lock().await.find_message(&msg_id).map(|(_, m)| m)
        };
        let message = find().await.ok_or_else(|| crate::t::miniapp_gone().to_string())?;
        let inv = message.xdc_invite.clone().ok_or_else(|| crate::t::miniapp_gone().to_string())?;
        let now = vector_core::clock::now_ms();
        let over = !invite::standing(message.at, None, now)
            && !invite::standing(0, invite::last_activity(&inv, &chat, now).await, now);
        if over || inv.expires.is_some_and(|e| e * 1000 <= now) {
            return Err(crate::t::miniapp_game_expired().to_string());
        }
        let att = message.attachments.first().cloned().ok_or_else(|| crate::t::miniapp_gone().to_string())?;
        let att = if att.downloaded || att.resident {
            att
        } else {
            if !super::attachments::download(chat.clone(), msg_id.clone(), att.id.clone(), false).await {
                return Err(crate::t::miniapp_gone().to_string());
            }
            find().await
                .and_then(|m| m.attachments.into_iter().find(|a| a.id == att.id))
                .filter(|a| a.downloaded || a.resident)
                .ok_or_else(|| crate::t::miniapp_gone().to_string())?
        };
        let topic = inv.topic.clone();
        invite::join(*inv, &chat, &msg_id)?;
        Ok(Seat { attachment: att, chat_id: invite::guest_chat(&topic), message_id: msg_id, topic })
    })
    .await
}

/// Make the game in window `label` Public and keep its lobby on this profile while it stays open.
#[cfg(not(target_family = "wasm"))]
pub async fn go_public(label: String, game_chat: String, game_msg: String, topic: Option<String>, name: String, store: Option<String>) -> Result<(), String> {
    let (inv, file) = vector_core::db::scoped({
        let label = label.clone();
        async move { opened_for(&label, game_chat, game_msg, topic, &name, store.as_deref()).await?.make_public(&name, store.as_deref()).await }
    })
    .await?;
    let client = vector_core::nostr_client().ok_or("Not logged in")?; // i18n-exempt: developer error
    vector_core::sign_and_send(&client, invite::lobby_event(&inv, &file, vector_core::clock::now_secs())?).await?;
    crate::miniapp::presence::made_public(&label);
    vector_core::db::spawn_bound(async move {
        let refresh = invite::LOBBY_TTL_SECS / 2;
        let mut since = 0;
        loop {
            vector_core::rt::time::sleep(std::time::Duration::from_secs(30)).await;
            let Some(client) = vector_core::nostr_client() else { return };
            let now = vector_core::clock::now_secs();
            if !crate::miniapp::presence::is_public(&label) {
                let _ = vector_core::sign_and_send(&client, invite::lobby_closed(now)).await;
                return;
            }
            since += 30;
            if since >= refresh {
                since = 0;
                if let Ok(b) = invite::lobby_event(&inv, &file, now) {
                    let _ = vector_core::sign_and_send(&client, b).await;
                }
            }
        }
    });
    Ok(())
}

/// Join `npub`'s Public game from their lobby: the app is fetched from the invite itself.
#[cfg(not(target_family = "wasm"))]
pub async fn join_lobby(npub: String) -> Result<(String, Seat), String> {
    vector_core::db::scoped(async move {
        let pk = PublicKey::from_bech32(&npub).map_err(|e| e.to_string())?;
        let inv = invite::fetch_lobby(&pk).await.ok_or_else(|| crate::t::miniapp_game_expired().to_string())?;
        let file = inv.file.clone().ok_or_else(|| crate::t::miniapp_gone().to_string())?;
        let att = file.to_attachment();
        let path = lobby_package(&att).await?;
        let topic = inv.topic.clone();
        let message_id = format!("lobby:{}", &inv.id);
        invite::join(inv, "lobby", &message_id)?;
        Ok((path, Seat { attachment: att, chat_id: invite::guest_chat(&topic), message_id, topic }))
    })
    .await
}

/// A lobby's app, fetched and kept sealed where held packages live.
#[cfg(not(target_family = "wasm"))]
async fn lobby_package(att: &Attachment) -> Result<String, String> {
    if let Some(hash) = vector_core::simd::hex::hex_to_bytes_32_checked(&att.id)
        && vector_core::media::resident(&hash)
    {
        return Ok(vector_core::media::MediaRef::held(&hash));
    }
    let bytes = vector_core::VectorCore.download_attachment(att).await.map_err(|e| e.to_string())?;
    if vector_core::crypto::sha256_hex(&bytes) != att.id.to_ascii_lowercase() {
        return Err(crate::t::miniapp_hash_mismatch().to_string());
    }
    #[cfg(target_os = "android")]
    let root = crate::android::cache_dir().cloned();
    #[cfg(not(target_os = "android"))]
    let root = dirs::cache_dir();
    let dir = root.ok_or_else(|| crate::t::miniapp_no_cache().to_string())?.join("io.vectorapp").join("exports").join("apps");
    let file = dir.join(format!("{}.xdc", att.id.to_ascii_lowercase()));
    if !file.is_file() {
        std::fs::create_dir_all(&dir).map_err(|e| crate::t::miniapp_prepare_failed(e.to_string()).to_string())?;
        vector_core::vcache::write(&file, &bytes).map_err(|e| crate::t::miniapp_prepare_failed(e.to_string()).to_string())?;
    }
    Ok(file.to_string_lossy().into_owned())
}

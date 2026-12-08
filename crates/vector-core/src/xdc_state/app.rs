//! The WebXDC state API one open app instance is answered from (CORD-XDC §8): its local store,
//! its log on relays, and the chat fields its flushes post. Client-agnostic: a client maps
//! `setUpdateListener` / `sendUpdate` onto [`Opened`] and runs [`Opened::flush`] and
//! [`Opened::pull`] while the app is open.

use nostr_sdk::prelude::{PublicKey, ToBech32};

use super::instance::{write_local, Log};
use super::rules::SendBucket;
use super::{InfoBody, Update, UpdateError};
use crate::community::transport::LiveTransport;
use crate::community::{ChannelId, CommunityId};
use crate::db::xdc_state as store;

/// Where an instance's app message lives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Channel { community: CommunityId, channel: ChannelId },
    Dm { peer: PublicKey, file_key: String },
}

/// An app instance opened on this device.
#[derive(Clone, Debug)]
pub struct Opened {
    pub topic: String,
    pub chat_id: String,
    pub message_id: String,
    pub place: Place,
    /// `webxdc.isAppSender`.
    pub is_app_sender: bool,
    /// `webxdc.isBroadcast`: this member may not write the app, so its updates stay local.
    pub is_broadcast: bool,
    /// The app message's NIP-40 expiry, which every entry and line inherits.
    pub expires: Option<u64>,
}

fn transport() -> LiveTransport {
    LiveTransport::with_timeout(std::time::Duration::from_secs(10))
}

impl Opened {
    /// The instance behind app message `message_id` in chat `chat_id`.
    pub async fn open(chat_id: &str, message_id: &str) -> Result<Opened, String> {
        let resident = crate::state::STATE.lock().await.find_message(message_id).map(|(_, m)| m);
        let message = match resident {
            Some(m) => m,
            None => crate::db::events::get_message_by_id(message_id).await?.map(|(_, m)| m).ok_or("that Mini App message isn't here")?,
        };
        let att = message.attachments.iter().find(|a| a.webxdc_topic.is_some()).ok_or("this Mini App has no shared state")?;
        let topic = att.webxdc_topic.clone().unwrap_or_default();
        let me = crate::state::my_public_key().ok_or("Not logged in")?;
        let place = match crate::simd::hex::hex_to_bytes_32_checked(chat_id) {
            Some(ch) => {
                let cid = crate::db::community::community_for_channel(&ch)?.ok_or("this Channel's Community isn't here")?;
                Place::Channel { community: CommunityId(cid), channel: ChannelId(ch) }
            }
            None => {
                let peer = PublicKey::parse(chat_id).map_err(|e| e.to_string())?;
                Place::Dm { peer, file_key: att.key.clone() }
            }
        };
        let is_broadcast = match &place {
            Place::Dm { .. } => false,
            Place::Channel { .. } => !Self::log_of(&place, &topic).await?.judge.may_write(&me.to_hex()),
        };
        store::upsert_instance(&topic, chat_id, message_id, &att.id, message.expiration)?;
        Ok(Opened {
            topic,
            chat_id: chat_id.to_string(),
            message_id: message_id.to_string(),
            place,
            is_app_sender: message.mine,
            is_broadcast,
            expires: message.expiration,
        })
    }

    async fn log_of(place: &Place, topic: &str) -> Result<Log, String> {
        match place {
            Place::Channel { community, channel } => {
                let c = crate::db::community::load_community_v2(community)?.ok_or("this Community isn't here")?;
                Log::channel(&c, channel, topic)
            }
            Place::Dm { peer, file_key } => super::dm::log(peer, file_key, topic).await,
        }
    }

    pub fn expired(&self) -> bool {
        super::rules::expired(self.expires, crate::clock::now_secs())
    }

    /// `setUpdateListener(cb, serial)`: every stored update above `serial`, as the app sees them.
    pub fn updates_after(&self, serial: u64) -> Result<Vec<serde_json::Value>, String> {
        to_app(store::updates_after(&self.topic, serial)?, store::max_serial(&self.topic)?)
    }

    /// `sendUpdate(update)`: stored at once and returned for the listener; sent on the next flush.
    /// A member who may not write keeps nothing, as the spec has it.
    pub fn send(&self, update: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
        if self.expired() {
            return Err("this Mini App has expired".into()); // i18n-exempt: reply to the Mini App's script
        }
        let u = Update::from_app(update, crate::clock::now_ms()).map_err(|e: UpdateError| e.to_string())?;
        if self.is_broadcast {
            return Ok(None);
        }
        let me = crate::state::my_public_key().ok_or("Not logged in")?;
        let Some(stored) = write_local(&self.topic, &me.to_hex(), &u)? else { return Ok(None) };
        let max = store::max_serial(&self.topic)?;
        Ok(Some(stored.update.to_app(stored.serial, max)))
    }

    /// Publish what is unsent, then post the chat fields it carried. Returns how many updates went.
    pub async fn flush(&self) -> Result<usize, String> {
        if self.is_broadcast || self.expired() {
            return Ok(0);
        }
        let unsent = store::unsent(&self.topic)?;
        if unsent.is_empty() {
            return Ok(0);
        }
        let me = crate::state::my_public_key().ok_or("Not logged in")?;
        let signer = crate::signer::active_signer()?;
        let log = Self::log_of(&self.place, &self.topic).await?;
        let t = transport();
        let sent = log.push(&t, &signer, me, crate::clock::now_ms(), self.expires).await?;
        let fields: Vec<_> = unsent.iter().filter(|s| s.update.touches_chat()).map(|s| s.update.chat_fields()).collect();
        if !fields.is_empty() {
            let body = InfoBody { topic: self.topic.clone(), updates: fields };
            self.post_info(&body).await?;
        }
        Ok(sent)
    }

    async fn post_info(&self, body: &InfoBody) -> Result<(), String> {
        match &self.place {
            Place::Channel { community, channel } => {
                let c = crate::db::community::load_community_v2(community)?.ok_or("this Community isn't here")?;
                crate::community::v2::service::send_xdc_info(&transport(), &c, channel, &self.message_id, body, self.expires).await.map(|_| ())
            }
            Place::Dm { peer, .. } => super::dm::send_info(peer, &self.message_id, body, self.expires).await,
        }
    }

    /// Read what relays hold beyond this device's copy; returns the new updates for the listener.
    pub async fn pull(&self) -> Result<Vec<serde_json::Value>, String> {
        if self.expired() {
            return Ok(Vec::new());
        }
        let log = Self::log_of(&self.place, &self.topic).await?;
        let fresh = log.pull(&transport()).await?;
        if fresh.is_empty() {
            return Ok(Vec::new());
        }
        to_app(fresh, store::max_serial(&self.topic)?)
    }

    /// This account's `selfAddr`.
    pub fn self_addr() -> Option<String> {
        crate::state::my_public_key().and_then(|pk| pk.to_bech32().ok())
    }
}

/// An app played alone: its updates kept on this device under the app's storage key (its App
/// Store id, else its file hash), as its LocalStorage is. Rows stay marked unsent, the outbox an
/// encrypt-to-self log would publish to the account's other devices.
#[derive(Clone, Debug)]
pub struct Solo {
    pub topic: String,
}

impl Solo {
    pub fn open(app_key: &str) -> Solo {
        Solo { topic: format!("solo:{app_key}") }
    }

    /// `setUpdateListener(cb, serial)`: every stored update above `serial`.
    pub fn updates_after(&self, serial: u64) -> Result<Vec<serde_json::Value>, String> {
        to_app(store::updates_after(&self.topic, serial)?, store::max_serial(&self.topic)?)
    }

    /// `sendUpdate(update)`: stored and returned for the listener.
    pub fn send(&self, update: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
        let u = Update::from_app(update, crate::clock::now_ms()).map_err(|e: UpdateError| e.to_string())?;
        let me = crate::state::my_public_key().map(|pk| pk.to_hex()).unwrap_or_default();
        let Some(stored) = write_local(&self.topic, &me, &u)? else { return Ok(None) };
        let max = store::max_serial(&self.topic)?;
        Ok(Some(stored.update.to_app(stored.serial, max)))
    }
}

fn to_app(stored: Vec<store::Stored>, max: u64) -> Result<Vec<serde_json::Value>, String> {
    Ok(stored.into_iter().map(|s| s.update.to_app(s.serial, max)).collect())
}

/// A client's flush pacing for one open instance: Delta Chat's 3-per-3 s bucket.
pub fn bucket() -> SendBucket {
    SendBucket::default()
}

/// Forget instances whose app message expired; returns their topics so a client can close them.
pub fn purge_expired() -> Vec<String> {
    store::purge_expired(crate::clock::now_secs()).unwrap_or_default()
}

/// The app message was deleted: its instance closes and its state goes.
pub fn purge_message(message_id: &str) -> Result<(), String> {
    for topic in store::topics_of_message(message_id)? {
        store::purge(&topic)?;
    }
    Ok(())
}

#[cfg(test)]
mod solo_tests {
    use super::*;

    #[test]
    fn a_solo_app_keeps_its_updates_across_sessions_and_apart_from_other_apps() {
        let (_t, _g) = crate::db::community::init_test_db();
        let game = Solo::open("chess-1a2b3c4d");
        let first = game.send(&serde_json::json!({ "payload": { "move": "e4" } })).unwrap().unwrap();
        let second = game.send(&serde_json::json!({ "payload": { "move": "e5" }, "summary": "Move 2" })).unwrap().unwrap();
        assert!(first["serial"].as_u64() < second["serial"].as_u64());

        let reopened = Solo::open("chess-1a2b3c4d");
        let all = reopened.updates_after(0).unwrap();
        assert_eq!(all.iter().map(|u| u["payload"]["move"].as_str().unwrap()).collect::<Vec<_>>(), ["e4", "e5"]);
        assert_eq!(all[1]["max_serial"], second["serial"]);
        assert_eq!(reopened.updates_after(first["serial"].as_u64().unwrap()).unwrap().len(), 1);

        assert!(Solo::open("other-app").updates_after(0).unwrap().is_empty());
    }
}

//! The WebXDC state API one open app instance is answered from (CORD-XDC §8): its local store,
//! its log on relays, and the chat fields its flushes post. Client-agnostic: a client maps
//! `setUpdateListener` / `sendUpdate` onto [`Opened`] and runs [`Opened::flush`] and
//! [`Opened::pull`] while the app is open.

use nostr_sdk::prelude::{PublicKey, ToBech32};

use super::instance::{write_local, Log};
use super::rules::SendBucket;
pub use super::solo::Solo;
use super::{InfoBody, Update, UpdateError};
use crate::community::transport::LiveTransport;
use crate::community::{ChannelId, CommunityId};
use crate::db::xdc_state as store;

/// Where an instance's app message lives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Channel { community: CommunityId, channel: ChannelId },
    Dm { peer: PublicKey, file_key: String },
    /// A game joined from an invite ([`super::invite`]); its keys live in the guest row.
    Guest,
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

const MISSING: &str = "that Mini App message isn't here";

fn transport() -> LiveTransport {
    LiveTransport::with_timeout(std::time::Duration::from_secs(10))
}

impl Opened {
    /// The instance behind app message `message_id` in chat `chat_id`.
    pub async fn open(chat_id: &str, message_id: &str) -> Result<Opened, String> {
        Self::open_at(chat_id, message_id, None).await
    }

    /// [`Self::open`], falling back to the app message carrying `topic` in `chat_id`: a send
    /// swaps its pending id for the event's, while the topic it minted stays.
    pub async fn open_at(chat_id: &str, message_id: &str, topic: Option<&str>) -> Result<Opened, String> {
        let message = match app_message(message_id).await? {
            Some(m) => m,
            None => match topic {
                Some(t) => topic_message(chat_id, t).await?.ok_or(MISSING)?,
                None => return Err(MISSING.into()),
            },
        };
        let message_id = message.id.as_str();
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
            Place::Dm { .. } | Place::Guest => false,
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

    /// A game this account joined from an invite.
    pub fn guest(topic: &str) -> Result<Opened, String> {
        let g = store::guest(topic)?.ok_or("this game's invite isn't here")?;
        Ok(Opened {
            topic: topic.to_string(),
            chat_id: g.chat_id,
            message_id: g.message_id,
            place: Place::Guest,
            is_app_sender: Self::self_addr().is_some_and(|me| me == g.invite.host),
            is_broadcast: false,
            expires: g.invite.expires,
        })
    }

    pub async fn log(&self) -> Result<Log, String> {
        Self::log_of(&self.place, &self.topic).await
    }

    async fn log_of(place: &Place, topic: &str) -> Result<Log, String> {
        match place {
            Place::Guest => Log::guest(&store::guest(topic)?.ok_or("this game's invite isn't here")?.invite),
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
            // A guest can't post into the members' chat: they see its lines when they open the game.
            Place::Guest => Ok(()),
        }
    }

    /// Read what relays hold beyond this device's copy; returns the new updates for the listener.
    pub async fn pull(&self) -> Result<Vec<serde_json::Value>, String> {
        if self.expired() {
            return Ok(Vec::new());
        }
        let t = transport();
        let log = Self::log_of(&self.place, &self.topic).await?;
        let (mut fresh, controls) = log.pull_all(&t).await?;
        if let Some(me) = crate::state::my_public_key() {
            super::invite::take_ads(&self.realtime_chat(), &self.topic, &controls, &me.to_hex()).await;
        }
        if let Err(e) = self.tend(&log, &t, &mut fresh).await {
            crate::log_warn!("[xdc] {}: {e}", self.topic);
        }
        if fresh.is_empty() {
            return Ok(Vec::new());
        }
        to_app(fresh, store::max_serial(&self.topic)?)
    }

    /// The invite upkeep a pull does: a guest takes its seat and follows rekeys to new planes,
    /// a member carries seated guests across an epoch change.
    async fn tend(&self, log: &Log, t: &LiveTransport, fresh: &mut Vec<store::Stored>) -> Result<(), String> {
        let me = crate::state::my_public_key().ok_or("Not logged in")?;
        let me_hex = me.to_hex();
        match self.place {
            Place::Guest => {
                let signer = crate::signer::active_signer()?;
                if let Some(next) = super::invite::adopt_rekeys(&self.topic, &signer, &me_hex).await? {
                    fresh.extend(Log::guest(&next)?.pull(t).await?);
                }
                let log = Self::log_of(&self.place, &self.topic).await?;
                let write = log.planes.first().map(|p| p.pk_hex());
                let seated = store::controls(&self.topic, "seat")?.iter().any(|c| c.author == me_hex && Some(&c.plane) == write.as_ref());
                // A hosted game's host is no guest: a seat would hold its own save to the idle window.
                if !seated && !self.is_app_sender {
                    log.post_control(t, &signer, me, super::invite::Control::Seat, None, self.expires).await?;
                }
            }
            Place::Channel { .. } if !self.is_broadcast => {
                let signer = crate::signer::active_signer()?;
                log.rekey_guests(t, &signer, me, self.expires).await?;
            }
            _ => {}
        }
        let stale = super::invite::my_last_ad(&self.topic, &me_hex).is_none_or(|at| at + super::invite::AD_REFRESH_SECS <= crate::clock::now_secs());
        #[cfg(feature = "xdc")]
        if stale && super::invite::log_open(&self.topic) {
            crate::xdc::session::readvertise(&self.topic);
        }
        #[cfg(not(feature = "xdc"))]
        let _ = stale;
        Ok(())
    }

    /// The chat this instance's realtime session runs under: a guest's is its game alone.
    pub fn realtime_chat(&self) -> String {
        match self.place {
            Place::Guest => super::invite::guest_chat(&self.topic),
            _ => self.chat_id.clone(),
        }
    }

    /// Open this instance to guests and build an invite to it. `name` is the app's display name.
    pub async fn invite(&self, name: &str, store_id: Option<&str>) -> Result<(super::invite::Invite, super::invite::InviteFile), String> {
        let file = self.app_file().await?;
        let log = self.log().await?;
        let me = crate::state::my_public_key().ok_or("Not logged in")?;
        let id = super::invite::new_id();
        if self.place != Place::Guest || self.is_app_sender {
            let signer = crate::signer::active_signer()?;
            log.post_control(&transport(), &signer, me, super::invite::Control::Open { id: id.clone() }, None, self.expires).await?;
        }
        let public = !store::controls(&self.topic, "public")?.is_empty();
        let invite = super::invite::Invite {
            v: 1,
            id,
            name: name.chars().take(64).collect(),
            store: store_id.map(str::to_string),
            topic: self.topic.clone(),
            planes: log.planes.iter().map(super::invite::plane_hex).collect(),
            relays: log.relays.clone(),
            host: me.to_bech32().map_err(|e| e.to_string())?,
            public,
            expires: self.expires,
            file: None,
            epoch: log.epoch,
        };
        Ok((invite, file))
    }

    /// Make this instance Public: anyone holding its invite may join and write, for good. Members
    /// and a hosted game's host only; the invite returned carries every plane, so the shared app
    /// file stays the only key.
    pub async fn make_public(&self, name: &str, store_id: Option<&str>) -> Result<(super::invite::Invite, super::invite::InviteFile), String> {
        if self.place == Place::Guest && !self.is_app_sender {
            return Err("only a member can make a game public".into());
        }
        if store::controls(&self.topic, "public")?.is_empty() {
            let log = self.log().await?;
            let me = crate::state::my_public_key().ok_or("Not logged in")?;
            let signer = crate::signer::active_signer()?;
            let mut b = [0u8; 32];
            rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut b);
            let secret = crate::simd::hex::bytes_to_hex_32(&b);
            log.post_control(&transport(), &signer, me, super::invite::Control::Public { secret }, None, self.expires).await?;
        }
        let (mut invite, file) = self.invite(name, store_id).await?;
        invite.public = true;
        Ok((invite, file))
    }

    /// The app file this instance runs, as an invite re-references it.
    async fn app_file(&self) -> Result<super::invite::InviteFile, String> {
        if self.place == Place::Guest {
            let g = store::guest(&self.topic)?.ok_or("this game's invite isn't here")?;
            if let Some(f) = g.invite.file {
                return Ok(f);
            }
            let (_, m) = crate::db::events::get_message_by_id(&g.message_id).await?.ok_or("the invite message isn't here")?;
            let a = m.attachments.first().ok_or("the invite carries no app")?;
            return Ok(super::invite::InviteFile::from_attachment(a));
        }
        let resident = crate::state::STATE.lock().await.find_message(&self.message_id).map(|(_, m)| m);
        let message = match resident {
            Some(m) => m,
            None => crate::db::events::get_message_by_id(&self.message_id).await?.map(|(_, m)| m).ok_or(MISSING)?,
        };
        let att = message.attachments.iter().find(|a| a.webxdc_topic.as_deref() == Some(self.topic.as_str())).ok_or("this Mini App has no shared state")?;
        Ok(super::invite::InviteFile::from_attachment(att))
    }

    /// This account's `selfAddr`.
    pub fn self_addr() -> Option<String> {
        crate::state::my_public_key().and_then(|pk| pk.to_bech32().ok())
    }
}

pub(crate) fn to_app(stored: Vec<store::Stored>, max: u64) -> Result<Vec<serde_json::Value>, String> {
    Ok(stored.into_iter().map(|s| s.update.to_app(s.serial, max)).collect())
}

async fn app_message(message_id: &str) -> Result<Option<crate::Message>, String> {
    if message_id.is_empty() {
        return Ok(None);
    }
    let resident = crate::state::STATE.lock().await.find_message(message_id).map(|(_, m)| m);
    match resident {
        Some(m) => Ok(Some(m)),
        None => Ok(crate::db::events::get_message_by_id(message_id).await?.map(|(_, m)| m)),
    }
}

async fn topic_message(chat_id: &str, topic: &str) -> Result<Option<crate::Message>, String> {
    let id = {
        let state = crate::state::STATE.lock().await;
        state.chats.iter().find(|c| c.id == chat_id).and_then(|chat| {
            chat.messages
                .iter()
                .find(|m| m.attachments.iter().any(|a| a.webxdc_topic() == Some(topic)))
                .map(|m| m.id_hex())
        })
    };
    let id = match id {
        Some(id) => id,
        None => match crate::db::attachments::find_by_webxdc_topic_in(chat_id, topic)? {
            Some((id, _)) => id,
            None => return Ok(None),
        },
    };
    app_message(&id).await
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

#[cfg(test)]
mod tests {
    use super::*;
    use nostr_sdk::prelude::Keys;

    fn init_test_db() -> (tempfile::TempDir, std::sync::MutexGuard<'static, ()>) {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let tmp = tempfile::tempdir().unwrap();
        let me = Keys::generate();
        let account = me.public_key().to_bech32().unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        crate::state::set_my_public_key(me.public_key());
        (tmp, guard)
    }

    #[tokio::test]
    async fn an_instance_opened_from_its_pending_bubble_is_found_again_by_topic() {
        let (_tmp, _guard) = init_test_db();
        let peer = Keys::generate().public_key().to_bech32().unwrap();
        let topic = crate::webxdc::base32_nopad_encode(&[9u8; 32]);
        let sent = "cd".repeat(32);
        let msg = crate::Message {
            id: sent.clone(),
            at: 1_000,
            mine: true,
            attachments: vec![crate::Attachment {
                id: "ab".repeat(32),
                key: "11".repeat(32),
                extension: "xdc".into(),
                webxdc_topic: Some(topic.clone()),
                ..Default::default()
            }],
            ..Default::default()
        };
        {
            let mut state = crate::state::STATE.lock().await;
            state.create_dm_chat(&peer);
            assert!(state.add_message_to_chat(&peer, &msg));
        }
        let stale = "pending-42";
        assert!(Opened::open(&peer, stale).await.is_err(), "the pending id is gone once the send lands");
        let o = Opened::open_at(&peer, stale, Some(&topic)).await.unwrap();
        assert_eq!(o.message_id, sent);
        assert_eq!(o.topic, topic);
        assert!(o.is_app_sender);
        assert!(Opened::open_at(&peer, stale, Some("someothertopic")).await.is_err());
    }
}

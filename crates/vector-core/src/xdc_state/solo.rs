//! An app played alone, following the account between its own devices.
//!
//! Updates are kept on this device under the app's storage key (its App Store id, else its file
//! hash) and mirrored to a log only this account's devices open. The log's plane derives from a
//! random root shared through a self-encrypted kind 30078 (`vector/xdc`), never from the account
//! key, so a remote signer works the same. Relays see one unlinkable plane key per app and root,
//! never the app or the account.
//!
//! The roots document only grows: two devices minting at once each keep theirs and republish the
//! union on their next read, and every device reads every root it holds. New entries go under the
//! smallest root, which every device with the same set agrees on.

use nostr_sdk::prelude::{AsyncNip44, Client, EventBuilder, Filter, Kind, PublicKey, Timestamp};
use serde::{Deserialize, Serialize};

use super::instance::{write_local, Judge, Log};
use super::{Update, UpdateError};
use crate::community::transport::LiveTransport;
use crate::community::v2::derive::{self, GroupKey};
use crate::db::xdc_state as store;
use crate::stored_event::event_kind;

/// The roots document's d tag.
pub const D_TAG: &str = "vector/xdc";
/// The sealed local copy of the roots.
pub const LOCAL_KEY: &str = "xdc_solo_roots";
/// A document this size stays tiny; more roots than this only come from a misbehaving device.
const MAX_ROOTS: usize = 16;
const FETCH_TIMEOUT_SECS: u64 = 10;

type Root = [u8; 32];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct RootsDoc {
    #[serde(default = "one")]
    v: u32,
    #[serde(default)]
    roots: Vec<String>,
    #[serde(flatten)]
    other: serde_json::Map<String, serde_json::Value>,
}

fn one() -> u32 {
    1
}

fn parse(json: &str) -> Vec<Root> {
    let doc: RootsDoc = serde_json::from_str(json).unwrap_or_default();
    let mut out: Vec<Root> = doc
        .roots
        .iter()
        .filter_map(|h| crate::simd::hex::hex_string_to_bytes_checked(h)?.try_into().ok())
        .collect();
    tidy(&mut out);
    out
}

fn to_json(roots: &[Root]) -> String {
    let doc = RootsDoc { v: 1, roots: roots.iter().map(|r| crate::simd::hex::bytes_to_hex_32(r)).collect(), other: Default::default() };
    serde_json::to_string(&doc).unwrap_or_default()
}

fn tidy(roots: &mut Vec<Root>) {
    roots.sort();
    roots.dedup();
    roots.truncate(MAX_ROOTS);
}

/// What a read of the relays' roots leaves this device holding, and whether the relays need it.
#[derive(Debug, PartialEq, Eq)]
pub struct Reconciled {
    pub roots: Vec<Root>,
    pub publish: bool,
}

/// Fold the relays' copy (`Err` when no relay answered) into the roots held here. Nothing is
/// minted or published unless the relays were read: publishing an unread document could drop a
/// sibling's root.
pub fn reconcile_with(local: &[Root], relay: Result<Option<Vec<Root>>, ()>, mint: impl FnOnce() -> Root) -> Reconciled {
    let mut held = local.to_vec();
    tidy(&mut held);
    match relay {
        Err(()) => Reconciled { roots: held, publish: false },
        Ok(None) if held.is_empty() => Reconciled { roots: vec![mint()], publish: true },
        Ok(None) => Reconciled { roots: held, publish: true },
        Ok(Some(mut theirs)) => {
            tidy(&mut theirs);
            let mut all = held;
            all.extend(theirs.iter().copied());
            tidy(&mut all);
            let publish = all != theirs;
            Reconciled { roots: all, publish }
        }
    }
}

fn mint() -> Root {
    let mut b = [0u8; 32];
    rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut b);
    b
}

fn load_local() -> Vec<Root> {
    crate::db::settings::get_sql_setting(LOCAL_KEY.to_string())
        .ok()
        .flatten()
        .map(|s| parse(&crate::crypto::maybe_decrypt_text(&s)))
        .unwrap_or_default()
}

fn save_local(roots: &[Root]) -> Result<(), String> {
    let sealed = {
        let _seal = crate::crypto::gate::sealing();
        crate::crypto::maybe_encrypt_text(&to_json(roots))?
    };
    crate::db::settings::set_sql_setting(LOCAL_KEY.to_string(), sealed)
}

/// The roots this session settled on; empty until the first read.
#[derive(Default)]
struct Settled(std::sync::Mutex<Vec<Root>>);

fn settled() -> std::sync::Arc<Settled> {
    crate::db::current_session().scoped::<Settled, Settled>()
}

/// One read at a time, so two apps opening together don't each mint a root.
struct ReadLock;

fn read_lock() -> std::sync::Arc<tokio::sync::Mutex<()>> {
    crate::db::current_session().scoped::<ReadLock, _>()
}

async fn fetch(client: &Client, me: PublicKey) -> Result<Option<Vec<Root>>, String> {
    let filter = Filter::new().author(me).kind(Kind::Custom(event_kind::APPLICATION_SPECIFIC)).identifier(D_TAG).limit(1);
    let timeout = crate::relay_request_timeout(std::time::Duration::from_secs(FETCH_TIMEOUT_SECS));
    let events = crate::fetch_answered(client, filter, timeout).await?;
    let Some(event) = crate::newest_replaceable(events) else { return Ok(None) };
    let signer = crate::signer::active_signer()?;
    let json = signer.nip44_decrypt_async(&me, &event.content).await.map_err(|e| format!("open {D_TAG}: {e}"))?;
    Ok(Some(parse(&json)))
}

async fn publish(client: &Client, me: PublicKey, roots: &[Root]) -> Result<(), String> {
    let signer = crate::signer::active_signer()?;
    let content = signer.nip44_encrypt_async(&me, &to_json(roots)).await.map_err(|e| format!("seal {D_TAG}: {e}"))?;
    let builder = EventBuilder::new(Kind::Custom(event_kind::APPLICATION_SPECIFIC), content)
        .tag(nostr_sdk::prelude::Tag::identifier(D_TAG))
        .custom_created_at(Timestamp::from_secs(crate::clock::now_secs()));
    crate::sign_and_send(client, builder).await.map(|_| ())
}

/// Read the relays' roots, fold them in, mint the first if the account has none, and publish
/// what the relays lack. Without a relay answer, the roots already held stand.
pub async fn refresh_roots() -> Vec<Root> {
    let lock = read_lock();
    let _g = lock.lock().await;
    let local = load_local();
    let (Some(client), Some(me)) = (crate::state::nostr_client(), crate::state::my_public_key()) else {
        return keep(local);
    };
    let relay = match fetch(&client, me).await {
        Ok(r) => Ok(r),
        Err(e) => {
            crate::log_debug!("[xdc] solo roots unread: {e}");
            Err(())
        }
    };
    let out = reconcile_with(&local, relay, mint);
    if out.roots != local {
        if let Err(e) = save_local(&out.roots) {
            crate::log_warn!("[xdc] keeping solo roots: {e}");
            return keep(local);
        }
    }
    if out.publish {
        if let Err(e) = publish(&client, me, &out.roots).await {
            crate::log_debug!("[xdc] solo roots unpublished: {e}");
        }
    }
    keep(out.roots)
}

fn keep(roots: Vec<Root>) -> Vec<Root> {
    *settled().0.lock().unwrap_or_else(|e| e.into_inner()) = roots.clone();
    roots
}

fn settled_roots() -> Vec<Root> {
    settled().0.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The app's place under every root: an app's storage key never leaves the device.
pub fn app_topic(app_key: &str) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"vector/xdc-solo\0");
    h.update(app_key.as_bytes());
    h.finalize().into()
}

/// The app's log planes, the one new entries go to first.
pub fn planes(roots: &[Root], app_key: &str) -> Vec<GroupKey> {
    let topic = app_topic(app_key);
    let mut sorted = roots.to_vec();
    tidy(&mut sorted);
    sorted.iter().map(|r| derive::xdc_state_group_key(r, &topic)).collect()
}

fn transport() -> LiveTransport {
    LiveTransport::with_timeout(std::time::Duration::from_secs(10))
}

/// An app played alone.
#[derive(Clone, Debug)]
pub struct Solo {
    pub topic: String,
    pub app_key: String,
}

impl Solo {
    pub fn open(app_key: &str) -> Solo {
        Solo { topic: format!("solo:{app_key}"), app_key: app_key.to_string() }
    }

    /// `setUpdateListener(cb, serial)`: every stored update above `serial`.
    pub fn updates_after(&self, serial: u64) -> Result<Vec<serde_json::Value>, String> {
        super::app::to_app(store::updates_after(&self.topic, serial)?, store::max_serial(&self.topic)?)
    }

    /// `sendUpdate(update)`: stored, returned for the listener, and sent on the next flush.
    pub fn send(&self, update: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
        let u = Update::from_app(update, crate::clock::now_ms()).map_err(|e: UpdateError| e.to_string())?;
        let me = crate::state::my_public_key().map(|pk| pk.to_hex()).unwrap_or_default();
        let Some(stored) = write_local(&self.topic, &me, &u)? else { return Ok(None) };
        let max = store::max_serial(&self.topic)?;
        Ok(Some(stored.update.to_app(stored.serial, max)))
    }

    /// The log on this account's inbox relays, once a root is known.
    pub async fn log(&self) -> Result<Log, String> {
        let me = crate::state::my_public_key().ok_or("Not logged in")?;
        let mut roots = settled_roots();
        if roots.is_empty() {
            roots = refresh_roots().await;
        }
        if roots.is_empty() {
            return Err("no solo sync root yet".into());
        }
        let client = crate::state::nostr_client().ok_or("Not connected")?;
        let relays = crate::inbox_relays::inbox_of(&client, &me).await;
        if relays.is_empty() {
            return Err("this account lists no inbox relay".into());
        }
        Ok(Log::solo(&self.topic, planes(&roots, &self.app_key), relays, &me.to_hex()))
    }

    /// Publish what is unsent. Returns how many updates went.
    pub async fn flush(&self) -> Result<usize, String> {
        if !store::has_unsent(&self.topic)? {
            return Ok(0);
        }
        let me = crate::state::my_public_key().ok_or("Not logged in")?;
        let signer = crate::signer::active_signer()?;
        let log = self.log().await?;
        log.push(&transport(), &signer, me, crate::clock::now_ms(), None).await
    }

    /// Read what this account's other devices sent; returns the new updates for the listener.
    pub async fn pull(&self) -> Result<Vec<serde_json::Value>, String> {
        let log = self.log().await?;
        let fresh = log.pull(&transport()).await?;
        if fresh.is_empty() {
            return Ok(Vec::new());
        }
        super::app::to_app(fresh, store::max_serial(&self.topic)?)
    }
}

impl Log {
    /// A solo app's log: only this account writes it.
    pub fn solo(topic: &str, planes: Vec<GroupKey>, mut relays: Vec<String>, me_hex: &str) -> Log {
        relays.sort();
        relays.dedup();
        Log { topic: topic.to_string(), planes, relays, judge: Judge::Only(me_hex.to_string()), epoch: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::community::transport::memory::MemoryRelay;
    use crate::signer::ActiveSigner;
    use nostr_sdk::prelude::Keys;

    fn r(b: u8) -> Root {
        [b; 32]
    }

    #[test]
    fn a_first_device_mints_one_root_and_publishes_it() {
        let out = reconcile_with(&[], Ok(None), || r(9));
        assert_eq!(out, Reconciled { roots: vec![r(9)], publish: true });
    }

    #[test]
    fn an_unread_relay_mints_nothing_and_publishes_nothing() {
        assert_eq!(reconcile_with(&[], Err(()), || r(9)), Reconciled { roots: vec![], publish: false });
        assert_eq!(reconcile_with(&[r(2)], Err(()), || r(9)), Reconciled { roots: vec![r(2)], publish: false });
    }

    #[test]
    fn roots_only_grow_and_the_relays_get_what_they_lack() {
        let out = reconcile_with(&[r(3)], Ok(Some(vec![r(5), r(1)])), || unreachable!());
        assert_eq!(out, Reconciled { roots: vec![r(1), r(3), r(5)], publish: true });
        let same = reconcile_with(&[r(1)], Ok(Some(vec![r(1)])), || unreachable!());
        assert_eq!(same, Reconciled { roots: vec![r(1)], publish: false });
        let adopted = reconcile_with(&[], Ok(Some(vec![r(4)])), || unreachable!());
        assert_eq!(adopted, Reconciled { roots: vec![r(4)], publish: false });
    }

    #[test]
    fn the_document_round_trips_and_skips_junk() {
        let json = to_json(&[r(2), r(1)]);
        assert_eq!(parse(&json), vec![r(1), r(2)]);
        assert_eq!(parse(r#"{"v":1,"roots":["zz","11"]}"#), Vec::<Root>::new());
        assert!(parse("not json").is_empty());
    }

    #[test]
    fn each_app_and_root_has_its_own_plane_and_the_smallest_root_writes() {
        let a = planes(&[r(2), r(1)], "chess");
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].pk(), planes(&[r(1)], "chess")[0].pk());
        assert_ne!(a[0].pk(), planes(&[r(1)], "go")[0].pk());
        assert_ne!(a[0].pk(), a[1].pk());
    }

    #[test]
    fn the_local_roots_survive_a_reload() {
        let (_t, _g) = crate::db::community::init_test_db();
        save_local(&[r(7)]).unwrap();
        assert_eq!(load_local(), vec![r(7)]);
    }

    #[tokio::test]
    async fn another_device_reads_back_what_this_one_played_and_strangers_are_ignored() {
        let (_t, _g) = crate::db::community::init_test_db();
        let relay = MemoryRelay::new();
        let relays = vec!["wss://inbox".to_string()];
        let me = Keys::generate();
        let game = Solo::open("chess-1a2b3c4d");
        let log = Log::solo(&game.topic, planes(&[r(1)], &game.app_key), relays.clone(), &me.public_key().to_hex());
        let u = Update::from_app(&serde_json::json!({ "payload": { "move": "e4" } }), 1_000).unwrap();
        write_local(&game.topic, &me.public_key().to_hex(), &u).unwrap();
        let sent = log.push(&relay, &ActiveSigner::Keys(me.clone()), me.public_key(), 5_000, None).await.unwrap();
        assert_eq!(sent, 1);
        assert!(!store::has_unsent(&game.topic).unwrap());

        let stranger = Keys::generate();
        let forged = Update::from_app(&serde_json::json!({ "payload": "x" }), 2_000).unwrap();
        super::super::sync::publish(&relay, &relays, &ActiveSigner::Keys(stranger.clone()), stranger.public_key(), &log.planes[0], &[forged], 6_000, None)
            .await
            .unwrap();

        store::purge(&game.topic).unwrap();
        let back = log.pull(&relay).await.unwrap();
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].update.payload["move"], "e4");
        assert_eq!(game.updates_after(0).unwrap().len(), 1);
    }
}

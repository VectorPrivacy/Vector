//! Push for Communities, Vector's half of it: which lines this account listens on, what it
//! tells the pusher about each, what a sent message rings, and how a Community's moderators
//! keep closed phones with it. What travels is `vector_push::bell`.
//!
//! - [`authority`]: who moderates a Community's bells, as its Control Plane says (vsk 19).
//! - [`busy`]: this account's phones, held while it is at a computer.
//! - [`link`]: one request to the pusher, and its answer.
//! - [`phone`]: this device's registrations.
//! - [`ring`]: what a message we sent rings, and reading one that rang here.
//! - [`staff`]: bans, kicks, key changes and demotions.

pub mod authority;
pub(crate) mod busy;
pub mod link;
pub mod phone;
pub mod ring;
pub mod staff;

use std::sync::Arc;

use nostr_sdk::prelude::*;
use vector_push::bell::keys::{h, K};
pub use vector_push::bell::{Auth, Bell, Line, Scope};
use vector_push::bell::wire::{Card, CARD_D, CARD_KIND};

use super::v2::community::{ChannelV2, CommunityV2};
use super::CommunityId;
use crate::event_ext::FinalizeUnsignedWithId;
use crate::db::settings::{get_sql_setting, set_sql_setting};
use crate::simd::hex::bytes_to_hex_32;

/// What this account rings and registers with: one key on all its devices, and its npub's word
/// for it.
#[derive(Clone)]
pub struct Account {
    pub bell: Bell,
    pub card: Card,
}

/// Keep `value` under `key`, sealed as everything about a Community is.
fn keep(key: String, value: &impl serde::Serialize) -> Result<(), String> {
    let json = serde_json::to_string(value).map_err(|e| e.to_string())?;
    let _seal = crate::crypto::gate::sealing();
    set_sql_setting(key, crate::crypto::maybe_encrypt_text(&json)?)
}

/// What [`keep`] kept, `None` when there is none this device can read.
fn kept<T: serde::de::DeserializeOwned>(key: String) -> Option<T> {
    let raw = get_sql_setting(key).ok()??;
    serde_json::from_str(&crate::crypto::maybe_decrypt_text(&raw)).ok()
}

struct AccountKey;
type AccountSlot = tokio::sync::Mutex<Option<(K, Account)>>;

const CARD_KEY: &str = "bells_card";

/// The bell key every device of this account derives, once its synced secrets are in.
fn synced_secret() -> Option<K> {
    let root = crate::presence::config::ensure()?.root_key()?;
    Some(h("vector/bell/account", &[root.as_bytes()]))
}

/// This account's bell key and card. `shared` insists on the key its other devices have, which
/// registering and moderating go by; a client that syncs nothing (a bot) rings with one it
/// makes each run.
pub async fn account(shared: bool) -> Result<Account, String> {
    let synced = synced_secret();
    if shared && synced.is_none() {
        return Err("this account's settings are still syncing".into());
    }
    let cell = crate::db::current_session().scoped::<AccountKey, AccountSlot>();
    let mut held = cell.lock().await;
    if let Some((_, a)) = held.as_ref().filter(|(k, _)| synced.is_none_or(|s| s == *k)) {
        return Ok(a.clone());
    }
    let secret = synced.unwrap_or_else(super::random_32);
    let bell = Bell::from_secret(secret);
    let card = signed_card(&bell, synced.is_some()).await?;
    let a = Account { bell, card };
    *held = Some((secret, a.clone()));
    Ok(a)
}

/// The npub's word for `bell`, asked of its signer once per key.
async fn signed_card(bell: &Bell, keep: bool) -> Result<Card, String> {
    let me = crate::state::my_public_key();
    let public = bell.public().serialize();
    let kept = get_sql_setting(CARD_KEY.into())?.and_then(|s| Card::from_event(&crate::event_json::event(&s).ok()?));
    // A push read with Vector closed has the account's database open but nobody signed in:
    // the card kept there is that account's own.
    if let Some(c) = kept.filter(|c| c.bell == public && me.is_none_or(|m| c.npub == m.to_bytes())) {
        return Ok(c);
    }
    let me = me.ok_or("not signed in")?;
    let unsigned = EventBuilder::new(Kind::Custom(CARD_KIND), Card::content(&bell.public()))
        .tag(Tag::identifier(CARD_D))
        .finalize_unsigned_with_id(me);
    let signer = crate::signer::active_signer()?;
    let event = crate::signer::unprompted(signer.sign_event_async(unsigned)).await.map_err(|e| e.to_string())?;
    let card = Card::from_event(&event).ok_or("the signer changed the push card")?;
    if keep {
        set_sql_setting(CARD_KEY.into(), event.as_json())?;
    }
    Ok(card)
}

// ── Lines ────────────────────────────────────────────────────────────────────

/// Which of a Community's lines this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Which {
    /// Everything read with the Community's own key.
    Community,
    /// A private Channel.
    Channel([u8; 32]),
    /// What a restricted Channel's writers post, whoever reads it.
    Posts([u8; 32]),
}

impl Which {
    /// How the Control Plane and this device's records name it.
    pub fn key(&self) -> String {
        match self {
            Which::Community => String::new(),
            Which::Channel(c) => bytes_to_hex_32(c),
            Which::Posts(c) => format!("p{}", bytes_to_hex_32(c)),
        }
    }

    pub fn channel(&self) -> Option<&[u8; 32]> {
        match self {
            Which::Community => None,
            Which::Channel(c) | Which::Posts(c) => Some(c),
        }
    }

    pub fn line(&self, community: &CommunityId) -> Line {
        match self {
            Which::Community => Line::new(&community.0, None),
            Which::Channel(c) => Line::new(&community.0, Some(c)),
            Which::Posts(c) => Line::new(&community.0, Some(&h("posts", &[c]))),
        }
    }
}

/// One line as its Community stands: the secret its readers share and, where only some post,
/// the address they post at.
#[derive(Clone, PartialEq, Eq)]
pub struct Reading {
    pub which: Which,
    pub read: K,
    pub poster: Option<secp256k1::PublicKey>,
}

impl Reading {
    pub fn scope(&self, community: &CommunityId, auth: &Auth) -> Scope {
        Scope::new(&self.which.line(community), &self.read, self.poster.as_ref(), auth)
    }

    fn at(which: Which, community: &CommunityId, secret: &K, epoch: super::Epoch, poster: Option<secp256k1::PublicKey>) -> Reading {
        let read = h("vector/bell/read", &[secret, &community.0, which.key().as_bytes(), &epoch.0.to_be_bytes()]);
        Reading { which, read, poster }
    }
}

/// A x-only key as the point both sides use: the even one.
fn even(x: &[u8; 32]) -> Option<secp256k1::PublicKey> {
    let mut b = [2u8; 33];
    b[1..].copy_from_slice(x);
    secp256k1::PublicKey::from_slice(&b).ok()
}

/// The secret behind [`even`].
fn even_secret(k: &Keys) -> Option<secp256k1::SecretKey> {
    let s = secp256k1::SecretKey::from_byte_array(&k.secret_key().to_secret_bytes()).ok()?;
    let odd = vector_push::bell::keys::public(&s).x_only_public_key().1 == secp256k1::Parity::Odd;
    Some(if odd { s.negate() } else { s })
}

fn poster_of(ch: &ChannelV2) -> Option<secp256k1::PublicKey> {
    even(&ch.writers.as_ref()?.current_writer()?.1)
}

/// Every line of `c` this device can read.
pub fn readings(c: &CommunityV2) -> Vec<Reading> {
    let id = c.id();
    let mut out = vec![Reading::at(Which::Community, id, &c.community_root, c.root_epoch, None)];
    for ch in &c.channels {
        if ch.private && ch.key.is_none() {
            continue;
        }
        let (secret, epoch) = c.channel_secret(ch);
        // A Locked Channel has nothing its writers didn't write.
        if ch.private && !ch.locked() {
            out.push(Reading::at(Which::Channel(ch.id.0), id, &secret, epoch, None));
        }
        if let Some(p) = ch.restricted().then(|| poster_of(ch)).flatten() {
            out.push(Reading::at(Which::Posts(ch.id.0), id, &secret, epoch, Some(p)));
        }
    }
    out
}

/// The line a message in `ch` rings, with the secret that signs for it: `None` when this device
/// can't post there.
fn ringing(c: &CommunityV2, ch: &ChannelV2, as_writer: bool) -> Option<(Reading, secp256k1::SecretKey)> {
    let (secret, epoch) = c.channel_secret(ch);
    if as_writer {
        let (_, _, group) = super::v2::service::live_writer_of(c, ch)?;
        let own = even_secret(group.keys())?;
        let r = Reading::at(Which::Posts(ch.id.0), c.id(), &secret, epoch, Some(vector_push::bell::keys::public(&own)));
        let s = Scope::ring_secret(&r.read, Some(&own));
        return Some((r, s));
    }
    let r = match ch.private {
        true => Reading::at(Which::Channel(ch.id.0), c.id(), &secret, epoch, None),
        false => Reading::at(Which::Community, c.id(), &c.community_root, c.root_epoch, None),
    };
    let s = Scope::ring_secret(&r.read, None);
    Some((r, s))
}

// ── What moved ───────────────────────────────────────────────────────────────

struct Pending;
#[derive(Default)]
struct Due {
    /// Community, and whether this device made the change.
    changed: std::collections::HashMap<[u8; 32], bool>,
    running: bool,
}

fn due() -> Arc<std::sync::Mutex<Due>> {
    crate::db::current_session().scoped::<Pending, _>()
}

/// Changes land in bursts (a ban is a dozen writes), so they wait this long for each other.
const SETTLE: std::time::Duration = std::time::Duration::from_secs(4);

/// `community`'s keys, Roles, bans or settings moved: bring this phone's registrations and, for
/// a moderator, everyone's closed phones in line. `mine` when this device moved them, which
/// makes finishing the job its own.
pub fn changed(community: &CommunityId, mine: bool) {
    if !started() {
        return;
    }
    {
        let d = due();
        let mut d = d.lock().unwrap_or_else(|e| e.into_inner());
        *d.changed.entry(community.0).or_default() |= mine;
        if std::mem::replace(&mut d.running, true) {
            return;
        }
    }
    crate::db::spawn_bound(async move {
        loop {
            crate::rt::time::sleep(SETTLE).await;
            let batch = {
                let d = due();
                let mut d = d.lock().unwrap_or_else(|e| e.into_inner());
                if d.changed.is_empty() {
                    d.running = false;
                    return;
                }
                std::mem::take(&mut d.changed)
            };
            for (id, mine) in batch {
                settle(&CommunityId(id), mine).await;
            }
        }
    });
}

/// [`changed`] for every Community, for a setting that reaches them all.
pub fn changed_everywhere() {
    if started() {
        for id in crate::db::community::list_community_ids().unwrap_or_default() {
            changed(&id, false);
        }
    }
}

/// [`changed`] for the Community the stored message `id` is in.
pub fn changed_around(id: &str) {
    if !started() {
        return;
    }
    let channel = crate::db::events::event_delete_context(id).ok().flatten().map(|(channel, ..)| channel);
    let community = channel.and_then(|c| crate::db::community::community_id_for_channel(&c).ok().flatten());
    if let Some(id) = community.and_then(|c| super::id32_from_hex(&c)) {
        changed(&CommunityId(id), false);
    }
}

async fn settle(id: &CommunityId, mine: bool) {
    let cid = &bytes_to_hex_32(&id.0)[..8];
    // Moderators first: a phone then registers where they just moved everyone.
    if let Err(e) = staff::run(id, mine).await {
        crate::log_net_fail!("[Bells {}] moderating: {}", cid, e);
    }
    if let Err(e) = phone::refresh(id).await {
        crate::log_net_fail!("[Bells {}] registering: {}", cid, e);
    }
}

struct Started;

/// Whether this client keeps registrations and moderates: an app does, a bot only rings.
pub fn started() -> bool {
    crate::db::current_session().scoped::<Started, std::sync::atomic::AtomicBool>().load(std::sync::atomic::Ordering::Relaxed)
}

/// Start for the live session, once its synced settings are in. Idempotent. `at_desk` on a
/// computer, whose use holds the account's phones.
pub fn start(at_desk: bool) {
    let on = crate::db::current_session().scoped::<Started, std::sync::atomic::AtomicBool>();
    if on.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    busy::start(at_desk);
    crate::db::spawn_bound(async {
        loop {
            busy::note_phone(None);
            changed_everywhere();
            phone::finish_leaving().await;
            crate::rt::time::sleep(phone::CHECK_EVERY).await;
        }
    });
}

//! Game invites (Vector-only, not CORD): one instance's log planes and realtime topic handed to
//! someone outside its chat, who then plays with full writes. There is no kick: posting the game
//! again starts a fresh session, and the old one's keys stop mattering.
//!
//! An invite carries plane secrets, never an epoch root, so it opens one game's log and nothing
//! else. The log itself carries the Vector-only control entries ([`Control`]) that let members
//! accept guests, carry them across epochs, and let players find each other's nodes.

use std::collections::HashSet;

use nostr_sdk::prelude::{EventBuilder, Kind, PublicKey, Tag, Timestamp, ToBech32, UnsignedEvent};
use serde::{Deserialize, Serialize};

use crate::community::v2::derive::GroupKey;
use crate::event_ext::FinalizeUnsignedWithId;
use crate::types::Attachment;

/// The message tag an invite rides in: `["xdc-invite", <invite json>]`.
pub const TAG: &str = "xdc-invite";
/// A guest's entries stop being accepted once nobody has played or invited for this long.
pub const GUEST_IDLE_MS: u64 = 24 * 3600 * 1000;
/// How long a realtime advertisement stands on the log.
pub const AD_TTL_SECS: u64 = 600;
/// The realtime chat a guest's session runs under: no chat of this account, only the game's log.
pub const GUEST_CHAT: &str = "xdc-guest:";
/// An advertisement older than half its life is refreshed while the session lasts.
pub const AD_REFRESH_SECS: u64 = AD_TTL_SECS / 2;
/// Bounds a hostile invite can't push past: 900 planes still fit one 64 KB wrap.
const MAX_PLANES: usize = 900;
const MAX_RELAYS: usize = 16;

fn one() -> u32 {
    1
}

/// The app file, for an invite that travels without an attachment of its own (a public lobby).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct InviteFile {
    pub url: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fallback: Vec<String>,
    pub key: String,
    pub nonce: String,
    pub hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ox: Option<String>,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub name: String,
}

impl InviteFile {
    pub fn from_attachment(a: &Attachment) -> Self {
        InviteFile {
            url: a.url.clone(),
            fallback: a.fallback_urls.clone(),
            key: a.key.clone(),
            nonce: a.nonce.clone(),
            hash: a.id.clone(),
            ox: a.original_hash.clone(),
            size: a.size,
            name: a.name.clone(),
        }
    }

    /// The file as a chat attachment: never an instance of its own, the invite names that.
    pub fn to_attachment(&self) -> Attachment {
        Attachment {
            id: self.hash.clone(),
            key: self.key.clone(),
            nonce: self.nonce.clone(),
            extension: "xdc".into(),
            name: self.name.clone(),
            url: self.url.clone(),
            size: self.size,
            original_hash: self.ox.clone(),
            fallback_urls: self.fallback.clone(),
            ..Default::default()
        }
    }
}

/// What a guest needs to play one instance.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Invite {
    #[serde(default = "one")]
    pub v: u32,
    /// Random, so a re-invite reads as new activity on the log.
    pub id: String,
    /// The app's display name.
    pub name: String,
    /// The App Store listing it came from, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
    /// The instance's `webxdc-topic`, also its realtime topic.
    pub topic: String,
    /// Hex plane secrets, newest (the one to write) first.
    pub planes: Vec<String>,
    pub relays: Vec<String>,
    /// The inviter's npub.
    pub host: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub public: bool,
    /// The app message's absolute expiry, which every entry inherits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<InviteFile>,
    /// The Channel epoch of the newest plane; rekeys for later epochs carry the guest on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epoch: Option<u64>,
}

impl Invite {
    pub fn to_tag(&self) -> Vec<String> {
        vec![TAG.to_string(), serde_json::to_string(self).unwrap_or_default()]
    }

    pub fn from_tags<'a>(mut tags: impl Iterator<Item = &'a [String]>) -> Option<Self> {
        let t = tags.find(|t| t.first().map(String::as_str) == Some(TAG))?;
        Self::parse(t.get(1)?)
    }

    /// An invite as received: anything malformed or past the bounds is no invite at all.
    pub fn parse(json: &str) -> Option<Self> {
        let mut inv: Invite = serde_json::from_str(json).ok()?;
        super::topic_bytes(&inv.topic)?;
        PublicKey::parse(&inv.host).ok()?;
        if inv.planes.is_empty() || inv.planes.len() > MAX_PLANES || inv.relays.is_empty() {
            return None;
        }
        if inv.plane_keys().len() != inv.planes.len() {
            return None;
        }
        inv.relays.retain(|r| r.starts_with("wss://") || r.starts_with("ws://"));
        inv.relays.truncate(MAX_RELAYS);
        if inv.relays.is_empty() {
            return None;
        }
        inv.name = inv.name.chars().filter(|c| !c.is_control()).take(64).collect();
        Some(inv)
    }

    /// The planes this invite opens, newest first.
    pub fn plane_keys(&self) -> Vec<GroupKey> {
        self.planes.iter().filter_map(|h| plane_from_hex(h)).collect()
    }

    /// Fold in a plane learned later (a rekey); returns whether it was new.
    pub fn adopt_plane(&mut self, secret_hex: &str) -> bool {
        if plane_from_hex(secret_hex).is_none() || self.planes.iter().any(|p| p.eq_ignore_ascii_case(secret_hex)) {
            return false;
        }
        self.planes.insert(0, secret_hex.to_ascii_lowercase());
        self.planes.truncate(MAX_PLANES);
        true
    }

    pub(crate) fn heap_bytes(&self) -> usize {
        self.id.capacity()
            + self.name.capacity()
            + self.topic.capacity()
            + self.host.capacity()
            + self.planes.iter().map(String::capacity).sum::<usize>()
            + self.relays.iter().map(String::capacity).sum::<usize>()
            + self.store.as_ref().map_or(0, String::capacity)
    }
}

fn plane_from_hex(h: &str) -> Option<GroupKey> {
    let b: [u8; 32] = crate::simd::hex::hex_string_to_bytes_checked(h)?.try_into().ok()?;
    GroupKey::from_secret(&b)
}

/// A plane's secret as an invite carries it.
pub fn plane_hex(g: &GroupKey) -> String {
    crate::simd::hex::bytes_to_hex_32(&g.secret())
}

/// Join the game an invite names: its keys are kept, sealed, under its topic. A second join of
/// the same game keeps whichever planes this device already learned.
pub fn join(invite: Invite, chat_id: &str, message_id: &str) -> Result<(), String> {
    let mut invite = invite;
    let joined_at = match crate::db::xdc_state::guest(&invite.topic)? {
        Some(held) => {
            for p in held.invite.planes.iter().rev() {
                invite.adopt_plane(p);
            }
            invite.epoch = invite.epoch.max(held.invite.epoch);
            held.joined_at
        }
        None => crate::clock::now_ms(),
    };
    crate::db::xdc_state::save_guest(&crate::db::xdc_state::Guest { invite, chat_id: chat_id.into(), message_id: message_id.into(), joined_at })
}

/// Follow rekeys sealed to this account past the epoch it holds; the updated invite when one
/// brought a new plane.
pub async fn adopt_rekeys<S: crate::signer::VectorSigner + ?Sized>(topic: &str, signer: &S, me_hex: &str) -> Result<Option<Invite>, String> {
    let Some(mut g) = crate::db::xdc_state::guest(topic)? else { return Ok(None) };
    let held = g.invite.epoch;
    let mut changed = false;
    for c in crate::db::xdc_state::controls(topic, "rekey")? {
        let Control::Rekey { epoch, keys } = &c.control else { continue };
        if held.is_some_and(|h| *epoch <= h) {
            continue;
        }
        let Ok(author) = PublicKey::from_hex(&c.author) else { continue };
        for k in keys.iter().filter(|k| k.p == me_hex) {
            if let Ok(secret) = nostr_sdk::prelude::AsyncNip44::nip44_decrypt_async(signer, &author, &k.k).await {
                if g.invite.adopt_plane(secret.trim()) {
                    g.invite.epoch = g.invite.epoch.max(Some(*epoch));
                    changed = true;
                }
            }
        }
    }
    if !changed {
        return Ok(None);
    }
    crate::db::xdc_state::save_guest(&g)?;
    Ok(Some(g.invite))
}

pub fn guest_chat(topic: &str) -> String {
    format!("{GUEST_CHAT}{topic}")
}

/// The game a guest chat id names.
pub fn guest_topic(chat_id: &str) -> Option<&str> {
    chat_id.strip_prefix(GUEST_CHAT)
}

/// Whether this device plays `topic` through its log as well as its chat: joined as a guest, or
/// opened to guests by a member.
pub fn log_open(topic: &str) -> bool {
    use crate::db::xdc_state as store;
    matches!(store::guest(topic), Ok(Some(_)))
        || store::controls(topic, "open").is_ok_and(|c| !c.is_empty())
        || store::controls(topic, "public").is_ok_and(|c| !c.is_empty())
}

/// The instance `topic` as this device opens it, for log writes outside an open window.
async fn opened_for(topic: &str) -> Result<super::app::Opened, String> {
    if matches!(crate::db::xdc_state::guest(topic)?, Some(_)) {
        return super::app::Opened::guest(topic);
    }
    let inst = crate::db::xdc_state::instance(topic)?.ok_or("this game isn't here")?;
    super::app::Opened::open(&inst.chat_id, &inst.message_id).await
}

/// Whether anyone holding `topic`'s invite may join: strangers, in other words.
pub fn is_public(topic: &str) -> bool {
    use crate::db::xdc_state as store;
    store::controls(topic, "public").is_ok_and(|c| !c.is_empty()) || matches!(store::guest(topic), Ok(Some(g)) if g.invite.public)
}

/// Put this node on the log of an instance open to guests, so players who can't read the chat
/// still find it. Nothing for an instance that never had a guest.
pub async fn advertise(topic: &str, node_addr: &str) -> Result<(), String> {
    if !log_open(topic) {
        return Ok(());
    }
    let opened = opened_for(topic).await?;
    let log = opened.log().await?;
    let me = crate::state::my_public_key().ok_or("Not logged in")?;
    let signer = crate::signer::active_signer()?;
    let ttl = crate::clock::now_secs() + AD_TTL_SECS;
    let expires = Some(opened.expires.map_or(ttl, |e| e.min(ttl)));
    let t = crate::community::transport::LiveTransport::with_timeout(std::time::Duration::from_secs(10));
    let ad = Control::Ad { node: node_addr.to_string(), voice: crate::party_ads::mine(topic) };
    log.post_control(&t, &signer, me, ad, None, expires).await
}

/// Advertisements on `topic`'s log still standing, newest per player, others only.
pub fn recent_ads(topic: &str, me_hex: &str, now_secs: u64) -> Vec<(String, String, u64)> {
    let mut newest: std::collections::HashMap<String, (String, u64)> = std::collections::HashMap::new();
    for c in crate::db::xdc_state::controls(topic, "ad").unwrap_or_default() {
        let Control::Ad { node, .. } = c.control else { continue };
        let at = c.at_ms / 1000;
        if c.author == me_hex || at + AD_TTL_SECS < now_secs {
            continue;
        }
        if newest.get(&c.author).is_none_or(|(_, held)| *held <= at) {
            newest.insert(c.author, (node, at));
        }
    }
    newest
        .into_iter()
        .filter_map(|(hex, (node, at))| Some((PublicKey::from_hex(&hex).ok()?.to_bech32().ok()?, node, at)))
        .collect()
}

/// When this account last advertised on `topic`'s log, seconds.
pub fn my_last_ad(topic: &str, me_hex: &str) -> Option<u64> {
    crate::db::xdc_state::controls(topic, "ad").ok()?.into_iter().filter(|c| c.author == me_hex).map(|c| c.at_ms / 1000).max()
}

/// What a client's lobby hears for each player the log brings: chat, npub, topic.
type AdHook = fn(&str, &str, &str);
static AD_HOOK: std::sync::OnceLock<AdHook> = std::sync::OnceLock::new();

/// A client's lobby hears each player the log brings, after core dialled them in.
pub fn on_ads(hook: AdHook) {
    let _ = AD_HOOK.set(hook);
}

/// Dial in the players newly advertised on the log, as `chat_id`'s session knows them.
#[cfg_attr(not(feature = "xdc"), allow(unused_variables))]
pub async fn take_ads(chat_id: &str, topic: &str, controls: &[crate::db::xdc_state::StoredControl], me_hex: &str) {
    #[cfg(feature = "xdc")]
    {
        let now = crate::clock::now_secs();
        for c in controls {
            let Control::Ad { node, voice } = &c.control else { continue };
            let at = c.at_ms / 1000;
            if c.author == me_hex || at + AD_TTL_SECS < now {
                continue;
            }
            let (Ok(pk), Ok(addr)) = (PublicKey::from_hex(&c.author), crate::xdc::wire::decode_node_addr(node)) else { continue };
            let Ok(npub) = pk.to_bech32() else { continue };
            if let Some(voice) = voice {
                crate::party_ads::note(chat_id, &npub, topic, voice, at);
            }
            let sig = crate::xdc::signal::Signal { chat_id: chat_id.to_string(), npub, topic: topic.to_string(), node_addr: Some(addr), created_at: at, current: true };
            crate::xdc::session::apply_signal(&sig).await;
            if let Some(hook) = AD_HOOK.get() {
                hook(chat_id, &sig.npub, topic);
            }
        }
    }
}

/// A fresh invite id.
pub fn new_id() -> String {
    super::new_uid()
}

/// A Vector-only entry on an instance's log. Apps never see these.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Control {
    /// A member opened the instance to guests (written before each invite goes out).
    Open { id: String },
    /// A guest is in, on the plane this entry sits on.
    Seat,
    /// The plane of `epoch`, sealed to each guest still playing.
    Rekey { epoch: u64, keys: Vec<SealedKey> },
    /// The session went Public: everyone writes the plane `secret` derives from now on.
    Public { secret: String },
    /// A player's Iroh node, for guests who can't read the chat's peer signals.
    Ad {
        node: String,
        /// Their voice party address, when they are in one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        voice: Option<String>,
    },
}

/// One guest's copy of a plane secret, NIP-44 sealed from the rekey's author.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct SealedKey {
    pub p: String,
    pub k: String,
}

impl Control {
    pub fn name(&self) -> &'static str {
        match self {
            Control::Open { .. } => "open",
            Control::Seat => "seat",
            Control::Rekey { .. } => "rekey",
            Control::Public { .. } => "public",
            Control::Ad { .. } => "ad",
        }
    }

    /// Only members with write rights may open, rekey or publicise an instance.
    pub fn needs_writer(&self) -> bool {
        matches!(self, Control::Open { .. } | Control::Rekey { .. } | Control::Public { .. })
    }
}

/// The plane a Public session writes, from its secret.
pub fn public_plane(secret: &[u8; 32], topic: &[u8; 32]) -> GroupKey {
    crate::community::v2::derive::xdc_state_group_key(secret, topic)
}

/// Whether a guest entry at `at_ms` falls inside the session's life: something was played or
/// invited within [`GUEST_IDLE_MS`] before it.
pub fn within_idle(last_activity_ms: Option<u64>, at_ms: u64) -> bool {
    last_activity_ms.is_some_and(|l| at_ms.saturating_sub(l) <= GUEST_IDLE_MS)
}

/// Whether an invite sent at `sent_ms` still stands: it, or the last play seen, is under
/// [`GUEST_IDLE_MS`] old.
pub fn standing(sent_ms: u64, seen_ms: Option<u64>, now_ms: u64) -> bool {
    within_idle(Some(sent_ms.max(seen_ms.unwrap_or(0))), now_ms)
}

/// When anyone last played `invite`'s game, from this device's copy of the log and, when that
/// has gone idle, from the newest wrap its relays still hold. Only relays `chat_id` already
/// uses are asked: reading a chat must not dial one a sender picked.
pub async fn last_activity(invite: &Invite, chat_id: &str, now_ms: u64) -> Option<u64> {
    use crate::community::transport::{LiveTransport, Query, Transport};
    let topic = invite.topic.as_str();
    let held = crate::db::xdc_state::latest_activity_ms(topic, now_ms).ok().flatten();
    let ad = crate::db::xdc_state::controls(topic, "ad").ok().and_then(|c| c.last().map(|c| c.at_ms));
    let local = held.max(ad);
    if within_idle(local, now_ms) {
        return local;
    }
    let guest = crate::db::xdc_state::guest(topic).ok().flatten();
    let planes = guest.map_or_else(|| invite.plane_keys(), |g| g.invite.plane_keys());
    let relays = known_relays(chat_id, &invite.relays).await;
    if planes.is_empty() || relays.is_empty() {
        return local;
    }
    let query = Query {
        kinds: vec![crate::community::v2::stream::KIND_WRAP],
        authors: planes.iter().map(|g| g.pk_hex()).collect(),
        since: Some(now_ms.saturating_sub(GUEST_IDLE_MS) / 1000),
        limit: Some(1),
        ..Default::default()
    };
    let t = LiveTransport::with_timeout(std::time::Duration::from_secs(10));
    let found = t.fetch(&query, &relays).await.ok().and_then(|e| e.iter().map(|e| e.created_at.as_secs() * 1000).max());
    local.max(found)
}

/// Those of `relays` this account's pool or `chat_id`'s Community already connects to.
async fn known_relays(chat_id: &str, relays: &[String]) -> Vec<String> {
    let norm = |u: &str| u.trim_end_matches('/').to_ascii_lowercase();
    let mut known: HashSet<String> = HashSet::new();
    if let Some(client) = crate::state::nostr_client() {
        known.extend(client.relays().await.keys().map(|u| norm(&u.to_string())));
    }
    let community = crate::db::community::community_id_for_channel(chat_id).ok().flatten();
    let community = community.and_then(|id| crate::community::id32_from_hex(&id)).map(crate::community::CommunityId);
    if let Some(Ok(Some(c))) = community.map(|id| crate::db::community::load_community_v2(&id)) {
        known.extend(c.relays.iter().map(|u| norm(u)));
    }
    relays.iter().filter(|u| known.contains(&norm(u))).cloned().collect()
}

/// Authors who joined as guests, from the seats stored for `topic`.
pub fn seated(topic: &str) -> HashSet<String> {
    crate::db::xdc_state::controls(topic, "seat").unwrap_or_default().into_iter().map(|c| c.author).collect()
}

/// The DM rumor that carries an invite: the app file re-referenced as a kind-15 attachment (no
/// upload, and no `webxdc-topic`, so it never starts an instance of its own) with the invite tag.
pub fn dm_rumor(me: PublicKey, peer: &PublicKey, invite: &Invite, file: &InviteFile, expiration: Option<u64>, at_ms: u64) -> UnsignedEvent {
    let mut b = EventBuilder::new(Kind::from_u16(15), &file.url)
        .custom_created_at(Timestamp::from_secs(at_ms / 1000))
        .tag(Tag::public_key(*peer))
        .tag(Tag::custom("file-type", [crate::crypto::mime_from_extension("xdc")]))
        .tag(Tag::custom("size", [file.size.to_string()]))
        .tag(Tag::custom("encryption-algorithm", ["aes-gcm"]))
        .tag(Tag::custom("decryption-key", [file.key.as_str()]))
        .tag(Tag::custom("decryption-nonce", [file.nonce.as_str()]))
        .tag(Tag::custom("ox", [file.ox.clone().unwrap_or_else(|| file.hash.clone())]));
    for fb in &file.fallback {
        b = b.tag(Tag::custom("fallback", [fb.as_str()]));
    }
    if !file.name.is_empty() {
        b = b.tag(Tag::custom("name", [file.name.as_str()]));
    }
    b = b.tag(Tag::custom("ms", [(at_ms % 1000).to_string()]));
    if let Some(e) = expiration {
        b = b.tag(Tag::expiration(Timestamp::from_secs(e)));
    }
    let t = invite.to_tag();
    b.tag(Tag::custom(t[0].as_str(), [t[1].as_str()])).finalize_unsigned_with_id(me)
}

/// The tags a Channel message carries an invite in: the file as `imeta` plus the invite.
pub fn channel_tags(invite: &Invite, file: &InviteFile) -> Vec<Tag> {
    let t = invite.to_tag();
    vec![crate::community::attachments::attachment_to_imeta(&file.to_attachment()), Tag::custom(t[0].as_str(), [t[1].as_str()])]
}

/// The public status slot a Public game's invite stands in.
pub const LOBBY_D: &str = "vector:lobby";
/// A lobby lapses unless the open game refreshes it.
pub const LOBBY_TTL_SECS: u64 = 3600;

/// A Public game's lobby: its invite, file included, for anyone who looks at the profile.
pub fn lobby_event(invite: &Invite, file: &InviteFile, now_secs: u64) -> Result<EventBuilder, String> {
    let mut invite = invite.clone();
    invite.public = true;
    invite.file = Some(file.clone());
    let until = invite.expires.map_or(now_secs + LOBBY_TTL_SECS, |e| e.min(now_secs + LOBBY_TTL_SECS));
    Ok(EventBuilder::new(Kind::Custom(30315), serde_json::to_string(&invite).map_err(|e| e.to_string())?)
        .tag(Tag::identifier(LOBBY_D))
        .tag(Tag::expiration(Timestamp::from_secs(until)))
        .tag(Tag::custom("client", ["vector"])))
}

/// The lobby slot emptied: the game closed or went private.
pub fn lobby_closed(now_secs: u64) -> EventBuilder {
    EventBuilder::new(Kind::Custom(30315), "")
        .tag(Tag::identifier(LOBBY_D))
        .tag(Tag::expiration(Timestamp::from_secs(now_secs + 60)))
        .tag(Tag::custom("client", ["vector"]))
}

/// A lobby event's invite, when it is a live, well-formed Public game.
pub fn lobby_invite(content: &str, expiration: Option<u64>, now_secs: u64) -> Option<Invite> {
    if expiration.is_some_and(|e| e <= now_secs) {
        return None;
    }
    let invite = Invite::parse(content)?;
    (invite.public && invite.file.is_some()).then_some(invite)
}

/// `npub`'s Public game, from their lobby slot.
pub async fn fetch_lobby(npub: &PublicKey) -> Option<Invite> {
    let client = crate::state::nostr_client()?;
    let filter = nostr_sdk::prelude::Filter::new()
        .kind(Kind::Custom(30315))
        .author(*npub)
        .identifier(LOBBY_D)
        .limit(1);
    let events = client.fetch_events(filter).timeout(crate::relay_request_timeout(std::time::Duration::from_secs(8))).await.ok()?;
    let e = events.into_iter().max_by_key(|e| e.created_at)?;
    let exp = e.tags.iter().find_map(|t| {
        let s = t.as_slice();
        (s.len() >= 2 && s[0] == "expiration").then(|| s[1].parse::<u64>().ok()).flatten()
    });
    lobby_invite(&e.content, exp, crate::clock::now_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invite() -> Invite {
        let topic = crate::webxdc::base32_nopad_encode(&[7u8; 32]);
        Invite {
            v: 1,
            id: "abc".into(),
            name: "Snek".into(),
            store: None,
            topic,
            planes: vec!["11".repeat(32), "22".repeat(32)],
            relays: vec!["wss://relay.example".into()],
            host: nostr_sdk::prelude::Keys::generate().public_key().to_hex(),
            public: false,
            expires: None,
            file: None,
            epoch: None,
        }
    }

    #[test]
    fn a_lobby_round_trips_and_a_stale_or_private_one_is_refused() {
        let inv = invite();
        let file = InviteFile { url: "https://x/y".into(), fallback: vec![], key: "k".into(), nonce: "n".into(), hash: "ab".repeat(32), ox: None, size: 9, name: "snek.xdc".into() };
        let keys = nostr_sdk::prelude::Keys::generate();
        let ev = lobby_event(&inv, &file, 1_000).unwrap().finalize_unsigned_with_id(keys.public_key());
        let got = lobby_invite(&ev.content, Some(1_000 + LOBBY_TTL_SECS), 1_000).unwrap();
        assert!(got.public);
        assert_eq!(got.file.as_ref(), Some(&file));
        assert_eq!(got.topic, inv.topic);
        assert!(lobby_invite(&ev.content, Some(999), 1_000).is_none(), "lapsed");
        assert!(lobby_invite(&serde_json::to_string(&inv).unwrap(), None, 1_000).is_none(), "not public");
    }

    #[test]
    fn an_invite_round_trips_through_its_tag() {
        let inv = invite();
        let tag = inv.to_tag();
        assert_eq!(Invite::from_tags(std::iter::once(tag.as_slice())), Some(inv));
    }

    #[test]
    fn a_malformed_invite_is_no_invite() {
        let mut bad = invite();
        bad.planes = vec!["zz".into()];
        assert!(Invite::parse(&serde_json::to_string(&bad).unwrap()).is_none(), "a plane that is no key");
        let mut bad = invite();
        bad.relays = vec!["https://not-a-relay".into()];
        assert!(Invite::parse(&serde_json::to_string(&bad).unwrap()).is_none(), "no relay left");
        let mut bad = invite();
        bad.topic = "short".into();
        assert!(Invite::parse(&serde_json::to_string(&bad).unwrap()).is_none(), "no topic");
        let mut bad = invite();
        bad.planes = vec!["11".repeat(32); MAX_PLANES + 1];
        assert!(Invite::parse(&serde_json::to_string(&bad).unwrap()).is_none(), "too many planes");
    }

    #[test]
    fn a_rekeyed_plane_goes_first_once() {
        let mut inv = invite();
        assert!(inv.adopt_plane(&"33".repeat(32)));
        assert_eq!(inv.planes[0], "33".repeat(32));
        assert!(!inv.adopt_plane(&"33".repeat(32)));
        assert!(!inv.adopt_plane("nothex"));
        assert_eq!(inv.planes.len(), 3);
    }

    #[test]
    fn controls_round_trip_tagged_by_type() {
        for c in [
            Control::Open { id: "x".into() },
            Control::Seat,
            Control::Rekey { epoch: 4, keys: vec![SealedKey { p: "aa".into(), k: "bb".into() }] },
            Control::Public { secret: "cc".into() },
            Control::Ad { node: "dd".into(), voice: None },
        ] {
            let json = serde_json::to_string(&c).unwrap();
            assert!(json.contains(&format!("\"t\":\"{}\"", c.name())));
            assert_eq!(serde_json::from_str::<Control>(&json).unwrap(), c);
        }
    }

    #[test]
    fn the_idle_window_is_a_day() {
        assert!(within_idle(Some(1_000), 1_000 + GUEST_IDLE_MS));
        assert!(!within_idle(Some(1_000), 1_001 + GUEST_IDLE_MS));
        assert!(!within_idle(None, 5));
        let day = GUEST_IDLE_MS;
        assert!(standing(10 * day, None, 11 * day));
        assert!(!standing(10 * day, None, 11 * day + 1));
        assert!(standing(day, Some(10 * day), 11 * day), "a game still being played keeps its invite");
    }

    #[test]
    fn a_dm_invite_is_a_file_with_no_instance_of_its_own() {
        let me = nostr_sdk::prelude::Keys::generate().public_key();
        let peer = nostr_sdk::prelude::Keys::generate().public_key();
        let file = InviteFile { url: "https://b.example/f".into(), fallback: vec![], key: "aa".into(), nonce: "bb".into(), hash: "cc".into(), ox: None, size: 9, name: "snek.xdc".into() };
        let inv = invite();
        let r = dm_rumor(me, &peer, &inv, &file, Some(77), 5_123);
        assert_eq!(r.kind.as_u16(), 15);
        assert!(r.tags.iter().all(|t| t.as_slice()[0] != "webxdc-topic"));
        assert_eq!(Invite::from_tags(r.tags.iter().map(|t| t.as_slice())), Some(inv));
        assert_eq!(r.tags.expiration().map(|t| t.as_secs()), Some(77));
    }
}

//! CORD-03 Chat Plane — a Channel's messages over the v2 stream envelope.
//!
//! Every chat action is an unsigned rumor in an **encrypted seal** (CORD-02 §5
//! makes 20013 mandatory here — chat content must never be liftable as a
//! standalone public event) inside a wrap at the Channel's stream address.
//! The rumor kinds reuse standard Nostr shapes wherever one fits:
//!   - kind 9 message (NIP-C7: content = text, replies via a `q` tag naming
//!     the parent RUMOR id — never the outer wrap's, which differs per re-wrap)
//!   - kind 7 reaction (NIP-25: `e`/`p`/`k` name the target)
//!   - kind 5 delete (NIP-09: `e` = the author's own rumor id, `k` its kind)
//!   - kind 3302 edit (`e` = own message rumor id, content = replacement text)
//!   - kind 3310 WebXDC peer signal (payload opaque to the protocol)
//!   - kind 23311 typing (ephemeral tier — rides the 21059 wrap)
//!
//! Two Vector inner-tag conventions: NIP-30
//! `["emoji", shortcode, url]` tags and verbatim extra tags (NIP-92 `imeta`
//! attachments) ride inside the signed rumor, so they are author-committed.
//!
//! Every rumor MUST commit `["channel", id]` + `["epoch", n]`, checked
//! strict-equal against the coordinate whose key decrypted the wrap (CORD-03
//! §3) — the rumor's own claim is never trusted, so a keyholder of two planes
//! cannot re-seal a rumor across Channels or replay it across epochs.
//!
//! The wrap kind (1059/21059) is a transport tier, not a content authority:
//! the open side admits any allowlisted rumor kind on either wrap and lets the
//! rumor kind govern meaning. Publishers still MUST put typing on 21059
//! (relays MUST NOT store it) — that is a send-side duty, not a read gate.

use nostr_sdk::prelude::{Event, EventBuilder, Keys, PublicKey, Tag, Timestamp, UnsignedEvent,
};

use super::super::{ChannelId, Epoch};
use crate::event_ext::FinalizeUnsignedWithId;
use super::derive::{channel_group_key, GroupKey};
use super::kind;
use super::stream::{self, OpenedStream, SealForm, StreamError};

const TAG_QUOTE: &str = "q";
const TAG_TARGET: &str = "e";
const TAG_TARGET_AUTHOR: &str = "p";
const TAG_TARGET_KIND: &str = "k";
const TAG_EMOJI: &str = "emoji";
const TAG_TRANSPORT: &str = "transport";
const TAG_ENDPOINT: &str = "endpoint";
const TAG_RELAY: &str = "relay";
const TAG_MUTED: &str = "muted";
const TAG_DEAFENED: &str = "deafened";
/// `["video", "screen"]` or `["video", "camera"]` on a `joined`: what its author is sending.
const TAG_VIDEO: &str = "video";
const VIDEO_SCREEN: &str = "screen";
const VIDEO_CAMERA: &str = "camera";
const TAG_DO: &str = "do";
const TAG_TO: &str = "to";
/// The transport a peer-to-peer call names (CORD-07 §8).
pub const TRANSPORT_IROH: &str = "iroh";

/// Errors from the chat plane layer (envelope errors ride inside).
#[derive(Debug)]
pub enum ChatError {
    Stream(StreamError),
    /// A chat rumor arrived in a plaintext seal — CORD-02 §5 requires the
    /// encrypted form on this plane, a strict reader drops the violation.
    NotEncryptedSealed,
    /// The rumor kind isn't in the chat-plane registry (retired numbers stay
    /// burned — a 3300 is never a v2 message).
    UnknownKind(u16),
    MissingTag(&'static str),
    /// A target-bearing tag appears more than once — ambiguous, rejected
    /// (same discipline as the stream module's binding tags).
    DuplicateTag(&'static str),
    /// A tag value failed its shape check (64-hex id, pubkey, or integer kind).
    BadTag(&'static str),
    /// The wrap's author matches no held `(epoch, key)` — not ours to open.
    NoHeldEpoch,
    /// The rumor's writer epoch isn't the one whose address served it (CORD-03 §3).
    WriterEpochMismatch,
    /// A lasting rumor in an ephemeral wrap.
    EphemeralWrap,
}

impl std::fmt::Display for ChatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ChatError::Stream(e) => write!(f, "stream: {e}"),
            ChatError::NotEncryptedSealed => write!(f, "chat rumor must ride an encrypted seal"),
            ChatError::UnknownKind(k) => write!(f, "rumor kind {k} is not a chat-plane kind"),
            ChatError::MissingTag(t) => write!(f, "missing chat tag: {t}"),
            ChatError::DuplicateTag(t) => write!(f, "duplicate chat tag: {t}"),
            ChatError::BadTag(t) => write!(f, "malformed chat tag: {t}"),
            ChatError::NoHeldEpoch => write!(f, "wrap author matches no held epoch key"),
            ChatError::WriterEpochMismatch => write!(f, "writer epoch doesn't match the address"),
            ChatError::EphemeralWrap => write!(f, "a lasting rumor can't ride an ephemeral wrap"),
        }
    }
}

impl std::error::Error for ChatError {}

impl From<StreamError> for ChatError {
    fn from(e: StreamError) -> Self {
        ChatError::Stream(e)
    }
}

// ── Keying (CORD-03 §1) ──────────────────────────────────────────────────────

/// A Channel's Chat Plane group key. `secret` is whatever feeds the Channel at
/// this epoch: the `community_root` for a Public Channel (at the root epoch),
/// or the Channel's independent key for a Private one (at its own channel
/// epoch). The channel id inside the derivation gives every Channel a distinct
/// address regardless of which secret feeds it.
pub fn chat_group_key(secret: &[u8; 32], channel_id: &ChannelId, epoch: Epoch) -> GroupKey {
    channel_group_key(secret, channel_id, epoch)
}

// ── Rumor builders ───────────────────────────────────────────────────────────
//
// All builders take the author's pubkey (not keys) so bunker accounts build
// identical rumors — signing happens at the seal, not here. `at_ms` is the
// full epoch-ms send time (CORD-02 §4); the binding tags are always attached.

/// Build a kind-9 message rumor. `reply_to` is the parent's
/// `(rumor_id_hex, author_hex)` — the NIP-C7 `q` tag; `emoji` the NIP-30
/// `(shortcode, url)` pairs for any `:shortcode:` in the content; `extra_tags`
/// ride verbatim (NIP-92 `imeta` attachments), author-committed by the seal.
#[allow(clippy::too_many_arguments)]
pub fn build_message_rumor(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    content: &str,
    reply_to: Option<(&str, &str)>,
    emoji: &[(&str, &str)],
    extra_tags: Vec<Tag>,
    at_ms: u64,
) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    if let Some((parent_id, parent_author)) = reply_to {
        tags.push(Tag::custom(
            "q",
            [parent_id.to_string(), String::new(), parent_author.to_string()],
        ));
    }
    for (shortcode, url) in emoji {
        tags.push(emoji_tag(shortcode, url));
    }
    tags.extend(extra_tags);
    stream::build_rumor_ms(kind::MESSAGE, author, content, tags, at_ms)
}

/// Parse the NIP-40 `["expiration", <unix secs>]` tag off a chat rumor
/// (Self-Destruct Timer). The inner twin of the wrap tag relays act on: this is
/// what drives a receiver's local countdown + purge, and the only copy that
/// survives a restart (the wrap is a discarded transport artifact).
pub(crate) fn message_expiration(rumor: &UnsignedEvent) -> Option<u64> {
    rumor.tags.iter().find_map(|tag| {
        let s = tag.as_slice();
        if s.len() >= 2 && s[0] == "expiration" {
            s[1].parse::<u64>().ok()
        } else {
            None
        }
    })
}

/// Build a kind-1111 threaded-reply rumor (NIP-22, CORD-03 §3). Uppercase
/// `K`/`E`/`P` pin the immutable thread ROOT, lowercase `k`/`e`/`p` the
/// immediate PARENT — all rumor ids. `parent_root` names the parent's own root
/// when the parent is itself a reply (inherited verbatim, so the root stays
/// stable at any depth — the exact shape Armada builds); `None` means the
/// parent IS the root.
#[allow(clippy::too_many_arguments)]
pub fn build_comment_rumor(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    content: &str,
    parent_id_hex: &str,
    parent_kind: u16,
    parent_author_hex: &str,
    parent_root: Option<(&str, u16, &str)>,
    emoji: &[(&str, &str)],
    extra_tags: Vec<Tag>,
    at_ms: u64,
) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    let (root_id, root_kind, root_author) = parent_root.unwrap_or((parent_id_hex, parent_kind, parent_author_hex));
    tags.push(Tag::custom("K", [root_kind.to_string()]));
    tags.push(Tag::custom(
        "E",
        [root_id.to_string(), String::new(), root_author.to_string()],
    ));
    tags.push(Tag::custom("P", [root_author.to_string()]));
    tags.push(Tag::custom("k", [parent_kind.to_string()]));
    tags.push(Tag::custom(
        "e",
        [parent_id_hex.to_string(), String::new(), parent_author_hex.to_string()],
    ));
    tags.push(Tag::custom("p", [parent_author_hex.to_string()]));
    for (shortcode, url) in emoji {
        tags.push(emoji_tag(shortcode, url));
    }
    tags.extend(extra_tags);
    stream::build_rumor_ms(kind::COMMENT, author, content, tags, at_ms)
}

/// Build a kind-3340 post-state rumor for the post `post_id_hex`, carrying the post's expiry so
/// it never outlives it.
pub fn build_post_state_rumor(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    post_id_hex: &str,
    change: &crate::community::forum::PostStateChange,
    expiration: Option<u64>,
    at_ms: u64,
) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    tags.push(Tag::custom(TAG_TARGET, [post_id_hex.to_string()]));
    tags.push(Tag::custom(TAG_TARGET_KIND, [kind::MESSAGE.to_string()]));
    if let Some(exp) = expiration {
        tags.push(Tag::expiration(Timestamp::from_secs(exp)));
    }
    stream::build_rumor_ms(kind::POST_STATE, author, &change.to_content(), tags, at_ms)
}

/// Build a kind-7 reaction rumor (NIP-25): `e` = the target rumor id, `p` its
/// author, `k` = the target's kind (`9` for a message, `1111` for a threaded
/// reply). `emoji_content` is the reaction itself (`"+"`, an emoji, or a
/// `:shortcode:`); `emoji` carries the NIP-30 pair when the content is a
/// custom-emoji shortcode.
#[allow(clippy::too_many_arguments)]
pub fn build_reaction_rumor(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    target_rumor_id_hex: &str,
    target_author_hex: &str,
    target_kind: u16,
    emoji_content: &str,
    emoji: Option<(&str, &str)>,
    at_ms: u64,
) -> UnsignedEvent {
    build_reaction_rumor_until(author, channel_id, epoch, target_rumor_id_hex, target_author_hex, target_kind, emoji_content, emoji, None, at_ms)
}

/// [`build_reaction_rumor`] expiring with its target at `expiration` (unix seconds).
#[allow(clippy::too_many_arguments)]
pub fn build_reaction_rumor_until(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    target_rumor_id_hex: &str,
    target_author_hex: &str,
    target_kind: u16,
    emoji_content: &str,
    emoji: Option<(&str, &str)>,
    expiration: Option<u64>,
    at_ms: u64,
) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    if let Some(at) = expiration {
        tags.push(Tag::expiration(Timestamp::from_secs(at)));
    }
    tags.push(Tag::custom("e", [target_rumor_id_hex.to_string()]));
    tags.push(Tag::custom("p", [target_author_hex.to_string()]));
    tags.push(Tag::custom(
        "k",
        [target_kind.to_string()],
    ));
    if let Some((shortcode, url)) = emoji {
        tags.push(emoji_tag(shortcode, url));
    }
    stream::build_rumor_ms(kind::REACTION, author, emoji_content, tags, at_ms)
}

/// Build a kind-1068 poll rumor (NIP-88): the question is its content, `extra_tags` carries the
/// poll's description ([`crate::polls::Poll::wire_tags`]) and anything a message would.
pub fn build_poll_rumor(author: PublicKey, channel_id: &ChannelId, epoch: Epoch, question: &str, extra_tags: Vec<Tag>, at_ms: u64) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    tags.extend(extra_tags);
    stream::build_rumor_ms(kind::POLL, author, question, tags, at_ms)
}

/// Build a kind-1018 vote rumor (NIP-88) on the poll `poll_id_hex`. `expiration` is the poll's,
/// so a vote never outlives what it answers.
pub fn build_poll_vote_rumor(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    poll_id_hex: &str,
    responses: Vec<Vec<String>>,
    expiration: Option<u64>,
    at_ms: u64,
) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    tags.push(Tag::custom("e", [poll_id_hex.to_string()]));
    tags.extend(responses.into_iter().filter_map(|t| Tag::parse(t).ok()));
    if let Some(at) = expiration {
        tags.push(Tag::expiration(nostr_sdk::prelude::Timestamp::from_secs(at)));
    }
    stream::build_rumor_ms(kind::POLL_VOTE, author, "", tags, at_ms)
}

/// Build a kind-3333 Mini App info rumor for the app message `app_id_hex`, carrying the app's
/// expiry so the line goes with it.
pub fn build_xdc_info_rumor(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    app_id_hex: &str,
    body: &crate::xdc_state::InfoBody,
    expiration: Option<u64>,
    at_ms: u64,
) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    tags.push(Tag::custom("e", [app_id_hex.to_string()]));
    if let Some(at) = expiration {
        tags.push(Tag::expiration(nostr_sdk::prelude::Timestamp::from_secs(at)));
    }
    let content = serde_json::to_string(body).unwrap_or_default();
    stream::build_rumor_ms(kind::XDC_INFO, author, &content, tags, at_ms)
}

/// Build a kind-5 delete rumor (NIP-09): `e` = the target rumor id, `k` = its
/// kind. Semantic within the plane only — members stop rendering; the wrap
/// ciphertext on relays needs a separate NIP-09 scrub by its `p` tag.
///
/// `citation` is the moderator's `vac` (CORD-04 §5) when this deletes SOMEONE
/// ELSE's message: peers resolve the removal against that exact Grant version.
/// A self-delete carries none, and neither does the owner (supreme, no grant to
/// cite) — so an absent `vac` never widens what a delete may reach.
pub fn build_delete_rumor(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    target_rumor_id_hex: &str,
    target_kind: u16,
    at_ms: u64,
    citation: Option<&crate::community::edition::AuthorityCitation>,
) -> UnsignedEvent {
    build_delete_rumor_until(author, channel_id, epoch, target_rumor_id_hex, target_kind, at_ms, citation, None)
}

/// [`build_delete_rumor`] that relays drop at `expiration` (unix seconds).
#[allow(clippy::too_many_arguments)]
pub fn build_delete_rumor_until(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    target_rumor_id_hex: &str,
    target_kind: u16,
    at_ms: u64,
    citation: Option<&crate::community::edition::AuthorityCitation>,
    expiration: Option<u64>,
) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    if let Some(exp) = expiration {
        tags.push(Tag::expiration(Timestamp::from_secs(exp)));
    }
    tags.push(Tag::custom("e", [target_rumor_id_hex.to_string()]));
    tags.push(Tag::custom(
        "k",
        [target_kind.to_string()],
    ));
    if let Some(c) = citation {
        tags.push(c.to_tag());
    }
    stream::build_rumor_ms(kind::DELETE, author, "", tags, at_ms)
}

/// Build a kind-3302 edit rumor: `e` = the author's own message rumor id,
/// content = the replacement text (fields unpinned upstream; this shape
/// matches the CORD examples). `emoji` carries the NIP-30 pairs for any
/// `:shortcode:` in the replacement — the edit is what peers render from, so
/// it must be as self-describing as the message it replaces. `expiration` is
/// the target's own NIP-40 expiry, so the edit dies with the message it edits.
#[allow(clippy::too_many_arguments)]
pub fn build_edit_rumor(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    target_rumor_id_hex: &str,
    new_content: &str,
    emoji: &[(&str, &str)],
    expiration: Option<u64>,
    at_ms: u64,
) -> UnsignedEvent {
    build_edit_rumor_tagged(author, channel_id, epoch, target_rumor_id_hex, new_content, emoji, expiration, Vec::new(), at_ms)
}

/// [`build_edit_rumor`] carrying extra tags verbatim (the edit's colour spans).
#[allow(clippy::too_many_arguments)]
pub fn build_edit_rumor_tagged(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    target_rumor_id_hex: &str,
    new_content: &str,
    emoji: &[(&str, &str)],
    expiration: Option<u64>,
    extra_tags: Vec<Tag>,
    at_ms: u64,
) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    tags.push(Tag::custom("e", [target_rumor_id_hex.to_string()]));
    for (shortcode, url) in emoji {
        tags.push(emoji_tag(shortcode, url));
    }
    if let Some(exp) = expiration {
        tags.push(Tag::expiration(Timestamp::from_secs(exp)));
    }
    tags.extend(extra_tags);
    stream::build_rumor_ms(kind::EDIT, author, new_content, tags, at_ms)
}

/// Build a kind-3310 WebXDC peer-signal rumor: `content` and `extra_tags` are
/// the app payload, opaque to the protocol, carried verbatim.
pub fn build_webxdc_rumor(
    author: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    content: &str,
    extra_tags: Vec<Tag>,
    at_ms: u64,
) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    tags.extend(extra_tags);
    stream::build_rumor_ms(kind::WEBXDC, author, content, tags, at_ms)
}

/// Build a kind-23311 typing rumor — presence of the event is the signal, it
/// carries nothing. Seal it with `ephemeral: true` so relays never store it.
/// A voice presence heartbeat (CORD-07 §4): `Some` is `joined` over iroh, naming the endpoint and
/// the relay it's reached through (a relay names no IP), and whether we're muted or deafened;
/// None is `left`.
pub fn build_voice_presence_rumor(author: PublicKey, channel_id: &ChannelId, epoch: Epoch, endpoint: Option<(&[u8; 32], Option<&str>)>, showing: super::voice::Showing, at_ms: u64) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    if let Some((ep, relay)) = endpoint {
        tags.push(Tag::custom(TAG_TRANSPORT, [TRANSPORT_IROH.to_string()]));
        tags.push(Tag::custom(TAG_ENDPOINT, [crate::simd::hex::bytes_to_hex_32(ep)]));
        if let Some(r) = relay {
            tags.push(Tag::custom(TAG_RELAY, [r.to_string()]));
        }
        if showing.muted {
            tags.push(Tag::custom(TAG_MUTED, Vec::<String>::new()));
        }
        if showing.deafened {
            tags.push(Tag::custom(TAG_DEAFENED, Vec::<String>::new()));
        }
        if showing.screen {
            tags.push(Tag::custom(TAG_VIDEO, [VIDEO_SCREEN.to_string()]));
        }
        if showing.camera {
            tags.push(Tag::custom(TAG_VIDEO, [VIDEO_CAMERA.to_string()]));
        }
    }
    stream::build_rumor_ms(kind::VOICE_PRESENCE, author, if endpoint.is_some() { "joined" } else { "left" }, tags, at_ms)
}

/// A moderator's voice directive (CORD-07 §7), citing the signer's standing.
#[allow(clippy::too_many_arguments)]
pub fn build_voice_directive_rumor(
    actor: PublicKey,
    channel_id: &ChannelId,
    epoch: Epoch,
    target: &PublicKey,
    directive: super::voice::Directive,
    to: Option<&[u8; 32]>,
    citation: Option<&crate::community::edition::AuthorityCitation>,
    at_ms: u64,
) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    tags.push(Tag::public_key(*target));
    tags.push(Tag::custom(TAG_DO, [directive.as_str().to_string()]));
    if let Some(to) = to {
        tags.push(Tag::custom(TAG_TO, [crate::simd::hex::bytes_to_hex_32(to)]));
    }
    if let Some(c) = citation {
        tags.push(c.to_tag());
    }
    stream::build_rumor_ms(kind::VOICE_DIRECTIVE, actor, "", tags, at_ms)
}

pub fn build_typing_rumor(author: PublicKey, channel_id: &ChannelId, epoch: Epoch, at_ms: u64) -> UnsignedEvent {
    build_activity_rumor(author, channel_id, epoch, crate::activity::Activity::TYPING, at_ms)
}

/// A typing rumor that says more in a tag; clients that don't read it see typing.
pub fn build_activity_rumor(author: PublicKey, channel_id: &ChannelId, epoch: Epoch, activity: crate::activity::Activity, at_ms: u64) -> UnsignedEvent {
    let mut tags = stream::channel_binding_tags(channel_id, epoch);
    tags.extend(activity.to_tag());
    stream::build_rumor_ms(kind::TYPING, author, "", tags, at_ms)
}

// ── Seal / open over the stream ──────────────────────────────────────────────

/// Seal a chat rumor into its wrap: encrypted seal (mandatory on this plane),
/// then the durable 1059 wrap — or the ephemeral 21059 when `ephemeral` (the
/// typing tier). Refuses non-chat rumor kinds so a control edition can never
/// be published onto a Channel's stream by mistake. Returns the wrap plus the
/// ephemeral `p` keypair (retain it to best-effort NIP-09-scrub the wrap
/// later). Local-keys convenience; bunker accounts use [`stream::seal_content`]
/// + their remote signer + [`stream::wrap_seal`] for identical wire output.
pub fn seal_chat_rumor(
    rumor: &UnsignedEvent,
    group: &GroupKey,
    author_keys: &Keys,
    wrap_at: Timestamp,
    ephemeral: bool,
) -> Result<(Event, Keys), ChatError> {
    let k = rumor.kind.as_u16();
    if !is_chat_kind(k) {
        return Err(ChatError::UnknownKind(k));
    }
    let seal = stream::build_seal(rumor, SealForm::Encrypted, group, author_keys)?;
    let wrap_kind = if ephemeral { stream::KIND_WRAP_EPHEMERAL } else { stream::KIND_WRAP };
    // Mirror a NIP-40 expiration (Self-Destruct Timer) from the inner rumor onto
    // the outer wrap so relays drop the stored event on schedule; the inner copy
    // drives each client's local purge. Only chat messages ever carry one.
    let wrap_extra: Vec<Tag> = rumor
        .tags
        .iter()
        .filter(|t| t.as_slice().first().map(|k| k.as_str() == "expiration").unwrap_or(false))
        .cloned()
        .collect();
    Ok(stream::wrap_seal_with_tags(&seal, group, wrap_kind, wrap_at, &wrap_extra)?)
}

/// Signer-driven twin of [`seal_chat_rumor`] for bunker / NIP-55 accounts: the
/// author seal signs through a [`VectorSigner`](crate::signer::VectorSigner); the group-key wrap is unchanged.
/// `author` is the identity the signer signs as (must equal `my_public_key()`); the wrap is
/// `p`-tagged to `owner`, the key that may delete it.
pub async fn seal_chat_rumor_signed<S: crate::signer::VectorSigner + ?Sized>(
    signer: &S,
    author: nostr_sdk::prelude::PublicKey,
    rumor: &UnsignedEvent,
    group: &GroupKey,
    wrap_at: Timestamp,
    ephemeral: bool,
    owner: &nostr_sdk::prelude::PublicKey,
) -> Result<Event, ChatError> {
    let k = rumor.kind.as_u16();
    if !is_chat_kind(k) {
        return Err(ChatError::UnknownKind(k));
    }
    let wrap_kind = if ephemeral { stream::KIND_WRAP_EPHEMERAL } else { stream::KIND_WRAP };
    let wrap_extra: Vec<Tag> = rumor
        .tags
        .iter()
        .filter(|t| t.as_slice().first().map(|k| k.as_str() == "expiration").unwrap_or(false))
        .cloned()
        .collect();
    Ok(stream::seal_and_wrap_signed_for(signer, author, rumor, SealForm::Encrypted, group, wrap_kind, wrap_at, &wrap_extra, owner).await?)
}

/// A parsed reply reference — the NIP-C7 `q` tag's parent rumor id and (when
/// carried, a SHOULD upstream) its author.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplyRef {
    pub id: [u8; 32],
    pub author: Option<PublicKey>,
}

/// A fully verified, typed chat event. Every variant keeps its
/// [`OpenedStream`] — the proven author, rumor id, and ms time live there.
#[derive(Debug, Clone)]
pub enum ChatEvent {
    /// Kind 9 (message; `reply_to` = its `q` inline quote) or kind 1111
    /// (threaded reply; `reply_to` = its immediate parent, the lowercase `e`).
    /// Text lives in `opened.rumor.content`; `emoji` is the NIP-30
    /// `(shortcode, url)` pairs (attachments ride the rumor's `imeta` tags).
    /// `opened.rumor.kind` distinguishes the two when a caller needs to.
    Message {
        opened: OpenedStream,
        reply_to: Option<ReplyRef>,
        emoji: Vec<(String, String)>,
    },
    /// Kind 7 — `emoji` is the reaction content; `emoji_url` the NIP-30 image
    /// when the content is a custom `:shortcode:`.
    Reaction {
        opened: OpenedStream,
        target: [u8; 32],
        target_author: PublicKey,
        emoji: String,
        emoji_url: Option<String>,
    },
    /// Kind 5 — authorization (self, or a moderator) is the fold's job, not
    /// the envelope's.
    Delete {
        opened: OpenedStream,
        target: [u8; 32],
        target_kind: Option<u16>,
    },
    /// Kind 3302 — author-only validity is likewise judged at fold time.
    /// `emoji` is the NIP-30 pairs for the REPLACEMENT text; the fold adopts
    /// them wholesale, so an edit that drops a shortcode retires its image.
    Edit {
        opened: OpenedStream,
        target: [u8; 32],
        new_content: String,
        emoji: Vec<(String, String)>,
    },
    /// Kind 3340 — a Forum post's title, tags or lock, as `change` names them. Whether its author
    /// may make each change is judged when the post is read, against the Roster as it stands.
    PostState { opened: OpenedStream, target: [u8; 32], change: crate::community::forum::PostStateChange },
    /// Kind 1018 — a NIP-88 vote on the poll `target`. Its `response` tags are read against
    /// the poll when it folds, since only the poll declares which ids count.
    PollVote { opened: OpenedStream, target: [u8; 32] },
    /// Kind 3333 — a Mini App's info, summary, document and notify for the app message `target`.
    XdcInfo { opened: OpenedStream, target: [u8; 32], body: crate::xdc_state::InfoBody },
    /// Kind 3310 — payload opaque, read `opened.rumor` directly.
    Webxdc { opened: OpenedStream },
    /// Kind 23311 — the event's presence is the whole signal.
    Typing { opened: OpenedStream },
    /// Kind 23313 (CORD-07 §4): in a Channel's call, or out of it. A `joined` names how it's
    /// reached: on iroh, `endpoint`; any other transport leaves it None but still counts.
    VoicePresence { opened: OpenedStream, heard: super::voice::Heard },
    /// Kind 23314 (CORD-07 §7): a moderator mutes, deafens, moves or disconnects `target`;
    /// `to` is a move's destination Channel.
    VoiceDirective { opened: OpenedStream, target: PublicKey, directive: super::voice::Directive, to: Option<[u8; 32]> },
}

impl ChatEvent {
    /// Mark a post its Channel's writers' rules don't stand behind.
    pub fn mark_held(&mut self) {
        if let ChatEvent::Message { opened, .. } = self {
            opened.held = true;
        }
    }

    /// The verified envelope facts (author, ms, rumor id) behind any variant.
    pub fn opened(&self) -> &OpenedStream {
        match self {
            ChatEvent::Message { opened, .. }
            | ChatEvent::Reaction { opened, .. }
            | ChatEvent::Delete { opened, .. }
            | ChatEvent::Edit { opened, .. }
            | ChatEvent::PollVote { opened, .. }
            | ChatEvent::PostState { opened, .. }
            | ChatEvent::XdcInfo { opened, .. }
            | ChatEvent::Webxdc { opened }
            | ChatEvent::Typing { opened }
            | ChatEvent::VoicePresence { opened, .. }
            | ChatEvent::VoiceDirective { opened, .. } => opened,
        }
    }
}

/// Open and fully verify one chat wrap against the `(channel, epoch)` whose
/// key is being tried: envelope verification ([`stream::open_wrap`]), the
/// encrypted-seal gate, the strict channel/epoch binding, the kind allowlist,
/// then the typed parse. Malformed targets are errors, never panics.
pub fn open_chat_event(
    wrap: &Event,
    group: &GroupKey,
    channel_id: &ChannelId,
    epoch: Epoch,
) -> Result<ChatEvent, ChatError> {
    open_chat_event_at(wrap, &group.pk(), group.conv_key(), channel_id, epoch)
}

/// [`open_chat_event`] with a read view only: the epoch's address and conversation key.
pub fn open_chat_event_at(
    wrap: &Event,
    address: &PublicKey,
    conv_key: &nostr_sdk::prelude::nip44::v2::ConversationKey,
    channel_id: &ChannelId,
    epoch: Epoch,
) -> Result<ChatEvent, ChatError> {
    let opened = stream::open_wrap_at(wrap, address, conv_key, false)?;
    if opened.seal_form != SealForm::Encrypted {
        return Err(ChatError::NotEncryptedSealed);
    }
    stream::check_channel_binding(&opened.rumor, channel_id, epoch)?;
    check_wrap_keeps(wrap, &opened.rumor)?;
    if writer_epoch_of(&opened.rumor)?.is_some() {
        return Err(ChatError::WriterEpochMismatch);
    }
    parse_chat_rumor(opened)
}

/// Open a post at a restricted Channel's writer address (CORD-03 §1): the wrap must verify as
/// signed by writer epoch `wepoch`'s key, open under read epoch `epoch`'s conversation key, and
/// its rumor commit the Channel and both epochs.
pub fn open_writer_chat_event(
    wrap: &Event,
    writer: &PublicKey,
    wepoch: Epoch,
    conv_key: &nostr_sdk::prelude::nip44::v2::ConversationKey,
    channel_id: &ChannelId,
    epoch: Epoch,
) -> Result<ChatEvent, ChatError> {
    let opened = stream::open_wrap_at(wrap, writer, conv_key, true)?;
    if opened.seal_form != SealForm::Encrypted {
        return Err(ChatError::NotEncryptedSealed);
    }
    stream::check_channel_binding(&opened.rumor, channel_id, epoch)?;
    check_wrap_keeps(wrap, &opened.rumor)?;
    if writer_epoch_of(&opened.rumor)? != Some(wepoch) {
        return Err(ChatError::WriterEpochMismatch);
    }
    parse_chat_rumor(opened)
}

/// Relays don't store ephemeral wraps, so only live signals may ride one: anything lasting would
/// reach whoever was online and nobody else.
fn check_wrap_keeps(wrap: &Event, rumor: &UnsignedEvent) -> Result<(), ChatError> {
    let live = matches!(rumor.kind.as_u16(), kind::TYPING | kind::VOICE_PRESENCE | kind::VOICE_DIRECTIVE | kind::WEBXDC);
    if wrap.kind.as_u16() == stream::KIND_WRAP_EPHEMERAL && !live {
        return Err(ChatError::EphemeralWrap);
    }
    Ok(())
}

const TAG_WEPOCH: &str = "wepoch";

/// The writer epoch a rumor commits, if any.
pub(crate) fn writer_epoch_of(rumor: &UnsignedEvent) -> Result<Option<Epoch>, ChatError> {
    let mut found = None;
    for t in rumor.tags.iter() {
        let s = t.as_slice();
        if s.first().map(String::as_str) != Some(TAG_WEPOCH) {
            continue;
        }
        let n = s.get(1).and_then(|v| v.parse::<u64>().ok().filter(|n| n.to_string() == *v)).ok_or(ChatError::BadTag(TAG_WEPOCH))?;
        if found.replace(Epoch(n)).is_some() {
            return Err(ChatError::DuplicateTag(TAG_WEPOCH));
        }
    }
    Ok(found)
}

/// Whether a rumor commits a writer epoch.
pub fn carries_writer_epoch(rumor: &UnsignedEvent) -> bool {
    writer_epoch_of(rumor).is_ok_and(|e| e.is_some())
}

const TAG_WCERT: &str = "wcert";
const TAG_RCERT: &str = "rcert";

/// A writer's proof of place at one writer epoch: whole, or for only some writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriterCert {
    Full([u8; 64]),
    /// `rights`: the CORD-04 bits of the writes it covers.
    Scoped([u8; 64], u64),
}

/// The writer certificate a rumor carries, if a well-formed one.
pub fn writer_cert_of(rumor: &UnsignedEvent) -> Option<[u8; 64]> {
    let s = rumor.tags.iter().map(|t| t.as_slice()).find(|s| s.first().map(String::as_str) == Some(TAG_WCERT))?;
    crate::simd::hex::hex_string_to_bytes_checked(s.get(1)?)?.try_into().ok()
}

/// The scoped writer certificate a rumor carries, `["rcert", <sig hex>, <rights decimal>]`, if
/// its first one is well-formed.
pub fn scoped_cert_of(rumor: &UnsignedEvent) -> Option<([u8; 64], u64)> {
    let s = rumor.tags.iter().map(|t| t.as_slice()).find(|s| s.first().map(String::as_str) == Some(TAG_RCERT))?;
    let sig = crate::simd::hex::hex_string_to_bytes_checked(s.get(1)?)?.try_into().ok()?;
    let rights = s.get(2).and_then(|v| v.parse::<u64>().ok().filter(|n| n.to_string() == *v))?;
    Some((sig, rights))
}

/// The CORD-04 bit a write of `kind` needs at a writer address, `None` for a deletion or a post
/// state, each judged on its signer's authority wherever it lands.
pub fn writer_bit(kind: u16) -> Option<u64> {
    use crate::community::roles::Permissions;
    match kind {
        kind::REACTION | kind::POLL_VOTE | kind::XDC_INFO => Some(Permissions::ADD_REACTIONS),
        kind::VOICE_PRESENCE | kind::VOICE_DIRECTIVE => Some(Permissions::CONNECT),
        kind::COMMENT => Some(Permissions::SEND_IN_THREADS),
        kind::DELETE | kind::POST_STATE => None,
        _ => Some(Permissions::SEND_MESSAGES),
    }
}

/// Whether a scoped certificate for `rights` covers a write of `kind`: never a post.
pub fn scope_covers(rights: u64, kind: u16) -> bool {
    match writer_bit(kind) {
        None => true,
        Some(bit) => bit != crate::community::roles::Permissions::SEND_MESSAGES && rights & bit != 0,
    }
}

/// `rumor` committing writer epoch `wepoch` (CORD-03 §3), its id recomputed.
pub fn with_writer_epoch(rumor: UnsignedEvent, wepoch: Epoch) -> UnsignedEvent {
    with_writer(rumor, wepoch, None)
}

/// [`with_writer_epoch`], carrying the author's writer certificate for that epoch.
pub fn with_writer(rumor: UnsignedEvent, wepoch: Epoch, cert: Option<&[u8; 64]>) -> UnsignedEvent {
    with_writer_cert(rumor, wepoch, cert.map(|c| WriterCert::Full(*c)))
}

/// [`with_writer_epoch`], carrying `cert`, whole or scoped.
pub fn with_writer_cert(rumor: UnsignedEvent, wepoch: Epoch, cert: Option<WriterCert>) -> UnsignedEvent {
    let mut tags: Vec<Tag> = rumor.tags.iter().cloned().collect();
    tags.push(Tag::custom(TAG_WEPOCH, [wepoch.0.to_string()]));
    match cert {
        Some(WriterCert::Full(cert)) => tags.push(Tag::custom(TAG_WCERT, [crate::simd::hex::bytes_to_hex_string(&cert)])),
        Some(WriterCert::Scoped(cert, rights)) => tags.push(Tag::custom(TAG_RCERT, [crate::simd::hex::bytes_to_hex_string(&cert), rights.to_string()])),
        None => {}
    }
    let mut out = EventBuilder::new(rumor.kind, rumor.content).tags(tags).custom_created_at(rumor.created_at).finalize_unsigned_with_id(rumor.pubkey);
    out.ensure_id();
    out
}

/// Whether a rumor kind moves to a restricted Channel's writer address. Reactions and deletions
/// stay at the read address: a restricted Channel gates posting, not reacting, and a deletion is
/// judged by its signer's authority wherever it lands, as is a post state. Typing signals posting,
/// so it moves too.
/// Voice presence stays: being in a call is CONNECT, not posting. In a Locked window everything
/// moves, so the read address carries nothing anyone needs.
pub fn rides_writer_address(kind: u16, locked: bool) -> bool {
    locked || !matches!(kind, kind::REACTION | kind::POLL_VOTE | kind::XDC_INFO | kind::DELETE | kind::POST_STATE | kind::VOICE_PRESENCE | kind::VOICE_DIRECTIVE)
}

/// Open a chat wrap against every `(epoch, secret)` a client holds for one
/// Channel — the CORD-03 §3 read path, where history spanning a rekey is
/// queried across all held epoch pubkeys. Selection is by the wrap's author
/// (each epoch's derived address), NEVER trial decryption, and the binding is
/// then enforced against the epoch that actually matched — so an epoch-N rumor
/// re-sealed under epoch M's key still dies as a splice.
///
/// `secret` per entry is whatever feeds the Channel at that epoch (CORD-03 §1:
/// `community_root` for Public epochs, the channel key for Private ones).
/// Derivation costs an HKDF + keypair per entry per call — batch readers
/// should derive their [`GroupKey`]s once and match `wrap.pubkey` themselves.
pub fn open_chat_event_multi(
    wrap: &Event,
    held: &[(Epoch, [u8; 32])],
    channel_id: &ChannelId,
) -> Result<(ChatEvent, Epoch), ChatError> {
    for (epoch, secret) in held {
        let group = channel_group_key(secret, channel_id, *epoch);
        if wrap.pubkey == group.pk() {
            return open_chat_event(wrap, &group, channel_id, *epoch).map(|ev| (ev, *epoch));
        }
    }
    Err(ChatError::NoHeldEpoch)
}

// ── Parse (rumor → typed event) ──────────────────────────────────────────────

fn is_chat_kind(k: u16) -> bool {
    matches!(
        k,
        kind::MESSAGE | kind::COMMENT | kind::POLL | kind::POLL_VOTE | kind::XDC_INFO | kind::REACTION | kind::DELETE | kind::EDIT | kind::POST_STATE | kind::WEBXDC | kind::TYPING | kind::VOICE_PRESENCE | kind::VOICE_DIRECTIVE
    )
}

/// Type an ALREADY-VERIFIED rumor (one produced by [`stream::open_wrap`] and
/// binding-checked). Target ids come from UNIQUE tags — a duplicated `e`/`p`/
/// `q` is ambiguous (which target did the author sign off on?) and rejected.
fn parse_chat_rumor(opened: OpenedStream) -> Result<ChatEvent, ChatError> {
    match opened.rumor.kind.as_u16() {
        kind::MESSAGE => {
            let reply_to = match unique_tag(&opened.rumor, TAG_QUOTE)? {
                None => None,
                Some(s) => {
                    let id = decode_id32(value_of(s, TAG_QUOTE)?, TAG_QUOTE)?;
                    // NIP-C7 q tag: [q, id, relay-hint, pubkey] — the author
                    // slot is a SHOULD; absent or empty parses as unknown.
                    let author = match s.get(3).map(String::as_str).filter(|a| !a.is_empty()) {
                        Some(hex) => Some(PublicKey::from_hex(hex).map_err(|_| ChatError::BadTag(TAG_QUOTE))?),
                        None => None,
                    };
                    Some(ReplyRef { id, author })
                }
            };
            let emoji = collect_emoji(&opened.rumor);
            Ok(ChatEvent::Message { opened, reply_to, emoji })
        }
        kind::POLL => {
            let emoji = collect_emoji(&opened.rumor);
            Ok(ChatEvent::Message { opened, reply_to: None, emoji })
        }
        kind::POLL_VOTE => {
            let target = decode_id32(required_tag(&opened.rumor, TAG_TARGET)?, TAG_TARGET)?;
            Ok(ChatEvent::PollVote { opened, target })
        }
        kind::XDC_INFO => {
            let target = decode_id32(required_tag(&opened.rumor, TAG_TARGET)?, TAG_TARGET)?;
            let body: crate::xdc_state::InfoBody = serde_json::from_str(&opened.rumor.content).map_err(|_| ChatError::BadTag("content"))?;
            Ok(ChatEvent::XdcInfo { opened, target, body })
        }
        kind::COMMENT => {
            // A threaded reply (NIP-22, CORD-03 §3). Vector's timeline renders it
            // INLINE: the immediate parent (the lowercase `e`) becomes the reply
            // context, exactly like a kind-9 quote — never dropped. The uppercase
            // root tags stay on the rumor for a future thread view.
            let reply_to = match unique_tag(&opened.rumor, TAG_TARGET)? {
                None => None, // a parentless comment still renders as plain text.
                Some(s) => {
                    let id = decode_id32(value_of(s, TAG_TARGET)?, TAG_TARGET)?;
                    // NIP-22 e tag: [e, id, relay-hint, pubkey] — author optional.
                    let author = match s.get(3).map(String::as_str).filter(|a| !a.is_empty()) {
                        Some(hex) => Some(PublicKey::from_hex(hex).map_err(|_| ChatError::BadTag(TAG_TARGET))?),
                        None => None,
                    };
                    Some(ReplyRef { id, author })
                }
            };
            let emoji = collect_emoji(&opened.rumor);
            Ok(ChatEvent::Message { opened, reply_to, emoji })
        }
        kind::REACTION => {
            let target = decode_id32(required_tag(&opened.rumor, TAG_TARGET)?, TAG_TARGET)?;
            let target_author = PublicKey::from_hex(required_tag(&opened.rumor, TAG_TARGET_AUTHOR)?)
                .map_err(|_| ChatError::BadTag(TAG_TARGET_AUTHOR))?;
            let emoji = opened.rumor.content.clone();
            // NIP-30: only the tag naming this reaction's own `:shortcode:` is its image.
            let code = emoji.strip_prefix(':').and_then(|s| s.strip_suffix(':'));
            let emoji_url = code
                .and_then(|code| collect_emoji(&opened.rumor).into_iter().find(|(c, _)| c == code))
                .map(|(_, url)| url);
            Ok(ChatEvent::Reaction { opened, target, target_author, emoji, emoji_url })
        }
        kind::DELETE => {
            let target = decode_id32(required_tag(&opened.rumor, TAG_TARGET)?, TAG_TARGET)?;
            let target_kind = match unique_tag(&opened.rumor, TAG_TARGET_KIND)? {
                None => None,
                Some(s) => Some(
                    value_of(s, TAG_TARGET_KIND)?
                        .parse::<u16>()
                        .map_err(|_| ChatError::BadTag(TAG_TARGET_KIND))?,
                ),
            };
            Ok(ChatEvent::Delete { opened, target, target_kind })
        }
        kind::EDIT => {
            let target = decode_id32(required_tag(&opened.rumor, TAG_TARGET)?, TAG_TARGET)?;
            let new_content = opened.rumor.content.clone();
            let emoji = collect_emoji(&opened.rumor);
            Ok(ChatEvent::Edit { opened, target, new_content, emoji })
        }
        kind::POST_STATE => {
            let target = decode_id32(required_tag(&opened.rumor, TAG_TARGET)?, TAG_TARGET)?;
            if let Some(k) = unique_tag(&opened.rumor, TAG_TARGET_KIND)? {
                if value_of(k, TAG_TARGET_KIND)? != "9" {
                    return Err(ChatError::BadTag(TAG_TARGET_KIND));
                }
            }
            let change = crate::community::forum::PostStateChange::parse(&opened.rumor.content).ok_or(ChatError::BadTag("content"))?;
            Ok(ChatEvent::PostState { opened, target, change })
        }
        kind::WEBXDC => Ok(ChatEvent::Webxdc { opened }),
        kind::TYPING => Ok(ChatEvent::Typing { opened }),
        kind::VOICE_PRESENCE => {
            let joined = match opened.rumor.content.as_str() {
                "joined" => true,
                "left" => false,
                _ => return Err(ChatError::BadTag("content")),
            };
            let transport = unique_tag(&opened.rumor, TAG_TRANSPORT)?.map(|t| value_of(t, TAG_TRANSPORT).map(str::to_string)).transpose()?;
            let endpoint = match (joined, transport.as_deref()) {
                (true, Some(TRANSPORT_IROH)) => Some(decode_id32(required_tag(&opened.rumor, TAG_ENDPOINT)?, TAG_ENDPOINT)?),
                _ => None,
            };
            let relay = match endpoint {
                Some(_) => unique_tag(&opened.rumor, TAG_RELAY)?.map(|t| value_of(t, TAG_RELAY).map(str::to_string)).transpose()?,
                None => None,
            };
            let flag = |name: &str| opened.rumor.tags.iter().any(|t| t.as_slice().first().map(String::as_str) == Some(name));
            let (muted, deafened) = (joined && flag(TAG_MUTED), joined && flag(TAG_DEAFENED));
            let video = |what: &str| joined && opened.rumor.tags.iter().any(|t| matches!(t.as_slice(), [k, v, ..] if k == TAG_VIDEO && v == what));
            let (screen, camera) = (video(VIDEO_SCREEN), video(VIDEO_CAMERA));
            Ok(ChatEvent::VoicePresence { opened, heard: super::voice::Heard { joined, transport, endpoint, relay, muted, deafened, screen, camera } })
        }
        kind::VOICE_DIRECTIVE => {
            let target = PublicKey::from_hex(required_tag(&opened.rumor, TAG_TARGET_AUTHOR)?).map_err(|_| ChatError::BadTag(TAG_TARGET_AUTHOR))?;
            let directive = super::voice::Directive::parse(required_tag(&opened.rumor, TAG_DO)?).ok_or(ChatError::BadTag(TAG_DO))?;
            let to = match unique_tag(&opened.rumor, TAG_TO)? {
                Some(t) => Some(decode_id32(value_of(t, TAG_TO)?, TAG_TO)?),
                None => None,
            };
            if directive == super::voice::Directive::Move && to.is_none() {
                return Err(ChatError::MissingTag(TAG_TO));
            }
            Ok(ChatEvent::VoiceDirective { opened, target, directive, to })
        }
        k => Err(ChatError::UnknownKind(k)),
    }
}

// ── Tag helpers ──────────────────────────────────────────────────────────────

fn emoji_tag(shortcode: &str, url: &str) -> Tag {
    Tag::custom(TAG_EMOJI, [shortcode.to_string(), url.to_string()])
}

/// The unique tag named `name`, or None. More than one match = ambiguous,
/// rejected (any keyholder can craft a rumor; first-match is nondeterministic).
fn unique_tag<'a>(rumor: &'a UnsignedEvent, name: &'static str) -> Result<Option<&'a [String]>, ChatError> {
    let mut found: Option<&[String]> = None;
    for t in rumor.tags.iter() {
        let s = t.as_slice();
        if s.first().map(|n| n == name).unwrap_or(false) {
            if found.is_some() {
                return Err(ChatError::DuplicateTag(name));
            }
            found = Some(s);
        }
    }
    Ok(found)
}

/// The unique tag's value, requiring the tag to be present.
fn required_tag<'a>(rumor: &'a UnsignedEvent, name: &'static str) -> Result<&'a str, ChatError> {
    let s = unique_tag(rumor, name)?.ok_or(ChatError::MissingTag(name))?;
    value_of(s, name)
}

fn value_of<'a>(slice: &'a [String], name: &'static str) -> Result<&'a str, ChatError> {
    slice.get(1).map(String::as_str).ok_or(ChatError::BadTag(name))
}

fn decode_id32(hex: &str, field: &'static str) -> Result<[u8; 32], ChatError> {
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ChatError::BadTag(field));
    }
    Ok(crate::simd::hex::hex_to_bytes_32(hex))
}

/// All well-formed NIP-30 `(shortcode, url)` pairs; malformed emoji tags are
/// skipped, not fatal (worst case the raw `:shortcode:` text renders).
fn collect_emoji(rumor: &UnsignedEvent) -> Vec<(String, String)> {
    rumor
        .tags
        .iter()
        .filter_map(|t| {
            let s = t.as_slice();
            (s.len() >= 3 && s[0] == TAG_EMOJI).then(|| (s[1].clone(), s[2].clone()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: u64 = 1_686_840_217_417;
    const WRAP_AT: Timestamp = Timestamp::from_secs(1_700_000_000);

    fn chan() -> ChannelId {
        ChannelId([0xab; 32])
    }

    fn secret() -> [u8; 32] {
        [7u8; 32]
    }

    fn group() -> GroupKey {
        chat_group_key(&secret(), &chan(), Epoch(0))
    }

    fn open(wrap: &Event) -> Result<ChatEvent, ChatError> {
        open_chat_event(wrap, &group(), &chan(), Epoch(0))
    }

    #[test]
    fn a_post_carries_its_first_writer_certificate_and_a_malformed_one_is_none() {
        let author = Keys::generate();
        let rumor = build_message_rumor(author.public_key(), &chan(), Epoch(0), "hi", None, &[], vec![], AT);
        let first = with_writer(rumor.clone(), Epoch(1), Some(&[0x11; 64]));
        let both = with_writer(first.clone(), Epoch(1), Some(&[0x22; 64]));
        assert_eq!(writer_cert_of(&both), Some([0x11; 64]), "the first one");
        let mut tags: Vec<Tag> = rumor.tags.iter().cloned().collect();
        tags.push(Tag::custom(TAG_WCERT, ["zz"]));
        tags.push(Tag::custom(TAG_WCERT, [crate::simd::hex::bytes_to_hex_string(&[0x33; 64])]));
        let bad = EventBuilder::new(rumor.kind, rumor.content.clone()).tags(tags).custom_created_at(rumor.created_at).finalize_unsigned_with_id(rumor.pubkey);
        assert_eq!(writer_cert_of(&bad), None, "a malformed first one hides nothing behind it");
        assert_eq!(writer_cert_of(&rumor), None);
    }

    fn seal(rumor: &UnsignedEvent, author: &Keys) -> Event {
        seal_chat_rumor(rumor, &group(), author, WRAP_AT, false).unwrap().0
    }

    #[test]
    fn a_joined_presence_carries_what_its_author_shows_and_a_left_carries_nothing() {
        use super::super::voice::Showing;
        let author = Keys::generate();
        let ep = [0x5a; 32];
        let showing = Showing { muted: true, deafened: false, screen: true, camera: true };
        let joined = build_voice_presence_rumor(author.public_key(), &chan(), Epoch(0), Some((&ep, Some("https://relay.example/"))), showing, AT);
        let ChatEvent::VoicePresence { heard, .. } = open(&seal(&joined, &author)).unwrap() else { panic!("presence expected") };
        assert!(heard.joined && heard.muted && !heard.deafened && heard.screen && heard.camera);
        assert_eq!((heard.endpoint, heard.relay.as_deref()), (Some(ep), Some("https://relay.example/")));
        let left = build_voice_presence_rumor(author.public_key(), &chan(), Epoch(0), None, showing, AT + 1);
        let ChatEvent::VoicePresence { heard, .. } = open(&seal(&left, &author)).unwrap() else { panic!("presence expected") };
        assert!(!heard.joined && !heard.muted && !heard.screen && !heard.camera && heard.endpoint.is_none(), "a left says nothing of what it showed");
    }

    #[test]
    fn message_round_trip_carries_reply_emoji_and_extra_tags_verbatim() {
        let author = Keys::generate();
        let parent = Keys::generate();
        let parent_id = "aa".repeat(32);
        let imeta = Tag::custom(
            "imeta",
            ["url https://x/f.png".to_string(), "m image/png".to_string()],
        );
        let rumor = build_message_rumor(
            author.public_key(),
            &chan(),
            Epoch(0),
            "welcome :catJAM:",
            Some((&parent_id, &parent.public_key().to_hex())),
            &[("catJAM", "https://x/cat.gif")],
            vec![imeta.clone()],
            AT,
        );
        let wrap = seal(&rumor, &author);

        let ChatEvent::Message { opened, reply_to, emoji } = open(&wrap).unwrap() else {
            panic!("expected a Message");
        };
        assert_eq!(opened.author, author.public_key());
        assert_eq!(opened.rumor.content, "welcome :catJAM:");
        assert_eq!(opened.at_ms, AT);
        let reply = reply_to.expect("reply parses back");
        assert_eq!(reply.id, [0xaa; 32]);
        assert_eq!(reply.author, Some(parent.public_key()));
        assert_eq!(emoji, vec![("catJAM".to_string(), "https://x/cat.gif".to_string())]);
        // The imeta tag rides the signed rumor byte-verbatim.
        assert!(opened.rumor.tags.iter().any(|t| t.as_slice() == imeta.as_slice()));
    }

    #[test]
    fn self_destruct_expiration_mirrors_onto_the_wrap_and_round_trips_into_the_message() {
        // NIP-40 Self-Destruct Timer: the expiry rides the inner rumor (drives
        // every client's local purge + survives restart) AND is mirrored onto the
        // outer wrap (so relays drop the stored event). Without a timer, neither
        // layer carries a tag.
        const EXP: u64 = 1_700_000_500;
        let author = Keys::generate();
        let me = author.public_key();

        // Sender stamps the expiry as an extra tag (exactly how the send command does).
        let rumor = build_message_rumor(
            me,
            &chan(),
            Epoch(0),
            "poof",
            None,
            &[],
            vec![Tag::expiration(Timestamp::from_secs(EXP))],
            AT,
        );
        assert_eq!(message_expiration(&rumor), Some(EXP), "inner rumor carries the expiry");

        let wrap = seal(&rumor, &author);
        // Relay-drop half: the outer wrap mirrors the expiration tag.
        let mirrored = wrap.tags.iter().any(|t| {
            let s = t.as_slice();
            s.len() >= 2 && s[0] == "expiration" && s[1] == EXP.to_string()
        });
        assert!(mirrored, "the outer wrap mirrors the NIP-40 expiration for relays");

        // Local-purge half: the receiver's opened Message carries the expiry.
        let ChatEvent::Message { opened, reply_to, emoji } = open(&wrap).unwrap() else {
            panic!("expected a Message");
        };
        let msg = crate::community::v2::inbound::chat_message_to_message(&opened, &reply_to, &emoji, &me);
        assert_eq!(msg.expiration, Some(EXP), "the receiver's Message carries the expiry");

        // Control: no timer → clean rumor, clean wrap, no Message expiry.
        let plain = build_message_rumor(me, &chan(), Epoch(0), "forever", None, &[], vec![], AT);
        assert_eq!(message_expiration(&plain), None);
        let plain_wrap = seal(&plain, &author);
        assert!(!plain_wrap
            .tags
            .iter()
            .any(|t| t.as_slice().first().map(|k| k.as_str() == "expiration").unwrap_or(false)));
        let ChatEvent::Message { opened, reply_to, emoji } = open(&plain_wrap).unwrap() else {
            panic!("expected a Message");
        };
        let plain_msg = crate::community::v2::inbound::chat_message_to_message(&opened, &reply_to, &emoji, &me);
        assert_eq!(plain_msg.expiration, None);
    }

    #[test]
    fn a_received_message_carries_its_role_mentions() {
        let (author, me) = (Keys::generate(), Keys::generate().public_key());
        let role = "ab".repeat(32);
        let tags = crate::community::mentions::to_tags(std::slice::from_ref(&role)).collect();
        let rumor = build_message_rumor(author.public_key(), &chan(), Epoch(0), "@Raid Team go", None, &[], tags, AT);
        let ChatEvent::Message { opened, reply_to, emoji } = open(&seal(&rumor, &author)).unwrap() else {
            panic!("expected a Message");
        };
        let msg = crate::community::v2::inbound::chat_message_to_message(&opened, &reply_to, &emoji, &me);
        assert_eq!(msg.role_mentions, vec![role]);
    }

    #[test]
    fn here_is_marked_only_on_a_message_that_arrives_as_it_is_sent() {
        let (author, me) = (Keys::generate(), Keys::generate().public_key());
        let marked = |at: u64, me: &PublicKey| {
            let rumor = build_message_rumor(author.public_key(), &chan(), Epoch(0), "@here lobby's up", None, &[], vec![], at);
            let ChatEvent::Message { opened, reply_to, emoji } = open(&seal(&rumor, &author)).unwrap() else {
                panic!("expected a Message");
            };
            crate::community::v2::inbound::chat_message_to_message(&opened, &reply_to, &emoji, me).here
        };
        let now = crate::clock::now_ms();
        assert!(marked(now, &me));
        assert!(!marked(now - 2 * crate::community::HERE_WINDOW_MS, &me), "read later");
        assert!(!marked(now, &author.public_key()), "my own message calls on nobody here");
    }

    #[test]
    fn message_without_q_has_no_reply() {
        let author = Keys::generate();
        let rumor = build_message_rumor(author.public_key(), &chan(), Epoch(0), "hi", None, &[], vec![], AT);
        let ChatEvent::Message { reply_to, emoji, .. } = open(&seal(&rumor, &author)).unwrap() else {
            panic!("expected a Message");
        };
        assert_eq!(reply_to, None);
        assert!(emoji.is_empty());
    }

    #[test]
    fn a_threaded_reply_round_trips_as_a_message_with_its_parent_as_reply_context() {
        // CORD-03 §3 kind-1111: Vector renders a thread reply inline — the
        // immediate parent (lowercase e) is the reply context, never dropped.
        let author = Keys::generate();
        let root_author = Keys::generate();
        let root_id = "cd".repeat(32);
        let rumor = build_comment_rumor(
            author.public_key(),
            &chan(),
            Epoch(0),
            "replying in the thread!",
            &root_id,
            kind::MESSAGE,
            &root_author.public_key().to_hex(),
            None, // the parent IS the root
            &[],
            vec![],
            AT,
        );
        // The wire shape matches the spec example: K/E/P root + k/e/p parent.
        assert!(rumor.tags.iter().any(|t| t.as_slice() == ["K", "9"]));
        assert!(rumor.tags.iter().any(|t| t.as_slice()[0] == "E" && t.as_slice()[1] == root_id));
        assert!(rumor.tags.iter().any(|t| t.as_slice() == ["k", "9"]));

        let ChatEvent::Message { opened, reply_to, .. } = open(&seal(&rumor, &author)).unwrap() else {
            panic!("a threaded reply parses as a Message");
        };
        assert_eq!(opened.rumor.kind.as_u16(), kind::COMMENT, "the wire kind is preserved on the rumor");
        let reply = reply_to.expect("the immediate parent is the reply context");
        assert_eq!(reply.id, [0xcd; 32]);
        assert_eq!(reply.author, Some(root_author.public_key()));
    }

    #[test]
    fn an_armada_shaped_threaded_reply_parses_verbatim() {
        // The EXACT tag shape from the spec example (examples.md §2.2) built by
        // hand — proving we parse the cross-client wire form, not just our own
        // builder's output.
        let author = Keys::generate();
        let root_author = Keys::generate();
        let parent_author = Keys::generate();
        let root_id = "ef".repeat(32);
        let parent_id = "12".repeat(32);
        let tags = vec![
            Tag::custom("channel", [crate::simd::hex::bytes_to_hex_32(&chan().0)]),
            Tag::custom("epoch", ["0".to_string()]),
            Tag::custom("K", ["9".to_string()]),
            Tag::custom(
                "E",
                [root_id.clone(), String::new(), root_author.public_key().to_hex()],
            ),
            Tag::custom("P", [root_author.public_key().to_hex()]),
            Tag::custom("k", ["1111".to_string()]),
            Tag::custom("e", [parent_id.clone(), String::new(), parent_author.public_key().to_hex()]),
            Tag::custom("p", [parent_author.public_key().to_hex()]),
        ];
        let rumor = stream::build_rumor_ms(kind::COMMENT, author.public_key(), "nested reply", tags, AT);
        let ChatEvent::Message { reply_to, .. } = open(&seal(&rumor, &author)).unwrap() else {
            panic!("expected a Message");
        };
        // A NESTED reply: the immediate parent (lowercase e), not the root, is
        // the inline context.
        let reply = reply_to.expect("parent parses");
        assert_eq!(reply.id, [0x12; 32]);
        assert_eq!(reply.author, Some(parent_author.public_key()));
    }

    #[test]
    fn a_nested_comment_inherits_its_root_tags_verbatim() {
        let author = Keys::generate();
        let root_id = "ab".repeat(32);
        let root_author_hex = Keys::generate().public_key().to_hex();
        let parent_id = "cd".repeat(32);
        let parent_author_hex = Keys::generate().public_key().to_hex();
        let rumor = build_comment_rumor(
            author.public_key(),
            &chan(),
            Epoch(0),
            "deep",
            &parent_id,
            kind::COMMENT, // the parent is itself a reply
            &parent_author_hex,
            Some((&root_id, kind::MESSAGE, &root_author_hex)),
            &[],
            vec![],
            AT,
        );
        // Root pinned to the ORIGINAL root (stable at any depth), parent to the
        // immediate reply.
        assert!(rumor.tags.iter().any(|t| t.as_slice()[0] == "E" && t.as_slice()[1] == root_id));
        assert!(rumor.tags.iter().any(|t| t.as_slice() == ["K", "9"]));
        assert!(rumor.tags.iter().any(|t| t.as_slice() == ["k", "1111"]));
        assert!(rumor.tags.iter().any(|t| t.as_slice()[0] == "e" && t.as_slice()[1] == parent_id));
    }

    #[test]
    fn a_comment_with_duplicate_parent_tags_is_rejected() {
        // Two lowercase `e` tags = ambiguous parent (which did the author sign
        // off on?) — same discipline as every target-bearing tag.
        let author = Keys::generate();
        let mut tags = stream::channel_binding_tags(&chan(), Epoch(0));
        for id in ["ab", "ff"] {
            tags.push(Tag::custom("e", [
                id.repeat(32),
                String::new(),
                Keys::generate().public_key().to_hex(),
            ]));
        }
        let rumor = stream::build_rumor_ms(kind::COMMENT, author.public_key(), "ambiguous", tags, AT);
        let got = open(&seal(&rumor, &author));
        assert!(matches!(&got, Err(ChatError::DuplicateTag("e"))), "got: {got:?}");
    }

    #[test]
    fn a_reaction_to_a_threaded_reply_carries_k_1111() {
        let author = Keys::generate();
        let rumor = build_reaction_rumor(
            author.public_key(),
            &chan(),
            Epoch(0),
            &"bc".repeat(32),
            &Keys::generate().public_key().to_hex(),
            kind::COMMENT,
            "🔥",
            None,
            AT,
        );
        assert!(rumor.tags.iter().any(|t| t.as_slice() == ["k", "1111"]), "the k tag names the target's kind");
        assert!(matches!(open(&seal(&rumor, &author)).unwrap(), ChatEvent::Reaction { .. }));
    }

    #[test]
    fn reaction_round_trip_and_nip25_shape() {
        let author = Keys::generate();
        let target_author = Keys::generate();
        let target_id = "bc".repeat(32);
        let rumor = build_reaction_rumor(
            author.public_key(),
            &chan(),
            Epoch(0),
            &target_id,
            &target_author.public_key().to_hex(),
            kind::MESSAGE,
            "🔥",
            None,
            AT,
        );
        // NIP-25 shape: the k tag names the reacted-to kind.
        assert!(rumor.tags.iter().any(|t| t.as_slice() == ["k", "9"]));

        let ChatEvent::Reaction { opened, target, target_author: ta, emoji, emoji_url } =
            open(&seal(&rumor, &author)).unwrap()
        else {
            panic!("expected a Reaction");
        };
        assert_eq!(opened.author, author.public_key());
        assert_eq!(target, [0xbc; 32]);
        assert_eq!(ta, target_author.public_key());
        assert_eq!(emoji, "🔥");
        assert_eq!(emoji_url, None);
        assert_eq!(opened.at_ms, AT);
    }

    #[test]
    fn reaction_custom_emoji_carries_the_nip30_url() {
        let author = Keys::generate();
        let rumor = build_reaction_rumor(
            author.public_key(),
            &chan(),
            Epoch(0),
            &"bc".repeat(32),
            &Keys::generate().public_key().to_hex(),
            kind::MESSAGE,
            ":catJAM:",
            Some(("catJAM", "https://x/cat.gif")),
            AT,
        );
        let ChatEvent::Reaction { emoji, emoji_url, .. } = open(&seal(&rumor, &author)).unwrap() else {
            panic!("expected a Reaction");
        };
        assert_eq!(emoji, ":catJAM:");
        assert_eq!(emoji_url, Some("https://x/cat.gif".to_string()));
    }

    #[test]
    fn a_reaction_takes_only_the_emoji_tag_naming_its_own_shortcode() {
        let author = Keys::generate();
        let rumor = build_reaction_rumor(
            author.public_key(),
            &chan(),
            Epoch(0),
            &"bc".repeat(32),
            &Keys::generate().public_key().to_hex(),
            kind::MESSAGE,
            ":catJAM:",
            Some(("dogJAM", "https://x/dog.gif")),
            AT,
        );
        let ChatEvent::Reaction { emoji_url, .. } = open(&seal(&rumor, &author)).unwrap() else {
            panic!("expected a Reaction");
        };
        assert_eq!(emoji_url, None);
    }

    #[test]
    fn delete_round_trip_and_optional_target_kind() {
        let author = Keys::generate();
        let rumor = build_delete_rumor(author.public_key(), &chan(), Epoch(0), &"cd".repeat(32), kind::MESSAGE, AT, None);
        let ChatEvent::Delete { target, target_kind, .. } = open(&seal(&rumor, &author)).unwrap() else {
            panic!("expected a Delete");
        };
        assert_eq!(target, [0xcd; 32]);
        assert_eq!(target_kind, Some(kind::MESSAGE));

        // A k-less delete (the tag is optional in NIP-09) parses with None.
        let mut tags = stream::channel_binding_tags(&chan(), Epoch(0));
        tags.push(Tag::custom("e", ["cd".repeat(32)]));
        let bare = stream::build_rumor_ms(kind::DELETE, author.public_key(), "", tags, AT);
        let ChatEvent::Delete { target_kind, .. } = open(&seal(&bare, &author)).unwrap() else {
            panic!("expected a Delete");
        };
        assert_eq!(target_kind, None);
    }

    #[test]
    fn edit_round_trip_replaces_content() {
        let author = Keys::generate();
        let rumor = build_edit_rumor(author.public_key(), &chan(), Epoch(0), &"de".repeat(32), "fixed the typo", &[], None, AT);
        let ChatEvent::Edit { opened, target, new_content, .. } = open(&seal(&rumor, &author)).unwrap() else {
            panic!("expected an Edit");
        };
        assert_eq!(opened.author, author.public_key());
        assert_eq!(target, [0xde; 32]);
        assert_eq!(new_content, "fixed the typo");
    }

    #[test]
    fn webxdc_round_trip_is_opaque() {
        let author = Keys::generate();
        let app_tag = Tag::custom("xdc", ["state-update".to_string()]);
        let rumor = build_webxdc_rumor(
            author.public_key(),
            &chan(),
            Epoch(0),
            "{\"move\":\"e4\"}",
            vec![app_tag.clone()],
            AT,
        );
        let ChatEvent::Webxdc { opened } = open(&seal(&rumor, &author)).unwrap() else {
            panic!("expected a Webxdc");
        };
        assert_eq!(opened.rumor.content, "{\"move\":\"e4\"}");
        assert!(opened.rumor.tags.iter().any(|t| t.as_slice() == app_tag.as_slice()));
    }

    #[test]
    fn typing_rides_ephemeral_and_wrap_tier_is_not_content_authority() {
        let author = Keys::generate();
        let typing = build_typing_rumor(author.public_key(), &chan(), Epoch(0), AT);
        let (wrap, _) = seal_chat_rumor(&typing, &group(), &author, WRAP_AT, true).unwrap();
        assert_eq!(wrap.kind.as_u16(), stream::KIND_WRAP_EPHEMERAL);
        let ChatEvent::Typing { opened } = open(&wrap).unwrap() else {
            panic!("expected a Typing");
        };
        assert_eq!(opened.author, author.public_key());
        assert_eq!(opened.rumor.content, "");

        // A kind-9 on a 21059 wrap is refused: no relay would keep it for anyone offline.
        let msg = build_message_rumor(author.public_key(), &chan(), Epoch(0), "live", None, &[], vec![], AT);
        let (wrap, _) = seal_chat_rumor(&msg, &group(), &author, WRAP_AT, true).unwrap();
        assert!(matches!(open(&wrap), Err(ChatError::EphemeralWrap)));
    }

    #[test]
    fn wrong_channel_and_wrong_epoch_are_rejected() {
        let author = Keys::generate();
        let rumor = build_message_rumor(author.public_key(), &chan(), Epoch(0), "x", None, &[], vec![], AT);
        let wrap = seal(&rumor, &author);
        // Same key, wrong claimed coordinate: the strict-equal binding gates it.
        assert!(matches!(
            open_chat_event(&wrap, &group(), &ChannelId([0xcd; 32]), Epoch(0)),
            Err(ChatError::Stream(StreamError::ChannelMismatch))
        ));
        // A rumor bound to epoch 1 sealed under epoch 0's key (replay shape).
        let stale = build_message_rumor(author.public_key(), &chan(), Epoch(1), "x", None, &[], vec![], AT);
        let wrap = seal(&stale, &author);
        assert!(matches!(open(&wrap), Err(ChatError::Stream(StreamError::EpochMismatch))));
    }

    #[test]
    fn reaction_bound_to_channel_a_under_channel_b_key_is_rejected() {
        // Cross-channel splice: a keyholder of both channels re-seals a rumor
        // bound to A under B's key — the binding must be judged against the
        // key that decrypted, never the rumor's own claim.
        let author = Keys::generate();
        let chan_a = ChannelId([0xaa; 32]);
        let chan_b = ChannelId([0xbb; 32]);
        let group_b = chat_group_key(&secret(), &chan_b, Epoch(0));
        let rumor = build_reaction_rumor(
            author.public_key(),
            &chan_a,
            Epoch(0),
            &"bc".repeat(32),
            &Keys::generate().public_key().to_hex(),
            kind::MESSAGE,
            "🔥",
            None,
            AT,
        );
        let (wrap, _) = seal_chat_rumor(&rumor, &group_b, &author, WRAP_AT, false).unwrap();
        assert!(matches!(
            open_chat_event(&wrap, &group_b, &chan_b, Epoch(0)),
            Err(ChatError::Stream(StreamError::ChannelMismatch))
        ));
    }

    #[test]
    fn multi_epoch_opens_each_wrap_under_its_own_epoch() {
        let author = Keys::generate();
        let key0 = [1u8; 32];
        let key1 = [2u8; 32];
        let held = [(Epoch(0), key0), (Epoch(1), key1)];

        let m0 = build_message_rumor(author.public_key(), &chan(), Epoch(0), "before the rekey", None, &[], vec![], AT);
        let g0 = chat_group_key(&key0, &chan(), Epoch(0));
        let (w0, _) = seal_chat_rumor(&m0, &g0, &author, WRAP_AT, false).unwrap();

        let m1 = build_message_rumor(author.public_key(), &chan(), Epoch(1), "after the rekey", None, &[], vec![], AT + 1);
        let g1 = chat_group_key(&key1, &chan(), Epoch(1));
        let (w1, _) = seal_chat_rumor(&m1, &g1, &author, WRAP_AT, false).unwrap();

        let (ev0, e0) = open_chat_event_multi(&w0, &held, &chan()).unwrap();
        assert_eq!(e0, Epoch(0));
        assert_eq!(ev0.opened().rumor.content, "before the rekey");
        let (ev1, e1) = open_chat_event_multi(&w1, &held, &chan()).unwrap();
        assert_eq!(e1, Epoch(1));
        assert_eq!(ev1.opened().rumor.content, "after the rekey");
    }

    #[test]
    fn multi_epoch_unheld_wrap_is_not_ours() {
        let author = Keys::generate();
        let held = [(Epoch(0), [1u8; 32]), (Epoch(1), [2u8; 32])];
        let m2 = build_message_rumor(author.public_key(), &chan(), Epoch(2), "future", None, &[], vec![], AT);
        let g2 = chat_group_key(&[3u8; 32], &chan(), Epoch(2));
        let (w2, _) = seal_chat_rumor(&m2, &g2, &author, WRAP_AT, false).unwrap();
        assert!(matches!(open_chat_event_multi(&w2, &held, &chan()), Err(ChatError::NoHeldEpoch)));
    }

    #[test]
    fn multi_epoch_cross_epoch_splice_is_rejected() {
        // A rumor bound to epoch 0 re-sealed under epoch 1's key: selection by
        // wrap author picks epoch 1, and the binding must then fail — held-key
        // selection can never launder a stale-epoch rumor.
        let author = Keys::generate();
        let key0 = [1u8; 32];
        let key1 = [2u8; 32];
        let held = [(Epoch(0), key0), (Epoch(1), key1)];
        let stale = build_message_rumor(author.public_key(), &chan(), Epoch(0), "replay", None, &[], vec![], AT);
        let g1 = chat_group_key(&key1, &chan(), Epoch(1));
        let (wrap, _) = seal_chat_rumor(&stale, &g1, &author, WRAP_AT, false).unwrap();
        assert!(matches!(
            open_chat_event_multi(&wrap, &held, &chan()),
            Err(ChatError::Stream(StreamError::EpochMismatch))
        ));
    }

    #[test]
    fn duplicate_e_tag_on_a_reaction_is_rejected() {
        let author = Keys::generate();
        let mut tags = stream::channel_binding_tags(&chan(), Epoch(0));
        tags.push(Tag::custom("e", ["aa".repeat(32)]));
        tags.push(Tag::custom("e", ["bb".repeat(32)]));
        tags.push(Tag::custom("p", [Keys::generate().public_key().to_hex()]));
        let rumor = stream::build_rumor_ms(kind::REACTION, author.public_key(), "+", tags, AT);
        assert!(matches!(
            open(&seal(&rumor, &author)),
            Err(ChatError::DuplicateTag(TAG_TARGET))
        ));
    }

    #[test]
    fn unknown_rumor_kind_is_rejected_on_both_sides() {
        let author = Keys::generate();
        // 3300 is a RETIRED number — burned forever, never a v2 chat kind.
        let tags = stream::channel_binding_tags(&chan(), Epoch(0));
        let rumor = stream::build_rumor_ms(3300, author.public_key(), "v1 ghost", tags, AT);
        assert!(matches!(
            seal_chat_rumor(&rumor, &group(), &author, WRAP_AT, false),
            Err(ChatError::UnknownKind(3300))
        ));
        // And a wrap hand-built around it (bypassing the send gate) dies on open.
        let seal = stream::build_seal(&rumor, SealForm::Encrypted, &group(), &author).unwrap();
        let (wrap, _) = stream::wrap_seal(&seal, &group(), stream::KIND_WRAP, WRAP_AT).unwrap();
        assert!(matches!(open(&wrap), Err(ChatError::UnknownKind(3300))));
    }

    #[test]
    fn plaintext_sealed_chat_event_is_rejected() {
        let author = Keys::generate();
        let rumor = build_message_rumor(author.public_key(), &chan(), Epoch(0), "leaky", None, &[], vec![], AT);
        let seal = stream::build_seal(&rumor, SealForm::Plaintext, &group(), &author).unwrap();
        let (wrap, _) = stream::wrap_seal(&seal, &group(), stream::KIND_WRAP, WRAP_AT).unwrap();
        assert!(matches!(open(&wrap), Err(ChatError::NotEncryptedSealed)));
    }

    #[test]
    fn malformed_targets_are_errors_not_panics() {
        let author = Keys::generate();
        // Reaction: 64 chars but not hex.
        let rumor = build_reaction_rumor(
            author.public_key(),
            &chan(),
            Epoch(0),
            &"zz".repeat(32),
            &Keys::generate().public_key().to_hex(),
            kind::MESSAGE,
            "+",
            None,
            AT,
        );
        assert!(matches!(open(&seal(&rumor, &author)), Err(ChatError::BadTag(TAG_TARGET))));
        // Message: truncated q id.
        let rumor = build_message_rumor(
            author.public_key(),
            &chan(),
            Epoch(0),
            "x",
            Some(("abcd", &Keys::generate().public_key().to_hex())),
            &[],
            vec![],
            AT,
        );
        assert!(matches!(open(&seal(&rumor, &author)), Err(ChatError::BadTag(TAG_QUOTE))));
        // Delete: a k tag that isn't an integer kind.
        let mut tags = stream::channel_binding_tags(&chan(), Epoch(0));
        tags.push(Tag::custom("e", ["cd".repeat(32)]));
        tags.push(Tag::custom(
            "k",
            ["nine".to_string()],
        ));
        let rumor = stream::build_rumor_ms(kind::DELETE, author.public_key(), "", tags, AT);
        assert!(matches!(open(&seal(&rumor, &author)), Err(ChatError::BadTag(TAG_TARGET_KIND))));
        // Reaction missing its p target author entirely.
        let mut tags = stream::channel_binding_tags(&chan(), Epoch(0));
        tags.push(Tag::custom("e", ["cd".repeat(32)]));
        let rumor = stream::build_rumor_ms(kind::REACTION, author.public_key(), "+", tags, AT);
        assert!(matches!(
            open(&seal(&rumor, &author)),
            Err(ChatError::MissingTag(TAG_TARGET_AUTHOR))
        ));
    }

    #[test]
    fn a_post_state_parses_its_target_and_change() {
        let author = Keys::generate();
        let post = "ab".repeat(32);
        let change = crate::community::forum::PostStateChange { title: Some("Renamed".into()), tags: None, locked: Some(true) };
        let rumor = build_post_state_rumor(author.public_key(), &chan(), Epoch(0), &post, &change, Some(9_999_999_999), AT);
        let ChatEvent::PostState { target, change: got, .. } = open(&seal(&rumor, &author)).unwrap() else {
            panic!("expected a post state");
        };
        assert_eq!((crate::simd::hex::bytes_to_hex_32(&target), got), (post.clone(), change));
        assert_eq!(message_expiration(&rumor), Some(9_999_999_999));
        let mut tags = stream::channel_binding_tags(&chan(), Epoch(0));
        tags.extend([Tag::custom("e", [post.clone()]), Tag::custom("k", ["1111"])]);
        let wrong = stream::build_rumor_ms(kind::POST_STATE, author.public_key(), r#"{"locked":true}"#, tags, AT);
        assert!(matches!(open(&seal(&wrong, &author)), Err(ChatError::BadTag(TAG_TARGET_KIND))), "a state targets a post");
        let mut tags = stream::channel_binding_tags(&chan(), Epoch(0));
        tags.push(Tag::custom("e", [post]));
        let empty = stream::build_rumor_ms(kind::POST_STATE, author.public_key(), "{}", tags, AT);
        assert!(matches!(open(&seal(&empty, &author)), Err(ChatError::BadTag("content"))));
    }

    #[test]
    fn a_comment_takes_send_in_threads_and_a_post_state_rides_like_a_deletion() {
        use crate::community::roles::Permissions;
        assert_eq!(writer_bit(kind::COMMENT), Some(Permissions::SEND_IN_THREADS));
        assert!(scope_covers(Permissions::SEND_IN_THREADS, kind::COMMENT));
        assert!(!scope_covers(Permissions::SEND_IN_THREADS, kind::MESSAGE), "never a post");
        assert!(!scope_covers(Permissions::ADD_REACTIONS, kind::COMMENT));
        assert_eq!(writer_bit(kind::POST_STATE), None);
        assert!(!rides_writer_address(kind::POST_STATE, false) && rides_writer_address(kind::POST_STATE, true));
        assert!(rides_writer_address(kind::COMMENT, false), "a writer's comment rides its address, as Armada reads it");
    }

    #[test]
    fn a_vote_rides_like_a_reaction_but_a_poll_like_a_post() {
        use crate::community::roles::Permissions;
        assert_eq!(writer_bit(kind::POLL_VOTE), Some(Permissions::ADD_REACTIONS));
        assert_eq!(writer_bit(kind::POLL), Some(Permissions::SEND_MESSAGES));
        assert!(!rides_writer_address(kind::POLL_VOTE, false), "a restricted Channel's members still vote");
        assert!(rides_writer_address(kind::POLL_VOTE, true), "a locked one takes votes only from writers");
        assert!(rides_writer_address(kind::POLL, false));
    }
}

//! CORD-05 Invites — how members are handed the keys that make them members.
//!
//! Two delivery lanes share one payload, the [`CommunityInvite`] **bundle**:
//!   - **Public link** — the bundle rides relays as an addressable event
//!     ([`kind::INVITE_BUNDLE`], empty `d`) authored by a throwaway per-link
//!     keypair, encrypted under a key nobody on the network holds (derived off
//!     the link's 16-byte unlock token). The link is `(naddr, #fragment)`: the
//!     naddr is a bare public locator, the fragment carries the token + bootstrap
//!     relays and never reaches a server. Only the *creator* (holder of the
//!     link_signer secret, synced in their [`InviteList`]) can refresh or
//!     tombstone the coordinate, so a link-holder can join but never squat or
//!     kill the link (§2).
//!   - **Direct invite** — when the invitee is a known npub the machinery drops
//!     away: the bundle giftwraps straight to them as a STANDARD NIP-59 wrap
//!     ([`build_direct_invite`], §6), not the reversed stream wrap of CORD-01.
//!
//! The inviter's identity is irrelevant to trust: the `community_id`
//! self-certifies the owner (CORD-02 A.4), so no bundle can smuggle a false
//! owner or a fake key for a real Community. Every bundle passes [`CommunityInvite::validate`]
//! before it is trusted, whichever lane carried it.

use crate::event_ext::FinalizeUnsignedWithId;
use crate::event_ext::FinalizeOnClock;
#[cfg(test)]
use nostr_sdk::prelude::FinalizeEvent;
use nostr_sdk::prelude::nip44::{
    self,
    v2::ConversationKey,
};
use nostr_sdk::prelude::{
    Event, EventBuilder, FromBech32, Keys, Kind, PublicKey, Tag, Timestamp, ToBech32,
};
use serde::{Deserialize, Serialize};

use super::super::{cap_relays, CommunityId};
use super::control::ImageRef;
use super::derive::{verify_community_id, TOKEN_LEN};
use super::{kind, vsk};

/// Hostile-bundle bound: a bundle is attacker-crafted input reached by following
/// a link, so reject one carrying more Channels than a Community could sanely
/// hold before allocating on its claims (CORD-05 §1).
pub const MAX_BUNDLE_CHANNELS: usize = 256;

/// Sanity ceiling on a bundle's `root_epoch` / channel epochs. Not a commitment
/// (epochs aren't owner-signed), just a bound so attacker-set values can't push a
/// later `epoch + 1` toward overflow. `2^40` is astronomically above any real
/// rotation count.
pub const MAX_BUNDLE_EPOCH: u64 = 1 << 40;

/// A link's `label` caps at a name's 64 bytes (CORD-05 §1): a joiner echoes it into
/// their Join, so an unbounded one would make that Join unpublishable.
pub const MAX_LABEL_BYTES: usize = 64;

/// A sealed rumor's envelope around its content: id, pubkey, a 10-digit `created_at`,
/// the kind and empty tags.
const DIRECT_RUMOR_ENVELOPE: usize = 256;

/// The event a bundle rides, which sets its room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleLane {
    /// One NIP-44 layer: the link's kind 33301.
    Link,
    /// A sealed rumor: the Direct Invite's kind 3313.
    Direct,
}

/// A label as a writer may mint it: trimmed, cut to the cap on a char boundary, absent if empty.
pub fn clamp_label(label: Option<String>) -> Option<String> {
    let label = label?;
    let label = label.trim();
    let mut end = label.len().min(MAX_LABEL_BYTES);
    while !label.is_char_boundary(end) {
        end -= 1;
    }
    let label = label[..end].trim_end();
    (!label.is_empty()).then(|| label.to_string())
}

/// The fragment format byte, which also selects the relay-dictionary generation
/// (CORD-05 §3). Bumping it re-labels the dictionary universe.
pub const FRAGMENT_VERSION: u8 = 4;

/// The fragment carries at most this many bootstrap relays — it only needs to
/// *find* the bundle, which then carries the authoritative set (CORD-05 §3).
pub const MAX_BOOTSTRAP_RELAYS: usize = 3;

/// `flags` bit 0: the stock set is in use, so zero relay bytes follow.
const FLAG_STOCK_SET: u8 = 0x01;

/// The stock relay dictionary, generation 4 — four primaries every client knows,
/// referenced by a single byte (id = index + 1). Both Vector and Soapbox ship it
/// identically, so an invite minted by either opens in the other. Append-only:
/// growing it is a new generation, editing an entry re-labels existing links.
const RELAY_DICT: [&str; 4] = [
    "wss://jskitty.com/nostr",       // id 1 (Vector)
    "wss://asia.vectorapp.io/nostr", // id 2 (Vector)
    "wss://relay.ditto.pub",         // id 3 (Soapbox)
    "wss://relay.dreamith.to",       // id 4 (Soapbox)
];

// ── Errors ───────────────────────────────────────────────────────────────────

/// Errors from the invite layer.
#[derive(Debug)]
pub enum InviteError {
    Json(String),
    /// A hex field wasn't 32 valid bytes.
    BadHex(&'static str),
    /// More Channels than [`MAX_BUNDLE_CHANNELS`].
    TooManyChannels(usize),
    /// `(owner, owner_salt)` fail to reproduce `community_id` (CORD-02 A.4).
    OwnerMismatch,
    /// A malformed invite fragment (base64, truncation, trailing bytes, caps).
    BadFragment(&'static str),
    /// A fragment version this client won't decode (legacy or future).
    BadVersion(u8),
    /// A link/naddr that isn't a recognizable invite coordinate.
    BadLink(&'static str),
    /// A bundle event failed a wire gate: wrong kind, wrong author, bad
    /// signature, or an unknown/missing `vsk` marker.
    BadEvent(&'static str),
    /// NIP-44 / NIP-19 / signing failure.
    Crypto(String),
}

impl std::fmt::Display for InviteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InviteError::Json(e) => write!(f, "json: {e}"),
            InviteError::BadHex(field) => write!(f, "field {field} is not 32-byte hex"),
            InviteError::TooManyChannels(n) => write!(f, "bundle carries {n} channels (cap {MAX_BUNDLE_CHANNELS})"),
            InviteError::OwnerMismatch => write!(f, "bundle owner does not reproduce its community_id"),
            InviteError::BadFragment(why) => write!(f, "bad invite fragment: {why}"),
            InviteError::BadVersion(v) => write!(f, "unsupported invite fragment version {v}"),
            InviteError::BadLink(why) => write!(f, "bad invite link: {why}"),
            InviteError::BadEvent(why) => write!(f, "bad invite bundle event: {why}"),
            InviteError::Crypto(e) => write!(f, "crypto: {e}"),
        }
    }
}

impl std::error::Error for InviteError {}

// ── 1. The Bundle ─────────────────────────────────────────────────────────────

/// One granted Channel inside a bundle (CORD-05 §1). Public Channels derive from
/// the `community_root`; a private Channel's independent `key` travels here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChannelGrant {
    /// Channel id (32-byte hex).
    pub id: String,
    /// Channel key (32-byte hex).
    pub key: String,
    pub epoch: u64,
    pub name: String,
}

/// The `CommunityInvite` bundle (CORD-05 §1). Field names are wire-frozen and
/// shared with Soapbox/Armada; a rename is a silent cross-client join failure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunityInvite {
    /// `sha256("concord/community" || owner || owner_salt)` — self-certifies the owner.
    pub community_id: String,
    /// Owner x-only pubkey (32-byte hex).
    pub owner: String,
    /// Owner salt (32-byte hex).
    pub owner_salt: String,
    /// The base access key (32-byte hex) at `root_epoch`.
    pub community_root: String,
    pub root_epoch: u64,
    /// The Control Plane's signer pubkey at `root_epoch` (CORD-02 §5):
    /// subscribe, verify, read — never write. Absent = a legacy, pre-split
    /// Community (fold Control at the legacy address instead, CORD-06 §3).
    /// Taken on trust — it derives from a secret the joiner never holds, so
    /// nothing in the bundle can prove it; a wrong one is eclipse-class
    /// self-harm by the inviter, never forged authority (CORD-05 §1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub control_pk: Option<String>,
    /// ABSENT, not empty, when the bundle vends no channel keys — armada omits it
    /// (and re-fills it defensively on read). A required Vec here rejects the whole
    /// bundle, which is a JOIN failure, not just a stale read.
    #[serde(default)]
    pub channels: Vec<ChannelGrant>,
    #[serde(default)]
    pub relays: Vec<String>,
    /// Preview name so a parked invite renders; the Control fold is the authority.
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<ImageRef>,
    /// Optional, unix **ms**: past it the preview still renders, joining refuses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    /// Optional attribution, echoed in the joiner's Guestbook Join (CORD-05 §1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_npub: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Unknown fields round-trip verbatim (CORD-02 §6) — carries other clients'
    /// bundle extensions (`held_roots`, `refounder`, …) through untouched.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CommunityInvite {
    /// Parse + bound + validate a decrypted bundle, whichever lane carried it:
    /// truncate `relays` to the Community cap, reject an over-count of Channels
    /// before trusting it, and verify the owner commitment.
    pub fn from_bundle_json(json: &str) -> Result<Self, InviteError> {
        let mut bundle: CommunityInvite = serde_json::from_str(json).map_err(|e| InviteError::Json(e.to_string()))?;
        if bundle.channels.len() > MAX_BUNDLE_CHANNELS {
            return Err(InviteError::TooManyChannels(bundle.channels.len()));
        }
        bundle.relays = cap_relays(std::mem::take(&mut bundle.relays));
        bundle.validate()?;
        Ok(bundle)
    }

    /// The self-certifying owner check (CORD-02 A.4) plus the Channel bound — a
    /// mismatching bundle is refused, so even a compromised creator can't smuggle
    /// a false owner or a fake key for a real Community.
    pub fn validate(&self) -> Result<(), InviteError> {
        if self.channels.len() > MAX_BUNDLE_CHANNELS {
            return Err(InviteError::TooManyChannels(self.channels.len()));
        }
        // Epochs aren't covered by the community_id commitment, so an attacker can
        // set them freely. Bound them well below `u64::MAX` (no real community
        // rotates a trillion times) so a downstream `epoch + 1` can't be pushed near
        // overflow and a crafted bundle can't derive nonsense addresses.
        if self.root_epoch > MAX_BUNDLE_EPOCH || self.channels.iter().any(|c| c.epoch > MAX_BUNDLE_EPOCH) {
            return Err(InviteError::BadFragment("epoch out of range"));
        }
        let owner = hex32(&self.owner, "owner")?;
        let salt = hex32(&self.owner_salt, "owner_salt")?;
        let cid = hex32(&self.community_id, "community_id")?;
        if !verify_community_id(&CommunityId(cid), &owner, &salt) {
            return Err(InviteError::OwnerMismatch);
        }
        Ok(())
    }

    /// Whether the invite's shelf life has run out (`expires_at` is unix ms).
    /// Deliberately NOT checked at parse: a parked invite still renders past
    /// expiry, only joining refuses (CORD-05 §1).
    pub fn expired(&self, now_ms: u64) -> bool {
        self.expires_at.is_some_and(|e| now_ms > e)
    }

    /// The attribution a joiner echoes into their Join: a 64-hex creator and a label within
    /// the cap, anything else echoed as absent (CORD-05 §1).
    pub fn attribution(&self) -> (Option<&str>, Option<&str>) {
        let creator = self.creator_npub.as_deref().filter(|c| c.len() == 64 && c.bytes().all(|b| b.is_ascii_hexdigit()));
        let label = self.label.as_deref().filter(|l| l.len() <= MAX_LABEL_BYTES);
        (creator, label)
    }

    /// Whether this bundle's event fits a relay on `lane`.
    pub fn fits(&self, lane: BundleLane) -> bool {
        let Ok(json) = serde_json::to_string(self) else { return false };
        match lane {
            BundleLane::Link => crate::event_size::layer_fits(json.len()),
            BundleLane::Direct => {
                let escaped = serde_json::to_string(&json).map_or(usize::MAX, |s| s.len());
                escaped + DIRECT_RUMOR_ENVELOPE <= crate::event_size::MAX_SEALED_RUMOR_BYTES
            }
        }
    }

    /// Shed public Channel grants, last first, until the bundle fits `lane`. A joiner derives
    /// a public Channel from the root and folds it from Control, so only a private Channel's
    /// key must ride the bundle; one that still won't fit is refused when it is sent.
    pub fn fit(&mut self, lane: BundleLane) {
        while !self.fits(lane) {
            let Some(i) = self.channels.iter().rposition(|c| c.key == self.community_root) else { return };
            self.channels.remove(i);
        }
    }
}

// ── 2. The bundle event (kind 33301) ──────────────────────────────────────────

/// A fetched bundle coordinate resolves to one of these (CORD-05 §2).
#[derive(Debug)]
pub enum BundleState {
    /// Boxed: the bundle dwarfs the empty `Revoked` variant.
    Live(Box<CommunityInvite>),
    /// The link was retired: a fetcher finds the grave instead of keys.
    Revoked,
}

/// Build the addressable bundle event `(33301, link_signer, d="")`, marked live.
/// The content is the §1 bundle NIP-44-encrypted under `bundle_key` (derived off
/// the link's token — [`super::derive::invite_bundle_key`]), so relays store it
/// but can never open it.
pub fn build_bundle_event(
    link_signer: &Keys,
    bundle: &CommunityInvite,
    bundle_key: &[u8; 32],
) -> Result<Event, InviteError> {
    let json = serde_json::to_string(bundle).map_err(|e| InviteError::Json(e.to_string()))?;
    let content = seal_bundle(bundle_key, &json)?;
    EventBuilder::new(Kind::Custom(kind::INVITE_BUNDLE), content)
        .tags([d_empty(), vsk_tag(vsk::INVITE_LIVE)])
        .finalize_on_clock(link_signer)
        .map_err(|e| InviteError::Crypto(e.to_string()))
}

/// Re-post the coordinate as a revocation tombstone (CORD-05 §2) — signer-signed,
/// so only the creator, and exactly as durable as the bundle it replaces (unlike
/// a best-effort relay deletion).
pub fn build_revocation(link_signer: &Keys) -> Result<Event, InviteError> {
    EventBuilder::new(Kind::Custom(kind::INVITE_BUNDLE), "")
        .tags([d_empty(), vsk_tag(vsk::INVITE_REVOKED)])
        .finalize_on_clock(link_signer)
        .map_err(|e| InviteError::Crypto(e.to_string()))
}

/// Verify + open a fetched bundle event. The primary anti-squat guard is the
/// FETCH itself — the coordinate `(33301, link_signer, "")` means a different
/// author is a different coordinate, so a squatter's spam never matches the
/// filter — and this re-checks `event.pubkey == expected_signer` as a
/// belt-and-suspenders against a relay handing back a foreign event. Gates on
/// the signature, the `vsk` marker, decrypt, and [`CommunityInvite::validate`].
pub fn parse_bundle_event(
    event: &Event,
    expected_signer: &PublicKey,
    bundle_key: &[u8; 32],
) -> Result<BundleState, InviteError> {
    if event.kind.as_u16() != kind::INVITE_BUNDLE {
        return Err(InviteError::BadEvent("wrong kind"));
    }
    if event.pubkey != *expected_signer {
        return Err(InviteError::BadEvent("author is not the link signer"));
    }
    // The coordinate is `(33301, link_signer, "")`. The fetch filters on the author alone (relays
    // handle an empty `#d` filter inconsistently), so pin the empty `d` here instead.
    if !first_tag(event, "d").unwrap_or_default().is_empty() {
        return Err(InviteError::BadEvent("bundle is not at the link's coordinate"));
    }
    event.verify().map_err(|_| InviteError::BadEvent("signature invalid"))?;

    match first_tag(event, "vsk").as_deref() {
        Some(v) if v == vsk::INVITE_REVOKED => return Ok(BundleState::Revoked),
        Some(v) if v == vsk::INVITE_LIVE => {}
        _ => return Err(InviteError::BadEvent("unknown or missing bundle marker")),
    }

    let json = open_bundle(bundle_key, &event.content)?;
    Ok(BundleState::Live(Box::new(CommunityInvite::from_bundle_json(&json)?)))
}

// ── 3. The link (naddr + fragment codec) ──────────────────────────────────────

const INVITE_PATH: &str = "/invite/";

/// A parsed invite link: the bundle coordinate's author plus the fragment secrets.
#[derive(Debug, Clone)]
pub struct ParsedInviteLink {
    /// The link signer's pubkey — the bundle coordinate's author.
    pub link_signer: PublicKey,
    pub token: [u8; TOKEN_LEN],
    pub bootstrap_relays: Vec<String>,
    /// The bare naddr as it appeared in the link.
    pub naddr: String,
}

/// The stock relay set (dictionary ids 1..=4, in order) — selected by one flag
/// so the common invite carries zero relay bytes.
pub fn stock_relays() -> Vec<String> {
    RELAY_DICT.iter().map(|s| s.to_string()).collect()
}

/// Encode the fragment `[version=4][flags][relays?][token:16]` as base64url with
/// no padding. The stock set costs zero relay bytes (and is exempt from the
/// 3-relay cap, which applies to explicit entries only); otherwise each relay is
/// a dictionary-id byte, a `wss://`-implied literal (`0,len,host`), or a verbatim
/// literal (`255,len,url`) for `ws://` and exotic schemes.
pub fn encode_fragment(token: &[u8; TOKEN_LEN], relays: &[String]) -> Result<String, InviteError> {
    let is_stock = relays.len() == RELAY_DICT.len() && relays.iter().zip(RELAY_DICT.iter()).all(|(r, d)| r == d);

    let mut bytes = Vec::with_capacity(2 + TOKEN_LEN + relays.len() * 8);
    bytes.push(FRAGMENT_VERSION);
    if is_stock {
        bytes.push(FLAG_STOCK_SET);
    } else {
        bytes.push(0x00);
        let bounded = &relays[..relays.len().min(MAX_BOOTSTRAP_RELAYS)];
        bytes.push(bounded.len() as u8);
        for relay in bounded {
            if let Some(id) = dict_id(relay) {
                bytes.push(id);
            } else if let Some(host) = relay.strip_prefix("wss://") {
                if host.len() > u8::MAX as usize {
                    return Err(InviteError::BadFragment("relay host too long"));
                }
                bytes.extend_from_slice(&[0x00, host.len() as u8]);
                bytes.extend_from_slice(host.as_bytes());
            } else {
                if relay.len() > u8::MAX as usize {
                    return Err(InviteError::BadFragment("relay url too long"));
                }
                bytes.extend_from_slice(&[0xff, relay.len() as u8]);
                bytes.extend_from_slice(relay.as_bytes());
            }
        }
    }
    bytes.extend_from_slice(token);
    Ok(crate::simd::base64::URL_SAFE_NO_PAD.encode_to_string(&bytes))
}

/// Decode a fragment into its token + bootstrap relays. Strict on framing: a
/// wrong version (legacy OR future), a bad count, or any trailing byte after the
/// token is fatal; an unknown dictionary id is skipped, not fatal, so the
/// dictionary can grow without breaking older readers.
pub fn decode_fragment(fragment: &str) -> Result<([u8; TOKEN_LEN], Vec<String>), InviteError> {
    let bytes = crate::simd::base64::URL_SAFE_NO_PAD
        .decode_to_vec(fragment.trim().as_bytes())
        .map_err(|_| InviteError::BadFragment("not base64url"))?;

    if bytes.len() < 2 {
        return Err(InviteError::BadFragment("truncated"));
    }
    let version = bytes[0];
    // Reject BOTH lower (legacy, wrong dictionary) and higher (unknown format)
    // versions rather than decode against a dictionary we can't trust.
    if version != FRAGMENT_VERSION {
        return Err(InviteError::BadVersion(version));
    }
    let flags = bytes[1];
    let mut o = 2usize;

    let mut relays = Vec::new();
    if flags & FLAG_STOCK_SET != 0 {
        relays = stock_relays();
    } else {
        let count = *bytes.get(o).ok_or(InviteError::BadFragment("truncated"))? as usize;
        o += 1;
        if count > MAX_BOOTSTRAP_RELAYS {
            return Err(InviteError::BadFragment("too many bootstrap relays"));
        }
        for _ in 0..count {
            let lead = *bytes.get(o).ok_or(InviteError::BadFragment("truncated"))?;
            o += 1;
            if (1..=254).contains(&lead) {
                if let Some(url) = dict_url(lead) {
                    relays.push(url.to_string());
                }
                // Unknown dictionary id: skip, non-fatal (the dictionary grows).
            } else {
                let len = *bytes.get(o).ok_or(InviteError::BadFragment("truncated"))? as usize;
                o += 1;
                let end = o.checked_add(len).ok_or(InviteError::BadFragment("truncated"))?;
                let raw = bytes.get(o..end).ok_or(InviteError::BadFragment("truncated"))?;
                let text = std::str::from_utf8(raw).map_err(|_| InviteError::BadFragment("relay not utf8"))?;
                relays.push(if lead == 255 { text.to_string() } else { format!("wss://{text}") });
                o = end;
            }
        }
    }

    let end = o.checked_add(TOKEN_LEN).ok_or(InviteError::BadFragment("truncated"))?;
    let raw = bytes.get(o..end).ok_or(InviteError::BadFragment("truncated"))?;
    let mut token = [0u8; TOKEN_LEN];
    token.copy_from_slice(raw);
    if end != bytes.len() {
        return Err(InviteError::BadFragment("trailing bytes"));
    }
    Ok((token, relays))
}

/// Build the bare naddr for a link signer's bundle coordinate `(33301, pk, "")` —
/// no identifier bytes, no relay entries (relays travel in the fragment), keeping
/// it as short as an naddr gets.
pub fn bundle_naddr(link_signer: &PublicKey) -> Result<String, InviteError> {
    let coord = nostr_sdk::prelude::nip01::Coordinate {
        kind: Kind::Custom(kind::INVITE_BUNDLE),
        public_key: *link_signer,
        identifier: String::new(),
    };
    let n19 = nostr_sdk::prelude::nip19::Nip19Coordinate { coordinate: coord, relays: Vec::new() };
    nostr_sdk::prelude::nip19::Nip19::Coordinate(n19)
        .to_bech32()
        .map_err(|e| InviteError::Crypto(e.to_string()))
}

/// Build a shareable invite URL on `base` — the base is interchangeable (any
/// deeplink domain works), only the naddr and fragment are protocol (CORD-05 §2).
pub fn build_invite_url(
    base: &str,
    link_signer: &PublicKey,
    token: &[u8; TOKEN_LEN],
    relays: &[String],
) -> Result<String, InviteError> {
    let naddr = bundle_naddr(link_signer)?;
    let fragment = encode_fragment(token, relays)?;
    Ok(format!("{}{INVITE_PATH}{naddr}#{fragment}", base.trim_end_matches('/')))
}

// Apps that pass links on add tracking parameters (`?fbclid=…`), on either side of the `#`.
// Nothing in an naddr or a fragment can be `?` or `&`, so whatever follows one is dropped.

fn fragment_len(s: &str) -> usize {
    s.bytes().take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-')).count()
}

/// The naddr and fragment of an invite link or bare `<naddr>#<fragment>`, without what was
/// added around them. Neither half is validated beyond being there.
pub fn split_invite_link(input: &str) -> Option<(&str, &str)> {
    let (locator, fragment) = input.trim().split_once('#')?;
    // A full URL carries the naddr after `/invite/`; the bare form IS the naddr.
    let naddr = match locator.find(INVITE_PATH) {
        Some(i) => &locator[i + INVITE_PATH.len()..],
        None => locator.trim_start_matches("nostr:"),
    };
    let naddr = naddr.split(['?', '&']).next().unwrap_or_default().trim_end_matches('/');
    // Some link expanders and mobile launchers append `.html` to what looks like a file path.
    let naddr = naddr.strip_suffix(".html").unwrap_or(naddr);
    let fragment = &fragment[..fragment_len(fragment)];
    (!naddr.is_empty() && !fragment.is_empty()).then_some((naddr, fragment))
}

/// An invite key found in running text.
pub struct FoundInvite<'a> {
    pub naddr: &'a str,
    pub fragment: &'a str,
    /// Bytes it covers, any added parameters included.
    pub len: usize,
}

/// The invite key starting at `text`'s `naddr1` (the caller finds it, in whichever case).
pub fn invite_at(text: &str) -> Option<FoundInvite<'_>> {
    const HRP: usize = "naddr1".len();
    let body = text.get(HRP..)?.bytes().take_while(u8::is_ascii_alphanumeric).count();
    if body < 20 {
        return None;
    }
    let naddr = &text[..HRP + body];
    let mut rest = &text[naddr.len()..];
    rest = rest.strip_prefix(".html").unwrap_or(rest).trim_start_matches('/');
    if rest.starts_with(['?', '&']) {
        rest = &rest[rest.find(|c: char| c == '#' || c.is_whitespace() || "<>\"".contains(c))?..];
    }
    let rest = rest.strip_prefix('#')?;
    let n = fragment_len(rest);
    if n < 20 {
        return None;
    }
    let (fragment, after) = rest.split_at(n);
    Some(FoundInvite { naddr, fragment, len: text.len() - after.len() + trailing_params(after) })
}

/// Length of the parameters appended after a fragment, leaving the sentence's punctuation.
fn trailing_params(s: &str) -> usize {
    let mut b = s.bytes();
    if !matches!(b.next(), Some(b'?' | b'&')) || !b.next().is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_') {
        return 0;
    }
    let run = s.bytes().take_while(|c| c.is_ascii_alphanumeric() || b"-_.~%+=&?/:,!".contains(c)).count();
    s[..run].trim_end_matches(['.', ',', ':', '!', '?', '~']).len()
}

/// Parse a full URL (`…/invite/<naddr>#<fragment>`) or the domain-agnostic bare
/// form (`<naddr>#<fragment>`) into its coordinate author + fragment secrets.
pub fn parse_invite_link(input: &str) -> Result<ParsedInviteLink, InviteError> {
    let (naddr, fragment) = split_invite_link(input).ok_or(InviteError::BadLink("no naddr or fragment"))?;
    let link_signer = signer_from_naddr(naddr)?;
    let (token, bootstrap_relays) = decode_fragment(fragment)?;
    Ok(ParsedInviteLink { link_signer, token, bootstrap_relays, naddr: naddr.to_string() })
}

// ── 4. The Invite List (kind 13303) ───────────────────────────────────────────

/// One minted link in a creator's private [`InviteList`] (CORD-05 §4). The
/// `token` is the unlock secret AND the merge key; `signer_sk` is what refreshing
/// or retiring the bundle needs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InviteEntry {
    pub token: String,
    pub signer_sk: String,
    pub community_id: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    pub created_at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    /// The root epoch this link was minted at. The severance discriminator: a
    /// containment condemns every entry below its epoch, deterministically on
    /// every device — no clock comparison can disagree with itself the way two
    /// devices' clocks can. `None` (a pre-field or old-client mint) reads as 0,
    /// so an unstamped link is condemned by any containment: fail toward the
    /// closed door.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub epoch: Option<u64>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// A retired link: a tombstone always beats an entry, terminally (CORD-05 §4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InviteTombstone {
    pub token: String,
    pub community_id: String,
    /// The retired link's expiry, as its entry carried it: past it the link admits no one,
    /// so the tombstone can go.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// An Invite List `expires_at` as unix ms. The list carries seconds, like `created_at`
/// (CORD-05 §4); a value past the year 5000 in seconds is an older Vector's milliseconds.
fn list_expiry_ms(v: u64) -> u64 {
    if v >= 100_000_000_000 { v } else { v.saturating_mul(1000) }
}

impl InviteEntry {
    /// When this link stops admitting anyone, in unix ms.
    pub fn expires_at_ms(&self) -> Option<u64> {
        self.expires_at.map(list_expiry_ms)
    }
}

impl InviteTombstone {
    /// The tombstone that retires `entry`.
    pub fn of(entry: &InviteEntry) -> Self {
        InviteTombstone { token: entry.token.clone(), community_id: entry.community_id.clone(), expires_at: entry.expires_at, extra: Default::default() }
    }
}

/// A creator's Invite List — the kind-13303 replaceable, NIP-44-encrypted to
/// self. Two clients can serve one npub, so the round-trip discipline applies.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct InviteList {
    #[serde(default)]
    pub entries: Vec<InviteEntry>,
    #[serde(default)]
    pub tombstones: Vec<InviteTombstone>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InviteList {
    /// Forget the links that can no longer admit anyone, entries and tombstones past their
    /// expiry: one a stale device brings back is as dead as a retired one (CORD-05 §4).
    pub fn prune_expired(&mut self, now_ms: u64) {
        self.entries.retain(|e| e.expires_at_ms().is_none_or(|x| now_ms <= x));
        self.tombstones.retain(|t| t.expires_at.map(list_expiry_ms).is_none_or(|x| now_ms <= x));
    }

    /// Whether the list, encrypted to self, fits one event.
    pub fn fits(&self) -> bool {
        serde_json::to_string(self).is_ok_and(|json| crate::event_size::layer_fits(json.len()))
    }
}

/// Merge two Invite Lists without coordination (CORD-05 §4): the token is the
/// merge key, an entry is immutable once minted (first-seen wins), tombstones
/// union, and a tombstone always beats an entry — terminally, so a stale device
/// can never resurrect a revoked link.
pub fn merge_invite_lists(a: InviteList, b: InviteList) -> InviteList {
    use std::collections::BTreeMap;

    let mut entries: BTreeMap<String, InviteEntry> = BTreeMap::new();
    for e in a.entries.into_iter().chain(b.entries) {
        entries.entry(e.token.clone()).or_insert(e);
    }
    let mut tombstones: BTreeMap<String, InviteTombstone> = BTreeMap::new();
    for t in a.tombstones.into_iter().chain(b.tombstones) {
        tombstones.entry(t.token.clone()).or_insert(t);
    }
    for token in tombstones.keys() {
        entries.remove(token);
    }
    let mut extra = a.extra;
    extra.extend(b.extra);
    InviteList {
        entries: entries.into_values().collect(),
        tombstones: tombstones.into_values().collect(),
        extra,
    }
}

/// Build the creator's kind-13303 Invite List event (CORD-05 §4): the document
/// NIP-44-encrypted to SELF and signed by the creator's real key. Replaceable, one
/// per creator. On READ the caller MERGES into the local mirror, never replaces.
pub fn build_invite_list_event(my_keys: &Keys, list: &InviteList) -> Result<Event, InviteError> {
    use nostr_sdk::prelude::nip44::{encrypt, Version};
    let json = serde_json::to_string(list).map_err(|e| InviteError::Json(e.to_string()))?;
    let content = encrypt(my_keys.secret_key(), &my_keys.public_key(), json.as_bytes(), Version::V2).map_err(|e| InviteError::Crypto(e.to_string()))?;
    EventBuilder::new(Kind::Custom(kind::INVITE_LIST), content)
        .finalize_on_clock(my_keys)
        .map_err(|e| InviteError::Crypto(e.to_string()))
}

/// Decrypt + parse a kind-13303 event with the creator's own keys. A decrypt/parse
/// failure MUST be treated as "no news" by the caller — never a clobber of a
/// populated local list.
pub fn parse_invite_list_event(event: &Event, my_keys: &Keys) -> Result<InviteList, InviteError> {
    use nostr_sdk::prelude::nip44::decrypt;
    if event.kind.as_u16() != kind::INVITE_LIST {
        return Err(InviteError::BadEvent("not a kind-13303 invite list"));
    }
    let json = decrypt(my_keys.secret_key(), &my_keys.public_key(), &event.content).map_err(|e| InviteError::Crypto(e.to_string()))?;
    serde_json::from_str(&json).map_err(|e| InviteError::Json(e.to_string()))
}

// ── 5. The Registry (vsk 8) ───────────────────────────────────────────────────

/// Build the vsk-8 Registry entity content (CORD-05 §5): a JSON array of the
/// creator's live link COORDINATES (link_signer pubkey hex) — never tokens,
/// URLs, or signing secrets, so members see that links exist without gaining the
/// ability to use one. The edition wrapping reuses the Control plane
/// ([`super::control`]); this is only the content shape.
pub fn build_registry_content(signers: &[PublicKey]) -> String {
    let hexes: Vec<String> = signers.iter().map(|p| p.to_hex()).collect();
    serde_json::to_string(&hexes).expect("Vec<String> always serializes")
}

/// Parse a Registry entity's content back into the link-signer coordinates.
pub fn parse_registry_content(content: &str) -> Result<Vec<PublicKey>, InviteError> {
    let hexes: Vec<String> = serde_json::from_str(content).map_err(|e| InviteError::Json(e.to_string()))?;
    hexes
        .iter()
        .map(|h| PublicKey::from_hex(h).map_err(|_| InviteError::BadHex("registry signer")))
        .collect()
}

// ── 6. Direct Invites (kind 3313) ─────────────────────────────────────────────

/// Build a Direct Invite (CORD-05 §6): the §1 bundle handed to a known npub as a
/// STANDARD NIP-59 giftwrap — ephemeral wrap author, the recipient in the `p`
/// tag, a kind-13 seal signed by the inviter's REAL key (whose verified npub is
/// what proves who invited), NOT the reversed stream wrap of CORD-01. The wrap
/// carries the outer `["k","3313"]` index hint (the deliberate exception to the
/// no-outer-tags rule) plus an optional NIP-40 `expiration` matching the bundle's
/// `expires_at` (ms → seconds). NIP-59 tweaks the wrap and seal timestamps into
/// the past.
pub fn build_direct_invite(
    inviter_keys: &Keys,
    recipient: &PublicKey,
    bundle: &CommunityInvite,
) -> Result<Event, InviteError> {
    let json = serde_json::to_string(bundle).map_err(|e| InviteError::Json(e.to_string()))?;

    // The unsigned kind-3313 rumor, authored (claimed) by the inviter.
    let mut rumor = EventBuilder::new(Kind::Custom(kind::DIRECT_INVITE), json)
        .custom_created_at(crate::clock::timestamp())
        .finalize_unsigned_with_id(inviter_keys.public_key());
    rumor.ensure_id();

    let seal_content = nip44::encrypt(inviter_keys.secret_key(), recipient, rumor.as_json(), nip44::Version::default())
        .map_err(|e| InviteError::Crypto(e.to_string()))?;
    let seal = EventBuilder::new(Kind::Seal, seal_content)
        .custom_created_at(crate::sending::tweaked_timestamp())
        .finalize_on_clock(inviter_keys)
        .map_err(|e| InviteError::Crypto(e.to_string()))?;

    let ephemeral = Keys::generate();
    let wrap_content = nip44::encrypt(ephemeral.secret_key(), recipient, seal.as_json(), nip44::Version::default())
        .map_err(|e| InviteError::Crypto(e.to_string()))?;
    let mut tags = vec![
        Tag::public_key(*recipient),
        Tag::custom("k", [kind::DIRECT_INVITE.to_string()]),
    ];
    if let Some(ms) = bundle.expires_at {
        tags.push(Tag::custom("expiration", [(ms / 1000).to_string()]));
    }
    EventBuilder::new(Kind::GiftWrap, wrap_content)
        .tags(tags)
        .custom_created_at(crate::sending::tweaked_timestamp())
        .finalize_on_clock(&ephemeral)
        .map_err(|e| InviteError::Crypto(e.to_string()))
}

/// Unwrap a Direct Invite giftwrap addressed to the recipient, returning the
/// verified inviter + the validated bundle. Peels wrap → seal → rumor and MUST
/// Schnorr-verify the kind-13 seal (its npub is the only proof of who invited),
/// then binds `rumor.pubkey == seal.pubkey` (anti-spoof) and gates on the rumor
/// kind (the outer `k` tag was only ever a hint). Nothing joins on unwrap —
/// consent is the caller's concern (CORD-05 §6).
pub fn unwrap_direct_invite(wrap: &Event, recipient_keys: &Keys) -> Result<(PublicKey, CommunityInvite), InviteError> {
    if wrap.kind != Kind::GiftWrap {
        return Err(InviteError::BadEvent("not a gift wrap"));
    }
    let seal_json = nip44::decrypt(recipient_keys.secret_key(), &wrap.pubkey, &wrap.content)
        .map_err(|e| InviteError::Crypto(e.to_string()))?;
    let seal = crate::event_json::event(&seal_json).map_err(|e| InviteError::Json(e.to_string()))?;
    if seal.kind != Kind::Seal {
        return Err(InviteError::BadEvent("inner is not a seal"));
    }
    seal.verify().map_err(|_| InviteError::BadEvent("seal signature invalid"))?;

    let rumor_json = nip44::decrypt(recipient_keys.secret_key(), &seal.pubkey, &seal.content)
        .map_err(|e| InviteError::Crypto(e.to_string()))?;
    let rumor = crate::event_json::unsigned(&rumor_json).map_err(|e| InviteError::Json(e.to_string()))?;
    if rumor.kind.as_u16() != kind::DIRECT_INVITE {
        return Err(InviteError::BadEvent("rumor is not a direct invite"));
    }
    if rumor.pubkey != seal.pubkey {
        return Err(InviteError::BadEvent("rumor author does not match the seal signer"));
    }
    let bundle = CommunityInvite::from_bundle_json(&rumor.content)?;
    Ok((seal.pubkey, bundle))
}

// ── Signer-driven twins (bunker / NIP-55): identical wire, identity ops via VectorSigner ──

/// [`build_invite_list_event`] via a [`VectorSigner`](crate::signer::VectorSigner). Self-encrypts to `my_pk` and
/// signs the 13303 through the signer. `my_pk` must equal `my_public_key()`.
pub async fn build_invite_list_event_signed<S: crate::signer::VectorSigner + ?Sized>(
    signer: &S,
    my_pk: PublicKey,
    list: &InviteList,
) -> Result<Event, InviteError> {
    build_invite_list_event_at(signer, my_pk, list, crate::clock::timestamp().as_secs()).await
}

/// [`build_invite_list_event_signed`] dated `at_secs`: a replaceable list must outdate every copy
/// its writer read.
pub async fn build_invite_list_event_at<S: crate::signer::VectorSigner + ?Sized>(
    signer: &S,
    my_pk: PublicKey,
    list: &InviteList,
    at_secs: u64,
) -> Result<Event, InviteError> {
    let json = serde_json::to_string(list).map_err(|e| InviteError::Json(e.to_string()))?;
    let content = signer.nip44_encrypt_async(&my_pk, &json).await.map_err(|e| InviteError::Crypto(e.to_string()))?;
    let unsigned = EventBuilder::new(Kind::Custom(kind::INVITE_LIST), content).custom_created_at(Timestamp::from_secs(at_secs)).finalize_unsigned_with_id(my_pk);
    signer.sign_event_async(unsigned).await.map_err(|e| InviteError::Crypto(e.to_string()))
}

/// [`parse_invite_list_event`] via a [`VectorSigner`](crate::signer::VectorSigner) (self-decrypt to `my_pk`).
pub async fn parse_invite_list_event_signed<S: crate::signer::VectorSigner + ?Sized>(
    signer: &S,
    my_pk: PublicKey,
    event: &Event,
) -> Result<InviteList, InviteError> {
    if event.kind.as_u16() != kind::INVITE_LIST {
        return Err(InviteError::BadEvent("not a kind-13303 invite list"));
    }
    let json = signer.nip44_decrypt_async(&my_pk, &event.content).await.map_err(|e| InviteError::Crypto(e.to_string()))?;
    serde_json::from_str(&json).map_err(|e| InviteError::Json(e.to_string()))
}

/// [`build_direct_invite`] via a [`VectorSigner`](crate::signer::VectorSigner): the kind-13 seal's NIP-44 (inviter
/// → recipient) and signature go through the signer; the ephemeral wrap stays local.
pub async fn build_direct_invite_signed<S: crate::signer::VectorSigner + ?Sized>(
    signer: &S,
    inviter_pk: PublicKey,
    recipient: &PublicKey,
    bundle: &CommunityInvite,
) -> Result<Event, InviteError> {
    let json = serde_json::to_string(bundle).map_err(|e| InviteError::Json(e.to_string()))?;
    let mut rumor = EventBuilder::new(Kind::Custom(kind::DIRECT_INVITE), json)
        .custom_created_at(crate::clock::timestamp())
        .finalize_unsigned_with_id(inviter_pk);
    rumor.ensure_id();
    let rumor_json = rumor.as_json();
    let seal_content = signer.nip44_encrypt_async(recipient, &rumor_json).await.map_err(|e| InviteError::Crypto(e.to_string()))?;
    let seal_unsigned = EventBuilder::new(Kind::Seal, seal_content)
        .custom_created_at(crate::sending::tweaked_timestamp())
        .finalize_unsigned_with_id(inviter_pk);
    let seal = signer.sign_event_async(seal_unsigned).await.map_err(|e| InviteError::Crypto(e.to_string()))?;
    let ephemeral = Keys::generate();
    let wrap_content = nip44::encrypt(ephemeral.secret_key(), recipient, seal.as_json(), nip44::Version::default())
        .map_err(|e| InviteError::Crypto(e.to_string()))?;
    let mut tags = vec![
        Tag::public_key(*recipient),
        Tag::custom("k", [kind::DIRECT_INVITE.to_string()]),
    ];
    if let Some(ms) = bundle.expires_at {
        tags.push(Tag::custom("expiration", [(ms / 1000).to_string()]));
    }
    EventBuilder::new(Kind::GiftWrap, wrap_content)
        .tags(tags)
        .custom_created_at(crate::sending::tweaked_timestamp())
        .finalize_on_clock(&ephemeral)
        .map_err(|e| InviteError::Crypto(e.to_string()))
}

/// [`unwrap_direct_invite`] via a [`VectorSigner`](crate::signer::VectorSigner): both giftwrap peels decrypt
/// through the signer. Same seal-verify + author-bind gates as the local path.
pub async fn unwrap_direct_invite_signed<S: crate::signer::VectorSigner + ?Sized>(
    signer: &S,
    wrap: &Event,
) -> Result<(PublicKey, CommunityInvite), InviteError> {
    if wrap.kind != Kind::GiftWrap {
        return Err(InviteError::BadEvent("not a gift wrap"));
    }
    let seal_json = signer.nip44_decrypt_async(&wrap.pubkey, &wrap.content).await.map_err(|e| InviteError::Crypto(e.to_string()))?;
    let seal = crate::event_json::event(&seal_json).map_err(|e| InviteError::Json(e.to_string()))?;
    if seal.kind != Kind::Seal {
        return Err(InviteError::BadEvent("inner is not a seal"));
    }
    seal.verify().map_err(|_| InviteError::BadEvent("seal signature invalid"))?;
    let rumor_json = signer.nip44_decrypt_async(&seal.pubkey, &seal.content).await.map_err(|e| InviteError::Crypto(e.to_string()))?;
    let rumor = crate::event_json::unsigned(&rumor_json).map_err(|e| InviteError::Json(e.to_string()))?;
    if rumor.kind.as_u16() != kind::DIRECT_INVITE {
        return Err(InviteError::BadEvent("rumor is not a direct invite"));
    }
    if rumor.pubkey != seal.pubkey {
        return Err(InviteError::BadEvent("rumor author does not match the seal signer"));
    }
    let bundle = CommunityInvite::from_bundle_json(&rumor.content)?;
    Ok((seal.pubkey, bundle))
}

// ── helpers ────────────────────────────────────────────────────────────────────

fn hex32(s: &str, field: &'static str) -> Result<[u8; 32], InviteError> {
    crate::simd::hex::hex_to_bytes_32_checked(s).ok_or(InviteError::BadHex(field))
}

fn dict_id(url: &str) -> Option<u8> {
    RELAY_DICT.iter().position(|u| *u == url).map(|i| (i + 1) as u8)
}

fn dict_url(id: u8) -> Option<&'static str> {
    RELAY_DICT.get((id as usize).checked_sub(1)?).copied()
}

fn d_empty() -> Tag {
    Tag::custom("d", [""])
}

fn vsk_tag(value: &str) -> Tag {
    Tag::custom("vsk", [value])
}

fn first_tag(event: &Event, name: &str) -> Option<String> {
    event.tags.iter().find_map(|t| {
        let s = t.as_slice();
        (s.len() >= 2 && s[0] == name).then(|| s[1].clone())
    })
}

/// The NIP-44 bundle ciphertext under `bundle_key` used directly as the
/// conversation key (CORD-05 §2 — not an ECDH pair). Standard-base64 payload so
/// it interoperates with nostr-tools' `nip44.encrypt(json, bundle_key)`.
pub(crate) fn seal_bundle(bundle_key: &[u8; 32], json: &str) -> Result<String, InviteError> {
    let ck = ConversationKey::new(*bundle_key);
    let ct = crate::community::cipher::encrypt_with_random_nonce(&ck, json.as_bytes()).map_err(|e| InviteError::Crypto(e.to_string()))?;
    Ok(crate::simd::base64::STANDARD.encode_to_string(&ct))
}

fn open_bundle(bundle_key: &[u8; 32], content: &str) -> Result<String, InviteError> {
    let ck = ConversationKey::new(*bundle_key);
    let ct = crate::simd::base64::STANDARD
        .decode_to_vec(content.as_bytes())
        .map_err(|e| InviteError::Crypto(e.to_string()))?;
    let pt = crate::crypto::nip44::decrypt(&ck, ct).map_err(|e| InviteError::Crypto(e.to_string()))?;
    String::from_utf8(pt).map_err(|e| InviteError::Crypto(e.to_string()))
}

fn signer_from_naddr(naddr: &str) -> Result<PublicKey, InviteError> {
    let trimmed = naddr.trim().trim_start_matches("nostr:");
    let n19 = nostr_sdk::prelude::nip19::Nip19::from_bech32(trimmed).map_err(|_| InviteError::BadLink("invalid naddr"))?;
    match n19 {
        nostr_sdk::prelude::nip19::Nip19::Coordinate(c)
            if c.coordinate.kind.as_u16() == kind::INVITE_BUNDLE && c.coordinate.identifier.is_empty() =>
        {
            Ok(c.coordinate.public_key)
        }
        _ => Err(InviteError::BadLink("naddr is not an invite-bundle coordinate")),
    }
}

/// Default invite URL base. The path is irrelevant to the protocol (the fragment is read
/// client-side and never sent to the server); only the fragment matters.
pub const INVITE_URL_BASE: &str = "https://vectorapp.io/invite";

/// How long a Direct Invite stays valid. A bundle hands out live key material for a
/// community that keeps evolving (rotations, renames, bans), so an invite that never
/// expires is both stale key material and clutter in the recipient's list. The sender
/// stamps NIP-40 on the rumor AND (mirrored by the send path) on the outer gift wrap, so
/// relays drop it on schedule; recipients enforce it themselves too, since relay support
/// for NIP-40 is optional.
pub const DIRECT_INVITE_EXPIRY_SECS: u64 = 24 * 60 * 60;

/// Read a NIP-40 `expiration` tag (unix seconds) off an invite rumor's tags. `None` =
/// no expiry declared (a pre-expiry sender), which callers treat as permanent.
pub fn expiration_secs(tags: &nostr_sdk::prelude::Tags) -> Option<u64> {
    tags.iter()
        .find(|t| t.as_slice().first().map(|k| k.as_str() == "expiration").unwrap_or(false))
        .and_then(|t| t.as_slice().get(1))
        .and_then(|v| v.parse::<u64>().ok())
}

/// The non-secret community details shown before joining (no member count — the protocol
/// hides membership, so any count would be a fiction).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PublicInvitePreview {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Logo (encrypted blob ref). The per-image key rides here; the joiner also receives
    /// the server-root key via `join`, so this exposes nothing they aren't already given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<crate::community::CommunityImage>,
}

/// A short, human-typable label for an unlabeled invite link. Crockford-ish base32 (no 0/1/I/O)
/// so it's unambiguous to read and share aloud; 6 chars ≈ 1B combinations (collision-improbable).
/// Every link gets a label: the one provided, else a random 6-char handle. A stable label makes
/// the link identifiable in the UI and keys per-link join attribution off (creator, label), so it
/// must be unique among THIS creator's links in the community (else two links share a join bucket).
pub(crate) fn resolve_invite_label(community_id: &str, label: Option<String>) -> Result<String, String> {
    let existing = crate::db::community::list_public_invites(community_id).unwrap_or_default();
    let label_taken = |cand: &str| {
        existing.iter().any(|r| r.label.as_deref().map(|e| e.eq_ignore_ascii_case(cand)).unwrap_or(false))
    };
    match label {
        Some(l) if !l.trim().is_empty() => {
            let l = l.trim().to_string();
            if label_taken(&l) {
                return Err(format!("You already have an invite link labeled \u{201c}{l}\u{201d}. Pick a different label."));
            }
            Ok(l)
        }
        // Random handle — regenerate on the (astronomically unlikely) collision.
        _ => {
            let mut l = generate_invite_label();
            while label_taken(&l) {
                l = generate_invite_label();
            }
            Ok(l)
        }
    }
}

fn generate_invite_label() -> String {
    use rand::Rng;
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..6).map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char).collect()
}

#[cfg(test)]
mod tests {
    use super::super::control::CommunityIdentity;
    use super::super::derive::invite_bundle_key;
    use super::*;
    use crate::community::{random_32, MAX_COMMUNITY_RELAYS};

    fn hex(bytes: &[u8; 32]) -> String {
        crate::simd::hex::bytes_to_hex_32(bytes)
    }

    #[test]
    fn tracking_parameters_are_ignored_on_either_side_of_the_fragment() {
        let signer = Keys::generate().public_key();
        let token = [7u8; TOKEN_LEN];
        let url = build_invite_url("https://vectorapp.io", &signer, &token, &stock_relays()).unwrap();
        let (naddr, frag) = split_invite_link(&url).unwrap();
        for dirty in [
            format!("https://vectorapp.io/invite/{naddr}?fbclid=IwAR0a-b_c#{frag}"),
            format!("https://vectorapp.io/invite/{naddr}/?utm_source=x&utm_medium=y#{frag}"),
            format!("https://vectorapp.io/invite/{naddr}&fbclid=IwAR0a-b_c#{frag}"),
            format!("https://vectorapp.io/invite/{naddr}#{frag}?fbclid=IwAR0a-b_c"),
            format!("https://vectorapp.io/invite/{naddr}#{frag}&fbclid=IwAR0a-b_c"),
            format!("https://vectorapp.io/invite/{naddr}.html?fbclid=IwAR0a-b_c#{frag}"),
            format!("{naddr}?fbclid=IwAR0a-b_c#{frag}"),
            format!("vector://invite/{naddr}?fbclid=IwAR0a-b_c#{frag}"),
        ] {
            let parsed = parse_invite_link(&dirty).expect(&dirty);
            assert_eq!((parsed.naddr.as_str(), parsed.link_signer, parsed.token), (naddr, signer, token), "{dirty}");
            assert_eq!(split_invite_link(&dirty), Some((naddr, frag)), "{dirty}");
        }
        let npub = signer.to_bech32().unwrap();
        for bad in [
            format!("https://vectorapp.io/invite/?fbclid=x#{frag}"),
            format!("https://vectorapp.io/invite/{naddr}?fbclid=x"),
            format!("https://vectorapp.io/invite/{naddr}#?fbclid=x"),
            format!("https://vectorapp.io/invite/{npub}?fbclid=x#{frag}"),
        ] {
            assert!(parse_invite_link(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_bundle_vending_no_channel_keys_omits_the_field_entirely() {
        // armada omits `channels` when the bundle carries no keys, and re-fills it
        // on read. Required here, a public-community invite fails to parse at all —
        // a JOIN failure, not merely a stale read. Optional fields stay absent too.
        let json = r#"{
          "community_id":"aa","owner":"bb","owner_salt":"cc",
          "community_root":"dd","root_epoch":0,"name":"Public Room"
        }"#;
        let inv: CommunityInvite = serde_json::from_str(json).expect("absent `channels`/`relays` must parse");
        assert!(inv.channels.is_empty());
        assert!(inv.relays.is_empty());
        assert_eq!(inv.icon, None, "absent optionals are None, not an error");
        assert_eq!(inv.expires_at, None);
        assert_eq!(inv.name, "Public Room");
    }

    /// A valid owner + bundle whose (owner, salt) reproduce its community_id.
    fn valid_bundle() -> (Keys, CommunityInvite) {
        let owner = Keys::generate();
        let id = CommunityIdentity::mint(&owner.public_key());
        let bundle = CommunityInvite {
            community_id: hex(&id.community_id.0),
            owner: hex(&id.owner_xonly),
            owner_salt: hex(&id.owner_salt),
            community_root: hex(&random_32()),
            root_epoch: 0,
            control_pk: None,
            channels: vec![],
            relays: vec!["wss://a.example".into(), "wss://b.example".into()],
            name: "Test community".into(),
            icon: None,
            expires_at: None,
            creator_npub: None,
            label: None,
            extra: Default::default(),
        };
        (owner, bundle)
    }

    fn token16() -> [u8; TOKEN_LEN] {
        std::array::from_fn(|i| i as u8) // 00,01,..,0f
    }

    // ── Bundle validate() ──────────────────────────────────────────────────────

    #[test]
    fn validate_accepts_a_correct_owner_salt_id_triple() {
        let (_owner, bundle) = valid_bundle();
        assert!(bundle.validate().is_ok());
    }

    #[test]
    fn validate_rejects_a_forged_owner() {
        let (_owner, mut bundle) = valid_bundle();
        // Attacker key over the REAL community id → second-preimage, must fail.
        let attacker = Keys::generate();
        bundle.owner = hex(&attacker.public_key().to_bytes());
        assert!(matches!(bundle.validate(), Err(InviteError::OwnerMismatch)));
    }

    /// The widest bundle a Community can mint: every optional field set, names of quotes
    /// (escaped once per layer), and every Channel granted.
    fn widest_bundle(private: usize) -> CommunityInvite {
        let (_owner, mut b) = valid_bundle();
        let quotes = "\"".repeat(64);
        b.control_pk = Some(hex(&random_32()));
        b.relays = (0..MAX_COMMUNITY_RELAYS).map(|i| format!("wss://{i}{}.example", "r".repeat(240))).collect();
        b.name = quotes.clone();
        b.icon = Some(ImageRef { url: format!("https://{}.example/{}", "b".repeat(60), "f".repeat(64)), key: hex(&random_32()), nonce: "ab".repeat(12), hash: hex(&random_32()), extra: Default::default() });
        b.expires_at = Some(u64::MAX / 2);
        b.creator_npub = Some(hex(&random_32()));
        b.label = Some(quotes.clone());
        b.channels = (0..MAX_BUNDLE_CHANNELS)
            .map(|i| ChannelGrant {
                id: hex(&random_32()),
                key: if i < private { hex(&random_32()) } else { b.community_root.clone() },
                epoch: MAX_BUNDLE_EPOCH,
                name: quotes.clone(),
            })
            .collect();
        b
    }

    #[test]
    fn a_full_bundle_sheds_public_grants_until_its_event_fits() {
        let private = 40;
        let mut link = widest_bundle(private);
        assert!(!link.fits(BundleLane::Link), "the test must start over the ceiling");
        link.fit(BundleLane::Link);
        assert!(link.channels.len() < MAX_BUNDLE_CHANNELS);
        assert_eq!(link.channels.iter().filter(|c| c.key != link.community_root).count(), private, "every private key still rides");
        let event = build_bundle_event(&Keys::generate(), &link, &invite_bundle_key(&token16())).unwrap();
        assert!(crate::event_size::check(&event).is_ok(), "link bundle is {} bytes", event.as_json().len());

        let mut direct = widest_bundle(private);
        direct.fit(BundleLane::Direct);
        assert_eq!(direct.channels.iter().filter(|c| c.key != direct.community_root).count(), private);
        let wrap = build_direct_invite(&Keys::generate(), &Keys::generate().public_key(), &direct).unwrap();
        assert!(crate::event_size::check(&wrap).is_ok(), "direct invite is {} bytes", wrap.as_json().len());

        // A bundle that already fits is left whole.
        let (_owner, mut small) = valid_bundle();
        small.channels = widest_bundle(0).channels.into_iter().take(3).collect();
        let before = small.clone();
        small.fit(BundleLane::Direct);
        assert_eq!(small, before);
    }

    #[test]
    fn the_label_is_capped_when_minted_and_when_echoed() {
        assert_eq!(clamp_label(Some("  Reddit  ".into())).as_deref(), Some("Reddit"));
        assert_eq!(clamp_label(Some("   ".into())), None);
        let long = clamp_label(Some("é".repeat(40))).unwrap();
        assert!(long.len() <= MAX_LABEL_BYTES && long.chars().all(|c| c == 'é'), "cut on a char boundary");

        let (_owner, mut b) = valid_bundle();
        b.creator_npub = Some(hex(&random_32()));
        b.label = Some("Conf 2026".into());
        assert_eq!(b.attribution(), (b.creator_npub.as_deref(), Some("Conf 2026")));
        b.label = Some("x".repeat(30_000));
        b.creator_npub = Some("not a key".into());
        assert_eq!(b.attribution(), (None, None), "a hostile bundle's attribution is echoed as absent");
    }

    #[test]
    fn the_invite_list_forgets_expired_links_and_measures_itself() {
        let entry = |i: usize, expires_at: Option<u64>| InviteEntry {
            token: format!("{i:0>32}"),
            signer_sk: hex(&random_32()),
            community_id: hex(&random_32()),
            url: format!("https://vectorapp.io/invite/naddr1{}#{}", "q".repeat(120), "z".repeat(60)),
            label: Some("\"".repeat(64)),
            created_at: 1_800_000_000,
            expires_at,
            epoch: Some(MAX_BUNDLE_EPOCH),
            extra: Default::default(),
        };
        let mut list = InviteList::default();
        list.entries.push(entry(1, Some(1_000)));
        list.entries.push(entry(2, Some(5_000)));
        list.entries.push(entry(3, None));
        list.tombstones.push(InviteTombstone::of(&entry(4, Some(1_000))));
        list.tombstones.push(InviteTombstone::of(&entry(5, None)));
        list.prune_expired(2_000_000);
        assert_eq!(list.entries.iter().map(|e| e.token.clone()).collect::<Vec<_>>(), vec![entry(2, None).token, entry(3, None).token]);
        assert_eq!(list.tombstones.len(), 1, "an expired link's tombstone goes, a lasting one stays");

        // The list carries seconds, as Armada writes it; an older Vector wrote milliseconds.
        assert_eq!(entry(0, Some(1_722_400_000)).expires_at_ms(), Some(1_722_400_000_000));
        assert_eq!(entry(0, Some(1_722_400_000_000)).expires_at_ms(), Some(1_722_400_000_000));

        let mut i = 10;
        while list.fits() {
            list.entries.push(entry(i, None));
            i += 1;
        }
        list.entries.pop();
        assert!(list.entries.len() > 50, "a full list still holds dozens of links, held {}", list.entries.len());
        let me = Keys::generate();
        let event = build_invite_list_event(&me, &list).unwrap();
        assert!(crate::event_size::check(&event).is_ok(), "a full invite list is {} bytes", event.as_json().len());
    }

    #[test]
    fn from_json_rejects_over_the_channel_cap() {
        let (_owner, mut bundle) = valid_bundle();
        bundle.channels = (0..MAX_BUNDLE_CHANNELS + 1)
            .map(|_| ChannelGrant { id: hex(&random_32()), key: hex(&random_32()), epoch: 0, name: "x".into() })
            .collect();
        let json = serde_json::to_string(&bundle).unwrap();
        assert!(matches!(
            CommunityInvite::from_bundle_json(&json),
            Err(InviteError::TooManyChannels(n)) if n == MAX_BUNDLE_CHANNELS + 1
        ));
    }

    #[test]
    fn from_json_truncates_relays_to_the_community_cap() {
        let (_owner, mut bundle) = valid_bundle();
        bundle.relays = (0..MAX_COMMUNITY_RELAYS + 3).map(|i| format!("wss://r{i}.example")).collect();
        let json = serde_json::to_string(&bundle).unwrap();
        let parsed = CommunityInvite::from_bundle_json(&json).unwrap();
        assert_eq!(parsed.relays.len(), MAX_COMMUNITY_RELAYS);
    }

    #[test]
    fn unknown_bundle_fields_round_trip() {
        // Other clients' extensions (held_roots, refounder, future) survive a
        // parse → serialize cycle untouched (CORD-02 §6).
        let (_owner, bundle) = valid_bundle();
        let mut value = serde_json::to_value(&bundle).unwrap();
        let obj = value.as_object_mut().unwrap();
        obj.insert("held_roots".into(), serde_json::json!([{ "epoch": 2, "key": "ab" }]));
        obj.insert("refounder".into(), serde_json::json!("deadbeef"));
        obj.insert("future_field".into(), serde_json::json!({ "deep": [1, 2] }));
        let json = serde_json::to_string(&value).unwrap();

        let parsed = CommunityInvite::from_bundle_json(&json).unwrap();
        let out: serde_json::Value = serde_json::from_str(&serde_json::to_string(&parsed).unwrap()).unwrap();
        assert_eq!(out["held_roots"][0]["epoch"], 2);
        assert_eq!(out["refounder"], "deadbeef");
        assert_eq!(out["future_field"]["deep"][1], 2);
    }

    #[test]
    fn expiry_is_a_join_gate_not_a_render_gate() {
        let (_owner, mut bundle) = valid_bundle();
        bundle.expires_at = Some(1_000_000);
        assert!(!bundle.expired(999_999));
        assert!(bundle.expired(1_000_001));
    }

    // ── Fragment codec GOLDEN VECTORS (hand-computed base64url) ──────────────────

    #[test]
    fn fragment_golden_stock_set() {
        // [0x04 version][0x01 stock flag][token 00..0f] = 18 bytes → base64url:
        //   04 01 00 | 01 02 03 | 04 05 06 | 07 08 09 | 0a 0b 0c | 0d 0e 0f
        //   B A E A    A Q I D    B A U G    B w g J    C g s M    D Q 4 P
        let token = token16();
        let frag = encode_fragment(&token, &stock_relays()).unwrap();
        assert_eq!(frag, "BAEAAQIDBAUGBwgJCgsMDQ4P");
        let (t, relays) = decode_fragment(&frag).unwrap();
        assert_eq!(t, token);
        assert_eq!(relays, stock_relays());
    }

    #[test]
    fn fragment_golden_dictionary_id_mix() {
        // [04][00 flags][02 count][02 dict-id][04 dict-id][token] = 21 bytes:
        //   04 00 02 | 02 04 00 | 01 02 03 | 04 05 06 | 07 08 09 | 0a 0b 0c | 0d 0e 0f
        //   B A A C    A g Q A    A Q I D    B A U G    B w g J    C g s M    D Q 4 P
        let token = token16();
        let relays = vec![RELAY_DICT[1].to_string(), RELAY_DICT[3].to_string()];
        let frag = encode_fragment(&token, &relays).unwrap();
        assert_eq!(frag, "BAACAgQAAQIDBAUGBwgJCgsMDQ4P");
        let (t, out) = decode_fragment(&frag).unwrap();
        assert_eq!(t, token);
        assert_eq!(out, relays);
    }

    #[test]
    fn fragment_golden_wss_implied_literal() {
        // [04][00][01 count][00 lead=wss-implied][03 len]["x.y"=78 2e 79][token] = 24 bytes:
        //   04 00 01 | 00 03 78 | 2e 79 00 | 01 02 03 | 04 05 06 | 07 08 09 | 0a 0b 0c | 0d 0e 0f
        //   B A A B    A A N 4    L n k A    A Q I D    B A U G    B w g J    C g s M    D Q 4 P
        let token = token16();
        let relays = vec!["wss://x.y".to_string()];
        let frag = encode_fragment(&token, &relays).unwrap();
        assert_eq!(frag, "BAABAAN4LnkAAQIDBAUGBwgJCgsMDQ4P");
        let (t, out) = decode_fragment(&frag).unwrap();
        assert_eq!(t, token);
        assert_eq!(out, relays);
    }

    #[test]
    fn fragment_golden_verbatim_literal() {
        // [04][00][01][ff lead=verbatim][06 len]["ws://h"=77 73 3a 2f 2f 68][token] = 27 bytes:
        //   04 00 01 | ff 06 77 | 73 3a 2f | 2f 68 00 | 01 02 03 | 04 05 06 | 07 08 09 | 0a 0b 0c | 0d 0e 0f
        //   B A A B    _ w Z 3    c z o v    L 2 g A    A Q I D    B A U G    B w g J    C g s M    D Q 4 P
        let token = token16();
        let relays = vec!["ws://h".to_string()];
        let frag = encode_fragment(&token, &relays).unwrap();
        assert_eq!(frag, "BAAB_wZ3czovL2gAAQIDBAUGBwgJCgsMDQ4P");
        let (t, out) = decode_fragment(&frag).unwrap();
        assert_eq!(t, token);
        assert_eq!(out, relays);
    }

    #[test]
    fn fragment_rejects_wrong_version_both_directions() {
        let token = token16();
        for bad in [3u8, 5u8] {
            let mut bytes = vec![bad, FLAG_STOCK_SET];
            bytes.extend_from_slice(&token);
            let frag = crate::simd::base64::URL_SAFE_NO_PAD.encode_to_string(&bytes);
            assert!(matches!(decode_fragment(&frag), Err(InviteError::BadVersion(v)) if v == bad));
        }
    }

    #[test]
    fn fragment_rejects_trailing_bytes() {
        let token = token16();
        let mut bytes = vec![FRAGMENT_VERSION, FLAG_STOCK_SET];
        bytes.extend_from_slice(&token);
        bytes.push(0xff); // one byte past the token
        let frag = crate::simd::base64::URL_SAFE_NO_PAD.encode_to_string(&bytes);
        assert!(matches!(decode_fragment(&frag), Err(InviteError::BadFragment("trailing bytes"))));
    }

    #[test]
    fn fragment_rejects_count_over_three() {
        let token = token16();
        let mut bytes = vec![FRAGMENT_VERSION, 0x00, 0x04]; // count 4 > cap
        bytes.extend_from_slice(&[1, 2, 3, 4]);
        bytes.extend_from_slice(&token);
        let frag = crate::simd::base64::URL_SAFE_NO_PAD.encode_to_string(&bytes);
        assert!(matches!(decode_fragment(&frag), Err(InviteError::BadFragment("too many bootstrap relays"))));
    }

    #[test]
    fn fragment_skips_an_unknown_dictionary_id() {
        let token = token16();
        // count 1, dict id 200 (unknown gen-4 id) → skipped, not fatal.
        let mut bytes = vec![FRAGMENT_VERSION, 0x00, 0x01, 200];
        bytes.extend_from_slice(&token);
        let frag = crate::simd::base64::URL_SAFE_NO_PAD.encode_to_string(&bytes);
        let (t, relays) = decode_fragment(&frag).unwrap();
        assert_eq!(t, token);
        assert!(relays.is_empty());
    }

    #[test]
    fn fragment_caps_bootstrap_relays_at_three() {
        let token = token16();
        let relays: Vec<String> = (0..4).map(|i| format!("wss://r{i}.example")).collect();
        let (_t, out) = decode_fragment(&encode_fragment(&token, &relays).unwrap()).unwrap();
        assert_eq!(out.len(), MAX_BOOTSTRAP_RELAYS);
    }

    // ── 33301 bundle event ──────────────────────────────────────────────────────

    #[test]
    fn bundle_event_round_trips_live() {
        let (_owner, bundle) = valid_bundle();
        let link = Keys::generate();
        let token = random_32();
        let key = invite_bundle_key(&token[..TOKEN_LEN].try_into().unwrap());
        let event = build_bundle_event(&link, &bundle, &key).unwrap();
        assert_eq!(event.pubkey, link.public_key());

        match parse_bundle_event(&event, &link.public_key(), &key).unwrap() {
            BundleState::Live(b) => {
                assert_eq!(b.community_id, bundle.community_id);
                assert_eq!(b.name, "Test community");
            }
            BundleState::Revoked => panic!("expected Live"),
        }
    }

    #[test]
    fn revocation_reads_as_revoked() {
        let link = Keys::generate();
        let tomb = build_revocation(&link).unwrap();
        let key = invite_bundle_key(&[0u8; TOKEN_LEN]);
        assert!(matches!(parse_bundle_event(&tomb, &link.public_key(), &key), Ok(BundleState::Revoked)));
    }

    #[test]
    fn bundle_event_wrong_key_fails() {
        let (_owner, bundle) = valid_bundle();
        let link = Keys::generate();
        let key = invite_bundle_key(&[7u8; TOKEN_LEN]);
        let event = build_bundle_event(&link, &bundle, &key).unwrap();
        let wrong = invite_bundle_key(&[8u8; TOKEN_LEN]);
        assert!(parse_bundle_event(&event, &link.public_key(), &wrong).is_err());
    }

    #[test]
    fn bundle_event_from_a_different_author_is_rejected() {
        // The coordinate is the anti-squat guard; the author re-check catches a
        // relay handing back a squatter's event at the same d.
        let (_owner, bundle) = valid_bundle();
        let real = Keys::generate();
        let squatter = Keys::generate();
        let key = invite_bundle_key(&[3u8; TOKEN_LEN]);
        let event = build_bundle_event(&squatter, &bundle, &key).unwrap();
        assert!(matches!(
            parse_bundle_event(&event, &real.public_key(), &key),
            Err(InviteError::BadEvent("author is not the link signer"))
        ));
    }

    /// The fetch filters on the author alone (an empty `#d` filter is answered inconsistently by
    /// relays), so the empty `d` MUST be pinned here — otherwise the same signer's event at any
    /// other `d` would be accepted as the bundle.
    #[test]
    fn bundle_event_at_a_non_empty_d_is_rejected() {
        let (_owner, bundle) = valid_bundle();
        let link = Keys::generate();
        let key = invite_bundle_key(&[9u8; TOKEN_LEN]);
        let json = serde_json::to_string(&bundle).unwrap();
        let content = seal_bundle(&key, &json).unwrap();
        let event = EventBuilder::new(Kind::Custom(kind::INVITE_BUNDLE), content)
            .tags([Tag::identifier("elsewhere"), vsk_tag(vsk::INVITE_LIVE)])
            .finalize(&link)
            .unwrap();
        assert!(matches!(
            parse_bundle_event(&event, &link.public_key(), &key),
            Err(InviteError::BadEvent("bundle is not at the link's coordinate"))
        ));
    }

    #[test]
    fn bundle_event_with_a_tampered_signature_is_rejected() {
        let (_owner, bundle) = valid_bundle();
        let link = Keys::generate();
        let other = Keys::generate();
        let key = invite_bundle_key(&[4u8; TOKEN_LEN]);
        let event = build_bundle_event(&link, &bundle, &key).unwrap();
        // Swap the author to `other` (its signature no longer matches the id).
        let mut json: serde_json::Value = serde_json::from_str(&event.as_json()).unwrap();
        json["pubkey"] = serde_json::Value::String(other.public_key().to_hex());
        let Ok(forged) = Event::from_json(json.to_string()) else { return };
        assert!(matches!(
            parse_bundle_event(&forged, &other.public_key(), &key),
            Err(InviteError::BadEvent("signature invalid"))
        ));
    }

    // ── Invite List merge ───────────────────────────────────────────────────────

    fn entry(token: &str, community: &str) -> InviteEntry {
        InviteEntry {
            token: token.into(),
            signer_sk: "bb".repeat(32),
            community_id: community.into(),
            url: "https://x/invite/naddr1xyz#frag".into(),
            label: None,
            created_at: 1000,
            expires_at: None,
            epoch: None,
            extra: Default::default(),
        }
    }

    #[test]
    fn invite_list_merge_entries_immutable_tombstone_wins_terminally() {
        let e = entry(&"aa".repeat(16), &"cc".repeat(32));
        let a = merge_invite_lists(InviteList::default(), InviteList { entries: vec![e.clone()], ..Default::default() });
        assert_eq!(a.entries.len(), 1);

        // Re-merging a mutated entry under the same token can't change it.
        let mut mutated = e.clone();
        mutated.label = Some("changed".into());
        let still = merge_invite_lists(a.clone(), InviteList { entries: vec![mutated], ..Default::default() });
        assert_eq!(still.entries[0].label, None);

        // Tombstone beats the entry.
        let tomb = InviteTombstone::of(&e);
        let b = merge_invite_lists(a, InviteList { tombstones: vec![tomb], ..Default::default() });
        assert!(b.entries.is_empty());
        assert_eq!(b.tombstones.len(), 1);

        // A stale device re-merging the entry can't resurrect the revoked link.
        let c = merge_invite_lists(b, InviteList { entries: vec![e], ..Default::default() });
        assert!(c.entries.is_empty());
    }

    #[test]
    fn invite_list_tombstones_union() {
        let t1 = InviteTombstone { token: "11".repeat(16), community_id: "aa".repeat(32), expires_at: None, extra: Default::default() };
        let t2 = InviteTombstone { token: "22".repeat(16), community_id: "bb".repeat(32), expires_at: None, extra: Default::default() };
        let merged = merge_invite_lists(
            InviteList { tombstones: vec![t1], ..Default::default() },
            InviteList { tombstones: vec![t2], ..Default::default() },
        );
        assert_eq!(merged.tombstones.len(), 2);
    }

    #[test]
    fn invite_list_unknown_fields_round_trip() {
        let wire = r#"{"entries":[],"tombstones":[],"schema":"future","note":{"x":1}}"#;
        let list: InviteList = serde_json::from_str(wire).unwrap();
        let out: serde_json::Value = serde_json::from_str(&serde_json::to_string(&list).unwrap()).unwrap();
        assert_eq!(out["schema"], "future");
        assert_eq!(out["note"]["x"], 1);
    }

    // ── Direct invite ───────────────────────────────────────────────────────────

    #[test]
    fn direct_invite_round_trips_to_inviter_and_bundle() {
        let inviter = Keys::generate();
        let recipient = Keys::generate();
        let (_owner, bundle) = valid_bundle();

        let wrap = build_direct_invite(&inviter, &recipient.public_key(), &bundle).unwrap();
        assert_eq!(wrap.kind, Kind::GiftWrap);
        assert_ne!(wrap.pubkey, inviter.public_key(), "wrap author is ephemeral");
        assert!(wrap.tags.iter().any(|t| {
            let s = t.as_slice();
            s.len() >= 2 && s[0] == "k" && s[1] == kind::DIRECT_INVITE.to_string()
        }));

        let (sender, out) = unwrap_direct_invite(&wrap, &recipient).unwrap();
        assert_eq!(sender, inviter.public_key());
        assert_eq!(out.community_id, bundle.community_id);
        assert_eq!(out.name, "Test community");
    }

    #[test]
    fn direct_invite_rejects_a_seal_claiming_a_false_inviter() {
        // The verify Armada skips: a seal whose pubkey was swapped to Y but signed
        // by X has an invalid signature — the Schnorr check must catch it.
        let inviter = Keys::generate();
        let claimed = Keys::generate();
        let recipient = Keys::generate();
        let (_owner, bundle) = valid_bundle();

        // Build a normal invite, then rebuild the seal with a swapped pubkey.
        let wrap = build_direct_invite(&inviter, &recipient.public_key(), &bundle).unwrap();
        let seal_json = nip44::decrypt(recipient.secret_key(), &wrap.pubkey, &wrap.content).unwrap();
        let mut seal_val: serde_json::Value = serde_json::from_str(&seal_json).unwrap();
        seal_val["pubkey"] = serde_json::Value::String(claimed.public_key().to_hex());
        // Re-wrap the forged seal to the recipient under a fresh ephemeral key.
        let ephemeral = Keys::generate();
        let wrap_ct =
            nip44::encrypt(ephemeral.secret_key(), &recipient.public_key(), seal_val.to_string(), nip44::Version::default())
                .unwrap();
        let forged = EventBuilder::new(Kind::GiftWrap, wrap_ct)
            .tags([Tag::public_key(recipient.public_key())])
            .finalize(&ephemeral)
            .unwrap();
        assert!(unwrap_direct_invite(&forged, &recipient).is_err());
    }

    #[test]
    fn direct_invite_rejects_a_non_invite_rumor_kind() {
        let inviter = Keys::generate();
        let recipient = Keys::generate();
        let (_owner, bundle) = valid_bundle();
        let json = serde_json::to_string(&bundle).unwrap();

        // Hand-build the shape with a kind-9 rumor instead of 3313.
        let mut rumor = EventBuilder::new(Kind::Custom(9), json)
            .custom_created_at(Timestamp::now())
            .finalize_unsigned_with_id(inviter.public_key());
        rumor.ensure_id();
        let seal_ct =
            nip44::encrypt(inviter.secret_key(), &recipient.public_key(), rumor.as_json(), nip44::Version::default()).unwrap();
        let seal = EventBuilder::new(Kind::Seal, seal_ct).finalize(&inviter).unwrap();
        let ephemeral = Keys::generate();
        let wrap_ct =
            nip44::encrypt(ephemeral.secret_key(), &recipient.public_key(), seal.as_json(), nip44::Version::default()).unwrap();
        let wrap = EventBuilder::new(Kind::GiftWrap, wrap_ct)
            .tags([Tag::public_key(recipient.public_key())])
            .finalize(&ephemeral)
            .unwrap();
        assert!(matches!(
            unwrap_direct_invite(&wrap, &recipient),
            Err(InviteError::BadEvent("rumor is not a direct invite"))
        ));
    }

    #[test]
    fn direct_invite_stamps_nip40_expiration_in_seconds() {
        let inviter = Keys::generate();
        let recipient = Keys::generate();
        let (_owner, mut bundle) = valid_bundle();
        let expires_ms = 1_735_689_600_000u64;
        bundle.expires_at = Some(expires_ms);

        let wrap = build_direct_invite(&inviter, &recipient.public_key(), &bundle).unwrap();
        let exp = wrap.tags.iter().find_map(|t| {
            let s = t.as_slice();
            (s.len() >= 2 && s[0] == "expiration").then(|| s[1].clone())
        });
        assert_eq!(exp, Some((expires_ms / 1000).to_string()));
    }

    #[test]
    fn direct_invite_rejects_a_forged_owner_bundle() {
        let inviter = Keys::generate();
        let recipient = Keys::generate();
        let (_owner, mut bundle) = valid_bundle();
        bundle.owner = hex(&Keys::generate().public_key().to_bytes()); // forged
        let wrap = build_direct_invite(&inviter, &recipient.public_key(), &bundle).unwrap();
        assert!(matches!(unwrap_direct_invite(&wrap, &recipient), Err(InviteError::OwnerMismatch)));
    }

    // ── Links ───────────────────────────────────────────────────────────────────

    #[test]
    fn invite_link_round_trips_full_url_and_bare_form() {
        let link = Keys::generate();
        let token = token16();
        let relays = vec!["wss://a.example".to_string()];
        let url = build_invite_url("https://vectorapp.io", &link.public_key(), &token, &relays).unwrap();
        assert!(url.contains("/invite/naddr1"));

        let parsed = parse_invite_link(&url).unwrap();
        assert_eq!(parsed.link_signer, link.public_key());
        assert_eq!(parsed.token, token);
        assert_eq!(parsed.bootstrap_relays, relays);

        let bare = format!("{}#{}", parsed.naddr, url.split('#').nth(1).unwrap());
        assert_eq!(parse_invite_link(&bare).unwrap().link_signer, link.public_key());
    }

    #[test]
    fn invite_link_rejects_non_invites() {
        assert!(parse_invite_link("hello world").is_err());
        assert!(parse_invite_link("wss://relay.example.com").is_err());
        assert!(parse_invite_link("https://x/invite/#frag").is_err());
    }

    #[test]
    fn v2_parser_rejects_a_v1_style_url_no_cross_protocol_confusion() {
        // A legacy-format `…/invite#<base64url>` URL (no naddr segment in the
        // path) must never parse: the v2 parser fails at the naddr step.
        let v1_url = "https://vectorapp.io/invite#AmR1bW15djFmcmFnbWVudA";
        assert!(parse_invite_link(v1_url).is_err(), "v2 must reject a v1-format invite URL");
        // With a trailing slash it is likewise not a valid v2 naddr.
        assert!(parse_invite_link("https://vectorapp.io/invite/#AmR1bW15").is_err());
        // Sanity: a real v2 link still parses (bare naddr#fragment form).
        let token = [0x07u8; TOKEN_LEN];
        let signer = Keys::generate();
        let naddr = bundle_naddr(&signer.public_key()).unwrap();
        let frag = encode_fragment(&token, &[]).unwrap();
        assert!(parse_invite_link(&format!("{naddr}#{frag}")).is_ok());
    }

    // ── Registry ────────────────────────────────────────────────────────────────

    #[test]
    fn registry_content_round_trips_and_leaks_no_secrets() {
        let a = Keys::generate();
        let b = Keys::generate();
        let content = build_registry_content(&[a.public_key(), b.public_key()]);

        // Coordinates only: exactly the two pubkey hexes, nothing else.
        let arr: Vec<String> = serde_json::from_str(&content).unwrap();
        assert_eq!(arr, vec![a.public_key().to_hex(), b.public_key().to_hex()]);
        // No token / url / secret ever rides the member-facing Registry.
        assert!(!content.contains("invite"));
        assert!(!content.contains("token"));
        assert!(!content.contains("://"));

        let back = parse_registry_content(&content).unwrap();
        assert_eq!(back, vec![a.public_key(), b.public_key()]);
    }
}

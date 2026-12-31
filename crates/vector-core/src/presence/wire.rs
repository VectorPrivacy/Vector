//! What presence looks like on the wire: the sealed slot (kind 30316), the grant that hands a
//! viewer a [`ViewKey`], the re-seed envelope, and the Community card.

use nostr_sdk::prelude::nip44::v2::ConversationKey;
use nostr_sdk::prelude::*;

use crate::event_ext::FinalizeOnClock;
use serde::{Deserialize, Serialize};

use super::keys::{self, ViewKey};

pub const KIND: u16 = 30316;
/// A slot lives this long past its last heartbeat.
pub const EXPIRY_SECS: u64 = 12 * 60;
/// How long a slot replaced on the way out (quit, Invisible, re-seed) stays readable.
pub const GONE_SECS: u64 = 30;
/// Content past this is dropped before it is decrypted.
pub const MAX_CONTENT_B64: usize = 2048 * 4 / 3 + 200;
pub const MAX_PLAINTEXT: usize = 2048;
pub const OVER_CAP: &str = "presence content over 2 KB";
pub const TEXT_CAP: usize = 64;
const MUSIC_CAP: usize = 128;
/// The largest party a game may claim.
const MAX_PARTY: u32 = 1000;
/// Timestamps (ms) past 2100 are nonsense.
const LATEST_MS: u64 = 4_102_444_800_000;
pub const RESEED_D: &str = "reseed";
pub const CARD_D: &str = "card";
/// The one slot an account shows its audiences, whichever of its devices publishes it.
pub const ACCOUNT_D: &str = "main";
/// The d=vector app-data rumor's content `type` for a contact grant.
pub const GRANT_TYPE: &str = "presence-grant";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, PartialOrd, Ord, Hash)]
#[serde(rename_all = "lowercase")]
pub enum St {
    Online,
    Idle,
    Dnd,
}

impl St {
    pub fn as_str(self) -> &'static str {
        match self {
            St::Online => "online",
            St::Idle => "idle",
            St::Dnd => "dnd",
        }
    }

    /// DND wins, then online, then idle.
    pub fn rank(self) -> u8 {
        match self {
            St::Dnd => 3,
            St::Online => 2,
            St::Idle => 1,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Art {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub th: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The file playing, by its SHA-256 (a chat attachment's id): a viewer who holds the same
    /// file draws its own cover from it. Nothing of the image itself is sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Activity {
    Playing {
        name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        app: Option<String>,
        /// The Vector App Store listing it came from: viewers show the listing's own name and
        /// icon, and open its page.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        store: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        details: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        state: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        start: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        end: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        party: Option<[u32; 2]>,
        /// `H(instance topic, e)`: a viewer who holds the instance matches it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        loc: Option<String>,
        /// For a Mini App: `members` (the app asks; others may ask to join), `shared` (a
        /// multiplayer game, joinable only by whoever holds its instance) or `public`. `steam` for
        /// Steam's own Join (needs `sid`); absent is not joinable.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        join: Option<String>,
        /// A Steam game, by AppID: viewers name it, draw it and link it from this number alone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        steam: Option<u32>,
        /// The player's SteamID64, only when they chose to be joinable on Steam.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        sid: Option<String>,
    },
    Listening {
        title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        artist: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        album: Option<String>,
        #[serde(default)]
        dur: u64,
        /// Wall clock (ms) at which the track stood at `pos`.
        #[serde(default)]
        anchor: u64,
        #[serde(default)]
        pos: u64,
        #[serde(default)]
        paused: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        art: Option<Art>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        src: Option<String>,
        /// The player, by the app id its OS reports.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        player: Option<String>,
        /// The track's page on a streaming service ([`super::music::canonical_link`]).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        link: Option<String>,
    },
}

impl Activity {
    pub fn kind(&self) -> &'static str {
        match self {
            Activity::Playing { .. } => "playing",
            Activity::Listening { .. } => "listening",
        }
    }

    /// Plain text only: control characters and line breaks out, each field capped.
    pub fn sanitized(mut self) -> Option<Activity> {
        match &mut self {
            Activity::Playing { name, app, store, details, state, start, end, party, loc, join, steam, sid } => {
                *name = clean(name, TEXT_CAP);
                *details = details.as_deref().map(|s| clean(s, TEXT_CAP)).filter(|s| !s.is_empty());
                *state = state.as_deref().map(|s| clean(s, TEXT_CAP)).filter(|s| !s.is_empty());
                *app = app.as_deref().map(|s| clean(s, 80));
                *store = store.as_deref().map(|s| clean(s, 80)).filter(|s| !s.is_empty());
                *loc = loc.as_deref().map(|s| clean(s, 64));
                *steam = steam.filter(|a| super::steam::app_ok(*a));
                *sid = sid.as_deref().and_then(super::steam::sid_ok).filter(|_| steam.is_some());
                let joinable = match join.as_deref() {
                    Some("members" | "public" | "shared") => steam.is_none(),
                    Some("steam") => sid.is_some(),
                    _ => false,
                };
                if !joinable {
                    *join = None;
                }
                *party = party.filter(|[n, max]| (1..=MAX_PARTY).contains(max) && n <= max);
                *start = start.filter(|t| *t <= LATEST_MS);
                *end = end.filter(|t| *t <= LATEST_MS && start.is_none_or(|s| *t >= s));
                (!name.is_empty()).then_some(())?;
            }
            Activity::Listening { title, artist, album, src, player, art, dur, anchor, pos, link, .. } => {
                // A day-long "track" or a clock past 2100 is noise, not music.
                *dur = (*dur).min(24 * 3_600_000);
                *anchor = (*anchor).min(LATEST_MS);
                if *dur > 0 {
                    *pos = (*pos).min(*dur);
                }
                *title = clean(title, MUSIC_CAP);
                *artist = artist.as_deref().map(|s| clean(s, MUSIC_CAP)).filter(|s| !s.is_empty());
                *album = album.as_deref().map(|s| clean(s, MUSIC_CAP)).filter(|s| !s.is_empty());
                *src = src.as_deref().map(|s| clean(s, 24));
                *player = player.as_deref().map(|s| clean(s, 96));
                *link = link.as_deref().and_then(super::music::canonical_link);
                if let Some(a) = art.as_mut() {
                    a.th = a.th.as_deref().map(|s| clean(s, 64));
                    a.url = a.url.as_deref().and_then(super::music::art_ok);
                    a.file = a.file.take().filter(|f| f.len() == 64 && f.bytes().all(|b| b.is_ascii_hexdigit()));
                }
                (!title.is_empty()).then_some(())?;
            }
        }
        Some(self)
    }

    /// Where a track stands at `now_ms`: frozen when paused, clamped to its length.
    pub fn position_ms(&self, now_ms: u64) -> Option<u64> {
        match self {
            Activity::Listening { dur, anchor, pos, paused, .. } => {
                let at = if *paused { *pos } else { pos.saturating_add(now_ms.saturating_sub(*anchor)) };
                Some(if *dur > 0 { at.min(*dur) } else { at })
            }
            _ => None,
        }
    }
}

/// Strips control characters and bidi overrides, collapses whitespace, and caps by characters.
pub fn clean(s: &str, cap: usize) -> String {
    let mut out = String::with_capacity(s.len().min(cap * 4));
    let mut space = false;
    for ch in s.chars() {
        if ch.is_control() || matches!(ch, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}') {
            space = !out.is_empty();
            continue;
        }
        if ch.is_whitespace() {
            space = !out.is_empty();
            continue;
        }
        if space {
            out.push(' ');
            space = false;
        }
        out.push(ch);
        if out.chars().count() >= cap {
            break;
        }
    }
    out
}

/// A slot's decrypted content.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Content {
    #[serde(default = "one")]
    pub v: u8,
    /// Absent on a delegate's slot: it never makes anyone look online.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub st: Option<St>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dev: Option<String>,
    /// Every kind of device the account is live on, when one slot speaks for several.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub devs: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<u64>,
    /// `H(channel_id, e)` of the voice channel this device is in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub act: Vec<Activity>,
    /// In a one-to-one call: never with whom.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub call: bool,
    /// The device went offline: a clean quit, Invisible, or a retired key.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    /// With `off`: this key was retired for a new generation, so a viewer holding it from a
    /// Community card fetches the card again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rk: bool,
    /// The custom status line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub txt: Option<String>,
    /// `[shortcode, url]` for each custom emoji in `txt`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub emo: Vec<[String; 2]>,
}

/// The custom status line's cap, in characters.
pub const STATUS_TEXT_CAP: usize = 120;
const MAX_EMO: usize = 8;

/// The emoji a status line keeps: well-formed, https, and named in `txt`.
pub fn status_emoji(txt: &str, emo: impl IntoIterator<Item = [String; 2]>) -> Vec<[String; 2]> {
    let mut out: Vec<[String; 2]> = Vec::new();
    for [code, url] in emo {
        let code_ok = !code.is_empty() && code.len() <= 64 && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
        let url_ok = url.len() <= 512 && url.starts_with("https://") && !url.chars().any(|c| c.is_whitespace() || c.is_control());
        if code_ok && url_ok && txt.contains(&format!(":{code}:")) && !out.iter().any(|[c, _]| *c == code) {
            out.push([code, url]);
            if out.len() == MAX_EMO {
                break;
            }
        }
    }
    out
}

fn one() -> u8 {
    1
}

impl Content {
    pub fn parse(bytes: &[u8]) -> Option<Content> {
        if bytes.len() > MAX_PLAINTEXT {
            return None;
        }
        let mut c: Content = serde_json::from_slice(bytes).ok()?;
        c.act = std::mem::take(&mut c.act).into_iter().take(4).filter_map(Activity::sanitized).collect();
        c.dev = c.dev.map(|d| clean(&d, 12));
        c.devs = std::mem::take(&mut c.devs).into_iter().take(4).map(|d| clean(&d, 12)).collect();
        c.voice = c.voice.map(|v| clean(&v, 64));
        c.txt = c.txt.map(|t| clean(&t, STATUS_TEXT_CAP)).filter(|t| !t.is_empty());
        c.emo = match c.txt.as_deref() {
            Some(t) => status_emoji(t, std::mem::take(&mut c.emo)),
            None => Vec::new(),
        };
        Some(c)
    }
}

/// Seal `content` under `ck` as base64 NIP-44 v2.
pub fn seal(ck: &ConversationKey, plaintext: &[u8]) -> Result<String, String> {
    let nonce: [u8; 32] = rand::Rng::gen(&mut rand::rngs::OsRng);
    let payload = crate::crypto::nip44::encrypt_with_nonce(ck, plaintext, nonce).map_err(|e| e.to_string())?;
    Ok(crate::simd::base64::STANDARD.encode_to_string(&payload))
}

pub fn open(ck: &ConversationKey, b64: &str) -> Option<Vec<u8>> {
    if b64.len() > MAX_CONTENT_B64 * 40 {
        return None;
    }
    let payload = crate::simd::base64::STANDARD.decode_to_vec(b64).ok()?;
    let plain = crate::crypto::nip44::decrypt(ck, payload).ok()?;
    Some(plain)
}

/// A slot event for day `day`, signed by that day's key.
pub fn slot_event(
    keys: &Keys,
    view: &ViewKey,
    day: u64,
    slot: &str,
    n: u64,
    content: &Content,
    now_secs: u64,
    ttl_secs: u64,
) -> Result<Event, String> {
    let json = serde_json::to_vec(content).map_err(|e| e.to_string())?;
    if json.len() > MAX_PLAINTEXT {
        return Err(OVER_CAP.into());
    }
    let sealed = seal(&view.content_key(day), &json)?;
    EventBuilder::new(Kind::Custom(KIND), sealed)
        .tag(Tag::identifier(slot))
        .tag(Tag::expiration(Timestamp::from_secs(now_secs + ttl_secs)))
        .tag(Tag::custom("n", [n.to_string()]))
        .custom_created_at(Timestamp::from_secs(now_secs))
        .finalize_on_clock(keys)
        .map_err(|e| e.to_string())
}

pub fn tag_value<'a>(event: &'a Event, name: &str) -> Option<&'a str> {
    event.tags.iter().find_map(|t| {
        let s = t.as_slice();
        (s.first().map(String::as_str) == Some(name)).then(|| s.get(1).map(String::as_str)).flatten()
    })
}

pub fn expiration(event: &Event) -> Option<u64> {
    tag_value(event, "expiration")?.parse().ok()
}

/// A slot's `n`: its content's hash, so any of the account's devices publishing the same state
/// sends the same `n`, and viewers skip it as a heartbeat.
pub fn content_n(content: &Content) -> u64 {
    use sha2::Digest;
    let json = serde_json::to_vec(content).unwrap_or_default();
    let h = sha2::Sha256::digest(&json);
    // Kept under 2^53 so any JSON reader holds it exactly.
    u64::from_be_bytes(h[..8].try_into().unwrap_or_default()) >> 11
}

pub fn counter(event: &Event) -> u64 {
    tag_value(event, "n").and_then(|n| n.parse().ok()).unwrap_or(0)
}

// ============================================================================
// Grants
// ============================================================================

/// A viewer's hold on one publisher's audience.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Grant {
    pub aud: keys::Audience,
    pub gen: u32,
    /// `ViewKey` as hex.
    pub key: String,
    #[serde(default)]
    pub relays: Vec<String>,
}

impl Grant {
    pub fn view(&self) -> Option<ViewKey> {
        ViewKey::from_hex(&self.key)
    }

    pub fn sanitized(mut self) -> Option<Grant> {
        self.view()?;
        self.relays.retain(|r| (r.starts_with("wss://") || r.starts_with("ws://")) && r.len() <= 256);
        self.relays.truncate(3);
        Some(self)
    }
}

#[derive(Serialize, Deserialize)]
struct GrantDoc {
    #[serde(rename = "type")]
    ty: String,
    v: u8,
    #[serde(flatten)]
    grant: Grant,
}

/// The d=vector app-data rumor's content for a contact grant.
pub fn grant_content(grant: &Grant) -> String {
    serde_json::to_string(&GrantDoc { ty: GRANT_TYPE.into(), v: 1, grant: grant.clone() }).unwrap_or_default()
}

/// A contact grant from an app-data rumor's content, if that is what it is.
pub fn parse_grant(content: &str) -> Option<Grant> {
    if !content.starts_with('{') || content.len() > 4096 {
        return None;
    }
    let doc: GrantDoc = serde_json::from_str(content).ok()?;
    (doc.ty == GRANT_TYPE && doc.v == 1).then_some(doc.grant)?.sanitized()
}

// ============================================================================
// The re-seed envelope
// ============================================================================

const ENTRY_LEN: usize = 8 + 65 + 16;
/// Entries per envelope: under the 64 KB event cap common on strfry relays once base64'd.
pub const ENTRIES_PER_ENVELOPE: usize = 448;
const PAD_TO: usize = 64;

/// Seal one remaining contact's new view key under their conversation key.
pub fn reseed_entry(ck: &ConversationKey, generation: u32, old: &ViewKey, new: &ViewKey) -> [u8; ENTRY_LEN] {
    let (idx, key, nonce) = keys::reseed_entry_keys(ck, generation, old);
    let mut buf = new.to_bytes();
    let tag = crate::crypto::chachapoly::ChaCha20Poly1305::new(&key)
        .seal_in_place(&nonce, &idx, &mut buf)
        .expect("65 bytes is in range");
    let mut out = [0u8; ENTRY_LEN];
    out[..8].copy_from_slice(&idx);
    out[8..73].copy_from_slice(&buf);
    out[73..].copy_from_slice(&tag);
    out
}

/// Envelope bodies for `entries`, each padded with random entries to a multiple of 64 so the
/// relays can't count the contacts, and split to stay under the event size cap.
pub fn reseed_bodies(mut entries: Vec<[u8; ENTRY_LEN]>, generation: u32) -> Vec<String> {
    use rand::seq::SliceRandom;
    entries.shuffle(&mut rand::rngs::OsRng);
    let mut out = Vec::new();
    let chunks: Vec<_> = if entries.is_empty() { vec![Vec::new()] } else { entries.chunks(ENTRIES_PER_ENVELOPE).map(<[_]>::to_vec).collect() };
    for chunk in chunks {
        let padded = chunk.len().div_ceil(PAD_TO).max(1) * PAD_TO;
        let mut bytes = Vec::with_capacity(4 + padded * ENTRY_LEN);
        bytes.extend_from_slice(&generation.to_be_bytes());
        for e in &chunk {
            bytes.extend_from_slice(e);
        }
        for _ in chunk.len()..padded {
            let mut junk = [0u8; ENTRY_LEN];
            rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut junk);
            bytes.extend_from_slice(&junk);
        }
        out.push(crate::simd::base64::STANDARD.encode_to_string(&bytes));
    }
    out
}

/// This viewer's new key in an envelope body, if it holds an entry.
pub fn reseed_find(body: &str, ck: &ConversationKey, old: &ViewKey) -> Option<(u32, ViewKey)> {
    if body.len() > 96 * 1024 {
        return None;
    }
    let bytes = crate::simd::base64::STANDARD.decode_to_vec(body).ok()?;
    let generation = u32::from_be_bytes(bytes.get(..4)?.try_into().ok()?);
    let (idx, key, nonce) = keys::reseed_entry_keys(ck, generation, old);
    for e in bytes[4..].chunks_exact(ENTRY_LEN) {
        if e[..8] != idx {
            continue;
        }
        let mut buf: [u8; 65] = e[8..73].try_into().ok()?;
        let tag: [u8; 16] = e[73..].try_into().ok()?;
        crate::crypto::chachapoly::ChaCha20Poly1305::new(&key)
            .open_in_place(&nonce, &idx, &mut buf, &tag)
            .ok()?;
        return Some((generation, ViewKey::from_bytes(&buf)?));
    }
    None
}

// ============================================================================
// Restricted Community cards
// ============================================================================

const RCARD_HEAD: usize = 1 + 1 + 4 + 16;
/// Entries per restricted card event: under the 64 KB event cap once sealed and base64'd twice.
pub const RCARD_ENTRIES_PER_EVENT: usize = 384;
/// Entries are padded to a multiple of this, so members can't count who has no entry.
const RCARD_PAD_TO: usize = 8;

/// The plaintext of one restricted card event: a header, then one entry per member it grants,
/// each `idx(8) ‖ ChaCha20-Poly1305(view key)` under that member's conversation key.
pub fn rcard_body(cid: &str, dot: bool, generation: u32, view: &ViewKey, relays: &[String], members: &[ConversationKey]) -> Vec<u8> {
    use rand::seq::SliceRandom;
    let salt: [u8; 16] = rand::Rng::gen(&mut rand::rngs::OsRng);
    let padded = members.len().div_ceil(RCARD_PAD_TO).max(1) * RCARD_PAD_TO;
    let mut entries: Vec<[u8; ENTRY_LEN]> = Vec::with_capacity(padded);
    for ck in members {
        let (idx, key, nonce) = keys::rcard_entry_keys(ck, cid, generation, &salt);
        let mut buf = view.to_bytes();
        let tag = crate::crypto::chachapoly::ChaCha20Poly1305::new(&key)
            .seal_in_place(&nonce, &idx, &mut buf)
            .expect("65 bytes is in range");
        let mut e = [0u8; ENTRY_LEN];
        e[..8].copy_from_slice(&idx);
        e[8..73].copy_from_slice(&buf);
        e[73..].copy_from_slice(&tag);
        entries.push(e);
    }
    for _ in members.len()..padded {
        let mut junk = [0u8; ENTRY_LEN];
        rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut junk);
        entries.push(junk);
    }
    entries.shuffle(&mut rand::rngs::OsRng);
    let mut out = Vec::with_capacity(RCARD_HEAD + padded * ENTRY_LEN);
    out.push(1);
    out.push(u8::from(dot));
    out.extend_from_slice(&generation.to_be_bytes());
    out.extend_from_slice(&salt);
    let relays = serde_json::to_vec(&relays.iter().take(3).collect::<Vec<_>>()).unwrap_or_default();
    out.extend_from_slice(&(relays.len() as u16).to_be_bytes());
    out.extend_from_slice(&relays);
    for e in &entries {
        out.extend_from_slice(e);
    }
    out
}

/// What a viewer finds for itself on a restricted card.
#[derive(Debug, PartialEq, Eq)]
pub struct RcardGrant {
    pub dot: bool,
    pub generation: u32,
    pub key: ViewKey,
    pub relays: Vec<String>,
}

/// This viewer's grant on a restricted card body, if it holds an entry.
pub fn rcard_find(body: &[u8], ck: &ConversationKey, cid: &str) -> Option<RcardGrant> {
    if body.len() < RCARD_HEAD + 2 || body[0] != 1 || body[1] > 1 {
        return None;
    }
    let dot = body[1] == 1;
    let generation = u32::from_be_bytes(body[2..6].try_into().ok()?);
    let salt: [u8; 16] = body[6..RCARD_HEAD].try_into().ok()?;
    let rlen = u16::from_be_bytes(body[RCARD_HEAD..RCARD_HEAD + 2].try_into().ok()?) as usize;
    let entries_at = RCARD_HEAD + 2 + rlen;
    let relays: Vec<String> = serde_json::from_slice(body.get(RCARD_HEAD + 2..entries_at)?).ok()?;
    let (idx, key, nonce) = keys::rcard_entry_keys(ck, cid, generation, &salt);
    let e = body[entries_at..].chunks_exact(ENTRY_LEN).find(|e| e[..8] == idx)?;
    let mut buf: [u8; 65] = e[8..73].try_into().ok()?;
    let tag: [u8; 16] = e[73..].try_into().ok()?;
    crate::crypto::chachapoly::ChaCha20Poly1305::new(&key).open_in_place(&nonce, &idx, &mut buf, &tag).ok()?;
    Some(RcardGrant { dot, generation, key: ViewKey::from_bytes(&buf)?, relays })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presence::keys::{Audience, Root};

    #[test]
    fn a_track_names_its_file_only_by_hash() {
        let track = |file: &str| Activity::Listening {
            title: "Song".into(),
            artist: None,
            album: None,
            dur: 1,
            anchor: 0,
            pos: 0,
            paused: false,
            art: Some(Art { th: None, url: None, file: Some(file.into()) }),
            src: None,
            player: None,
            link: None,
        };
        let file_of = |a: Activity| match a {
            Activity::Listening { art, .. } => art.and_then(|a| a.file),
            _ => None,
        };
        assert!(file_of(track(&"ab".repeat(32)).sanitized().unwrap()).is_some());
        assert!(file_of(track("../../etc/passwd").sanitized().unwrap()).is_none());
        assert!(file_of(track(&"zz".repeat(32)).sanitized().unwrap()).is_none());
    }

    #[test]
    fn a_track_carries_only_service_links_and_covers() {
        let track = |link: &str, url: &str| Activity::Listening {
            title: "Song".into(),
            artist: None,
            album: None,
            dur: 1,
            anchor: 0,
            pos: 0,
            paused: false,
            art: Some(Art { th: None, url: Some(url.into()), file: None }),
            src: None,
            player: None,
            link: Some(link.into()),
        };
        let refs = |a: Activity| match a {
            Activity::Listening { art, link, .. } => (link, art.and_then(|a| a.url)),
            _ => (None, None),
        };
        let (link, url) = refs(track("https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT?si=x", "https://i.scdn.co/image/ab67").sanitized().unwrap());
        assert_eq!(link.as_deref(), Some("https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT"));
        assert_eq!(url.as_deref(), Some("https://i.scdn.co/image/ab67"));
        assert_eq!(refs(track("https://evil.example/track/1", "https://evil.example/a.jpg").sanitized().unwrap()), (None, None));
    }

    #[test]
    fn slots_seal_and_open_for_the_day() {
        let seed = Root::generate().seed(Audience::Contacts, 0);
        let view = seed.view();
        let content = Content {
            v: 1,
            st: Some(St::Dnd),
            dev: Some("desktop".into()),
            act: vec![Activity::Playing {
                name: "Chess".into(),
                app: None,
                store: None,
                details: Some("Ranked".into()),
                state: None,
                start: Some(1),
                end: None,
                party: Some([2, 4]),
                loc: None,
                join: Some("members".into()),
                steam: None,
                sid: None,
            }],
            ..Default::default()
        };
        let ev = slot_event(&seed.day_keys(9), &view, 9, "slot1", 3, &content, 1_000, EXPIRY_SECS).unwrap();
        assert_eq!(ev.pubkey, view.pubkey(9));
        assert!(ev.verify().is_ok());
        assert_eq!(counter(&ev), 3);
        assert_eq!(expiration(&ev), Some(1_000 + EXPIRY_SECS));
        let plain = open(&view.content_key(9), &ev.content).unwrap();
        assert_eq!(Content::parse(&plain), Some(content));
        assert!(open(&view.content_key(10), &ev.content).is_none(), "another day's key can't read it");
    }

    #[test]
    fn activity_text_is_plain_and_capped() {
        let a = Activity::Playing {
            name: "Chess\u{202E}\n  evil".into(),
            app: None,
            store: None,
            details: Some("x".repeat(500)),
            state: Some("\u{7}".into()),
            start: None,
            end: None,
            party: None,
            loc: None,
            join: Some("everyone".into()),
            steam: None,
            sid: None,
        }
        .sanitized()
        .unwrap();
        let Activity::Playing { name, details, state, join, .. } = a else { panic!() };
        assert_eq!(name, "Chess evil");
        assert_eq!(details.unwrap().chars().count(), TEXT_CAP);
        assert_eq!(state, None);
        assert_eq!(join, None);
    }

    #[test]
    fn listening_position_runs_and_freezes() {
        let mut a = Activity::Listening {
            title: "T".into(),
            artist: None,
            album: None,
            dur: 10_000,
            anchor: 1_000,
            pos: 2_000,
            paused: false,
            art: None,
            src: None,
            player: None,
            link: None,
        };
        assert_eq!(a.position_ms(4_000), Some(5_000));
        assert_eq!(a.position_ms(99_000), Some(10_000));
        if let Activity::Listening { paused, .. } = &mut a {
            *paused = true;
        }
        assert_eq!(a.position_ms(99_000), Some(2_000));
    }

    #[test]
    fn grants_round_trip_and_ignore_other_app_data() {
        let g = Grant { aud: Audience::Contacts, gen: 2, key: Root::generate().seed(Audience::Contacts, 2).view().to_hex(), relays: vec!["wss://a".into(), "https://no".into()] };
        let parsed = parse_grant(&grant_content(&g)).unwrap();
        assert_eq!(parsed.gen, 2);
        assert_eq!(parsed.relays, vec!["wss://a".to_string()]);
        assert!(parse_grant("typing").is_none());
        assert!(parse_grant(r#"{"type":"wallpaper"}"#).is_none());
    }

    #[test]
    fn reseed_envelopes_reach_only_their_entries() {
        let me = Keys::generate();
        let friends: Vec<Keys> = (0..500).map(|_| Keys::generate()).collect();
        let cut = Keys::generate();
        let root = Root::generate();
        let (old, new) = (root.seed(Audience::Contacts, 4).view(), root.seed(Audience::Contacts, 5).view());
        let other = Root::generate().seed(Audience::Contacts, 4).view();
        let entries = friends
            .iter()
            .map(|f| reseed_entry(&keys::conversation_key(me.secret_key(), &f.public_key()).unwrap(), 5, &old, &new))
            .collect();
        let bodies = reseed_bodies(entries, 5);
        assert_eq!(bodies.len(), 2, "split past one envelope");
        assert!(bodies.iter().all(|b| b.len() < 60 * 1024));
        for f in friends.iter().step_by(97) {
            let ck = keys::conversation_key(f.secret_key(), &me.public_key()).unwrap();
            let found = bodies.iter().find_map(|b| reseed_find(b, &ck, &old));
            assert_eq!(found, Some((5, new.clone())));
            assert!(bodies.iter().all(|b| reseed_find(b, &ck, &other).is_none()), "only the old key opens an entry");
        }
        let ck = keys::conversation_key(cut.secret_key(), &me.public_key()).unwrap();
        assert!(bodies.iter().all(|b| reseed_find(b, &ck, &old).is_none()));
    }

    #[test]
    fn a_retired_key_says_so_and_old_slots_still_parse() {
        let c = Content { v: 1, off: true, rk: true, ..Default::default() };
        let back = Content::parse(&serde_json::to_vec(&c).unwrap()).unwrap();
        assert!(back.off && back.rk);
        assert!(!Content::parse(br#"{"v":1,"off":true}"#).unwrap().rk);
    }

    #[test]
    fn a_status_line_is_plain_capped_and_keeps_only_sound_emoji() {
        let long = "y".repeat(500);
        let raw = serde_json::json!({
            "v": 1, "st": "online",
            "txt": format!("hi :ok: :bad: \u{202E}{long}"),
            "emo": [["ok", "https://e.x/ok.png"], ["bad", "http://e.x/bad.png"], ["ok", "https://e.x/dupe.png"], ["gone", "https://e.x/g.png"], ["x y", "https://e.x/s.png"]],
        });
        let c = Content::parse(&serde_json::to_vec(&raw).unwrap()).unwrap();
        let txt = c.txt.unwrap();
        assert_eq!(txt.chars().count(), STATUS_TEXT_CAP);
        assert!(!txt.contains('\u{202E}'));
        assert_eq!(c.emo, vec![["ok".to_string(), "https://e.x/ok.png".to_string()]]);
        let blank = Content::parse(br#"{"v":1,"txt":"  ","emo":[["ok","https://e.x/ok.png"]]}"#).unwrap();
        assert!(blank.txt.is_none() && blank.emo.is_empty(), "no line, no emoji");
        assert!(Content::parse(br#"{"v":1,"st":"online"}"#).unwrap().txt.is_none(), "older slots parse");
    }

    #[test]
    fn a_restricted_body_pads_and_hides_its_count() {
        let me = Keys::generate();
        let view = Root::generate().seed(Audience::Restricted, 1).view();
        let cks: Vec<ConversationKey> = (0..3).map(|_| keys::conversation_key(me.secret_key(), &Keys::generate().public_key()).unwrap()).collect();
        let a = rcard_body("c", false, 1, &view, &[], &cks);
        let b = rcard_body("c", false, 1, &view, &[], &cks[..1]);
        assert_eq!(a.len(), b.len(), "1 and 3 entries look the same");
        assert_ne!(a, rcard_body("c", false, 1, &view, &[], &cks), "a fresh salt each time");
    }

}

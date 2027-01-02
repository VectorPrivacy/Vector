//! Interactions: a click or form answer sent privately to a bot, and the bot's private answers.
//!
//! Both directions ride kind-21059 wraps, which relays forward live and never store. A wrap's
//! content is NIP-44 from a throwaway key to the recipient and holds a NIP-59 seal signed by the
//! real sender, so only the bot learns who acted and only the actor's device reads the answer.
//!
//! - User to bot, DM: authored by the throwaway key, `p` = the bot, sent to the bot's inbox relays.
//! - User to bot, Community: authored by [`interaction_group_key`], an address only members can
//!   derive, `p` = the throwaway key, sent to the Community's relays.
//! - Bot to user: authored by the one-time reply key the interaction carried, `p` = the throwaway
//!   key, on the relays the interaction came through. The reply key links to nothing.
//!
//! [`interaction_group_key`]: crate::community::v2::derive::interaction_group_key

use super::codec::{put_nodes, put_s, put_u, read_nodes, DecodeError, R};
use super::model::Modal;
use super::Wire;
use crate::event_ext::{FinalizeOnClock, FinalizeUnsignedWithId};
use crate::simd::base64::URL_SAFE_NO_PAD as B64;
use nostr_sdk::prelude::*;

/// The interaction rumor.
pub const KIND_INTERACTION: u16 = 3340;
/// A bot's private answer rumor.
pub const KIND_RESPONSE: u16 = 3341;
/// Never stored by relays.
pub const KIND_WRAP: u16 = 21059;
/// Older interactions are refused: a click is acted on now or not at all.
pub const MAX_AGE_SECS: u64 = 300;
/// A bot answers within this or the client shows the failure.
pub const ACK_TIMEOUT_MS: u64 = 6_000;
/// A deferred interaction may be answered for this long.
pub const DEFER_WINDOW_SECS: u64 = 15 * 60;
/// The SDK defers on its own when a handler takes longer.
pub const AUTO_DEFER_MS: u64 = 2_000;

const VERSION: u8 = 1;
const MAX_FIELDS: usize = 25;
const MAX_VALUES: usize = 25;
const MAX_VALUE_LEN: usize = 4_000;

/// Discord's interaction types, by their numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum InteractionKind {
    /// A slash command run privately.
    Command = 2,
    Component = 3,
    Autocomplete = 4,
    ModalSubmit = 5,
}

impl InteractionKind {
    fn from_u8(v: u8) -> Option<Self> {
        Some(match v {
            2 => Self::Command,
            3 => Self::Component,
            4 => Self::Autocomplete,
            5 => Self::ModalSubmit,
            _ => return None,
        })
    }
}

/// One answered input of a submitted modal.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    pub custom_id: Box<str>,
    pub value: FieldValue,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FieldValue {
    Text(Box<str>),
    /// Selects, radio and checkbox groups.
    Values(Vec<Box<str>>),
    Checked(bool),
    /// A file upload's files.
    Files(Vec<FileRef>),
    /// A colour picker's `0xRRGGBB`.
    Color(u32),
}

/// A file attached to a form: AES-GCM encrypted on a Blossom server. Only the member and the
/// bot hold its key.
#[derive(Clone, PartialEq)]
pub struct FileRef {
    pub url: Box<str>,
    pub key: [u8; 32],
    pub nonce: [u8; 16],
    /// The plaintext's size in bytes.
    pub size: u64,
    pub name: Box<str>,
    pub mime: Box<str>,
}

impl std::fmt::Debug for FileRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileRef").field("url", &self.url).field("size", &self.size).field("name", &self.name).field("mime", &self.mime).finish_non_exhaustive()
    }
}

impl FileRef {
    /// As an attachment, for the download and decrypt every attachment goes through.
    pub fn attachment(&self) -> crate::types::Attachment {
        let extension = std::path::Path::new(&*self.name).extension().and_then(|e| e.to_str()).unwrap_or("bin").to_lowercase();
        crate::types::Attachment {
            url: self.url.to_string(),
            key: crate::simd::hex::bytes_to_hex_string(&self.key),
            nonce: crate::simd::hex::bytes_to_hex_string(&self.nonce),
            name: self.name.to_string(),
            size: self.size,
            extension,
            ..Default::default()
        }
    }
}

/// What a user did. `message_id`, `version` and `channel` are rumor ids and a Channel id in bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct Interaction {
    pub kind: InteractionKind,
    /// A component's or modal's `custom_id`; a command's name.
    pub custom_id: Box<str>,
    /// Discord's component type that fired (0 for commands and modals).
    pub component_type: u8,
    /// The message the component sits on.
    pub message_id: Option<[u8; 32]>,
    /// The newest edit of that message the user saw; `None` = the original.
    pub version: Option<[u8; 32]>,
    /// The message was one of the bot's private answers, not a chat message.
    pub ephemeral_source: bool,
    pub community: Option<[u8; 32]>,
    pub channel: Option<[u8; 32]>,
    /// Chosen select values.
    pub values: Vec<Box<str>>,
    /// A submitted modal's answers; a command's arguments, by name.
    pub fields: Vec<Field>,
    /// Which argument suggestions are for, by its place in the command; what's typed so far is
    /// its field.
    pub focused: Option<u8>,
    /// Random: pairs answers with this interaction and lets the bot drop a replay.
    pub request_id: [u8; 16],
    /// Secret of the one-time key the answers go to.
    pub reply_secret: [u8; 32],
}

impl Interaction {
    /// A fresh interaction with a new request id and reply key.
    pub fn new(kind: InteractionKind, custom_id: &str) -> Self {
        let request_id: [u8; 16] = std::array::from_fn(|_| rand::random());
        Interaction {
            kind,
            custom_id: custom_id.into(),
            component_type: 0,
            message_id: None,
            version: None,
            ephemeral_source: false,
            community: None,
            channel: None,
            values: Vec::new(),
            fields: Vec::new(),
            focused: None,
            request_id,
            reply_secret: Keys::generate().secret_key().to_secret_bytes(),
        }
    }

    pub fn reply_keys(&self) -> Result<Keys, String> {
        reply_keys(&self.reply_secret)
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(96 + self.custom_id.len());
        out.push(VERSION);
        out.push(self.kind as u8);
        let mut mask = 0u64;
        for (bit, on) in [
            self.message_id.is_some(),
            self.version.is_some(),
            self.community.is_some(),
            self.channel.is_some(),
            !self.values.is_empty(),
            !self.fields.is_empty(),
            self.ephemeral_source,
            self.focused.is_some(),
        ]
        .into_iter()
        .enumerate()
        {
            mask |= (on as u64) << bit;
        }
        put_u(&mut out, mask);
        put_s(&mut out, &self.custom_id);
        out.push(self.component_type);
        out.extend_from_slice(&self.request_id);
        out.extend_from_slice(&self.reply_secret);
        for id in [&self.message_id, &self.version, &self.community, &self.channel].into_iter().flatten() {
            out.extend_from_slice(id);
        }
        if !self.values.is_empty() {
            put_u(&mut out, self.values.len() as u64);
            for v in &self.values {
                put_s(&mut out, v);
            }
        }
        if !self.fields.is_empty() {
            put_u(&mut out, self.fields.len() as u64);
            for f in &self.fields {
                put_s(&mut out, &f.custom_id);
                match &f.value {
                    FieldValue::Text(t) => {
                        out.push(0);
                        put_s(&mut out, t);
                    }
                    FieldValue::Values(vs) => {
                        out.push(1);
                        put_u(&mut out, vs.len() as u64);
                        for v in vs {
                            put_s(&mut out, v);
                        }
                    }
                    FieldValue::Checked(c) => out.push(2 + *c as u8),
                    FieldValue::Color(c) => {
                        out.push(5);
                        put_u(&mut out, *c as u64);
                    }
                    FieldValue::Files(files) => {
                        out.push(4);
                        put_u(&mut out, files.len() as u64);
                        for f in files {
                            put_s(&mut out, &f.url);
                            out.extend_from_slice(&f.key);
                            out.extend_from_slice(&f.nonce);
                            put_u(&mut out, f.size);
                            put_s(&mut out, &f.name);
                            put_s(&mut out, &f.mime);
                        }
                    }
                }
            }
        }
        if let Some(f) = self.focused {
            out.push(f);
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut r = R::new(bytes);
        if r.byte()? != VERSION {
            return Err(DecodeError::Version);
        }
        let kind = InteractionKind::from_u8(r.byte()?).ok_or(DecodeError::Invalid)?;
        let mask = r.u()?;
        let has = |bit: u32| (mask >> bit) & 1 == 1;
        let custom_id = bounded(&mut r)?;
        let component_type = r.byte()?;
        let request_id: [u8; 16] = r.take(16)?.try_into().map_err(|_| DecodeError::Truncated)?;
        let reply_secret: [u8; 32] = r.take(32)?.try_into().map_err(|_| DecodeError::Truncated)?;
        let mut id = |on: bool| -> Result<Option<[u8; 32]>, DecodeError> {
            if !on {
                return Ok(None);
            }
            Ok(Some(r.take(32)?.try_into().map_err(|_| DecodeError::Truncated)?))
        };
        let (message_id, version, community, channel) = (id(has(0))?, id(has(1))?, id(has(2))?, id(has(3))?);
        let mut values = Vec::new();
        if has(4) {
            let n = r.len()?;
            if n > MAX_VALUES {
                return Err(DecodeError::TooMany);
            }
            for _ in 0..n {
                values.push(bounded(&mut r)?);
            }
        }
        let mut fields = Vec::new();
        if has(5) {
            let n = r.len()?;
            if n > MAX_FIELDS {
                return Err(DecodeError::TooMany);
            }
            for _ in 0..n {
                let custom_id = bounded(&mut r)?;
                let value = match r.byte()? {
                    0 => FieldValue::Text(bounded(&mut r)?),
                    1 => {
                        let n = r.len()?;
                        if n > MAX_VALUES {
                            return Err(DecodeError::TooMany);
                        }
                        let mut vs = Vec::with_capacity(n);
                        for _ in 0..n {
                            vs.push(bounded(&mut r)?);
                        }
                        FieldValue::Values(vs)
                    }
                    b @ (2 | 3) => FieldValue::Checked(b == 3),
                    4 => {
                        let n = r.len()?;
                        if n > crate::components::MAX_UPLOAD_FILES as usize {
                            return Err(DecodeError::TooMany);
                        }
                        let mut files = Vec::with_capacity(n);
                        for _ in 0..n {
                            let url = bounded(&mut r)?;
                            let key = r.take(32)?.try_into().map_err(|_| DecodeError::Truncated)?;
                            let nonce = r.take(16)?.try_into().map_err(|_| DecodeError::Truncated)?;
                            let size = r.u()?;
                            files.push(FileRef { url, key, nonce, size, name: bounded(&mut r)?, mime: bounded(&mut r)? });
                        }
                        FieldValue::Files(files)
                    }
                    5 => FieldValue::Color(u32::try_from(r.u()?).ok().filter(|c| *c <= 0xFF_FFFF).ok_or(DecodeError::Invalid)?),
                    _ => return Err(DecodeError::Invalid),
                };
                fields.push(Field { custom_id, value });
            }
        }
        let focused = if has(7) { Some(r.byte()?) } else { None };
        Ok(Interaction {
            kind,
            custom_id,
            component_type,
            message_id,
            version,
            ephemeral_source: has(6),
            community,
            channel,
            values,
            fields,
            focused,
            request_id,
            reply_secret,
        })
    }
}

fn bounded(r: &mut R) -> Result<Box<str>, DecodeError> {
    let s = r.s()?;
    if s.len() > MAX_VALUE_LEN * 4 {
        return Err(DecodeError::TooMany);
    }
    Ok(s)
}

/// Why a bot refused an interaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FailReason {
    /// The message changed since the user saw it.
    Stale = 0,
    /// The component, message or command isn't there any more.
    Gone = 1,
    RateLimited = 2,
    /// Values outside what the component offers.
    Invalid = 3,
    /// Not a member who can see the Channel.
    Forbidden = 4,
    /// The bot's handler failed.
    Error = 5,
}

impl FailReason {
    fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Stale,
            1 => Self::Gone,
            2 => Self::RateLimited,
            3 => Self::Invalid,
            4 => Self::Forbidden,
            _ => Self::Error,
        }
    }
}

/// One autocomplete suggestion.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub name: Box<str>,
    pub value: Box<str>,
}

/// A bot's private answer to one interaction.
#[derive(Clone, Debug, PartialEq)]
pub enum Response {
    /// Done; a public effect (an edit or a reply) is on its way. `edit_id` names the edit.
    Ack { edit_id: Option<[u8; 32]> },
    /// Working on it: "thinking" for a reply, a spinner for an update.
    Defer { update: bool },
    /// A message only the user sees. `replace` swaps the ephemeral message the interaction came from.
    Ephemeral { content: Box<str>, components: Option<Wire>, replace: bool },
    Modal(Modal),
    Autocomplete(Vec<Choice>),
    Fail { reason: FailReason, text: Option<Box<str>> },
    /// Open the Mini App the bot's manifest names as its activity.
    Launch,
}

impl Response {
    pub fn encode(&self, request_id: &[u8; 16]) -> Vec<u8> {
        let mut out = Vec::with_capacity(48);
        out.push(VERSION);
        out.extend_from_slice(request_id);
        match self {
            Response::Ack { edit_id } => {
                out.push(0);
                out.push(edit_id.is_some() as u8);
                if let Some(id) = edit_id {
                    out.extend_from_slice(id);
                }
            }
            Response::Defer { update } => {
                out.push(1);
                out.push(*update as u8);
            }
            Response::Ephemeral { content, components, replace } => {
                out.push(2);
                out.push((components.is_some() as u8) | ((*replace as u8) << 1));
                put_s(&mut out, content);
                if let Some(w) = components {
                    put_u(&mut out, w.bytes().len() as u64);
                    out.extend_from_slice(w.bytes());
                }
            }
            Response::Modal(m) => {
                out.push(3);
                put_s(&mut out, &m.custom_id);
                put_s(&mut out, &m.title);
                put_nodes(&mut out, &m.components);
            }
            Response::Autocomplete(choices) => {
                out.push(4);
                put_u(&mut out, choices.len() as u64);
                for c in choices {
                    put_s(&mut out, &c.name);
                    put_s(&mut out, &c.value);
                }
            }
            Response::Fail { reason, text } => {
                out.push(5);
                out.push(*reason as u8);
                out.push(text.is_some() as u8);
                if let Some(t) = text {
                    put_s(&mut out, t);
                }
            }
            Response::Launch => out.push(6),
        }
        out
    }

    /// The answer and the request id of the interaction it answers.
    pub fn decode(bytes: &[u8]) -> Result<([u8; 16], Self), DecodeError> {
        let mut r = R::new(bytes);
        if r.byte()? != VERSION {
            return Err(DecodeError::Version);
        }
        let request_id: [u8; 16] = r.take(16)?.try_into().map_err(|_| DecodeError::Truncated)?;
        let resp = match r.byte()? {
            0 => Response::Ack {
                edit_id: if r.byte()? == 1 { Some(r.take(32)?.try_into().map_err(|_| DecodeError::Truncated)?) } else { None },
            },
            1 => Response::Defer { update: r.byte()? == 1 },
            2 => {
                let flags = r.byte()?;
                let content = r.s()?;
                let components = if flags & 1 == 1 {
                    let n = r.len()?;
                    Some(Wire::from_bytes(r.take(n)?).ok_or(DecodeError::Invalid)?)
                } else {
                    None
                };
                Response::Ephemeral { content, components, replace: flags & 2 == 2 }
            }
            3 => {
                let modal = Modal { custom_id: r.s()?, title: r.s()?, components: read_nodes(&mut r)? };
                super::validate_modal(&modal).map_err(|_| DecodeError::Invalid)?;
                Response::Modal(modal)
            }
            4 => {
                let n = r.len()?;
                if n > MAX_VALUES {
                    return Err(DecodeError::TooMany);
                }
                let mut choices = Vec::with_capacity(n);
                for _ in 0..n {
                    choices.push(Choice { name: r.s()?, value: r.s()? });
                }
                Response::Autocomplete(choices)
            }
            5 => {
                let reason = FailReason::from_u8(r.byte()?);
                let text = if r.byte()? == 1 { Some(r.s()?) } else { None };
                Response::Fail { reason, text }
            }
            6 => Response::Launch,
            _ => return Err(DecodeError::Invalid),
        };
        if !r.done() {
            return Err(DecodeError::Invalid);
        }
        Ok((request_id, resp))
    }
}

pub fn reply_keys(secret: &[u8; 32]) -> Result<Keys, String> {
    SecretKey::from_slice(secret).map(Keys::new).map_err(|e| e.to_string())
}

/// A rumor of `kind` whose content is `bytes`, from `author`, stamped now.
pub fn rumor(kind: u16, bytes: &[u8], author: PublicKey) -> UnsignedEvent {
    let now = crate::clock::now_ms();
    EventBuilder::new(Kind::Custom(kind), B64.encode_to_string(bytes))
        .custom_created_at(Timestamp::from_secs(now / 1000))
        .finalize_unsigned_with_id(author)
}

/// Wraps a sealed rumor for `to`. With `author`, the wrap is signed by that routing address and
/// `p` names the throwaway key; without, the throwaway key signs and `p` names `to`.
pub fn wrap_sealed(seal: &Event, to: &PublicKey, author: Option<&Keys>) -> Result<Event, String> {
    let throwaway = Keys::generate();
    let content = nip44::encrypt(throwaway.secret_key(), to, seal.as_json(), nip44::Version::default()).map_err(|e| e.to_string())?;
    let builder = EventBuilder::new(Kind::Custom(KIND_WRAP), content);
    let wrap = match author {
        Some(a) => builder.tag(Tag::public_key(throwaway.public_key())).finalize_on_clock(a),
        None => builder.tag(Tag::public_key(*to)).finalize_on_clock(&throwaway),
    };
    wrap.map_err(|e| e.to_string())
}

/// The key a wrap's content was encrypted from, as seen by `me`.
pub fn wrap_counterpart(wrap: &Event, me: &PublicKey) -> Option<PublicKey> {
    let p = wrap
        .tags
        .iter()
        .map(|t| t.as_slice())
        .find(|t| t.first().map(String::as_str) == Some("p"))
        .and_then(|t| PublicKey::from_hex(t.get(1)?).ok())?;
    Some(if p == *me { wrap.pubkey } else { p })
}

/// The interaction `wrap` holds for this account (a bot), with who sent it and when (unix secs).
pub async fn open_interaction(wrap: &Event, me: &PublicKey) -> Result<(PublicKey, u64, Interaction), String> {
    if wrap.kind != Kind::Custom(KIND_WRAP) {
        return Err("not an interaction wrap".into());
    }
    let counterpart = wrap_counterpart(wrap, me).ok_or("wrap names no key")?;
    let mut as_gift = wrap.clone();
    as_gift.pubkey = counterpart;
    as_gift.kind = Kind::GiftWrap;
    let opened = crate::signer::unwrap_gift_wrap(&as_gift).await?;
    let rumor = opened.rumor;
    if rumor.kind != Kind::Custom(KIND_INTERACTION) {
        return Err("not an interaction".into());
    }
    let bytes = B64.decode_to_vec(rumor.content.as_bytes()).map_err(|_| "interaction is not base64")?;
    let ix = Interaction::decode(&bytes).map_err(|e| e.to_string())?;
    Ok((opened.sender, rumor.created_at.as_secs(), ix))
}

/// A bot's answer, opened with the interaction's reply key.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub bot: PublicKey,
    pub request_id: [u8; 16],
    pub response: Response,
    /// Names an ephemeral message, when a later click on it is sent.
    pub id: EventId,
}

/// A bot's answer `wrap` opened with the interaction's reply key.
pub fn open_response(wrap: &Event, reply: &Keys) -> Result<Answer, String> {
    if wrap.kind != Kind::Custom(KIND_WRAP) || wrap.pubkey != reply.public_key() {
        return Err("not an answer to this interaction".into());
    }
    let counterpart = wrap_counterpart(wrap, &reply.public_key()).ok_or("wrap names no key")?;
    let seal_json = nip44::decrypt(reply.secret_key(), &counterpart, &wrap.content).map_err(|e| e.to_string())?;
    let seal = crate::event_json::event(&seal_json).map_err(|e| e.to_string())?;
    if seal.kind != Kind::Seal {
        return Err("not a seal".into());
    }
    seal.verify().map_err(|e| e.to_string())?;
    let rumor_json = nip44::decrypt(reply.secret_key(), &seal.pubkey, &seal.content).map_err(|e| e.to_string())?;
    let mut rumor = crate::event_json::unsigned(&rumor_json).map_err(|e| e.to_string())?;
    if rumor.pubkey != seal.pubkey || rumor.kind != Kind::Custom(KIND_RESPONSE) {
        return Err("answer sender mismatch".into());
    }
    let bytes = B64.decode_to_vec(rumor.content.as_bytes()).map_err(|_| "answer is not base64")?;
    let (request_id, response) = Response::decode(&bytes).map_err(|e| e.to_string())?;
    Ok(Answer { bot: seal.pubkey, request_id, response, id: rumor.id() })
}

/// Seals `ix` with this account's signer and wraps it for `bot`. `route` is the Community address
/// to sign with, or `None` for a DM.
pub async fn send_wrap(ix: &Interaction, bot: &PublicKey, route: Option<&Keys>) -> Result<Event, String> {
    let me = crate::state::my_public_key().ok_or("not logged in")?;
    let seal = crate::signer::seal_rumor(rumor(KIND_INTERACTION, &ix.encode(), me), bot).await?;
    wrap_sealed(&seal, bot, route)
}

/// Seals a bot's answer and wraps it to the interaction's reply key, with the answer's rumor id.
pub async fn response_wrap(resp: &Response, ix: &Interaction) -> Result<(Event, EventId), String> {
    let me = crate::state::my_public_key().ok_or("not logged in")?;
    let reply = ix.reply_keys()?;
    let answer = rumor(KIND_RESPONSE, &resp.encode(&ix.request_id), me);
    let id = answer.id.ok_or("answer has no id")?;
    let seal = crate::signer::seal_rumor(answer, &reply.public_key()).await?;
    Ok((wrap_sealed(&seal, &reply.public_key(), Some(&reply))?, id))
}

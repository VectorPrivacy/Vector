//! Bot components: Discord's embeds, buttons, selects, modals and Components V2, with Discord's
//! shapes and limits, carried in a compact binary tag and answered through private interactions.
//!
//! A message carries its tree in one `["vc", <base64url>]` tag beside its text. Clicks and form
//! answers never ride the chat: see [`interaction`].

pub mod bot;
mod build;
pub mod client;
mod codec;
mod discord;
pub mod interaction;
mod limits;
mod model;

pub use codec::{decode, encode, DecodeError, MAX_INFLATED};
pub use discord::{component_from_json, component_to_json, embed_from_json, embed_to_json, format_iso8601, parse_iso8601, FLAG_COMPONENTS_V2};
pub use limits::*;
pub use model::*;

use crate::simd::base64::URL_SAFE_NO_PAD as B64;

/// The rumor tag carrying a message's tree.
pub const TAG: &str = "vc";

/// A message's tree as it travels and rests: the compact bytes, checked once on arrival and
/// decoded only when drawn.
#[derive(Clone, PartialEq, Eq)]
pub struct Wire(Box<[u8]>);

impl std::fmt::Debug for Wire {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Wire({} bytes)", self.0.len())
    }
}

impl Wire {
    /// A tree checked against Discord's limits, encoded.
    pub fn encode(c: &Components) -> Result<Wire, String> {
        if c.is_empty() {
            return Err("nothing to send: no embeds and no components".into());
        }
        validate(c)?;
        Ok(Wire(encode(c).into_boxed_slice()))
    }

    /// Bytes from the wire, kept only if they decode to a tree within the limits.
    pub fn from_bytes(bytes: &[u8]) -> Option<Wire> {
        let tree = decode(bytes).ok()?;
        (!tree.is_empty() && validate(&tree).is_ok()).then(|| Wire(bytes.into()))
    }

    pub fn from_tag_value(v: &str) -> Option<Wire> {
        if v.len() > B64.encoded_len(MAX_INFLATED) {
            return None;
        }
        Self::from_bytes(&B64.decode_to_vec(v).ok()?)
    }

    /// The first `vc` tag that holds a valid tree.
    pub fn from_tags<'a, I: IntoIterator<Item = &'a [String]>>(tags: I) -> Option<Wire> {
        tags.into_iter().find(|t| t.first().map(String::as_str) == Some(TAG)).and_then(|t| Self::from_tag_value(t.get(1)?))
    }

    /// An edit carrying a `vc` tag is a component update: applied in place, with no edit mark.
    /// `Some(None)` clears the tree (`["vc", ""]`).
    pub fn update_from_tags<'a, I: IntoIterator<Item = &'a [String]>>(tags: I) -> Option<Option<Wire>> {
        let t = tags.into_iter().find(|t| t.first().map(String::as_str) == Some(TAG))?;
        Some(t.get(1).and_then(|v| Self::from_tag_value(v)))
    }

    /// The update tag that clears a message's tree.
    pub fn clear_tag() -> nostr_sdk::prelude::Tag {
        nostr_sdk::prelude::Tag::custom(TAG, [String::new()])
    }

    pub fn tag_value(&self) -> String {
        B64.encode_to_string(&self.0)
    }

    pub fn to_tag(&self) -> Vec<String> {
        vec![TAG.to_string(), self.tag_value()]
    }

    pub fn nostr_tag(&self) -> nostr_sdk::prelude::Tag {
        nostr_sdk::prelude::Tag::custom(TAG, [self.tag_value()])
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }

    /// The tree. Only valid bytes are ever held, so this cannot fail.
    pub fn tree(&self) -> Components {
        decode(&self.0).unwrap_or_default()
    }
}

/// A form as a bot's manifest carries it: framed like a tree, in base64url.
pub fn modal_to_text(m: &Modal) -> Result<String, String> {
    validate_modal(m)?;
    Ok(B64.encode_to_string(&codec::encode_modal(m)))
}

/// A manifest's form, kept only if it decodes within the limits.
pub fn modal_from_text(v: &str) -> Option<Modal> {
    if v.len() > B64.encoded_len(MAX_INFLATED) {
        return None;
    }
    let m = codec::decode_modal(&B64.decode_to_vec(v).ok()?).ok()?;
    validate_modal(&m).is_ok().then_some(m)
}

impl serde::Serialize for Wire {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.tag_value())
    }
}

impl<'de> serde::Deserialize<'de> for Wire {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = <std::borrow::Cow<'de, str>>::deserialize(d)?;
        Wire::from_tag_value(&s).ok_or_else(|| serde::de::Error::custom("invalid components"))
    }
}

#[cfg(test)]
mod tests;

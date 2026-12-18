//! Mini App shared state: WebXDC `sendUpdate` / `setUpdateListener` (CORD-XDC).
//!
//! An app instance (its message's `webxdc-topic`) keeps a log of updates outside the chat, on a
//! plane only its key opens, fetched only while someone has the app open. In a Concord Channel
//! each epoch's key derives from that epoch's chat key ([`keys`]), so old state reads wherever old
//! chat does. In a DM the key derives from the app file's
//! own encryption key. Only the fields Delta Chat shows in the chat (info, summary, document,
//! notify) ride the chat itself ([`rules`]).

pub mod app;
pub mod dm;
pub mod host;
pub mod info;
pub mod instance;
pub mod invite;
pub mod keys;
pub mod live;
pub mod rules;
pub mod solo;
pub mod sync;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Inner rumor kinds (CORD-XDC). Relays only ever see the Concord wrap.
pub mod kind {
    /// A batch of updates on an instance's log plane.
    pub const STATE: u16 = 3330;
    /// The chat-visible fields of a send flush, on the Chat Plane or a DM.
    pub const INFO: u16 = 3333;
    /// A Vector-only control entry on an instance's log: invites, seats, rekeys, ads.
    pub const CONTROL: u16 = 3334;
}

/// `webxdc.sendUpdateInterval`: Delta Chat's, its 3-per-3 s send bucket's spacing.
pub const SEND_UPDATE_INTERVAL_MS: u64 = 1000;
/// The most an entry's content may take once escaped into its rumor, so the wrap stays within the
/// 64 KB relays accept (measured: 28,456 still fits; NIP-44 pads in steps).
pub const ENTRY_MAX: usize = 28_000;
/// `webxdc.sendUpdateMaxSize`: any update this size or under fits one entry, whatever it holds,
/// as escaping at most doubles its JSON. Larger ones are sent when they still fit.
pub const SEND_UPDATE_MAX_SIZE: usize = (ENTRY_MAX - 2) / 2 - 100;
/// Delta Chat truncates an info line at about this many characters.
pub const INFO_MAX_CHARS: usize = 50;
/// Delta Chat truncates summary and document at about this many characters.
pub const CARD_MAX_CHARS: usize = 20;

/// One `sendUpdate` as it travels and is stored.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Update {
    pub uid: String,
    pub ms: u64,
    pub payload: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify: Option<BTreeMap<String, String>>,
}

/// The chat-visible part of an update, never its payload.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct ChatFields {
    pub uid: String,
    pub ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub info: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify: Option<BTreeMap<String, String>>,
}

/// An info event's content: the instance and the chat fields of one send flush.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct InfoBody {
    pub topic: String,
    pub updates: Vec<ChatFields>,
}

/// What makes a chat message a Mini App's info line: the instance, the app message it speaks
/// for, and where tapping it opens the app.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct InfoLine {
    pub topic: String,
    pub app: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
}

impl InfoLine {
    /// The stored tag: `["xdc-info", topic, app message id, href?]`.
    pub fn to_tag(&self) -> Vec<String> {
        let mut t = vec![TAG_INFO.to_string(), self.topic.clone(), self.app.clone()];
        t.extend(self.href.clone());
        t
    }

    pub fn from_tags<'a>(mut tags: impl Iterator<Item = &'a [String]>) -> Option<Self> {
        let t = tags.find(|t| t.first().map(String::as_str) == Some(TAG_INFO))?;
        Some(InfoLine { topic: t.get(1)?.clone(), app: t.get(2)?.clone(), href: t.get(3).filter(|h| !h.is_empty()).cloned() })
    }

    pub(crate) fn heap_bytes(&self) -> usize {
        self.topic.capacity() + self.app.capacity() + self.href.as_ref().map_or(0, String::capacity)
    }
}

/// The stored tag that marks an info line.
pub const TAG_INFO: &str = "xdc-info";

/// An info line's message id: one per update, the same on every device.
pub fn info_line_id(topic: &str, uid: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(b"xdc-info\0");
    h.update(topic.as_bytes());
    h.update([0]);
    h.update(uid.as_bytes());
    crate::simd::hex::bytes_to_hex_32(&h.finalize().into())
}

/// What an app passed to `sendUpdate` that can't be sent.
#[derive(Debug, PartialEq, Eq)]
pub enum UpdateError {
    NoPayload,
    TooLarge(usize),
}

impl std::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UpdateError::NoPayload => write!(f, "update.payload is required"), // i18n-exempt: reply to the Mini App's script
            UpdateError::TooLarge(n) => write!(f, "update is {n} bytes, too large for one Nostr event (sendUpdateMaxSize is {SEND_UPDATE_MAX_SIZE})"), // i18n-exempt: reply to the Mini App's script
        }
    }
}

fn text_field(v: &serde_json::Value, key: &str) -> Option<String> {
    v.get(key).and_then(|s| s.as_str()).filter(|s| !s.is_empty()).map(str::to_string)
}

impl Update {
    /// The update an app's `sendUpdate(update)` object describes, stamped `ms`.
    pub fn from_app(update: &serde_json::Value, ms: u64) -> Result<Self, UpdateError> {
        let payload = update.get("payload").cloned().ok_or(UpdateError::NoPayload)?;
        let notify = update.get("notify").and_then(|n| n.as_object()).map(|m| {
            m.iter().filter_map(|(k, v)| v.as_str().map(|t| (k.clone(), t.to_string()))).collect::<BTreeMap<_, _>>()
        });
        let out = Update {
            uid: new_uid(),
            ms,
            payload,
            info: text_field(update, "info"),
            href: text_field(update, "href"),
            document: text_field(update, "document"),
            summary: text_field(update, "summary"),
            notify: notify.filter(|m| !m.is_empty()),
        };
        if !entry_fits(std::slice::from_ref(&out)) {
            let size = serde_json::to_vec(&out).map(|v| v.len()).unwrap_or(usize::MAX);
            return Err(UpdateError::TooLarge(size));
        }
        Ok(out)
    }

    /// Whether this update changes anything the chat shows.
    pub fn touches_chat(&self) -> bool {
        self.info.is_some() || self.href.is_some() || self.document.is_some() || self.summary.is_some() || self.notify.is_some()
    }

    pub fn chat_fields(&self) -> ChatFields {
        ChatFields {
            uid: self.uid.clone(),
            ms: self.ms,
            info: self.info.clone(),
            href: self.href.clone(),
            document: self.document.clone(),
            summary: self.summary.clone(),
            notify: self.notify.clone(),
        }
    }

    /// The object `setUpdateListener` hands the app.
    pub fn to_app(&self, serial: u64, max_serial: u64) -> serde_json::Value {
        let mut o = serde_json::Map::new();
        o.insert("payload".into(), self.payload.clone());
        o.insert("serial".into(), serial.into());
        o.insert("max_serial".into(), max_serial.into());
        for (k, v) in [("info", &self.info), ("href", &self.href), ("document", &self.document), ("summary", &self.summary)] {
            if let Some(v) = v {
                o.insert(k.into(), v.clone().into());
            }
        }
        if let Some(n) = &self.notify {
            o.insert("notify".into(), serde_json::to_value(n).unwrap_or_default());
        }
        serde_json::Value::Object(o)
    }
}

/// 16 random bytes, base64url: an update's identity across every device.
pub fn new_uid() -> String {
    let mut b = [0u8; 16];
    rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, &mut b);
    crate::simd::base64::URL_SAFE_NO_PAD.encode_to_string(b)
}

/// An entry's rumor content: its updates as a JSON array.
pub fn entry_content(updates: &[Update]) -> Result<String, String> {
    serde_json::to_string(updates).map_err(|e| e.to_string())
}

/// Whether `updates` fit one entry. Serialised JSON holds no control characters, so escaping it
/// into the rumor adds one byte per quote or backslash and the two quotes around it.
pub fn entry_fits(updates: &[Update]) -> bool {
    let Ok(json) = entry_content(updates) else { return false };
    let escapes = json.bytes().filter(|b| matches!(b, b'"' | b'\\')).count();
    json.len() + escapes + 2 <= ENTRY_MAX
}

/// The instance an app message names: its 32-byte topic.
pub fn topic_bytes(topic_b32: &str) -> Option<[u8; 32]> {
    let bytes = crate::webxdc::base32_nopad_decode(topic_b32.as_bytes()).ok()?;
    bytes.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_update_keeps_its_fields_and_drops_empty_ones() {
        let u = Update::from_app(&serde_json::json!({"payload": {"x": 1}, "info": "Alice scored", "summary": "", "notify": {"*": "hi"}}), 5).unwrap();
        assert_eq!(u.payload, serde_json::json!({"x": 1}));
        assert_eq!(u.info.as_deref(), Some("Alice scored"));
        assert_eq!(u.summary, None);
        assert!(u.touches_chat());
        let app = u.to_app(3, 7);
        assert_eq!(app["serial"], 3);
        assert_eq!(app["max_serial"], 7);
        assert!(app.get("summary").is_none());
    }

    #[test]
    fn a_null_payload_is_a_payload_and_a_missing_one_is_refused() {
        assert!(Update::from_app(&serde_json::json!({"payload": null}), 0).is_ok());
        assert_eq!(Update::from_app(&serde_json::json!({"info": "x"}), 0), Err(UpdateError::NoPayload));
    }

    #[test]
    fn any_update_up_to_the_max_size_fits_one_entry_even_all_quotes() {
        let at_max = |fill: &str| {
            let probe = serde_json::json!({ "payload": "", "info": "i", "summary": "s" });
            let base = serde_json::to_string(&probe).unwrap().len();
            let each = serde_json::to_string(fill).unwrap().len() - 2;
            let payload = fill.repeat((SEND_UPDATE_MAX_SIZE - base) / each);
            serde_json::json!({ "payload": payload, "info": "i", "summary": "s" })
        };
        for fill in ["x", "\"", "\\"] {
            let app = at_max(fill);
            assert!(serde_json::to_string(&app).unwrap().len() <= SEND_UPDATE_MAX_SIZE);
            assert!(Update::from_app(&app, u64::MAX).is_ok(), "{fill:?} at sendUpdateMaxSize must fit");
        }
    }

    #[test]
    fn an_update_too_large_for_one_event_is_refused() {
        let big = "a".repeat(ENTRY_MAX);
        assert!(matches!(Update::from_app(&serde_json::json!({"payload": big}), 0), Err(UpdateError::TooLarge(_))));
    }

    #[test]
    fn uids_are_distinct() {
        assert_ne!(new_uid(), new_uid());
    }
}

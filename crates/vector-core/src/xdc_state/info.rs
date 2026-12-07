//! The chat side of a send flush (CORD-XDC §7): card fields, info lines and notifications, as
//! Delta Chat core applies them.

use nostr_sdk::prelude::PublicKey;

use super::rules::{self, InfoPlacement, LastMessage};
use super::{info_line_id, ChatFields, InfoBody, InfoLine, CARD_MAX_CHARS, INFO_MAX_CHARS};
use crate::community::v2::stream::OpenedStream;
use crate::types::Message;

/// What an info event does to the chat's lines.
#[derive(Debug, PartialEq)]
pub enum Line {
    New(Message),
    Overwrite { target: String, text: String, at: u64 },
}

/// A card change for the UI.
#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct CardChanged<'a> {
    pub chat_id: &'a str,
    pub message_id: &'a str,
    pub topic: &'a str,
}

/// A notification an update asks for.
#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct Notify<'a> {
    pub chat_id: &'a str,
    pub message_id: &'a str,
    pub author: &'a str,
    pub text: String,
    /// Addressed to this account by name; otherwise to everyone (`*`), which a muted chat skips.
    pub personal: bool,
    /// When the update was made, ms: a client judges freshness as it does a message's.
    pub at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<&'a str>,
}

/// Apply summary and document, newest winning, and tell the UI when the card changed.
pub fn apply_card(chat_id: &str, app_id: &str, body: &InfoBody) {
    let mut changed = false;
    for u in &body.updates {
        if u.summary.is_none() && u.document.is_none() {
            continue;
        }
        let summary = u.summary.as_deref().map(|s| rules::clip(s, CARD_MAX_CHARS));
        let document = u.document.as_deref().map(|s| rules::clip(s, CARD_MAX_CHARS));
        changed |= crate::db::xdc_state::set_card(&body.topic, chat_id, app_id, summary.as_deref(), document.as_deref(), u.ms).unwrap_or(false);
    }
    if changed {
        crate::traits::emit_event("xdc_card", &CardChanged { chat_id, message_id: app_id, topic: &body.topic });
    }
}

/// The notification `update` raises on this device, if any (`self_npub` is `selfAddr`).
pub fn notify_of<'a>(chat_id: &'a str, message_id: &'a str, author: &'a str, update: &'a ChatFields, self_npub: &str) -> Option<Notify<'a>> {
    let n = update.notify.as_ref()?;
    if author == self_npub {
        return None;
    }
    let (text, personal) = match n.get(self_npub) {
        Some(t) => (t, true),
        None => (n.get("*")?, false),
    };
    Some(Notify { chat_id, message_id, author, text: rules::clip(text, INFO_MAX_CHARS * 4), personal, at: update.ms, href: update.href.as_deref() })
}

/// Who sent an info event, and when.
pub struct From {
    pub author_npub: String,
    pub mine: bool,
    pub at_ms: u64,
    pub wrapper_id: Option<String>,
    pub expiration: Option<u64>,
}

impl From {
    pub fn opened(opened: &OpenedStream, me: &PublicKey) -> Option<Self> {
        use nostr_sdk::prelude::ToBech32;
        Some(From {
            author_npub: opened.author.to_bech32().ok()?,
            mine: opened.author == *me,
            at_ms: opened.at_ms,
            wrapper_id: Some(opened.wrapper_id.to_hex()),
            expiration: crate::community::v2::chat::message_expiration(&opened.rumor),
        })
    }
}

/// The info line a flush leaves: its newest update that carries `info`, overwriting this author's
/// line for the same instance when that is the chat's newest message and there is no `href`.
pub fn line_of(body: &InfoBody, app_id: &str, from: &From, last: Option<&Message>) -> Option<Line> {
    let author_npub = from.author_npub.as_str();
    let u = body.updates.iter().rev().find(|u| u.info.is_some())?;
    let text = rules::clip(u.info.as_deref()?, INFO_MAX_CHARS);
    let last = last.map(|m| LastMessage {
        id: m.id.clone(),
        author: m.npub.clone().unwrap_or_default(),
        info_for: m.xdc_info.as_ref().map(|i| i.topic.clone()),
    });
    let at = from.at_ms;
    match rules::place_info(last.as_ref(), author_npub, &body.topic, u.href.is_some()) {
        InfoPlacement::Overwrite(target) => Some(Line::Overwrite { target, text, at }),
        InfoPlacement::Append => Some(Line::New(Message {
            id: info_line_id(&body.topic, &u.uid),
            content: text,
            at,
            mine: from.mine,
            npub: Some(author_npub.to_string()),
            wrapper_event_id: from.wrapper_id.clone(),
            expiration: from.expiration,
            xdc_info: Some(Box::new(InfoLine { topic: body.topic.clone(), app: app_id.to_string(), href: u.href.clone() })),
            ..Default::default()
        })),
    }
}

/// Raise every notification a flush asks of this device.
pub fn emit_notifications(chat_id: &str, app_id: &str, author_npub: &str, body: &InfoBody, self_npub: &str) {
    for u in &body.updates {
        if let Some(n) = notify_of(chat_id, app_id, author_npub, u, self_npub) {
            crate::traits::emit_event("xdc_notify", &n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn fields(uid: &str, notify: &[(&str, &str)]) -> ChatFields {
        ChatFields {
            uid: uid.into(),
            ms: 1,
            notify: Some(notify.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>()),
            ..Default::default()
        }
    }

    #[test]
    fn notify_prefers_this_account_and_skips_its_own_updates() {
        let u = fields("a", &[("npub1me", "your turn"), ("*", "someone moved")]);
        let n = notify_of("c", "m", "npub1them", &u, "npub1me").unwrap();
        assert_eq!((n.text.as_str(), n.personal), ("your turn", true));
        let n = notify_of("c", "m", "npub1them", &u, "npub1other").unwrap();
        assert_eq!((n.text.as_str(), n.personal), ("someone moved", false));
        assert!(notify_of("c", "m", "npub1me", &u, "npub1me").is_none(), "never for one's own");
        assert!(notify_of("c", "m", "npub1them", &fields("b", &[("npub1x", "hi")]), "npub1me").is_none());
    }
}

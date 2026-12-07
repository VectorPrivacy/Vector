//! What the chat shows for an update, as Delta Chat core shows it (`chatmail/core`
//! `src/webxdc.rs`, `update_helper.rs`, `deltachat-ratelimit`), and how fast a client sends.

use std::collections::BTreeMap;

/// The chat's newest visible message, as far as the info-line rule cares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastMessage {
    pub id: String,
    pub author: String,
    /// The instance whose info line it is, if it is one.
    pub info_for: Option<String>,
}

/// Where an update's info line goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InfoPlacement {
    /// Overwrite this info line's text and time.
    Overwrite(String),
    /// Add a new info line.
    Append,
}

/// Delta Chat's `get_overwritable_info_msg_id`: the newest message is this author's info line for
/// this same instance, and the update carries no `href`, so it is rewritten in place.
pub fn place_info(last: Option<&LastMessage>, author: &str, topic: &str, has_href: bool) -> InfoPlacement {
    match last {
        Some(m) if !has_href && m.author == author && m.info_for.as_deref() == Some(topic) => InfoPlacement::Overwrite(m.id.clone()),
        _ => InfoPlacement::Append,
    }
}

/// Delta Chat's `update_timestamp`: a summary or document set at `new_ms` replaces one set at
/// `old_ms` unless it is older.
pub fn newer_wins(old_ms: Option<u64>, new_ms: u64) -> bool {
    new_ms >= old_ms.unwrap_or(0)
}

/// The notification text an update raises for this device, if any. Never for one's own updates;
/// one's own address wins; `*` only where the chat isn't muted.
pub fn notify_text<'a>(notify: Option<&'a BTreeMap<String, String>>, self_addr: &str, from_self: bool, chat_muted: bool) -> Option<&'a str> {
    if from_self {
        return None;
    }
    let n = notify?;
    if let Some(t) = n.get(self_addr) {
        return Some(t);
    }
    if chat_muted {
        return None;
    }
    n.get("*").map(String::as_str)
}

/// Shorten app-supplied chat text the way Delta Chat displays it: one line, `max` characters,
/// bidi controls stripped so a name can't reorder what follows it.
pub fn clip(text: &str, max: usize) -> String {
    let one_line: String = text
        .chars()
        .filter(|c| !matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'))
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect();
    let trimmed = one_line.trim();
    if trimmed.chars().count() <= max {
        return trimmed.to_string();
    }
    let mut out: String = trimmed.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Delta Chat's send bucket (`Ratelimit::new(3 s, 3.0)`): at most `quota` sends per `window`,
/// refilling continuously. Updates that arrive while it's empty wait and ride the next send.
#[derive(Clone, Debug)]
pub struct SendBucket {
    window_ms: f64,
    quota: f64,
    current: f64,
    last_ms: u64,
}

impl Default for SendBucket {
    fn default() -> Self {
        SendBucket { window_ms: 3000.0, quota: 3.0, current: 0.0, last_ms: 0 }
    }
}

impl SendBucket {
    fn current_at(&self, now_ms: u64) -> f64 {
        let elapsed = now_ms.saturating_sub(self.last_ms) as f64;
        (self.current - elapsed * self.quota / self.window_ms).max(0.0)
    }

    pub fn can_send(&self, now_ms: u64) -> bool {
        self.current_at(now_ms) + 1.0 <= self.quota
    }

    pub fn send(&mut self, now_ms: u64) {
        self.current = (self.current_at(now_ms) + 1.0).min(self.quota);
        self.last_ms = now_ms;
    }

    /// How long until the next send is allowed.
    pub fn wait_ms(&self, now_ms: u64) -> u64 {
        let need = self.current_at(now_ms) + 1.0 - self.quota;
        if need <= 0.0 { 0 } else { (need * self.window_ms / self.quota).ceil() as u64 }
    }

    /// `webxdc.sendUpdateInterval`, which Delta Chat derives the same way.
    pub fn interval_ms(&self) -> u64 {
        (self.window_ms / self.quota) as u64
    }
}

/// Whether an instance whose app message expires at `expires_at` (seconds) has gone.
pub fn expired(expires_at: Option<u64>, now_secs: u64) -> bool {
    expires_at.is_some_and(|t| t <= now_secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn last(author: &str, info_for: Option<&str>) -> LastMessage {
        LastMessage { id: "m1".into(), author: author.into(), info_for: info_for.map(str::to_string) }
    }

    #[test]
    fn an_info_line_overwrites_the_same_authors_line_for_the_same_app() {
        assert_eq!(place_info(Some(&last("alice", Some("t1"))), "alice", "t1", false), InfoPlacement::Overwrite("m1".into()));
    }

    #[test]
    fn an_info_line_appends_after_anyone_else_another_app_a_message_or_with_href() {
        assert_eq!(place_info(Some(&last("bob", Some("t1"))), "alice", "t1", false), InfoPlacement::Append);
        assert_eq!(place_info(Some(&last("alice", Some("t2"))), "alice", "t1", false), InfoPlacement::Append);
        assert_eq!(place_info(Some(&last("alice", None)), "alice", "t1", false), InfoPlacement::Append);
        assert_eq!(place_info(Some(&last("alice", Some("t1"))), "alice", "t1", true), InfoPlacement::Append);
        assert_eq!(place_info(None, "alice", "t1", false), InfoPlacement::Append);
    }

    #[test]
    fn the_newest_summary_wins_and_a_tie_replaces() {
        assert!(newer_wins(None, 5));
        assert!(newer_wins(Some(5), 5));
        assert!(newer_wins(Some(5), 6));
        assert!(!newer_wins(Some(6), 5));
    }

    #[test]
    fn notify_follows_delta_chats_rules() {
        let n: BTreeMap<String, String> = [("npub1me".to_string(), "your turn".to_string()), ("*".to_string(), "someone moved".to_string())].into();
        assert_eq!(notify_text(Some(&n), "npub1me", false, true), Some("your turn"), "own address wins, even muted");
        assert_eq!(notify_text(Some(&n), "npub1other", false, false), Some("someone moved"));
        assert_eq!(notify_text(Some(&n), "npub1other", false, true), None, "`*` is silenced by a mute");
        assert_eq!(notify_text(Some(&n), "npub1me", true, false), None, "never for one's own update");
        assert_eq!(notify_text(None, "npub1me", false, false), None);
    }

    #[test]
    fn clipping_keeps_one_line_and_strips_bidi_controls() {
        assert_eq!(clip("Alice\nscored", 50), "Alice scored");
        assert_eq!(clip("\u{202E}evil", 50), "evil");
        assert_eq!(clip("abcdef", 4), "abc…");
    }

    #[test]
    fn the_send_bucket_allows_a_burst_of_three_then_one_a_second() {
        let mut b = SendBucket::default();
        assert_eq!(b.interval_ms(), 1000);
        for _ in 0..3 {
            assert!(b.can_send(0));
            b.send(0);
        }
        assert!(!b.can_send(0));
        assert_eq!(b.wait_ms(0), 1000);
        assert!(b.can_send(1000));
    }

    #[test]
    fn expiry_is_absolute() {
        assert!(!expired(None, u64::MAX));
        assert!(!expired(Some(100), 99));
        assert!(expired(Some(100), 100));
    }
}

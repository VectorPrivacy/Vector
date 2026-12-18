//! Forum posts and their comments (CORD-03 §2 `view: "forum"`, §3 titled posts).
//!
//! A post is a kind-9 message carrying `["subject", title]`; its comments are kind-1111
//! threaded replies whose uppercase `E` names it. Nothing here touches the wire format.

use nostr_sdk::prelude::{Tag, UnsignedEvent};

use super::v2::kind;

/// The most UTF-8 bytes a title may carry (CORD-03 §3).
pub const MAX_TITLE_BYTES: usize = 256;

const TAG_SUBJECT: &str = "subject";

/// Whitespace runs folded to one space, trimmed: a title is one line.
fn fold_spaces(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn clip(s: String) -> Option<String> {
    if s.is_empty() {
        return None;
    }
    let mut end = s.len().min(MAX_TITLE_BYTES);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    let mut s = s;
    s.truncate(end);
    s.truncate(s.trim_end().len());
    Some(s)
}

/// A received title: blank reads as none, over-long is truncated, never dropped.
pub fn read_title(raw: &str) -> Option<String> {
    clip(fold_spaces(raw))
}

/// UTF-8 bytes a draft title will send as.
pub fn title_bytes(draft: &str) -> usize {
    fold_spaces(draft).len()
}

/// The `subject` tag for a new post. Refuses rather than sending a clipped title.
pub fn subject_tag(draft: &str) -> Result<Tag, String> {
    let title = fold_spaces(draft);
    if title.is_empty() {
        return Err("A post needs a title.".into());
    }
    if title.len() > MAX_TITLE_BYTES {
        return Err(format!("Titles are limited to {MAX_TITLE_BYTES} bytes."));
    }
    Ok(Tag::custom(TAG_SUBJECT, [title]))
}

/// A rumor's title: its first `subject` tag.
pub fn title_from_tags<'a, I: IntoIterator<Item = &'a Tag>>(tags: I) -> Option<String> {
    tags.into_iter().find_map(|t| {
        let s = t.as_slice();
        (s.len() >= 2 && s[0] == TAG_SUBJECT).then(|| read_title(&s[1])).flatten()
    })
}

fn is_rumor_id(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The post a threaded reply belongs to: a kind 1111's uppercase `E` (NIP-22).
pub fn thread_of(rumor: &UnsignedEvent) -> Option<String> {
    if rumor.kind.as_u16() != kind::COMMENT {
        return None;
    }
    rumor.tags.iter().find_map(|t| {
        let s = t.as_slice();
        (s.len() >= 2 && s[0] == "E" && is_rumor_id(&s[1])).then(|| s[1].clone())
    })
}

/// A comment never outlives its post: the sooner of its own expiry and the post's.
pub fn comment_expiry(own: Option<u64>, post: Option<u64>) -> Option<u64> {
    match (own, post) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nostr_sdk::prelude::{Keys, Kind, Timestamp};

    #[test]
    fn a_title_folds_spaces_and_clips_on_a_char_boundary() {
        assert_eq!(read_title("  Hello \n  world ").as_deref(), Some("Hello world"));
        assert_eq!(read_title(" \t "), None);
        let long = read_title(&"é".repeat(200)).unwrap();
        assert_eq!(long.len(), 256);
        let tags = [Tag::custom("subject", ["first"]), Tag::custom("subject", ["second"])];
        assert_eq!(title_from_tags(tags.iter()).as_deref(), Some("first"));
    }

    #[test]
    fn a_new_post_refuses_a_blank_or_over_long_title() {
        assert!(subject_tag("  ").is_err());
        assert!(subject_tag(&"a".repeat(257)).is_err());
        assert_eq!(subject_tag(&"a".repeat(256)).unwrap().as_slice()[1].len(), 256);
        assert_eq!(subject_tag(" Two  words ").unwrap().as_slice(), ["subject", "Two words"]);
        assert_eq!(title_bytes(" é  é "), 5);
    }

    #[test]
    fn only_a_threaded_reply_names_a_thread() {
        let root = "ab".repeat(32);
        let author = Keys::generate().public_key();
        let tags = vec![Tag::custom("E", [root.clone(), String::new()]), Tag::custom("e", ["cd".repeat(32)])];
        let comment = UnsignedEvent::new(author, Timestamp::from(1), Kind::from(kind::COMMENT), tags.clone(), "hi");
        assert_eq!(thread_of(&comment), Some(root));
        let message = UnsignedEvent::new(author, Timestamp::from(1), Kind::from(kind::MESSAGE), tags, "hi");
        assert_eq!(thread_of(&message), None);
    }

    #[test]
    fn a_comment_expires_with_its_post_at_the_latest() {
        assert_eq!(comment_expiry(Some(10), Some(5)), Some(5));
        assert_eq!(comment_expiry(Some(3), Some(5)), Some(3));
        assert_eq!(comment_expiry(None, Some(5)), Some(5));
        assert_eq!(comment_expiry(Some(7), None), Some(7));
        assert_eq!(comment_expiry(None, None), None);
    }
}

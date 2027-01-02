//! Which parts of a message are words to be spelled.

use std::borrow::Cow;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Script {
    Latin,
    Cyrillic,
    Greek,
    Armenian,
    Hebrew,
    Arabic,
}

impl Script {
    /// None for a language written without spaces, or in a script not told apart here.
    pub(crate) fn of_language(tag: &str) -> Option<Self> {
        let mut parts = tag.split(['-', '_']);
        let language = parts.next().unwrap_or("").to_ascii_lowercase();
        if parts.any(|p| p.eq_ignore_ascii_case("latn")) {
            return Some(Self::Latin);
        }
        Some(match language.as_str() {
            "ru" | "uk" | "be" | "bg" | "mk" | "sr" | "kk" | "ky" | "mn" | "tg" => Self::Cyrillic,
            "el" => Self::Greek,
            "hy" => Self::Armenian,
            "he" | "yi" => Self::Hebrew,
            "ar" | "fa" | "ur" => Self::Arabic,
            "ja" | "zh" | "ko" | "th" | "lo" | "km" | "my" | "hi" | "mr" | "ne" | "bn" | "ta" | "te" | "kn" | "ml" | "gu"
            | "pa" | "ka" | "am" => return None,
            _ => Self::Latin,
        })
    }

    fn has(self, c: char) -> bool {
        let c = u32::from(c);
        match self {
            Self::Latin => matches!(c, 0x41..=0x24F | 0x1E00..=0x1EFF),
            Self::Cyrillic => matches!(c, 0x400..=0x52F),
            Self::Greek => matches!(c, 0x370..=0x3FF | 0x1F00..=0x1FFF),
            Self::Armenian => matches!(c, 0x531..=0x58F),
            Self::Hebrew => matches!(c, 0x591..=0x5F4),
            Self::Arabic => matches!(c, 0x610..=0x6FF | 0x750..=0x77F),
        }
    }

    pub(crate) fn holds(self, word: &str) -> bool {
        word.chars().filter(|c| c.is_alphabetic()).all(|c| self.has(c))
    }
}

/// Combining marks, which `is_alphabetic` leaves out for some scripts.
fn mark(c: char) -> bool {
    matches!(u32::from(c), 0x300..=0x36F | 0x483..=0x489 | 0x591..=0x5C7 | 0x610..=0x61A | 0x64B..=0x65F | 0x670 | 0x6D6..=0x6ED)
}

fn apostrophe(c: char) -> bool {
    c == '\'' || c == '\u{2019}'
}

/// A word as dictionaries spell it: the straight apostrophe.
pub(crate) fn plain(word: &str) -> Cow<'_, str> {
    if word.contains('\u{2019}') { Cow::Owned(word.replace('\u{2019}', "'")) } else { Cow::Borrowed(word) }
}

/// All capitals: an acronym or emphasis, which the system checkers leave alone.
pub(crate) fn shouted(word: &str) -> bool {
    word.chars().any(char::is_uppercase) && !word.chars().any(char::is_lowercase)
}

/// Whether a run between spaces is an address of some kind rather than prose.
fn technical(token: &str) -> bool {
    let token = token.trim_start_matches(['(', '[', '{', '"', '\'', '\u{201C}', '\u{2018}', '*', '_', '~']);
    let token = token.trim_end_matches([')', ']', '}', '"', '\'', '\u{201D}', '\u{2019}', '*', '_', '~', '.', ',', '!', '?', ';', ':']);
    token.starts_with(['@', '#', ':', '/', '\\', '$'])
        || token.contains("://")
        || token.contains(['@', '_', '\\', '='])
        // A dot or slash inside: a domain, a file, a path.
        || token.split('.').filter(|p| p.chars().count() >= 2).count() >= 2
        || token.split('/').count() > 2
}

/// Each word of `text` with its byte offset: letters, with inner apostrophes and hyphens.
pub(crate) fn each<'a>(text: &'a str, mut found: impl FnMut(usize, &'a str)) {
    for token in text.split(char::is_whitespace) {
        if token.is_empty() || technical(token) {
            continue;
        }
        let base = token.as_ptr() as usize - text.as_ptr() as usize;
        let inner = |c: char| c.is_alphanumeric() || mark(c) || apostrophe(c) || c == '-';
        let mut rest = token;
        let mut at = base;
        while let Some(start) = rest.find(|c: char| c.is_alphanumeric()) {
            let tail = &rest[start..];
            let end = tail.find(|c| !inner(c)).unwrap_or(tail.len());
            let word = tail[..end].trim_end_matches(|c| apostrophe(c) || c == '-');
            if !word.chars().any(|c| c.is_numeric()) {
                found(at + start, word);
            }
            at += start + end;
            rest = &tail[end..];
        }
    }
}

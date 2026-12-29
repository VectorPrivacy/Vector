//! The soft keyboard's side of a text field. Kotlin keeps a copy of the focused field that its
//! `InputConnection` edits, the way Android keyboards expect; after each edit it reports the
//! copy's new state, and the difference from the last state becomes one replacement in GPUI.
//! Whatever GPUI changes itself is sent back under a new revision. An edit that names an older
//! one was typed before the keyboard saw it, so only what was typed carries over.

use crate::bridge;
use gpui::{Autocapitalize, PlatformInputHandler, TextInputAction, TextInputConfiguration};
use std::{collections::VecDeque, ops::Range};

/// A field in UTF-16 code units, as both sides index it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Field {
    pub text: Vec<u16>,
    pub selection: (usize, usize),
    pub composing: Option<(usize, usize)>,
}

impl Field {
    pub fn read(handler: &mut PlatformInputHandler) -> Option<Self> {
        let mut adjusted = None;
        let text: Vec<u16> = handler.text_for_range(0..usize::MAX, &mut adjusted)?.encode_utf16().collect();
        let len = text.len();
        let selection = handler
            .selected_text_range(false)
            .map(|s| (s.range.start.min(len), s.range.end.min(len)))
            .unwrap_or((len, len));
        let composing = handler
            .marked_text_range()
            .filter(|r| r.start < r.end && r.end <= len)
            .map(|r| (r.start, r.end));
        Some(Self { text, selection, composing })
    }

    pub fn from_keyboard(text: &str, selection: (i32, i32), composing: (i32, i32)) -> Self {
        let text: Vec<u16> = text.encode_utf16().collect();
        let clamp = |v: i32| (v.max(0) as usize).min(text.len());
        let (a, b) = (clamp(selection.0), clamp(selection.1));
        let composing = (composing.0 >= 0 && composing.1 > composing.0)
            .then(|| (clamp(composing.0), clamp(composing.1)))
            .filter(|(s, e)| s < e);
        Self { selection: (a.min(b), a.max(b)), composing, text }
    }

    pub fn send(&self, revision: i32) {
        let (cs, ce) = self.composing.map_or((-1, -1), |(s, e)| (s as i32, e as i32));
        bridge::set_text_state(
            &String::from_utf16_lossy(&self.text),
            (self.selection.0 as i32, self.selection.1 as i32),
            (cs, ce),
            revision,
        );
    }
}

/// How far back an edit can name the state it was made on.
const KEPT: usize = 8;

/// The states the keyboard's copy has held.
#[derive(Default)]
pub(crate) struct History {
    revision: i32,
    sent: VecDeque<(i32, Field)>,
    /// The keyboard's last edit, and the revision it was made on.
    typed: Option<(i32, Field)>,
}

impl History {
    pub fn revision(&self) -> i32 {
        self.revision
    }

    /// Numbers a state on its way to the keyboard.
    pub fn send(&mut self, field: &Field) -> i32 {
        self.revision = self.revision.wrapping_add(1);
        if self.sent.len() == KEPT {
            self.sent.pop_front();
        }
        self.sent.push_back((self.revision, field.clone()));
        self.revision
    }

    /// Notes an edit made on `seen`, and returns what the copy held before it.
    pub fn typed(&mut self, seen: i32, edited: &Field) -> Option<Field> {
        let before = match self.typed.replace((seen, edited.clone())) {
            Some((on, field)) if on == seen => Some(field),
            _ => None,
        };
        before.or_else(|| self.sent.iter().find(|(r, _)| *r == seen).map(|(_, f)| f.clone()))
    }
}

/// An edit from `base` to `edited`, carried over to `now`, which changed meanwhile: typed text
/// goes in at the caret; a replacement applies only where what it replaced is still before it.
pub(crate) fn rebase(base: &[u16], edited: &[u16], now: &Field) -> Option<(Range<usize>, String)> {
    let (old, new) = changed(base, edited);
    if new.is_empty() && old.is_empty() {
        return None;
    }
    let text = String::from_utf16_lossy(&edited[new]);
    let (start, end) = now.selection;
    let removed = &base[old];
    if removed.is_empty() {
        return Some((start..end, text));
    }
    (start == end && now.text[..start].ends_with(removed)).then(|| (start - removed.len()..start, text))
}

/// What changed from `old` to `new`: the replaced range in `old` and its replacement's range
/// in `new`.
pub(crate) fn changed(old: &[u16], new: &[u16]) -> (Range<usize>, Range<usize>) {
    let mut prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    // Neither end may part an emoji's two halves.
    if prefix > 0 && (0xD800..0xDC00).contains(&old[prefix - 1]) {
        prefix -= 1;
    }
    let room = old.len().min(new.len()) - prefix;
    let mut suffix = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    if suffix > 0 && (0xDC00..0xE000).contains(&old[old.len() - suffix]) {
        suffix -= 1;
    }
    (prefix..old.len() - suffix, prefix..new.len() - suffix)
}

/// What to replace so that `new`'s composing region ends up marked: the change widened to it,
/// or the region alone when the keyboard only picked up a word already there.
fn marked_span(old: &[u16], new: &[u16], (cs, ce): (usize, usize)) -> (usize, usize) {
    let (old_range, new_range) = changed(old, new);
    if old_range.is_empty() && new_range.is_empty() {
        (cs, ce)
    } else {
        (new_range.start.min(cs), new_range.end.max(ce))
    }
}

/// Applies the keyboard's edit from `old` to `new` to GPUI's field.
pub(crate) fn apply(handler: &mut PlatformInputHandler, old: &Field, new: &Field) {
    edit(handler, old, new);
    place_caret(handler, new);
}

/// A keyboard moves the cursor without editing (a slide along its space bar).
fn place_caret(handler: &mut PlatformInputHandler, new: &Field) {
    // Its positions mean nothing in text the field rewrote.
    if let Some(now) = Field::read(handler)
        && now.text == new.text
        && now.selection != new.selection
    {
        handler.set_selected_text_range(new.selection.0..new.selection.1);
    }
}

fn edit(handler: &mut PlatformInputHandler, old: &Field, new: &Field) {
    let (old_range, new_range) = changed(&old.text, &new.text);
    if let Some((cs, ce)) = new.composing {
        // The marked text is the replacement, so the change widens to the composing region.
        let (start, end) = marked_span(&old.text, &new.text, (cs, ce));
        // Past `end` both texts agree, so `end` sits at `end - growth` in the old one.
        let growth = new.text.len() as isize - old.text.len() as isize;
        let old_end = (end as isize - growth).clamp(start as isize, old.text.len() as isize) as usize;
        let text = String::from_utf16_lossy(&new.text[start..end]);
        let selected = new.selection.0.saturating_sub(start)..new.selection.1.saturating_sub(start);
        handler.replace_and_mark_text_in_range(Some(start..old_end), &text, Some(selected));
        return;
    }
    if old_range.is_empty() && new_range.is_empty() {
        if old.composing.is_some() {
            handler.unmark_text();
        }
        return;
    }
    let text = String::from_utf16_lossy(&new.text[new_range]);
    handler.replace_text_in_range(Some(old_range), &text);
}

/// The configuration in one int for the bridge: bit 0 autocorrect, bit 1 suggestions, bits 2-3
/// capitalisation, bits 4-7 the action key, bit 8 a number pad, bit 9 a secret, bit 10 pictures.
pub(crate) fn options(config: &TextInputConfiguration) -> i32 {
    let caps = match config.autocapitalize {
        Autocapitalize::None => 0,
        Autocapitalize::Words => 1,
        Autocapitalize::Sentences => 2,
        Autocapitalize::Characters => 3,
    };
    let action = match config.input_action {
        TextInputAction::Unspecified => 0,
        TextInputAction::Enter => 1,
        TextInputAction::Done => 2,
        TextInputAction::Go => 3,
        TextInputAction::Next => 4,
        TextInputAction::Previous => 5,
        TextInputAction::Search => 6,
        TextInputAction::Send => 7,
    };
    let kind = (config.number_pad as i32) << 8 | (config.secret as i32) << 9 | (config.pictures as i32) << 10;
    config.autocorrect as i32 | (config.suggestions as i32) << 1 | caps << 2 | action << 4 | kind
}

#[cfg(test)]
mod tests {
    use super::*;

    fn u(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn a_typed_letter_is_an_insertion() {
        assert_eq!(changed(&u("helo"), &u("hello")), (3..3, 3..4));
    }

    #[test]
    fn a_deletion_replaces_with_nothing() {
        assert_eq!(changed(&u("hello"), &u("helo")), (3..4, 3..3));
    }

    #[test]
    fn repeated_letters_do_not_overlap_prefix_and_suffix() {
        assert_eq!(changed(&u("aa"), &u("aaa")), (2..2, 2..3));
        assert_eq!(changed(&u("aaa"), &u("aa")), (2..3, 2..2));
    }

    #[test]
    fn composing_a_word_already_there_marks_only_it() {
        let text = u("bravo bravo charlie");
        assert_eq!(marked_span(&text, &text, (0, 5)), (0, 5));
        // A letter typed onto it widens to the change.
        assert_eq!(marked_span(&u("bravo x"), &u("bravoz x"), (0, 6)), (0, 6));
    }

    fn field(text: &str) -> Field {
        let end = u(text).len();
        Field { text: u(text), selection: (end, end), composing: None }
    }

    fn typed_over(base: &str, edited: &str, now: &str) -> Option<String> {
        let now = field(now);
        rebase(&u(base), &u(edited), &now).map(|(range, text)| {
            let mut out = now.text.clone();
            out.splice(range, u(&text));
            String::from_utf16(&out).unwrap()
        })
    }

    #[test]
    fn a_late_edit_never_brings_back_what_was_sent() {
        assert_eq!(typed_over("see you", "see you", ""), None);
        assert_eq!(typed_over("see you", "see you!", "").as_deref(), Some("!"));
        assert_eq!(typed_over("see yuo", "see you", ""), None);
        assert_eq!(typed_over("see you", "see yo", ""), None);
    }

    #[test]
    fn a_late_correction_applies_where_its_word_still_is() {
        assert_eq!(typed_over("teh", "the", "so teh").as_deref(), Some("so the"));
        assert_eq!(typed_over("helo", "hel", "helo").as_deref(), Some("hel"));
    }

    #[test]
    fn an_edit_finds_the_state_it_was_made_on() {
        let mut history = History::default();
        let first = history.send(&field("hello"));
        let second = history.send(&field(""));
        assert_eq!(history.typed(first, &field("hello!")), Some(field("hello")));
        assert_eq!(history.typed(first, &field("hello!?")), Some(field("hello!")));
        assert_eq!(history.typed(second, &field("a")), Some(field("")));
    }

    #[test]
    fn a_change_never_parts_an_emoji() {
        assert_eq!(changed(&u("\u{1F600}"), &u("\u{1F602}\u{1F600}")), (0..0, 0..2));
        assert_eq!(changed(&u("\u{1F600}"), &u("\u{1F602}")), (0..2, 0..2));
    }

    #[test]
    fn an_unchanged_field_changes_nothing() {
        assert_eq!(changed(&u("same"), &u("same")), (4..4, 4..4));
    }
}

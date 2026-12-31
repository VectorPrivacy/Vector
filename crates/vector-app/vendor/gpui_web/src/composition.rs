//! Which part of a composition the IME is converting. Browsers report only the caret, which an
//! IME puts at the start of that part, so its end is learnt from what changes and where the caret
//! has been. Offsets are UTF-16 code units from the composition's start.

use std::ops::Range;

#[derive(Default)]
pub(crate) struct Composition {
    text: Vec<u16>,
    caret: usize,
    converting: bool,
    /// Where the part being converted starts, and how much text is known to follow it.
    part: Option<(usize, Option<usize>)>,
}

impl Composition {
    /// Takes the composition as the browser now holds it, with its selection, and answers the
    /// range to show as picked: empty where there is only a caret.
    pub(crate) fn update(&mut self, text: &str, selection: Range<usize>) -> Range<usize> {
        let text: Vec<u16> = text.encode_utf16().collect();
        let length = text.len();
        let caret = selection.start.min(length);
        let changed = text != self.text;
        // Conversion is what sends a caret typing at the end back into the text.
        if caret >= length {
            self.converting = false;
        } else if changed && !self.text.is_empty() && self.caret == self.text.len() {
            self.converting = true;
        }
        let range = if selection.end > selection.start {
            caret..selection.end.min(length)
        } else if !self.converting {
            self.part = None;
            caret..caret
        } else {
            let tail = match self.part {
                Some((start, tail)) if start == caret && changed => {
                    let common = self.text.iter().rev().zip(text.iter().rev()).take_while(|(a, b)| a == b).count();
                    let common = common.min(length - caret - 1).min(self.text.len().saturating_sub(caret + 1));
                    Some(tail.map_or(common, |t| t.min(common)))
                }
                Some((start, tail)) if start == caret => tail,
                // Stepping back: this part ends where the one just left began.
                Some((start, _)) if caret < start && !changed => Some(length - start),
                _ => None,
            };
            self.part = Some((caret, tail));
            caret..length - tail.unwrap_or(0).min(length - caret - 1)
        };
        self.text = text;
        self.caret = caret;
        range
    }
}

#[cfg(test)]
mod tests {
    use super::Composition;

    #[test]
    fn typing_shows_only_a_caret() {
        let mut c = Composition::default();
        assert_eq!(c.update("k", 1..1), 1..1);
        assert_eq!(c.update("かん", 2..2), 2..2);
        // Editing inside what was typed is no conversion.
        assert_eq!(c.update("かん", 1..1), 1..1);
    }

    #[test]
    fn a_converted_word_is_picked_whole() {
        let mut c = Composition::default();
        c.update("かんじ", 3..3);
        assert_eq!(c.update("感じ", 0..0), 0..2);
        assert_eq!(c.update("漢字", 0..0), 0..2);
        assert_eq!(c.update("かんじ", 0..0), 0..3);
    }

    #[test]
    fn clauses_narrow_as_candidates_change() {
        let mut c = Composition::default();
        c.update("わたしはかんじをべんきょう", 13..13);
        c.update("私は感じを勉強", 0..0);
        assert_eq!(c.update("私は感じを勉強", 2..2), 2..7);
        assert_eq!(c.update("私は漢字を勉強", 2..2), 2..4);
        assert_eq!(c.update("私は幹事を勉強", 2..2), 2..4);
        // The first clause ends where the second began.
        assert_eq!(c.update("私は幹事を勉強", 0..0), 0..2);
    }

    #[test]
    fn a_selection_the_browser_reports_is_used_as_it_is() {
        let mut c = Composition::default();
        assert_eq!(c.update("私は漢字", 2..4), 2..4);
    }
}

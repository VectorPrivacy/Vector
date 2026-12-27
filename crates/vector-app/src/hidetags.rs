//! Colour tags kept out of sight while composing: the text as it reads without them, offsets
//! between the two, and edits made to what reads that keep every tag paired.

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

/// The hidden tags of a text, in order; `true` for an opening one.
#[derive(Default, Debug)]
pub struct Hidden {
    tags: Vec<(Range<usize>, bool)>,
}

impl Hidden {
    pub fn of(src: &str) -> Self {
        let mut tags: Vec<(Range<usize>, bool)> = vector_core::text_color::markup_pairs(src)
            .into_iter()
            .filter(|p| !src[p.open.end..p.close.start].trim().is_empty())
            .flat_map(|p| [(p.open, true), (p.close, false)])
            .collect();
        tags.sort_by_key(|t| t.0.start);
        Self { tags }
    }

    pub fn is_empty(&self) -> bool {
        self.tags.is_empty()
    }

    pub fn ranges(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        self.tags.iter().map(|t| t.0.clone())
    }

    /// `range` of the text as it reads.
    pub fn read(&self, src: &str, range: Range<usize>) -> String {
        let mut out = String::with_capacity(range.len());
        let mut at = range.start;
        for (t, _) in &self.tags {
            if t.end <= at || t.start >= range.end {
                continue;
            }
            out.push_str(&src[at..t.start.max(at)]);
            at = t.end;
        }
        if at < range.end {
            out.push_str(&src[at..range.end]);
        }
        out
    }

    /// Where `offset` falls in the text as it reads.
    pub fn to_view(&self, offset: usize) -> usize {
        let before = self.tags.iter().take_while(|t| t.0.start < offset);
        offset - before.map(|t| t.0.end.min(offset) - t.0.start).sum::<usize>()
    }

    /// The first source offset that reads at `view`, ahead of any tag there.
    fn first(&self, view: usize) -> usize {
        let mut skipped = 0;
        for (t, _) in &self.tags {
            if t.start - skipped >= view {
                break;
            }
            skipped += t.len();
        }
        view + skipped
    }

    /// `offset` moved over the tags right after it; only closing ones unless `all`.
    fn after(&self, mut offset: usize, all: bool) -> usize {
        for (t, open) in &self.tags {
            if t.start == offset && (all || !open) {
                offset = t.end;
            }
        }
        offset
    }

    /// Where a caret at `view` sits: outside a colour that starts or ends there, so what is
    /// typed beside coloured words is plain.
    pub fn caret(&self, view: usize) -> usize {
        self.after(self.first(view), false)
    }

    /// The source between two places in the text as it reads, less any tag at its edges.
    pub fn span(&self, view: Range<usize>) -> Range<usize> {
        if view.is_empty() {
            let at = self.caret(view.start);
            return at..at;
        }
        self.after(self.first(view.start), true)..self.first(view.end)
    }

    /// Replaces `view` of the text as it reads with `new`. Only what differs is written, so a
    /// word corrected in place keeps its colour; a colour left around nothing goes.
    pub fn replace(&self, src: &str, view: Range<usize>, new: &str) -> String {
        let whole = self.span(view.clone());
        let old = self.read(src, whole);
        let lead: usize = old.graphemes(true).zip(new.graphemes(true)).take_while(|(a, b)| a == b).map(|(a, _)| a.len()).sum();
        let tail: usize = old[lead..]
            .graphemes(true)
            .rev()
            .zip(new[lead..].graphemes(true).rev())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a.len())
            .sum();
        let cut = self.span(view.start + lead..view.end - tail);
        let mut out = String::with_capacity(src.len() + new.len());
        out.push_str(&src[..cut.start]);
        out.push_str(&new[lead..new.len() - tail]);
        for (t, _) in self.tags.iter().filter(|(t, _)| t.start >= cut.start && t.end <= cut.end) {
            out.push_str(&src[t.clone()]);
        }
        out.push_str(&src[cut.end..]);
        if self.is_empty() { out } else { swept(out) }
    }

    /// `range` for the clipboard: its own whole pairs, and no half of one.
    pub fn copied(&self, src: &str, range: Range<usize>) -> String {
        let words = self.span(self.to_view(range.start)..self.to_view(range.end));
        let pairs = vector_core::text_color::markup_pairs(src);
        // Tags at the edges are taken along with the words they colour whole.
        let mut range = words;
        while let Some(p) = pairs.iter().find(|p| {
            let (starts, ends) = (p.open.end == range.start, p.close.start == range.end);
            starts && ends || starts && p.close.end <= range.end || ends && p.open.start >= range.start
        }) {
            range = range.start.min(p.open.start)..range.end.max(p.close.end);
        }
        let mut halves: Vec<&Range<usize>> = pairs
            .iter()
            .filter(|p| (p.open.start < range.start) != (p.close.end > range.end))
            .flat_map(|p| [&p.open, &p.close])
            .filter(|t| t.start >= range.start && t.end <= range.end)
            .collect();
        halves.sort_by_key(|t| t.start);
        let mut out = String::with_capacity(range.len());
        let mut at = range.start;
        for t in halves {
            out.push_str(&src[at..t.start]);
            at = t.end;
        }
        out.push_str(&src[at..range.end]);
        out
    }
}

/// `src` without the colour pairs that hold no visible character.
fn swept(mut src: String) -> String {
    loop {
        let pairs = vector_core::text_color::markup_pairs(&src);
        let Some(p) = pairs.iter().find(|p| src[p.open.end..p.close.start].trim().is_empty()) else { return src };
        src.replace_range(p.close.clone(), "");
        src.replace_range(p.open.clone(), "");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "say <color #ff0000>hi there</color> now";

    fn view(src: &str) -> String {
        Hidden::of(src).read(src, 0..src.len())
    }

    fn put(src: &str, view: Range<usize>, new: &str) -> String {
        Hidden::of(src).replace(src, view, new)
    }

    #[test]
    fn reads_without_its_tags_and_maps_both_ways() {
        let h = Hidden::of(SRC);
        assert_eq!(view(SRC), "say hi there now");
        assert_eq!(&SRC[h.span(4..12)], "hi there");
        assert_eq!(h.to_view(SRC.find("there").unwrap()), 7);
        assert_eq!(h.caret(4), 4, "before the colour");
        assert!(SRC[h.caret(12)..].starts_with(" now"), "after the colour");
        for v in 0..=view(SRC).len() {
            assert_eq!(h.to_view(h.caret(v)), v);
        }
    }

    #[test]
    fn typing_beside_a_colour_is_plain_and_inside_it_is_coloured() {
        assert_eq!(put(SRC, 12..12, "!"), "say <color #ff0000>hi there</color>! now");
        assert_eq!(put(SRC, 4..4, "x"), "say x<color #ff0000>hi there</color> now");
        assert_eq!(put(SRC, 6..6, "!"), "say <color #ff0000>hi! there</color> now");
    }

    #[test]
    fn a_word_corrected_in_place_keeps_its_colour() {
        assert_eq!(put("a <rainbow>teh</rainbow> b", 2..5, "the"), "a <rainbow>the</rainbow> b");
        assert_eq!(put("he<rainbow>lo</rainbow>", 0..4, "hello"), "he<rainbow>llo</rainbow>");
    }

    #[test]
    fn deleting_across_an_edge_keeps_the_pair_and_deleting_all_drops_it() {
        assert_eq!(put(SRC, 2..6, ""), "sa<color #ff0000> there</color> now");
        assert_eq!(put(SRC, 4..12, ""), "say  now");
        assert_eq!(put(SRC, 0..16, ""), "");
    }

    #[test]
    fn a_copy_never_holds_half_a_pair() {
        let h = Hidden::of(SRC);
        let at = SRC.find("there").unwrap();
        assert_eq!(h.copied(SRC, at..at + 5), "there");
        assert_eq!(h.copied(SRC, 0..at + 5), SRC[..SRC.len() - 4].to_string());
        assert_eq!(h.copied(SRC, 0..at), "say hi ");
        assert_eq!(h.copied(SRC, 4..SRC.len()), SRC[4..].to_string());
        assert_eq!(h.copied(SRC, 0..SRC.len()), SRC);
    }

    #[test]
    fn tags_quoted_as_code_stay_in_sight() {
        for src in ["```\n<color #ff0000>x</color>\n```", "`<rainbow>x</rainbow>`", "<rainbow>x", "a </color> b"] {
            assert!(Hidden::of(src).is_empty(), "{src}");
        }
    }

    /// Any run of edits and colourings reads as the same edits made to plain text.
    #[test]
    fn random_edits_read_like_plain_text() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n.max(1) as u64) as usize
        };
        let words = ["a", "é", "😀", " ", "hello", "wörld ", "\n", "", ""];
        for _ in 0..1500 {
            let (mut src, mut plain) = ("one two three four".to_string(), "one two three four".to_string());
            for _ in 0..12 {
                let edge = |s: &str, n: usize| s.grapheme_indices(true).map(|g| g.0).chain([s.len()]).nth(n).unwrap_or(s.len());
                let count = plain.graphemes(true).count() + 1;
                let (a, b) = (edge(&plain, next(count)), edge(&plain, next(count)));
                let r = a.min(b)..a.max(b);
                let hidden = Hidden::of(&src);
                if next(3) == 0 {
                    let with = [crate::marks::Paint::Rainbow, crate::marks::Paint::Solid("#ff0000".into())][next(2)].clone();
                    src = crate::marks::paint(&src, hidden.span(r), &with).0;
                } else {
                    let new = words[next(words.len())];
                    src = hidden.replace(&src, r.clone(), new);
                    plain.replace_range(r, new);
                }
                assert_eq!(view(&src), plain, "{src:?}");
            }
        }
    }
}

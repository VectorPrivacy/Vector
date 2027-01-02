//! The composer's formatting shortcuts write markdown into the text, as the desktop's
//! `cmpToggleMark` does: each line of the selection is marked on its trimmed text, or the
//! mark comes off every line when all of them already carry it.

use std::ops::Range;

use vector_core::text_color::{Effect, MarkupPair};

/// Whether `mark` already wraps `src[from..to]`, around it (`outer`) or as the selection's own
/// ends. Stars count as a run, so `***x***` is both bold and italic.
fn state(src: &str, from: usize, to: usize, mark: &str, shut: &str) -> (bool, bool) {
    let b = src.as_bytes();
    if mark == shut && (mark == "*" || mark == "**") {
        let before = b[..from].iter().rev().take_while(|&&c| c == b'*').count();
        let after = b[to..].iter().take_while(|&&c| c == b'*').count();
        let mut k = before.min(after);
        let mut outer = true;
        if k == 0 {
            let lead = b[from..to].iter().take_while(|&&c| c == b'*').count();
            let trail = b[from + lead..to].iter().rev().take_while(|&&c| c == b'*').count();
            if lead.min(trail) > 0 {
                k = lead.min(trail);
                outer = false;
            }
        }
        let active = if mark == "**" { k >= 2 } else { k == 1 || k >= 3 };
        return (active, outer);
    }
    let (n, k) = (mark.len(), shut.len());
    let (m, e) = (mark.as_bytes(), shut.as_bytes());
    if from >= n && &b[from - n..from] == m && b.len() >= to + k && &b[to..to + k] == e {
        return (true, true);
    }
    let inner = to - from > n + k && &b[from..from + n] == m && &b[to - k..to] == e;
    (inner, !inner)
}

/// The trimmed text of each non-blank line the selection touches.
fn segments(src: &str, sel: &Range<usize>) -> Vec<(usize, usize)> {
    let mut segs = Vec::new();
    let mut a = sel.start;
    while a < sel.end {
        let b = src[a..].find('\n').map_or(sel.end, |i| (a + i).min(sel.end));
        let line = &src[a..b];
        let lead = line.len() - line.trim_start().len();
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            segs.push((a + lead, a + lead + trimmed.len()));
        }
        a = b + 1;
    }
    segs
}

/// Whether every line of `sel` already carries `mark`.
pub fn is_on(src: &str, sel: &Range<usize>, mark: &str) -> bool {
    is_on_pair(src, sel, mark, mark)
}

/// [`is_on`] for a mark that opens and closes differently, like `<u>`.
pub fn is_on_pair(src: &str, sel: &Range<usize>, open: &str, shut: &str) -> bool {
    let segs = segments(src, sel);
    !segs.is_empty() && segs.iter().all(|&(f, t)| state(src, f, t, open, shut).0)
}

/// Toggle `mark` over `sel`; the new text and the selection over the same words.
pub fn toggle(src: &str, sel: Range<usize>, mark: &str) -> (String, Range<usize>) {
    toggle_pair(src, sel, mark, mark)
}

/// [`toggle`] for a mark that opens and closes differently.
pub fn toggle_pair(src: &str, sel: Range<usize>, open: &str, shut: &str) -> (String, Range<usize>) {
    let (n, k) = (open.len(), shut.len());
    let segs = segments(src, &sel);
    if segs.is_empty() {
        let out = format!("{}{open}{shut}{}", &src[..sel.start], &src[sel.end..]);
        return (out, sel.start + n..sel.start + n);
    }
    let states: Vec<_> = segs.iter().map(|&(f, t)| state(src, f, t, open, shut)).collect();
    let off = states.iter().all(|s| s.0);
    let mut out = src.to_string();
    let mut shift: isize = 0;
    let mut range: Option<Range<usize>> = None;
    for (&(f, t), &(active, outer)) in segs.iter().zip(&states) {
        let mut from = (f as isize + shift) as usize;
        let mut to = (t as isize + shift) as usize;
        if off && outer {
            out = format!("{}{}{}", &out[..from - n], &out[from..to], &out[to + k..]);
            from -= n;
            to -= n;
            shift -= (n + k) as isize;
        } else if off {
            out = format!("{}{}{}", &out[..from], &out[from + n..to - k], &out[to..]);
            to -= n + k;
            shift -= (n + k) as isize;
        } else if !active {
            out = format!("{}{open}{}{shut}{}", &out[..from], &out[from..to], &out[to..]);
            if outer {
                from += n;
                to += n;
            } else {
                to += n + k;
            }
            shift += (n + k) as isize;
        }
        range = Some(range.map_or(from..to, |r| r.start..to));
    }
    (out, range.unwrap_or(sel))
}

/// The whole lines `sel` touches, as byte offsets.
fn lines_of(src: &str, sel: &Range<usize>) -> Range<usize> {
    let from = src[..sel.start].rfind('\n').map_or(0, |i| i + 1);
    let to = if sel.end > sel.start && src.as_bytes()[sel.end - 1] == b'\n' { sel.end - 1 } else { sel.end };
    let to = src[to..].find('\n').map_or(src.len(), |i| to + i);
    from..to
}

/// Whether every non-blank line `sel` touches is a quote.
pub fn is_quoted(src: &str, sel: &Range<usize>) -> bool {
    let lines = &src[lines_of(src, sel)];
    let mut any = false;
    for l in lines.split('\n').filter(|l| !l.trim().is_empty()) {
        any = true;
        if !l.starts_with("> ") && l != ">" {
            return false;
        }
    }
    any
}

/// Put `> ` on each non-blank line `sel` touches, or take it off when they all carry it.
pub fn toggle_quote(src: &str, sel: Range<usize>) -> (String, Range<usize>) {
    let span = lines_of(src, &sel);
    let off = is_quoted(src, &sel);
    let body = &src[span.clone()];
    let lines: Vec<String> = body
        .split('\n')
        .map(|l| {
            if l.trim().is_empty() {
                l.to_string()
            } else if off {
                l.strip_prefix("> ").or_else(|| l.strip_prefix('>')).unwrap_or(l).to_string()
            } else {
                format!("> {l}")
            }
        })
        .collect();
    let new = lines.join("\n");
    let end = span.start + new.len();
    let out = format!("{}{new}{}", &src[..span.start], &src[span.end..]);
    (out, span.start..end)
}

/// How a run of text is coloured: the three forms the colour markup takes.
#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    Solid(String),
    Rainbow,
    Gradient(String, String),
}

/// An effect and its stops: what makes two runs the same colour, however they're spelled.
type Key = (Effect, Vec<String>);

impl Paint {
    fn tag(&self) -> &'static str {
        match self {
            Paint::Solid(_) => "color",
            Paint::Rainbow => "rainbow",
            Paint::Gradient(..) => "gradient",
        }
    }

    fn open(&self) -> String {
        match self {
            Paint::Solid(h) => format!("<color {h}>"), // i18n-exempt: markup
            Paint::Rainbow => "<rainbow>".to_string(),
            Paint::Gradient(a, b) => format!("<gradient {a} {b}>"), // i18n-exempt: markup
        }
    }

    fn shut(&self) -> String {
        format!("</{}>", self.tag())
    }

    fn key(&self) -> Key {
        match self {
            Paint::Solid(h) => (Effect::Solid, vec![h.to_ascii_lowercase()]),
            Paint::Rainbow => (Effect::Rainbow, Vec::new()),
            Paint::Gradient(a, b) => (Effect::Gradient, vec![a.to_ascii_lowercase(), b.to_ascii_lowercase()]),
        }
    }

    fn of((effect, colors): &Key) -> Option<Self> {
        Some(match (effect, colors.as_slice()) {
            (Effect::Solid, [c]) => Paint::Solid(c.clone()),
            (Effect::Rainbow, []) => Paint::Rainbow,
            (Effect::Gradient, [a, b]) => Paint::Gradient(a.clone(), b.clone()),
            _ => return None,
        })
    }
}

/// `sel` shrunk off whitespace at both ends.
fn trimmed(src: &str, sel: &Range<usize>) -> Range<usize> {
    let s = &src[sel.clone()];
    let lead = s.len() - s.trim_start().len();
    let body = s.trim();
    sel.start + lead..sel.start + lead + body.len()
}

/// A character (or a whole inline code span) that a colour shows on.
struct Glyph {
    at: Range<usize>,
    /// The innermost pair around it.
    pair: Option<usize>,
}

/// The source as colour sees it: its tag pairs and what they colour. Whitespace, fenced
/// code and the tags themselves are no glyph, so a run never starts or ends on one.
struct Colouring {
    pairs: Vec<MarkupPair>,
    keys: Vec<Key>,
    glyphs: Vec<Glyph>,
}

impl Colouring {
    fn read(src: &str) -> Self {
        let pairs = vector_core::text_color::markup_pairs(src);
        let keys = pairs.iter().map(|p| (p.effect, p.colors.clone())).collect();
        let mut tag = vec![false; src.len()];
        let mut owner: Vec<Option<usize>> = vec![None; src.len()];
        // Ordered by open, so an inner pair overwrites the one around it.
        for (i, p) in pairs.iter().enumerate() {
            tag[p.open.clone()].fill(true);
            tag[p.close.clone()].fill(true);
            owner[p.open.end..p.close.start].fill(Some(i));
        }
        let code = vector_core::text_color::code_ranges(src);
        let mut code = code.iter().peekable();
        let mut glyphs = Vec::new();
        let mut at = 0;
        while let Some(c) = src[at..].chars().next() {
            while code.peek().is_some_and(|&&(_, e)| e <= at) {
                code.next();
            }
            let mut end = at + c.len_utf8();
            if let Some(&&(s, e)) = code.peek().filter(|&&&(s, _)| at >= s) {
                end = e;
                if src[s..].trim_start_matches(' ').starts_with("```") {
                    at = end;
                    continue;
                }
            }
            if !tag[at] && !c.is_whitespace() {
                glyphs.push(Glyph { at: at..end, pair: owner[at] });
            }
            at = end;
        }
        Self { pairs, keys, glyphs }
    }

    /// The glyphs `sel` touches, as a range of indices.
    fn within(&self, sel: &Range<usize>) -> Range<usize> {
        let from = self.glyphs.partition_point(|g| g.at.end <= sel.start);
        let to = self.glyphs.partition_point(|g| g.at.start < sel.end);
        from..to.max(from)
    }

    fn key(&self, glyph: usize) -> Option<&Key> {
        self.glyphs[glyph].pair.map(|p| &self.keys[p])
    }

    /// The bytes to rewrite so the glyphs in `picked` can take `with`: every pair they sit
    /// in, and any neighbour already wearing `with`, so the two join up.
    fn region(&self, picked: &Range<usize>, with: Option<&Key>) -> Range<usize> {
        let mut at = self.glyphs[picked.start].at.start..self.glyphs[picked.end - 1].at.end;
        loop {
            let was = at.clone();
            for p in &self.pairs {
                if p.open.start < at.end && p.close.end > at.start {
                    at = at.start.min(p.open.start)..at.end.max(p.close.end);
                }
            }
            if with.is_some() {
                let inside = self.within(&at);
                if inside.start > 0 && self.key(inside.start - 1) == with {
                    at.start = self.glyphs[inside.start - 1].at.start;
                }
                if inside.end < self.glyphs.len() && self.key(inside.end) == with {
                    at.end = self.glyphs[inside.end].at.end;
                }
            }
            if at == was {
                return at;
            }
        }
    }

    /// Give the glyphs `sel` touches the colour `with`, writing the result as tags that sit
    /// side by side. None when `sel` holds no glyph.
    fn recolour(&self, src: &str, sel: &Range<usize>, with: Option<&Paint>) -> Option<(String, Range<usize>)> {
        let picked = self.within(sel);
        if picked.is_empty() {
            return None;
        }
        let key = with.map(Paint::key);
        let region = self.region(&picked, key.as_ref());
        let inside = self.within(&region);
        let want = |g: usize| if picked.contains(&g) { key.as_ref() } else { self.key(g) };

        let mut tag_bytes: Vec<&Range<usize>> = self.pairs.iter().flat_map(|p| [&p.open, &p.close]).collect();
        tag_bytes.sort_by_key(|r| r.start);
        // The untouched source between two glyphs, less any tags in it.
        let gap = |out: &mut String, from: usize, to: usize| {
            let mut at = from;
            for t in tag_bytes.iter().filter(|t| t.start >= from && t.end <= to) {
                out.push_str(&src[at..t.start]);
                at = t.end;
            }
            out.push_str(&src[at..to]);
        };

        let mut out = src[..region.start].to_string();
        let (mut start, mut end) = (0, 0);
        let mut done = region.start;
        let mut first = inside.start;
        while first < inside.end {
            let colour = want(first);
            let mut last = first + 1;
            while last < inside.end && want(last) == colour {
                last += 1;
            }
            gap(&mut out, done, self.glyphs[first].at.start);
            let (open, shut) = match colour {
                Some(k) => self.spelling(src, first..last, k),
                None => Default::default(),
            };
            out.push_str(&open);
            let mut at = self.glyphs[first].at.start;
            for g in first..last {
                let glyph = &self.glyphs[g].at;
                gap(&mut out, at, glyph.start);
                if g == picked.start {
                    start = out.len();
                }
                out.push_str(&src[glyph.clone()]);
                if g + 1 == picked.end {
                    end = out.len();
                }
                at = glyph.end;
            }
            out.push_str(&shut);
            done = at;
            first = last;
        }
        gap(&mut out, done, region.end);
        out.push_str(&src[region.end..]);
        Some((out, start..end))
    }

    /// The tags for a run of one colour: as already typed where a pair of that colour is in
    /// the run, else freshly written.
    fn spelling(&self, src: &str, run: Range<usize>, key: &Key) -> (String, String) {
        if let Some(i) = run.clone().find_map(|g| self.glyphs[g].pair.filter(|&p| self.keys[p] == *key)) {
            let p = &self.pairs[i];
            let open = &src[p.open.clone()];
            // `random` draws afresh for every tag, so a split piece keeps the hue it showed.
            let whole = self.within(&(p.open.end..p.close.start)) == run;
            if whole || !open.to_ascii_lowercase().contains("random") {
                return (open.to_string(), src[p.close.clone()].to_string());
            }
        }
        Paint::of(key).map_or_else(Default::default, |p| (p.open(), p.shut()))
    }
}

/// The colouring every glyph of `sel` wears, when they all wear the same one.
pub fn painted(src: &str, sel: &Range<usize>) -> Option<Paint> {
    let c = Colouring::read(src);
    let mut picked = c.within(&trimmed(src, sel));
    let first = c.key(picked.next()?)?;
    picked.all(|g| c.key(g) == Some(first)).then(|| Paint::of(first))?
}

/// `sel` grown over the colour tags that hug it, so a mark goes around a coloured word instead of
/// inside its colour, and is found there again.
pub fn around_colour(src: &str, sel: &Range<usize>) -> Range<usize> {
    let mut at = trimmed(src, sel);
    let pairs = vector_core::text_color::markup_pairs(src);
    while let Some(p) = pairs.iter().find(|p| p.open.end == at.start && p.close.start == at.end) {
        at = p.open.start..p.close.end;
    }
    at
}

/// Whether any of `sel` is coloured.
pub fn coloured(src: &str, sel: &Range<usize>) -> bool {
    let c = Colouring::read(src);
    c.within(&trimmed(src, sel)).any(|g| c.key(g).is_some())
}

/// Colour `sel`. Tags never nest: a colour around part of the selection is split, and
/// neighbours of the same colour join. The selection stays on the words.
pub fn paint(src: &str, sel: Range<usize>, with: &Paint) -> (String, Range<usize>) {
    let sel = trimmed(src, &sel);
    Colouring::read(src).recolour(src, &sel, Some(with)).unwrap_or_else(|| (src.to_string(), sel))
}

/// `sel` with its colour taken off, the rest of each run keeping it; None when it has none.
pub fn unpaint(src: &str, sel: Range<usize>) -> Option<(String, Range<usize>)> {
    let sel = trimmed(src, &sel);
    let c = Colouring::read(src);
    c.within(&sel).any(|g| c.key(g).is_some()).then(|| c.recolour(src, &sel, None))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_goes_around_a_coloured_word_and_comes_off_again() {
        let src = "say <rainbow>hi</rainbow> now";
        let hi = src.find("hi").unwrap();
        let (bold, sel) = toggle(src, around_colour(src, &(hi..hi + 2)), "**");
        assert_eq!(bold, "say **<rainbow>hi</rainbow>** now");
        let inner = bold.find("hi").unwrap();
        assert_eq!(around_colour(&bold, &(inner..inner + 2)), sel);
        assert!(is_on(&bold, &sel, "**"));
        assert_eq!(toggle(&bold, sel, "**").0, src);
        // Part of the word is left as picked.
        assert_eq!(around_colour(src, &(hi..hi + 1)), hi..hi + 1);
    }

    #[test]
    fn wraps_and_unwraps() {
        assert_eq!(toggle("say hi now", 4..6, "**"), ("say **hi** now".into(), 6..8));
        assert_eq!(toggle("say **hi** now", 6..8, "**"), ("say hi now".into(), 4..6));
        assert_eq!(toggle("say **hi** now", 4..10, "**"), ("say hi now".into(), 4..6));
    }

    #[test]
    fn stars_count_as_a_run() {
        assert_eq!(toggle("**hi**", 2..4, "*"), ("***hi***".into(), 3..5));
        assert_eq!(toggle("***hi***", 3..5, "*"), ("**hi**".into(), 2..4));
        assert_eq!(toggle("***hi***", 3..5, "**"), ("*hi*".into(), 1..3));
    }

    #[test]
    fn empty_selection_drops_a_pair() {
        assert_eq!(toggle("ab", 1..1, "`"), ("a``b".into(), 2..2));
    }

    #[test]
    fn each_line_is_marked_trimmed() {
        assert_eq!(toggle(" a \nb", 0..5, "~~"), (" ~~a~~ \n~~b~~".into(), 3..11));
    }

    #[test]
    fn asymmetric_marks_toggle() {
        assert_eq!(toggle_pair("say hi now", 4..6, "<u>", "</u>"), ("say <u>hi</u> now".into(), 7..9));
        assert_eq!(toggle_pair("say <u>hi</u> now", 7..9, "<u>", "</u>"), ("say hi now".into(), 4..6));
        assert!(is_on_pair("say <u>hi</u> now", &(7..9), "<u>", "</u>"));
        assert!(!is_on_pair("say hi now", &(4..6), "<u>", "</u>"));
    }

    #[test]
    fn marks_report_their_state() {
        assert!(is_on("a **b** c", &(4..5), "**"));
        assert!(!is_on("a **b** c", &(4..5), "*"));
        assert!(!is_on("abc", &(0..0), "**"));
    }

    #[test]
    fn quotes_toggle_per_line() {
        assert_eq!(toggle_quote("one\ntwo", 1..6), ("> one\n> two".into(), 0..11));
        assert_eq!(toggle_quote("> one\n> two", 3..9), ("one\ntwo".into(), 0..7));
        assert_eq!(toggle_quote("a\n\nb", 0..4), ("> a\n\n> b".into(), 0..8));
        assert!(is_quoted("> a", &(2..3)));
        assert!(!is_quoted("> a\nb", &(0..5)));
    }

    #[test]
    fn colour_wraps_swaps_and_clears() {
        let red = Paint::Solid("#ff0000".into());
        let (t, sel) = paint("say hi now", 4..6, &red);
        assert_eq!(t, "say <color #ff0000>hi</color> now");
        assert_eq!(&t[sel.clone()], "hi");
        assert_eq!(painted(&t, &sel), Some(red));
        let (t2, sel2) = paint(&t, sel.clone(), &Paint::Rainbow);
        assert_eq!(t2, "say <rainbow>hi</rainbow> now");
        assert_eq!(&t2[sel2.clone()], "hi");
        let (t3, sel3) = paint(&t2, sel2, &Paint::Gradient("#ff0000".into(), "#0000ff".into()));
        assert_eq!(t3, "say <gradient #ff0000 #0000ff>hi</gradient> now");
        let (t4, sel4) = unpaint(&t3, sel3).unwrap();
        assert_eq!((t4.as_str(), &t4[sel4]), ("say hi now", "hi"));
        assert!(unpaint("plain", 0..5).is_none());
        // The selection takes in the tags themselves.
        let (t5, _) = paint("<color #ff0000>hi</color>", 0..25, &Paint::Rainbow);
        assert_eq!(t5, "<rainbow>hi</rainbow>");
    }

    #[test]
    fn colour_trims_the_selection() {
        let (t, sel) = paint("a  hi  b", 1..7, &Paint::Rainbow);
        assert_eq!(t, "a  <rainbow>hi</rainbow>  b");
        assert_eq!(&t[sel], "hi");
    }

    fn red() -> Paint {
        Paint::Solid("#ff0000".into())
    }

    fn blue() -> Paint {
        Paint::Solid("#0000ff".into())
    }

    /// Paint the first `word` of `src`.
    fn over(src: &str, word: &str, with: &Paint) -> String {
        let at = src.find(word).unwrap();
        let (out, sel) = paint(src, at..at + word.len(), with);
        assert_eq!(&out[sel], word, "selection of {out:?}");
        out
    }

    #[test]
    fn colour_inside_a_run_splits_it() {
        let t = over("<color #ff0000>hello big world</color>", "big", &blue());
        assert_eq!(t, "<color #ff0000>hello</color> <color #0000ff>big</color> <color #ff0000>world</color>");
        assert_eq!(over(&t, "big", &red()), "<color #ff0000>hello big world</color>");
        let t = over("<rainbow>abcdef</rainbow>", "cd", &red());
        assert_eq!(t, "<rainbow>ab</rainbow><color #ff0000>cd</color><rainbow>ef</rainbow>");
        assert_eq!(over(&t, "cd", &Paint::Rainbow), "<rainbow>abcdef</rainbow>");
    }

    #[test]
    fn colour_across_runs_takes_them_all() {
        let src = "<color #ff0000>one two</color> <rainbow>three four</rainbow>";
        let from = src.find("two").unwrap();
        let to = src.find("three").unwrap() + 5;
        let (t, sel) = paint(src, from..to, &blue());
        assert_eq!(t, "<color #ff0000>one</color> <color #0000ff>two three</color> <rainbow>four</rainbow>");
        assert_eq!(&t[sel], "two three");
        // Half inside a tag pair, which would cross if merely wrapped.
        let (t, _) = paint("ab <color red>cd</color>", 0..15, &blue());
        assert_eq!(t, "<color #0000ff>ab c</color><color red>d</color>");
    }

    #[test]
    fn the_same_colour_changes_nothing() {
        for src in ["<color red>a b c</color>", "<color random>abc</color>", "<gradient red blue teal>abc</gradient>", "<COLOR RED>a `x` c</Color>"] {
            let at = src.find('>').unwrap() + 1;
            let end = src.rfind("</").unwrap();
            let now = painted(src, &(at..end));
            if let Some(p) = now {
                assert_eq!(paint(src, at..at + 1, &p).0, src);
            }
        }
        assert_eq!(over("<color red>abc</color>", "b", &Paint::Solid("#f04848".into())), "<color red>abc</color>");
        assert_eq!(over("<color red>ab</color> cd", "cd", &Paint::Solid("#f04848".into())), "<color red>ab cd</color>");
    }

    #[test]
    fn hand_typed_nesting_flattens_innermost_first() {
        let t = over("<color red>a <color blue>b</color> c z</color>", "z", &Paint::Rainbow);
        assert_eq!(t, "<color red>a</color> <color blue>b</color> <color red>c</color> <rainbow>z</rainbow>");
    }

    #[test]
    fn split_random_keeps_its_hue() {
        let src = "<color random>abc</color>";
        let hue = vector_core::text_color::markup_pairs(src)[0].colors[0].clone();
        let t = over(src, "b", &red());
        assert_eq!(t, format!("<color {hue}>a</color><color #ff0000>b</color><color {hue}>c</color>"));
    }

    #[test]
    fn colour_leaves_code_whole() {
        assert_eq!(over("a `b c` d", "d", &red()), "a `b c` <color #ff0000>d</color>");
        assert_eq!(paint("a `b c` d", 4..5, &red()).0, "a <color #ff0000>`b c`</color> d");
        let fenced = "x\n```\ny\n```\nz";
        assert_eq!(paint(fenced, 0..fenced.len(), &red()).0, "<color #ff0000>x\n```\ny\n```\nz</color>");
        assert_eq!(paint("```\ny\n```", 4..5, &red()).0, "```\ny\n```");
    }

    #[test]
    fn clearing_part_keeps_the_rest() {
        let src = "<color red>one two three</color>";
        let at = src.find("two").unwrap();
        let (t, sel) = unpaint(src, at..at + 3).unwrap();
        assert_eq!(t, "<color red>one</color> two <color red>three</color>");
        assert_eq!(&t[sel.clone()], "two");
        assert!(!coloured(&t, &sel));
        assert!(coloured(&t, &(0..t.len())));
        assert_eq!(painted(&t, &(0..t.len())), None);
    }

    /// Random paints over random selections never nest, never touch the words, and colour
    /// exactly what was selected.
    #[test]
    fn repainting_keeps_every_other_glyph() {
        fn seen(src: &str) -> (String, Vec<Option<Key>>) {
            let (plain, spans) = vector_core::text_color::extract(src);
            let mut at = vec![None; plain.chars().count()];
            for s in spans {
                at[s.from as usize..s.to as usize].fill(Some((s.effect, s.colors)));
            }
            let at = plain.chars().zip(at).filter(|(c, _)| !c.is_whitespace()).map(|(_, k)| k).collect();
            (plain, at)
        }
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut below = move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let paints = [red(), blue(), Paint::Rainbow, Paint::Gradient("#ff0000".into(), "#0000ff".into())];
        let words = ["ab", "é", "🌈x", " ", "  ", "\n", "**c**", "d"];
        for _ in 0..2000 {
            let mut src: String = (0..1 + below(12)).map(|_| words[below(words.len())]).collect();
            for _ in 0..8 {
                let edges: Vec<usize> = src.char_indices().map(|(i, _)| i).chain([src.len()]).collect();
                let (a, b) = (edges[below(edges.len())], edges[below(edges.len())]);
                let sel = a.min(b)..a.max(b);
                let c = Colouring::read(&src);
                let picked = c.within(&trimmed(&src, &sel));
                let (plain, mut want) = seen(&src);
                let with = (below(5) > 0).then(|| paints[below(paints.len())].clone());
                let out = match &with {
                    Some(p) => paint(&src, sel.clone(), p).0,
                    None => unpaint(&src, sel.clone()).map_or_else(|| src.clone(), |x| x.0),
                };
                // Glyphs here are chars, so the picked indices line up with `want`.
                want[picked].fill(with.as_ref().map(Paint::key));
                assert_eq!(seen(&out), (plain, want), "{src:?} {sel:?} {with:?} -> {out:?}");
                let pairs = vector_core::text_color::markup_pairs(&out);
                assert!(pairs.windows(2).all(|w| w[0].close.end <= w[1].open.start), "nested: {out:?}");
                src = out;
            }
        }
    }
}

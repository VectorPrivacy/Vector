//! The composer's formatting shortcuts write markdown into the text, as the desktop's
//! `cmpToggleMark` does: each line of the selection is marked on its trimmed text, or the
//! mark comes off every line when all of them already carry it.

use std::ops::Range;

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

    fn of(pair: &vector_core::text_color::MarkupPair) -> Option<Self> {
        use vector_core::text_color::Effect;
        Some(match (pair.effect, pair.colors.as_slice()) {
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

/// The colour tags that wrap exactly `sel`: around it, or as its own ends. The innermost pair.
fn wrapper(src: &str, sel: &Range<usize>) -> Option<vector_core::text_color::MarkupPair> {
    vector_core::text_color::markup_pairs(src)
        .into_iter()
        .filter(|p| (p.open.end == sel.start && p.close.start == sel.end) || (p.open.start == sel.start && p.close.end == sel.end))
        .min_by_key(|p| p.close.end - p.open.start)
}

/// The colouring `sel` already wears, when a pair of tags wraps exactly it.
pub fn painted(src: &str, sel: &Range<usize>) -> Option<Paint> {
    let sel = trimmed(src, sel);
    wrapper(src, &sel).as_ref().and_then(Paint::of)
}

/// Colour `sel`: swaps the tags already wrapping it, or wraps it. The selection stays on the words.
pub fn paint(src: &str, sel: Range<usize>, with: &Paint) -> (String, Range<usize>) {
    let sel = trimmed(src, &sel);
    if sel.is_empty() {
        return (src.to_string(), sel);
    }
    let (open, shut) = (with.open(), with.shut());
    if let Some(p) = wrapper(src, &sel) {
        let inner = p.open.end..p.close.start;
        let out = format!("{}{open}{}{shut}{}", &src[..p.open.start], &src[inner.clone()], &src[p.close.end..]);
        let at = p.open.start + open.len();
        return (out, at..at + inner.len());
    }
    let out = format!("{}{open}{}{shut}{}", &src[..sel.start], &src[sel.clone()], &src[sel.end..]);
    let at = sel.start + open.len();
    (out, at..at + sel.len())
}

/// `sel` with the colour tags wrapping it taken off; None when nothing wraps it.
pub fn unpaint(src: &str, sel: Range<usize>) -> Option<(String, Range<usize>)> {
    let sel = trimmed(src, &sel);
    let p = wrapper(src, &sel)?;
    let inner = p.open.end..p.close.start;
    let out = format!("{}{}{}", &src[..p.open.start], &src[inner.clone()], &src[p.close.end..]);
    Some((out, p.open.start..p.open.start + inner.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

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
}

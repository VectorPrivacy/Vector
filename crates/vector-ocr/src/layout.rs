//! Layout: characters -> words -> lines -> blocks.
//!
//! The recognizer emits a character per time step with an x-range. Spaces are a
//! class, so word boundaries come for free; lines come from the detector; blocks
//! are lines that sit close enough together.

use crate::Rect;

#[derive(Clone, Debug)]
pub struct Word {
    pub text: String,
    pub rect: Rect,
    pub line: u32,
    pub block: u32,
}

#[derive(Clone, Debug, Default)]
pub struct TextResult {
    pub words: Vec<Word>,
    /// Each line's box, where [`Word::line`] points.
    pub lines: Vec<Rect>,
}

impl TextResult {
    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Join a word range back into readable text. Ported from TextGrab's
    /// `textOf`: blocks are separated by a blank line, lines by a newline,
    /// words by a space.
    ///
    /// The exception is a line that ends on a hyphen: that is a word broken
    /// across the line, and the hyphen is soft — `blossom-` / `powered files,
    /// etc` is one word, not two. Joining with nothing gives "blossom-powered"
    /// rather than "blossom-\npowered".
    pub fn text_of(&self, start: usize, end: usize) -> String {
        let mut s = String::new();
        for i in start..=end {
            if i > start {
                let prev = &self.words[i - 1];
                let cur = &self.words[i];
                if prev.block != cur.block {
                    s.push_str("\n\n");
                } else if prev.line != cur.line {
                    if !(prev.text.len() > 1 && prev.text.ends_with('-')) {
                        s.push('\n');
                    }
                } else {
                    s.push(' ');
                }
            }
            s.push_str(&self.words[i].text);
        }
        s
    }

    pub fn full_text(&self) -> String {
        if self.is_empty() { String::new() } else { self.text_of(0, self.words.len() - 1) }
    }
}

/// Reading order by recursive XY-cut.
///
/// Split the lines at the widest whitespace gap, horizontal first: a band no
/// line crosses is a new visual row (a header, a caption, a row of cards), and
/// rows are read top to bottom. Within a band, a vertical gutter means the
/// columns are read left to right. With no gap anywhere, top to bottom and
/// left to right.
///
/// Horizontal first, not vertical: the coinworld graphic has both a gutter
/// between its three prize cards and a band break before its three step
/// cards. Vertical-first follows the gutter and reads one whole card, step and
/// all, before starting the next — "SILVER 50 PIVX 1. JOIN … GOLD 100 PIVX
/// 2. LINK …". Horizontal-first cuts the bands first and gives
/// "SILVER 50 PIVX GOLD 100 PIVX BRONZE 25 PIVX 1. JOIN … 2. LINK …", which is
/// how a person reads it. That one change was worth 14 CER points on that
/// image.
fn reading_order(lines: &[(Rect, Vec<(String, Rect)>)]) -> Vec<usize> {
    let rects: Vec<Rect> = lines.iter().map(|(r, _)| *r).collect();
    let mut out = Vec::with_capacity(lines.len());
    xy_cut(&rects, (0..lines.len()).collect(), &mut out);
    out
}

fn xy_cut(rects: &[Rect], mut items: Vec<usize>, out: &mut Vec<usize>) {
    if items.len() <= 1 {
        out.append(&mut items);
        return;
    }
    let mut hs: Vec<f32> = items.iter().map(|&i| rects[i].h()).collect();
    hs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let h = hs[hs.len() / 2].max(1.0);

    if let Some((l, r)) = split_vertical(rects, &items, h, true) {
        xy_cut(rects, l, out);
        xy_cut(rects, r, out);
        return;
    }
    if let Some((t, b)) = split_horizontal(rects, &items, h) {
        xy_cut(rects, t, out);
        xy_cut(rects, b, out);
        return;
    }
    if let Some((l, r)) = split_vertical(rects, &items, h, false) {
        xy_cut(rects, l, out);
        xy_cut(rects, r, out);
        return;
    }
    // No gap to cut on: group into rows and read each row left to right.
    // Sorting by (y0, x0) alone is not enough — two boxes on the same visual
    // row differ by a fraction of a pixel in y0, and that decides their order.
    //
    // A row is items whose centres sit within half a line height of the row's
    // first item. Overlapping *extents* are not enough: consecutive lines of
    // slanted text overlap in y by a few pixels, and chaining on that walks
    // down the whole column and calls it one row.
    items.sort_by(|&a, &b| rects[a].cy().partial_cmp(&rects[b].cy()).unwrap());
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for &i in &items {
        let r = &rects[i];
        if let Some(last) = rows.last_mut() {
            let first = &rects[last[0]];
            let tol = first.h().min(r.h()) * 0.5;
            if (r.cy() - first.cy()).abs() <= tol {
                last.push(i);
                continue;
            }
        }
        rows.push(vec![i]);
    }
    for mut row in rows {
        row.sort_by(|&a, &b| rects[a].x0.partial_cmp(&rects[b].x0).unwrap());
        out.extend(row);
    }
}

/// Widest x-range that no line covers, if it is wide enough to be a gutter.
///
/// `independent` asks for more: a gutter wide enough to be a pane edge whose two sides share no
/// rows. Sidebars and content columns scroll apart, so each is read whole; a table's name and
/// value columns, whose lines sit on common rows, stay with the row-first order.
fn split_vertical(rects: &[Rect], items: &[usize], h: f32, independent: bool) -> Option<(Vec<usize>, Vec<usize>)> {
    let mut iv: Vec<(f32, f32)> = items.iter().map(|&i| (rects[i].x0, rects[i].x1)).collect();
    iv.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut max_x1 = iv[0].1;
    let mut best = 0.0f32;
    let mut cut = 0.0f32;
    for &(x0, x1) in &iv[1..] {
        if x0 > max_x1 && x0 - max_x1 > best {
            best = x0 - max_x1;
            cut = (max_x1 + x0) * 0.5;
        }
        max_x1 = max_x1.max(x1);
    }
    if best < h * if independent { PANE_GUTTER } else { 1.5 } {
        return None;
    }
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for &i in items {
        if rects[i].cx() < cut {
            a.push(i);
        } else {
            b.push(i);
        }
    }
    if a.is_empty() || b.is_empty() {
        return None;
    }
    // A side with a single line is not a column, it is a row element that
    // happens to sit apart — a right-aligned timestamp, a badge, a page
    // number. Cutting there reads the whole left column first and leaves the
    // timestamp stranded after it ("JSKitty / Gm, top of the mornin'... /
    // 10m"). Refusing the cut lets the row grouping below interleave them,
    // which is how the row reads.
    if a.len() < 2 || b.len() < 2 {
        return None;
    }
    if independent && shared_rows(rects, &a, &b, h) >= PANE_ROWS {
        return None;
    }
    Some((a, b))
}

/// Narrowest gutter, in line heights, that can be the edge between two panes.
const PANE_GUTTER: f32 = 1.5;

/// A gutter whose smaller side has at least this share of its lines on a row the other side also
/// has is a table, not two panes.
const PANE_ROWS: f32 = 0.8;

/// Share of the smaller side's lines that have a line on the other side at the same height.
fn shared_rows(rects: &[Rect], a: &[usize], b: &[usize], h: f32) -> f32 {
    let (few, many) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    let hit = few
        .iter()
        .filter(|&&i| many.iter().any(|&j| (rects[i].cy() - rects[j].cy()).abs() <= h * 0.35))
        .count();
    hit as f32 / few.len() as f32
}

/// How tall a whitespace band has to be, in line heights, before the XY-cut
/// treats it as a break between two visual rows.
///
/// A band no line crosses is already a real break — nothing straddles it — so
/// this only decides how small a break still counts. 1.5 kept body text whole
/// but also refused the band above a caption that sits closer than a paragraph
/// break does: on the coinworld graphic the "coinworld.money" footer is 32px
/// under the step cards and the median line there is 27px tall, so 1.18 line
/// heights was not a break. The footer then fell inside the "2. LINK" column
/// and was read between steps 2 and 3 (11.4% CER). 1.0 lets that cut through
/// and coinworld drops to 1.8%, with nothing moving on the other 19 images
/// down to 0.1 — the corpus has no other band between 0.1 and 1.5 heights.
const HGAP: f32 = 1.0;

/// Widest y-range that no line covers, if it is wide enough to be a break.
fn split_horizontal(rects: &[Rect], items: &[usize], h: f32) -> Option<(Vec<usize>, Vec<usize>)> {
    let mut iv: Vec<(f32, f32)> = items.iter().map(|&i| (rects[i].y0, rects[i].y1)).collect();
    iv.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut max_y1 = iv[0].1;
    let mut best = 0.0f32;
    let mut cut = 0.0f32;
    for &(y0, y1) in &iv[1..] {
        if y0 > max_y1 && y0 - max_y1 > best {
            best = y0 - max_y1;
            cut = (max_y1 + y0) * 0.5;
        }
        max_y1 = max_y1.max(y1);
    }
    if best < h * HGAP {
        return None;
    }
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for &i in items {
        if rects[i].cy() < cut {
            a.push(i);
        } else {
            b.push(i);
        }
    }
    if a.is_empty() || b.is_empty() {
        return None;
    }
    Some((a, b))
}

/// The detector can cut one line into boxes that overlap; those are read as the one line.
fn join_split_lines(mut lines: Vec<(Rect, Vec<(String, Rect)>)>) -> Vec<(Rect, Vec<(String, Rect)>)> {
    lines.sort_by(|a, b| a.0.x0.total_cmp(&b.0.x0));
    let mut out: Vec<(Rect, Vec<(String, Rect)>)> = Vec::with_capacity(lines.len());
    for (r, chars) in lines {
        let split = out.iter_mut().find(|(l, _)| r.x0 < l.x1 && l.v_overlap(&r) >= 0.5 * l.h().min(r.h()));
        match split {
            Some((l, head)) => {
                head.push((" ".into(), Rect::new(r.x0, r.y0, r.x0, r.y1)));
                head.extend(chars);
                *l = l.union(&r);
            }
            None => out.push((r, chars)),
        }
    }
    out
}

/// Group lines into blocks by vertical proximity, then order words within each
/// line by x. `chars` is one entry per non-space character: (text, rect).
pub fn assemble(lines: Vec<(Rect, Vec<(String, Rect)>)>) -> TextResult {
    // A box the recognizer returned nothing for (junked by `is_junk`, or an
    // icon that decoded to low-confidence glyphs and was dropped) is not a
    // line. Leaving it in would let it decide the reading order: on the email
    // screenshot a dropped 42x43 icon sat in the right-hand column beside
    // "15 Aug", which made that column two lines deep, which let the vertical
    // cut split the header — and read the whole left column before the date.
    let lines: Vec<(Rect, Vec<(String, Rect)>)> =
        lines.into_iter().filter(|(_, c)| !c.is_empty()).collect();
    let lines = join_split_lines(lines);
    let order = reading_order(&lines);

    // Blocks: consecutive lines in reading order, split at a big vertical gap.
    let mut block_of = vec![0u32; lines.len()];
    let mut line_of = vec![0u32; lines.len()];
    let mut block = 0u32;
    let mut last: Option<Rect> = None;
    for (pos, &i) in order.iter().enumerate() {
        let l = &lines[i].0;
        if let Some(p) = last
            && l.y0 - p.y1 > p.h() * 1.2
        {
            block += 1;
        }
        block_of[i] = block;
        line_of[i] = pos as u32;
        last = Some(*l);
    }

    // Words: a predicted space ends the word, and a wide gap does too (belt
    // and braces — the recognizer is usually right about spaces).
    let mut words = Vec::new();
    for (li, (lrect, chars)) in lines.iter().enumerate() {
        let idx = line_of[li];
        let gap_thresh = (lrect.h() * 0.55).max(4.0);
        let mut cur: Option<(String, Rect)> = None;
        for (ch, crect) in chars {
            if ch == " " {
                if let Some((s, r)) = cur.take() {
                    words.push(Word { text: s, rect: r, line: idx, block: block_of[li] });
                }
                continue;
            }
            match &mut cur {
                Some((s, r)) => {
                    let gap = crect.x0 - r.x1;
                    if gap > gap_thresh {
                        words.push(Word {
                            text: std::mem::take(s),
                            rect: *r,
                            line: idx,
                            block: block_of[li],
                        });
                        cur = Some((ch.clone(), *crect));
                    } else {
                        s.push_str(ch);
                        *r = r.union(crect);
                    }
                }
                None => cur = Some((ch.clone(), *crect)),
            }
        }
        if let Some((s, r)) = cur {
            words.push(Word { text: s, rect: r, line: idx, block: block_of[li] });
        }
    }

    // Order words within a line left to right.
    words.sort_by(|a, b| a.line.cmp(&b.line).then(a.rect.x0.partial_cmp(&b.rect.x0).unwrap()));

    TextResult { words, lines: order.iter().map(|&i| lines[i].0).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ch(s: &str, x0: f32, x1: f32) -> (String, Rect) {
        (s.to_string(), Rect::new(x0, 10.0, x1, 30.0))
    }

    fn one(text: &str, x0: f32, y0: f32) -> (Rect, Vec<(String, Rect)>) {
        let r = Rect::new(x0, y0, x0 + 60.0, y0 + 20.0);
        (r, vec![(text.to_string(), r)])
    }

    #[test]
    fn a_word_points_at_the_box_of_its_own_line() {
        // Found in no particular order, two of them on one row.
        let lines = vec![one("last", 20.0, 200.0), one("right", 400.0, 98.0), one("left", 20.0, 100.0), one("top", 20.0, 10.0)];
        let r = assemble(lines);
        assert_eq!(r.words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>(), ["top", "left", "right", "last"]);
        for w in &r.words {
            assert_eq!(r.lines[w.line as usize], w.rect, "{}", w.text);
        }
    }

    #[test]
    fn panes_that_share_no_rows_are_each_read_whole() {
        // A sidebar on 30-pitch rows beside content on 47-pitch rows.
        let mut lines = Vec::new();
        for (i, y) in [100.0, 130.0, 160.0, 190.0].into_iter().enumerate() {
            lines.push(one(&format!("s{i}"), 20.0, y));
        }
        for (i, y) in [100.0, 147.0, 194.0, 241.0].into_iter().enumerate() {
            lines.push(one(&format!("c{i}"), 400.0, y));
        }
        let r = assemble(lines);
        assert_eq!(r.full_text().replace("\n\n", "\n"), "s0\ns1\ns2\ns3\nc0\nc1\nc2\nc3");
    }

    #[test]
    fn a_table_keeps_its_rows_together() {
        let mut lines = Vec::new();
        for (i, y) in [100.0, 147.0, 194.0, 241.0].into_iter().enumerate() {
            lines.push(one(&format!("n{i}"), 20.0, y));
            lines.push(one(&format!("v{i}"), 400.0, y));
        }
        let r = assemble(lines);
        assert_eq!(r.full_text().replace("\n\n", "\n"), "n0\nv0\nn1\nv1\nn2\nv2\nn3\nv3");
    }

    #[test]
    fn characters_group_into_words_by_spaces() {
        let line = Rect::new(0.0, 10.0, 200.0, 30.0);
        let chars = vec![
            ch("h", 0.0, 10.0), ch("i", 10.0, 20.0),
            ch(" ", 20.0, 30.0),
            ch("y", 30.0, 40.0), ch("o", 40.0, 50.0),
        ];
        let r = assemble(vec![(line, chars)]);
        let texts: Vec<&str> = r.words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(texts, vec!["hi", "yo"]);
    }

    #[test]
    fn a_wide_gap_splits_even_without_a_space() {
        // The recognizer missed the space; the gap still saves the word.
        let line = Rect::new(0.0, 10.0, 300.0, 30.0);
        let chars = vec![
            ch("a", 0.0, 10.0),
            ch("b", 90.0, 100.0),
        ];
        let r = assemble(vec![(line, chars)]);
        assert_eq!(r.words.len(), 2);
    }

    #[test]
    fn words_are_ordered_left_to_right() {
        let line = Rect::new(0.0, 10.0, 200.0, 30.0);
        let chars = vec![
            ch("b", 50.0, 60.0), ch(" ", 60.0, 65.0), ch("a", 0.0, 10.0),
        ];
        let r = assemble(vec![(line, chars)]);
        assert_eq!(r.words[0].text, "a");
        assert_eq!(r.words[1].text, "b");
    }

    #[test]
    fn text_of_joins_like_the_original() {
        let r = TextResult {
            words: vec![
                Word { text: "one".into(), rect: Rect::new(0.0, 0.0, 10.0, 10.0), line: 0, block: 0 },
                Word { text: "two".into(), rect: Rect::new(20.0, 0.0, 30.0, 10.0), line: 0, block: 0 },
                Word { text: "three".into(), rect: Rect::new(0.0, 20.0, 10.0, 30.0), line: 1, block: 0 },
                Word { text: "four".into(), rect: Rect::new(0.0, 60.0, 10.0, 70.0), line: 2, block: 1 },
            ],
            lines: vec![],
        };
        assert_eq!(r.text_of(0, 1), "one two");
        assert_eq!(r.text_of(0, 2), "one two\nthree");
        assert_eq!(r.text_of(0, 3), "one two\nthree\n\nfour");
        assert_eq!(r.full_text(), "one two\nthree\n\nfour");
    }

    #[test]
    fn a_line_ending_on_a_hyphen_joins_the_next_word() {
        // The Twitter reply on the phone screenshot: "…blossom-" /
        // "powered files, etc" is one word, and the hyphen is soft.
        let r = TextResult {
            words: vec![
                Word { text: "blossom-".into(), rect: Rect::new(0.0, 0.0, 10.0, 10.0), line: 0, block: 0 },
                Word { text: "powered".into(), rect: Rect::new(0.0, 20.0, 10.0, 30.0), line: 1, block: 0 },
                Word { text: "files,".into(), rect: Rect::new(20.0, 20.0, 30.0, 30.0), line: 1, block: 0 },
            ],
            lines: vec![],
        };
        assert_eq!(r.full_text(), "blossom-powered files,");
        // A lone "-" is a bullet or a dash, not a broken word.
        let r = TextResult {
            words: vec![
                Word { text: "-".into(), rect: Rect::new(0.0, 0.0, 10.0, 10.0), line: 0, block: 0 },
                Word { text: "item".into(), rect: Rect::new(0.0, 20.0, 10.0, 30.0), line: 1, block: 0 },
            ],
            lines: vec![],
        };
        assert_eq!(r.full_text(), "-\nitem");
    }

    #[test]
    fn boxes_that_overlap_on_one_row_are_one_line() {
        let part = |s: &str, x0: f32, y0: f32, x1: f32| {
            let r = Rect::new(x0, y0, x1, 40.0);
            (r, vec![(s.to_string(), r)])
        };
        let r = assemble(vec![part("cursor", 90.0, 14.0, 200.0), part("Cat", 0.0, 0.0, 100.0)]);
        assert_eq!(r.full_text(), "Cat cursor");
        assert_eq!(r.lines.len(), 1);
    }

    #[test]
    fn empty_result_has_empty_text() {
        let r = TextResult::default();
        assert!(r.is_empty());
        assert_eq!(r.full_text(), "");
    }

    #[test]
    fn lines_far_apart_become_separate_blocks() {
        let l1 = Rect::new(0.0, 0.0, 100.0, 20.0);
        let l2 = Rect::new(0.0, 100.0, 100.0, 120.0);
        let r = assemble(vec![
            (l1, vec![ch("a", 0.0, 10.0)]),
            (l2, vec![ch("b", 0.0, 10.0)]),
        ]);
        assert_eq!(r.words[0].block, 0);
        assert_eq!(r.words[1].block, 1);
    }

    #[test]
    fn adjacent_lines_share_a_block() {
        let l1 = Rect::new(0.0, 0.0, 100.0, 20.0);
        let l2 = Rect::new(0.0, 26.0, 100.0, 46.0);
        let r = assemble(vec![
            (l1, vec![ch("a", 0.0, 10.0)]),
            (l2, vec![ch("b", 0.0, 10.0)]),
        ]);
        assert_eq!(r.words[0].block, r.words[1].block);
    }

    #[test]
    fn a_footer_closer_than_a_paragraph_still_breaks_the_band() {
        // coinworld's bottom band: three step cards side by side, then
        // "coinworld.money" 32px under them with a 27px median line height —
        // 1.18 heights, under the old 1.5 break. Refusing that cut left the
        // footer to be swallowed by the "2. LINK" column, so it was read
        // between steps 2 and 3.
        let lines = vec![
            line(344.0, 782.0, 92.0, 30.0),  // 1. JOIN
            line(771.0, 783.0, 98.0, 31.0),  // 2. LINK
            line(1235.0, 785.0, 105.0, 26.0), // 3. EARN
            line(343.0, 812.0, 191.0, 27.0), // Join the Coin World
            line(769.0, 812.0, 203.0, 27.0), // Link your Coin World
            line(1233.0, 812.0, 173.0, 27.0), // Earn XP and PIVX
            line(341.0, 838.0, 145.0, 26.0), // Discord Server
            line(771.0, 841.0, 85.0, 22.0),  // account
            line(1233.0, 838.0, 89.0, 26.0), // for FREE
            line(697.0, 896.0, 257.0, 36.0), // coinworld.money
        ];
        assert_eq!(reading_order(&lines), vec![0, 3, 6, 1, 4, 7, 2, 5, 8, 9]);
    }

    /// One detected line, with a single word's worth of characters.
    fn line(x0: f32, y0: f32, w: f32, h: f32) -> (Rect, Vec<(String, Rect)>) {
        let r = Rect::new(x0, y0, x0 + w, y0 + h);
        (r, vec![ch("x", x0, x0 + w)])
    }

    #[test]
    fn cards_are_read_row_by_row() {
        // The coinworld prize band: three columns, two rows each. Read the
        // rows across, not one card at a time.
        let lines = vec![
            line(301.0, 533.0, 94.0, 33.0),   // SILVER
            line(255.0, 578.0, 187.0, 52.0),  // 50 PIVX
            line(785.0, 514.0, 91.0, 37.0),   // GOLD
            line(694.0, 569.0, 274.0, 61.0),  // 100 PIVX
            line(1254.0, 534.0, 110.0, 34.0), // BRONZE
            line(1217.0, 577.0, 182.0, 58.0), // 25 PIVX
        ];
        assert_eq!(reading_order(&lines), vec![0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_dropped_icon_does_not_make_a_column() {
        // The email screenshot's header: JSKitty and the date on one row,
        // two address lines below, and a reply-arrow icon the recognizer
        // dropped to the right of the date. Keeping the icon's empty box in
        // the layout made the right-hand side two lines deep, which let the
        // vertical cut fire and read the whole left column before the date.
        let lines = vec![
            line(214.0, 173.0, 158.0, 54.0),   // JSKitty
            line(1120.0, 178.0, 124.0, 44.0),  // 15 Aug
            line(215.0, 249.0, 251.0, 36.0),   // jskitty@pm.me
            line(217.0, 312.0, 413.0, 33.0),   // To: sheila@soapbox.pub
            (Rect::new(1047.0, 279.0, 1089.0, 322.0), Vec::new()), // dropped icon
        ];
        let r = assemble(lines);
        let texts: Vec<&str> = r.words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(texts, vec!["x", "x", "x", "x"]);
        // The date's word sits between JSKitty's and the address lines'.
        assert!(r.words[1].rect.x0 > 1000.0, "date should come second: {:?}", texts);
        assert_eq!(r.lines.len(), 4, "the empty box is not a line");
    }

    #[test]
    fn a_lone_timestamp_is_not_a_column() {
        // A chat list row: name, right-aligned timestamp, message below.
        // The timestamp is a row element, not a column of its own — cutting
        // there leaves it stranded after the message.
        let lines = vec![
            line(85.0, 170.0, 70.0, 21.0),   // JSKitty
            line(314.0, 181.0, 28.0, 16.0),  // 10m
            line(85.0, 195.0, 192.0, 17.0),  // Gm, top of the mornin' to ya...
        ];
        assert_eq!(reading_order(&lines), vec![0, 1, 2]);
    }
}

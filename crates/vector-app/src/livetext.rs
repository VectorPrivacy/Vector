//! Live Text for the image viewer: the picture's words found on device by `vector-ocr`, selected
//! by holding and dragging (a finger or a still pointer) and copied as plain text. Geometry is plain arithmetic in image pixels; the
//! viewer supplies where the picture sits and how it is turned.

use std::sync::Arc;

use ocr::{Rect, TextResult};

/// Longest side handed to the recogniser; it upscales small text itself.
const OCR_MAX: u32 = 2560;
/// Selection fill padding, in screen pixels.
const SEL_PAD: f32 = 2.5;

/// How far outside a word, in container pixels (across, down), a press still grabs it: the end of a line is reachable without landing on its last letter.
pub const GRAB: (f32, f32) = (16., 7.);
/// Line edges within this fraction of a line height snap to one boundary.
const ALIGN_TOL: f32 = 0.5;
/// How much of the space beside a word its highlight takes, at most this much of its height:
/// the average over 24 rendered pages whose letters' edges were known.
const WORD_GAP: f32 = 0.25;
const WORD_REACH: f32 = 0.15;

/// Where the picture sits in its container, as the viewer draws it.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// The visual box's top-left in the container.
    pub t: (f32, f32),
    /// The visual box's size, quarter turns included.
    pub vis: (f32, f32),
    /// The recognised image's size.
    pub src: (f32, f32),
    /// Quarter turns counter-clockwise.
    pub turns: u8,
}

impl Frame {
    /// Container pixels per image pixel.
    pub fn scale(&self) -> f32 {
        let across = if self.turns % 2 == 1 { self.vis.1 } else { self.vis.0 };
        across / self.src.0.max(1.)
    }

    pub fn to_local(&self, x: f32, y: f32) -> (f32, f32) {
        let (mut u, mut v) = (x / self.src.0.max(1.), y / self.src.1.max(1.));
        for _ in 0..self.turns % 4 {
            (u, v) = (v, 1. - u);
        }
        (self.t.0 + u * self.vis.0, self.t.1 + v * self.vis.1)
    }

    pub fn to_src(&self, lx: f32, ly: f32) -> (f32, f32) {
        let (mut u, mut v) = ((lx - self.t.0) / self.vis.0.max(1.), (ly - self.t.1) / self.vis.1.max(1.));
        for _ in 0..self.turns % 4 {
            (u, v) = (1. - v, u);
        }
        (u * self.src.0, v * self.src.1)
    }

    /// An image rect as the container rect that bounds it.
    pub fn rect(&self, r: Rect) -> [f32; 4] {
        let (ax, ay) = self.to_local(r.x0, r.y0);
        let (bx, by) = self.to_local(r.x1, r.y1);
        [ax.min(bx), ay.min(by), ax.max(bx), ay.max(by)]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drag {
    Sweep(usize),
    Start,
    End,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Hint,
    Fill,
    Stem,
    Ring,
    Knob,
}

/// One rounded rectangle to paint, in container pixels.
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub rect: [f32; 4],
    /// Corner radii: top left, top right, bottom right, bottom left.
    pub radii: [f32; 4],
    pub kind: Kind,
}

impl Quad {
    fn round(rect: [f32; 4], radius: f32, kind: Kind) -> Self {
        Self { rect, radii: [radius; 4], kind }
    }
}

/// Translucent boxes as one shape: no two overlap, and corners where boxes join are square.
fn merged(rects: Vec<Rect>, radius: f32, kind: Kind, f: &Frame) -> impl Iterator<Item = Quad> {
    let boxes: Vec<[f32; 4]> = disjoint(join_rows(rects)).into_iter().map(|r| f.rect(r)).collect();
    (0..boxes.len()).map(move |i| {
        let [x0, y0, x1, y1] = boxes[i];
        let radii = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| {
            let joined = boxes.iter().enumerate().any(|(j, b)| j != i && x >= b[0] - 0.5 && x <= b[2] + 0.5 && y >= b[1] - 0.5 && y <= b[3] + 0.5);
            if joined { 0. } else { radius }
        });
        Quad { rect: boxes[i], radii, kind }
    })
}

/// Boxes that overlap on one visual row become one box.
fn join_rows(mut rects: Vec<Rect>) -> Vec<Rect> {
    let mut i = 0;
    while i < rects.len() {
        let a = rects[i];
        let same_row = |b: &Rect| a.x0 <= b.x1 && b.x0 <= a.x1 && a.v_overlap(b) >= 0.5 * a.h().min(b.h());
        match (i + 1..rects.len()).find(|&j| same_row(&rects[j])) {
            // The grown box may now reach one already passed over.
            Some(j) => {
                rects[i] = a.union(&rects.swap_remove(j));
                i = 0;
            }
            None => i += 1,
        }
    }
    rects
}

/// Trims what stacked boxes share, half from each, so the fill is never painted twice.
fn disjoint(mut rects: Vec<Rect>) -> Vec<Rect> {
    for i in 0..rects.len() {
        for j in i + 1..rects.len() {
            let (a, b) = (rects[i], rects[j]);
            let across = a.x1.min(b.x1) - a.x0.max(b.x0);
            let down = a.v_overlap(&b);
            if across <= 0. || down <= 0. {
                continue;
            }
            let (upper, lower) = if a.cy() <= b.cy() { (i, j) } else { (j, i) };
            let mid = (rects[upper].y1.min(rects[lower].y1) + rects[lower].y0.max(rects[upper].y0)) / 2.;
            rects[upper].y1 = mid;
            rects[lower].y0 = mid;
        }
    }
    rects
}

/// Selection handles are for fingers; a pointer drags the text itself.
const HANDLES: bool = cfg!(any(target_os = "android", target_os = "ios"));

pub struct Live {
    page: Option<Arc<TextResult>>,
    /// The size of the image the words are in.
    src: (u32, u32),
    /// The pixels of the picture last read, which `src` may have been scaled down from.
    read: u64,
    busy: bool,
    sel: Option<(usize, usize)>,
    pub drag: Option<Drag>,
    handles: bool,
    /// From a finger on a handle to the text that handle marks.
    lift: (f32, f32),
}

impl Default for Live {
    fn default() -> Self {
        Live { page: None, src: (0, 0), read: 0, busy: false, sel: None, drag: None, handles: HANDLES, lift: (0., 0.) }
    }
}

impl Live {
    pub fn started(&self) -> bool {
        self.busy || self.page.is_some()
    }

    pub fn busy(&self) -> bool {
        self.busy
    }

    /// A read of a picture of `area` pixels has started.
    pub fn begin(&mut self, area: u64) {
        self.busy = true;
        self.read = area;
    }

    /// Words found at `src` pixels; an empty page is a result too.
    pub fn land(&mut self, page: TextResult, src: (u32, u32)) {
        self.busy = false;
        self.sel = None;
        self.drag = None;
        self.page = Some(Arc::new(page));
        self.src = src;
    }

    /// A rerun on a sharper copy is worth it once that has twice the pixels.
    pub fn wants_sharper(&self, area: u64) -> bool {
        let read = if self.read > 0 { self.read } else { u64::from(self.src.0) * u64::from(self.src.1) };
        !self.busy && self.page.is_some() && area >= 2 * read
    }

    pub fn src(&self) -> (f32, f32) {
        (self.src.0 as f32, self.src.1 as f32)
    }

    pub fn words(&self) -> &[ocr::Word] {
        self.page.as_ref().map_or(&[], |p| &p.words)
    }

    pub fn has_text(&self) -> bool {
        !self.words().is_empty()
    }

    pub fn selected(&self) -> bool {
        self.sel.is_some()
    }

    pub fn clear(&mut self) -> bool {
        self.drag = None;
        self.sel.take().is_some()
    }

    pub fn select_all(&mut self) -> bool {
        let n = self.words().len();
        self.sel = (n > 0).then(|| (0, n - 1));
        n > 0
    }

    /// The selection as a reader would write it.
    pub fn text(&self) -> Option<String> {
        let (a, b) = self.sel?;
        let page = self.page.as_ref()?;
        (b < page.words.len()).then(|| page.text_of(a, b))
    }

    /// The word under a container point, `slop` container pixels (across, down) around each; the
    /// closest when the margins of neighbours overlap.
    pub fn word_at(&self, f: &Frame, lx: f32, ly: f32, slop: (f32, f32)) -> Option<usize> {
        let (x, y) = f.to_src(lx, ly);
        let s = f.scale().max(1e-6);
        let (sx, sy) = (slop.0 / s, slop.1 / s);
        self.words()
            .iter()
            .enumerate()
            .filter(|(_, w)| x >= w.rect.x0 - sx && x <= w.rect.x1 + sx && y >= w.rect.y0 - sy && y <= w.rect.y1 + sy)
            .map(|(i, w)| {
                let dx = (w.rect.x0 - x).max(x - w.rect.x1).max(0.) / sx.max(1e-6);
                let dy = (w.rect.y0 - y).max(y - w.rect.y1).max(0.) / sy.max(1e-6);
                (i, dx * dx + dy * dy)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// The word nearest a point; vertical distance counts nine times so a sweep follows its line.
    pub fn nearest(&self, f: &Frame, lx: f32, ly: f32) -> Option<usize> {
        let (x, y) = f.to_src(lx, ly);
        self.words()
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let dx = (w.rect.x0 - x).max(x - w.rect.x1).max(0.);
                let dy = (w.rect.y0 - y).max(y - w.rect.y1).max(0.);
                (i, dx * dx + dy * dy * 9.)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// A finger on a handle takes it. False anywhere else.
    pub fn grip(&mut self, f: &Frame, lx: f32, ly: f32) -> bool {
        let Some(sel) = self.sel else { return false };
        let Some(start) = self.handle_at(f, sel, lx, ly) else { return false };
        let rects = self.rects(sel);
        let Some(r) = (if start { rects.first() } else { rects.last() }) else { return false };
        let (x, y) = f.to_local(if start { r.x0 } else { r.x1 }, (r.y0 + r.y1) / 2.);
        self.lift = (x - lx, y - ly);
        self.drag = Some(if start { Drag::Start } else { Drag::End });
        true
    }

    /// A finger held on a word selects it, and sweeps from it until lifted. False off any word.
    pub fn hold(&mut self, f: &Frame, lx: f32, ly: f32) -> bool {
        let Some(i) = self.word_at(f, lx, ly, GRAB) else { return false };
        self.sel = Some((i, i));
        self.lift = (0., 0.);
        self.drag = Some(Drag::Sweep(i));
        true
    }

    /// The box around the selection and its handles, in container pixels; None mid-drag.
    pub fn area(&self, f: &Frame) -> Option<[f32; 4]> {
        let sel = self.sel.filter(|_| self.drag.is_none())?;
        let mut out = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for r in self.rects(sel) {
            let q = f.rect(r);
            out = [out[0].min(q[0]), out[1].min(q[1]), out[2].max(q[2]), out[3].max(q[3])];
        }
        if let Some(tips) = self.tips(f, sel).filter(|_| self.handles) {
            let reach = self.handle_size(f).0;
            out[1] = out[1].min(tips[0].1.min(tips[1].1) - reach);
            out[3] = out[3].max(tips[0].1.max(tips[1].1) + reach);
        }
        (out[0] <= out[2]).then_some(out)
    }

    /// A press: a handle, a word, or nothing (which drops the selection). True when it took the press.
    pub fn press(&mut self, f: &Frame, lx: f32, ly: f32, clicks: usize) -> bool {
        if let Some(sel) = self.sel
            && let Some(start) = self.handle_at(f, sel, lx, ly)
        {
            self.lift = (0., 0.);
            self.drag = Some(if start { Drag::Start } else { Drag::End });
            return true;
        }
        if let Some(i) = self.word_at(f, lx, ly, GRAB) {
            self.sel = Some(match clicks {
                0 | 1 | 2 => (i, i),
                _ => self.line_of(i),
            });
            self.drag = Some(Drag::Sweep(i));
            return true;
        }
        self.sel = None;
        false
    }

    /// A right press: the word under it, selected unless the selection already holds it. True when
    /// there is one.
    pub fn grab_word(&mut self, f: &Frame, lx: f32, ly: f32) -> bool {
        let Some(i) = self.word_at(f, lx, ly, GRAB) else { return false };
        if !self.sel.is_some_and(|(a, b)| (a..=b).contains(&i)) {
            self.sel = Some((i, i));
        }
        true
    }

    fn line_of(&self, i: usize) -> (usize, usize) {
        let w = self.words();
        let line = w[i].line;
        let a = (0..=i).rev().take_while(|&k| w[k].line == line).last().unwrap_or(i);
        let b = (i..w.len()).take_while(|&k| w[k].line == line).last().unwrap_or(i);
        (a, b)
    }

    /// A move while dragging; true when the selection changed.
    pub fn drag_to(&mut self, f: &Frame, lx: f32, ly: f32) -> bool {
        let (lx, ly) = if matches!(self.drag, Some(Drag::Start | Drag::End)) { (lx + self.lift.0, ly + self.lift.1) } else { (lx, ly) };
        let (Some(drag), Some(i)) = (self.drag, self.nearest(f, lx, ly)) else { return false };
        let before = self.sel;
        match drag {
            Drag::Sweep(anchor) => self.sel = Some((anchor.min(i), anchor.max(i))),
            Drag::Start | Drag::End => {
                let Some((a, b)) = self.sel else { return false };
                let fixed = if drag == Drag::Start { b } else { a };
                self.sel = Some((fixed.min(i), fixed.max(i)));
                // Past the other handle the two swap roles.
                self.drag = Some(if i <= fixed { Drag::Start } else { Drag::End });
                if i == fixed {
                    self.drag = Some(drag);
                }
            }
        }
        before != self.sel
    }

    pub fn release(&mut self) -> bool {
        self.drag.take().is_some()
    }

    /// One box for each line the selection touches: to the line's own edge where it takes in the
    /// first or last word, else into the space beside the word.
    fn rects(&self, sel: (usize, usize)) -> Vec<Rect> {
        let words = self.words();
        let Some(page) = self.page.as_ref() else { return Vec::new() };
        if words.is_empty() {
            return Vec::new();
        }
        let (a, b) = (sel.0.min(words.len() - 1), sel.1.min(words.len() - 1));
        // Edges only need lining up with those of other lines.
        let boxes = if words[a].line == words[b].line { page.lines.clone() } else { line_boxes(&page.lines) };
        let mut out = Vec::new();
        let mut i = a;
        while i <= b {
            let line = words[i].line;
            let mut r = words[i].rect;
            let mut j = i;
            while j < b && words[j + 1].line == line {
                j += 1;
                r = r.union(&words[j].rect);
            }
            let own = boxes.get(line as usize);
            let before = i.checked_sub(1).map(|k| &words[k]).filter(|w| w.line == line);
            let after = words.get(j + 1).filter(|w| w.line == line);
            // The reader's word edges fall just inside the letters.
            let most = r.h() * WORD_REACH;
            let into = |gap: f32| (gap * WORD_GAP).min(most).max(0.);
            let (x0, x1) = (r.x0, r.x1);
            r.x0 = match (before, own) {
                (Some(w), _) => x0 - into(x0 - w.rect.x1),
                (None, Some(own)) => x0.min(own.x0),
                (None, None) => x0,
            };
            r.x1 = match (after, own) {
                (Some(w), _) => x1 + into(w.rect.x0 - x1),
                (None, Some(own)) => x1.max(own.x1),
                (None, None) => x1,
            };
            out.push(r);
            i = j + 1;
        }
        out
    }

    /// Handle radius and stem length in container pixels, from the median line so they do not
    /// change as the selection grows.
    fn handle_size(&self, f: &Frame) -> (f32, f32) {
        let unit = self.page.as_ref().map_or(0., |p| median_height(&p.lines)) * f.scale();
        let radius = (unit * 0.2).clamp(5.5, 10.);
        (radius, radius * 2.25)
    }

    /// The two handle tips, in container pixels: above the first line and below the last.
    fn tips(&self, f: &Frame, sel: (usize, usize)) -> Option<[(f32, f32); 2]> {
        let rects = self.rects(sel);
        let (first, last) = (rects.first()?, rects.last()?);
        let (_, stem) = self.handle_size(f);
        let s = f.scale().max(1e-6);
        Some([f.to_local(first.x0, first.y0 - stem / s), f.to_local(last.x1, last.y1 + stem / s)])
    }

    /// Top-left of a `size` square floating over the selection: centred above its handles, below
    /// them when there is no room above, kept inside a `view`-sized container.
    pub fn button_at(&self, f: &Frame, size: f32, view: (f32, f32)) -> Option<(f32, f32)> {
        let sel = self.sel.filter(|_| self.drag.is_none())?;
        let tips = self.tips(f, sel)?;
        let rects = self.rects(sel);
        let (mut x0, mut x1) = (f32::MAX, f32::MIN);
        for r in &rects {
            let q = f.rect(*r);
            x0 = x0.min(q[0]);
            x1 = x1.max(q[2]);
        }
        let gap = 10.;
        let (top, bottom) = if self.handles {
            let reach = self.handle_size(f).0;
            (tips[0].1.min(tips[1].1) - reach, tips[0].1.max(tips[1].1) + reach)
        } else {
            let q = |r: &Rect| f.rect(*r);
            let ys = rects.iter().map(|r| (q(r)[1], q(r)[3]));
            (ys.clone().map(|y| y.0).fold(f32::MAX, f32::min) - SEL_PAD, ys.map(|y| y.1).fold(f32::MIN, f32::max) + SEL_PAD)
        };
        let y = if top - gap - size >= 8. { top - gap - size } else { bottom + gap };
        let x = ((x0 + x1) / 2. - size / 2.).clamp(8., (view.0 - size - 8.).max(8.));
        Some((x, y.clamp(8., (view.1 - size - 8.).max(8.))))
    }

    /// Which handle sits at the point: Some(true) the start. The target is the whole stem and a
    /// generous margin around it, not just the knob.
    fn handle_at(&self, f: &Frame, sel: (usize, usize), lx: f32, ly: f32) -> Option<bool> {
        if !self.handles {
            return None;
        }
        let reach = (self.handle_size(f).0 + 10.).max(18.);
        let tips = self.tips(f, sel)?;
        let rects = self.rects(sel);
        let (first, last) = (rects.first()?, rects.last()?);
        let edges = [f.to_local(first.x0, first.y0), f.to_local(last.x1, last.y1)];
        let near = |tip: (f32, f32), edge: (f32, f32)| {
            let (dx, dy) = (edge.0 - tip.0, edge.1 - tip.1);
            let len2 = (dx * dx + dy * dy).max(1e-6);
            let t = (((lx - tip.0) * dx + (ly - tip.1) * dy) / len2).clamp(0., 1.);
            let (cx, cy) = (tip.0 + t * dx, tip.1 + t * dy);
            ((lx - cx).powi(2) + (ly - cy).powi(2)).sqrt() <= reach
        };
        let (a, b) = (near(tips[0], edges[0]), near(tips[1], edges[1]));
        match (a, b) {
            (true, true) => {
                let da = (lx - tips[0].0).hypot(ly - tips[0].1);
                let db = (lx - tips[1].0).hypot(ly - tips[1].1);
                Some(da <= db)
            }
            (true, false) => Some(true),
            (false, true) => Some(false),
            _ => None,
        }
    }

    /// Whether the point is on a handle or a word: where the pointer is a text cursor.
    pub fn over_text(&self, f: &Frame, lx: f32, ly: f32) -> bool {
        self.sel.is_some_and(|s| self.handle_at(f, s, lx, ly).is_some()) || self.word_at(f, lx, ly, GRAB).is_some()
    }

    /// The line hints, or the selection with its handles.
    pub fn quads(&self, f: &Frame, hints: bool) -> Vec<Quad> {
        let Some(page) = self.page.as_ref() else { return Vec::new() };
        let s = f.scale().max(1e-6);
        let mut out = Vec::new();
        match self.sel {
            None if hints => {
                let boxes = line_boxes(&page.lines).iter().map(|l| l.expand(2. / s)).collect();
                out.extend(merged(boxes, 3., Kind::Hint, f));
            }
            None => {}
            Some(sel) => {
                let rects = self.rects(sel);
                out.extend(merged(rects.iter().map(|r| r.expand(SEL_PAD / s)).collect(), 4., Kind::Fill, f));
                let (radius, _) = self.handle_size(f);
                if !self.handles {
                    return out;
                }
                if let (Some(tips), Some(first), Some(last)) = (self.tips(f, sel), rects.first(), rects.last()) {
                    for (tip, edge) in [(tips[0], f.to_local(first.x0, first.y0)), (tips[1], f.to_local(last.x1, last.y1))] {
                        let w = (radius * 0.44).max(2.2);
                        let (x0, x1) = (tip.0.min(edge.0) - w / 2., tip.0.max(edge.0) + w / 2.);
                        let (y0, y1) = (tip.1.min(edge.1) - w / 2., tip.1.max(edge.1) + w / 2.);
                        out.push(Quad::round([x0, y0, x1, y1], w / 2., Kind::Stem));
                        let ring = radius + 1.8;
                        out.push(Quad::round([tip.0 - ring, tip.1 - ring, tip.0 + ring, tip.1 + ring], ring, Kind::Ring));
                        out.push(Quad::round([tip.0 - radius, tip.1 - radius, tip.0 + radius, tip.1 + radius], radius, Kind::Knob));
                    }
                }
            }
        }
        out
    }
}

fn median_height(rects: &[Rect]) -> f32 {
    let mut h: Vec<f32> = rects.iter().map(|r| r.h()).collect();
    h.sort_by(f32::total_cmp);
    h.get(h.len() / 2).copied().unwrap_or(0.).max(1.)
}

/// Line boxes with near edges snapped together, so stacked lines select as one clean column.
fn line_boxes(lines: &[Rect]) -> Vec<Rect> {
    let tol = median_height(lines) * ALIGN_TOL;
    let mut out = lines.to_vec();
    for left in [true, false] {
        let key = |r: &Rect| if left { r.x0 } else { -r.x1 };
        let mut idx: Vec<usize> = (0..out.len()).collect();
        idx.sort_by(|&a, &b| key(&out[a]).total_cmp(&key(&out[b])));
        let mut i = 0;
        while i < idx.len() {
            let anchor = key(&out[idx[i]]);
            let mut j = i + 1;
            while j < idx.len() && key(&out[idx[j]]) - anchor <= tol {
                j += 1;
            }
            if j - i > 1 {
                let target = if left { out[idx[i]].x0 } else { out[idx[i]].x1 };
                for &k in &idx[i..j] {
                    if left {
                        out[k].x0 = target;
                    } else {
                        out[k].x1 = target;
                    }
                }
            }
            i = j;
        }
    }
    out
}

/// Whether this build can read a picture's text.
pub const SUPPORTED: bool = true;

/// The words in a picture's first frame (BGRA, as the renderer holds it), at most [`OCR_MAX`] a
/// side, with the size they are in. Blocking: CPU-bound, 80-300 ms on a desktop core. None while
/// Vector Vision's models are not on the device.
pub fn read(bgra: &[u8], w: u32, h: u32) -> Option<(TextResult, (u32, u32))> {
    let row = w as usize * 4;
    if bgra.len() < row * h as usize {
        return None;
    }
    read_rows(w, h, rows_of(bgra, w as usize))
}

/// A row source over a whole BGRA picture `w` wide.
pub fn rows_of(bgra: &[u8], w: usize) -> impl FnMut(usize, usize, &mut [u8]) + '_ {
    move |y, x0, out| {
        let at = (y * w + x0) * 4;
        out.copy_from_slice(&bgra[at..at + out.len()]);
    }
}

/// [`read`] on a picture handed over a row at a time, top to bottom: `row(y, x0, out)` fills
/// `out` with row `y` from column `x0` on, as BGRA.
pub fn read_rows(w: u32, h: u32, row: impl FnMut(usize, usize, &mut [u8])) -> Option<(TextResult, (u32, u32))> {
    let (lines, src) = read_lines(w, h, row)?;
    Some((ocr::layout::assemble(lines), src))
}

/// [`read_rows`] before layout: the lines found, in the pixels of the size returned.
pub fn read_lines(w: u32, h: u32, row: impl FnMut(usize, usize, &mut [u8])) -> Option<(Vec<Line>, (u32, u32))> {
    let (w, h) = (w as usize, h as usize);
    if w < 8 || h < 8 {
        return None;
    }
    let engine = engine()?;
    let step = (w.max(h) as f32 / OCR_MAX as f32).ceil().max(1.) as usize;
    let rgb = shrink((0, 0, w, h), step, row);
    let src = (rgb.w as u32, rgb.h as u32);
    Some((engine.recognize_lines(&rgb), src))
}

/// One line as the recogniser finds it: its box and its characters, each with its box.
pub type Line = (Rect, Vec<(String, Rect)>);

/// The region `(x0, y0, x1, y1)` box-averaged over `step` x `step` blocks, as RGB.
fn shrink((x0, y0, x1, y1): (usize, usize, usize, usize), step: usize, mut row: impl FnMut(usize, usize, &mut [u8])) -> ocr::ppocr::Rgb {
    let (w, h) = (x1 - x0, y1 - y0);
    let (ow, oh) = (w / step, h / step);
    let mut px = Vec::with_capacity(ow * oh * 3);
    let mut line = vec![0u8; ow * step * 4];
    let mut sums = vec![[0u32; 3]; ow];
    for y in 0..oh {
        sums.fill([0; 3]);
        for dy in 0..step {
            row(y0 + y * step + dy, x0, &mut line);
            // Box average over a step x step block of the source.
            for (x, sum) in sums.iter_mut().enumerate() {
                for p in line[x * step * 4..(x + 1) * step * 4].chunks_exact(4) {
                    sum[0] += u32::from(p[2]);
                    sum[1] += u32::from(p[1]);
                    sum[2] += u32::from(p[0]);
                }
            }
        }
        let n = (step * step) as u32;
        for [r, g, b] in &sums {
            px.extend_from_slice(&[(r / n) as u8, (g / n) as u8, (b / n) as u8]);
        }
    }
    ocr::ppocr::Rgb { w: ow, h: oh, px }
}

/// Side of a native-resolution zone, overlap included.
const ZONE: usize = 2048;
/// How far neighbouring zones overlap. Each keeps the glyphs on its side of the middle, so a glyph
/// is read at least half this far from any cut.
const ZONE_OVERLAP: usize = 256;
/// A line taller than this, in native pixels, is left to the whole-picture pass: a zone could cut it.
const BIG_LINE: f32 = 160.;

/// Whether a picture of `w` x `h` is shrunk to be read whole, and so reads sharper in zones.
pub fn needs_zones(w: u32, h: u32) -> bool {
    w.max(h) > OCR_MAX
}

/// Spans of at most `ZONE` along a side `len` long: each one's extent, and the part of it whose
/// glyphs it keeps; the kept parts tile the side.
fn spans(len: usize) -> Vec<(usize, usize, (usize, usize))> {
    let mut out = Vec::new();
    let mut start = 0;
    loop {
        let end = (start + ZONE).min(len);
        let lo = if start == 0 { 0 } else { start + ZONE_OVERLAP / 2 };
        let hi = if end == len { len } else { end - ZONE_OVERLAP / 2 };
        out.push((start, end, (lo, hi)));
        if end == len {
            return out;
        }
        start = end - ZONE_OVERLAP;
    }
}

/// A native-resolution piece of a picture, and the part of it whose glyphs it keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub area: (usize, usize, usize, usize),
    own: Rect,
}

impl Zone {
    fn owns(&self, r: &Rect) -> bool {
        let (x, y) = (r.cx(), r.cy());
        x >= self.own.x0 && x < self.own.x1 && y >= self.own.y0 && y < self.own.y1
    }
}

/// Every zone of a `w` x `h` picture; their kept parts tile it.
pub fn zones(w: u32, h: u32) -> Vec<Zone> {
    let (xs, ys) = (spans(w as usize), spans(h as usize));
    let mut out = Vec::with_capacity(xs.len() * ys.len());
    for &(y0, y1, (oy0, oy1)) in &ys {
        for &(x0, x1, (ox0, ox1)) in &xs {
            out.push(Zone {
                area: (x0, y0, x1, y1),
                own: Rect::new(ox0 as f32, oy0 as f32, ox1 as f32, oy1 as f32),
            });
        }
    }
    out
}

/// The lines in `zone` at native resolution, in picture pixels, holding only the characters the
/// zone keeps. Blocking, like [`read`].
pub fn read_zone(zone: Zone, row: impl FnMut(usize, usize, &mut [u8])) -> Option<Vec<Line>> {
    let engine = engine()?;
    let (x0, y0, ..) = zone.area;
    let rgb = shrink(zone.area, 1, row);
    let (dx, dy) = (x0 as f32, y0 as f32);
    let shift = |r: Rect| Rect::new(r.x0 + dx, r.y0 + dy, r.x1 + dx, r.y1 + dy);
    Some(
        engine
            .recognize_lines(&rgb)
            .into_iter()
            .filter_map(|(line, chars)| {
                let chars: Vec<(String, Rect)> = chars.into_iter().map(|(t, r)| (t, shift(r))).filter(|(_, r)| zone.owns(r)).collect();
                // Spaces alone are no line.
                if chars.iter().all(|(t, _)| t.trim().is_empty()) {
                    return None;
                }
                let line = shift(line);
                let bounds = chars.iter().fold(None::<Rect>, |b, (_, r)| Some(b.map_or(*r, |b| b.union(r))))?;
                Some((Rect::new(bounds.x0, line.y0.min(bounds.y0), bounds.x1, line.y1.max(bounds.y1)), chars))
            })
            .collect(),
    )
}

/// A picture read in zones: the whole-picture pass at first, each zone's sharper lines replacing
/// it where they land.
pub struct Zoned {
    zones: Vec<Zone>,
    done: Vec<bool>,
    /// The whole-picture pass, in picture pixels.
    coarse: Vec<Line>,
    found: Vec<(usize, Line)>,
}

impl Zoned {
    /// `coarse` read at `src` pixels of a `w` x `h` picture.
    pub fn new(w: u32, h: u32, coarse: Vec<Line>, src: (u32, u32)) -> Self {
        let (sx, sy) = (w as f32 / src.0.max(1) as f32, h as f32 / src.1.max(1) as f32);
        let up = |r: Rect| Rect::new(r.x0 * sx, r.y0 * sy, r.x1 * sx, r.y1 * sy);
        let coarse = coarse.into_iter().map(|(l, c)| (up(l), c.into_iter().map(|(t, r)| (t, up(r))).collect())).collect();
        let zones = zones(w, h);
        Self { done: vec![false; zones.len()], zones, coarse, found: Vec::new() }
    }

    /// The unread zone to read next: the one nearest the middle of `view`, in picture pixels.
    pub fn next(&self, view: Rect) -> Option<(usize, Zone)> {
        let (vx, vy) = (view.cx(), view.cy());
        let dist = |z: &Zone| {
            let (x0, y0, x1, y1) = z.area;
            let dx = (x0 as f32 - vx).max(vx - x1 as f32).max(0.);
            let dy = (y0 as f32 - vy).max(vy - y1 as f32).max(0.);
            dx * dx + dy * dy
        };
        (0..self.zones.len())
            .filter(|&i| !self.done[i])
            .min_by(|&a, &b| dist(&self.zones[a]).total_cmp(&dist(&self.zones[b])))
            .map(|i| (i, self.zones[i]))
    }

    pub fn land(&mut self, zone: usize, lines: Vec<Line>) {
        self.done[zone] = true;
        self.found.extend(lines.into_iter().map(|l| (zone, l)));
    }

    /// The page as read so far.
    pub fn page(&self) -> TextResult {
        let big = |r: &Rect| r.h() > BIG_LINE;
        let mut lines: Vec<Line> = Vec::new();
        // A whole-picture line gives way to the zones once its own is read, or a sharper line overlaps it.
        let overlapped = |r: &Rect| {
            self.found.iter().any(|(_, (f, _))| f.x0 < r.x1 && r.x0 < f.x1 && f.y1.min(r.y1) - f.y0.max(r.y0) >= 0.5 * f.h().min(r.h()))
        };
        for l in &self.coarse {
            let read = self.zones.iter().zip(&self.done).any(|(z, &d)| d && z.owns(&l.0));
            if big(&l.0) || !(read || overlapped(&l.0)) {
                lines.push(l.clone());
            }
        }
        let under_big = |r: &Rect| self.coarse.iter().any(|(b, _)| big(b) && r.cx() >= b.x0 && r.cx() < b.x1 && r.cy() >= b.y0 && r.cy() < b.y1);
        let pieces: Vec<&(usize, Line)> = self.found.iter().filter(|(_, (r, _))| !under_big(r)).collect();
        // Pieces of one line cut by a zone edge: side by side on one baseline, from different zones.
        let mut root: Vec<usize> = (0..pieces.len()).collect();
        fn find(root: &mut [usize], i: usize) -> usize {
            let mut i = i;
            while root[i] != i {
                root[i] = root[root[i]];
                i = root[i];
            }
            i
        }
        for i in 0..pieces.len() {
            for j in i + 1..pieces.len() {
                let ((za, (a, _)), (zb, (b, _))) = (pieces[i], pieces[j]);
                if za == zb {
                    continue;
                }
                let over = a.y1.min(b.y1) - a.y0.max(b.y0);
                let gap = a.x0.max(b.x0) - a.x1.min(b.x1);
                if over >= 0.5 * a.h().min(b.h()) && gap <= 0.6 * a.h().max(b.h()) {
                    let (ra, rb) = (find(&mut root, i), find(&mut root, j));
                    root[ra] = rb;
                }
            }
        }
        let mut groups: std::collections::BTreeMap<usize, Line> = std::collections::BTreeMap::new();
        for (i, (_, (r, chars))) in pieces.iter().enumerate() {
            let g = find(&mut root, i);
            let e = groups.entry(g).or_insert_with(|| (*r, Vec::new()));
            e.0 = e.0.union(r);
            e.1.extend(chars.iter().cloned());
        }
        for (_, (r, mut chars)) in groups {
            chars.sort_by(|a, b| a.1.x0.total_cmp(&b.1.x0));
            lines.push((r, chars));
        }
        ocr::layout::assemble(lines)
    }
}

/// Whether Vector Vision's models are on the device.
pub fn ready() -> bool {
    crate::backend::vision::ready()
}

/// Starts setting Vector Vision up when it is not.
pub fn setup() {
    crate::backend::vision::ensure();
}

/// Whether the last setup failed and is waiting to be tried again.
pub fn setup_failed() -> bool {
    crate::backend::vision::failed()
}

/// How far Vector Vision's setup has got, 0 to 1000, while it runs.
pub fn setting_up() -> Option<u32> {
    crate::backend::vision::downloading()
}

/// How long the engine stays loaded after its last read, before the tradeoffs scale it.
pub const IDLE: std::time::Duration = std::time::Duration::from_secs(30);

struct Held {
    engine: Arc<ocr::Engine>,
    used: web_time::Instant,
}

static HELD: std::sync::Mutex<Option<Held>> = std::sync::Mutex::new(None);

/// The engine, mapped from the models on first use and kept until [`unload_if_idle`] drops it.
fn engine() -> Option<Arc<ocr::Engine>> {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    if held.is_none() {
        *held = Some(Held { engine: Arc::new(crate::backend::vision::load()?), used: web_time::Instant::now() });
    }
    let h = held.as_mut()?;
    h.used = web_time::Instant::now();
    Some(h.engine.clone())
}

/// Drops the engine, its maps and its worker threads once nothing has read for `idle`.
pub fn unload_if_idle(idle: std::time::Duration) {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    if held.as_ref().is_some_and(|h| h.used.elapsed() >= idle) {
        *held = None;
        ocr::release_workers();
        #[cfg(target_family = "wasm")]
        crate::backend::vision::release();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ocr::Word;

    fn word(t: &str, x0: f32, y0: f32, x1: f32, y1: f32, line: u32) -> Word {
        Word { text: t.into(), rect: Rect::new(x0, y0, x1, y1), line, block: 0 }
    }

    fn live() -> Live {
        let words = vec![
            word("one", 10., 10., 40., 30., 0),
            word("two", 50., 10., 90., 30., 0),
            word("three", 10., 40., 60., 60., 1),
        ];
        let lines = vec![Rect::new(10., 10., 90., 30.), Rect::new(10., 40., 60., 60.)];
        let mut l = Live { handles: true, ..Live::default() };
        l.land(TextResult { words, lines }, (200, 100));
        l
    }

    fn frame(turns: u8) -> Frame {
        let vis = if turns % 2 == 1 { (100., 200.) } else { (200., 100.) };
        Frame { t: (30., 20.), vis, src: (200., 100.), turns }
    }

    #[test]
    fn a_point_round_trips_through_every_turn() {
        for turns in 0..4 {
            let f = frame(turns);
            for &(x, y) in &[(0., 0.), (200., 100.), (37., 81.)] {
                let (lx, ly) = f.to_local(x, y);
                let (bx, by) = f.to_src(lx, ly);
                assert!((bx - x).abs() < 1e-3 && (by - y).abs() < 1e-3, "turn {turns}");
            }
        }
    }

    #[test]
    fn a_counter_clockwise_turn_sends_the_top_right_to_the_top_left() {
        let f = frame(1);
        let (x, y) = f.to_local(200., 0.);
        assert!((x - 30.).abs() < 1e-3 && (y - 20.).abs() < 1e-3);
    }

    #[test]
    fn a_turned_picture_still_finds_its_word() {
        for turns in 0..4 {
            let f = frame(turns);
            let r = f.rect(Rect::new(50., 10., 90., 30.));
            let l = live();
            let hit = l.word_at(&f, (r[0] + r[2]) / 2., (r[1] + r[3]) / 2., (0., 0.));
            assert_eq!(hit, Some(1), "turn {turns}");
        }
    }

    #[test]
    fn dragging_across_words_selects_the_run_and_reads_it_in_order() {
        let mut l = live();
        let f = frame(0);
        let p = |x: f32, y: f32| f.to_local(x, y);
        let a = p(20., 20.);
        assert!(l.press(&f, a.0, a.1, 1));
        let b = p(30., 50.);
        assert!(l.drag_to(&f, b.0, b.1));
        assert_eq!(l.text().as_deref(), Some("one two\nthree"));
    }

    #[test]
    fn pressing_bare_image_drops_the_selection_and_leaves_the_press_to_the_pan() {
        let mut l = live();
        l.select_all();
        let f = frame(0);
        assert!(!l.press(&f, f.t.0 + 150., f.t.1 + 90., 1));
        assert!(!l.selected());
    }

    #[test]
    fn a_triple_click_takes_the_line() {
        let mut l = live();
        let f = frame(0);
        let p = f.to_local(70., 20.);
        l.press(&f, p.0, p.1, 3);
        assert_eq!(l.text().as_deref(), Some("one two"));
    }

    #[test]
    fn a_handle_dragged_past_the_other_swaps_roles() {
        let mut l = live();
        let f = frame(0);
        l.sel = Some((1, 1));
        let tips = l.tips(&f, (1, 1)).unwrap();
        assert!(l.press(&f, tips[0].0, tips[0].1, 1));
        assert_eq!(l.drag, Some(Drag::Start));
        let p = f.to_local(30., 50.);
        l.drag_to(&f, p.0, p.1);
        assert_eq!(l.sel, Some((1, 2)));
        assert_eq!(l.drag, Some(Drag::End));
    }

    #[test]
    fn a_press_just_past_the_end_of_a_line_grabs_its_edge_word() {
        let mut l = live();
        let f = frame(0);
        assert!(l.press(&f, 30. + 98., 20. + 20., 1));
        assert_eq!(l.sel, Some((1, 1)));
        assert!(l.press(&f, 30. + 2., 20. + 20., 1));
        assert_eq!(l.sel, Some((0, 0)));
        assert!(!l.press(&f, 30. + 130., 20. + 20., 1));
    }

    #[test]
    fn a_right_press_selects_its_word_unless_the_selection_holds_it() {
        let mut l = live();
        let f = frame(0);
        assert!(l.grab_word(&f, 30. + 20., 20. + 20.));
        assert_eq!(l.sel, Some((0, 0)));
        l.sel = Some((0, 1));
        assert!(l.grab_word(&f, 30. + 70., 20. + 20.));
        assert_eq!(l.sel, Some((0, 1)));
        assert!(!l.grab_word(&f, 30. + 190., 20. + 90.));
    }

    #[test]
    fn the_copy_button_floats_above_the_selection_or_below_when_cramped() {
        let mut l = live();
        let f = Frame { t: (30., 120.), vis: (200., 100.), src: (200., 100.), turns: 0 };
        l.sel = Some((0, 1));
        let (x, y) = l.button_at(&f, 36., (260., 400.)).unwrap();
        let fill = l.quads(&f, false).iter().find(|q| q.kind == Kind::Fill).unwrap().rect;
        assert!(y + 36. < fill[1], "above");
        assert!((x + 18. - (fill[0] + fill[2]) / 2.).abs() < 6., "centred");
        let cramped = frame(0);
        let (_, y) = l.button_at(&cramped, 36., (260., 400.)).unwrap();
        let fill = l.quads(&cramped, false).iter().find(|q| q.kind == Kind::Fill).unwrap().rect;
        assert!(y > fill[3], "below");
        l.drag = Some(Drag::End);
        assert!(l.button_at(&f, 36., (260., 400.)).is_none());
    }

    #[test]
    fn a_held_word_sweeps_and_a_gripped_handle_aims_at_its_text() {
        let f = frame(0);
        let mut l = live();
        let at = |l: &Live, i: usize| {
            let r = l.words()[i].rect;
            f.to_local((r.x0 + r.x1) / 2., (r.y0 + r.y1) / 2.)
        };
        let (x, y) = at(&l, 0);
        assert!(l.hold(&f, x, y));
        let (x2, y2) = at(&l, 1);
        assert!(l.drag_to(&f, x2, y2));
        assert_eq!(l.sel, Some((0, 1)));
        assert!(l.area(&f).is_none(), "no bar mid-drag");
        l.release();
        assert!(l.area(&f).is_some());

        l.sel = Some((0, 0));
        // The finger sits on the end handle, under the line, and moves level to the next word.
        let tip = l.tips(&f, (0, 0)).unwrap()[1];
        assert!(l.grip(&f, tip.0, tip.1));
        let next = at(&l, 1);
        assert!(l.drag_to(&f, next.0, tip.1));
        assert_eq!(l.sel, Some((0, 1)));
    }

    #[test]
    fn a_dragged_end_handle_keeps_its_anchor_both_ways_across_it() {
        let f = frame(0);
        let mut l = live();
        let at = |l: &Live, i: usize| {
            let r = l.words()[i].rect;
            f.to_local((r.x0 + r.x1) / 2., (r.y0 + r.y1) / 2.)
        };
        l.sel = Some((1, 1));
        let tip = l.tips(&f, (1, 1)).unwrap()[1];
        assert!(l.grip(&f, tip.0, tip.1));
        // Levels are the finger's: the grip carries it up to the word.
        let lift = l.lift.1;
        for (to, want) in [(2, (1, 2)), (1, (1, 1)), (0, (0, 1)), (1, (1, 1)), (2, (1, 2))] {
            let p = at(&l, to);
            l.drag_to(&f, p.0, p.1 - lift);
            assert_eq!(l.sel, Some(want), "over word {to}");
        }
    }

    #[test]
    fn a_pointer_selects_without_handles() {
        let mut l = live();
        l.handles = false;
        let f = frame(0);
        l.sel = Some((0, 1));
        let q = l.quads(&f, false);
        assert!(q.iter().all(|q| q.kind == Kind::Fill));
        let high = Frame { t: (30., 120.), ..f };
        let fill = l.quads(&high, false)[0].rect;
        let (_, y) = l.button_at(&high, 36., (260., 400.)).unwrap();
        assert!(y + 36. < fill[1] && fill[1] - (y + 36.) < 16., "just above the words");
        let tips = l.tips(&f, (0, 1)).unwrap();
        assert!(!l.press(&f, tips[1].0, tips[1].1, 1) || l.drag != Some(Drag::End));
    }

    #[test]
    fn a_handle_is_grabbed_from_beside_its_stem() {
        let mut l = live();
        let f = frame(0);
        l.sel = Some((0, 1));
        let tips = l.tips(&f, (0, 1)).unwrap();
        assert!(l.press(&f, tips[1].0 + 12., tips[1].1 - 6., 1));
        assert_eq!(l.drag, Some(Drag::End));
    }

    #[test]
    fn handles_sit_outside_the_selection() {
        let mut l = live();
        let f = frame(0);
        l.sel = Some((0, 1));
        let q = l.quads(&f, false);
        let fill = q.iter().find(|q| q.kind == Kind::Fill).unwrap().rect;
        let knobs: Vec<_> = q.iter().filter(|q| q.kind == Kind::Knob).collect();
        assert_eq!(knobs.len(), 2);
        assert!(knobs[0].rect[3] < fill[1], "start above");
        assert!(knobs[1].rect[1] > fill[3], "end below");
    }

    #[test]
    fn nothing_selected_hints_one_box_per_line_only_when_asked() {
        let l = live();
        let f = frame(0);
        assert_eq!(l.quads(&f, true).len(), 2);
        assert!(l.quads(&f, false).is_empty());
    }

    #[test]
    fn a_sharper_copy_is_wanted_at_twice_the_pixels() {
        let l = live();
        assert!(!l.wants_sharper(200 * 100 * 2 - 1));
        assert!(l.wants_sharper(200 * 100 * 2));
    }

    #[test]
    fn a_picture_scaled_down_to_read_is_not_read_again_at_its_own_size() {
        let mut l = Live::default();
        l.begin(740 * 16000);
        l.land(TextResult { words: Vec::new(), lines: Vec::new() }, (105, 2285));
        assert!(!l.wants_sharper(740 * 16000));
        assert!(l.wants_sharper(2 * 740 * 16000));
    }

    fn line(x0: f32, y0: f32, x1: f32, y1: f32, text: &str) -> Line {
        let n = text.chars().count() as f32;
        let cw = (x1 - x0) / n;
        let chars = text.chars().enumerate().map(|(i, c)| (c.to_string(), Rect::new(x0 + i as f32 * cw, y0, x0 + (i + 1) as f32 * cw, y1))).collect();
        (Rect::new(x0, y0, x1, y1), chars)
    }

    #[test]
    fn zones_overlap_and_their_kept_parts_tile_the_picture() {
        for len in [2048usize, 2049, 5000, 16000] {
            let s = spans(len);
            assert_eq!(s[0].2 .0, 0);
            assert_eq!(s.last().unwrap().2 .1, len);
            for (a, b) in s.iter().zip(s.iter().skip(1)) {
                assert_eq!(a.2 .1, b.2 .0);
                assert_eq!(a.1 - b.0, ZONE_OVERLAP);
            }
            assert!(s.iter().all(|&(a, b, _)| b - a <= ZONE));
        }
        let z = zones(5000, 3000);
        assert_eq!(z.len(), 3 * 2);
        for y in (0..3000).step_by(97) {
            for x in (0..5000).step_by(89) {
                let p = Rect::new(x as f32, y as f32, x as f32 + 1., y as f32 + 1.);
                let r = Rect::new(p.x0 - 0.5, p.y0 - 0.5, p.x0 + 0.5, p.y0 + 0.5);
                assert_eq!(z.iter().filter(|z| z.owns(&r)).count(), 1, "{x},{y}");
            }
        }
        assert!(!needs_zones(2560, 2000) && needs_zones(740, 16000));
    }

    #[test]
    fn a_line_cut_by_a_zone_edge_reads_whole_once() {
        // Two zones side by side; their kept halves meet at x = 1920.
        let mut z = Zoned::new(3800, 1000, vec![line(1500., 500., 2400., 520., "COARSE"), line(100., 100., 900., 400., "BIG")], (3800, 1000));
        assert_eq!(z.zones.len(), 2);
        let (left, right) = (line(1500., 500., 1920., 520., "HELLO"), line(1920., 501., 2400., 521., " WORLD"));
        z.land(0, vec![left]);
        let half = z.page();
        let text: Vec<&str> = half.words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(text, ["BIG", "HELLO"], "a sharper piece replaces the whole-picture line it overlaps");
        z.coarse.push(line(2500., 800., 2900., 820., "LATER"));
        assert!(z.page().words.iter().any(|w| w.text == "LATER"), "an unread zone keeps the whole-picture line");
        z.coarse.pop();
        z.land(1, vec![right, line(150., 200., 300., 220., "UNDER")]);
        let page = z.page();
        let text: Vec<&str> = page.words.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(text, ["BIG", "HELLO", "WORLD"]);
        assert_eq!(page.words[1].line, page.words[2].line);
    }

    #[test]
    fn a_word_never_takes_the_box_of_another_line_on_its_row() {
        // A label and a value set apart, as the reader finds them in a settings screenshot.
        let mut l = Live::default();
        let words = vec![word("Current", 98., 205., 263., 248., 0), word("Version", 285., 205., 443., 248., 0), word("v0.5.2", 830., 203., 956., 250., 1)];
        l.land(TextResult { words, lines: vec![Rect::new(84., 205., 458., 248.), Rect::new(822., 203., 971., 250.)] }, (1080, 681));
        assert_eq!(l.rects((0, 0)), [Rect::new(84., 205., 268.5, 248.)]);
        assert_eq!(l.rects((1, 1)), [Rect::new(279.5, 205., 458., 248.)]);
        assert_eq!(l.rects((2, 2)), [Rect::new(822., 203., 971., 250.)]);
        // Both selected, the space between them stays clear.
        assert_eq!(l.rects((1, 2)), [Rect::new(279.5, 205., 458., 248.), Rect::new(822., 203., 971., 250.)]);
    }

    #[test]
    fn overlapping_boxes_on_one_row_select_as_one() {
        let mut l = Live { handles: false, ..Live::default() };
        let words = vec![word("Cat", 100., 100., 300., 220., 0), word("cursor", 290., 125., 800., 220., 1)];
        l.land(TextResult { words, lines: vec![Rect::new(100., 100., 320., 220.), Rect::new(280., 125., 800., 220.)] }, (1000, 400));
        l.select_all();
        let f = Frame { t: (0., 0.), vis: (1000., 400.), src: (1000., 400.), turns: 0 };
        let q = l.quads(&f, false);
        assert_eq!(q.len(), 1);
        assert!(q[0].rect.iter().zip([97.5, 97.5, 802.5, 222.5]).all(|(a, b)| (a - b).abs() < 1e-3), "{:?}", q[0].rect);
        assert_eq!(q[0].radii, [4.; 4]);
    }

    #[test]
    fn stacked_boxes_meet_without_painting_twice() {
        let f = frame(0);
        let rects = vec![Rect::new(10., 10., 90., 32.), Rect::new(10., 28., 60., 50.)];
        let q: Vec<Quad> = merged(rects, 4., Kind::Fill, &f).collect();
        assert_eq!(q.len(), 2);
        assert_eq!(q[0].rect[3], q[1].rect[1]);
        // The joined corners are square; the free ones stay round.
        assert_eq!(q[0].radii, [4., 4., 4., 0.]);
        assert_eq!(q[1].radii, [0., 0., 4., 4.]);
    }

    #[test]
    fn a_box_grown_by_a_join_takes_in_those_it_now_reaches() {
        let rects = vec![Rect::new(0., 0., 10., 10.), Rect::new(30., 0., 40., 10.), Rect::new(8., 0., 32., 10.)];
        assert_eq!(join_rows(rects), [Rect::new(0., 0., 40., 10.)]);
    }
}

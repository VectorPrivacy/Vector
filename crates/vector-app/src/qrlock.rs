//! Locking on to a symbol: find where it sits, straighten it onto its own grid, and add up what
//! each square looked like over several frames, the way a phone stacks a night sky. A square
//! hidden or washed out in one frame counts for little there and is filled in by another.

use rxing::common::{DetectorRXingResult, HybridBinarizer};
use rxing::{Binarizer, Luma8LuminanceSource};

use crate::qrdecode::{self, Module};

/// Frames without the symbol before what was gathered is dropped.
const LOST_AFTER: u8 = 8;
/// Two views of one symbol agree on far more of their sure squares than this; two symbols on half.
const SAME_SYMBOL: f32 = 0.72;

/// Above this a place is right and nothing else is tried.
const SURE_FIT: f32 = 0.9;
/// Below this a place is too doubtful for its squares to join the others.
pub const STACK_FIT: f32 = 0.72;
/// Guesses a search weighs at most, so a busy scene can't stall the camera.
const TRIES: usize = 18;
/// The densest symbol a search looks for; Vector draws none past version 27. The usual finder
/// still reads larger ones.
const LARGEST: usize = 30;

/// Where a symbol's squares are in the picture: a map from grid units to pixels.
#[derive(Clone, Copy)]
pub struct Place {
    dim: usize,
    /// Images of the finder centres (top left, top right, bottom left) and of the far corner's
    /// alignment centre.
    pins: [(f32, f32); 4],
}

impl Place {
    fn grid_pins(dim: usize) -> [(f32, f32); 4] {
        let d = dim as f32;
        let far = if dim > 21 { d - 6.5 } else { d - 3.5 };
        [(3.5, 3.5), (d - 3.5, 3.5), (3.5, d - 3.5), (far, far)]
    }

    /// One frame's squares, read on their own.
    pub fn decode(&self, soft: &[f32]) -> Option<String> {
        qrdecode::decode(soft, self.dim)
    }

    fn map(&self) -> [f32; 8] {
        let from = Self::grid_pins(self.dim);
        let mut a = [[0f32; 9]; 8];
        for i in 0..4 {
            let ((x, y), (u, v)) = (from[i], self.pins[i]);
            a[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
            a[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
        }
        for c in 0..8 {
            let p = (c..8).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs())).unwrap_or(c);
            a.swap(c, p);
            if a[c][c].abs() < 1e-9 {
                return [0.0; 8];
            }
            for r in 0..8 {
                if r != c {
                    let f = a[r][c] / a[c][c];
                    for k in c..9 {
                        a[r][k] -= f * a[c][k];
                    }
                }
            }
        }
        std::array::from_fn(|i| a[i][8] / a[i][i])
    }
}

#[inline]
fn project(h: &[f32; 8], x: f32, y: f32) -> (f32, f32) {
    let w = h[6] * x + h[7] * y + 1.0;
    ((h[0] * x + h[1] * y + h[2]) / w, (h[3] * x + h[4] * y + h[5]) / w)
}

#[inline]
fn pixel(grey: &[u8], n: usize, (x, y): (f32, f32)) -> f32 {
    let (x, y) = (x.clamp(0.0, (n - 2) as f32), y.clamp(0.0, (n - 2) as f32));
    let (x0, y0) = (x as usize, y as usize);
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let p = |dx: usize, dy: usize| grey[(y0 + dy) * n + x0 + dx] as f32;
    (p(0, 0) * (1.0 - fx) + p(1, 0) * fx) * (1.0 - fy) + (p(0, 1) * (1.0 - fx) + p(1, 1) * fx) * fy
}

/// Where the finder patterns put a symbol, if they can be made out.
pub fn locate(grey: &[u8], n: usize) -> Option<Place> {
    let binarizer = HybridBinarizer::new(Luma8LuminanceSource::new(grey.to_vec(), n as u32, n as u32).ok()?);
    let hints = rxing::DecodeHints { TryHarder: Some(true), ..Default::default() };
    let found = rxing::qrcode::detector::Detector::new(binarizer.get_black_matrix().ok()?).detect_with_hints(&hints).ok()?;
    let dim = found.getBits().width() as usize;
    qrdecode::version_of(dim)?;
    let p = found.getPoints();
    let (bl, tl, tr) = (p.first()?, p.get(1)?, p.get(2)?);
    let far = match p.get(3) {
        Some(a) => (a.x, a.y),
        None => {
            // No alignment pattern seen: where it would be on a flat, square-on symbol.
            let k = if dim > 21 { (dim as f32 - 10.0) / (dim as f32 - 7.0) } else { 1.0 };
            (tl.x + k * (tr.x - tl.x + bl.x - tl.x), tl.y + k * (tr.y - tl.y + bl.y - tl.y))
        }
    };
    Some(Place { dim, pins: [(tl.x, tl.y), (tr.x, tr.y), (bl.x, bl.y), far] })
}

/// Each pixel against the mean of its surroundings: true where darker.
fn threshold(grey: &[u8], n: usize) -> Vec<bool> {
    let w = n + 1;
    let mut sums = vec![0u32; w * w];
    for y in 0..n {
        let mut row = 0;
        for x in 0..n {
            row += grey[y * n + x] as u32;
            sums[(y + 1) * w + x + 1] = sums[y * w + x + 1] + row;
        }
    }
    let r = (n / 16).max(8);
    let mut dark = vec![false; n * n];
    for y in 0..n {
        let (a, b) = (y.saturating_sub(r), (y + r + 1).min(n));
        for x in 0..n {
            let (c, d) = (x.saturating_sub(r), (x + r + 1).min(n));
            let total = sums[b * w + d] + sums[a * w + c] - sums[a * w + d] - sums[b * w + c];
            dark[y * n + x] = (grey[y * n + x] as u32 * ((b - a) * (d - c)) as u32) < total.saturating_sub(total / 16);
        }
    }
    dark
}

/// Something shaped like a finder pattern, seen on several scan lines.
#[derive(Clone, Copy)]
struct Eye {
    x: f32,
    y: f32,
    module: f32,
    hits: u32,
}

/// Through `at` along one axis: dark, light, dark, light, dark in about 1:1:3:1:1. Loose on
/// purpose, as damage moves edges; what comes of it is checked against the whole symbol.
fn cross(dark: &[bool], n: usize, at: (usize, usize), vertical: bool, module: f32) -> Option<(f32, f32)> {
    let get = |i: isize| {
        if i < 0 || i >= n as isize {
            return None;
        }
        Some(if vertical { dark[i as usize * n + at.0] } else { dark[at.1 * n + i as usize] })
    };
    let start = if vertical { at.1 } else { at.0 } as isize;
    if get(start) != Some(true) {
        return None;
    }
    let limit = (module * 5.0) as isize + 2;
    let walk = |step: isize| {
        let mut runs = [0isize; 3];
        let (mut i, mut phase) = (start + step, 0);
        while phase < 3 && runs[phase] <= limit {
            match get(i) {
                Some(d) if d == (phase != 1) => {
                    runs[phase] += 1;
                    i += step;
                }
                Some(_) => phase += 1,
                None => break,
            }
        }
        runs
    };
    let (before, after) = (walk(-1), walk(1));
    let runs = [before[2], before[1], before[0] + after[0] + 1, after[1], after[2]].map(|v| v as f32);
    let size = runs.iter().sum::<f32>() / 7.0;
    let fits = [1.0, 1.0, 3.0, 1.0, 1.0].iter().zip(runs).all(|(want, got)| (got - want * size).abs() <= size * (0.5 + want * 0.2));
    let centre = start as f32 + (after[0] - before[0]) as f32 / 2.0 + 0.5;
    fits.then_some((centre, size))
}

fn eyes(dark: &[bool], n: usize) -> Vec<Eye> {
    let mut found: Vec<Eye> = Vec::new();
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for y in 1..n {
        runs.clear();
        let row = &dark[y * n..(y + 1) * n];
        let mut start = 0;
        for x in 1..=n {
            if x == n || row[x] != row[start] {
                runs.push((start, x - start));
                start = x;
            }
        }
        for w in runs.windows(5) {
            if !row[w[0].0] {
                continue;
            }
            let size = w.iter().map(|r| r.1).sum::<usize>() as f32 / 7.0;
            let ok = size >= 1.2
                && [1.0, 1.0, 3.0, 1.0, 1.0].iter().zip(w).all(|(want, got)| (got.1 as f32 - want * size).abs() <= size * (0.4 + want * 0.2));
            if !ok {
                continue;
            }
            let x = w[2].0 + w[2].1 / 2;
            let Some((cy, tall)) = cross(dark, n, (x, y), true, size) else { continue };
            let Some((cx, wide)) = cross(dark, n, (x, cy as usize), false, size) else { continue };
            let module = (tall + wide) / 2.0;
            match found.iter_mut().find(|e| (e.x - cx).hypot(e.y - cy) < e.module * 3.0) {
                Some(e) => {
                    let k = e.hits as f32;
                    (e.x, e.y, e.module) = ((e.x * k + cx) / (k + 1.0), (e.y * k + cy) / (k + 1.0), (e.module * k + module) / (k + 1.0));
                    e.hits += 1;
                }
                None => found.push(Eye { x: cx, y: cy, module, hits: 1 }),
            }
        }
    }
    // A real eye is crossed by many rows; noise by one.
    found.retain(|e| e.hits >= 2);
    found.sort_by_key(|e| std::cmp::Reverse(e.hits));
    found.truncate(8);
    found
}

/// Where the known patterns of a symbol of this size would fall, and how many of them do.
fn agreement(dark: &[bool], n: usize, place: &Place, known: &[(f32, f32, bool)]) -> f32 {
    let h = place.map();
    let same = known
        .iter()
        .filter(|&&(x, y, want)| {
            let (u, v) = project(&h, x, y);
            u >= 0.0 && v >= 0.0 && u < n as f32 && v < n as f32 && dark[v as usize * n + u as usize] == want
        })
        .count();
    same as f32 / known.len().max(1) as f32
}

fn known(dim: usize) -> Vec<(f32, f32, bool)> {
    let Some(ver) = qrdecode::version_of(dim) else { return Vec::new() };
    let of = |(i, m): (usize, &Module)| {
        let dark = match m {
            Module::Dark => true,
            Module::Light => false,
            _ => return None,
        };
        Some(((i % dim) as f32 + 0.5, (i / dim) as f32 + 0.5, dark))
    };
    qrdecode::layout(ver).iter().enumerate().filter_map(of).collect()
}

/// A finder search that bears a crack or glare across the symbol: any two corners are enough,
/// the third follows, and the guess that best fits every known pattern wins.
pub fn search(grey: &[u8], n: usize) -> Option<Place> {
    let dark = threshold(grey, n);
    let eyes = eyes(&dark, n);
    // Corners (top left, top right, bottom left) as three points and a module size.
    let mut guesses: Vec<([(f32, f32); 3], f32)> = Vec::new();
    for (i, a) in eyes.iter().enumerate() {
        for (j, b) in eyes.iter().enumerate() {
            let module = (a.module + b.module) / 2.0;
            if i == j || (a.module / b.module - 1.0).abs() > 0.4 || (a.x - b.x).hypot(a.y - b.y) < module * 12.0 {
                continue;
            }
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            // `a` top left and `b` top right, or `b` bottom left.
            guesses.push(([(a.x, a.y), (b.x, b.y), (a.x - dy, a.y + dx)], module));
            guesses.push(([(a.x, a.y), (a.x + dy, a.y - dx), (b.x, b.y)], module));
            // `a` top right and `b` bottom left, across the diagonal.
            let tl = ((a.x + b.x) / 2.0 - dy / 2.0, (a.y + b.y) / 2.0 + dx / 2.0);
            guesses.push(([tl, (a.x, a.y), (b.x, b.y)], module));
        }
    }
    // A corner guessed from the other two misses by the perspective: take the eye seen there.
    let mut corners: Vec<(usize, [(f32, f32); 3], f32)> = Vec::new();
    for (guess, module) in guesses {
        let mut real = 0;
        let points = guess.map(|p| {
            let far = |e: &(f32, f32)| (e.0 - p.0).hypot(e.1 - p.1);
            let near = eyes.iter().map(|e| (e.x, e.y)).min_by(|a, b| far(a).total_cmp(&far(b)));
            let seen = near.filter(|e| far(e) < module * 8.0);
            real += seen.is_some() as usize;
            seen.unwrap_or(p)
        });
        let inside = points.iter().all(|p| p.0 > 0.0 && p.1 > 0.0 && p.0 < n as f32 && p.1 < n as f32);
        if inside && !corners.iter().any(|c| c.1 == points) {
            corners.push((real, points, module));
        }
    }
    // Three corners seen beat two; then the guess most like a square.
    let skew = |[tl, tr, bl]: [(f32, f32); 3]| {
        let (ax, ay, bx, by) = (tr.0 - tl.0, tr.1 - tl.1, bl.0 - tl.0, bl.1 - tl.1);
        let (a, b) = (ax.hypot(ay), bx.hypot(by));
        ((ax * bx + ay * by) / (a * b).max(1.0)).abs() + (a / b.max(1.0) - 1.0).abs()
    };
    // Further from square than a steep view of one.
    corners.retain(|c| skew(c.1) < 0.6);
    corners.sort_by(|a, b| b.0.cmp(&a.0).then(skew(a.1).total_cmp(&skew(b.1))));
    let mut cache: Vec<(usize, Vec<(f32, f32, bool)>)> = Vec::new();
    let mut ranked: Vec<(f32, Place)> = Vec::new();
    for (_, [tl, tr, bl], module) in corners.into_iter().take(10) {
        let span = ((tr.0 - tl.0).hypot(tr.1 - tl.1) + (bl.0 - tl.0).hypot(bl.1 - tl.1)) / 2.0;
        let near = ((span / module + 7.0 - 17.0) / 4.0).round() as isize;
        if near > LARGEST as isize || ranked.len() >= TRIES {
            continue;
        }
        // A dense symbol's module is measured too roughly to name its size outright.
        let reach = (near / 10).clamp(1, 3);
        for ver in (near - reach).max(1)..=(near + reach).min(LARGEST as isize) {
            let dim = ver as usize * 4 + 17;
            let k = if dim > 21 { (dim as f32 - 10.0) / (dim as f32 - 7.0) } else { 1.0 };
            let far = (tl.0 + k * (tr.0 - tl.0 + bl.0 - tl.0), tl.1 + k * (tr.1 - tl.1 + bl.1 - tl.1));
            let place = find_far(grey, n, Place { dim, pins: [tl, tr, bl, far] });
            if !cache.iter().any(|c| c.0 == dim) {
                cache.push((dim, known(dim)));
            }
            let Some((_, marks)) = cache.iter().find(|c| c.0 == dim) else { continue };
            ranked.push((agreement(&dark, n, &place, marks), place));
        }
    }
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
    ranked
        .into_iter()
        .take(4)
        .map(|(_, place)| {
            let place = refine(grey, n, place);
            let marks = cache.iter().find(|c| c.0 == place.dim).map_or(&[][..], |c| &c.1);
            (agreement(&dark, n, &place, marks), place)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        // Half of all squares agree by chance.
        .filter(|best| best.0 > 0.68)
        .map(|best| best.1)
}

/// How well a small square mark (dark centre, light ring, dark ring) sits at `points` moved by
/// `off`, -1 to 1.
fn mark(grey: &[u8], n: usize, points: &[(f32, f32); 25], off: (f32, f32)) -> f32 {
    let (mut sum, mut lo, mut hi) = (0.0, 255f32, 0f32);
    for (i, &(u, v)) in points.iter().enumerate() {
        let p = pixel(grey, n, (u + off.0, v + off.1));
        (lo, hi) = (lo.min(p), hi.max(p));
        // 16 squares are dark-ringed, 8 light, weighed to cancel.
        let ring = (i % 5).abs_diff(2).max((i / 5).abs_diff(2));
        sum += if ring == 1 { p * 2.0 } else { -p * 16.0 / 17.0 };
    }
    if hi - lo < 16.0 { 0.0 } else { sum / (16.0 * (hi - lo)) }
}

/// The offset, within `reach` modules of where `h` puts it, that best shows a mark at `at`.
fn seek(grey: &[u8], n: usize, h: &[f32; 8], at: (f32, f32), from: (f32, f32), reach: f32) -> Option<(f32, f32)> {
    let points: [(f32, f32); 25] = std::array::from_fn(|i| project(h, at.0 + (i % 5) as f32 - 2.0, at.1 + (i / 5) as f32 - 2.0));
    let module = (points[13].0 - points[12].0).hypot(points[13].1 - points[12].1);
    let step = (module * 0.3).max(0.7);
    let steps = (reach * module / step).ceil() as i32;
    let mut best = (0.0, from);
    for dy in -steps..=steps {
        for dx in -steps..=steps {
            let off = (from.0 + dx as f32 * step, from.1 + dy as f32 * step);
            // Nearer the prediction wins a tie: data squares can imitate a mark.
            let score = mark(grey, n, &points, off) - 0.004 * (dx.abs() + dy.abs()) as f32;
            if score > best.0 {
                best = (score, off);
            }
        }
    }
    (best.0 > 0.45).then_some(best.1)
}

/// Walks the alignment marks outwards from the top left, predicting each from the ones before,
/// so a tilt that the four pins misjudge is followed a little at a time. Moves the far pin onto
/// the last mark.
fn find_far(grey: &[u8], n: usize, mut place: Place) -> Place {
    if place.dim <= 21 {
        return place;
    }
    let far = Place::grid_pins(place.dim)[3];
    let off = if place.dim < 45 {
        seek(grey, n, &place.map(), far, (0.0, 0.0), 5.0)
    } else {
        Bend::of(grey, n, &place).off.last().copied()
    };
    if let Some(off) = off {
        place.pins[3].0 += off.0;
        place.pins[3].1 += off.1;
    }
    place
}

/// What is left after the four pins: how far each alignment mark sits from where they put it.
/// Lens distortion, a curved screen and a tilt misjudged all show up here.
struct Bend {
    at: Vec<f32>,
    off: Vec<(f32, f32)>,
}

impl Bend {
    fn of(grey: &[u8], n: usize, place: &Place) -> Self {
        let centres = qrdecode::version_of(place.dim).map(qrdecode::alignment_centres).unwrap_or_default();
        let at: Vec<f32> = centres.iter().map(|&c| c as f32 + 0.5).collect();
        let k = at.len();
        let h = place.map();
        let mut off = vec![(0.0, 0.0); k * k];
        for sum in 0..(2 * k).saturating_sub(1) {
            for j in 0..k {
                let Some(i) = sum.checked_sub(j).filter(|&i| i < k) else { continue };
                if (i == 0 && j == 0) || (i == k - 1 && j == 0) || (i == 0 && j == k - 1) {
                    continue;
                }
                let o = |i: usize, j: usize| off[j * k + i];
                let on = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| (a.0 + b.0 - c.0, a.1 + b.1 - c.1);
                let from = match (i, j) {
                    (1, 0) | (0, 1) => (0.0, 0.0),
                    (_, 0) => on(o(i - 1, 0), o(i - 1, 0), o(i - 2, 0)),
                    (0, _) => on(o(0, j - 1), o(0, j - 1), o(0, j - 2)),
                    _ => on(o(i - 1, j), o(i, j - 1), o(i - 1, j - 1)),
                };
                off[j * k + i] = seek(grey, n, &h, (at[i], at[j]), from, 1.5).unwrap_or(from);
            }
        }
        Self { at, off }
    }

    fn shift(&self, x: f32, y: f32) -> (f32, f32) {
        let k = self.at.len();
        if k < 2 {
            return (0.0, 0.0);
        }
        let cell = |v: f32| {
            let i = self.at.partition_point(|&c| c <= v).clamp(1, k - 1) - 1;
            (i, ((v - self.at[i]) / (self.at[i + 1] - self.at[i])).clamp(0.0, 1.0))
        };
        let ((i, fx), (j, fy)) = (cell(x), cell(y));
        let o = |i: usize, j: usize| self.off[j * k + i];
        let mix = |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        mix(mix(o(i, j), o(i + 1, j), fx), mix(o(i, j + 1), o(i + 1, j + 1), fx), fy)
    }
}

/// The last frame's place, moved onto where its corners are now.
fn follow(grey: &[u8], n: usize, dark: &[bool], last: &Place) -> Place {
    let seen = eyes(dark, n);
    let d = last.dim as f32;
    let module = (last.pins[1].0 - last.pins[0].0).hypot(last.pins[1].1 - last.pins[0].1) / (d - 7.0);
    let [tl, tr, bl] = [0, 1, 2].map(|i| {
        let p = last.pins[i];
        let far = |e: &Eye| (e.x - p.0).hypot(e.y - p.1);
        let near = seen.iter().min_by(|a, b| far(a).total_cmp(&far(b))).filter(|e| far(e) < module * 10.0);
        near.map_or(p, |e| (e.x, e.y))
    });
    // The far pin moves with the corners.
    let shift = |i: usize, p: (f32, f32)| (p.0 - last.pins[i].0, p.1 - last.pins[i].1);
    let (a, b, c) = (shift(0, tl), shift(1, tr), shift(2, bl));
    let far = (last.pins[3].0 + b.0 + c.0 - a.0, last.pins[3].1 + b.1 + c.1 - a.1);
    refine(grey, n, Place { dim: last.dim, pins: [tl, tr, bl, far] })
}

/// The best account of where the symbol is, and the share of its own patterns that read right
/// there: from the usual finder, from the frame before, or from our own search when those fail.
pub fn place(level: &[u8], mended: &[u8], n: usize, last: Option<&Place>) -> Option<(Place, f32)> {
    let dark = threshold(level, n);
    let fit = |p: Place| (p, if qrdecode::version_of(p.dim).is_some() { agreement(&dark, n, &p, &known(p.dim)) } else { 0.0 });
    let better = |a: Option<(Place, f32)>, b: (Place, f32)| Some(a.filter(|a| a.1 >= b.1).unwrap_or(b));
    let mut best = locate(level, n).or_else(|| locate(mended, n)).map(|p| fit(refine(level, n, p)));
    if best.is_none_or(|b| b.1 <= SURE_FIT)
        && let Some(last) = last
    {
        best = better(best, fit(follow(level, n, &dark, last)));
    }
    if best.is_none_or(|b| b.1 <= SURE_FIT)
        && let Some(found) = search(level, n)
    {
        best = better(best, fit(found));
    }
    best
}

/// Nudges the four pins until the patterns every symbol carries read as they should.
pub fn refine(grey: &[u8], n: usize, mut place: Place) -> Place {
    let Some(ver) = qrdecode::version_of(place.dim) else { return place };
    let dim = place.dim;
    let known: Vec<(f32, f32, f32)> = qrdecode::layout(ver)
        .iter()
        .enumerate()
        .filter_map(|(i, m)| {
            let sign = match m {
                Module::Dark => -1.0,
                Module::Light => 1.0,
                _ => return None,
            };
            Some(((i % dim) as f32 + 0.5, (i / dim) as f32 + 0.5, sign))
        })
        .collect();
    let score = |p: &Place| {
        let h = p.map();
        known.iter().map(|&(x, y, sign)| sign * pixel(grey, n, project(&h, x, y))).sum::<f32>()
    };
    let module = (place.pins[1].0 - place.pins[0].0).hypot(place.pins[1].1 - place.pins[0].1) / (dim as f32 - 7.0);
    let mut best = score(&place);
    for step in [0.5, 0.25, 0.12] {
        for _ in 0..3 {
            let mut moved = false;
            for pin in 0..4 {
                for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                    let mut next = place;
                    next.pins[pin].0 += dx * step * module;
                    next.pins[pin].1 += dy * step * module;
                    let s = score(&next);
                    if s > best {
                        (place, best, moved) = (next, s, true);
                    }
                }
            }
            if !moved {
                break;
            }
        }
    }
    place
}

/// Every square's value from -1 (surely light) to 1 (surely dark), near 0 where the picture
/// can't say: little contrast around it, blown out, or not one tone across the square.
pub fn sample(grey: &[u8], n: usize, place: &Place, sharpen: f32) -> Vec<f32> {
    const TILE: usize = 6;
    let dim = place.dim;
    let h = place.map();
    let bend = Bend::of(grey, n, place);
    let mut level = vec![0f32; dim * dim];
    let mut spread = vec![0f32; dim * dim];
    for y in 0..dim {
        for x in 0..dim {
            let off = bend.shift(x as f32 + 0.5, y as f32 + 0.5);
            let at = |dx: f32, dy: f32| {
                let (u, v) = project(&h, x as f32 + dx, y as f32 + dy);
                pixel(grey, n, (u + off.0, v + off.1))
            };
            let points = [at(0.5, 0.5), at(0.3, 0.3), at(0.7, 0.3), at(0.3, 0.7), at(0.7, 0.7)];
            level[y * dim + x] = (2.0 * points[0] + points[1] + points[2] + points[3] + points[4]) / 6.0;
            let (lo, hi) = points.iter().fold((255f32, 0f32), |(lo, hi), &v| (lo.min(v), hi.max(v)));
            spread[y * dim + x] = hi - lo;
        }
    }
    if sharpen > 0.0 {
        // Blur bleeds each square into its neighbours: take some of them back out.
        let soft = level.clone();
        for y in 0..dim {
            for x in 0..dim {
                let at = |x: usize, y: usize| soft[y.min(dim - 1) * dim + x.min(dim - 1)];
                let around = at(x.saturating_sub(1), y) + at(x + 1, y) + at(x, y.saturating_sub(1)) + at(x, y + 1);
                level[y * dim + x] += sharpen * (at(x, y) - around / 4.0);
            }
        }
    }
    // Black and white as each neighbourhood shows them.
    let tiles = dim.div_ceil(TILE);
    let mut ends = vec![(0f32, 0f32); tiles * tiles];
    let mut near = Vec::with_capacity(9 * TILE * TILE);
    for ty in 0..tiles {
        for tx in 0..tiles {
            near.clear();
            for y in (ty * TILE).saturating_sub(TILE / 2)..((ty + 1) * TILE + TILE / 2).min(dim) {
                for x in (tx * TILE).saturating_sub(TILE / 2)..((tx + 1) * TILE + TILE / 2).min(dim) {
                    near.push(level[y * dim + x]);
                }
            }
            near.sort_by(f32::total_cmp);
            ends[ty * tiles + tx] = (near[near.len() / 10], near[near.len() * 9 / 10]);
        }
    }
    (0..dim * dim)
        .map(|i| {
            let (x, y) = (i % dim, i / dim);
            let (lo, hi) = ends[y / TILE * tiles + x / TILE];
            let range = hi - lo;
            if range < 8.0 {
                return 0.0;
            }
            let v = ((lo + hi) / 2.0 - level[i]) / (range / 2.0);
            let mut trust = (range / 70.0).min(1.0);
            trust *= 1.0 - (spread[i] / range).min(1.0) * 0.5;
            if level[i] > 250.0 && lo > 180.0 {
                trust *= 0.1;
            }
            v.clamp(-1.0, 1.0) * trust
        })
        .collect()
}

/// What has been gathered about the symbol in view.
#[derive(Default)]
pub struct Stack {
    /// Where the symbol was last made out.
    pub last: Option<Place>,
    dim: usize,
    sum: Vec<f32>,
    weight: Vec<f32>,
    missed: u8,
}

impl Stack {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// A frame with no symbol in it.
    pub fn miss(&mut self) {
        self.missed = self.missed.saturating_add(1);
        if self.missed >= LOST_AFTER {
            self.clear();
        }
    }

    pub fn add(&mut self, place: &Place, soft: &[f32]) {
        if self.dim != place.dim || !self.agrees(soft) {
            self.dim = place.dim;
            self.sum = vec![0.0; soft.len()];
            self.weight = vec![0.0; soft.len()];
        }
        self.missed = 0;
        self.last = Some(*place);
        for ((sum, weight), &v) in self.sum.iter_mut().zip(&mut self.weight).zip(soft) {
            // Old frames fade, so a bad one is not carried forever.
            *sum = *sum * 0.85 + v * v.abs();
            *weight = *weight * 0.85 + v.abs();
        }
    }

    fn agrees(&self, soft: &[f32]) -> bool {
        let Some(ver) = qrdecode::version_of(self.dim) else { return false };
        let (mut same, mut all) = (0u32, 0u32);
        for ((&sum, &v), m) in self.sum.iter().zip(soft).zip(qrdecode::layout(ver)) {
            if m == Module::Data && v.abs() > 0.5 && sum.abs() > 0.25 {
                all += 1;
                same += ((v > 0.0) == (sum > 0.0)) as u32;
            }
        }
        all < 64 || same as f32 >= all as f32 * SAME_SYMBOL
    }

    /// The weighted vote per square. A square seen clearly once outweighs many murky looks.
    pub fn read(&self) -> Option<String> {
        let soft: Vec<f32> = self.sum.iter().zip(&self.weight).map(|(&s, &w)| s / w.max(0.6)).collect();
        qrdecode::decode(&soft, self.dim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use qrcodegen::{QrCode, QrCodeEcc};

    fn seen(text: &str) -> (Place, Vec<f32>) {
        let code = QrCode::encode_text(text, QrCodeEcc::Medium).unwrap();
        let dim = code.size() as usize;
        let soft = (0..dim * dim).map(|i| if code.get_module((i % dim) as i32, (i / dim) as i32) { 1.0 } else { -1.0 }).collect();
        (Place { dim, pins: [(0.0, 0.0); 4] }, soft)
    }

    #[test]
    fn a_new_code_never_mixes_with_the_last() {
        let mut stack = Stack::default();
        for text in ["transfer 7-orbit-lemon-stage", "transfer 2-mango-river-clock", "transfer 2-mango-river-clocc"] {
            let (place, soft) = seen(text);
            for _ in 0..6 {
                stack.add(&place, &soft);
            }
            assert_eq!(stack.read().as_deref(), Some(text));
        }
    }

    #[test]
    fn a_code_out_of_view_is_forgotten() {
        let (place, soft) = seen("transfer 7-orbit-lemon-stage");
        let mut stack = Stack::default();
        stack.add(&place, &soft);
        for _ in 0..LOST_AFTER {
            stack.miss();
        }
        assert_eq!(stack.read(), None);
    }

    /// Frames that each hide a different part, none of them readable alone.
    #[test]
    fn partial_looks_add_up() {
        let text = "transfer 7-orbit-lemon-stage";
        let (place, soft) = seen(text);
        let dim = place.dim;
        let mut stack = Stack::default();
        for third in 0..3 {
            let part: Vec<f32> = soft.iter().enumerate().map(|(i, &v)| if (i / dim) * 3 / dim == third { v } else { 0.0 }).collect();
            assert_eq!(place.decode(&part), None);
            stack.add(&place, &part);
        }
        assert_eq!(stack.read().as_deref(), Some(text));
    }
}

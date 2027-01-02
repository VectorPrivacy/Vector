//! The image crate's separable resize, the same arithmetic in the same order, so the output is
//! bit-identical. Each output row is filtered down the columns into one float row, then across:
//! no full-size float copy of the picture is ever held.

use image::imageops::FilterType;
use image::{DynamicImage, ImageBuffer, Pixel};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

fn kernel(filter: FilterType) -> Option<(fn(f32) -> f32, f32)> {
    match filter {
        FilterType::Triangle => Some((triangle, 1.)),
        FilterType::CatmullRom => Some((catmull_rom, 2.)),
        _ => None,
    }
}

fn triangle(x: f32) -> f32 {
    if x.abs() < 1.0 { 1.0 - x.abs() } else { 0.0 }
}

fn catmull_rom(x: f32) -> f32 {
    let (b, c) = (0.0f32, 0.5f32);
    let a = x.abs();
    let k = if a < 1.0 {
        (12.0 - 9.0 * b - 6.0 * c) * a.powi(3) + (-18.0 + 12.0 * b + 6.0 * c) * a.powi(2) + (6.0 - 2.0 * b)
    } else if a < 2.0 {
        (-b - 6.0 * c) * a.powi(3) + (6.0 * b + 30.0 * c) * a.powi(2) + (-12.0 * b - 48.0 * c) * a + (8.0 * b + 24.0 * c)
    } else {
        0.0
    };
    k / 6.0
}

/// Per output index, the first source index and how many follow; weights flattened alongside.
struct Taps {
    spans: Vec<(usize, usize, usize)>,
    weights: Vec<f32>,
    /// The longest span, and every span's weights padded to it with zeros: pixels summed side
    /// by side all take `longest` taps, and a zero tap adds nothing.
    longest: usize,
    padded: Vec<f32>,
}

impl Taps {
    fn new(len: u32, new_len: u32, kernel: fn(f32) -> f32, support: f32) -> Taps {
        let ratio = len as f32 / new_len as f32;
        let sratio = if ratio < 1.0 { 1.0 } else { ratio };
        let src_support = support * sratio;
        let mut spans = Vec::with_capacity(new_len as usize);
        let mut weights = Vec::new();
        for out in 0..new_len {
            let input = (out as f32 + 0.5) * ratio;
            let left = ((input - src_support).floor() as i64).clamp(0, len as i64 - 1);
            let right = ((input + src_support).ceil() as i64).clamp(left + 1, len as i64);
            let input = input - 0.5;
            let at = weights.len();
            let mut sum = 0.0;
            for i in left..right {
                let w = kernel((i as f32 - input) / sratio);
                weights.push(w);
                sum += w;
            }
            for w in &mut weights[at..] {
                *w /= sum;
            }
            spans.push((left as usize, (right - left) as usize, at));
        }
        let longest = spans.iter().map(|s| s.1).max().unwrap_or(0);
        let mut padded = vec![0.; spans.len() * longest];
        for (k, &(_, n, at)) in spans.iter().enumerate() {
            padded[k * longest..][..n].copy_from_slice(&weights[at..at + n]);
        }
        Taps { spans, weights, longest, padded }
    }

    /// How many source values a row read across by these taps must hold, `c` per index: the
    /// padded taps reach past the last index, and four-lane loads one value further.
    fn row_len(&self, len: usize, c: usize) -> usize {
        (len + self.longest) * c + 1
    }

    fn iter(&self) -> impl Iterator<Item = (usize, &[f32])> {
        self.spans.iter().map(|&(left, n, at)| (left, &self.weights[at..at + n]))
    }
}

type TapsKey = (u32, u32, usize, u32);

thread_local! {
    /// The last few filters and the float row: an animation's frames all resize alike.
    static TAPS: std::cell::RefCell<Vec<(TapsKey, Arc<Taps>)>> = const { std::cell::RefCell::new(Vec::new()) };
    static COLUMN: std::cell::Cell<Vec<f32>> = const { std::cell::Cell::new(Vec::new()) };
}

fn taps(len: u32, new_len: u32, kernel: fn(f32) -> f32, support: f32) -> Arc<Taps> {
    let key = (len, new_len, kernel as usize, support.to_bits());
    TAPS.with_borrow_mut(|all| {
        if let Some(i) = all.iter().position(|(k, _)| *k == key) {
            let hit = all.remove(i);
            all.push(hit);
            return all.last().expect("just pushed").1.clone();
        }
        let taps = Arc::new(Taps::new(len, new_len, kernel, support));
        // Only small filters are kept: each thread holds its own.
        if taps.weights.len() <= 8192 && new_len <= 1024 {
            if all.len() == 4 {
                all.remove(0);
            }
            all.push((key, taps.clone()));
        }
        taps
    })
}

/// One output row: the source rows its span reaches folded down the columns, then filtered across.
fn row_out<'a, const C: usize>(column: &mut [f32], lines: impl Iterator<Item = (&'a [u8], f32)>, across: &Taps, out: &mut [u8]) {
    column.fill(0.0);
    for (line, wt) in lines {
        fold(column, line, wt);
    }
    across_row::<C>(column, across, out);
}

fn fold(column: &mut [f32], line: &[u8], wt: f32) {
    for (acc, &v) in column.iter_mut().zip(line) {
        *acc += v as f32 * wt;
    }
}

fn across_row<const C: usize>(column: &[f32], across: &Taps, out: &mut [u8]) {
    if C == 3 || C == 4 {
        let reach = across.spans.last().map_or(0, |s| s.0) + across.longest;
        assert!(column.len() > reach * C, "column shorter than its padded taps reach");
        // SAFETY: the vector unit is baseline on both targets, and each load reads four
        // values from `(left + i) * C` for `i < longest`, within `column` by the check above.
        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
        unsafe {
            return simd::across::<C>(column, across, out);
        }
    }
    for ((left, ws), px) in across.iter().zip(out.chunks_exact_mut(C)) {
        let mut t = [0f32; C];
        for (i, &wt) in ws.iter().enumerate() {
            let p = &column[(left + i) * C..][..C];
            for c in 0..C {
                t[c] += p[c] * wt;
            }
        }
        for c in 0..C {
            px[c] = to_u8(t[c]);
        }
    }
}

/// [`across_row`] for three or four channels: a pixel's channels as one four-lane vector, four
/// pixels in flight. Each lane takes the same multiply then add, in the same order, as the
/// scalar loop, and rounds as [`to_u8`] does, so the bytes are the same.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
mod simd {
    use super::Taps;
    #[cfg(target_arch = "aarch64")]
    use std::arch::aarch64::*;
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;

    #[cfg(target_arch = "x86_64")]
    type V = __m128;
    #[cfg(target_arch = "aarch64")]
    type V = float32x4_t;

    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    unsafe fn tap(t: V, p: *const f32, w: f32) -> V {
        unsafe { _mm_add_ps(t, _mm_mul_ps(_mm_loadu_ps(p), _mm_set1_ps(w))) }
    }
    #[cfg(target_arch = "aarch64")]
    #[inline(always)]
    unsafe fn tap(t: V, p: *const f32, w: f32) -> V {
        unsafe { vaddq_f32(t, vmulq_f32(vld1q_f32(p), vdupq_n_f32(w))) }
    }

    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    unsafe fn zero() -> V {
        unsafe { _mm_setzero_ps() }
    }
    #[cfg(target_arch = "aarch64")]
    #[inline(always)]
    unsafe fn zero() -> V {
        unsafe { vdupq_n_f32(0.) }
    }

    /// The four lanes clamped to 0..=255, cut to whole, then up one where the cut lost a half
    /// or more: `to_u8` per lane.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    unsafe fn bytes(t: V) -> [u8; 4] {
        unsafe {
            let v = _mm_min_ps(_mm_max_ps(t, _mm_setzero_ps()), _mm_set1_ps(255.));
            let whole = _mm_cvttps_epi32(v);
            let up = _mm_cmpge_ps(_mm_sub_ps(v, _mm_cvtepi32_ps(whole)), _mm_set1_ps(0.5));
            let r = _mm_sub_epi32(whole, _mm_castps_si128(up));
            let r = _mm_packus_epi16(_mm_packs_epi32(r, r), _mm_setzero_si128());
            (_mm_cvtsi128_si32(r) as u32).to_le_bytes()
        }
    }
    #[cfg(target_arch = "aarch64")]
    #[inline(always)]
    unsafe fn bytes(t: V) -> [u8; 4] {
        unsafe {
            let v = vminq_f32(vmaxq_f32(t, vdupq_n_f32(0.)), vdupq_n_f32(255.));
            let whole = vcvtq_u32_f32(v);
            let up = vcgeq_f32(vsubq_f32(v, vcvtq_f32_u32(whole)), vdupq_n_f32(0.5));
            let r = vsubq_u32(whole, up);
            let r = vmovn_u16(vcombine_u16(vmovn_u32(r), vdup_n_u16(0)));
            (vget_lane_u32::<0>(vreinterpret_u32_u8(r))).to_le_bytes()
        }
    }

    pub(super) unsafe fn across<const C: usize>(column: &[f32], taps: &Taps, out: &mut [u8]) {
        let (m, base, nw) = (taps.longest, column.as_ptr(), taps.spans.len());
        let put = |k: usize, t: V, out: &mut [u8]| {
            let b = unsafe { bytes(t) };
            out[k * C..][..C].copy_from_slice(&b[..C]);
        };
        let mut k = 0;
        while k + 4 <= nw {
            let p = [0, 1, 2, 3].map(|q| unsafe { base.add(taps.spans[k + q].0 * C) });
            let w = [0, 1, 2, 3].map(|q| &taps.padded[(k + q) * m..][..m]);
            let mut t = unsafe { [zero(), zero(), zero(), zero()] };
            for i in 0..m {
                for q in 0..4 {
                    t[q] = unsafe { tap(t[q], p[q].add(i * C), w[q][i]) };
                }
            }
            for q in 0..4 {
                put(k + q, t[q], out);
            }
            k += 4;
        }
        for k in k..nw {
            let p = unsafe { base.add(taps.spans[k].0 * C) };
            let mut t = unsafe { zero() };
            for (i, &w) in taps.padded[k * m..][..m].iter().enumerate() {
                t = unsafe { tap(t, p.add(i * C), w) };
            }
            put(k, t, out);
        }
    }
}

/// `v.clamp(0.0, 255.0).round() as u8`; on x86 without `round`, a library call on SSE2.
#[inline(always)]
fn to_u8(v: f32) -> u8 {
    let v = v.clamp(0.0, 255.0);
    if cfg!(target_arch = "x86_64") {
        let whole = v as u32;
        (whole + u32::from(v - whole as f32 >= 0.5)) as u8
    } else {
        v.round() as u8
    }
}

fn run<const C: usize>(src: &[u8], w: u32, h: u32, nw: u32, nh: u32, kernel: fn(f32) -> f32, support: f32) -> Vec<u8> {
    let (w, nwu) = (w as usize, nw as usize);
    let down = taps(h, nh, kernel, support);
    let across = taps(w as u32, nw, kernel, support);
    let mut out = vec![0u8; nwu * nh as usize * C];
    let mut column = COLUMN.take();
    column.clear();
    column.resize(across.row_len(w, C), 0.);
    for ((top, ws), row) in down.iter().zip(out.chunks_exact_mut(nwu * C)) {
        let lines = ws.iter().enumerate().map(|(j, &wt)| (&src[(top + j) * w * C..][..w * C], wt));
        row_out::<C>(&mut column, lines, &across, row);
    }
    // A wide row is let go rather than held for the thread's life.
    if column.capacity() <= 1 << 14 {
        COLUMN.set(column);
    }
    out
}

/// [`resample`] fed its source a row at a time, top to bottom, so a decoder scales as it goes:
/// each row folds straight into the output rows it reaches, and nothing else of the source is
/// held. Bit-identical to [`resample`]: an output row still takes its source rows in order.
pub struct Rows<const C: usize> {
    n: usize,
    stride: usize,
    down: Arc<Taps>,
    across: Arc<Taps>,
    /// A float row per output row still taking source rows, by output row modulo `open`.
    acc: Vec<f32>,
    open: usize,
    started: usize,
    next: usize,
    out: Vec<u8>,
}

impl<const C: usize> Rows<C> {
    /// None for a filter [`resample`] hands to the image crate, or an empty side.
    pub fn new(w: u32, h: u32, nw: u32, nh: u32, filter: FilterType) -> Option<Self> {
        let (kernel, support) = kernel(filter)?;
        if w == 0 || h == 0 || nw == 0 || nh == 0 {
            return None;
        }
        let down = taps(h, nh, kernel, support);
        let across = taps(w, nw, kernel, support);
        // The most output rows one source row reaches.
        let (mut open, mut first) = (1, 0);
        for (r, &(top, _, _)) in down.spans.iter().enumerate() {
            while down.spans[first].0 + down.spans[first].1 <= top {
                first += 1;
            }
            open = open.max(r + 1 - first);
        }
        let n = w as usize * C;
        let stride = across.row_len(w as usize, C);
        Some(Self { n, stride, acc: vec![0.; open * stride], open, started: 0, next: 0, out: vec![0; nw as usize * C], down, across })
    }

    /// Source row `y`, which follows row `y - 1`: each output row it completes goes to `emit`.
    pub fn push(&mut self, y: usize, row: &[u8], mut emit: impl FnMut(usize, &[u8])) {
        let (n, stride) = (self.n, self.stride);
        while self.down.spans.get(self.started).is_some_and(|s| s.0 <= y) {
            self.acc[(self.started % self.open) * stride..][..stride].fill(0.0);
            self.started += 1;
        }
        let row = &row[..n];
        for r in self.next..self.started {
            let (top, len, at) = self.down.spans[r];
            if y < top + len {
                fold(&mut self.acc[(r % self.open) * stride..][..n], row, self.down.weights[at + y - top]);
            }
        }
        while self.next < self.started {
            let (top, len, _) = self.down.spans[self.next];
            if top + len > y + 1 {
                break;
            }
            across_row::<C>(&self.acc[(self.next % self.open) * stride..][..stride], &self.across, &mut self.out);
            emit(self.next, &self.out);
            self.next += 1;
        }
    }
}

/// [`resample`] fed its source in tiles, from any threads and in any order: each thread folds its
/// own tile while that is still in its cache, and whoever brings a row's last tile finishes the
/// row. Bit-identical to [`resample`]: every column still takes its source rows in order.
pub struct Tiles<'a, const C: usize> {
    /// Bytes in a source row, and source rows.
    line: usize,
    height: usize,
    /// Floats in an accumulator row.
    stride: usize,
    down: Arc<Taps>,
    across: Arc<Taps>,
    rows: Vec<TiledRow<'a>>,
    spare: Mutex<Vec<Box<[f32]>>>,
    finished: AtomicUsize,
    broken: AtomicBool,
}

struct TiledRow<'a> {
    /// Source bytes this row takes, those a tile has asked to add, and those added.
    total: usize,
    claimed: AtomicUsize,
    added: AtomicUsize,
    /// `stride` floats, null before the first tile and once finished.
    acc: AtomicPtr<f32>,
    /// Source rows from tiles that hold only part of this row's span.
    held: Mutex<Vec<Held>>,
    out: Mutex<&'a mut [u8]>,
}

/// Some whole rows of a tile, `width` bytes each, from source row `y` and byte `x`.
#[derive(Clone)]
struct Held {
    x: usize,
    y: usize,
    width: usize,
    rows: Arc<Vec<u8>>,
}

impl<'a, const C: usize> Tiles<'a, C> {
    /// `out` takes the result, four bytes a pixel. None for a filter [`resample`] hands to the
    /// image crate, an empty side, or an `out` of another size.
    pub fn new((w, h): (u32, u32), (nw, nh): (u32, u32), filter: FilterType, out: &'a mut [u8]) -> Option<Self> {
        const { assert!(C == 3 || C == 4) };
        let (kernel, support) = kernel(filter)?;
        if w == 0 || h == 0 || nw == 0 || nh == 0 || out.len() != nw as usize * nh as usize * 4 {
            return None;
        }
        let (down, across) = (taps(h, nh, kernel, support), taps(w, nw, kernel, support));
        let (line, stride) = (w as usize * C, across.row_len(w as usize, C));
        let row = |(&(_, len, _), out)| TiledRow {
            total: len * line,
            claimed: AtomicUsize::new(0),
            added: AtomicUsize::new(0),
            acc: AtomicPtr::new(std::ptr::null_mut()),
            held: Mutex::default(),
            out: Mutex::new(out),
        };
        let rows = down.spans.iter().zip(out.chunks_exact_mut(nw as usize * 4)).map(row).collect();
        Some(Self {
            line,
            height: h as usize,
            stride,
            down,
            across,
            rows,
            spare: Mutex::default(),
            finished: AtomicUsize::new(0),
            broken: AtomicBool::new(false),
        })
    }

    /// Whether every source pixel came, and none twice.
    pub fn whole(&self) -> bool {
        self.finished.load(Ordering::Acquire) == self.rows.len() && !self.broken.load(Ordering::Acquire)
    }

    /// The tile at byte `x` of source row `y`, `width` bytes wide, its rows packed. Gives the
    /// buffer back unless it is still needed.
    ///
    /// # Safety
    /// Tiles being put at the same time must not overlap.
    pub unsafe fn put(&self, (x, y): (usize, usize), (width, height): (usize, usize), tile: Vec<u8>) -> Option<Vec<u8>> {
        let fits = |at: usize, len: usize, end: usize| len > 0 && at.checked_add(len).is_some_and(|e| e <= end);
        if !fits(x, width, self.line) || !fits(y, height, self.height) || tile.len() != width * height {
            self.broken.store(true, Ordering::Release);
            return Some(tile);
        }
        let (end, spans) = (y + height, &self.down.spans);
        let first = spans.partition_point(|&(top, len, _)| top + len <= y);
        let last = spans.partition_point(|&(top, _, _)| top < end);
        // Of this tile, the rows that spans also reaching above it take, and those also below.
        let above = spans[first..last].iter().take_while(|s| s.0 < y).last().map_or(0, |s| (s.0 + s.1).min(end) - y);
        let below = spans[first..last].iter().find(|s| s.0 + s.1 > end).map_or(height, |s| s.0.max(y) - y);
        let mut spared = None;
        let hold = |from: usize, rows: Vec<u8>| Held { x, y: y + from, width, rows: Arc::new(rows) };
        let (head, foot, tile) = if above + (height - below) >= height / 2 {
            let all = hold(0, tile);
            (all.clone(), all.clone(), all.rows)
        } else {
            let (head, foot) = (tile[..above * width].to_vec(), tile[below * width..].to_vec());
            let tile = spared.insert(tile);
            (hold(0, head), hold(below, foot), Arc::new(std::mem::take(tile)))
        };
        for (r, &(top, len, at)) in spans.iter().enumerate().take(last).skip(first) {
            let (row, bottom) = (&self.rows[r], top + len);
            let bytes = (bottom.min(end) - top.max(y)) * width;
            // More than the span holds: some pixel came twice, and the row may be being finished.
            if row.claimed.fetch_add(bytes, Ordering::AcqRel) + bytes > row.total {
                self.broken.store(true, Ordering::Release);
                continue;
            }
            if top < y || bottom > end {
                // In both pieces' reach only where `head` and `foot` are the whole tile.
                let piece = if top < y { &head } else { &foot };
                row.held.lock().unwrap_or_else(|e| e.into_inner()).push(piece.clone());
            } else {
                let acc = self.accumulator(row);
                // SAFETY: `x + width` is within `line`, itself within the accumulator's `stride`
                // floats. No other tile touches these columns now, and the row isn't finished
                // before what this tile claimed is added below.
                let acc = unsafe { std::slice::from_raw_parts_mut(acc.add(x), width) };
                fold_rows(acc, &tile[(top - y) * width..], width, &self.down.weights[at..at + len]);
            }
            if row.added.fetch_add(bytes, Ordering::AcqRel) + bytes == row.total {
                self.finish(r);
            }
        }
        spared.and(Arc::into_inner(tile))
    }

    fn accumulator(&self, row: &TiledRow) -> *mut f32 {
        let at = row.acc.load(Ordering::Acquire);
        if !at.is_null() {
            return at;
        }
        let fresh = match self.spare().pop() {
            Some(mut used) => {
                used.fill(0.);
                used
            }
            None => vec![0.; self.stride].into_boxed_slice(),
        };
        let fresh = Box::into_raw(fresh).cast::<f32>();
        match row.acc.compare_exchange(std::ptr::null_mut(), fresh, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => fresh,
            Err(theirs) => {
                // SAFETY: just released above, and never shared.
                self.spare().push(unsafe { self.boxed(fresh) });
                theirs
            }
        }
    }

    fn spare(&self) -> std::sync::MutexGuard<'_, Vec<Box<[f32]>>> {
        self.spare.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// # Safety
    /// `at` came from [`Self::accumulator`] and nothing else uses it any more.
    unsafe fn boxed(&self, at: *mut f32) -> Box<[f32]> {
        // SAFETY: every accumulator is a boxed slice of `stride` floats.
        unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, self.stride)) }
    }

    /// Called once per row, with all of its source added.
    fn finish(&self, r: usize) {
        let (row, (top, len, at)) = (&self.rows[r], self.down.spans[r]);
        self.accumulator(row);
        let acc = row.acc.swap(std::ptr::null_mut(), Ordering::AcqRel);
        // SAFETY: every claim on the row was added, and a later one is refused, so no other
        // thread has it.
        let mut acc = unsafe { self.boxed(acc) };
        let mut held = std::mem::take(&mut *row.held.lock().unwrap_or_else(|e| e.into_inner()));
        held.sort_unstable_by_key(|h| h.y);
        for h in held {
            let (from, to) = (top.max(h.y), (top + len).min(h.y + h.rows.len() / h.width));
            fold_rows(&mut acc[h.x..][..h.width], &h.rows[(from - h.y) * h.width..], h.width, &self.down.weights[at + from - top..at + to - top]);
        }
        let mut out = row.out.lock().unwrap_or_else(|e| e.into_inner());
        if C == 4 {
            across_row::<C>(&acc, &self.across, &mut out);
        } else {
            let nw = self.across.spans.len();
            across_row::<C>(&acc, &self.across, &mut out[nw..]);
            // Widened in place from the front: the packed row lies at the end.
            for k in 0..nw {
                let from = nw + k * 3;
                let p = [out[from], out[from + 1], out[from + 2], 255];
                out[k * 4..][..4].copy_from_slice(&p);
            }
        }
        drop(out);
        self.spare().push(acc);
        self.finished.fetch_add(1, Ordering::AcqRel);
    }
}

impl<const C: usize> Drop for Tiles<'_, C> {
    fn drop(&mut self) {
        for i in 0..self.rows.len() {
            let at = std::mem::replace(self.rows[i].acc.get_mut(), std::ptr::null_mut());
            if !at.is_null() {
                // SAFETY: `&mut self`, so no tile is being put.
                drop(unsafe { self.boxed(at) });
            }
        }
    }
}

/// `fold` for consecutive rows `width` apart, a few at a time: the same sums in the same order,
/// with fewer trips to memory for the totals.
fn fold_rows(acc: &mut [f32], src: &[u8], width: usize, weights: &[f32]) {
    let mut lines = src.chunks_exact(width);
    let mut four = weights.chunks_exact(4);
    for w in &mut four {
        let [Some(a), Some(b), Some(c), Some(d)] = [(); 4].map(|_| lines.next()) else { return };
        for ((((acc, &a), &b), &c), &d) in acc.iter_mut().zip(a).zip(b).zip(c).zip(d) {
            *acc = *acc + a as f32 * w[0] + b as f32 * w[1] + c as f32 * w[2] + d as f32 * w[3];
        }
    }
    for (&w, line) in four.remainder().iter().zip(lines) {
        fold(acc, line, w);
    }
}

/// `image::imageops::resize` for 8-bit buffers, without its full-size float copy; other
/// filters go to the image crate.
pub fn resample<P: Pixel<Subpixel = u8> + 'static>(
    img: &ImageBuffer<P, Vec<u8>>,
    nw: u32,
    nh: u32,
    filter: FilterType,
) -> ImageBuffer<P, Vec<u8>> {
    let (w, h) = img.dimensions();
    let Some((k, support)) = kernel(filter).filter(|_| w > 0 && h > 0 && nw > 0 && nh > 0 && (w, h) != (nw, nh))
    else {
        return image::imageops::resize(img, nw, nh, filter);
    };
    let raw = match P::CHANNEL_COUNT {
        1 => run::<1>(img.as_raw(), w, h, nw, nh, k, support),
        2 => run::<2>(img.as_raw(), w, h, nw, nh, k, support),
        3 => run::<3>(img.as_raw(), w, h, nw, nh, k, support),
        4 => run::<4>(img.as_raw(), w, h, nw, nh, k, support),
        _ => return image::imageops::resize(img, nw, nh, filter),
    };
    ImageBuffer::from_raw(nw, nh, raw).expect("sized to fit")
}

/// `DynamicImage::resize_exact` through [`resample`] for 8-bit images.
pub fn resample_exact(img: &DynamicImage, nw: u32, nh: u32, filter: FilterType) -> DynamicImage {
    match img {
        DynamicImage::ImageLuma8(b) => DynamicImage::ImageLuma8(resample(b, nw, nh, filter)),
        DynamicImage::ImageLumaA8(b) => DynamicImage::ImageLumaA8(resample(b, nw, nh, filter)),
        DynamicImage::ImageRgb8(b) => DynamicImage::ImageRgb8(resample(b, nw, nh, filter)),
        DynamicImage::ImageRgba8(b) => DynamicImage::ImageRgba8(resample(b, nw, nh, filter)),
        _ => img.resize_exact(nw, nh, filter),
    }
}

/// `DynamicImage::resize`: the largest size within `nw` x `nh` that keeps the aspect ratio.
pub fn resample_within(img: &DynamicImage, nw: u32, nh: u32, filter: FilterType) -> DynamicImage {
    let (w, h) = (img.width(), img.height());
    if (nw, nh) == (w, h) {
        return img.clone();
    }
    let r = (nw as f64 / w as f64).min(nh as f64 / h as f64);
    let fit = |len: u32| ((len as f64 * r).round() as u64).clamp(1, u32::MAX as u64) as u32;
    resample_exact(img, fit(w), fit(h), filter)
}

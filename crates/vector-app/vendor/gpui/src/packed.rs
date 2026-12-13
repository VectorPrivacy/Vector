//! An animation's frames packed without loss: each row predicted from the row above or the frame
//! before, what is left stored at the fewest bits each 16 pixels need. A frame plays back in
//! microseconds, as animations step through their frames in order.

use crate::ImageFrame;
use image::Delay;
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;
use web_time::Instant;

/// The most frames in a strip, whose first stands alone: a jump unpacks few others, and a
/// decoder holds few unpacked.
pub const STRIP: usize = 8;
/// Pixels sharing one bit width.
const BLOCK: usize = 16;

const UP: u8 = 0;
const BEFORE: u8 = 1;
const MOVED: u8 = 2;

/// The largest buffer a thread keeps for the next frame: every emoji's, not a full-size GIF's.
const SPARE_MAX: usize = 1 << 18;

const ONES: u64 = 0x0101_0101_0101_0101;

/// One frame of a [`Strip`].
pub struct PackedFrame {
    pub(crate) strip: Arc<Strip>,
    pub(crate) index: usize,
    pub(crate) delay: Delay,
}

/// Up to [`STRIP`] frames of one size, packed together.
pub(crate) struct Strip {
    pub(crate) width: u32,
    pub(crate) height: u32,
    /// 3 when every pixel of every frame is opaque, else 4.
    channels: usize,
    data: Box<[u8]>,
    /// Where each frame's bytes end in `data`.
    ends: Box<[u32]>,
    /// A bit per pixel, set where any frame is not clear; `None` when all are opaque.
    seen: Option<Box<[u8]>>,
    /// The frame last unpacked: the next one is stored as its difference.
    at: Mutex<Option<(usize, Vec<u8>, Instant)>>,
    /// A still as it was decoded, until its first reader takes it: that upload unpacks nothing.
    fresh: Mutex<Option<ImageFrame>>,
}

/// Strips keeping an unpacked frame.
static WARM: Mutex<Vec<Weak<Strip>>> = Mutex::new(Vec::new());

thread_local! {
    /// The planes of the strip last finished, for the next one begun.
    static SPARE: std::cell::Cell<Vec<u8>> = const { std::cell::Cell::new(Vec::new()) };
    /// Where each frame shown is unpacked, kept from one to the next.
    static FRAME: std::cell::Cell<Vec<u8>> = const { std::cell::Cell::new(Vec::new()) };
}

pub(crate) fn frame_buffer() -> Vec<u8> {
    FRAME.take()
}

pub(crate) fn keep_frame_buffer(buffer: Vec<u8>) {
    if buffer.len() <= SPARE_MAX {
        FRAME.set(buffer);
    }
}

/// Lets go of the unpacked frame of every animation that hasn't stepped in `idle`, and with
/// no `idle` of every still's that waits for its first reader.
pub fn rest_packed(idle: Duration) {
    SPARE.take();
    FRAME.take();
    WARM.lock().unwrap_or_else(|e| e.into_inner()).retain(|strip| {
        let Some(strip) = strip.upgrade() else { return false };
        let mut at = strip.at.lock().unwrap_or_else(|e| e.into_inner());
        if at.as_ref().is_some_and(|(_, _, when)| when.elapsed() >= idle) {
            *at = None;
        }
        let mut fresh = strip.fresh.lock().unwrap_or_else(|e| e.into_inner());
        // One not shown yet would be unpacked by the frame that shows it: only pressure takes it.
        if idle.is_zero() {
            *fresh = None;
        }
        at.is_some() || fresh.is_some()
    });
}

static OFF: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("VECTOR_PACK_FRAMES").is_some_and(|v| v == "0"));

/// `frames` packed, [`STRIP`] together, where that is well worth it, else as they came.
/// `VECTOR_PACK_FRAMES=0` leaves all as they came.
pub fn pack(frames: Vec<ImageFrame>) -> Vec<ImageFrame> {
    if *OFF || frames.len() < 2 {
        return frames;
    }
    let mut out = Vec::with_capacity(frames.len());
    let mut frames = frames.into_iter().peekable();
    while frames.peek().is_some() {
        out.extend(pack_strip(frames.by_ref().take(STRIP).collect()));
    }
    out
}

/// A still packed on its own, where that is well worth it, else as it came.
pub fn pack_still(frame: ImageFrame) -> ImageFrame {
    if *OFF {
        return frame;
    }
    let mut frames = vec![frame];
    if let Some(packed) = strip_of(&frames) {
        let (strip, delay) = (Arc::new(packed), frames[0].delay());
        *strip.fresh.lock().unwrap_or_else(|e| e.into_inner()) = Some(frames.remove(0));
        WARM.lock().unwrap_or_else(|e| e.into_inner()).push(Arc::downgrade(&strip));
        return ImageFrame::Packed(PackedFrame { strip, index: 0, delay });
    }
    frames.remove(0)
}

/// `frames` as one strip, where that holds under three quarters of their bytes.
fn strip_of(frames: &[ImageFrame]) -> Option<Strip> {
    let (w, h) = frames.first()?.dimensions();
    if w == 0 || h == 0 || frames.iter().any(|f| f.dimensions() != (w, h) || !f.packs()) {
        return None;
    }
    let held: usize = frames.iter().map(ImageFrame::held_bytes).sum();
    let opaque = frames.iter().all(ImageFrame::is_opaque);
    Strip::new(frames, w, h, if opaque { 3 } else { 4 }, held / 4 * 3)
}

fn pack_strip(frames: Vec<ImageFrame>) -> Vec<ImageFrame> {
    let Some(strip) = strip_of(&frames).map(Arc::new) else { return frames };
    frames
        .iter()
        .enumerate()
        .map(|(index, f)| ImageFrame::Packed(PackedFrame { strip: strip.clone(), index, delay: f.delay() }))
        .collect()
}

impl Strip {
    /// `None` once the packed bytes pass `most`.
    fn new(frames: &[ImageFrame], w: u32, h: u32, channels: usize, most: usize) -> Option<Self> {
        let stride = (w as usize).next_multiple_of(BLOCK);
        let size = stride * h as usize * channels;
        let (mut now, mut before) = (vec![0u8; size], vec![0u8; size]);
        let mut seen = (channels == 4).then(|| vec![0u8; (w as usize * h as usize).div_ceil(8)]);
        let mut data = Vec::new();
        let mut ends = Vec::with_capacity(frames.len());
        let mut packer = Packer::new(stride);
        for (i, frame) in frames.iter().enumerate() {
            let bgra = frame.bgra()?;
            if let Some(seen) = &mut seen {
                for (p, px) in bgra.chunks_exact(4).enumerate() {
                    seen[p / 8] |= u8::from(px[3] != 0) << (p % 8);
                }
            }
            split(&bgra, w as usize, stride, channels, &mut now);
            for (now, before) in now.chunks_exact(stride * h as usize).zip(before.chunks_exact(stride * h as usize)) {
                packer.plane(now, (i > 0).then_some(before), &mut data);
            }
            ends.push(u32::try_from(data.len()).ok()?);
            if data.len() > most {
                return None;
            }
            std::mem::swap(&mut now, &mut before);
        }
        Some(Self {
            width: w,
            height: h,
            channels,
            data: data.into(),
            ends: ends.into(),
            seen: seen.map(Into::into),
            at: Mutex::new(None),
            fresh: Mutex::new(None),
        })
    }

    fn packed(&self, index: usize) -> &[u8] {
        let from = if index == 0 { 0 } else { self.ends[index - 1] as usize };
        &self.data[from..self.ends[index] as usize]
    }

    pub(crate) fn held_bytes(&self, index: usize) -> usize {
        let fresh = self.fresh.lock().unwrap_or_else(|e| e.into_inner());
        self.packed(index).len() + fresh.as_ref().map_or(0, ImageFrame::held_bytes)
    }

    pub(crate) fn is_opaque(&self) -> bool {
        self.channels == 3
    }

    /// Whether the pixel is clear in every frame.
    pub(crate) fn clear(&self, x: usize, y: usize) -> bool {
        let p = y * self.width as usize + x;
        self.seen.as_ref().is_some_and(|s| s[p / 8] >> (p % 8) & 1 == 0)
    }

    /// Frame `index` written to `out`: B, G, R when opaque, else B, G, R, A.
    pub(crate) fn unpack(self: &Arc<Self>, index: usize, out: &mut Vec<u8>) {
        self.unpack_as(index, self.channels, out)
    }

    /// Frame `index` written to `out` as B, G, R, A.
    pub(crate) fn unpack_bgra(self: &Arc<Self>, index: usize) -> Vec<u8> {
        let fresh = self.fresh.lock().unwrap_or_else(|e| e.into_inner()).take();
        match fresh {
            Some(ImageFrame::Bgra(f)) => return f.into_buffer().into_raw(),
            Some(f) => {
                if let Some(bytes) = f.bgra() {
                    return bytes.into_owned();
                }
            }
            None => {}
        }
        let mut out = Vec::new();
        self.unpack_as(index, 4, &mut out);
        out
    }

    fn unpack_as(self: &Arc<Self>, index: usize, bytes: usize, out: &mut Vec<u8>) {
        let (w, h) = (self.width as usize, self.height as usize);
        let stride = w.next_multiple_of(BLOCK);
        let mut at = self.at.lock().unwrap_or_else(|e| e.into_inner());
        let cold = at.is_none();
        let (from, mut planes) = match at.take() {
            Some((i, planes, _)) if i <= index => (i + 1, planes),
            Some((_, planes, _)) => (0, planes),
            None => {
                // The first frame writes every byte, so what a spare held doesn't matter.
                let mut planes = SPARE.take();
                planes.resize(stride * h * self.channels, 0);
                (0, planes)
            }
        };
        let mut scratch = [vec![0u8; stride], vec![0u8; stride], vec![0u8; stride]];
        for i in from..=index {
            let mut src = self.packed(i);
            for plane in planes.chunks_exact_mut(stride * h) {
                unpack_plane(&mut src, plane, stride, i > 0, &mut scratch);
            }
        }
        // Every byte is written below.
        out.resize(w * h * bytes, 0);
        join(&planes, w, stride, self.channels, bytes, out);
        if index + 1 < self.ends.len() {
            *at = Some((index, planes, Instant::now()));
            drop(at);
            if cold {
                WARM.lock().unwrap_or_else(|e| e.into_inner()).push(Arc::downgrade(self));
            }
        } else {
            // Played in order, the next frame is another strip's: its planes go there.
            if planes.len() <= SPARE_MAX {
                SPARE.set(planes);
            }
        }
    }
}

/// BGRA rows as planes of G, B-G, R-G and, with four channels, A: the colours move together, so
/// their differences are small.
fn split(bgra: &[u8], w: usize, stride: usize, channels: usize, out: &mut [u8]) {
    let plane = out.len() / channels;
    let (g, rest) = out.split_at_mut(plane);
    let (b, rest) = rest.split_at_mut(plane);
    let (r, a) = rest.split_at_mut(plane);
    for (y, row) in bgra.chunks_exact(w * 4).enumerate() {
        let at = y * stride..y * stride + w;
        let cols = g[at.clone()].iter_mut().zip(&mut b[at.clone()]).zip(&mut r[at.clone()]);
        for (px, ((g, b), r)) in row.chunks_exact(4).zip(cols) {
            *g = px[1];
            *b = px[0].wrapping_sub(px[1]);
            *r = px[2].wrapping_sub(px[1]);
        }
        if channels == 4 {
            for (px, a) in row.chunks_exact(4).zip(&mut a[at]) {
                *a = px[3];
            }
        }
    }
}

/// [`split`] undone, `bytes` a pixel; a fourth byte with no plane of its own is opaque.
fn join(planes: &[u8], w: usize, stride: usize, channels: usize, bytes: usize, out: &mut [u8]) {
    let mut each = planes.chunks_exact(planes.len() / channels);
    let (g, b, r, a) = (each.next().unwrap_or(&[]), each.next().unwrap_or(&[]), each.next().unwrap_or(&[]), each.next());
    for (y, row) in out.chunks_exact_mut(w * bytes).enumerate() {
        let at = y * stride..y * stride + w;
        let (g, b, r) = (&g[at.clone()], &b[at.clone()], &r[at.clone()]);
        match a {
            Some(a) => join_row::<4>(row, g, b, r, Some(&a[at])),
            None if bytes == 4 => join_row::<4>(row, g, b, r, None),
            None => join_row::<3>(row, g, b, r, None),
        }
    }
}

/// One row of [`join`], sixteen pixels at a time: fixed lengths compile to interleaved stores.
fn join_row<const N: usize>(row: &mut [u8], g: &[u8], b: &[u8], r: &[u8], a: Option<&[u8]>) {
    let w = g.len();
    let px = |row: &mut [u8], i: usize| {
        row[i * N] = b[i].wrapping_add(g[i]);
        row[i * N + 1] = g[i];
        row[i * N + 2] = r[i].wrapping_add(g[i]);
        if N == 4 {
            row[i * N + 3] = a.map_or(0xff, |a| a[i]);
        }
    };
    let whole = w - w % BLOCK;
    let clear = [0xff; BLOCK];
    for (n, out) in row[..whole * N].chunks_exact_mut(BLOCK * N).enumerate() {
        let at = n * BLOCK..(n + 1) * BLOCK;
        let of = |v: &[u8]| -> [u8; BLOCK] { v[at.clone()].try_into().unwrap_or([0; BLOCK]) };
        let (g, b, r, a) = (of(g), of(b), of(r), a.map_or(clear, of));
        for i in 0..BLOCK {
            out[i * N] = b[i].wrapping_add(g[i]);
            out[i * N + 1] = g[i];
            out[i * N + 2] = r[i].wrapping_add(g[i]);
            if N == 4 {
                out[i * N + 3] = a[i];
            }
        }
    }
    for i in whole..w {
        px(row, i);
    }
}

/// Small differences either way as small numbers.
fn zigzag(v: u8) -> u8 {
    (v << 1) ^ (((v as i8) >> 7) as u8)
}

struct Packer {
    zero: Vec<u8>,
    tries: [Vec<u8>; 3],
}

impl Packer {
    fn new(stride: usize) -> Self {
        Self { zero: vec![0; stride], tries: [vec![0; stride], vec![0; stride], vec![0; stride]] }
    }

    /// Each row: its predictor, a nibble of bit width per block, then each block's bit planes.
    fn plane(&mut self, now: &[u8], before: Option<&[u8]>, out: &mut Vec<u8>) {
        let stride = self.zero.len();
        for (y, row) in now.chunks_exact(stride).enumerate() {
            let up = if y == 0 { &self.zero[..] } else { &now[(y - 1) * stride..y * stride] };
            for ((o, v), u) in self.tries[0].iter_mut().zip(row).zip(up) {
                *o = zigzag(v.wrapping_sub(*u));
            }
            let mut best = UP;
            if let Some(before) = before {
                let was = &before[y * stride..(y + 1) * stride];
                let was_up = if y == 0 { &self.zero[..] } else { &before[(y - 1) * stride..y * stride] };
                for ((o, v), p) in self.tries[1].iter_mut().zip(row).zip(was) {
                    *o = zigzag(v.wrapping_sub(*p));
                }
                for (((o, v), (u, p)), pu) in self.tries[2].iter_mut().zip(row).zip(up.iter().zip(was)).zip(was_up) {
                    *o = zigzag(v.wrapping_sub(u.wrapping_add(*p).wrapping_sub(*pu)));
                }
                let cost = |t: &[u8]| t.chunks_exact(BLOCK).map(width).sum::<u32>();
                best = [BEFORE, UP, MOVED].into_iter().min_by_key(|&p| cost(&self.tries[p as usize])).unwrap_or(UP);
            }
            let row = &self.tries[best as usize];
            out.push(best);
            for pair in row.chunks(BLOCK * 2) {
                let mut widths = pair.chunks_exact(BLOCK).map(width);
                out.push((widths.next().unwrap_or(0) | widths.next().unwrap_or(0) << 4) as u8);
            }
            for block in row.chunks_exact(BLOCK) {
                let half = |at: usize| u64::from_le_bytes(std::array::from_fn(|i| block[at + i]));
                let (lo, hi) = (half(0), half(8));
                for bit in 0..width(block) {
                    for v in [lo, hi] {
                        out.push((((v >> bit) & ONES).wrapping_mul(0x0102_0408_1020_4080) >> 56) as u8);
                    }
                }
            }
        }
    }
}

fn width(block: &[u8]) -> u32 {
    8 - block.iter().fold(0, |a, b| a | b).leading_zeros()
}

/// A byte per bit of `bits`, 1 where it is set.
#[inline(always)]
fn spread(bits: u8) -> u64 {
    (((u64::from(bits) * ONES) & 0x8040_2010_0804_0201).wrapping_add(0x7f * ONES) >> 7) & ONES
}

/// A block's bit planes, lowest first, two bytes each, as its bytes with the zigzag undone.
fn unpack_block(planes: &[u8], out: &mut [u8; BLOCK]) {
    let (mut lo, mut hi) = (0u64, 0u64);
    for (bit, p) in planes.chunks_exact(2).enumerate() {
        lo |= spread(p[0]) << bit;
        hi |= spread(p[1]) << bit;
    }
    let plain = |v: u64| ((v >> 1) & (0x7f * ONES)) ^ (v & ONES).wrapping_mul(0xff);
    out[..8].copy_from_slice(&plain(lo).to_le_bytes());
    out[8..].copy_from_slice(&plain(hi).to_le_bytes());
}

/// `plane`, holding the frame before, stepped to the next (or, for one standing alone, rewritten).
fn unpack_plane(src: &mut &[u8], plane: &mut [u8], stride: usize, steps: bool, scratch: &mut [Vec<u8>; 3]) {
    let [diff, was_up, was] = scratch;
    was_up.fill(0);
    let blocks = stride / BLOCK;
    for y in 0..plane.len() / stride {
        let Some((&[how], rest)) = src.split_first_chunk::<1>() else { return };
        let Some((widths, mut bits)) = rest.split_at_checked(blocks.div_ceil(2)) else { return };
        for (i, out) in diff.chunks_exact_mut(BLOCK).enumerate() {
            let n = (widths[i / 2] >> (i % 2 * 4) & 15).min(8) as usize;
            let Some((planes, rest)) = bits.split_at_checked(n * 2) else { return };
            bits = rest;
            if let Ok(out) = out.try_into() {
                unpack_block(planes, out);
            }
        }
        *src = bits;
        let (above, row) = plane.split_at_mut(y * stride);
        let row = &mut row[..stride];
        let up = if y == 0 { None } else { Some(&above[(y - 1) * stride..]) };
        if steps {
            was.copy_from_slice(row);
        }
        match (how, up) {
            (BEFORE, _) => row.iter_mut().zip(&*diff).for_each(|(v, d)| *v = v.wrapping_add(*d)),
            (MOVED, Some(up)) => {
                for (((v, d), u), pu) in row.iter_mut().zip(&*diff).zip(up).zip(&*was_up) {
                    *v = v.wrapping_add(*d).wrapping_add(*u).wrapping_sub(*pu);
                }
            }
            (MOVED, None) => row.iter_mut().zip(&*diff).for_each(|(v, d)| *v = v.wrapping_add(*d)),
            (_, Some(up)) => row.iter_mut().zip(&*diff).zip(up).for_each(|((v, d), u)| *v = d.wrapping_add(*u)),
            (_, None) => row.copy_from_slice(diff),
        }
        if steps {
            std::mem::swap(was, was_up);
        }
    }
}

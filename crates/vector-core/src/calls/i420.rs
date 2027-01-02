//! Packed I420 pictures (Y, then U and V at half size, no row padding) and what the senders do
//! to them before encoding: scale and convert from RGB. BT.601 limited range.
//!
//! The scaler runs each output row as a vertical pass over whole source rows (straight-line
//! widening arithmetic the compiler turns into SIMD on every target) and then a horizontal pass
//! over precomputed taps. Its output is bit-exact with the per-pixel form it replaced.

/// Bytes in a packed I420 picture of even `w` x `h`.
pub const fn len(w: usize, h: usize) -> usize {
    w * h + 2 * ((w / 2) * (h / 2))
}

/// The Y, U and V planes of a packed picture.
pub fn planes(data: &[u8], w: usize, h: usize) -> (&[u8], &[u8], &[u8]) {
    let (ys, cs) = (w * h, (w / 2) * (h / 2));
    let (y, rest) = data.split_at(ys);
    let (u, v) = rest.split_at(cs);
    (y, u, &v[..cs])
}

fn planes_mut(data: &mut [u8], w: usize, h: usize) -> (&mut [u8], &mut [u8], &mut [u8]) {
    let (ys, cs) = (w * h, (w / 2) * (h / 2));
    let (y, rest) = data.split_at_mut(ys);
    let (u, v) = rest.split_at_mut(cs);
    (y, u, &mut v[..cs])
}

/// One axis of one plane: for each output sample, where it reads and how.
#[derive(Default, Clone, PartialEq)]
struct Axis {
    /// Bilinear: first source sample and the second's weight out of 256.
    lerp: Vec<(u32, u32)>,
    /// Box: the first source sample of each output's run.
    start: Vec<u32>,
}

#[derive(Default)]
struct PlaneTaps {
    src: (usize, usize),
    dst: (usize, usize),
    boxed: bool,
    box_size: (usize, usize),
    x: Axis,
    y: Axis,
}

impl PlaneTaps {
    fn new(sw: usize, sh: usize, dw: usize, dh: usize) -> Self {
        let box_size = ((sw / dw).max(1), (sh / dh).max(1));
        let boxed = box_size.0 > 1 || box_size.1 > 1;
        let axis = |s: usize, d: usize| {
            if boxed {
                Axis { lerp: Vec::new(), start: (0..d).map(|i| (i * s / d) as u32).collect() }
            } else {
                let f = ((s << 16) / d) as u32;
                let lerp = (0..d)
                    .map(|i| {
                        let p = ((i as u32 * f) + (f >> 1)).saturating_sub(1 << 15);
                        (((p >> 16) as usize).min(s - 1) as u32, (p & 0xffff) >> 8)
                    })
                    .collect();
                Axis { lerp, start: Vec::new() }
            }
        };
        Self { src: (sw, sh), dst: (dw, dh), boxed, box_size, x: axis(sw, dw), y: axis(sh, dh) }
    }
}

/// A reusable scaler: taps are worked out once per pair of sizes, and its row buffer is kept.
#[derive(Default)]
pub struct Scaler {
    luma: PlaneTaps,
    chroma: PlaneTaps,
    rows: Rows,
}

impl Scaler {
    /// `src` at `from` into `dst` at `to`, both packed I420 with even sizes. Bilinear, or a box
    /// average where it shrinks by half or more on an axis, so a 4K screen at 720p doesn't shimmer.
    pub fn scale(&mut self, src: &[u8], from: (usize, usize), dst: &mut [u8], to: (usize, usize)) {
        let ((fw, fh), (tw, th)) = (from, to);
        if (fw, fh) == (tw, th) {
            dst[..len(tw, th)].copy_from_slice(&src[..len(fw, fh)]);
            return;
        }
        if self.luma.src != (fw, fh) || self.luma.dst != (tw, th) {
            self.luma = PlaneTaps::new(fw, fh, tw, th);
            self.chroma = PlaneTaps::new(fw / 2, fh / 2, tw / 2, th / 2);
        }
        let (sy, su, sv) = planes(src, fw, fh);
        let (dy, du, dv) = planes_mut(dst, tw, th);
        plane(&self.luma, sy, dy, &mut self.rows);
        plane(&self.chroma, su, du, &mut self.rows);
        plane(&self.chroma, sv, dv, &mut self.rows);
    }
}

/// One-off [`Scaler::scale`].
pub fn scale(src: &[u8], from: (usize, usize), dst: &mut [u8], to: (usize, usize)) {
    Scaler::default().scale(src, from, dst, to);
}

/// Scratch for one output row: the vertical pass's sums, one per source column.
#[derive(Default)]
struct Rows {
    lerp: Vec<u16>,
    boxed: Vec<u32>,
}

fn plane(t: &PlaneTaps, src: &[u8], dst: &mut [u8], rows: &mut Rows) {
    let ((sw, sh), (dw, dh)) = (t.src, t.dst);
    if sw == 0 || sh == 0 || dw == 0 || dh == 0 {
        return;
    }
    let dst = &mut dst[..dw * dh];
    // Big pictures split into bands of rows across cores; each band is independent.
    #[cfg(feature = "h264")]
    if dw * dh >= PARALLEL_FROM {
        use rayon::prelude::*;
        dst.par_chunks_mut(dw).enumerate().with_min_len(16).for_each_init(Rows::default, |rows, (y, out)| row(t, src, y, out, rows));
        return;
    }
    for (y, out) in dst.chunks_exact_mut(dw).enumerate() {
        row(t, src, y, out, rows);
    }
}

/// Output pixels per plane past which the scaler runs on several cores.
#[cfg(feature = "h264")]
const PARALLEL_FROM: usize = 320 * 180;

#[inline]
fn row(t: &PlaneTaps, src: &[u8], y: usize, out: &mut [u8], rows: &mut Rows) {
    let ((sw, sh), _) = (t.src, t.dst);
    if t.boxed {
        let (bx, by) = t.box_size;
        let y0 = t.y.start[y] as usize;
        let y1 = (y0 + by).min(sh);
        let acc = &mut rows.boxed;
        acc.clear();
        acc.resize(sw, 0);
        for line in src[y0 * sw..y1 * sw].chunks_exact(sw) {
            for (a, &s) in acc.iter_mut().zip(line) {
                *a += s as u32;
            }
        }
        let n = (y1 - y0) as u32;
        for (o, &x0) in out.iter_mut().zip(&t.x.start) {
            let x0 = x0 as usize;
            let x1 = (x0 + bx).min(sw);
            let sum: u32 = acc[x0..x1].iter().sum();
            *o = (sum / (n * (x1 - x0) as u32).max(1)) as u8;
        }
    } else {
        let (y0, wy) = t.y.lerp[y];
        let y0 = y0 as usize;
        let y1 = (y0 + 1).min(sh - 1);
        let (r0, r1) = (&src[y0 * sw..(y0 + 1) * sw], &src[y1 * sw..(y1 + 1) * sw]);
        let (a, b) = ((256 - wy) as u16, wy as u16);
        let acc = &mut rows.lerp;
        acc.resize(sw, 0);
        // 255 * 256 fits a u16: eight or sixteen columns a step.
        for ((v, &p), &q) in acc.iter_mut().zip(r0).zip(r1) {
            *v = p as u16 * a + q as u16 * b;
        }
        for (o, &(x0, wx)) in out.iter_mut().zip(&t.x.lerp) {
            let x0 = x0 as usize;
            let x1 = (x0 + 1).min(sw - 1);
            *o = ((acc[x0] as u32 * (256 - wx) + acc[x1] as u32 * wx + 32768) >> 16) as u8;
        }
    }
}

#[inline(always)]
fn luma(r: i32, g: i32, b: i32) -> u8 {
    (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16) as u8
}

#[inline(always)]
fn chroma(r: i32, g: i32, b: i32) -> (u8, u8) {
    let u = ((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128;
    let v = ((112 * r - 94 * g - 18 * b + 128) >> 8) + 128;
    (u.clamp(0, 255) as u8, v.clamp(0, 255) as u8)
}

/// Packed RGB(A) rows into `out` (packed I420, [`len`] bytes): `bpp` bytes a pixel, `stride` a
/// row, red first unless `bgr`. Chroma is the average of each 2x2 block. False if `src` is short.
pub fn from_rgb(src: &[u8], w: usize, h: usize, stride: usize, bpp: usize, bgr: bool, out: &mut [u8]) -> bool {
    let (w, h) = (w & !1, h & !1);
    if w == 0 || h == 0 || bpp < 3 || src.len() < stride * (h - 1) + w * bpp || out.len() < len(w, h) {
        return false;
    }
    let (ri, bi) = if bgr { (2, 0) } else { (0, 2) };
    let (y, u, v) = planes_mut(out, w, h);
    for row in 0..h / 2 {
        let (yy, uu, vv) = (&mut y[row * 2 * w..(row * 2 + 2) * w], &mut u[row * w / 2..(row + 1) * w / 2], &mut v[row * w / 2..(row + 1) * w / 2]);
        let r0 = &src[row * 2 * stride..];
        let r1 = &src[(row * 2 + 1) * stride..];
        for x in 0..w / 2 {
            let mut acc = [0i32; 3];
            for (dy, line) in [r0, r1].iter().enumerate() {
                for dx in 0..2 {
                    let p = &line[(x * 2 + dx) * bpp..];
                    let (r, g, b) = (p[ri] as i32, p[1] as i32, p[bi] as i32);
                    yy[dy * w + x * 2 + dx] = luma(r, g, b);
                    acc[0] += r;
                    acc[1] += g;
                    acc[2] += b;
                }
            }
            let (cu, cv) = chroma(acc[0] >> 2, acc[1] >> 2, acc[2] >> 2);
            uu[x] = cu;
            vv[x] = cv;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The per-pixel scaler this module replaced, kept as the reference it must match exactly.
    fn reference_plane(src: &[u8], sw: usize, sh: usize, dst: &mut [u8], dw: usize, dh: usize) {
        let fx = ((sw << 16) / dw) as u32;
        let fy = ((sh << 16) / dh) as u32;
        let box_x = (sw / dw).max(1);
        let box_y = (sh / dh).max(1);
        for (y, row) in dst.chunks_mut(dw).enumerate() {
            let syf = ((y as u32 * fy) + (fy >> 1)).saturating_sub(1 << 15);
            let (y0, wy) = ((syf >> 16) as usize, (syf & 0xffff) >> 8);
            let y0 = y0.min(sh - 1);
            let y1 = (y0 + 1).min(sh - 1);
            for (x, out) in row.iter_mut().enumerate() {
                if box_x > 1 || box_y > 1 {
                    let (bx, by) = (x * sw / dw, y * sh / dh);
                    let mut acc = 0u32;
                    let mut n = 0u32;
                    for yy in by..(by + box_y).min(sh) {
                        for xx in bx..(bx + box_x).min(sw) {
                            acc += src[yy * sw + xx] as u32;
                            n += 1;
                        }
                    }
                    *out = (acc / n.max(1)) as u8;
                    continue;
                }
                let sxf = ((x as u32 * fx) + (fx >> 1)).saturating_sub(1 << 15);
                let (x0, wx) = ((sxf >> 16) as usize, (sxf & 0xffff) >> 8);
                let x0 = x0.min(sw - 1);
                let x1 = (x0 + 1).min(sw - 1);
                let a = src[y0 * sw + x0] as u32 * (256 - wx) + src[y0 * sw + x1] as u32 * wx;
                let b = src[y1 * sw + x0] as u32 * (256 - wx) + src[y1 * sw + x1] as u32 * wx;
                *out = ((a * (256 - wy) + b * wy + 32768) >> 16) as u8;
            }
        }
    }

    fn noise(n: usize, seed: u32) -> Vec<u8> {
        let mut s = seed | 1;
        (0..n)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 17;
                s ^= s << 5;
                s as u8
            })
            .collect()
    }

    #[test]
    fn matches_the_per_pixel_scaler_exactly() {
        let sizes = [(1920, 1080, 1280, 720), (1280, 720, 640, 360), (3840, 2160, 1280, 720), (640, 480, 1280, 960), (1366, 768, 960, 540), (100, 70, 64, 48), (64, 48, 100, 70), (8, 8, 2, 2), (1920, 1080, 1918, 1078)];
        let mut scaler = Scaler::default();
        for (i, (fw, fh, tw, th)) in sizes.into_iter().enumerate() {
            let src = noise(len(fw, fh), i as u32 + 7);
            let mut got = vec![0u8; len(tw, th)];
            scaler.scale(&src, (fw, fh), &mut got, (tw, th));
            let mut want = vec![0u8; len(tw, th)];
            let (sy, su, sv) = planes(&src, fw, fh);
            let (dy, du, dv) = planes_mut(&mut want, tw, th);
            reference_plane(sy, fw, fh, dy, tw, th);
            reference_plane(su, fw / 2, fh / 2, du, tw / 2, th / 2);
            reference_plane(sv, fw / 2, fh / 2, dv, tw / 2, th / 2);
            assert!(got == want, "{fw}x{fh} -> {tw}x{th}");
        }
    }

    #[test]
    fn a_flat_picture_stays_flat() {
        let src = vec![128u8; len(64, 48)];
        for (w, h) in [(32, 24), (16, 12), (100, 70)] {
            let mut out = vec![0u8; len(w, h)];
            scale(&src, (64, 48), &mut out, (w, h));
            assert!(out.iter().all(|&v| v == 128), "{w}x{h}");
        }
    }

    #[test]
    fn rgba_converts_to_i420() {
        let rgba: Vec<u8> = [255u8, 255, 255, 255].repeat(4).into_iter().chain([0u8, 0, 0, 255].repeat(4)).collect();
        let mut out = vec![0u8; len(4, 2)];
        assert!(from_rgb(&rgba, 4, 2, 16, 4, false, &mut out));
        assert_eq!(&out[..4], &[235; 4]);
        assert_eq!(&out[4..8], &[16; 4]);
        assert!(out[8..].iter().all(|&c| (127..=129).contains(&c)));
        assert!(!from_rgb(&rgba[..20], 4, 2, 16, 4, false, &mut out));
    }
}

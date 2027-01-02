//! Planar 4:2:0 pictures and the conversions around them: what a camera hands over into I420 for
//! the encoder, and what the decoder gives back into the BGRA a `RenderImage` paints. BT.601
//! limited range both ways, the matrix WebCodecs peers assume when the stream names none.

use rayon::prelude::*;

/// Even width and height, planes packed without padding.
#[derive(Clone)]
pub struct I420 {
    pub w: usize,
    pub h: usize,
    pub data: Vec<u8>,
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

impl I420 {
    pub fn new(w: usize, h: usize) -> Self {
        let (w, h) = (w & !1, h & !1);
        Self { w, h, data: vec![0; w * h * 3 / 2] }
    }

    pub fn planes(&self) -> (&[u8], &[u8], &[u8]) {
        let (ys, cs) = (self.w * self.h, (self.w / 2) * (self.h / 2));
        let (y, rest) = self.data.split_at(ys);
        let (u, v) = rest.split_at(cs);
        (y, u, &v[..cs])
    }

    fn planes_mut(&mut self) -> (&mut [u8], &mut [u8], &mut [u8]) {
        let (ys, cs) = (self.w * self.h, (self.w / 2) * (self.h / 2));
        let (y, rest) = self.data.split_at_mut(ys);
        let (u, v) = rest.split_at_mut(cs);
        (y, u, v)
    }

    /// Packed RGB, three bytes a pixel, `stride` bytes a row.
    pub fn from_rgb(src: &[u8], w: usize, h: usize, stride: usize, bpp: usize, bgr: bool) -> Option<Self> {
        let mut out = Self::new(w, h);
        if out.w == 0 || out.h == 0 || src.len() < stride * (h - 1) + w * bpp {
            return None;
        }
        let (ow, oh) = (out.w, out.h);
        let (ri, bi) = if bgr { (2, 0) } else { (0, 2) };
        let (y, u, v) = out.planes_mut();
        y.par_chunks_mut(ow * 2)
            .zip(u.par_chunks_mut(ow / 2))
            .zip(v.par_chunks_mut(ow / 2))
            .enumerate()
            .for_each(|(row, ((yy, uu), vv))| {
                let r0 = &src[row * 2 * stride..];
                let r1 = &src[(row * 2 + 1) * stride..];
                for x in 0..ow / 2 {
                    let mut acc = [0i32; 3];
                    for (dy, line) in [r0, r1].iter().enumerate() {
                        for dx in 0..2 {
                            let p = &line[(x * 2 + dx) * bpp..];
                            let (r, g, b) = (p[ri] as i32, p[1] as i32, p[bi] as i32);
                            yy[dy * ow + x * 2 + dx] = luma(r, g, b);
                            acc[0] += r;
                            acc[1] += g;
                            acc[2] += b;
                        }
                    }
                    let (cu, cv) = chroma(acc[0] >> 2, acc[1] >> 2, acc[2] >> 2);
                    uu[x] = cu;
                    vv[x] = cv;
                }
            });
        let _ = oh;
        Some(out)
    }

    /// YUYV 4:2:2, the webcam's own raw format.
    pub fn from_yuyv(src: &[u8], w: usize, h: usize) -> Option<Self> {
        let mut out = Self::new(w, h);
        let stride = w * 2;
        if out.w == 0 || out.h == 0 || src.len() < stride * h {
            return None;
        }
        let ow = out.w;
        let (y, u, v) = out.planes_mut();
        y.par_chunks_mut(ow * 2)
            .zip(u.par_chunks_mut(ow / 2))
            .zip(v.par_chunks_mut(ow / 2))
            .enumerate()
            .for_each(|(row, ((yy, uu), vv))| {
                let r0 = &src[row * 2 * stride..];
                let r1 = &src[(row * 2 + 1) * stride..];
                for x in 0..ow / 2 {
                    let (a, b) = (&r0[x * 4..x * 4 + 4], &r1[x * 4..x * 4 + 4]);
                    yy[x * 2] = a[0];
                    yy[x * 2 + 1] = a[2];
                    yy[ow + x * 2] = b[0];
                    yy[ow + x * 2 + 1] = b[2];
                    uu[x] = ((a[1] as u16 + b[1] as u16 + 1) >> 1) as u8;
                    vv[x] = ((a[3] as u16 + b[3] as u16 + 1) >> 1) as u8;
                }
            });
        Some(out)
    }

    /// YUV_420_888 into I420: luma rows at `y_row`, chroma at `uv_row` with `uv_pixel` bytes
    /// between samples (1 planar, 2 interleaved).
    #[allow(clippy::too_many_arguments)]
    pub fn from_planes(y: &[u8], u: &[u8], v: &[u8], y_row: usize, uv_row: usize, uv_pixel: usize, w: usize, h: usize) -> Option<Self> {
        let mut out = Self::new(w, h);
        let (ow, oh) = (out.w, out.h);
        if ow == 0 || oh == 0 || uv_pixel == 0 {
            return None;
        }
        let (cw, ch) = (ow / 2, oh / 2);
        let (ys, cs) = (ow * oh, cw * ch);
        let (yp, rest) = out.data.split_at_mut(ys);
        let (up, vp) = rest.split_at_mut(cs);
        for row in 0..oh {
            yp[row * ow..(row + 1) * ow].copy_from_slice(y.get(row * y_row..row * y_row + ow)?);
        }
        for row in 0..ch {
            let (us, vs) = (u.get(row * uv_row..)?, v.get(row * uv_row..)?);
            if uv_pixel == 1 {
                up[row * cw..(row + 1) * cw].copy_from_slice(us.get(..cw)?);
                vp[row * cw..(row + 1) * cw].copy_from_slice(vs.get(..cw)?);
            } else {
                let last = (cw - 1) * uv_pixel;
                if us.len() <= last || vs.len() <= last {
                    return None;
                }
                let out = up[row * cw..][..cw].iter_mut().zip(&mut vp[row * cw..][..cw]);
                let samples = us[..=last].iter().step_by(uv_pixel).zip(vs[..=last].iter().step_by(uv_pixel));
                for ((u, v), (&su, &sv)) in out.zip(samples) {
                    (*u, *v) = (su, sv);
                }
            }
        }
        Some(out)
    }

    /// Turned clockwise by `degrees` (0, 90, 180 or 270).
    pub fn turned(self, degrees: i32) -> Self {
        let pic = self;
        let (w, h) = (pic.w, pic.h);
        let (nw, nh) = match degrees {
            90 | 270 => (h, w),
            180 => (w, h),
            _ => return pic,
        };
        let mut out = Self::new(nw, nh);
        let turn_plane = match degrees {
            90 => quarter::<true>,
            270 => quarter::<false>,
            _ => half,
        };
        let (sy, su, sv) = pic.planes();
        let (ys, cs) = (nw * nh, (nw / 2) * (nh / 2));
        let (dy, rest) = out.data.split_at_mut(ys);
        let (du, dv) = rest.split_at_mut(cs);
        turn_plane(sy, dy, w, h);
        turn_plane(su, du, w / 2, h / 2);
        turn_plane(sv, &mut dv[..cs], w / 2, h / 2);
        out
    }

    /// NV12: the luma plane, then U and V interleaved.
    pub fn from_nv12(src: &[u8], w: usize, h: usize) -> Option<Self> {
        let mut out = Self::new(w, h);
        if out.w == 0 || out.h == 0 || src.len() < w * h + w * (h / 2) {
            return None;
        }
        let (ow, oh) = (out.w, out.h);
        let (y, u, v) = out.planes_mut();
        for row in 0..oh {
            y[row * ow..(row + 1) * ow].copy_from_slice(&src[row * w..row * w + ow]);
        }
        let uv = &src[w * h..];
        for row in 0..oh / 2 {
            let line = &uv[row * w..];
            for x in 0..ow / 2 {
                u[row * ow / 2 + x] = line[x * 2];
                v[row * ow / 2 + x] = line[x * 2 + 1];
            }
        }
        Some(out)
    }

    /// Bilinear (a box average where it shrinks by half or more), to any even size.
    pub fn scale(&self, w: usize, h: usize) -> Self {
        let mut out = Self::new(w, h);
        vector_core::calls::i420::scale(&self.data, (self.w, self.h), &mut out.data, (out.w, out.h));
        out
    }
}

/// A plane `w` by `h` turned a quarter into `dst`, in blocks that stay in cache: walking a whole
/// plane column by column misses on every pixel.
fn quarter<const CLOCKWISE: bool>(src: &[u8], dst: &mut [u8], w: usize, h: usize) {
    const BLOCK: usize = 32;
    let (src, dst) = (&src[..w * h], &mut dst[..w * h]);
    for by in (0..w).step_by(BLOCK) {
        for bx in (0..h).step_by(BLOCK) {
            for dy in by..(by + BLOCK).min(w) {
                let x = if CLOCKWISE { dy } else { w - 1 - dy };
                for (i, out) in dst[dy * h + bx..dy * h + (bx + BLOCK).min(h)].iter_mut().enumerate() {
                    let y = if CLOCKWISE { h - 1 - (bx + i) } else { bx + i };
                    *out = src[y * w + x];
                }
            }
        }
    }
}

fn half(src: &[u8], dst: &mut [u8], w: usize, h: usize) {
    for (out, &p) in dst[..w * h].iter_mut().zip(src[..w * h].iter().rev()) {
        *out = p;
    }
}

/// A decoded picture's planes, as the decoder strides them, into straight BGRA.
pub fn to_bgra(y: &[u8], u: &[u8], v: &[u8], strides: (usize, usize), w: usize, h: usize) -> Vec<u8> {
    let (ys, cs) = strides;
    let half = w.div_ceil(2);
    bgra_rows(y, ys, w, h, |row, tint| {
        for ((t, &u), &v) in tint.iter_mut().zip(&u[row * cs..][..half]).zip(&v[row * cs..][..half]) {
            *t = tinted(u, v);
        }
    })
}

/// As `to_bgra`, with the chroma interleaved as hardware decoders give it: U first (NV12).
#[cfg(not(target_arch = "wasm32"))]
pub fn nv12_to_bgra(y: &[u8], uv: &[u8], strides: (usize, usize), w: usize, h: usize) -> Vec<u8> {
    interleaved_to_bgra::<0, 1>(y, uv, strides, w, h)
}

/// As `nv12_to_bgra`, with V first (NV21), which some phones' decoders give.
#[cfg(any(target_os = "android", test))]
pub fn nv21_to_bgra(y: &[u8], vu: &[u8], strides: (usize, usize), w: usize, h: usize) -> Vec<u8> {
    interleaved_to_bgra::<1, 0>(y, vu, strides, w, h)
}

#[cfg(not(target_arch = "wasm32"))]
fn interleaved_to_bgra<const U: usize, const V: usize>(y: &[u8], c: &[u8], (ys, cs): (usize, usize), w: usize, h: usize) -> Vec<u8> {
    let half = w.div_ceil(2);
    bgra_rows(y, ys, w, h, |row, tint| {
        for (t, c) in tint.iter_mut().zip(c[row * cs..][..half * 2].chunks_exact(2)) {
            *t = tinted(c[U], c[V]);
        }
    })
}

/// What a chroma sample adds to blue, green and red (BT.601, limited range, 8 bits of fraction).
fn tinted(u: u8, v: u8) -> [i32; 3] {
    let (d, e) = (i32::from(u) - 128, i32::from(v) - 128);
    [516 * d + 128, -100 * d - 208 * e + 128, 409 * e + 128]
}

/// Rows in pairs, which share their chroma: `tint` fills a chroma row, then both take it.
fn bgra_rows(y: &[u8], ys: usize, w: usize, h: usize, tint: impl Fn(usize, &mut [[i32; 3]]) + Sync) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 4];
    if out.is_empty() {
        return out;
    }
    out.par_chunks_mut(w * 8).enumerate().with_min_len(8).for_each_init(
        || vec![[0i32; 3]; w.div_ceil(2)],
        |tints, (pair, lines)| {
            tint(pair, tints);
            for (i, line) in lines.chunks_exact_mut(w * 4).enumerate() {
                let luma = &y[(pair * 2 + i) * ys..][..w];
                for ((px, luma), t) in line.chunks_mut(8).zip(luma.chunks(2)).zip(tints.iter()) {
                    for (px, &l) in px.chunks_exact_mut(4).zip(luma) {
                        let c = (i32::from(l) - 16) * 298;
                        px.copy_from_slice(&[clip(c + t[0]), clip(c + t[1]), clip(c + t[2]), 255]);
                    }
                }
            }
        },
    );
    out
}

fn clip(v: i32) -> u8 {
    (v >> 8).clamp(0, 255) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_survives_the_round_trip() {
        let (w, h) = (8, 4);
        let rgb: Vec<u8> = (0..w * h).flat_map(|_| [200u8, 40, 90]).collect();
        let pic = I420::from_rgb(&rgb, w, h, w * 3, 3, false).unwrap();
        let (y, u, v) = pic.planes();
        let bgra = to_bgra(y, u, v, (w, w / 2), w, h);
        let (b, g, r) = (bgra[0] as i32, bgra[1] as i32, bgra[2] as i32);
        assert!((r - 200).abs() <= 3 && (g - 40).abs() <= 3 && (b - 90).abs() <= 3, "{r} {g} {b}");
    }

    #[test]
    fn planar_and_interleaved_chroma_give_the_same_picture() {
        for (w, h) in [(64, 48), (18, 6), (17, 5)] {
            let (cw, ch) = (w / 2 + w % 2, h / 2 + h % 2);
            let (ys, cs) = (w + 3, cw + 5);
            let fill = |n: usize, k: usize| (0..n).map(|i| (i * k % 251) as u8).collect::<Vec<u8>>();
            let (y, u, v) = (fill(ys * h, 7), fill(cs * ch, 13), fill(cs * ch, 29));
            let uv: Vec<u8> = u.iter().zip(&v).flat_map(|(&u, &v)| [u, v]).collect();
            let planar = to_bgra(&y, &u, &v, (ys, cs), w, h);
            assert_eq!(planar, nv12_to_bgra(&y, &uv, (ys, cs * 2), w, h), "{w}x{h}");
            let vu: Vec<u8> = uv.chunks_exact(2).flat_map(|c| [c[1], c[0]]).collect();
            assert_eq!(planar, nv21_to_bgra(&y, &vu, (ys, cs * 2), w, h), "{w}x{h}");
            for (row, x) in [(0, 0), (h - 1, w - 1), (h / 2, w / 2)] {
                let (l, u, v) = (y[row * ys + x] as i32, u[row / 2 * cs + x / 2] as i32 - 128, v[row / 2 * cs + x / 2] as i32 - 128);
                let c = (l - 16) * 298;
                let want = [c + 516 * u, c - 100 * u - 208 * v, c + 409 * v].map(|n| ((n + 128) >> 8).clamp(0, 255) as u8);
                assert_eq!(planar[(row * w + x) * 4..][..3], want, "{w}x{h} at {x},{row}");
            }
        }
    }

    #[test]
    fn scaling_keeps_a_flat_field_flat() {
        let mut pic = I420::new(64, 48);
        pic.data.iter_mut().for_each(|b| *b = 120);
        for (w, h) in [(32, 24), (16, 12), (100, 70)] {
            let s = pic.scale(w, h);
            assert!(s.data.iter().all(|&b| b == 120), "{w}x{h}");
        }
    }

    /// A 4x2 picture whose every sample names its place, padded rows as a camera pads them.
    fn camera_planes(uv_pixel: usize) -> (Vec<u8>, Vec<u8>, Vec<u8>, usize, usize) {
        let (y_row, uv_row) = (8, 8);
        let mut y = vec![0xEE; y_row * 2];
        for r in 0..2 {
            for x in 0..4 {
                y[r * y_row + x] = (r * 4 + x) as u8;
            }
        }
        let (mut u, mut v) = (vec![0xEE; uv_row], vec![0xEE; uv_row]);
        for x in 0..2 {
            u[x * uv_pixel] = 100 + x as u8;
            v[x * uv_pixel] = 200 + x as u8;
        }
        (y, u, v, y_row, uv_row)
    }

    #[test]
    fn camera_planes_gather_planar_and_interleaved_alike() {
        for uv_pixel in [1, 2] {
            let (y, u, v, y_row, uv_row) = camera_planes(uv_pixel);
            let pic = I420::from_planes(&y, &u, &v, y_row, uv_row, uv_pixel, 4, 2).unwrap();
            let (py, pu, pv) = pic.planes();
            assert_eq!(py, &[0, 1, 2, 3, 4, 5, 6, 7], "pixel stride {uv_pixel}");
            assert_eq!(pu, &[100, 101]);
            assert_eq!(pv, &[200, 201]);
        }
    }

    #[test]
    fn camera_planes_short_of_a_row_are_refused() {
        let (y, u, v, y_row, uv_row) = camera_planes(2);
        assert!(I420::from_planes(&y[..y_row + 3], &u, &v, y_row, uv_row, 2, 4, 2).is_none());
        assert!(I420::from_planes(&y, &u[..2], &v, y_row, uv_row, 2, 4, 2).is_none());
    }

    #[test]
    fn turning_goes_clockwise_and_back() {
        let (y, u, v, y_row, uv_row) = camera_planes(1);
        let pic = I420::from_planes(&y, &u, &v, y_row, uv_row, 1, 4, 2).unwrap();
        let right = pic.clone().turned(90);
        assert_eq!((right.w, right.h), (2, 4));
        // The left column, read bottom to top, becomes the top row.
        assert_eq!(&right.planes().0[..2], &[4, 0]);
        assert_eq!(right.planes().1, &[100, 101]);
        let upside = pic.clone().turned(180);
        assert_eq!(upside.planes().0, &[7, 6, 5, 4, 3, 2, 1, 0]);
        let back = right.turned(270);
        assert_eq!(back.data, pic.data);
        assert_eq!(pic.clone().turned(0).data, pic.data);
    }

    #[test]
    fn a_turn_puts_every_pixel_where_it_belongs() {
        // Wider and taller than a block, and no multiple of one.
        let (w, h) = (70usize, 46usize);
        let mut pic = I420::new(w, h);
        pic.data.iter_mut().enumerate().for_each(|(i, p)| *p = (i * 7 % 251) as u8);
        let at = |p: &I420, x: usize, y: usize| p.data[y * p.w + x];
        let src = I420 { w: pic.w, h: pic.h, data: pic.data.clone() };
        for degrees in [90, 180, 270] {
            let out = I420 { w: src.w, h: src.h, data: src.data.clone() }.turned(degrees);
            for y in 0..h {
                for x in 0..w {
                    let (dx, dy) = match degrees {
                        90 => (h - 1 - y, x),
                        180 => (w - 1 - x, h - 1 - y),
                        _ => (y, w - 1 - x),
                    };
                    assert_eq!(at(&out, dx, dy), at(&src, x, y), "{degrees} {x},{y}");
                }
            }
        }
        let back = src.turned(90).turned(270);
        assert!(back.data == pic.data, "chroma planes turn with it");
    }

}

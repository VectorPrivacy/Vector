//! Decoded YUV frames to BGRA at the size they draw: one pass that scales, rotates and converts.

use rayon::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Depth {
    /// One byte a sample.
    U8,
    /// Two bytes, little endian, the value in the low bits.
    Low(u8),
    /// Two bytes, little endian, the value in the high ten bits (P010).
    High,
}

#[derive(Clone, Copy)]
pub struct Plane<'a> {
    pub data: &'a [u8],
    pub stride: usize,
}

/// A frame as the decoder left it.
pub struct Yuv<'a> {
    pub w: usize,
    pub h: usize,
    pub y: Plane<'a>,
    /// Two planes, or one with U and V interleaved.
    pub u: Plane<'a>,
    pub v: Option<Plane<'a>>,
    pub shift: (u8, u8),
    pub depth: Depth,
    pub full_range: bool,
    pub bt709: bool,
}

#[derive(Clone, Copy)]
struct Tap {
    i0: u32,
    i1: u32,
    f: u32,
    near: u32,
}

/// Source taps for each output index along one axis, reversed when the rotation flips it.
fn taps(out: usize, src: usize, flip: bool) -> Vec<Tap> {
    let scale = src as f32 / out as f32;
    let max = src.saturating_sub(1) as f32;
    (0..out)
        .map(|o| {
            let o = if flip { out - 1 - o } else { o };
            let c = ((o as f32 + 0.5) * scale - 0.5).clamp(0., max);
            let i0 = c.floor();
            Tap {
                i0: i0 as u32,
                i1: (i0 + 1.).min(max) as u32,
                f: ((c - i0) * 256.) as u32,
                near: c.round() as u32,
            }
        })
        .collect()
}

#[inline(always)]
fn at(p: &Plane, depth: Depth, x: usize, y: usize) -> i32 {
    let row = &p.data[y * p.stride..];
    match depth {
        Depth::U8 => (row[x] as i32) << 2,
        Depth::Low(bits) => {
            // A damaged stream can set the bits above the depth.
            let v = u16::from_le_bytes([row[x * 2], row[x * 2 + 1]]) as i32 & ((1 << bits) - 1);
            if bits >= 10 { v >> (bits - 10) } else { v << (10 - bits) }
        }
        Depth::High => (u16::from_le_bytes([row[x * 2], row[x * 2 + 1]]) >> 6) as i32,
    }
}

/// `(y, crv, cgu, cgv, cbu)` at 2^12, for 10-bit samples.
fn matrix(full: bool, bt709: bool) -> [i32; 5] {
    match (full, bt709) {
        (false, false) => [4768, 6537, 1606, 3330, 8262],
        (false, true) => [4768, 7344, 872, 2183, 8651],
        (true, false) => [4096, 5743, 1409, 2925, 7258],
        (true, true) => [4096, 6450, 767, 1917, 7601],
    }
}

/// What the GPU needs to convert a `w`×`h` bi-planar 4:2:0 frame exactly as [`convert`] does
/// into `ow`×`oh`: per column then row, both luma taps, the weight and the chroma sample; the
/// matrix; the luma offset. None for a quarter turn, which only the CPU path walks.
pub fn gpu_taps(w: usize, h: usize, ow: usize, oh: usize, rot: u16, full: bool, bt709: bool) -> Option<GpuTaps> {
    if rot == 90 || rot == 270 {
        return None;
    }
    let pack = |t: Vec<Tap>| t.into_iter().map(|t| [t.i0, t.i1, t.f, t.near >> 1]).collect::<Vec<_>>().into();
    Some(GpuTaps {
        cols: pack(taps(ow, w, rot == 180)),
        rows: pack(taps(oh, h, rot == 180)),
        matrix: matrix(full, bt709),
        y_off: if full { 0 } else { 64 },
    })
}

pub struct GpuTaps {
    pub cols: std::sync::Arc<[[u32; 4]]>,
    pub rows: std::sync::Arc<[[u32; 4]]>,
    pub matrix: [i32; 5],
    pub y_off: i32,
}

/// Converts into `out` (BGRA, `ow`×`oh`), turned `rot` degrees clockwise.
pub fn convert(f: &Yuv, ow: usize, oh: usize, rot: u16, out: &mut [u8]) {
    convert_with(f, ow, oh, rot, out, true)
}

/// The fewest pixels worth handing to another thread, under a millisecond's work.
const SHARE: usize = 1 << 18;

/// Runs `f` on each `ow`-pixel row, on this thread until sharing gives every task [`SHARE`]
/// pixels: waking the pool costs more than a small picture does.
fn each_row(out: &mut [u8], ow: usize, f: impl Fn(usize, &mut [u8]) + Sync) {
    let line = ow.max(1) * 4;
    if out.len() / 4 < SHARE * 2 {
        out.chunks_exact_mut(line).enumerate().for_each(|(y, row)| f(y, row));
    } else {
        out.par_chunks_mut(line).with_min_len(SHARE.div_ceil(ow.max(1))).enumerate().for_each(|(y, row)| f(y, row));
    }
}

fn convert_with(f: &Yuv, ow: usize, oh: usize, rot: u16, out: &mut [u8], fast: bool) {
    debug_assert_eq!(out.len(), ow * oh * 4);
    let swap = rot == 90 || rot == 270;
    // Output columns walk the source's x, or its y when the frame is turned a quarter.
    let (cols, rows) = if swap {
        (taps(ow, f.h, rot == 90), taps(oh, f.w, rot == 270))
    } else {
        (taps(ow, f.w, rot == 180), taps(oh, f.h, rot == 180))
    };
    let [ky, crv, cgu, cgv, cbu] = matrix(f.full_range, f.bt709);
    let y_off = if f.full_range { 0 } else { 64 };
    let (sx, sy) = (f.shift.0 as u32, f.shift.1 as u32);
    if fast && !swap && f.depth == Depth::U8 {
        return upright_u8(f, &cols, &rows, [ky, crv, cgu, cgv, cbu], y_off, (sx, sy), ow, out);
    }
    each_row(out, ow, |oy, line| {
        let r = rows[oy];
        for (ox, px) in line.chunks_exact_mut(4).enumerate() {
            let c = cols[ox];
            let (xa, xb, xf, xn, ya, yb, yf, yn) = if swap {
                (r.i0, r.i1, r.f, r.near, c.i0, c.i1, c.f, c.near)
            } else {
                (c.i0, c.i1, c.f, c.near, r.i0, r.i1, r.f, r.near)
            };
            let (xa, xb, ya, yb) = (xa as usize, xb as usize, ya as usize, yb as usize);
            let top = at(&f.y, f.depth, xa, ya) * (256 - xf as i32) + at(&f.y, f.depth, xb, ya) * xf as i32;
            let bot = at(&f.y, f.depth, xa, yb) * (256 - xf as i32) + at(&f.y, f.depth, xb, yb) * xf as i32;
            let luma = (top * (256 - yf as i32) + bot * yf as i32) >> 16;
            let (cx, cy) = ((xn >> sx) as usize, (yn >> sy) as usize);
            let (u, v) = match &f.v {
                Some(vp) => (at(&f.u, f.depth, cx, cy), at(vp, f.depth, cx, cy)),
                None => (at(&f.u, f.depth, cx * 2, cy), at(&f.u, f.depth, cx * 2 + 1, cy)),
            };
            let (u, v) = (u - 512, v - 512);
            let yv = (luma - y_off) * ky;
            let r = (yv + crv * v) >> 14;
            let g = (yv - cgu * u - cgv * v) >> 14;
            let b = (yv + cbu * u) >> 14;
            px[0] = b.clamp(0, 255) as u8;
            px[1] = g.clamp(0, 255) as u8;
            px[2] = r.clamp(0, 255) as u8;
            px[3] = 255;
        }
    });
}

/// [`convert`] for 8-bit frames the right way up, the shape nearly every clip has: the same
/// arithmetic with each row's planes and each column's taps resolved once.
#[allow(clippy::too_many_arguments)]
fn upright_u8(f: &Yuv, cols: &[Tap], rows: &[Tap], m: [i32; 5], y_off: i32, shift: (u32, u32), ow: usize, out: &mut [u8]) {
    let [ky, crv, cgu, cgv, cbu] = m;
    let (sx, sy) = shift;
    // Per column: both luma taps, the weight, and the chroma sample's byte offsets in its row(s).
    let nv = f.v.is_none();
    let cx: Vec<(usize, usize, i32, usize)> = cols
        .iter()
        .map(|c| {
            let x = (c.near >> sx) as usize;
            (c.i0 as usize, c.i1 as usize, c.f as i32, if nv { x * 2 } else { x })
        })
        .collect();
    each_row(out, ow, |oy, line| {
        let r = rows[oy];
        let (yf, cy) = (r.f as i32, (r.near >> sy) as usize);
        let y0 = &f.y.data[r.i0 as usize * f.y.stride..];
        let y1 = &f.y.data[r.i1 as usize * f.y.stride..];
        let urow = &f.u.data[cy * f.u.stride..];
        let vrow = f.v.as_ref().map(|v| &v.data[cy * v.stride..]);
        for (px, &(xa, xb, xf, ci)) in line.chunks_exact_mut(4).zip(&cx) {
            let top = ((y0[xa] as i32) << 2) * (256 - xf) + ((y0[xb] as i32) << 2) * xf;
            let bot = ((y1[xa] as i32) << 2) * (256 - xf) + ((y1[xb] as i32) << 2) * xf;
            let luma = (top * (256 - yf) + bot * yf) >> 16;
            let (u, v) = match vrow {
                Some(vr) => (urow[ci] as i32, vr[ci] as i32),
                None => (urow[ci] as i32, urow[ci + 1] as i32),
            };
            let (u, v) = ((u << 2) - 512, (v << 2) - 512);
            let yv = (luma - y_off) * ky;
            let r = (yv + crv * v) >> 14;
            let g = (yv - cgu * u - cgv * v) >> 14;
            let b = (yv + cbu * u) >> 14;
            px[0] = b.clamp(0, 255) as u8;
            px[1] = g.clamp(0, 255) as u8;
            px[2] = r.clamp(0, 255) as u8;
            px[3] = 255;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_is_visited_once_however_it_is_shared() {
        for (w, h) in [(7, 5), (640, 480), (1920, 1080)] {
            let mut out = vec![0u8; w * h * 4];
            each_row(&mut out, w, |y, row| row.iter_mut().for_each(|b| *b += (y % 251) as u8 + 1));
            assert!(out.chunks_exact(w * 4).enumerate().all(|(y, row)| row.iter().all(|&b| b == (y % 251) as u8 + 1)));
        }
    }

    fn flat(y: u8, u: u8, v: u8) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        (vec![y; 16], vec![u; 4], vec![v; 4])
    }

    #[test]
    fn limited_white_and_black() {
        for (y, want) in [(235u8, 255u8), (16, 0)] {
            let (yp, up, vp) = flat(y, 128, 128);
            let f = Yuv {
                w: 4,
                h: 4,
                y: Plane { data: &yp, stride: 4 },
                u: Plane { data: &up, stride: 2 },
                v: Some(Plane { data: &vp, stride: 2 }),
                shift: (1, 1),
                depth: Depth::U8,
                full_range: false,
                bt709: true,
            };
            let mut out = vec![0; 2 * 2 * 4];
            convert(&f, 2, 2, 0, &mut out);
            assert!(out.chunks(4).all(|p| p[..3].iter().all(|c| c.abs_diff(want) <= 1) && p[3] == 255));
        }
    }

    #[test]
    fn quarter_turn_moves_the_bottom_left_to_the_top_left() {
        // 2×2 source, bright bottom-left; turned clockwise it lands top-left.
        let yp = vec![16, 16, 235, 16];
        let (up, vp) = (vec![128], vec![128]);
        let f = Yuv {
            w: 2,
            h: 2,
            y: Plane { data: &yp, stride: 2 },
            u: Plane { data: &up, stride: 1 },
            v: Some(Plane { data: &vp, stride: 1 }),
            shift: (1, 1),
            depth: Depth::U8,
            full_range: false,
            bt709: false,
        };
        let mut out = vec![0; 16];
        convert(&f, 2, 2, 90, &mut out);
        assert!(out[0] > 250 && out[4] < 5 && out[8] < 5 && out[12] < 5);
        convert(&f, 2, 2, 270, &mut out);
        assert!(out[12] > 250 && out[0] < 5);
    }

    #[test]
    fn samples_with_bits_above_their_depth_read_as_their_depth() {
        let frame = |y: u16| {
            let (yp, cp) = (y.to_le_bytes().repeat(16), 512u16.to_le_bytes().repeat(4));
            let f = Yuv {
                w: 4,
                h: 4,
                y: Plane { data: &yp, stride: 8 },
                u: Plane { data: &cp, stride: 4 },
                v: Some(Plane { data: &cp, stride: 4 }),
                shift: (1, 1),
                depth: Depth::Low(10),
                full_range: false,
                bt709: true,
            };
            let mut out = vec![0; 3 * 3 * 4];
            convert(&f, 3, 3, 0, &mut out);
            out
        };
        assert_eq!(frame(0xffff), frame(0x3ff));
    }
    #[test]
    fn the_upright_path_matches_the_general_one() {
        let mut seed = 0x9E37_79B9u32;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as u8
        };
        for &(w, h, ow, oh) in &[(64usize, 36usize, 40usize, 22usize), (33, 17, 70, 40), (16, 16, 16, 16), (130, 66, 7, 5)] {
            let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
            let yp: Vec<u8> = (0..w * h + 3).map(|_| rnd()).collect();
            let up: Vec<u8> = (0..cw * ch * 2 + 3).map(|_| rnd()).collect();
            let vp: Vec<u8> = (0..cw * ch + 3).map(|_| rnd()).collect();
            for nv in [false, true] {
                for (full, bt709) in [(false, false), (false, true), (true, false), (true, true)] {
                    let f = Yuv {
                        w,
                        h,
                        y: Plane { data: &yp, stride: w },
                        u: Plane { data: &up, stride: if nv { cw * 2 } else { cw } },
                        v: (!nv).then_some(Plane { data: &vp, stride: cw }),
                        shift: (1, 1),
                        depth: Depth::U8,
                        full_range: full,
                        bt709,
                    };
                    for rot in [0, 180] {
                        let (mut a, mut b) = (vec![0; ow * oh * 4], vec![0; ow * oh * 4]);
                        convert_with(&f, ow, oh, rot, &mut a, true);
                        convert_with(&f, ow, oh, rot, &mut b, false);
                        assert_eq!(a, b, "{w}x{h} -> {ow}x{oh} nv {nv} rot {rot}");
                    }
                }
            }
        }
    }
}

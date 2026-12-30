//! The fast mode's group on AVX2 or NEON: 8x8 blocks only, one fineness, fixed thresholds. It keeps what
//! [`super::group`] keeps for the same picture, to the bit.

use super::group::{
    BLOCKS, COLOUR_FACTOR, Group, SMALL, STRIDE, Scratch, Source, TILE, blue_residual,
};
use super::order::Used;
use super::quant::{B, Quant, X, Y};
use super::shape::{POSITIONS, Shape};
use crate::frame::GROUP_SIDE;

#[cfg(target_arch = "x86_64")]
mod avx2;
#[cfg(target_arch = "x86_64")]
use avx2::*;
#[cfg(target_arch = "aarch64")]
mod neon;
#[cfg(target_arch = "aarch64")]
use neon::*;

/// Fills the planes with the group's XYB, repeating the picture's edges where it runs out.
#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
fn convert(src: &Source, x0: usize, y0: usize, w: usize, h: usize, planes: &mut [Vec<f32>; 3]) {
    const BIAS: f32 = 0.003_793_073_4;
    const ZERO: f32 = 0.155_954_2;
    let mut linear = [[0.0f32; STRIDE]; 3];
    for row in 0..h {
        let y = (y0 + row).min(src.height - 1);
        let line = &src.pixels[y * src.width * 3..][..src.width * 3];
        let count = (x0 + w).min(src.width) - x0;
        let [r, g, b] = &mut linear;
        for (((p, r), g), b) in line[x0 * 3..][..count * 3]
            .as_chunks::<3>()
            .0
            .iter()
            .zip(r.iter_mut())
            .zip(g.iter_mut())
            .zip(b.iter_mut())
        {
            (*r, *g, *b) = (
                src.linear[usize::from(p[0])],
                src.linear[usize::from(p[1])],
                src.linear[usize::from(p[2])],
            );
        }
        for plane in &mut linear {
            let right = plane[count - 1];
            plane[count..w].fill(right);
        }
        let at = row * STRIDE;
        for i in (0..w).step_by(8) {
            let r = load(&linear[0][i..]);
            let g = load(&linear[1][i..]);
            let b = load(&linear[2][i..]);
            let mix = |m: [f32; 3]| {
                cbrt(add(
                    add(
                        add(mul(r, splat(m[0])), mul(g, splat(m[1]))),
                        mul(b, splat(m[2])),
                    ),
                    splat(BIAS),
                ))
            };
            let l = mix([0.30, 0.622, 0.078]);
            let m = mix([0.23, 0.692, 0.078]);
            let s = mix([0.243_422_69, 0.204_767_45, 0.551_809_86]);
            store(&mut planes[X][at + i..], mul(sub(l, m), splat(0.5)));
            store(
                &mut planes[Y][at + i..],
                sub(mul(add(l, m), splat(0.5)), splat(ZERO)),
            );
            store(&mut planes[B][at + i..], sub(s, splat(ZERO)));
        }
    }
}

/// The eight-point DCT down the lanes, by the recursion of [`super::transform`].
#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[inline]
#[allow(clippy::excessive_precision, clippy::approx_constant)]
fn dct8(x: [V; 8]) -> [V; 8] {
    const HALF_8: [f32; 4] = [0.50979558, 0.60134489, 0.89997622, 2.56291545];
    const HALF_4: [f32; 2] = [0.54119610, 1.30656296];
    let dct4 = |v: [V; 4]| {
        let even = [add(v[0], v[3]), add(v[1], v[2])];
        let odd = [
            mul(sub(v[0], v[3]), splat(HALF_4[0])),
            mul(sub(v[1], v[2]), splat(HALF_4[1])),
        ];
        let even = [add(even[0], even[1]), sub(even[0], even[1])];
        let odd = [add(odd[0], odd[1]), sub(odd[0], odd[1])];
        let first = add(mul(odd[0], splat(std::f32::consts::SQRT_2)), odd[1]);
        [even[0], first, even[1], odd[1]]
    };
    let even = dct4(std::array::from_fn(|i| add(x[i], x[7 - i])));
    let mut odd = dct4(std::array::from_fn(|i| {
        mul(sub(x[i], x[7 - i]), splat(HALF_8[i]))
    }));
    odd[0] = add(mul(odd[0], splat(std::f32::consts::SQRT_2)), odd[1]);
    odd[1] = add(odd[1], odd[2]);
    odd[2] = add(odd[2], odd[3]);
    [
        even[0], odd[0], even[1], odd[1], even[2], odd[2], even[3], odd[3],
    ]
}

/// [`super::transform::forward8`].
#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[inline]
fn forward8(pixels: &[f32], out: &mut [f32]) {
    let pixels = &pixels[..7 * STRIDE + 8];
    let rows = std::array::from_fn(|y| load(&pixels[y * STRIDE..]));
    let turned = transpose(dct8(rows));
    let scale = splat(1.0 / 64.0);
    let out: &mut [f32; 64] = out.first_chunk_mut().expect("a block");
    for (u, row) in dct8(turned).into_iter().enumerate() {
        store(&mut out[u * 8..], mul(row, scale));
    }
}

#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[inline]
fn lanes_sum(v: V) -> f32 {
    let mut lanes = [0.0f32; 8];
    store(&mut lanes, v);
    lanes.iter().sum()
}

/// The chroma prediction of the tile whose blocks start at `blocks`, as `fit_chroma` finds it.
#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
fn fit_chroma(
    coefficients: &[f32],
    blocks: impl Iterator<Item = usize>,
    weights: &[Vec<f32>; 3],
) -> (i8, i8) {
    let multiply: [[V; 8]; 2] = [X, B].map(|c| std::array::from_fn(|u| load(&weights[c][u * 8..])));
    let [mut xy, mut xx, mut by, mut bb] = [splat(0.0); 4];
    for at in blocks {
        let block: &[f32; SMALL] = coefficients[at..].first_chunk().expect("a block");
        for u in 0..8 {
            let (mx, mb) = (multiply[0][u], multiply[1][u]);
            let mut luma = load(&block[64 + u * 8..]);
            let mut x = load(&block[u * 8..]);
            let mut b = sub(load(&block[128 + u * 8..]), luma);
            // The first row holds the DC, which is not predicted.
            if u == 0 {
                luma = without_first(luma);
                x = without_first(x);
                b = without_first(b);
            }
            let (lx, lb) = (mul(luma, mx), mul(luma, mb));
            xy = add(xy, mul(mul(x, mx), lx));
            xx = add(xx, mul(lx, lx));
            by = add(by, mul(mul(b, mb), lb));
            bb = add(bb, mul(lb, lb));
        }
    }
    let fit = |products, squares| {
        let ratio = lanes_sum(products) / (lanes_sum(squares) + 1.0);
        (ratio * COLOUR_FACTOR).round().clamp(-127.0, 127.0) as i8
    };
    (fit(xy, xx), fit(by, bb))
}

/// Keeps the nonzero coefficients of one channel of one block.
#[inline(always)]
fn keep(q: &[i32; 64], mut left: u64, group: &mut Group, channel: usize) {
    group.counts.push(left.count_ones() as u16);
    let used: &mut [u32; 64] = group.used.positions[channel]
        .first_chunk_mut()
        .expect("the 8x8 positions come first");
    while left != 0 {
        let i = left.trailing_zeros() as usize & 63;
        left &= left - 1;
        group
            .values
            .push((i as u32) << 16 | u32::from(q[i] as i16 as u16));
        used[i] += 1;
    }
}

#[inline(always)]
fn round(v: f32) -> i32 {
    (v + 0.5f32.copysign(v)) as i32
}

#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx2"))]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
pub(super) fn group(
    src: &Source,
    quant: &Quant,
    level: f32,
    x0: usize,
    y0: usize,
    scratch: &mut Scratch,
) -> Group {
    let (w, h) = (
        (src.width - x0).min(GROUP_SIDE),
        (src.height - y0).min(GROUP_SIDE),
    );
    let (bw, bh) = (w.div_ceil(8), h.div_ceil(8));
    // No sharpening: the frame header asks the decoder not to blur.
    convert(src, x0, y0, bw * 8, bh * 8, &mut scratch.sharp);

    let scale = (level * quant.per_block + 0.5).clamp(1.0, 255.0) as u8;
    let tiles = bw.div_ceil(TILE) * bh.div_ceil(TILE);
    let mut group = Group {
        bw,
        bh,
        dc: std::array::from_fn(|_| vec![0; bw * bh]),
        shapes: vec![Shape::Square8 as u8; bw * bh],
        scales: vec![scale; bw * bh],
        x_from_y: vec![0; tiles],
        b_from_y: vec![0; tiles],
        counts: Vec::with_capacity(bw * bh * 3),
        values: Vec::with_capacity(bw * bh * 24),
        used: Used::default(),
    };
    const { assert!(POSITIONS >= 64) };
    group.used.shapes[0] = bw * bh;

    let table = quant.table(Shape::Square8);
    let multiply: [[V; 8]; 3] =
        std::array::from_fn(|c| std::array::from_fn(|u| load(&table.multiply[c][u * 8..])));
    let steps: [V; 8] = std::array::from_fn(|u| load(&table.luma_step[u * 8..]));
    let (luma_thresholds, chroma_thresholds) =
        (halves(quant.profile.luma), halves(quant.profile.chroma));
    let qf = f32::from(scale);
    let (qf_lanes, fine) = (splat(qf), splat(1.0 / qf));
    let mut q = [0i32; 64];

    for top in (0..bh).step_by(TILE) {
        let rows = TILE.min(bh - top);
        for ty in 0..rows {
            for bx in 0..bw {
                let at = (ty * BLOCKS + bx) * SMALL;
                let out = &mut scratch.coefficients[at..at + SMALL];
                for (plane, out) in scratch.sharp.iter().zip(out.as_chunks_mut::<64>().0) {
                    forward8(&plane[(top + ty) * 8 * STRIDE + bx * 8..], out);
                }
            }
        }
        for tx in 0..bw.div_ceil(TILE) {
            let tile = top / TILE * bw.div_ceil(TILE) + tx;
            let blocks = (0..rows).flat_map(|ty| {
                (tx * TILE..((tx + 1) * TILE).min(bw)).map(move |bx| (ty * BLOCKS + bx) * SMALL)
            });
            let (x, b) = fit_chroma(&scratch.coefficients, blocks, &table.multiply);
            (group.x_from_y[tile], group.b_from_y[tile]) = (x as u8, b as u8);
        }
        for ty in 0..rows {
            for bx in 0..bw {
                let at = (top + ty) * bw + bx;
                let tile = top / TILE * bw.div_ceil(TILE) + bx / TILE;
                let ratio_x = f32::from(group.x_from_y[tile] as i8) / COLOUR_FACTOR;
                let ratio_b = 1.0 + f32::from(group.b_from_y[tile] as i8) / COLOUR_FACTOR;
                let from = (ty * BLOCKS + bx) * SMALL;
                let block: &[f32; SMALL] =
                    scratch.coefficients[from..].first_chunk().expect("a block");
                let plane = |c: usize| -> [V; 8] {
                    std::array::from_fn(|u| load(&block[c * 64 + u * 8..]))
                };

                // A block's mean is its first coefficient.
                let luma = round(block[64] * quant.dc[Y]);
                group.dc[Y][at] = luma;
                group.dc[X][at] = round(block[0] * quant.dc[X]);
                let blue = block[128] * quant.dc[B];
                group.dc[B][at] = round(blue_residual(blue, luma, block[64] * quant.dc[Y]));

                let y = plane(1);
                // The lowest frequency travels as DC.
                let kept = quantise(&y, &multiply[Y], qf_lanes, &luma_thresholds, &mut q) & !1;
                q[0] = 0;
                keep(&q, kept, &mut group, 0);
                // The luma the decoder will rebuild, which the chroma is predicted from.
                let rebuilt: [V; 8] = std::array::from_fn(|u| {
                    let whole = q[u * 8..].first_chunk().expect("eight lanes");
                    rebuild(whole, steps[u], fine)
                });
                for (channel, c, ratio) in [(1, X, ratio_x), (2, B, ratio_b)] {
                    let coded = plane(if c == X { 0 } else { 2 });
                    let ratio = splat(ratio);
                    let rest: [V; 8] =
                        std::array::from_fn(|u| sub(coded[u], mul(rebuilt[u], ratio)));
                    let kept =
                        quantise(&rest, &multiply[c], qf_lanes, &chroma_thresholds, &mut q) & !1;
                    q[0] = 0;
                    keep(&q, kept, &mut group, channel);
                }
            }
        }
    }
    group
}

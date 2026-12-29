//! The fast mode's group on AVX2: 8x8 blocks only, one fineness, fixed thresholds. It keeps what
//! [`super::group`] keeps for the same picture, to the bit.

use std::arch::x86_64::*;

use super::group::{BLOCKS, BORDER, COLOUR_FACTOR, Group, SMALL, STRIDE, Scratch, Source, TILE};
use super::order::Used;
use super::quant::{B, Quant, X, Y};
use super::shape::{POSITIONS, Shape};
use crate::frame::GROUP_SIDE;

#[target_feature(enable = "avx2")]
#[inline]
#[allow(unsafe_code)]
fn load(from: &[f32]) -> __m256 {
    let from: &[f32; 8] = from.first_chunk().expect("eight lanes");
    // SAFETY: the array is 32 readable bytes, and the load takes any alignment.
    unsafe { _mm256_loadu_ps(from.as_ptr()) }
}

#[target_feature(enable = "avx2")]
#[inline]
#[allow(unsafe_code)]
fn store(to: &mut [f32], value: __m256) {
    let to: &mut [f32; 8] = to.first_chunk_mut().expect("eight lanes");
    // SAFETY: the array is 32 writable bytes, and the store takes any alignment.
    unsafe { _mm256_storeu_ps(to.as_mut_ptr(), value) }
}

#[target_feature(enable = "avx2")]
#[inline]
#[allow(unsafe_code)]
fn store_ints(to: &mut [i32; 8], value: __m256i) {
    // SAFETY: the array is 32 writable bytes, and the store takes any alignment.
    unsafe { _mm256_storeu_si256(to.as_mut_ptr().cast(), value) }
}

#[target_feature(enable = "avx2")]
#[inline]
fn splat(v: f32) -> __m256 {
    _mm256_set1_ps(v)
}

#[target_feature(enable = "avx2")]
#[inline]
fn add(a: __m256, b: __m256) -> __m256 {
    _mm256_add_ps(a, b)
}

#[target_feature(enable = "avx2")]
#[inline]
fn sub(a: __m256, b: __m256) -> __m256 {
    _mm256_sub_ps(a, b)
}

#[target_feature(enable = "avx2")]
#[inline]
fn mul(a: __m256, b: __m256) -> __m256 {
    _mm256_mul_ps(a, b)
}

/// Cube roots as [`super::color`] takes them.
#[target_feature(enable = "avx2")]
#[inline]
fn cbrt(x: __m256) -> __m256 {
    // The bits divided by three, by the high half of a multiplication.
    let bits = _mm256_castps_si256(x);
    let magic = _mm256_set1_epi32(0xAAAA_AAABu32 as i32);
    let even = _mm256_srli_epi64(_mm256_mul_epu32(bits, magic), 33);
    let odd = _mm256_srli_epi64(_mm256_mul_epu32(_mm256_srli_epi64(bits, 32), magic), 33);
    let third = _mm256_or_si256(even, _mm256_slli_epi64(odd, 32));
    let mut r = _mm256_castsi256_ps(_mm256_sub_epi32(_mm256_set1_epi32(0x54A2_1D2A), third));
    let scale = splat(1.0 / 3.0);
    for _ in 0..3 {
        r = mul(mul(r, sub(splat(4.0), mul(mul(mul(x, r), r), r))), scale);
    }
    mul(mul(x, r), r)
}

/// Fills the planes with the group's XYB, repeating the picture's edges where it runs out.
#[target_feature(enable = "avx2")]
fn convert(src: &Source, x0: usize, y0: usize, w: usize, h: usize, planes: &mut [Vec<f32>; 3]) {
    const BIAS: f32 = 0.003_793_073_4;
    const ZERO: f32 = 0.155_954_2;
    let across = w + 2 * BORDER;
    let mut linear = [[0.0f32; STRIDE]; 3];
    for row in 0..h + 2 * BORDER {
        let y = (y0 + row).saturating_sub(BORDER).min(src.height - 1);
        let line = &src.pixels[y * src.width * 3..][..src.width * 3];
        let first = x0.saturating_sub(BORDER);
        let lead = BORDER - (x0 - first);
        let count = (x0 + w + BORDER).min(src.width) - first;
        let [r, g, b] = &mut linear;
        for (((p, r), g), b) in line[first * 3..][..count * 3]
            .as_chunks::<3>()
            .0
            .iter()
            .zip(&mut r[lead..])
            .zip(&mut g[lead..])
            .zip(&mut b[lead..])
        {
            (*r, *g, *b) = (
                src.linear[usize::from(p[0])],
                src.linear[usize::from(p[1])],
                src.linear[usize::from(p[2])],
            );
        }
        for plane in &mut linear {
            let (left, right) = (plane[lead], plane[lead + count - 1]);
            plane[..lead].fill(left);
            plane[lead + count..across.next_multiple_of(8)].fill(right);
        }
        let at = row * STRIDE;
        for i in (0..across).step_by(8) {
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

/// The 5x5 filter of [`super::group`].
#[target_feature(enable = "avx2")]
fn sharpen(raw: &[f32], w: usize, h: usize, out: &mut [f32]) {
    const K: [f32; 5] = [
        -0.094_958_16,
        -0.041_031_725,
        0.013_710_005,
        0.006_510_206,
        -0.001_478_906_3,
    ];
    let norm = 1.0 / (1.0 + 4.0 * (K[0] + K[1] + K[2] + K[4] + 2.0 * K[3]));
    let k = K.map(|k| splat(k));
    let norm = splat(norm);
    for y in 0..h {
        let rows: [&[f32]; 5] = std::array::from_fn(|i| &raw[(y + i) * STRIDE..][..w + 12]);
        let out = &mut out[y * STRIDE..][..w];
        let mut x = 0;
        while x < w {
            let five: [&[f32; 12]; 5] =
                std::array::from_fn(|i| rows[i][x..].first_chunk().expect("a window"));
            let at = |row: usize, dx: usize| load(&five[row][dx..]);
            let sum4 = |a, b, c, d| add(add(add(a, b), c), d);
            let beside = sum4(at(1, 2), at(3, 2), at(2, 1), at(2, 3));
            let diagonal = sum4(at(1, 1), at(1, 3), at(3, 1), at(3, 3));
            let two = sum4(at(0, 2), at(4, 2), at(2, 0), at(2, 4));
            let knight = add(sum4(at(0, 1), at(0, 3), at(1, 0), at(1, 4)), at(3, 0));
            let knight = add(add(add(knight, at(3, 4)), at(4, 1)), at(4, 3));
            let corner = sum4(at(0, 0), at(0, 4), at(4, 0), at(4, 4));
            let sum = add(at(2, 2), mul(beside, k[0]));
            let sum = add(sum, mul(diagonal, k[1]));
            let sum = add(sum, mul(two, k[2]));
            let sum = add(sum, mul(knight, k[3]));
            let sum = add(sum, mul(corner, k[4]));
            store(&mut out[x..], mul(sum, norm));
            x += 8;
        }
    }
}

/// The eight-point DCT down the lanes, by the recursion of [`super::transform`].
#[target_feature(enable = "avx2")]
#[inline]
#[allow(clippy::excessive_precision, clippy::approx_constant)]
fn dct8(x: [__m256; 8]) -> [__m256; 8] {
    const HALF_8: [f32; 4] = [0.50979558, 0.60134489, 0.89997622, 2.56291545];
    const HALF_4: [f32; 2] = [0.54119610, 1.30656296];
    let dct4 = |v: [__m256; 4]| {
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

#[target_feature(enable = "avx2")]
#[inline]
fn transpose(r: [__m256; 8]) -> [__m256; 8] {
    let low: [__m256; 4] = std::array::from_fn(|i| _mm256_unpacklo_ps(r[2 * i], r[2 * i + 1]));
    let high: [__m256; 4] = std::array::from_fn(|i| _mm256_unpackhi_ps(r[2 * i], r[2 * i + 1]));
    // Columns 0 and 4, 1 and 5, 2 and 6, 3 and 7, of four rows each.
    let quads: [[__m256; 4]; 2] = std::array::from_fn(|half| {
        let [a, b] = [2 * half, 2 * half + 1];
        [
            _mm256_shuffle_ps(low[a], low[b], 0x44),
            _mm256_shuffle_ps(low[a], low[b], 0xEE),
            _mm256_shuffle_ps(high[a], high[b], 0x44),
            _mm256_shuffle_ps(high[a], high[b], 0xEE),
        ]
    });
    std::array::from_fn(|i| {
        let (top, bottom) = (quads[0][i % 4], quads[1][i % 4]);
        if i < 4 {
            _mm256_permute2f128_ps(top, bottom, 0x20)
        } else {
            _mm256_permute2f128_ps(top, bottom, 0x31)
        }
    })
}

/// [`super::transform::forward8`].
#[target_feature(enable = "avx2")]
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

#[target_feature(enable = "avx2")]
#[inline]
fn lanes_sum(v: __m256) -> f32 {
    let mut lanes = [0.0f32; 8];
    store(&mut lanes, v);
    lanes.iter().sum()
}

/// The chroma prediction of the tile whose blocks start at `blocks`, as `fit_chroma` finds it.
#[target_feature(enable = "avx2")]
fn fit_chroma(
    coefficients: &[f32],
    blocks: impl Iterator<Item = usize>,
    weights: &[Vec<f32>; 3],
) -> (i8, i8) {
    let multiply: [[__m256; 8]; 2] =
        [X, B].map(|c| std::array::from_fn(|u| load(&weights[c][u * 8..])));
    let zero = _mm256_setzero_ps();
    let [mut xy, mut xx, mut by, mut bb] = [zero; 4];
    // All lanes but the first, for the row that holds the DC.
    let rest = _mm256_castsi256_ps(_mm256_setr_epi32(0, -1, -1, -1, -1, -1, -1, -1));
    for at in blocks {
        let block: &[f32; SMALL] = coefficients[at..].first_chunk().expect("a block");
        for u in 0..8 {
            let (mx, mb) = (multiply[0][u], multiply[1][u]);
            let mut luma = load(&block[64 + u * 8..]);
            let mut x = load(&block[u * 8..]);
            let mut b = sub(load(&block[128 + u * 8..]), luma);
            if u == 0 {
                luma = _mm256_and_ps(luma, rest);
                x = _mm256_and_ps(x, rest);
                b = _mm256_and_ps(b, rest);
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

/// Rounds one channel of a block as [`super::quantise::quantise`] does, and says which are left.
/// `multiply` already holds the block's scale apart, to multiply in the same order.
#[target_feature(enable = "avx2")]
#[inline]
fn quantise(
    coefficients: &[__m256; 8],
    multiply: &[__m256; 8],
    scale: __m256,
    thresholds: &[__m256; 2],
    out: &mut [i32; 64],
) -> u64 {
    let sign = splat(-0.0);
    let mut kept = 0u64;
    let (rows, _) = out.as_chunks_mut::<8>();
    for (i, ((&v, &m), out)) in coefficients.iter().zip(multiply).zip(rows).enumerate() {
        let v = mul(mul(v, m), scale);
        let magnitude = _mm256_andnot_ps(sign, v);
        let keep = _mm256_cmp_ps(magnitude, thresholds[i / 4], _CMP_GE_OQ);
        let near = _mm256_floor_ps(add(magnitude, splat(0.5)));
        let near = _mm256_and_ps(_mm256_min_ps(near, splat(32767.0)), keep);
        let whole = _mm256_cvtps_epi32(_mm256_or_ps(near, _mm256_and_ps(sign, v)));
        store_ints(out, whole);
        let zero = _mm256_cmpeq_epi32(whole, _mm256_setzero_si256());
        let zeros = _mm256_movemask_ps(_mm256_castsi256_ps(zero)) as u64;
        kept |= (!zeros & 0xFF) << (8 * i);
    }
    // The lowest frequency travels as DC.
    out[0] = 0;
    kept & !1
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

#[target_feature(enable = "avx2")]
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
    convert(src, x0, y0, bw * 8, bh * 8, &mut scratch.raw);
    for c in 0..3 {
        sharpen(&scratch.raw[c], bw * 8, bh * 8, &mut scratch.sharp[c]);
    }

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
    let multiply: [[__m256; 8]; 3] =
        std::array::from_fn(|c| std::array::from_fn(|u| load(&table.multiply[c][u * 8..])));
    let steps: [__m256; 8] = std::array::from_fn(|u| load(&table.luma_step[u * 8..]));
    // Eight lanes hold both halves of a row; the upper four rows have thresholds of their own.
    let halves = |t: [f32; 4]| {
        [0, 2].map(|at| {
            let (low, high) = (_mm_set1_ps(t[at]), _mm_set1_ps(t[at + 1]));
            _mm256_set_m128(high, low)
        })
    };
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
                let plane = |c: usize| -> [__m256; 8] {
                    std::array::from_fn(|u| load(&block[c * 64 + u * 8..]))
                };

                // A block's mean is its first coefficient.
                let luma = round(block[64] * quant.dc[Y]);
                group.dc[Y][at] = luma;
                group.dc[X][at] = round(block[0] * quant.dc[X]);
                group.dc[B][at] = round(block[128] * quant.dc[B] - luma as f32 * 0.5);

                let y = plane(1);
                let kept = quantise(&y, &multiply[Y], qf_lanes, &luma_thresholds, &mut q);
                keep(&q, kept, &mut group, 0);
                // The luma the decoder will rebuild, which the chroma is predicted from.
                let rebuilt: [__m256; 8] = std::array::from_fn(|u| {
                    let whole: &[i32; 8] = q[u * 8..].first_chunk().expect("eight lanes");
                    // SAFETY: the array is 32 readable bytes.
                    #[allow(unsafe_code)]
                    let whole = unsafe { _mm256_loadu_si256(whole.as_ptr().cast()) };
                    let f = _mm256_cvtepi32_ps(whole);
                    let pulled = sub(f, _mm256_div_ps(splat(0.145), f));
                    let large = _mm256_cmpgt_epi32(_mm256_abs_epi32(whole), _mm256_set1_epi32(1));
                    let v = _mm256_blendv_ps(
                        mul(f, splat(0.929_95)),
                        pulled,
                        _mm256_castsi256_ps(large),
                    );
                    mul(mul(v, steps[u]), fine)
                });
                for (channel, c, ratio) in [(1, X, ratio_x), (2, B, ratio_b)] {
                    let coded = plane(if c == X { 0 } else { 2 });
                    let ratio = splat(ratio);
                    let rest: [__m256; 8] =
                        std::array::from_fn(|u| sub(coded[u], mul(rebuilt[u], ratio)));
                    let kept = quantise(&rest, &multiply[c], qf_lanes, &chroma_thresholds, &mut q);
                    keep(&q, kept, &mut group, channel);
                }
            }
        }
    }
    group
}

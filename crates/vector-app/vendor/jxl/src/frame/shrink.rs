// Vector's own: a photo rendered at a half or a quarter of its size, from the lower
// frequencies of each block. Not part of upstream jxl-rs.

use jxl_simd::SimdDescriptor;
use jxl_transforms::transform::transform_to_pixels_impl;
use jxl_transforms::transform_map::{HfTransformType, covered_blocks_x, covered_blocks_y};
use jxl_transforms::*;

use super::DecoderState;
use crate::BLOCK_DIM;
use crate::headers::frame_header::{Encoding, FrameHeader, FrameType, RestorationFilter};

/// A quarter. Averages alone, an eighth, visibly shift the colour of small saturated detail.
const MOST: u32 = 2;

/// How many times over `header`'s frame is halved, of the times asked for: none for a frame that
/// anything but plain blocks draws into, or that another frame reads.
pub fn applied(state: &DecoderState, header: &FrameHeader) -> u32 {
    let plain = header.encoding == Encoding::VarDCT
        && header.frame_type == FrameType::RegularFrame
        && header.is_last
        && !header.can_be_referenced
        && !header.needs_blending()
        && header.lf_level == 0
        && !header.has_lf_frame()
        && header.num_extra_channels == 0
        && header.upsampling == 1
        && !header.has_patches()
        && !header.has_splines()
        && !header.has_noise();
    if plain { state.shrink.min(MOST) } else { 0 }
}

/// Halvings left across and down for a channel that is stored at a lower detail already.
#[inline(always)]
pub fn left(shrunk: u32, hshift: usize, vshift: usize) -> (u32, u32) {
    (shrunk - hshift as u32, shrunk - vshift as u32)
}

pub fn size((width, height): (usize, usize), by: u32) -> (usize, usize) {
    (width.div_ceil(1 << by), height.div_ceil(1 << by))
}

/// The frame's own smoothing with its strength at the smaller size's finest detail.
pub fn gaborish(rf: &RestorationFilter, by: u32) -> ([f32; 3], [f32; 3]) {
    let mut near = [rf.gab_x_weight1, rf.gab_y_weight1, rf.gab_b_weight1];
    let mut far = [rf.gab_x_weight2, rf.gab_y_weight2, rf.gab_b_weight2];
    let edge = (std::f32::consts::PI / (1 << by) as f32).cos();
    for (near, far) in near.iter_mut().zip(&mut far) {
        let total = 1.0 + 4.0 * *near + 4.0 * *far;
        let response = |x: f32, y: f32| (1.0 + 2.0 * *near * (x + y) + 4.0 * *far * x * y) / total;
        let (side, corner) = (response(edge, 1.0), response(edge, edge));
        let one = (1.0 - corner) / 8.0;
        let two = ((1.0 + corner) / 2.0 - side) / 8.0;
        let middle = side + 4.0 * two;
        (*near, *far) = (one / middle, two / middle);
    }
    (near, far)
}

/// The coefficients from the front that the smaller blocks are made of, for the channel that
/// needs the most.
#[inline(always)]
pub fn coefficients(
    transform: HfTransformType,
    shrunk: u32,
    hshift: [usize; 3],
    vshift: [usize; 3],
) -> usize {
    let (long, short) = sides(transform);
    let stored = hshift.into_iter().chain(vshift).max().unwrap_or(0) as u32;
    if is_dct(transform) {
        (short >> shrunk.saturating_sub(stored)) * long
    } else {
        short * long
    }
}

fn sides(transform: HfTransformType) -> (usize, usize) {
    let (x, y) = (
        covered_blocks_x(transform) as usize,
        covered_blocks_y(transform) as usize,
    );
    (x.max(y) * BLOCK_DIM, x.min(y) * BLOCK_DIM)
}

/// One transform over the whole block, its frequencies in order.
fn is_dct(transform: HfTransformType) -> bool {
    use HfTransformType::*;
    !matches!(
        transform,
        IDENTITY | DCT2X2 | DCT4X4 | DCT4X8 | DCT8X4 | AFV0 | AFV1 | AFV2 | AFV3
    )
}

/// `transform_to_pixels_impl` for the smaller block, its pixels packed at the front of `block`.
#[inline(always)]
pub fn transform_to_pixels<D: SimdDescriptor>(
    d: D,
    transform: HfTransformType,
    by: u32,
    lf: &mut [f32],
    block: &mut [f32],
) {
    if !is_dct(transform) {
        transform_to_pixels_impl(d, transform, lf, block);
        average(block, by);
        return;
    }
    low_frequencies(d, transform, lf, block);
    let (long, short) = sides(transform);
    let (from, long, short) = (long, long >> by, short >> by);
    for y in 1..short {
        block.copy_within(y * from..y * from + long, y * long);
    }
    let wide = covered_blocks_x(transform) >= covered_blocks_y(transform);
    let (h, w) = if wide { (short, long) } else { (long, short) };
    let block = &mut block[..w * h];
    match (h, w) {
        (2, 2) => idct2d_2_2(d, block),
        (4, 4) => idct2d_4_4(d, block),
        (4, 8) => idct2d_4_8(d, block),
        (8, 4) => idct2d_8_4(d, block),
        (8, 8) => idct2d_8_8(d, block),
        (8, 16) => idct2d_8_16(d, block),
        (16, 8) => idct2d_16_8(d, block),
        (16, 16) => idct2d_16_16(d, block),
        (16, 32) => idct2d_16_32(d, block),
        (32, 16) => idct2d_32_16(d, block),
        (32, 32) => idct2d_32_32(d, block),
        (32, 64) => idct2d_32_64(d, block),
        (64, 32) => idct2d_64_32(d, block),
        (64, 64) => idct2d_64_64(d, block),
        (64, 128) => idct2d_64_128(d, block),
        (128, 64) => idct2d_128_64(d, block),
        (128, 128) => idct2d_128_128(d, block),
        (4, 2) | (2, 4) => by_table::<4, 2>(block, wide),
        (8, 2) | (2, 8) => by_table::<8, 2>(block, wide),
        (16, 4) | (4, 16) => by_table::<16, 4>(block, wide),
        _ => unreachable!(),
    }
}

/// Halves a packed block across or down, in place.
#[inline(always)]
pub fn halve(block: &mut [f32], (w, h): (usize, usize), across: bool) {
    if across {
        for i in 0..w * h / 2 {
            block[i] = (block[2 * i] + block[2 * i + 1]) * 0.5;
        }
    } else {
        for y in 0..h / 2 {
            for x in 0..w {
                block[y * w + x] = (block[2 * y * w + x] + block[(2 * y + 1) * w + x]) * 0.5;
            }
        }
    }
}

/// The block averages as the lowest frequencies, where `transform_to_pixels_impl` puts them.
#[inline(always)]
fn low_frequencies<D: SimdDescriptor>(
    d: D,
    transform: HfTransformType,
    lf: &mut [f32],
    block: &mut [f32],
) {
    use HfTransformType::*;
    match transform {
        DCT => block[0] = lf[0],
        DCT16X16 => reinterpreting_dct2d_2_2(d, &mut lf[..4], block),
        DCT32X32 => reinterpreting_dct2d_4_4(d, &mut lf[..16], block),
        DCT16X8 => reinterpreting_dct2d_2_1(d, &mut lf[..2], block),
        DCT8X16 => reinterpreting_dct2d_1_2(d, &mut lf[..2], block),
        DCT32X8 => reinterpreting_dct2d_4_1(d, &mut lf[..4], block),
        DCT8X32 => reinterpreting_dct2d_1_4(d, &mut lf[..4], block),
        DCT32X16 => reinterpreting_dct2d_4_2(d, &mut lf[..8], block),
        DCT16X32 => reinterpreting_dct2d_2_4(d, &mut lf[..8], block),
        DCT64X64 => reinterpreting_dct2d_8_8(d, &mut lf[..64], block),
        DCT64X32 => reinterpreting_dct2d_8_4(d, &mut lf[..32], block),
        DCT32X64 => reinterpreting_dct2d_4_8(d, &mut lf[..32], block),
        DCT128X128 => reinterpreting_dct2d_16_16(d, &mut lf[..256], block),
        DCT128X64 => reinterpreting_dct2d_16_8(d, &mut lf[..128], block),
        DCT64X128 => reinterpreting_dct2d_8_16(d, &mut lf[..128], block),
        DCT256X256 => reinterpreting_dct2d_32_32(d, &mut lf[..1024], block),
        DCT256X128 => reinterpreting_dct2d_32_16(d, &mut lf[..512], block),
        DCT128X256 => reinterpreting_dct2d_16_32(d, &mut lf[..512], block),
        _ => unreachable!(),
    }
}

/// An 8x8 block averaged down, in place.
#[inline(always)]
fn average(block: &mut [f32], by: u32) {
    let (step, side) = (1usize << by, BLOCK_DIM >> by);
    let share = 1.0 / (step * step) as f32;
    for y in 0..side {
        for x in 0..side {
            let mut sum = 0.0;
            for row in 0..step {
                let at = (y * step + row) * BLOCK_DIM + x * step;
                sum += block[at..at + step].iter().sum::<f32>();
            }
            block[y * side + x] = sum * share;
        }
    }
}

/// `wave[at][k]`: the k-th frequency at the point `at` of `N`, as the transforms scale it.
const fn waves<const N: usize>() -> [[f32; N]; N] {
    // cos(pi * i / 32) for i in 0..=16.
    const QUARTER: [f64; 17] = [
        1.0,
        0.9951847266721969,
        0.9807852804032304,
        0.9569403357322088,
        0.9238795325112867,
        0.881921264348355,
        0.8314696123025452,
        0.773010453362737,
        0.7071067811865476,
        0.6343932841636455,
        0.5555702330196022,
        0.47139673682599764,
        0.3826834323650898,
        0.29028467725446233,
        0.19509032201612825,
        0.0980171403295606,
        0.0,
    ];
    let mut out = [[1.0; N]; N];
    let mut at = 0;
    while at < N {
        let mut k = 1;
        while k < N {
            let turn = (2 * at + 1) * k * (16 / N) % 64;
            let half = if turn > 32 { 64 - turn } else { turn };
            let cos = if half > 16 {
                -QUARTER[32 - half]
            } else {
                QUARTER[half]
            };
            out[at][k] = (cos * std::f64::consts::SQRT_2) as f32;
            k += 1;
        }
        at += 1;
    }
    out
}

/// The sizes the transform crate has no code for: `S` rows of `L` coefficients.
#[inline(always)]
fn by_table<const L: usize, const S: usize>(block: &mut [f32], wide: bool) {
    let long = const { &waves::<L>() };
    let short = const { &waves::<S>() };
    let mut half = [[0.0f32; L]; S];
    for (y, out) in half.iter_mut().enumerate() {
        for (k, row) in block.chunks_exact(L).enumerate() {
            for (o, c) in out.iter_mut().zip(row) {
                *o += short[y][k] * c;
            }
        }
    }
    for (y, row) in half.iter().enumerate() {
        for x in 0..L {
            let v = row.iter().zip(&long[x]).map(|(a, b)| a * b).sum();
            block[if wide { y * L + x } else { x * S + y }] = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wave(at: usize, k: usize, n: usize) -> f64 {
        let turn = (2 * at + 1) as f64 * k as f64 * std::f64::consts::PI / (2 * n) as f64;
        if k == 0 {
            1.0
        } else {
            turn.cos() * std::f64::consts::SQRT_2
        }
    }

    #[test]
    fn a_smaller_block_holds_the_lower_frequencies() {
        use HfTransformType::*;
        let d = jxl_simd::ScalarDescriptor::new().unwrap();
        for t in [
            DCT, DCT16X16, DCT32X32, DCT16X8, DCT8X16, DCT32X8, DCT8X32, DCT32X16, DCT16X32,
            DCT64X64, DCT64X32, DCT32X64, DCT128X128, DCT128X64, DCT64X128, DCT256X256, DCT256X128,
            DCT128X256,
        ] {
            let (long, short) = sides(t);
            let (cx, cy) = (covered_blocks_x(t) as usize, covered_blocks_y(t) as usize);
            for by in 1..=2u32 {
                let mut lf: Vec<f32> = (0..1024)
                    .map(|i| {
                        if i < cx * cy {
                            (i * 7 % 11) as f32
                        } else {
                            0.0
                        }
                    })
                    .collect();
                let mut spectrum = vec![0.0f32; (long * short).max(32 * 256)];
                for i in 0..long * short {
                    spectrum[i] = if i % 37 == 5 {
                        (i % 13) as f32 - 6.0
                    } else {
                        0.0
                    };
                }
                let mut block = spectrum.clone();
                low_frequencies(d, t, &mut lf.clone(), &mut spectrum);
                transform_to_pixels(d, t, by, &mut lf, &mut block);
                let (w, h) = (cx * 8 >> by, cy * 8 >> by);
                let mut worst = 0.0f64;
                for (y, x) in [
                    (0, 0),
                    (h - 1, 0),
                    (0, w - 1),
                    (h / 2, w / 2 - 1),
                    (h - 1, w - 1),
                ] {
                    let mut want = 0.0;
                    for a in 0..short >> by {
                        for b in 0..long >> by {
                            // Squares and tall blocks are stored on their side.
                            let (ky, kx) = if cx > cy { (a, b) } else { (b, a) };
                            want += spectrum[a * long + b] as f64 * wave(y, ky, h) * wave(x, kx, w);
                        }
                    }
                    worst = worst.max((want - block[y * w + x] as f64).abs());
                }
                assert!(worst < 0.02, "{t:?} by {by}: {worst}");
            }
        }
    }
}

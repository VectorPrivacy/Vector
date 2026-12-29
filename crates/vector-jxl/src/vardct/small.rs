//! The transforms that stay inside one 8x8 block, for edges and lettering, and the inverses by
//! which the encoder sees what rounding costs in pixels.

use super::shape::Shape;
use crate::simd::{F8, transpose};

/// The shapes compared for one block, the whole-block DCT first.
pub(crate) const SMALL_SHAPES: [Shape; 4] = [
    Shape::Square8,
    Shape::Two,
    Shape::FourByEight,
    Shape::EightByFour,
];

/// `sqrt(2) * cos(i * pi / 16)`.
const COSINES: [f32; 9] = [
    std::f32::consts::SQRT_2,
    1.387_039_9,
    1.306_563,
    1.175_875_6,
    1.0,
    0.785_695,
    0.541_196_1,
    0.275_899_4,
    0.0,
];

/// Frequency `u` of `2n = 16 / step` points, at point `i`.
const fn wave(u: usize, i: usize, step: usize) -> f32 {
    if u == 0 {
        return 1.0;
    }
    let turn = (u * (2 * i + 1) * step) % 32;
    let turn = if turn > 16 { 32 - turn } else { turn };
    if turn > 8 {
        -COSINES[16 - turn]
    } else {
        COSINES[turn]
    }
}

/// Every eight-point frequency at each point, and each frequency at every point.
const AT_POINT: [[f32; 8]; 8] = {
    let mut t = [[0.0; 8]; 8];
    let mut i = 0;
    while i < 64 {
        t[i / 8][i % 8] = wave(i % 8, i / 8, 1);
        i += 1;
    }
    t
};
const OF_FREQUENCY: [[f32; 8]; 8] = {
    let mut t = [[0.0; 8]; 8];
    let mut i = 0;
    while i < 64 {
        t[i / 8][i % 8] = wave(i / 8, i % 8, 1);
        i += 1;
    }
    t
};
/// The four-point frequencies, `[frequency][point]`.
const FOUR: [[f32; 4]; 4] = {
    let mut t = [[0.0; 4]; 4];
    let mut i = 0;
    while i < 16 {
        t[i / 4][i % 4] = wave(i / 4, i % 4, 2);
        i += 1;
    }
    t
};

/// The sum of `table[i] * weights[i]`.
#[inline(always)]
fn mix8(table: &[[f32; 8]; 8], weights: &[f32; 8]) -> F8 {
    let mut sum = F8::ZERO;
    for (row, &w) in table.iter().zip(weights) {
        sum = sum + F8(*row) * w;
    }
    sum
}

/// The mean of each frequency's eight products, `n` points' worth.
#[inline(always)]
fn forward_row(row: F8) -> F8 {
    mix8(&AT_POINT, &row.0) * 0.125
}

/// The two 8x4 halves of a block, top and bottom, each half's frequencies on alternate rows.
#[inline(always)]
fn halves_forward(rows: &[F8; 8], out: &mut [[f32; 8]]) {
    for half in 0..2 {
        let mut across = [F8::ZERO; 4];
        for j in 0..4 {
            across[j] = forward_row(rows[half * 4 + j]);
        }
        for (v, wave) in FOUR.iter().enumerate() {
            let mut sum = F8::ZERO;
            for (row, &w) in across.iter().zip(wave) {
                sum = sum + *row * (w * 0.25);
            }
            out[half + v * 2] = sum.0;
        }
    }
    let (a, b) = (out[0][0], out[1][0]);
    (out[0][0], out[1][0]) = ((a + b) * 0.5, (a - b) * 0.5);
}

/// The pixels [`halves_forward`] came from.
#[inline(always)]
fn halves_inverse(coefficients: &[[f32; 8]], out: &mut [F8; 8]) {
    let (mean, difference) = (coefficients[0][0], coefficients[1][0]);
    for half in 0..2 {
        let mut rows = [F8::ZERO; 4];
        for v in 0..4 {
            rows[v] = F8(coefficients[half + v * 2]);
        }
        rows[0].0[0] = if half == 0 {
            mean + difference
        } else {
            mean - difference
        };
        for j in 0..4 {
            let mut across = F8::ZERO;
            for (row, wave) in rows.iter().zip(&FOUR) {
                across = across + *row * wave[j];
            }
            out[half * 4 + j] = mix8(&OF_FREQUENCY, &across.0);
        }
    }
}

/// Three rounds of 2x2 means and differences, over the whole block, its 4x4 corner, its 2x2.
#[inline(always)]
fn pyramid_forward(rows: &[F8; 8], out: &mut [[f32; 8]]) {
    for (out, row) in out.iter_mut().zip(rows) {
        *out = row.0;
    }
    for half in [4, 2, 1] {
        let mut from = [[0.0f32; 8]; 8];
        for (from, out) in from.iter_mut().zip(out.iter()).take(half * 2) {
            *from = *out;
        }
        for y in 0..half {
            for x in 0..half {
                let (a, b) = (from[y * 2][x * 2], from[y * 2][x * 2 + 1]);
                let (c, d) = (from[y * 2 + 1][x * 2], from[y * 2 + 1][x * 2 + 1]);
                out[y][x] = (a + b + c + d) * 0.25;
                out[y][half + x] = (a + b - c - d) * 0.25;
                out[y + half][x] = (a - b + c - d) * 0.25;
                out[y + half][half + x] = (a - b - c + d) * 0.25;
            }
        }
    }
}

#[inline(always)]
fn pyramid_inverse(coefficients: &[[f32; 8]], out: &mut [F8; 8]) {
    let mut block = [[0.0f32; 8]; 8];
    block.copy_from_slice(&coefficients[..8]);
    for half in [1, 2, 4] {
        let from = block;
        for y in 0..half {
            for x in 0..half {
                let (s, t) = (from[y][x], from[y][half + x]);
                let (u, v) = (from[y + half][x], from[y + half][half + x]);
                block[y * 2][x * 2] = s + t + u + v;
                block[y * 2][x * 2 + 1] = s + t - u - v;
                block[y * 2 + 1][x * 2] = s - t + u - v;
                block[y * 2 + 1][x * 2 + 1] = s - t - u + v;
            }
        }
    }
    *out = block.map(F8);
}

/// The coefficients of the 8x8 pixels in `rows`, as the format lays out `shape`. The whole-block
/// DCT is not one of these.
#[inline(always)]
pub(crate) fn forward(shape: Shape, rows: &[F8; 8], out: &mut [f32]) {
    let (out, _) = out.as_chunks_mut::<8>();
    match shape {
        Shape::Two => pyramid_forward(rows, out),
        Shape::FourByEight => halves_forward(rows, out),
        // The same pieces stood on end.
        _ => halves_forward(&transpose(rows), out),
    }
}

/// The pixels of one block's coefficients, possibly transposed: only their sizes are of use.
#[inline(always)]
pub(crate) fn inverse(shape: Shape, coefficients: &[f32; 64]) -> [F8; 8] {
    let (rows, _) = coefficients.as_chunks::<8>();
    let mut out = [F8::ZERO; 8];
    match shape {
        Shape::Square8 => {
            let down: [F8; 8] = std::array::from_fn(|u| mix8(&OF_FREQUENCY, &rows[u]));
            let turned = transpose(&down);
            out = std::array::from_fn(|i| mix8(&OF_FREQUENCY, &turned[i].0));
        }
        Shape::Two => pyramid_inverse(rows, &mut out),
        _ => halves_inverse(rows, &mut out),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vardct::transform;

    #[test]
    fn inverses_undo_every_transform() {
        let pixels: [f32; 64] = std::array::from_fn(|i| ((i * 29 + i * i / 5) % 17) as f32 / 17.0);
        let rows: [F8; 8] = std::array::from_fn(|y| F8::load(&pixels[y * 8..]));
        let mean = pixels.iter().sum::<f32>() / 64.0;
        let mut energy_in: f32 = pixels.iter().map(|p| p * p).sum();
        energy_in /= 64.0;
        for shape in SMALL_SHAPES {
            let mut coefficients = [0.0; 64];
            if shape == Shape::Square8 {
                transform::forward8(&pixels, 8, &mut coefficients);
            } else {
                forward(shape, &rows, &mut coefficients);
            }
            assert!((coefficients[0] - mean).abs() < 1e-5, "{shape:?} DC");
            let back = inverse(shape, &coefficients);
            let mut got: Vec<f32> = back.iter().flat_map(|r| r.0).collect();
            let energy_out: f32 = got.iter().map(|p| p * p).sum::<f32>() / 64.0;
            assert!((energy_in - energy_out).abs() < 1e-4, "{shape:?}");
            // Some come back transposed, so compare what is there rather than where.
            let mut want = pixels.to_vec();
            got.sort_by(f32::total_cmp);
            want.sort_by(f32::total_cmp);
            for (a, b) in want.iter().zip(&got) {
                assert!((a - b).abs() < 1e-4, "{shape:?}: {a} {b}");
            }
        }
    }
}

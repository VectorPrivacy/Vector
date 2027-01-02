//! Which shape covers each part of a picture: whichever costs fewer bits for the error it leaves.

use super::profile::{Profile, Small};
use super::quant::{B, Quant, X, Y};
use super::shape::Shape;
use super::small::{SMALL_SHAPES, inverse};
use crate::simd::F8;

/// Weights of the estimate, with the profile's: per unit of root magnitude inside a block, and per
/// bit of nonzero count.
const MAGNITUDE: f32 = 10.833;
const COUNT: f32 = 9.309;
/// Magnitudes below this are taken to be dropped.
const ZERO: f32 = 0.6;

/// How much more a shape's estimate counts, so that only a clear win spreads error over more
/// pixels.
pub(crate) fn caution(shape: Shape, profile: &Profile) -> f32 {
    match shape {
        Shape::Square8 | Shape::Two | Shape::FourByEight | Shape::EightByFour => 1.0,
        Shape::Tall | Shape::Wide => 1.13,
        Shape::Square16 => profile.square16,
        Shape::Square32 => 1.15,
    }
}

/// The bits and error a block of `shape` would cost at the scale `qf`. `coefficients` hold X, Y
/// and B one after another; `ratios` are the chroma prediction's.
#[inline(always)]
pub(crate) fn cost(
    coefficients: &[f32],
    quant: &Quant,
    shape: Shape,
    qf: f32,
    ratios: (f32, f32),
) -> f32 {
    let (rows, columns) = shape.layout();
    let size = rows * columns;
    let table = quant.table(shape);
    let (cx, cy) = shape.blocks();
    let blocks = cx * cy;
    // The lowest frequencies travel as DC whatever the shape.
    let mut kept = [F8::splat(1.0); 4];
    for (row, kept) in kept.iter_mut().enumerate() {
        if row < rows / 8 {
            kept.0[..columns / 8].fill(0.0);
        }
    }
    // One, two or four rows of lanes make a row of coefficients.
    let lines = columns / 8;
    let across = lines.trailing_zeros();
    let (luma, _) = coefficients[size..2 * size].as_chunks::<8>();
    let mut total = 0.0;
    for (c, ratio) in [(X, ratios.0), (Y, 0.0), (B, ratios.1)] {
        let (plane, _) = coefficients[c * size..][..size].as_chunks::<8>();
        let (multiply, _) = table.multiply[c][..size].as_chunks::<8>();
        let mut magnitude = F8::ZERO;
        let mut error = F8::ZERO;
        let mut count = F8::ZERO;
        for (i, ((v, y), m)) in plane.iter().zip(luma).zip(multiply).enumerate() {
            let mut v = (F8(*v) - F8(*y) * ratio) * F8(*m) * qf;
            if i & (lines - 1) == 0 && i >> across < rows / 8 {
                v = v * kept[(i >> across) & 3];
            }
            let v = v.abs();
            let near = (v + F8::splat(0.5)).floor() * v.at_least(F8::splat(ZERO));
            magnitude = magnitude + near.sqrt();
            count = count + near.at_least(F8::splat(0.5));
            let off = v - near;
            error = error + off * off;
        }
        let nonzeros = count.sum() as u32;
        let bits = 32 - nonzeros.leading_zeros() + 1;
        let mut part = quant.profile.magnitude * magnitude.sum()
            + COUNT * (32 - (bits + 16).leading_zeros() + bits) as f32
            + quant.profile.error * error.sum();
        // Colour ringing shows more across a big block.
        if c == X && blocks > 1 {
            part *= 1.0 + (blocks as f32 / 8.0).min(3.0);
        }
        total += part;
    }
    total * caution(shape, quant.profile)
}

/// The bits and the worst pixel errors of one 8x8 block under the transform `of`, by which the
/// transforms inside a block are compared.
#[inline(always)]
pub(crate) fn pixel_cost(
    coefficients: &[f32],
    quant: &Quant,
    (of, weighed): (usize, &Small),
    qf: f32,
    ratios: (f32, f32),
) -> f32 {
    let table = quant.table(SMALL_SHAPES[of]);
    let (luma, _) = coefficients[64..128].as_chunks::<8>();
    let mut bits = 0.0;
    let mut loss = F8::ZERO;
    let mut error = [0.0f32; 64];
    for (c, ratio, weight) in [(X, ratios.0, 8.2), (Y, 0.0, 1.0), (B, ratios.1, 1.03)] {
        let (plane, _) = coefficients[c * 64..][..64].as_chunks::<8>();
        let (multiply, _) = table.multiply[c].as_chunks::<8>();
        let (out, _) = error.as_chunks_mut::<8>();
        let mut magnitude = F8::ZERO;
        let mut count = F8::ZERO;
        for (i, (((v, y), m), out)) in plane.iter().zip(luma).zip(multiply).zip(out).enumerate() {
            let mut v = (F8(*v) - F8(*y) * ratio) * F8(*m) * qf;
            if i == 0 {
                v.0[0] = 0.0;
            }
            let a = v.abs();
            let near = (a + F8::splat(0.5)).floor() * a.at_least(F8::splat(ZERO));
            magnitude = magnitude + near.sqrt();
            count = count + near.at_least(F8::splat(0.5));
            let off = v - near.zip(v, f32::copysign);
            *out = off.zip(F8(*m), |e, m| e / m).0;
        }
        let nonzeros = count.sum() as u32;
        let length = 32 - nonzeros.leading_zeros() + 1;
        bits += MAGNITUDE * magnitude.sum()
            + COUNT * (32 - (length + 16).leading_zeros() + length) as f32;
        for row in inverse(SMALL_SHAPES[of], &error) {
            let e = row * (weight / qf);
            let square = e * e;
            let fourth = square * square;
            loss = loss + fourth * fourth;
        }
    }
    let norm = (loss.sum() / 64.0).sqrt().sqrt().sqrt();
    weighed.bits[of] * bits + weighed.loss * norm
}

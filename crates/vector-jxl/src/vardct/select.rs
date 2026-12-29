//! Which shape covers each part of a picture: whichever costs fewer bits for the error it leaves.

use super::quant::{B, Quant, X, Y};
use super::shape::Shape;
use crate::simd::F8;

/// Weights of the estimate: per unit of root magnitude, per bit of nonzero count, and per unit of
/// rounding error.
const MAGNITUDE: f32 = 10.833;
const COUNT: f32 = 9.309;
const ERROR: f32 = 4.0;
/// Magnitudes below this are taken to be dropped.
const ZERO: f32 = 0.6;

/// How much more a shape's estimate counts, so that only a clear win spreads error over more
/// pixels.
pub(crate) fn caution(shape: Shape) -> f32 {
    match shape {
        Shape::Square8 => 1.0,
        Shape::Tall | Shape::Wide => 1.13,
        Shape::Square16 => 0.98,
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
    let lines = columns / 8;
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
            if i % lines == 0 && i / lines < rows / 8 {
                v = v * kept[i / lines];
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
        let mut part = MAGNITUDE * magnitude.sum()
            + COUNT * (32 - (bits + 16).leading_zeros() + bits) as f32
            + ERROR * error.sum();
        // Colour ringing shows more across a big block.
        if c == X && blocks > 1 {
            part *= 1.0 + (blocks as f32 / 8.0).min(3.0);
        }
        total += part;
    }
    total * caution(shape)
}

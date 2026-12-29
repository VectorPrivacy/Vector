//! Which shape covers each part of a picture: whichever costs fewer bits for the error it leaves.

use super::quant::{B, Quant, X, Y};
use super::shape::Shape;
use crate::simd::F8;

/// Weights of the estimate: per unit of root magnitude, per bit of nonzero count, and per unit of
/// rounding error.
const MAGNITUDE: f32 = 10.833;
const COUNT: f32 = 9.309;
const ERROR: f32 = 4.0;

/// How much more a shape's estimate counts, so that only a clear win spreads error over more
/// pixels.
pub(crate) fn caution(shape: Shape) -> f32 {
    match shape {
        Shape::Square8 => 1.0,
        Shape::Tall | Shape::Wide => 1.05,
        Shape::Square16 => 1.1,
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
    let luma = &coefficients[size..2 * size];
    let (cx, cy) = shape.blocks();
    let blocks = cx * cy;
    let mut total = 0.0;
    for (c, ratio) in [(X, ratios.0), (Y, 0.0), (B, ratios.1)] {
        let plane = &coefficients[c * size..][..size];
        let multiply = &table.multiply[c];
        let mut magnitude = F8([0.0; 8]);
        let mut error = F8([0.0; 8]);
        let mut count = F8([0.0; 8]);
        for at in (0..size).step_by(8) {
            let mut v = (F8::load(&plane[at..]) - F8::load(&luma[at..]) * ratio)
                * F8::load(&multiply[at..])
                * qf;
            // The lowest frequencies travel as DC whatever the shape.
            if at % columns == 0 && at / columns < rows / 8 {
                v.0[..columns / 8].fill(0.0);
            }
            let rounded = F8(std::array::from_fn(|i| {
                let v = v.0[i].abs();
                if v >= 0.6 { (v + 0.5) as i32 as f32 } else { 0.0 }
            }));
            magnitude = magnitude + F8(std::array::from_fn(|i| rounded.0[i].sqrt()));
            count = count + F8(std::array::from_fn(|i| f32::from(u8::from(rounded.0[i] != 0.0))));
            error = error
                + F8(std::array::from_fn(|i| {
                    let d = v.0[i].abs() - rounded.0[i];
                    d * d
                }));
        }
        let sum = |v: F8| v.0.iter().sum::<f32>();
        let nonzeros = sum(count) as u32;
        let bits = 32 - nonzeros.leading_zeros() + 1;
        let mut part = MAGNITUDE * sum(magnitude)
            + COUNT * (32 - (bits + 16).leading_zeros() + bits) as f32
            + ERROR * sum(error);
        // Colour ringing shows more across a big block.
        if c == X && blocks > 1 {
            part *= 1.0 + (blocks as f32 / 8.0).min(3.0);
        }
        total += part;
    }
    total * caution(shape)
}

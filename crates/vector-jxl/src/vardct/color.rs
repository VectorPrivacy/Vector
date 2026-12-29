//! sRGB to the format's XYB (annex L): linear light, an opsin mix, cube roots, then opponents.

use crate::simd::F8;

const BIAS: f32 = 0.003_793_073_4;

/// `linear[byte]` for every 8-bit sRGB value.
pub(crate) fn linear_table() -> [f32; 256] {
    std::array::from_fn(|i| {
        let v = i as f64 / 255.0;
        (if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }) as f32
    })
}

/// Cube roots of positive numbers, by Newton's method on the inverse root: no division.
#[inline(always)]
fn cbrt(x: F8) -> F8 {
    // A third of the exponent, negated, is within a few percent of x^(-1/3).
    let guess = x.map(|x| f32::from_bits(0x54A2_1D2Au32.wrapping_sub(x.to_bits() / 3)));
    let third = 1.0 / 3.0;
    let mut r = guess;
    for _ in 0..3 {
        r = r * (F8::splat(4.0) - x * r * r * r) * third;
    }
    x * r * r
}

/// One cone's response.
#[inline(always)]
fn mix(r: F8, g: F8, b: F8, m: [f32; 3]) -> F8 {
    cbrt(r * m[0] + g * m[1] + b * m[2] + F8::splat(BIAS))
}

/// Converts eight pixels of linear light.
#[inline(always)]
pub(crate) fn xyb(r: F8, g: F8, b: F8) -> (F8, F8, F8) {
    let l = mix(r, g, b, [0.30, 0.622, 0.078]);
    let m = mix(r, g, b, [0.23, 0.692, 0.078]);
    let s = mix(r, g, b, [0.243_422_69, 0.204_767_45, 0.551_809_86]);
    const ZERO: f32 = 0.155_954_2; // cbrt(BIAS)
    (
        (l - m) * 0.5,
        (l + m) * 0.5 - F8::splat(ZERO),
        s - F8::splat(ZERO),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_roots_are_close_over_the_range_used() {
        for i in 1..=4000 {
            let x = i as f32 / 3900.0;
            let got = cbrt(F8([x; 8])).0[0];
            assert!(
                (got - x.cbrt()).abs() < 2e-6 * x.cbrt().max(1.0),
                "{x}: {got}"
            );
        }
    }
}

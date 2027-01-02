//! The kernels in a browser, over 128-bit SIMD. Only the baseline set: relaxed SIMD isn't
//! everywhere yet.

use std::arch::wasm32::*;

/// Eight half floats as two registers of floats. Shifted into a float's place, a half is off by
/// a power of two only, subnormals included; infinities never reach a weight.
#[inline]
pub fn halves(h: v128) -> [v128; 2] {
    let one = |h: v128| {
        let magnitude = u32x4_shl(v128_and(h, u32x4_splat(0x7fff)), 13);
        let value = f32x4_mul(magnitude, f32x4_splat(f32::from_bits(0x7780_0000)));
        v128_or(value, u32x4_shl(v128_and(h, u32x4_splat(0x8000)), 16))
    };
    [one(u32x4_extend_low_u16x8(h)), one(u32x4_extend_high_u16x8(h))]
}

/// # Safety
/// `from` must hold eight values.
#[inline]
pub unsafe fn load_halves(from: *const u16) -> [v128; 2] {
    halves(unsafe { v128_load(from.cast()) })
}

#[inline]
fn total(v: v128) -> f32 {
    let two = f32x4_add(v, i32x4_shuffle::<2, 3, 0, 1>(v, v));
    f32x4_extract_lane::<0>(f32x4_add(two, i32x4_shuffle::<1, 0, 3, 2>(two, two)))
}

/// `a · b` with `b` in half floats, over the first whole sixteens: returns the sum and how far
/// it got.
pub fn dot_half(a: &[f32], b: &[u16]) -> (f32, usize) {
    let n = a.len().min(b.len()) / 16 * 16;
    let mut acc = [f32x4_splat(0.0); 4];
    for i in (0..n).step_by(16) {
        for h in 0..2 {
            // SAFETY: both slices hold eight more values here.
            let w = unsafe { load_halves(b.as_ptr().add(i + h * 8)) };
            for q in 0..2 {
                let x = unsafe { v128_load(a.as_ptr().add(i + h * 8 + q * 4).cast()) };
                acc[h * 2 + q] = f32x4_add(acc[h * 2 + q], f32x4_mul(x, w[q]));
            }
        }
    }
    (total(f32x4_add(f32x4_add(acc[0], acc[1]), f32x4_add(acc[2], acc[3]))), n)
}

/// `out += s * v` over the first whole eights: returns how far it got.
pub fn axpy_half(out: &mut [f32], s: f32, v: &[u16]) -> usize {
    let n = out.len().min(v.len()) / 8 * 8;
    let s = f32x4_splat(s);
    for i in (0..n).step_by(8) {
        // SAFETY: both slices hold eight more values here.
        unsafe {
            let w = load_halves(v.as_ptr().add(i));
            for (q, w) in w.into_iter().enumerate() {
                let o = out.as_mut_ptr().add(i + q * 4).cast::<v128>();
                v128_store(o, f32x4_add(v128_load(o), f32x4_mul(s, w)));
            }
        }
    }
    n
}

/// [`crate::q4::quantise`] four at a time: the same bytes, the same scale.
pub fn quantise(block: &[f32; 32], out: &mut [i8; 32]) -> (f32, i32) {
    // SAFETY: eight registers of four floats are the block.
    let x: [v128; 8] = std::array::from_fn(|i| unsafe { v128_load(block.as_ptr().add(i * 4).cast()) });
    // `pmax` keeps its first operand over a NaN, as `f32::max` does.
    let max = x.iter().fold(f32x4_splat(0.0), |m, &v| f32x4_pmax(m, f32x4_abs(v)));
    let max = f32x4_pmax(max, i32x4_shuffle::<2, 3, 0, 1>(max, max));
    let max = f32x4_extract_lane::<0>(f32x4_pmax(max, i32x4_shuffle::<1, 0, 3, 2>(max, max)));
    let to = if max != 0.0 { 127.0 / max } else { 0.0 };
    let scale = f32x4_splat(to);
    // Rounds ties to even, a NaN becoming 0.
    let q: [v128; 8] = std::array::from_fn(|i| i32x4_trunc_sat_f32x4(f32x4_nearest(f32x4_mul(x[i], scale))));
    let half = |a: usize| i8x16_narrow_i16x8(i16x8_narrow_i32x4(q[a], q[a + 1]), i16x8_narrow_i32x4(q[a + 2], q[a + 3]));
    let bytes = [half(0), half(4)];
    // SAFETY: two registers of sixteen bytes are the output.
    unsafe {
        v128_store(out.as_mut_ptr().cast(), bytes[0]);
        v128_store(out.as_mut_ptr().add(16).cast(), bytes[1]);
    }
    let pairs = i16x8_add(i16x8_extadd_pairwise_i8x16(bytes[0]), i16x8_extadd_pairwise_i8x16(bytes[1]));
    let fours = i32x4_extadd_pairwise_i16x8(pairs);
    let two = i32x4_add(fours, i32x4_shuffle::<2, 3, 0, 1>(fours, fours));
    let sum = i32x4_extract_lane::<0>(i32x4_add(two, i32x4_shuffle::<1, 0, 3, 2>(two, two)));
    (if to != 0.0 { 1.0 / to } else { 0.0 }, sum)
}

//! [`crate::q4`]'s product for Arm with the dot-product instructions, and with the 8-bit matrix
//! ones for vectors two at a time. A tile's rows lie four to a register, four columns each.

use std::arch::aarch64::*;

use crate::q4::{PACKED, TILE};
pub use crate::q4_neon::{Input, Lanes};

/// A block's 16 half-float scales as floats.
#[inline]
#[target_feature(enable = "neon")]
unsafe fn scales(block: *const u8) -> [float32x4_t; 4] {
    let (a, b, c, d): (float32x4_t, float32x4_t, float32x4_t, float32x4_t);
    // SAFETY: a block begins with 32 bytes of them.
    unsafe {
        std::arch::asm!(
            "ldp {b:q}, {d:q}, [{at}]",
            "fcvtl {a:v}.4s, {b:v}.4h",
            "fcvtl2 {b:v}.4s, {b:v}.8h",
            "fcvtl {c:v}.4s, {d:v}.4h",
            "fcvtl2 {d:v}.4s, {d:v}.8h",
            at = in(reg) block,
            a = out(vreg) a, b = out(vreg) b, c = out(vreg) c, d = out(vreg) d,
            options(nostack, readonly),
        );
    }
    [a, b, c, d]
}

/// A block's sums less the bias, times the scales, into the totals.
#[inline]
#[target_feature(enable = "neon")]
unsafe fn add(total: &mut [float32x4_t; 4], sums: [int32x4_t; 4], x: Input, b: usize, rows: &[float32x4_t; 4]) {
    // SAFETY: `x` holds this block's scale and bias.
    unsafe {
        let (scale, bias) = (*x.scale.add(b), vdupq_n_s32(*x.bias.add(b)));
        for r in 0..4 {
            total[r] = vfmaq_f32(total[r], vcvtq_f32_s32(vsubq_s32(sums[r], bias)), vmulq_n_f32(rows[r], scale));
        }
    }
}

#[inline]
#[target_feature(enable = "neon")]
unsafe fn store(total: [float32x4_t; 4], out: &mut Lanes) {
    for (r, t) in total.into_iter().enumerate() {
        // SAFETY: sixteen lanes in four fours.
        unsafe { vst1q_f32(out.as_mut_ptr().add(r * 4), t) };
    }
}

/// A tile's rows times `N` vectors.
///
/// # Safety
/// `tile` holds `blocks` blocks, each of `x` as many, and the processor has `dotprod`.
#[target_feature(enable = "neon,dotprod")]
pub unsafe fn dot<const N: usize>(tile: *const u8, blocks: usize, x: [Input; N], out: &mut [Lanes; N]) {
    // SAFETY: each turn reads one block of everything, and no more.
    unsafe {
        let low = vdupq_n_u8(15);
        let mut total = [[vdupq_n_f32(0.0); 4]; N];
        for b in 0..blocks {
            let block = tile.add(b * PACKED);
            let mut sums = [[vdupq_n_s32(0); 4]; N];
            for j in 0..4 {
                let w: [uint8x16_t; 4] = std::array::from_fn(|r| vld1q_u8(block.add(TILE * 2 + j * 64 + r * 16)));
                let lo = w.map(|w| vreinterpretq_s8_u8(vandq_u8(w, low)));
                let hi = w.map(|w| vreinterpretq_s8_u8(vshrq_n_u8::<4>(w)));
                for (x, sums) in x.iter().zip(&mut sums) {
                    let v = vld1_s8(x.values.add(b * 32 + 8 * j));
                    for r in 0..4 {
                        sums[r] = vdotq_lane_s32::<1>(vdotq_lane_s32::<0>(sums[r], lo[r], v), hi[r], v);
                    }
                }
                core::arch::asm!("prfm pldl1keep, [{at}, #1152]", at = in(reg) block.add(j * 64), options(nostack, readonly));
            }
            let rows = scales(block);
            for k in 0..N {
                add(&mut total[k], sums[k], x[k], b, &rows);
            }
        }
        for (total, out) in total.into_iter().zip(out) {
            store(total, out);
        }
    }
}

/// `sum`, a two by two of rows times vectors, plus the products of `w`'s two rows of eight with
/// `v`'s two vectors of eight.
#[inline]
#[target_feature(enable = "neon,i8mm")]
unsafe fn smmla(mut sum: int32x4_t, w: int8x16_t, v: int8x16_t) -> int32x4_t {
    // SAFETY: arithmetic on registers.
    unsafe {
        std::arch::asm!("smmla {s:v}.4s, {w:v}.16b, {v:v}.16b", s = inout(vreg) sum, w = in(vreg) w, v = in(vreg) v, options(pure, nomem, nostack));
    }
    sum
}

/// A tile's rows times two pairs of vectors at most, `N` pairs.
///
/// # Safety
/// As [`dot`], and the processor has `i8mm`.
#[target_feature(enable = "neon,i8mm")]
pub unsafe fn pairs<const N: usize>(tile: *const u8, blocks: usize, x: [[Input; 2]; N], out: &mut [[Lanes; 2]; N]) {
    // SAFETY: each turn reads one block of everything, and no more.
    unsafe {
        let low = vdupq_n_u8(15);
        let mut total = [[[vdupq_n_f32(0.0); 4]; 2]; N];
        for b in 0..blocks {
            let block = tile.add(b * PACKED);
            // Each holds two rows by two vectors: [r0 v0, r0 v1, r1 v0, r1 v1].
            let mut sums = [[vdupq_n_s32(0); 8]; N];
            for j in 0..4 {
                let w: [int8x16_t; 8] = {
                    let raw: [uint8x16_t; 4] = std::array::from_fn(|r| vld1q_u8(block.add(TILE * 2 + j * 64 + r * 16)));
                    let mut two = [vdupq_n_s8(0); 8];
                    for (r, raw) in raw.into_iter().enumerate() {
                        let lo = vreinterpretq_s32_u8(vandq_u8(raw, low));
                        let hi = vreinterpretq_s32_u8(vshrq_n_u8::<4>(raw));
                        // Rows 4r and 4r+1, eight columns each; then the other two.
                        two[2 * r] = vreinterpretq_s8_s32(vzip1q_s32(lo, hi));
                        two[2 * r + 1] = vreinterpretq_s8_s32(vzip2q_s32(lo, hi));
                    }
                    two
                };
                for (x, sums) in x.iter().zip(&mut sums) {
                    let v = vcombine_s8(vld1_s8(x[0].values.add(b * 32 + 8 * j)), vld1_s8(x[1].values.add(b * 32 + 8 * j)));
                    for (sum, w) in sums.iter_mut().zip(w) {
                        *sum = smmla(*sum, w, v);
                    }
                }
                core::arch::asm!("prfm pldl1keep, [{at}, #1152]", at = in(reg) block.add(j * 64), options(nostack, readonly));
            }
            let rows = scales(block);
            for k in 0..N {
                let s = sums[k];
                let first: [int32x4_t; 4] = std::array::from_fn(|r| vuzp1q_s32(s[2 * r], s[2 * r + 1]));
                let second: [int32x4_t; 4] = std::array::from_fn(|r| vuzp2q_s32(s[2 * r], s[2 * r + 1]));
                add(&mut total[k][0], first, x[k][0], b, &rows);
                add(&mut total[k][1], second, x[k][1], b, &rows);
            }
        }
        for (total, out) in total.into_iter().zip(out) {
            store(total[0], &mut out[0]);
            store(total[1], &mut out[1]);
        }
    }
}

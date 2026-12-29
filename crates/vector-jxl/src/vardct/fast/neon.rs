//! Eight lanes as two NEON registers.

use std::arch::aarch64::*;

#[derive(Clone, Copy)]
pub(super) struct V(float32x4_t, float32x4_t);

#[target_feature(enable = "neon")]
#[inline]
#[allow(unsafe_code)]
fn load4(from: &[f32; 4]) -> float32x4_t {
    // SAFETY: the array is 16 readable bytes, and the load takes any alignment.
    unsafe { vld1q_f32(from.as_ptr()) }
}

#[target_feature(enable = "neon")]
#[inline]
pub(super) fn load(from: &[f32]) -> V {
    let (halves, _) = from.as_chunks::<4>();
    V(load4(&halves[0]), load4(&halves[1]))
}

#[target_feature(enable = "neon")]
#[inline]
#[allow(unsafe_code)]
pub(super) fn store(to: &mut [f32], value: V) {
    let to: &mut [f32; 8] = to.first_chunk_mut().expect("eight lanes");
    // SAFETY: the array is 32 writable bytes, and the stores take any alignment.
    unsafe {
        vst1q_f32(to.as_mut_ptr(), value.0);
        vst1q_f32(to.as_mut_ptr().add(4), value.1);
    }
}

#[target_feature(enable = "neon")]
#[inline]
pub(super) fn splat(v: f32) -> V {
    V(vdupq_n_f32(v), vdupq_n_f32(v))
}

#[target_feature(enable = "neon")]
#[inline]
pub(super) fn add(a: V, b: V) -> V {
    V(vaddq_f32(a.0, b.0), vaddq_f32(a.1, b.1))
}

#[target_feature(enable = "neon")]
#[inline]
pub(super) fn sub(a: V, b: V) -> V {
    V(vsubq_f32(a.0, b.0), vsubq_f32(a.1, b.1))
}

#[target_feature(enable = "neon")]
#[inline]
pub(super) fn mul(a: V, b: V) -> V {
    V(vmulq_f32(a.0, b.0), vmulq_f32(a.1, b.1))
}

/// The same lanes with the first one zero.
#[target_feature(enable = "neon")]
#[inline]
pub(super) fn without_first(v: V) -> V {
    V(vsetq_lane_f32(0.0, v.0, 0), v.1)
}

/// Thresholds for both halves of a row, for the upper four rows and the lower.
#[target_feature(enable = "neon")]
#[inline]
pub(super) fn halves(t: [f32; 4]) -> [V; 2] {
    [0, 2].map(|at| V(vdupq_n_f32(t[at]), vdupq_n_f32(t[at + 1])))
}

#[target_feature(enable = "neon")]
#[inline]
fn cbrt4(x: float32x4_t) -> float32x4_t {
    // The bits divided by three, by the high half of a multiplication.
    let bits = vreinterpretq_u32_f32(x);
    let magic = vdupq_n_u32(0xAAAA_AAAB);
    let low = vreinterpretq_u32_u64(vmull_u32(vget_low_u32(bits), vget_low_u32(magic)));
    let high = vreinterpretq_u32_u64(vmull_high_u32(bits, magic));
    let third = vshrq_n_u32::<1>(vuzp2q_u32(low, high));
    let mut r = vreinterpretq_f32_u32(vsubq_u32(vdupq_n_u32(0x54A2_1D2A), third));
    let scale = vdupq_n_f32(1.0 / 3.0);
    for _ in 0..3 {
        let cube = vmulq_f32(vmulq_f32(vmulq_f32(x, r), r), r);
        r = vmulq_f32(vmulq_f32(r, vsubq_f32(vdupq_n_f32(4.0), cube)), scale);
    }
    vmulq_f32(vmulq_f32(x, r), r)
}

/// Cube roots as [`super::super::color`] takes them.
#[target_feature(enable = "neon")]
#[inline]
pub(super) fn cbrt(x: V) -> V {
    V(cbrt4(x.0), cbrt4(x.1))
}

#[target_feature(enable = "neon")]
#[inline]
fn transpose4(r: [float32x4_t; 4]) -> [float32x4_t; 4] {
    let pairs = |a, b| {
        (
            vreinterpretq_f64_f32(vtrn1q_f32(a, b)),
            vreinterpretq_f64_f32(vtrn2q_f32(a, b)),
        )
    };
    let (a, b) = pairs(r[0], r[1]);
    let (c, d) = pairs(r[2], r[3]);
    [
        vreinterpretq_f32_f64(vtrn1q_f64(a, c)),
        vreinterpretq_f32_f64(vtrn1q_f64(b, d)),
        vreinterpretq_f32_f64(vtrn2q_f64(a, c)),
        vreinterpretq_f32_f64(vtrn2q_f64(b, d)),
    ]
}

#[target_feature(enable = "neon")]
#[inline]
pub(super) fn transpose(r: [V; 8]) -> [V; 8] {
    // Four 4x4 corners, each turned, the off-diagonal two changing places.
    let top_left = transpose4(std::array::from_fn(|i| r[i].0));
    let top_right = transpose4(std::array::from_fn(|i| r[i].1));
    let bottom_left = transpose4(std::array::from_fn(|i| r[i + 4].0));
    let bottom_right = transpose4(std::array::from_fn(|i| r[i + 4].1));
    std::array::from_fn(|i| {
        if i < 4 {
            V(top_left[i], bottom_left[i])
        } else {
            V(top_right[i - 4], bottom_right[i - 4])
        }
    })
}

#[target_feature(enable = "neon")]
#[inline]
#[allow(unsafe_code)]
fn quantise4(
    v: float32x4_t,
    multiply: float32x4_t,
    scale: float32x4_t,
    threshold: float32x4_t,
    out: &mut [i32; 4],
) -> u32 {
    let v = vmulq_f32(vmulq_f32(v, multiply), scale);
    let magnitude = vabsq_f32(v);
    let keep = vcgeq_f32(magnitude, threshold);
    let near = vrndmq_f32(vaddq_f32(magnitude, vdupq_n_f32(0.5)));
    let near = vandq_u32(
        vreinterpretq_u32_f32(vminnmq_f32(near, vdupq_n_f32(32767.0))),
        keep,
    );
    let sign = vandq_u32(vreinterpretq_u32_f32(v), vdupq_n_u32(0x8000_0000));
    let whole = vcvtq_s32_f32(vreinterpretq_f32_u32(vorrq_u32(near, sign)));
    // SAFETY: the array is 16 writable bytes, and the store takes any alignment.
    unsafe { vst1q_s32(out.as_mut_ptr(), whole) };
    let bits = lane_bits();
    vaddvq_u32(vandq_u32(vtstq_s32(whole, whole), bits))
}

/// One bit for each of four lanes.
#[target_feature(enable = "neon")]
#[inline]
#[allow(unsafe_code)]
fn lane_bits() -> uint32x4_t {
    const BITS: [u32; 4] = [1, 2, 4, 8];
    // SAFETY: the array is 16 readable bytes.
    unsafe { vld1q_u32(BITS.as_ptr()) }
}

/// Rounds one channel of a block as [`super::super::quantise::quantise`] does, into `out`, and
/// says which are not zero. `multiply` holds the block's scale apart, to multiply in the same
/// order.
#[target_feature(enable = "neon")]
#[inline]
pub(super) fn quantise(
    coefficients: &[V; 8],
    multiply: &[V; 8],
    scale: V,
    thresholds: &[V; 2],
    out: &mut [i32; 64],
) -> u64 {
    let mut kept = 0u64;
    let (fours, _) = out.as_chunks_mut::<4>();
    let (rows, _) = fours.as_chunks_mut::<2>();
    for (i, ((v, m), out)) in coefficients.iter().zip(multiply).zip(rows).enumerate() {
        let threshold = thresholds[i / 4];
        let [left, right] = out;
        let low = quantise4(v.0, m.0, scale.0, threshold.0, left);
        let high = quantise4(v.1, m.1, scale.1, threshold.1, right);
        kept |= u64::from(low | high << 4) << (8 * i);
    }
    kept
}

#[target_feature(enable = "neon")]
#[inline]
#[allow(unsafe_code)]
fn rebuild4(whole: &[i32; 4], step: float32x4_t, fine: float32x4_t) -> float32x4_t {
    // SAFETY: the array is 16 readable bytes, and the load takes any alignment.
    let whole = unsafe { vld1q_s32(whole.as_ptr()) };
    let f = vcvtq_f32_s32(whole);
    let pulled = vsubq_f32(f, vdivq_f32(vdupq_n_f32(0.145), f));
    let large = vcgtq_s32(vabsq_s32(whole), vdupq_n_s32(1));
    let v = vbslq_f32(large, pulled, vmulq_f32(f, vdupq_n_f32(0.929_95)));
    vmulq_f32(vmulq_f32(v, step), fine)
}

/// One row of rounded coefficients as the decoder will rebuild it.
#[target_feature(enable = "neon")]
#[inline]
pub(super) fn rebuild(whole: &[i32; 8], step: V, fine: V) -> V {
    let (fours, _) = whole.as_chunks::<4>();
    V(
        rebuild4(&fours[0], step.0, fine.0),
        rebuild4(&fours[1], step.1, fine.1),
    )
}

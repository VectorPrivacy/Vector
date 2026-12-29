//! Eight lanes on AVX2.

use std::arch::x86_64::*;

pub(super) type V = __m256;

#[target_feature(enable = "avx2")]
#[inline]
#[allow(unsafe_code)]
pub(super) fn load(from: &[f32]) -> V {
    let from: &[f32; 8] = from.first_chunk().expect("eight lanes");
    // SAFETY: the array is 32 readable bytes, and the load takes any alignment.
    unsafe { _mm256_loadu_ps(from.as_ptr()) }
}

#[target_feature(enable = "avx2")]
#[inline]
#[allow(unsafe_code)]
pub(super) fn store(to: &mut [f32], value: V) {
    let to: &mut [f32; 8] = to.first_chunk_mut().expect("eight lanes");
    // SAFETY: the array is 32 writable bytes, and the store takes any alignment.
    unsafe { _mm256_storeu_ps(to.as_mut_ptr(), value) }
}

#[target_feature(enable = "avx2")]
#[inline]
pub(super) fn splat(v: f32) -> V {
    _mm256_set1_ps(v)
}

#[target_feature(enable = "avx2")]
#[inline]
pub(super) fn add(a: V, b: V) -> V {
    _mm256_add_ps(a, b)
}

#[target_feature(enable = "avx2")]
#[inline]
pub(super) fn sub(a: V, b: V) -> V {
    _mm256_sub_ps(a, b)
}

#[target_feature(enable = "avx2")]
#[inline]
pub(super) fn mul(a: V, b: V) -> V {
    _mm256_mul_ps(a, b)
}

/// The same lanes with the first one zero.
#[target_feature(enable = "avx2")]
#[inline]
pub(super) fn without_first(v: V) -> V {
    let rest = _mm256_setr_epi32(0, -1, -1, -1, -1, -1, -1, -1);
    _mm256_and_ps(v, _mm256_castsi256_ps(rest))
}

/// Thresholds for both halves of a row, for the upper four rows and the lower.
#[target_feature(enable = "avx2")]
#[inline]
pub(super) fn halves(t: [f32; 4]) -> [V; 2] {
    [0, 2].map(|at| _mm256_set_m128(_mm_set1_ps(t[at + 1]), _mm_set1_ps(t[at])))
}

/// Cube roots as [`super::super::color`] takes them.
#[target_feature(enable = "avx2")]
#[inline]
pub(super) fn cbrt(x: V) -> V {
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

#[target_feature(enable = "avx2")]
#[inline]
pub(super) fn transpose(r: [V; 8]) -> [V; 8] {
    let low: [V; 4] = std::array::from_fn(|i| _mm256_unpacklo_ps(r[2 * i], r[2 * i + 1]));
    let high: [V; 4] = std::array::from_fn(|i| _mm256_unpackhi_ps(r[2 * i], r[2 * i + 1]));
    // Columns 0 and 4, 1 and 5, 2 and 6, 3 and 7, of four rows each.
    let quads: [[V; 4]; 2] = std::array::from_fn(|half| {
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

/// Rounds one channel of a block as [`super::super::quantise::quantise`] does, into `out`, and
/// says which are not zero. `multiply` holds the block's scale apart, to multiply in the same
/// order.
#[target_feature(enable = "avx2")]
#[inline]
#[allow(unsafe_code)]
pub(super) fn quantise(
    coefficients: &[V; 8],
    multiply: &[V; 8],
    scale: V,
    thresholds: &[V; 2],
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
        // SAFETY: the array is 32 writable bytes, and the store takes any alignment.
        unsafe { _mm256_storeu_si256(out.as_mut_ptr().cast(), whole) };
        let zero = _mm256_cmpeq_epi32(whole, _mm256_setzero_si256());
        let zeros = _mm256_movemask_ps(_mm256_castsi256_ps(zero)) as u64;
        kept |= (!zeros & 0xFF) << (8 * i);
    }
    kept
}

/// One row of rounded coefficients as the decoder will rebuild it.
#[target_feature(enable = "avx2")]
#[inline]
#[allow(unsafe_code)]
pub(super) fn rebuild(whole: &[i32; 8], step: V, fine: V) -> V {
    // SAFETY: the array is 32 readable bytes, and the load takes any alignment.
    let whole = unsafe { _mm256_loadu_si256(whole.as_ptr().cast()) };
    let f = _mm256_cvtepi32_ps(whole);
    let pulled = sub(f, _mm256_div_ps(splat(0.145), f));
    let large = _mm256_cmpgt_epi32(_mm256_abs_epi32(whole), _mm256_set1_epi32(1));
    let v = _mm256_blendv_ps(mul(f, splat(0.929_95)), pulled, _mm256_castsi256_ps(large));
    mul(mul(v, step), fine)
}

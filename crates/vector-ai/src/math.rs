//! Elementwise and vector passes, compiled again for AVX2 and AVX-512 and picked at run time.
//! Every width gives the same results: sums run in sixteen lanes whatever holds them.

use crate::q4::{half, to_half};

macro_rules! wide {
    ($(#[$doc:meta])* pub fn $name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)? $body:block) => {
        $(#[$doc])*
        pub fn $name($($arg: $ty),*) $(-> $ret)? {
            #[inline(always)]
            fn body($($arg: $ty),*) $(-> $ret)? $body
            #[cfg(target_arch = "x86_64")]
            {
                #[target_feature(enable = "avx2,fma,f16c")]
                unsafe fn avx2($($arg: $ty),*) $(-> $ret)? {
                    body($($arg),*)
                }
                #[target_feature(enable = "avx512f,avx2,fma,f16c")]
                unsafe fn avx512($($arg: $ty),*) $(-> $ret)? {
                    body($($arg),*)
                }
                if crate::cpu::avx512f() {
                    // SAFETY: the processor has it, and with it the rest.
                    return unsafe { avx512($($arg),*) };
                }
                if crate::cpu::avx2_fma() {
                    // SAFETY: the processor has them.
                    return unsafe { avx2($($arg),*) };
                }
            }
            body($($arg),*)
        }
    };
}

/// `e^x` within a few ulp, in steps a compiler vectorises.
#[inline(always)]
fn exp(x: f32) -> f32 {
    const ROUND: f32 = 12_582_912.0;
    let x = x.clamp(-87.0, 88.0);
    let z = x * std::f32::consts::LOG2_E + ROUND;
    let n = z - ROUND;
    let r = (x - n * 0.693_145_75) - n * 1.428_606_8e-6;
    let p = 1.0 + r * (1.0 + r * (0.5 + r * (0.166_666_66 + r * (0.041_666_5 + r * (0.008_333_35 + r * 0.001_394_6)))));
    f32::from_bits((z.to_bits() << 23).wrapping_add(1.0f32.to_bits())) * p
}

#[inline(always)]
fn sum(x: &[f32]) -> f32 {
    let mut lanes = [0f32; 16];
    let (blocks, rest) = x.as_chunks::<16>();
    for block in blocks {
        for (l, v) in lanes.iter_mut().zip(block) {
            *l += v;
        }
    }
    lanes.iter().sum::<f32>() + rest.iter().sum::<f32>()
}

wide! {
    /// Layer norm of each row, then its gain and bias.
    pub fn layer_norm(x: &mut [f32], gain: &[f32], bias: &[f32]) {
        let n = gain.len();
        for row in x.chunks_exact_mut(n) {
            let mean = sum(row) / n as f32;
            let mut lanes = [0f32; 16];
            let (blocks, rest) = row.as_chunks_mut::<16>();
            for block in blocks {
                for (l, v) in lanes.iter_mut().zip(block) {
                    *v -= mean;
                    *l += *v * *v;
                }
            }
            let mut squares = 0.0;
            for v in rest {
                *v -= mean;
                squares += *v * *v;
            }
            let variance = (lanes.iter().sum::<f32>() + squares) / n as f32;
            let scale = 1.0 / (variance + 1e-5).sqrt();
            for ((v, g), b) in row.iter_mut().zip(gain).zip(bias) {
                *v = *v * scale * g + b;
            }
        }
    }
}

wide! {
    /// GELU with whisper.cpp's tanh form, which is `x / (1 + e^-2z)`.
    pub fn gelu(x: &mut [f32]) {
        for v in x {
            let z = std::f32::consts::FRAC_2_PI.sqrt() * *v * (1.0 + 0.044_715 * *v * *v);
            *v /= 1.0 + exp(-2.0 * z);
        }
    }
}

wide! {
    /// `softmax(x * scale)` in place; `-inf` entries get nothing.
    pub fn softmax(x: &mut [f32], scale: f32) {
        let max = x.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        for v in x.iter_mut() {
            let d = (*v - max) * scale;
            *v = if d > -87.0 { exp(d) } else { 0.0 };
        }
        let total = sum(x);
        let inv = 1.0 / total;
        for v in x {
            *v *= inv;
        }
    }
}

wide! {
    pub fn add(x: &mut [f32], y: &[f32]) {
        for (x, y) in x.iter_mut().zip(y) {
            *x += y;
        }
    }
}

wide! {
    /// Adds `bias` to each row of `x`.
    pub fn add_rows(x: &mut [f32], bias: &[f32]) {
        for row in x.chunks_exact_mut(bias.len()) {
            for (x, b) in row.iter_mut().zip(bias) {
                *x += b;
            }
        }
    }
}

wide! {
    /// The largest value; `-inf` for none.
    pub fn max(x: &[f32]) -> f32 {
        let mut lanes = [f32::NEG_INFINITY; 16];
        let (blocks, rest) = x.as_chunks::<16>();
        for block in blocks {
            for (l, &v) in lanes.iter_mut().zip(block) {
                *l = if v > *l { v } else { *l };
            }
        }
        lanes.iter().chain(rest).fold(f32::NEG_INFINITY, |a, &b| if b > a { b } else { a })
    }
}

wide! {
    /// `Σ e^(x - from)`, masked entries adding nothing.
    pub fn exp_sum(x: &[f32], from: f32) -> f32 {
        let mut lanes = [0f32; 16];
        let (blocks, rest) = x.as_chunks::<16>();
        for block in blocks {
            for (l, &v) in lanes.iter_mut().zip(block) {
                let d = v - from;
                *l += if d > -87.0 { exp(d) } else { 0.0 };
            }
        }
        lanes.iter().sum::<f32>() + rest.iter().map(|&v| if v - from > -87.0 { exp(v - from) } else { 0.0 }).sum::<f32>()
    }
}

wide! {
    /// `e^x` of each, `-inf` giving 0.
    pub fn exp_all(x: &mut [f32]) {
        for v in x {
            *v = if *v > -87.0 { exp(*v) } else { 0.0 };
        }
    }
}

wide! {
    /// RMS norm of each row `gain.len()` wide, times its gain. The mean is summed in doubles, as
    /// ggml sums it.
    pub fn rms_norm(x: &mut [f32], gain: &[f32], eps: f32) {
        let n = gain.len();
        for row in x.chunks_exact_mut(n) {
            let mut lanes = [0f64; 8];
            let (blocks, rest) = row.as_chunks::<8>();
            for block in blocks {
                for (l, v) in lanes.iter_mut().zip(block) {
                    *l += f64::from(v * v);
                }
            }
            let squares = lanes.iter().sum::<f64>() + rest.iter().map(|v| f64::from(v * v)).sum::<f64>();
            let scale = 1.0 / ((squares / n as f64) as f32 + eps).sqrt();
            for (v, g) in row.iter_mut().zip(gain) {
                *v = *v * scale * g;
            }
        }
    }
}

wide! {
    /// SwiGLU: each value of `x` becomes `silu(x) * by`.
    pub fn silu_mul(x: &mut [f32], by: &[f32]) {
        for (v, b) in x.iter_mut().zip(by) {
            *v = *v / (1.0 + exp(-*v)) * b;
        }
    }
}

pub fn to_halves(x: &[f32], out: &mut [u16]) {
    #[cfg(target_arch = "x86_64")]
    {
        #[target_feature(enable = "avx,f16c")]
        unsafe fn f16c(x: &[f32], out: &mut [u16]) {
            use std::arch::x86_64::*;
            let n = x.len() / 8 * 8;
            for i in (0..n).step_by(8) {
                // SAFETY: both hold eight more values at `i`.
                unsafe {
                    let h = _mm256_cvtps_ph::<_MM_FROUND_TO_NEAREST_INT>(_mm256_loadu_ps(x.as_ptr().add(i)));
                    _mm_storeu_si128(out.as_mut_ptr().add(i).cast(), h);
                }
            }
            for i in n..x.len() {
                out[i] = to_half(x[i]);
            }
        }
        assert_eq!(x.len(), out.len());
        if std::arch::is_x86_feature_detected!("f16c") {
            // SAFETY: the processor has it.
            return unsafe { f16c(x, out) };
        }
    }
    for (o, &v) in out.iter_mut().zip(x) {
        *o = to_half(v);
    }
}

/// `a · b` with `b` in half floats.
pub fn dot_half(a: &[f32], b: &[u16]) -> f32 {
    assert_eq!(a.len(), b.len());
    #[cfg(target_arch = "x86_64")]
    {
        #[target_feature(enable = "avx2,fma,f16c")]
        unsafe fn avx2(a: &[f32], b: &[u16]) -> f32 {
            use std::arch::x86_64::*;
            // SAFETY: the loops stay within both slices, which are one length.
            unsafe {
                let mut acc = [_mm256_setzero_ps(); 4];
                let n = a.len() / 32 * 32;
                for i in (0..n).step_by(32) {
                    for (q, s) in acc.iter_mut().enumerate() {
                        let w = _mm256_cvtph_ps(_mm_loadu_si128(b.as_ptr().add(i + q * 8).cast()));
                        *s = _mm256_fmadd_ps(_mm256_loadu_ps(a.as_ptr().add(i + q * 8)), w, *s);
                    }
                }
                let s = _mm256_add_ps(_mm256_add_ps(acc[0], acc[1]), _mm256_add_ps(acc[2], acc[3]));
                let four = _mm_add_ps(_mm256_castps256_ps128(s), _mm256_extractf128_ps::<1>(s));
                let two = _mm_add_ps(four, _mm_movehl_ps(four, four));
                let mut total = _mm_cvtss_f32(_mm_add_ss(two, _mm_shuffle_ps::<1>(two, two)));
                for i in n..a.len() {
                    total += a[i] * half(b[i]);
                }
                total
            }
        }
        if crate::cpu::avx2_fma() {
            // SAFETY: the processor has it.
            return unsafe { avx2(a, b) };
        }
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        let (total, n) = crate::wasm::dot_half(a, b);
        return total + a[n..].iter().zip(&b[n..]).map(|(a, &b)| a * half(b)).sum::<f32>();
    }
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    a.iter().zip(b).map(|(a, &b)| a * half(b)).sum()
}

/// `out += s * v` with `v` in half floats.
pub fn axpy_half(out: &mut [f32], s: f32, v: &[u16]) {
    assert_eq!(out.len(), v.len());
    #[cfg(target_arch = "x86_64")]
    {
        #[target_feature(enable = "avx2,fma,f16c")]
        unsafe fn avx2(out: &mut [f32], s: f32, v: &[u16]) {
            use std::arch::x86_64::*;
            // SAFETY: the loop stays within both slices, which are one length.
            unsafe {
                let s8 = _mm256_set1_ps(s);
                let n = out.len() / 8 * 8;
                for i in (0..n).step_by(8) {
                    let w = _mm256_cvtph_ps(_mm_loadu_si128(v.as_ptr().add(i).cast()));
                    let o = out.as_mut_ptr().add(i);
                    _mm256_storeu_ps(o, _mm256_fmadd_ps(s8, w, _mm256_loadu_ps(o)));
                }
                for i in n..out.len() {
                    out[i] += s * half(v[i]);
                }
            }
        }
        if crate::cpu::avx2_fma() {
            // SAFETY: the processor has it.
            return unsafe { avx2(out, s, v) };
        }
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    let done = crate::wasm::axpy_half(out, s, v);
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    let done = 0;
    for (o, &v) in out[done..].iter_mut().zip(&v[done..]) {
        *o += s * half(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_and_gelu_are_close() {
        for i in -8000..8000 {
            let x = i as f32 / 100.0;
            let e = exp(x);
            assert!((e - x.exp()).abs() <= x.exp() * 5e-6, "exp {x}: {e} {}", x.exp());
        }
        for i in -600..600 {
            let x = i as f32 / 100.0;
            let mut got = [x];
            gelu(&mut got);
            let want = 0.5 * x * (1.0 + (std::f32::consts::FRAC_2_PI.sqrt() * x * (1.0 + 0.044_715 * x * x)).tanh());
            assert!((got[0] - want).abs() < 1e-5, "gelu {x}: {} {want}", got[0]);
        }
    }

    #[test]
    fn halves_round_trip() {
        for v in 0..=u16::MAX {
            let f = half(v);
            if !f.is_nan() {
                assert_eq!(to_half(f), v, "{v:#06x}");
            }
        }
        let x: Vec<f32> = (-500..500).map(|i| i as f32 * 0.013_7).collect();
        let mut out = vec![0; x.len()];
        to_halves(&x, &mut out);
        assert!(x.iter().zip(&out).all(|(&x, &h)| h == to_half(x)));
    }

    #[test]
    fn half_products_match_one_at_a_time() {
        for len in [0, 1, 7, 8, 16, 31, 64, 133] {
            let a: Vec<f32> = (0..len).map(|i| (i as f32 * 0.37).sin()).collect();
            // Subnormals, ordinary values and negatives.
            let b: Vec<u16> = (0..len).map(|i| [0x0001, 0x8003, 0x3c00, 0xc100, 0x0400, 0x7bff, 0x1234][i % 7]).collect();
            let want: f32 = a.iter().zip(&b).map(|(a, &b)| a * half(b)).sum();
            // The kernels sum in another order, so the bound is the terms', not the total's.
            let size: f32 = a.iter().zip(&b).map(|(a, &b)| (a * half(b)).abs()).sum();
            assert!((dot_half(&a, &b) - want).abs() <= size * 1e-6 + 1e-6, "dot of {len}: {} not {want}", dot_half(&a, &b));
            let mut out = a.clone();
            axpy_half(&mut out, 0.5, &b);
            for i in 0..len {
                let want = a[i] + 0.5 * half(b[i]);
                assert!((out[i] - want).abs() <= want.abs() * 1e-6, "axpy {i} of {len}");
            }
        }
    }
}

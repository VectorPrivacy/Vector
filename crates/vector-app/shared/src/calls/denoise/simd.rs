//! The denoiser's hot loops, four or eight lanes at a time. Every one adds in the same
//! order as its scalar form, so each path gives the same bits: no fused multiply-adds.

use std::mem::MaybeUninit;

/// `out[r] += matrix[c * stride + offset + r] * input[c]` over every column `c`.
pub fn mul_add(out: &mut [f32], matrix: &[i8], stride: usize, offset: usize, input: &[f32]) {
    assert!(offset + out.len() <= stride && matrix.len() >= stride * input.len() && input.len() <= MAX_COLUMNS);
    // Rectified inputs are often exactly zero: only the columns that add anything.
    // Left unwritten past `n`: clearing it on every call costs more than the zeros save.
    let mut columns = [MaybeUninit::<Column>::uninit(); MAX_COLUMNS];
    let mut n = 0;
    for (c, x) in input.iter().enumerate() {
        columns[n].write(Column { at: c * stride + offset, x: *x });
        n += (*x != 0.0) as usize;
    }
    // SAFETY: the first `n` were written.
    let columns = unsafe { std::slice::from_raw_parts(columns.as_ptr().cast::<Column>(), n) };
    #[cfg(target_arch = "x86_64")]
    // SAFETY, here and below: the assert above keeps `column + out.len()` inside `matrix`.
    unsafe {
        if std::arch::is_x86_feature_detected!("avx2") {
            x86::mul_add_avx2(out, matrix, columns);
        } else {
            mul_add_from(0, out, matrix, columns);
        }
    }
    #[cfg(target_arch = "aarch64")]
    unsafe {
        neon::mul_add(out, matrix, columns);
    }
    #[cfg(target_arch = "arm")]
    unsafe {
        neon32::mul_add(out, matrix, columns);
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm")))]
    mul_add_from(0, out, matrix, columns);
}

const MAX_COLUMNS: usize = 384;

/// One input that is not zero: where its weights start, and its value.
#[derive(Clone, Copy)]
#[repr(C)]
struct Column {
    at: usize,
    x: f32,
}

/// The rows from `first` on, one at a time.
fn mul_add_from(first: usize, out: &mut [f32], matrix: &[i8], columns: &[Column]) {
    for (r, o) in out.iter_mut().enumerate().skip(first) {
        let mut sum = *o;
        for &Column { at, x } in columns {
            sum += matrix[at + r] as f32 * x;
        }
        *o = sum;
    }
}

/// Sum of `a[i] * b[i]` over `n`, accumulated in four strides.
pub fn dot(a: &[f32], b: &[f32], n: usize) -> f32 {
    let (a, b) = (&a[..n], &b[..n]);
    let four = n - n % 4;
    #[cfg(target_arch = "x86_64")]
    // SAFETY: SSE is part of the x86_64 baseline; `four` is within both slices.
    let mut sum = unsafe { x86::dot4(a.as_ptr(), b.as_ptr(), four) };
    #[cfg(target_arch = "aarch64")]
    // SAFETY: NEON is part of the aarch64 baseline; `four` is within both slices.
    let mut sum = unsafe { neon::dot4(a.as_ptr(), b.as_ptr(), four) };
    #[cfg(all(target_arch = "arm", target_os = "android"))]
    // SAFETY: `four` is within both slices.
    let mut sum = unsafe { neon32::dot4(a.as_ptr(), b.as_ptr(), four) };
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", all(target_arch = "arm", target_os = "android"))))]
    let mut sum = {
        let mut s = [0.0f32; 4];
        for (x, y) in a[..four].chunks_exact(4).zip(b[..four].chunks_exact(4)) {
            for k in 0..4 {
                s[k] += x[k] * y[k];
            }
        }
        s[0] + s[1] + s[2] + s[3]
    };
    for (x, y) in a[four..].iter().zip(&b[four..]) {
        sum += x * y;
    }
    sum
}

/// `out[i]` = sum over j of `x[j] * y[i + j]`, several lags at once.
pub fn xcorr(x: &[f32], y: &[f32], out: &mut [f32]) {
    assert!(out.is_empty() || y.len() + 1 >= x.len() + out.len());
    // SAFETY, here and below: the assert above keeps every lane's reads inside `y`.
    #[cfg(target_arch = "x86_64")]
    let done = unsafe {
        if std::arch::is_x86_feature_detected!("avx2") {
            x86::xcorr_avx2(x, y, out)
        } else {
            x86::xcorr_sse(x, y, out)
        }
    };
    #[cfg(target_arch = "aarch64")]
    let done = unsafe { neon::xcorr(x, y, out) };
    #[cfg(target_arch = "arm")]
    let done = unsafe { neon32::xcorr(x, y, out) };
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "arm")))]
    let done = 0;
    for (i, o) in out.iter_mut().enumerate().skip(done) {
        let mut sum = 0.0;
        for (a, b) in x.iter().zip(&y[i..]) {
            sum += a * b;
        }
        *o = sum;
    }
}

#[cfg(target_arch = "x86_64")]
mod x86 {
    use super::Column;
    use std::arch::x86_64::*;

    #[target_feature(enable = "avx2")]
    pub unsafe fn mul_add_avx2(out: &mut [f32], matrix: &[i8], columns: &[Column]) {
        let mut row = 0;
        while row + 32 <= out.len() {
            block::<4>(out.as_mut_ptr().add(row), matrix.as_ptr().add(row), columns);
            row += 32;
        }
        while row + 8 <= out.len() {
            block::<1>(out.as_mut_ptr().add(row), matrix.as_ptr().add(row), columns);
            row += 8;
        }
        super::mul_add_from(row, out, matrix, columns);
    }

    /// `8 * N` rows, held in registers across every column.
    #[inline]
    #[target_feature(enable = "avx2")]
    unsafe fn block<const N: usize>(out: *mut f32, matrix: *const i8, columns: &[Column]) {
        let mut sum = [_mm256_setzero_ps(); N];
        for (k, s) in sum.iter_mut().enumerate() {
            *s = _mm256_loadu_ps(out.add(8 * k));
        }
        for &Column { at, x } in columns {
            let x = _mm256_set1_ps(x);
            for (k, s) in sum.iter_mut().enumerate() {
                let w = _mm_loadl_epi64(matrix.add(at + 8 * k) as *const __m128i);
                *s = _mm256_add_ps(*s, _mm256_mul_ps(_mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(w)), x));
            }
        }
        for (k, s) in sum.into_iter().enumerate() {
            _mm256_storeu_ps(out.add(8 * k), s);
        }
    }

    pub unsafe fn dot4(a: *const f32, b: *const f32, n: usize) -> f32 {
        let mut s = _mm_setzero_ps();
        let mut i = 0;
        while i < n {
            s = _mm_add_ps(s, _mm_mul_ps(_mm_loadu_ps(a.add(i)), _mm_loadu_ps(b.add(i))));
            i += 4;
        }
        let mut l = [0.0f32; 4];
        _mm_storeu_ps(l.as_mut_ptr(), s);
        l[0] + l[1] + l[2] + l[3]
    }

    pub unsafe fn xcorr_sse(x: &[f32], y: &[f32], out: &mut [f32]) -> usize {
        let lags = out.len() - out.len() % 8;
        for i in (0..lags).step_by(8) {
            let (mut a, mut b) = (_mm_setzero_ps(), _mm_setzero_ps());
            for (j, v) in x.iter().enumerate() {
                let v = _mm_set1_ps(*v);
                let p = y.as_ptr().add(i + j);
                a = _mm_add_ps(a, _mm_mul_ps(v, _mm_loadu_ps(p)));
                b = _mm_add_ps(b, _mm_mul_ps(v, _mm_loadu_ps(p.add(4))));
            }
            _mm_storeu_ps(out.as_mut_ptr().add(i), a);
            _mm_storeu_ps(out.as_mut_ptr().add(i + 4), b);
        }
        lags
    }

    #[target_feature(enable = "avx2")]
    pub unsafe fn xcorr_avx2(x: &[f32], y: &[f32], out: &mut [f32]) -> usize {
        let lags = out.len() - out.len() % 16;
        for i in (0..lags).step_by(16) {
            let (mut a, mut b) = (_mm256_setzero_ps(), _mm256_setzero_ps());
            for (j, v) in x.iter().enumerate() {
                let v = _mm256_set1_ps(*v);
                let p = y.as_ptr().add(i + j);
                a = _mm256_add_ps(a, _mm256_mul_ps(v, _mm256_loadu_ps(p)));
                b = _mm256_add_ps(b, _mm256_mul_ps(v, _mm256_loadu_ps(p.add(8))));
            }
            _mm256_storeu_ps(out.as_mut_ptr().add(i), a);
            _mm256_storeu_ps(out.as_mut_ptr().add(i + 8), b);
        }
        lags
    }
}

#[cfg(target_arch = "aarch64")]
mod neon {
    use super::Column;
    use std::arch::aarch64::*;

    pub unsafe fn mul_add(out: &mut [f32], matrix: &[i8], columns: &[Column]) {
        let mut row = 0;
        while row + 32 <= out.len() {
            block::<4>(out.as_mut_ptr().add(row), matrix.as_ptr().add(row), columns);
            row += 32;
        }
        while row + 8 <= out.len() {
            block::<1>(out.as_mut_ptr().add(row), matrix.as_ptr().add(row), columns);
            row += 8;
        }
        super::mul_add_from(row, out, matrix, columns);
    }

    /// `8 * N` rows, held in registers across every column.
    #[inline]
    unsafe fn block<const N: usize>(out: *mut f32, matrix: *const i8, columns: &[Column]) {
        let mut sum = [[vdupq_n_f32(0.0); 2]; N];
        for (k, s) in sum.iter_mut().enumerate() {
            *s = [vld1q_f32(out.add(8 * k)), vld1q_f32(out.add(8 * k + 4))];
        }
        for &Column { at, x } in columns {
            for (k, s) in sum.iter_mut().enumerate() {
                let w = vmovl_s8(vld1_s8(matrix.add(at + 8 * k)));
                let low = vcvtq_f32_s32(vmovl_s16(vget_low_s16(w)));
                let high = vcvtq_f32_s32(vmovl_high_s16(w));
                s[0] = vaddq_f32(s[0], vmulq_n_f32(low, x));
                s[1] = vaddq_f32(s[1], vmulq_n_f32(high, x));
            }
        }
        for (k, s) in sum.into_iter().enumerate() {
            vst1q_f32(out.add(8 * k), s[0]);
            vst1q_f32(out.add(8 * k + 4), s[1]);
        }
    }

    pub unsafe fn dot4(a: *const f32, b: *const f32, n: usize) -> f32 {
        let mut s = vdupq_n_f32(0.0);
        let mut i = 0;
        while i < n {
            s = vaddq_f32(s, vmulq_f32(vld1q_f32(a.add(i)), vld1q_f32(b.add(i))));
            i += 4;
        }
        vgetq_lane_f32(s, 0) + vgetq_lane_f32(s, 1) + vgetq_lane_f32(s, 2) + vgetq_lane_f32(s, 3)
    }

    pub unsafe fn xcorr(x: &[f32], y: &[f32], out: &mut [f32]) -> usize {
        let lags = out.len() - out.len() % 16;
        for i in (0..lags).step_by(16) {
            let mut s = [vdupq_n_f32(0.0); 4];
            for (j, v) in x.iter().enumerate() {
                let p = y.as_ptr().add(i + j);
                for (k, s) in s.iter_mut().enumerate() {
                    *s = vaddq_f32(*s, vmulq_n_f32(vld1q_f32(p.add(4 * k)), *v));
                }
            }
            for (k, s) in s.into_iter().enumerate() {
                vst1q_f32(out.as_mut_ptr().add(i + 4 * k), s);
            }
        }
        lags
    }
}

/// 32-bit ARM, where Rust's NEON intrinsics are not stable yet. Android's armv7 baseline
/// has NEON. `vmla` rounds after the multiply, as the scalar pair does.
#[cfg(target_arch = "arm")]
mod neon32 {
    use super::Column;
    use std::arch::asm;

    pub unsafe fn mul_add(out: &mut [f32], matrix: &[i8], columns: &[Column]) {
        let mut row = 0;
        while !columns.is_empty() && row + 16 <= out.len() {
            asm!(
                ".fpu neon",
                "vld1.32 {{q8, q9}}, [{out}]!",
                "vld1.32 {{q10, q11}}, [{out}]",
                "sub {out}, {out}, #32",
                "2:",
                "ldr {w}, [{col}], #4",
                "vld1.32 {{d6[], d7[]}}, [{col}]!",
                "add {w}, {w}, {matrix}",
                "vld1.8 {{d0, d1}}, [{w}]",
                "vmovl.s8 q1, d1",
                "vmovl.s8 q0, d0",
                "vmovl.s16 q12, d0",
                "vmovl.s16 q13, d1",
                "vmovl.s16 q14, d2",
                "vmovl.s16 q15, d3",
                "vcvt.f32.s32 q12, q12",
                "vcvt.f32.s32 q13, q13",
                "vcvt.f32.s32 q14, q14",
                "vcvt.f32.s32 q15, q15",
                "vmla.f32 q8, q12, q3",
                "vmla.f32 q9, q13, q3",
                "vmla.f32 q10, q14, q3",
                "vmla.f32 q11, q15, q3",
                "subs {n}, {n}, #1",
                "bne 2b",
                "vst1.32 {{q8, q9}}, [{out}]!",
                "vst1.32 {{q10, q11}}, [{out}]",
                out = inout(reg) out.as_mut_ptr().add(row) => _,
                col = inout(reg) columns.as_ptr() => _,
                n = inout(reg) columns.len() => _,
                matrix = in(reg) matrix.as_ptr().add(row),
                w = out(reg) _,
                out("q0") _, out("q1") _, out("q3") _, out("q8") _, out("q9") _, out("q10") _,
                out("q11") _, out("q12") _, out("q13") _, out("q14") _, out("q15") _,
                options(nostack),
            );
            row += 16;
        }
        super::mul_add_from(row, out, matrix, columns);
    }

    pub unsafe fn xcorr(x: &[f32], y: &[f32], out: &mut [f32]) -> usize {
        let lags = if x.is_empty() { 0 } else { out.len() - out.len() % 8 };
        for i in (0..lags).step_by(8) {
            asm!(
                ".fpu neon",
                "vmov.i32 q8, #0",
                "vmov.i32 q9, #0",
                "2:",
                "vld1.32 {{d0[], d1[]}}, [{x}]!",
                "vld1.32 {{q1, q2}}, [{y}]",
                "add {y}, {y}, #4",
                "vmla.f32 q8, q1, q0",
                "vmla.f32 q9, q2, q0",
                "subs {n}, {n}, #1",
                "bne 2b",
                "vst1.32 {{q8, q9}}, [{out}]",
                x = inout(reg) x.as_ptr() => _,
                y = inout(reg) y.as_ptr().add(i) => _,
                n = inout(reg) x.len() => _,
                out = in(reg) out.as_mut_ptr().add(i),
                out("q0") _, out("q1") _, out("q2") _, out("q8") _, out("q9") _,
                options(nostack),
            );
        }
        lags
    }

    pub unsafe fn dot4(a: *const f32, b: *const f32, n: usize) -> f32 {
        if n == 0 {
            return 0.0;
        }
        let mut lanes = [0.0f32; 4];
        asm!(
            ".fpu neon",
            "vmov.i32 q8, #0",
            "2:",
            "vld1.32 {{q0}}, [{a}]!",
            "vld1.32 {{q1}}, [{b}]!",
            "vmla.f32 q8, q0, q1",
            "subs {n}, {n}, #4",
            "bne 2b",
            "vst1.32 {{q8}}, [{out}]",
            a = inout(reg) a => _,
            b = inout(reg) b => _,
            n = inout(reg) n => _,
            out = in(reg) lanes.as_mut_ptr(),
            out("q0") _, out("q1") _, out("q8") _,
            options(nostack),
        );
        lanes[0] + lanes[1] + lanes[2] + lanes[3]
    }
}

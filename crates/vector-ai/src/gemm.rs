//! Float matrix products over weights packed into column panels, for transformer layers:
//! `out[m][n] = a[m][k] · b[n][k]ᵀ`, with `b` held as half or single floats.

use std::ops::Range;

use crate::q4::half;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

/// Rows of `b` in a panel, side by side for each of the `k` inputs.
pub const PANEL: usize = 32;

enum Data {
    F16(Vec<u16>),
    F32(Vec<f32>),
}

/// A `[n][k]` matrix regrouped so that `b[p * PANEL + j][k]` sits at `(p * k_len + k) * PANEL + j`.
pub struct Panels {
    n: usize,
    k: usize,
    data: Data,
}

fn regroup<T: Copy + Default>(out: &mut Vec<T>, n: usize, k: usize, at: impl Fn(usize, usize) -> T) {
    out.clear();
    out.resize(n.div_ceil(PANEL) * k * PANEL, T::default());
    for (p, panel) in out.chunks_exact_mut(k.max(1) * PANEL).enumerate() {
        let rows = (n - p * PANEL).min(PANEL);
        for (kk, line) in panel.chunks_exact_mut(PANEL).enumerate() {
            for (j, slot) in line[..rows].iter_mut().enumerate() {
                *slot = at(p * PANEL + j, kk);
            }
        }
    }
}

impl Panels {
    /// From row-major half floats.
    pub fn f16(rows: &[u16], n: usize, k: usize) -> Panels {
        assert_eq!(rows.len(), n * k);
        let mut data = Vec::new();
        regroup(&mut data, n, k, |r, c| rows[r * k + c]);
        Panels { n, k, data: Data::F16(data) }
    }

    /// From row-major floats.
    pub fn f32(rows: &[f32], n: usize, k: usize) -> Panels {
        assert_eq!(rows.len(), n * k);
        let mut out = Panels::empty();
        out.refill(n, k, |r, c| rows[r * k + c]);
        out
    }

    /// A single-float matrix to [`refill`](Self::refill), reusing its memory.
    pub fn empty() -> Panels {
        Panels { n: 0, k: 0, data: Data::F32(Vec::new()) }
    }

    /// Replaces the contents with the `[n][k]` floats `at(row, column)` gives.
    pub fn refill(&mut self, n: usize, k: usize, at: impl Fn(usize, usize) -> f32) {
        (self.n, self.k) = (n, k);
        match &mut self.data {
            Data::F32(v) => regroup(v, n, k, at),
            Data::F16(_) => {
                let mut v = Vec::new();
                regroup(&mut v, n, k, at);
                self.data = Data::F32(v);
            }
        }
    }

    pub fn n(&self) -> usize {
        self.n
    }

    pub fn k(&self) -> usize {
        self.k
    }

    pub fn panels(&self) -> usize {
        self.n.div_ceil(PANEL)
    }

    /// Bytes the weights occupy.
    pub fn bytes(&self) -> usize {
        match &self.data {
            Data::F16(v) => v.len() * 2,
            Data::F32(v) => v.len() * 4,
        }
    }

    /// Row `r` as floats.
    pub fn row_into(&self, r: usize, out: &mut [f32]) {
        assert!(r < self.n && out.len() == self.k);
        let (p, j) = (r / PANEL, r % PANEL);
        for (kk, slot) in out.iter_mut().enumerate() {
            let at = (p * self.k + kk) * PANEL + j;
            *slot = match &self.data {
                Data::F16(v) => half(v[at]),
                Data::F32(v) => v[at],
            };
        }
    }

    fn raw(&self) -> (bool, *const u8, usize) {
        match &self.data {
            Data::F16(v) => (true, v.as_ptr().cast(), self.k * PANEL * 2),
            Data::F32(v) => (false, v.as_ptr().cast(), self.k * PANEL * 4),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Isa {
    Avx512,
    Avx2,
    Neon,
    Plain,
}

impl Isa {
    pub fn best() -> Isa {
        static BEST: std::sync::OnceLock<Isa> = std::sync::OnceLock::new();
        *BEST.get_or_init(|| {
            #[cfg(target_arch = "x86_64")]
            {
                use std::arch::is_x86_feature_detected as has;
                if has!("avx512f") && has!("avx2") && has!("fma") && has!("f16c") {
                    return Isa::Avx512;
                }
                if crate::cpu::avx2_fma() && has!("f16c") {
                    return Isa::Avx2;
                }
            }
            if cfg!(target_arch = "aarch64") { Isa::Neon } else { Isa::Plain }
        })
    }
}

/// One call of a kernel: `rows` rows of `a` against `count` panels from `b`.
#[derive(Clone, Copy)]
struct Job {
    k: usize,
    a: *const f32,
    lda: usize,
    b: *const u8,
    panel: usize,
    out: *mut f32,
    ldc: usize,
    /// Columns of the last panel that exist.
    last: usize,
}

/// Writes the finished sums, dropping the columns past the matrix's end.
#[inline(always)]
unsafe fn store<const R: usize, const P: usize>(job: &Job, sums: &[[[f32; PANEL]; P]; R]) {
    for (r, row) in sums.iter().enumerate() {
        for (p, block) in row.iter().enumerate() {
            let cols = if p + 1 == P { job.last } else { PANEL };
            // SAFETY: the caller sized `out` for `rows` rows of the matrix's width.
            unsafe {
                let to = job.out.add(r * job.ldc + p * PANEL);
                // A copy of fixed size stays in registers; one by length calls out.
                if cols == PANEL {
                    std::ptr::copy_nonoverlapping(block.as_ptr(), to, PANEL);
                } else {
                    std::ptr::copy_nonoverlapping(block.as_ptr(), to, cols);
                }
            }
        }
    }
}

#[cfg_attr(all(target_arch = "wasm32", target_feature = "simd128"), allow(dead_code))]
unsafe fn plain<const HALF: bool, const R: usize, const P: usize>(job: &Job) {
    let mut sums = [[[0f32; PANEL]; P]; R];
    unsafe {
        for kk in 0..job.k {
            for p in 0..P {
                let at = job.b.add(p * job.panel);
                let mut w = [0f32; PANEL];
                if HALF {
                    let from = at.cast::<u16>().add(kk * PANEL);
                    for (j, w) in w.iter_mut().enumerate() {
                        *w = half(*from.add(j));
                    }
                } else {
                    std::ptr::copy_nonoverlapping(at.cast::<f32>().add(kk * PANEL), w.as_mut_ptr(), PANEL);
                }
                for (r, sums) in sums.iter_mut().enumerate() {
                    let x = *job.a.add(r * job.lda + kk);
                    for (s, w) in sums[p].iter_mut().zip(&w) {
                        *s += x * w;
                    }
                }
            }
        }
        store(job, &sums);
    }
}

/// [`plain`] over 128-bit SIMD, half a panel at a time so its sums stay in registers.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn simd128<const HALF: bool, const R: usize, const P: usize>(job: &Job) {
    use std::arch::wasm32::*;
    let mut sums = [[[0f32; PANEL]; P]; R];
    unsafe {
        for p in 0..P {
            let at = job.b.add(p * job.panel);
            for from in [0, PANEL / 2] {
                let mut acc = [[f32x4_splat(0.0); 4]; R];
                for kk in 0..job.k {
                    let w: [v128; 4] = if HALF {
                        let halves = at.cast::<u16>().add(kk * PANEL + from);
                        let (a, b) = (crate::wasm::load_halves(halves), crate::wasm::load_halves(halves.add(8)));
                        [a[0], a[1], b[0], b[1]]
                    } else {
                        let floats = at.cast::<f32>().add(kk * PANEL + from);
                        std::array::from_fn(|j| v128_load(floats.add(j * 4).cast()))
                    };
                    for (r, acc) in acc.iter_mut().enumerate() {
                        let x = f32x4_splat(*job.a.add(r * job.lda + kk));
                        for (s, w) in acc.iter_mut().zip(w) {
                            *s = f32x4_add(*s, f32x4_mul(x, w));
                        }
                    }
                }
                for (sums, acc) in sums.iter_mut().zip(acc) {
                    for (j, s) in acc.into_iter().enumerate() {
                        v128_store(sums[p].as_mut_ptr().add(from + j * 4).cast(), s);
                    }
                }
            }
        }
        store(job, &sums);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma,f16c")]
unsafe fn avx2<const HALF: bool, const R: usize, const P: usize>(job: &Job) {
    unsafe {
        let mut acc = [[[_mm256_setzero_ps(); 4]; P]; R];
        for kk in 0..job.k {
            for p in 0..P {
                let w: [__m256; 4] = if HALF {
                    let from = job.b.add(p * job.panel).cast::<u16>().add(kk * PANEL);
                    std::array::from_fn(|q| _mm256_cvtph_ps(_mm_loadu_si128(from.add(q * 8).cast())))
                } else {
                    let from = job.b.add(p * job.panel).cast::<f32>().add(kk * PANEL);
                    std::array::from_fn(|q| _mm256_loadu_ps(from.add(q * 8)))
                };
                for (r, acc) in acc.iter_mut().enumerate() {
                    let x = _mm256_set1_ps(*job.a.add(r * job.lda + kk));
                    for (s, w) in acc[p].iter_mut().zip(w) {
                        *s = _mm256_fmadd_ps(x, w, *s);
                    }
                }
            }
        }
        let mut sums = [[[0f32; PANEL]; P]; R];
        for (sums, acc) in sums.iter_mut().zip(&acc) {
            for (sums, acc) in sums.iter_mut().zip(acc) {
                for (q, s) in acc.iter().enumerate() {
                    _mm256_storeu_ps(sums.as_mut_ptr().add(q * 8), *s);
                }
            }
        }
        store(job, &sums);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f,avx2,fma,f16c")]
unsafe fn avx512<const HALF: bool, const R: usize, const P: usize>(job: &Job) {
    unsafe {
        let mut acc = [[[_mm512_setzero_ps(); 2]; P]; R];
        for kk in 0..job.k {
            for p in 0..P {
                let w: [__m512; 2] = if HALF {
                    let from = job.b.add(p * job.panel).cast::<u16>().add(kk * PANEL);
                    std::array::from_fn(|q| _mm512_cvtph_ps(_mm256_loadu_si256(from.add(q * 16).cast())))
                } else {
                    let from = job.b.add(p * job.panel).cast::<f32>().add(kk * PANEL);
                    std::array::from_fn(|q| _mm512_loadu_ps(from.add(q * 16)))
                };
                for (r, acc) in acc.iter_mut().enumerate() {
                    let x = _mm512_set1_ps(*job.a.add(r * job.lda + kk));
                    for (s, w) in acc[p].iter_mut().zip(w) {
                        *s = _mm512_fmadd_ps(x, w, *s);
                    }
                }
            }
        }
        let mut sums = [[[0f32; PANEL]; P]; R];
        for (sums, acc) in sums.iter_mut().zip(&acc) {
            for (sums, acc) in sums.iter_mut().zip(acc) {
                for (q, s) in acc.iter().enumerate() {
                    _mm512_storeu_ps(sums.as_mut_ptr().add(q * 16), *s);
                }
            }
        }
        store(job, &sums);
    }
}

/// Eight half floats widened, by the conversion every aarch64 has.
#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn widen8(from: *const u16) -> [std::arch::aarch64::float32x4_t; 2] {
    use std::arch::aarch64::*;
    let (low, high): (float32x4_t, float32x4_t);
    // SAFETY: the caller hands eight readable values, and the instructions touch only registers.
    unsafe {
        std::arch::asm!(
            "fcvtl {low:v}.4s, {halves:v}.4h",
            "fcvtl2 {high:v}.4s, {halves:v}.8h",
            halves = in(vreg) vld1q_u16(from),
            low = out(vreg) low,
            high = out(vreg) high,
            options(pure, nomem, nostack),
        );
    }
    [low, high]
}

#[cfg(target_arch = "aarch64")]
unsafe fn neon<const HALF: bool, const R: usize, const P: usize>(job: &Job) {
    use std::arch::aarch64::*;
    unsafe {
        let mut acc = [[[vdupq_n_f32(0.0); 8]; P]; R];
        for kk in 0..job.k {
            for p in 0..P {
                let w: [float32x4_t; 8] = if HALF {
                    let from = job.b.add(p * job.panel).cast::<u16>().add(kk * PANEL);
                    let pairs: [[float32x4_t; 2]; 4] = std::array::from_fn(|q| widen8(from.add(q * 8)));
                    std::array::from_fn(|i| pairs[i / 2][i % 2])
                } else {
                    let from = job.b.add(p * job.panel).cast::<f32>().add(kk * PANEL);
                    std::array::from_fn(|q| vld1q_f32(from.add(q * 4)))
                };
                for (r, acc) in acc.iter_mut().enumerate() {
                    let x = vdupq_n_f32(*job.a.add(r * job.lda + kk));
                    for (s, w) in acc[p].iter_mut().zip(w) {
                        *s = vfmaq_f32(*s, x, w);
                    }
                }
            }
        }
        let mut sums = [[[0f32; PANEL]; P]; R];
        for (sums, acc) in sums.iter_mut().zip(&acc) {
            for (sums, acc) in sums.iter_mut().zip(acc) {
                for (q, s) in acc.iter().enumerate() {
                    vst1q_f32(sums.as_mut_ptr().add(q * 4), *s);
                }
            }
        }
        store(job, &sums);
    }
}

macro_rules! shapes {
    ($f:ident, $half:expr, $job:expr, $rows:expr, $count:expr) => {
        match ($rows, $count, $half) {
            (1, 1, true) => $f::<true, 1, 1>($job),
            (1, 2, true) => $f::<true, 1, 2>($job),
            (1, 3, true) => $f::<true, 1, 3>($job),
            (2, 1, true) => $f::<true, 2, 1>($job),
            (3, 1, true) => $f::<true, 3, 1>($job),
            (4, 1, true) => $f::<true, 4, 1>($job),
            (5, 1, true) => $f::<true, 5, 1>($job),
            (6, 1, true) => $f::<true, 6, 1>($job),
            (7, 1, true) => $f::<true, 7, 1>($job),
            (8, 1, true) => $f::<true, 8, 1>($job),
            (1, 1, false) => $f::<false, 1, 1>($job),
            (1, 2, false) => $f::<false, 1, 2>($job),
            (1, 3, false) => $f::<false, 1, 3>($job),
            (2, 1, false) => $f::<false, 2, 1>($job),
            (3, 1, false) => $f::<false, 3, 1>($job),
            (4, 1, false) => $f::<false, 4, 1>($job),
            (5, 1, false) => $f::<false, 5, 1>($job),
            (6, 1, false) => $f::<false, 6, 1>($job),
            (7, 1, false) => $f::<false, 7, 1>($job),
            (8, 1, false) => $f::<false, 8, 1>($job),
            _ => unreachable!("no kernel of that shape"),
        }
    };
}

impl Isa {
    /// Rows a full block takes: as many as its sums have registers for.
    fn rows(self) -> usize {
        match self {
            Isa::Avx512 => 8,
            Isa::Avx2 | Isa::Neon => 3,
            Isa::Plain => 2,
        }
    }

    unsafe fn run(self, job: &Job, half: bool, rows: usize, count: usize) {
        unsafe {
            match self {
                #[cfg(target_arch = "x86_64")]
                Isa::Avx512 => shapes!(avx512, half, job, rows, count),
                #[cfg(target_arch = "x86_64")]
                Isa::Avx2 => shapes!(avx2, half, job, rows, count),
                #[cfg(target_arch = "aarch64")]
                Isa::Neon => shapes!(neon, half, job, rows, count),
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                _ => shapes!(simd128, half, job, rows, count),
                #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
                _ => shapes!(plain, half, job, rows, count),
            }
        }
    }
}

/// Writes columns of panels `panels` of rows `rows` of the product: `out[r * ldc + c]`.
///
/// # Safety
/// `a` holds `rows.end` rows of `b.k()` floats `lda` apart, `out` holds `rows.end` rows of `b.n()`
/// floats `ldc` apart, and no one else touches the part written while this runs.
pub unsafe fn mul_raw(isa: Isa, out: *mut f32, ldc: usize, a: *const f32, lda: usize, rows: Range<usize>, b: &Panels, panels: Range<usize>) {
    if b.k == 0 || rows.is_empty() {
        return;
    }
    let (half, data, panel) = b.raw();
    let full = isa.rows();
    // A few rows leave registers over: take several panels at once, or the sums wait on each other.
    let wide = if rows.len() == 1 { 3 } else { 1 };
    let mut p = panels.start;
    while p < panels.end {
        let count = wide.min(panels.end - p);
        let last = (b.n - (p + count - 1) * PANEL).min(PANEL);
        let mut r = rows.start;
        while r < rows.end {
            let take = full.min(rows.end - r);
            // SAFETY: the caller's promise covers this block.
            unsafe {
                let job = Job { k: b.k, a: a.add(r * lda), lda, b: data.add(p * panel), panel, out: out.add(r * ldc + p * PANEL), ldc, last };
                isa.run(&job, half, take, count);
            }
            r += take;
        }
        p += count;
    }
}

struct Shared(*mut f32);
// SAFETY: each job writes its own part.
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

impl Shared {
    fn get(&self) -> *mut f32 {
        self.0
    }
}

/// `out[m][b.n()] = a[m][b.k()] · bᵀ`, split across `threads` of the shared pool.
pub fn mul(out: &mut [f32], a: &[f32], m: usize, b: &Panels, threads: usize) {
    let (n, k) = (b.n, b.k);
    assert!(a.len() >= m * k && out.len() >= m * n);
    let isa = Isa::best();
    // Small products cost less than handing them out.
    let work = m * n * k;
    let threads = if work < 1 << 18 { 1 } else { threads.max(1) };
    let panels = b.panels();
    // SAFETY (both branches): the asserts size the buffers, and the ranges don't overlap.
    if threads == 1 {
        unsafe { mul_raw(isa, out.as_mut_ptr(), n, a.as_ptr(), k, 0..m, b, 0..panels) };
        return;
    }
    let out = Shared(out.as_mut_ptr());
    let pool = crate::pool::shared();
    let by_rows = panels < threads * 2 && m >= threads * isa.rows();
    let total = if by_rows { m } else { panels };
    let jobs = (threads * 2).min(total);
    let a = &a[..m * k];
    pool.run(jobs, |i| {
        let part = total * i / jobs..total * (i + 1) / jobs;
        let (rows, cols) = if by_rows { (part, 0..panels) } else { (0..m, part) };
        unsafe { mul_raw(isa, out.get(), n, a.as_ptr(), k, rows, b, cols) };
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(len: usize, seed: u32) -> Vec<f32> {
        let mut x = seed.max(1);
        (0..len)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x % 2001) as f32 / 1000.0 - 1.0
            })
            .collect()
    }

    #[test]
    fn every_kernel_agrees_with_the_definition() {
        let isas = [Isa::Plain, Isa::best()];
        for (m, n, k) in [(1, 1, 1), (1, 95, 7), (1, 200, 64), (2, 33, 5), (3, 32, 9), (7, 130, 16), (19, 51, 3), (24, 64, 64)] {
            let a = noise(m * k, 7);
            let b = noise(n * k, 11);
            let want: Vec<f32> =
                (0..m * n).map(|i| (0..k).map(|kk| a[i / n * k + kk] * b[i % n * k + kk]).sum()).collect();
            let packed = Panels::f32(&b, n, k);
            let halves: Vec<u16> = b.iter().map(|&v| to_half(v)).collect();
            let packed_half = Panels::f16(&halves, n, k);
            for isa in isas {
                for (panels, tolerance) in [(&packed, 1e-4), (&packed_half, 0.05)] {
                    let mut out = vec![f32::NAN; m * n];
                    unsafe { mul_raw(isa, out.as_mut_ptr(), n, a.as_ptr(), k, 0..m, panels, 0..panels.panels()) };
                    for (i, (got, want)) in out.iter().zip(&want).enumerate() {
                        assert!((got - want).abs() <= tolerance, "{isa:?} {m}x{n}x{k} at {i}: {got} vs {want}");
                    }
                }
            }
            let mut out = vec![0.0; m * n];
            mul(&mut out, &a, m, &packed, 4);
            assert!(out.iter().zip(&want).all(|(got, want)| (got - want).abs() <= 1e-4));
        }
    }

    fn to_half(v: f32) -> u16 {
        crate::q4::to_half(v)
    }
}

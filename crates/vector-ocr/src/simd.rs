//! Hand-written vector kernels, one source file, a backend per architecture.
//!
//! The kernels are written once against a four-lane vector type (`v::V`) and
//! a module of intrinsics (`mod v`), of which there are three: NEON for
//! aarch64, SSE2 for x86_64 (every x86_64 CPU has SSE2, so there is nothing
//! to detect), and a plain four-float struct for everything else (WASM,
//! 32-bit x86, riscv). The scalar backend is the reference: it executes the
//! identical sequence of operations, so the three must agree to the bit.
//!
//! Bit-exactness is a hard requirement here, because it is what lets the test
//! suite prove the optimisation did not touch accuracy. Two rules follow:
//!
//!   * no fused multiply-add. `a * b + c` must round the product before it
//!     adds, exactly as the scalar code does. Rust does not set the LLVM
//!     `contract` flag, so writing `add(mul(..), ..)` stays two instructions
//!     even on aarch64, where `fmla` would be free.
//!   * no reassociation. A conv's sum over input channels and kernel taps is
//!     accumulated in the same order as before (channel, then row, then
//!     column), so each output element sees the same sequence of roundings.
//!     That is why the vectorisation runs across four *adjacent output
//!     columns* — four independent sums, each sequential — and never across
//!     the reduction itself.
//!
//! The arithmetic that is not exactly reproducible (`exp`, reductions) is
//! deliberately left scalar; the ops that matter (conv, the elementwise
//! multiply of a squeeze-and-excite gate, axpy in the matrix multiplies) are
//! all exact.

// ---------------------------------------------------------------- backends

#[cfg(target_arch = "aarch64")]
mod v {
    use core::arch::aarch64::*;
    pub const LANES: usize = 4;
    pub type V = float32x4_t;

    #[inline(always)]
    pub unsafe fn ld(p: *const f32) -> V {
        unsafe { vld1q_f32(p) }
    }
    #[inline(always)]
    pub unsafe fn st(p: *mut f32, a: V) {
        unsafe { vst1q_f32(p, a) }
    }
    #[inline(always)]
    pub fn splat(a: f32) -> V {
        unsafe { vdupq_n_f32(a) }
    }
    #[inline(always)]
    pub fn add(a: V, b: V) -> V {
        unsafe { vaddq_f32(a, b) }
    }
    #[inline(always)]
    pub fn sub(a: V, b: V) -> V {
        unsafe { vsubq_f32(a, b) }
    }
    #[inline(always)]
    pub fn mul(a: V, b: V) -> V {
        unsafe { vmulq_f32(a, b) }
    }
    #[inline(always)]
    pub fn div(a: V, b: V) -> V {
        unsafe { vdivq_f32(a, b) }
    }
    #[inline(always)]
    pub fn sqrt(a: V) -> V {
        unsafe { vsqrtq_f32(a) }
    }
    /// `f32::max`/`min` semantics: a NaN operand yields the other one, which
    /// is what the NaN-suppressing forms do.
    #[inline(always)]
    pub fn max(a: V, b: V) -> V {
        unsafe { vmaxnmq_f32(a, b) }
    }
    #[inline(always)]
    pub fn min(a: V, b: V) -> V {
        unsafe { vminnmq_f32(a, b) }
    }
    /// `a * b + c`. Without the `fma` feature this is two instructions and
    /// rounds the product first; with it, one `fmla`, which does not.
    #[cfg(feature = "fma")]
    #[inline(always)]
    pub fn madd(a: V, b: V, c: V) -> V {
        unsafe { vfmaq_f32(c, a, b) }
    }
    #[cfg(not(feature = "fma"))]
    #[inline(always)]
    pub fn madd(a: V, b: V, c: V) -> V {
        add(mul(a, b), c)
    }
}

#[cfg(target_arch = "x86_64")]
mod v {
    use core::arch::x86_64::*;
    pub const LANES: usize = 4;
    pub type V = __m128;

    #[inline(always)]
    pub unsafe fn ld(p: *const f32) -> V {
        unsafe { _mm_loadu_ps(p) }
    }
    #[inline(always)]
    pub unsafe fn st(p: *mut f32, a: V) {
        unsafe { _mm_storeu_ps(p, a) }
    }
    #[inline(always)]
    pub fn splat(a: f32) -> V {
        unsafe { _mm_set1_ps(a) }
    }
    #[inline(always)]
    pub fn add(a: V, b: V) -> V {
        unsafe { _mm_add_ps(a, b) }
    }
    #[inline(always)]
    pub fn sub(a: V, b: V) -> V {
        unsafe { _mm_sub_ps(a, b) }
    }
    #[inline(always)]
    pub fn mul(a: V, b: V) -> V {
        unsafe { _mm_mul_ps(a, b) }
    }
    #[inline(always)]
    pub fn div(a: V, b: V) -> V {
        unsafe { _mm_div_ps(a, b) }
    }
    #[inline(always)]
    pub fn sqrt(a: V) -> V {
        unsafe { _mm_sqrt_ps(a) }
    }
    /// `max_ps` returns the second operand when either input is NaN, so
    /// `max(x, 0.0)` gives 0.0 for a NaN — the same as `f32::max`.
    #[inline(always)]
    pub fn max(a: V, b: V) -> V {
        unsafe { _mm_max_ps(a, b) }
    }
    #[inline(always)]
    pub fn min(a: V, b: V) -> V {
        unsafe { _mm_min_ps(a, b) }
    }
    /// `a * b + c`, two instructions: `_mm_fmadd_ps` needs the `fma` target
    /// feature (a runtime detect and a `#[target_feature]` wrapper), and
    /// there is no machine here that can execute it to check it against.
    #[inline(always)]
    pub fn madd(a: V, b: V, c: V) -> V {
        add(mul(a, b), c)
    }
}

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod v {
    use core::arch::wasm32::*;
    pub const LANES: usize = 4;
    pub type V = v128;

    #[inline(always)]
    pub unsafe fn ld(p: *const f32) -> V {
        unsafe { v128_load(p as *const v128) }
    }
    #[inline(always)]
    pub unsafe fn st(p: *mut f32, a: V) {
        unsafe { v128_store(p as *mut v128, a) }
    }
    #[inline(always)]
    pub fn splat(a: f32) -> V {
        f32x4_splat(a)
    }
    #[inline(always)]
    pub fn add(a: V, b: V) -> V {
        f32x4_add(a, b)
    }
    #[inline(always)]
    pub fn sub(a: V, b: V) -> V {
        f32x4_sub(a, b)
    }
    #[inline(always)]
    pub fn mul(a: V, b: V) -> V {
        f32x4_mul(a, b)
    }
    #[inline(always)]
    pub fn div(a: V, b: V) -> V {
        f32x4_div(a, b)
    }
    #[inline(always)]
    pub fn sqrt(a: V) -> V {
        f32x4_sqrt(a)
    }
    /// The pseudo forms compare and pick, so a NaN gives the second operand like `_mm_max_ps`.
    #[inline(always)]
    pub fn max(a: V, b: V) -> V {
        f32x4_pmax(b, a)
    }
    #[inline(always)]
    pub fn min(a: V, b: V) -> V {
        f32x4_pmin(b, a)
    }
    /// Two instructions, rounding the product first, as the scalar reference does.
    #[inline(always)]
    pub fn madd(a: V, b: V, c: V) -> V {
        add(mul(a, b), c)
    }
}

#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64", all(target_arch = "wasm32", target_feature = "simd128"))))]
mod v {
    /// The fallback: same four operations, done one at a time. It exists so
    /// that WASM and 32-bit targets compile, and so that the test suite has a
    /// second implementation to compare the SIMD ones against.
    #[derive(Clone, Copy)]
    pub struct V([f32; 4]);
    pub const LANES: usize = 4;

    #[inline(always)]
    pub unsafe fn ld(p: *const f32) -> V {
        unsafe { V([*p, *p.add(1), *p.add(2), *p.add(3)]) }
    }
    #[inline(always)]
    pub unsafe fn st(p: *mut f32, a: V) {
        unsafe {
            *p = a.0[0];
            *p.add(1) = a.0[1];
            *p.add(2) = a.0[2];
            *p.add(3) = a.0[3];
        }
    }
    #[inline(always)]
    pub fn splat(a: f32) -> V {
        V([a; 4])
    }
    #[inline(always)]
    pub fn zip(a: V, b: V, f: impl Fn(f32, f32) -> f32) -> V {
        V([f(a.0[0], b.0[0]), f(a.0[1], b.0[1]), f(a.0[2], b.0[2]), f(a.0[3], b.0[3])])
    }
    #[inline(always)]
    pub fn add(a: V, b: V) -> V {
        zip(a, b, |x, y| x + y)
    }
    #[inline(always)]
    pub fn sub(a: V, b: V) -> V {
        zip(a, b, |x, y| x - y)
    }
    #[inline(always)]
    pub fn mul(a: V, b: V) -> V {
        zip(a, b, |x, y| x * y)
    }
    #[inline(always)]
    pub fn div(a: V, b: V) -> V {
        zip(a, b, |x, y| x / y)
    }
    #[inline(always)]
    pub fn sqrt(a: V) -> V {
        zip(a, a, |x, _| x.sqrt())
    }
    #[inline(always)]
    pub fn max(a: V, b: V) -> V {
        zip(a, b, f32::max)
    }
    #[inline(always)]
    pub fn min(a: V, b: V) -> V {
        zip(a, b, f32::min)
    }
    /// Always two operations: this backend has no fused instruction to reach
    /// for (and no libm `fma`), so the `fma` feature is a no-op on targets
    /// that fall back to it — WASM among them.
    #[inline(always)]
    pub fn madd(a: V, b: V, c: V) -> V {
        add(mul(a, b), c)
    }
}

pub use v::LANES;

/// Output columns the convolution's padded rows allow for beyond the data: the widest vector any
/// backend loads.
#[cfg(target_arch = "x86_64")]
pub const PAD_LANES: usize = 8;
#[cfg(not(target_arch = "x86_64"))]
pub const PAD_LANES: usize = v::LANES;

/// The four operations the hot kernels need, over a vector of any width. The kernels are written
/// once against this and instantiated per backend; the AVX2 one only inside a function that
/// enables the feature, so nothing here runs on a CPU without it.
trait Be {
    type V: Copy;
    const LANES: usize;
    unsafe fn ld(p: *const f32) -> Self::V;
    unsafe fn st(p: *mut f32, a: Self::V);
    fn splat(a: f32) -> Self::V;
    fn madd(a: Self::V, b: Self::V, c: Self::V) -> Self::V;
    fn mul(a: Self::V, b: Self::V) -> Self::V;
    fn add(a: Self::V, b: Self::V) -> Self::V;
}

/// The baseline backend: NEON on aarch64, SSE2 on x86_64, scalar elsewhere.
struct B4;

impl Be for B4 {
    type V = v::V;
    const LANES: usize = v::LANES;
    #[inline(always)]
    unsafe fn ld(p: *const f32) -> v::V {
        unsafe { v::ld(p) }
    }
    #[inline(always)]
    unsafe fn st(p: *mut f32, a: v::V) {
        unsafe { v::st(p, a) }
    }
    #[inline(always)]
    fn splat(a: f32) -> v::V {
        v::splat(a)
    }
    #[inline(always)]
    fn madd(a: v::V, b: v::V, c: v::V) -> v::V {
        v::madd(a, b, c)
    }
    #[inline(always)]
    fn mul(a: v::V, b: v::V) -> v::V {
        v::mul(a, b)
    }
    #[inline(always)]
    fn add(a: v::V, b: v::V) -> v::V {
        v::add(a, b)
    }
}

/// Eight lanes with fused multiply-add, used where the CPU reports AVX2 and FMA.
#[cfg(target_arch = "x86_64")]
struct B8;

#[cfg(target_arch = "x86_64")]
impl Be for B8 {
    type V = core::arch::x86_64::__m256;
    const LANES: usize = 8;
    #[inline(always)]
    unsafe fn ld(p: *const f32) -> Self::V {
        unsafe { core::arch::x86_64::_mm256_loadu_ps(p) }
    }
    #[inline(always)]
    unsafe fn st(p: *mut f32, a: Self::V) {
        unsafe { core::arch::x86_64::_mm256_storeu_ps(p, a) }
    }
    #[inline(always)]
    fn splat(a: f32) -> Self::V {
        unsafe { core::arch::x86_64::_mm256_set1_ps(a) }
    }
    #[inline(always)]
    fn mul(a: Self::V, b: Self::V) -> Self::V {
        unsafe { core::arch::x86_64::_mm256_mul_ps(a, b) }
    }
    #[inline(always)]
    fn add(a: Self::V, b: Self::V) -> Self::V {
        unsafe { core::arch::x86_64::_mm256_add_ps(a, b) }
    }
    #[inline(always)]
    fn madd(a: Self::V, b: Self::V, c: Self::V) -> Self::V {
        use core::arch::x86_64::*;
        // Two instructions without the `fma` feature, so the scalar reference still matches to the bit.
        #[cfg(feature = "fma")]
        unsafe {
            _mm256_fmadd_ps(a, b, c)
        }
        #[cfg(not(feature = "fma"))]
        unsafe {
            _mm256_add_ps(_mm256_mul_ps(a, b), c)
        }
    }
}

/// Sixteen lanes, for the convolution kernels.
#[cfg(target_arch = "x86_64")]
struct B16;

#[cfg(target_arch = "x86_64")]
impl Be for B16 {
    type V = core::arch::x86_64::__m512;
    const LANES: usize = 16;
    #[inline(always)]
    unsafe fn ld(p: *const f32) -> Self::V {
        unsafe { core::arch::x86_64::_mm512_loadu_ps(p) }
    }
    #[inline(always)]
    unsafe fn st(p: *mut f32, a: Self::V) {
        unsafe { core::arch::x86_64::_mm512_storeu_ps(p, a) }
    }
    #[inline(always)]
    fn splat(a: f32) -> Self::V {
        unsafe { core::arch::x86_64::_mm512_set1_ps(a) }
    }
    #[inline(always)]
    fn mul(a: Self::V, b: Self::V) -> Self::V {
        unsafe { core::arch::x86_64::_mm512_mul_ps(a, b) }
    }
    #[inline(always)]
    fn add(a: Self::V, b: Self::V) -> Self::V {
        unsafe { core::arch::x86_64::_mm512_add_ps(a, b) }
    }
    #[inline(always)]
    fn madd(a: Self::V, b: Self::V, c: Self::V) -> Self::V {
        use core::arch::x86_64::*;
        #[cfg(feature = "fma")]
        unsafe {
            _mm512_fmadd_ps(a, b, c)
        }
        #[cfg(not(feature = "fma"))]
        unsafe {
            _mm512_add_ps(_mm512_mul_ps(a, b), c)
        }
    }
}

#[cfg(target_arch = "x86_64")]
fn avx512() -> bool {
    static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *F.get_or_init(|| avx2() && vector_ai::cpu::avx512f())
}

/// Whether the AVX2 kernels may run: cached, as the check is on every kernel call.
#[cfg(target_arch = "x86_64")]
fn avx2() -> bool {
    static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *F.get_or_init(vector_ai::cpu::avx2_fma)
}

// ------------------------------------------------------------ small pieces

/// `y += a * x` — the inner loop of every convolution, and of the matmul.
#[inline]
pub fn saxpy(y: &mut [f32], a: f32, x: &[f32]) {
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        // SAFETY: the CPU reports AVX2 and FMA.
        return unsafe { saxpy_avx2(y, a, x) };
    }
    saxpy_g::<B4>(y, a, x, true);
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn saxpy_avx2(y: &mut [f32], a: f32, x: &[f32]) {
    let n = y.len().min(x.len());
    let done = saxpy_g::<B8>(&mut y[..n], a, &x[..n], false);
    saxpy_g::<B4>(&mut y[done..], a, &x[done..], true);
}

/// Vector steps of `B`; returns how many elements it covered. The scalar tail only when asked.
#[inline(always)]
fn saxpy_g<B: Be>(y: &mut [f32], a: f32, x: &[f32], tail: bool) -> usize {
    let n = y.len().min(x.len());
    let (yp, xp) = (y.as_mut_ptr(), x.as_ptr());
    let va = B::splat(a);
    let lanes = B::LANES;
    let mut i = 0;
    while i + 4 * lanes <= n {
        unsafe {
            for k in 0..4 {
                let p = yp.add(i + k * lanes);
                B::st(p, B::madd(va, B::ld(xp.add(i + k * lanes)), B::ld(p)));
            }
        }
        i += 4 * lanes;
    }
    while i + lanes <= n {
        unsafe {
            let p = yp.add(i);
            B::st(p, B::madd(va, B::ld(xp.add(i)), B::ld(p)));
        }
        i += lanes;
    }
    if tail {
        while i < n {
            y[i] += a * x[i];
            i += 1;
        }
    }
    i
}

/// `o = f(x, y)` over whole slices — the Add/Sub/Mul/Div of two tensors of
/// the same shape. `fv` is the vector form, `fs` the scalar one for the tail.
#[inline]
pub fn map2<VF, SF>(o: &mut [f32], x: &[f32], y: &[f32], fv: VF, fs: SF)
where
    VF: Fn(v::V, v::V) -> v::V,
    SF: Fn(f32, f32) -> f32,
{
    let n = o.len().min(x.len()).min(y.len());
    let (op, xp, yp) = (o.as_mut_ptr(), x.as_ptr(), y.as_ptr());
    let mut i = 0;
    while i + LANES <= n {
        unsafe {
            v::st(op.add(i), fv(v::ld(xp.add(i)), v::ld(yp.add(i))));
        }
        i += LANES;
    }
    while i < n {
        o[i] = fs(x[i], y[i]);
        i += 1;
    }
}

/// `o = f(x, c)` for one scalar `c` — the squeeze-and-excite gate, which is a
/// `[1, C, 1, 1]` tensor multiplied into a `[1, C, H, W]` feature map.
#[inline]
pub fn map1c<VF, SF>(o: &mut [f32], x: &[f32], c: f32, fv: VF, fs: SF)
where
    VF: Fn(v::V, v::V) -> v::V,
    SF: Fn(f32, f32) -> f32,
{
    let n = o.len().min(x.len());
    let (op, xp) = (o.as_mut_ptr(), x.as_ptr());
    let vc = v::splat(c);
    let mut i = 0;
    while i + LANES <= n {
        unsafe {
            v::st(op.add(i), fv(v::ld(xp.add(i)), vc));
        }
        i += LANES;
    }
    while i < n {
        o[i] = fs(x[i], c);
        i += 1;
    }
}

/// `o = f(x)` — for the elementwise activations.
#[inline]
pub fn map1<VF, SF>(o: &mut [f32], x: &[f32], fv: VF, fs: SF)
where
    VF: Fn(v::V) -> v::V,
    SF: Fn(f32) -> f32,
{
    let n = o.len().min(x.len());
    let (op, xp) = (o.as_mut_ptr(), x.as_ptr());
    let mut i = 0;
    while i + LANES <= n {
        unsafe {
            v::st(op.add(i), fv(v::ld(xp.add(i))));
        }
        i += LANES;
    }
    while i < n {
        o[i] = fs(x[i]);
        i += 1;
    }
}

/// The four binary elementwise ops, dispatched once per call rather than per
/// element.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bin {
    Add,
    Sub,
    Mul,
    Div,
}

macro_rules! by_op {
    ($op:expr, $call:ident, $($arg:expr),*) => {
        match $op {
            Bin::Add => $call($($arg),*, v::add, |a: f32, b: f32| a + b),
            Bin::Sub => $call($($arg),*, v::sub, |a: f32, b: f32| a - b),
            Bin::Mul => $call($($arg),*, v::mul, |a: f32, b: f32| a * b),
            Bin::Div => $call($($arg),*, v::div, |a: f32, b: f32| a / b),
        }
    };
}

/// `o = x OP y`, elementwise, whole slices.
pub fn map2_op(o: &mut [f32], x: &[f32], y: &[f32], op: Bin) {
    by_op!(op, map2, o, x, y)
}

/// `a = a OP y`, elementwise, for an `a` nothing else reads.
pub fn map2_in(a: &mut [f32], y: &[f32], op: Bin) {
    let n = a.len().min(y.len());
    let (ap, yp) = (a.as_mut_ptr(), y.as_ptr());
    macro_rules! go {
        ($fv:expr, $fs:expr) => {{
            let mut i = 0;
            while i + LANES <= n {
                unsafe { v::st(ap.add(i), $fv(v::ld(ap.add(i)), v::ld(yp.add(i)))) };
                i += LANES;
            }
            while i < n {
                a[i] = $fs(a[i], y[i]);
                i += 1;
            }
        }};
    }
    match op {
        Bin::Add => go!(v::add, |p: f32, q: f32| p + q),
        Bin::Sub => go!(v::sub, |p: f32, q: f32| p - q),
        Bin::Mul => go!(v::mul, |p: f32, q: f32| p * q),
        Bin::Div => go!(v::div, |p: f32, q: f32| p / q),
    }
}

/// `o = x OP c`, elementwise against a scalar.
pub fn map1c_op(o: &mut [f32], x: &[f32], c: f32, op: Bin) {
    by_op!(op, map1c, o, x, c)
}

/// `o = c OP x`, elementwise against a scalar on the left.
pub fn mapc1_op(o: &mut [f32], x: &[f32], c: f32, op: Bin) {
    match op {
        Bin::Add => mapc1(o, x, c, v::add, |a: f32, b: f32| a + b),
        Bin::Sub => mapc1(o, x, c, v::sub, |a: f32, b: f32| a - b),
        Bin::Mul => mapc1(o, x, c, v::mul, |a: f32, b: f32| a * b),
        Bin::Div => mapc1(o, x, c, v::div, |a: f32, b: f32| a / b),
    }
}

#[inline]
fn mapc1<VF, SF>(o: &mut [f32], x: &[f32], c: f32, fv: VF, fs: SF)
where
    VF: Fn(v::V, v::V) -> v::V,
    SF: Fn(f32, f32) -> f32,
{
    let vc = v::splat(c);
    let n = o.len().min(x.len());
    let (op, xp) = (o.as_mut_ptr(), x.as_ptr());
    let mut i = 0;
    while i + LANES <= n {
        unsafe { v::st(op.add(i), fv(vc, v::ld(xp.add(i)))) };
        i += LANES;
    }
    while i < n {
        o[i] = fs(c, x[i]);
        i += 1;
    }
}

/// `o = sqrt(x)`.
pub fn sqrt_into(o: &mut [f32], x: &[f32]) {
    map1(o, x, v::sqrt, |a: f32| a.sqrt());
}

/// `o = max(x, 0)`.
pub fn relu_into(o: &mut [f32], x: &[f32]) {
    map1(o, x, |a| v::max(a, v::splat(0.0)), |a: f32| a.max(0.0));
}

/// Hard-swish in place: `v * clamp(v + 3, 0, 6) / 6`. The convolution
/// epilogue and the standalone HardSwish node are the same arithmetic.
#[inline]
pub fn hswish(o: &mut [f32]) {
    let fv = |a: v::V| {
        let t = v::min(v::max(v::add(a, v::splat(3.0)), v::splat(0.0)), v::splat(6.0));
        v::div(v::mul(a, t), v::splat(6.0))
    };
    let p = o.as_mut_ptr();
    let mut i = 0;
    while i + LANES <= o.len() {
        unsafe {
            v::st(p.add(i), fv(v::ld(p.add(i))));
        }
        i += LANES;
    }
    while i < o.len() {
        let a = o[i];
        o[i] = a * (a + 3.0).clamp(0.0, 6.0) / 6.0;
        i += 1;
    }
}

// ------------------------------------------------------------------- conv

/// Output-channel blocking for the 1x1 convolutions: four output planes are
/// accumulated together so that each input plane is read once for four
/// output channels instead of once per channel.
///
/// A 1x1 conv is a matrix multiply, `out[oc][p] = sum_ic w[oc][ic] * x[ic][p]`,
/// and on the two graphs here it is 78% of all the multiply-accumulates. Run
/// one output channel at a time and the streaming cost is three vector memory
/// operations per multiply (load x, load out, store out); four at a time, the
/// accumulators live in registers and only x is loaded.
pub const OCBLK: usize = 4;

/// Input channels a 1x1 tile accumulates before its partial sums are parked in the output.
const KC: usize = 64;

/// `o` = four consecutive output planes of a 1x1 convolution, already holding
/// their bias; `x` = the input planes the group reads; `w` = the four weight
/// rows. Flattened over the spatial axes: for a 1x1 kernel there are no rows
/// and columns, only a plane.
pub fn conv_1x1_block(
    o: &mut [f32],
    x: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    plane: usize,
) {
    conv_1x1_tile::<OCBLK, 3>(o, x, w, bias, cg, plane, 0, plane);
}

/// The same block restricted to plane positions `p0..p1`.
///
/// A 1x1 conv's plane is entirely independent per position, so the plane is
/// the second axis of parallelism when there are fewer channel blocks than
/// threads — the detector's first convolution is `m=8`, two blocks, on a
/// 168,960-element plane.
pub fn conv_1x1_block_range(
    o: &mut [f32],
    x: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    plane: usize,
    p0: usize,
    p1: usize,
) {
    conv_1x1_tile::<OCBLK, 3>(o, x, w, bias, cg, plane, p0, p1);
}

/// The micro-kernel: `OC` output channels by `PB` vectors of the plane,
/// accumulators in registers.
#[inline]
pub fn conv_1x1_tile<const OC: usize, const PB: usize>(
    o: &mut [f32],
    x: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    plane: usize,
    p0: usize,
    p1: usize,
) {
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        // SAFETY: the CPU reports AVX2 and FMA.
        return unsafe { tile_avx2::<OC, PB>(o, x, w, bias, cg, plane, p0, p1) };
    }
    tile_g::<B4, OC, PB>(o, x, w, bias, cg, plane, p0, p1, true);
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn tile_avx2<const OC: usize, const PB: usize>(
    o: &mut [f32],
    x: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    plane: usize,
    p0: usize,
    p1: usize,
) {
    let p = tile_g::<B8, OC, PB>(o, x, w, bias, cg, plane, p0, p1, false);
    tile_g::<B4, OC, PB>(o, x, w, bias, cg, plane, p, p1, true);
}

/// Returns where the vector steps stopped; the scalar tail runs only when asked.
#[inline(always)]
fn tile_g<B: Be, const OC: usize, const PB: usize>(
    o: &mut [f32],
    x: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    plane: usize,
    p0: usize,
    p1: usize,
    tail: bool,
) -> usize {
    let op = o.as_mut_ptr();
    let xp = x.as_ptr();
    let wp = w.as_ptr();
    let lanes = B::LANES;
    let step = PB * lanes;
    let mut p = p0;
    // The accumulators start at the bias, not at whatever is in `o`: the kernel never reads the
    // output before writing it, which is two thirds of the memory traffic of a large layer.
    let bv: [B::V; OC] = core::array::from_fn(|k| B::splat(bias[k]));
    while p + step <= p1 {
        let mut acc = [[B::splat(0.0); PB]; OC];
        // Input channels in chunks, so the rows one tile reads stay in the first-level cache; the
        // partial sums wait in the output between chunks.
        let mut ic0 = 0;
        while ic0 < cg {
            let ic1 = (ic0 + KC).min(cg);
            for k in 0..OC {
                for j in 0..PB {
                    acc[k][j] = if ic0 == 0 { bv[k] } else { unsafe { B::ld(op.add(k * plane + p + j * lanes)) } };
                }
            }
            for ic in ic0..ic1 {
                let xb = unsafe { xp.add(ic * plane + p) };
                for j in 0..PB {
                    let xv = unsafe { B::ld(xb.add(j * lanes)) };
                    for k in 0..OC {
                        let wv = B::splat(unsafe { *wp.add(k * cg + ic) });
                        acc[k][j] = B::madd(wv, xv, acc[k][j]);
                    }
                }
            }
            for k in 0..OC {
                for j in 0..PB {
                    unsafe { B::st(op.add(k * plane + p + j * lanes), acc[k][j]) };
                }
            }
            ic0 = ic1;
        }
        p += step;
    }
    while p + lanes <= p1 {
        let mut acc = bv;
        for ic in 0..cg {
            let xv = unsafe { B::ld(xp.add(ic * plane + p)) };
            for k in 0..OC {
                let wv = B::splat(unsafe { *wp.add(k * cg + ic) });
                acc[k] = B::madd(wv, xv, acc[k]);
            }
        }
        for k in 0..OC {
            unsafe { B::st(op.add(k * plane + p), acc[k]) };
        }
        p += lanes;
    }
    // A short remainder is one more full vector ending at the range's end: outputs are
    // independent, so the overlap recomputes values it already wrote, identically.
    if p < p1 && p1 - p0 >= lanes {
        let p = p1 - lanes;
        let mut acc = bv;
        for ic in 0..cg {
            let xv = unsafe { B::ld(xp.add(ic * plane + p)) };
            for k in 0..OC {
                let wv = B::splat(unsafe { *wp.add(k * cg + ic) });
                acc[k] = B::madd(wv, xv, acc[k]);
            }
        }
        for k in 0..OC {
            unsafe { B::st(op.add(k * plane + p), acc[k]) };
        }
        return p1;
    }
    if !tail {
        return p;
    }
    while p < p1 {
        let mut acc = [0f32; OC];
        for k in 0..OC {
            acc[k] = bias[k];
        }
        for ic in 0..cg {
            let xv = unsafe { *xp.add(ic * plane + p) };
            for k in 0..OC {
                acc[k] += unsafe { *wp.add(k * cg + ic) } * xv;
            }
        }
        for k in 0..OC {
            o[k * plane + p] = acc[k];
        }
        p += 1;
    }
    p
}

/// The tap kernel: `OC` output planes by `PB` vectors of the row, in
/// registers.
///
/// `KH`/`KW` are the kernel size when it is known at compile time (0 = use
/// the runtime `kh`/`kw`), so the 3x3 and 5x5 cases the models use unroll to
/// straight-line code.
///
/// `o` is `OC` consecutive output planes of `oh`*`ow`, each already holding
/// its bias; `xp` the `cg` padded input planes of `ph`*`pw`; `w` the `OC`
/// weight rows of `cg`*`kh`*`kw`.
#[inline]
#[allow(clippy::too_many_arguments)]
fn conv_taps<const KH: usize, const KW: usize, const OC: usize, const PB: usize>(
    o: &mut [f32],
    xp: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    kh: usize,
    kw: usize,
    oh: usize,
    ow: usize,
    sh: usize,
    ph: usize,
    pw: usize,
    epi: u8,
    oy0: usize,
    oy1: usize,
) {
    let _ = epi;
    // From 16 columns up both x86 paths fuse every element, so they give the same bytes.
    #[cfg(target_arch = "x86_64")]
    if avx512() && ow >= B16::LANES {
        // SAFETY: the CPU reports AVX-512F.
        return unsafe { taps_avx512::<KH, KW, OC>(o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, oy0, oy1) };
    }
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        // SAFETY: the CPU reports AVX2 and FMA.
        return unsafe { taps_avx2::<KH, KW, OC, PB>(o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, oy0, oy1) };
    }
    let mut oy = oy0;
    if OC == 1 && sh == 1 && ow >= B4::LANES {
        while oy + 2 <= oy1 {
            taps_pair::<B4, KH, KW, 3>(o, xp, w, bias, cg, kh, kw, oh, ow, ph, pw, oy);
            oy += 2;
        }
    }
    for oy in oy..oy1 {
        taps_row::<B4, KH, KW, OC, PB>(o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, oy, 0, true);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
#[allow(clippy::too_many_arguments)]
unsafe fn taps_avx512<const KH: usize, const KW: usize, const OC: usize>(
    o: &mut [f32],
    xp: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    kh: usize,
    kw: usize,
    oh: usize,
    ow: usize,
    sh: usize,
    ph: usize,
    pw: usize,
    oy0: usize,
    oy1: usize,
) {
    let mut oy = oy0;
    if OC == 1 && sh == 1 {
        while oy + 2 <= oy1 {
            taps_pair::<B16, KH, KW, 4>(o, xp, w, bias, cg, kh, kw, oh, ow, ph, pw, oy);
            oy += 2;
        }
    }
    for oy in oy..oy1 {
        taps_row::<B16, KH, KW, OC, 4>(o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, oy, 0, false);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
#[allow(clippy::too_many_arguments)]
unsafe fn taps_avx2<const KH: usize, const KW: usize, const OC: usize, const PB: usize>(
    o: &mut [f32],
    xp: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    kh: usize,
    kw: usize,
    oh: usize,
    ow: usize,
    sh: usize,
    ph: usize,
    pw: usize,
    oy0: usize,
    oy1: usize,
) {
    let mut oy = oy0;
    if OC == 1 && sh == 1 && ow >= B8::LANES {
        while oy + 2 <= oy1 {
            taps_pair::<B8, KH, KW, 4>(o, xp, w, bias, cg, kh, kw, oh, ow, ph, pw, oy);
            oy += 2;
        }
    }
    for oy in oy..oy1 {
        let t = taps_row::<B8, KH, KW, OC, PB>(o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, oy, 0, false);
        taps_row::<B4, KH, KW, OC, PB>(o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, oy, t, true);
    }
}

/// Two adjacent output rows of one plane (stride 1), the input rows each tap reads loaded once
/// for both. Every output keeps the chain of `taps_row`: bias, then the taps in order, each fused;
/// all columns are vectors (`ow >= lanes`), the last one overlapping what its neighbour wrote.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn taps_pair<B: Be, const KH: usize, const KW: usize, const PB: usize>(
    o: &mut [f32],
    xp: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    kh: usize,
    kw: usize,
    oh: usize,
    ow: usize,
    ph: usize,
    pw: usize,
    oy: usize,
) {
    let (khy, kwx) = if KH == 0 { (kh, kw) } else { (KH, KW) };
    assert!(w.len() >= cg * khy * kwx && o.len() >= oh * ow && oy + 1 < oh);
    assert!(xp.len() >= (cg - 1) * ph * pw + (oy + khy + 1) * pw);
    let lanes = B::LANES;
    let bv = B::splat(bias[0]);
    let (wp, xb) = (w.as_ptr(), xp.as_ptr());
    let op = o.as_mut_ptr();
    let mut t = 0;
    while t < ow {
        // SAFETY: loads reach column `t + kx + P * lanes <= ow + kw + PAD_LANES <= pw`, rows up to
        // `oy + khy` of `ph`, plane `ic < cg`; stores stay in rows `oy`, `oy + 1` of `o`.
        unsafe {
            if t + PB * lanes <= ow {
                let mut a0 = [bv; PB];
                let mut a1 = [bv; PB];
                for ic in 0..cg {
                    for r in 0..=khy {
                        let row = xb.add(ic * ph * pw + (oy + r) * pw + t);
                        for kx in 0..kwx {
                            let xv: [B::V; PB] = core::array::from_fn(|j| B::ld(row.add(kx + j * lanes)));
                            if r < khy {
                                let wv = B::splat(*wp.add(ic * khy * kwx + r * kwx + kx));
                                for j in 0..PB {
                                    a0[j] = B::madd(wv, xv[j], a0[j]);
                                }
                            }
                            if r >= 1 {
                                let wv = B::splat(*wp.add(ic * khy * kwx + (r - 1) * kwx + kx));
                                for j in 0..PB {
                                    a1[j] = B::madd(wv, xv[j], a1[j]);
                                }
                            }
                        }
                    }
                }
                for j in 0..PB {
                    B::st(op.add(oy * ow + t + j * lanes), a0[j]);
                    B::st(op.add((oy + 1) * ow + t + j * lanes), a1[j]);
                }
                t += PB * lanes;
            } else {
                let s = if t + lanes <= ow { t } else { ow - lanes };
                let (mut a0, mut a1) = (bv, bv);
                for ic in 0..cg {
                    for r in 0..=khy {
                        let row = xb.add(ic * ph * pw + (oy + r) * pw + s);
                        for kx in 0..kwx {
                            let xv = B::ld(row.add(kx));
                            if r < khy {
                                a0 = B::madd(B::splat(*wp.add(ic * khy * kwx + r * kwx + kx)), xv, a0);
                            }
                            if r >= 1 {
                                a1 = B::madd(B::splat(*wp.add(ic * khy * kwx + (r - 1) * kwx + kx)), xv, a1);
                            }
                        }
                    }
                }
                B::st(op.add(oy * ow + s), a0);
                B::st(op.add((oy + 1) * ow + s), a1);
                t = s + lanes;
            }
        }
    }
}

/// One output row from column `t0`: vector steps of `B`, then the scalar tail when asked. Returns
/// the column the vector steps stopped at.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn taps_row<B: Be, const KH: usize, const KW: usize, const OC: usize, const PB: usize>(
    o: &mut [f32],
    xp: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    kh: usize,
    kw: usize,
    oh: usize,
    ow: usize,
    sh: usize,
    ph: usize,
    pw: usize,
    oy: usize,
    t0: usize,
    tail: bool,
) -> usize {
    let (khy, kwx) = if KH == 0 { (kh, kw) } else { (KH, KW) };
    assert!(w.len() >= OC * cg * khy * kwx, "conv: weight slice too short");
    let wp = w.as_ptr();
    let xbase = xp.as_ptr();
    let lanes = B::LANES;
    let step = PB * lanes;
    let plane = oh * ow;
    // Accumulators start at the bias; see tile_g.
    let bv: [B::V; OC] = core::array::from_fn(|k| B::splat(bias[k]));
    let mut t = t0;
    while t + step <= ow {
        let mut a = [[B::splat(0.0); PB]; OC];
        for k in 0..OC {
            for j in 0..PB {
                a[k][j] = bv[k];
            }
        }
        for ic in 0..cg {
            for ky in 0..khy {
                let row = unsafe { xbase.add(ic * ph * pw + (oy * sh + ky) * pw + t) };
                for kx in 0..kwx {
                    for k in 0..OC {
                        let wv = B::splat(unsafe { *wp.add(k * cg * khy * kwx + ic * khy * kwx + ky * kwx + kx) });
                        for j in 0..PB {
                            let xv = unsafe { B::ld(row.add(kx + j * lanes)) };
                            a[k][j] = B::madd(wv, xv, a[k][j]);
                        }
                    }
                }
            }
        }
        for k in 0..OC {
            let orow = unsafe { o.as_mut_ptr().add(k * plane + oy * ow + t) };
            for j in 0..PB {
                unsafe { B::st(orow.add(j * lanes), a[k][j]) };
            }
        }
        t += step;
    }
    while t + lanes <= ow {
        let mut a = bv;
        for ic in 0..cg {
            for ky in 0..khy {
                let row = unsafe { xbase.add(ic * ph * pw + (oy * sh + ky) * pw + t) };
                for kx in 0..kwx {
                    let xv = unsafe { B::ld(row.add(kx)) };
                    for k in 0..OC {
                        let wv = B::splat(unsafe { *wp.add(k * cg * khy * kwx + ic * khy * kwx + ky * kwx + kx) });
                        a[k] = B::madd(wv, xv, a[k]);
                    }
                }
            }
        }
        for k in 0..OC {
            unsafe { B::st(o.as_mut_ptr().add(k * plane + oy * ow + t), a[k]) };
        }
        t += lanes;
    }
    if t < ow && ow - t0 >= lanes {
        let t = ow - lanes;
        let mut a = bv;
        for ic in 0..cg {
            for ky in 0..khy {
                let row = unsafe { xbase.add(ic * ph * pw + (oy * sh + ky) * pw + t) };
                for kx in 0..kwx {
                    let xv = unsafe { B::ld(row.add(kx)) };
                    for k in 0..OC {
                        let wv = B::splat(unsafe { *wp.add(k * cg * khy * kwx + ic * khy * kwx + ky * kwx + kx) });
                        a[k] = B::madd(wv, xv, a[k]);
                    }
                }
            }
        }
        for k in 0..OC {
            unsafe { B::st(o.as_mut_ptr().add(k * plane + oy * ow + t), a[k]) };
        }
        return ow;
    }
    let stopped = t;
    if tail {
        while t < ow {
            let mut acc = [0f32; OC];
            for k in 0..OC {
                acc[k] = bias[k];
            }
            for ic in 0..cg {
                for ky in 0..khy {
                    let row = ic * ph * pw + (oy * sh + ky) * pw + t;
                    for kx in 0..kwx {
                        let xv = xp[row + kx];
                        for k in 0..OC {
                            let wt = unsafe { *wp.add(k * cg * khy * kwx + ic * khy * kwx + ky * kwx + kx) };
                            acc[k] += wt * xv;
                        }
                    }
                }
            }
            for k in 0..OC {
                o[k * plane + oy * ow + t] = acc[k];
            }
            t += 1;
        }
    }
    stopped
}

/// A folded epilogue, applied to the part of a convolution's output a job
/// has just written: `o` holds `ocblk` consecutive planes of `plane` floats,
/// and `r0..r1` is the range within each plane.
///
/// All three are what the graph said, done at the point where the data is
/// still warm, rather than as a node of its own that reads the tensor back
/// from memory:
///
///   1  hard-swish   `x * clamp(x + 3, 0, 6) / 6`
///   2  relu         `max(x, 0)`
///   3  add          `x + skip`   (a residual connection)
pub fn epilogue(
    o: &mut [f32],
    skip: Option<&[f32]>,
    epi: u8,
    plane: usize,
    ocblk: usize,
    r0: usize,
    r1: usize,
) {
    match epi {
        1 => {
            for k in 0..ocblk {
                hswish(&mut o[k * plane + r0..k * plane + r1]);
            }
        }
        2 => {
            for k in 0..ocblk {
                relu_inplace(&mut o[k * plane + r0..k * plane + r1]);
            }
        }
        3 => {
            let s = skip.expect("epi 3 without a skip tensor");
            for k in 0..ocblk {
                let a = &mut o[k * plane + r0..k * plane + r1];
                let b = &s[k * plane + r0..k * plane + r1];
                for (d, &v) in a.iter_mut().zip(b) {
                    *d += v;
                }
            }
        }
        _ => {}
    }
}

/// `o = x * g + x` for one scalar gate `g` — a squeeze-and-excite residual,
/// which the graph spells `Mul(x, gate)` then `Add(x, mul)`. Folded, the
/// feature map is read once and written once instead of twice each.
#[inline]
pub fn scale_add1c(o: &mut [f32], x: &[f32], g: f32) {
    let n = o.len().min(x.len());
    let (op, xp) = (o.as_mut_ptr(), x.as_ptr());
    let vg = v::splat(g);
    let mut i = 0;
    while i + LANES <= n {
        unsafe {
            let a = v::ld(xp.add(i));
            v::st(op.add(i), v::madd(vg, a, a));
        }
        i += LANES;
    }
    while i < n {
        o[i] = x[i] * g + x[i];
        i += 1;
    }
}

/// `x = max(x, 0)`, in place.
pub fn relu_inplace(x: &mut [f32]) {
    let n = x.len();
    let p = x.as_mut_ptr();
    let mut i = 0;
    while i + LANES <= n {
        unsafe {
            v::st(p.add(i), v::max(v::ld(p.add(i)), v::splat(0.0)));
        }
        i += LANES;
    }
    while i < n {
        x[i] = x[i].max(0.0);
        i += 1;
    }
}

/// `OC` output planes restricted to output rows `oy0..oy1`.
///
/// Output rows are independent, so a row range is a second axis of
/// parallelism. The detector's 3x3 convolutions have 24 output channels —
/// six blocks of four — and would otherwise leave most of the machine idle.
#[allow(clippy::too_many_arguments)]
pub fn conv_sw1_rows<const OC: usize, const PB: usize>(
    o: &mut [f32],
    xp: &[f32],
    w: &[f32],
    bias: &[f32],
    cg: usize,
    kh: usize,
    kw: usize,
    oh: usize,
    ow: usize,
    sh: usize,
    ph: usize,
    pw: usize,
    epi: u8,
    oy0: usize,
    oy1: usize,
) {
    match (kh, kw) {
        (3, 3) => {
            conv_taps::<3, 3, OC, PB>(o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, epi, oy0, oy1)
        }
        (5, 5) => {
            conv_taps::<5, 5, OC, PB>(o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, epi, oy0, oy1)
        }
        _ => conv_taps::<0, 0, OC, PB>(o, xp, w, bias, cg, kh, kw, oh, ow, sh, ph, pw, epi, oy0, oy1),
    }
}

/// Compare a kernel's output against the scalar reference it was transcribed
/// from.
///
/// With the `fma` feature — which is on by default — the kernel issues a fused
/// multiply-add, so the product is never rounded before it is added and the
/// last bits differ from the scalar loop. Without it the two must agree
/// exactly, and this asserts exactly that: the bit-exact contract is still
/// testable, with `--no-default-features`.
#[cfg(test)]
pub(crate) fn assert_close(got: &[f32], want: &[f32], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: length");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        if cfg!(feature = "fma") {
            // A handful of ULPs at the magnitude of the values involved.
            let tol = 8.0 * f32::EPSILON * w.abs().max(g.abs()).max(1.0);
            assert!((g - w).abs() <= tol, "{what}: at {i}: {g} vs {w}");
        } else {
            assert_eq!(g.to_bits(), w.to_bits(), "{what}: at {i}: {g} vs {w}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vec_f32(n: usize, seed: &mut u32) -> Vec<f32> {
        (0..n)
            .map(|_| {
                *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (*seed >> 8) as f32 / (1 << 23) as f32 - 1.0
            })
            .collect()
    }

    #[test]
    fn saxpy_is_the_scalar_loop() {
        let mut s = 7u32;
        let x = vec_f32(101, &mut s);
        let mut a: Vec<f32> = vec_f32(101, &mut s);
        let mut b = a.clone();
        saxpy(&mut a, 1.37, &x);
        for (b, &xx) in b.iter_mut().zip(&x) {
            *b += 1.37 * xx;
        }
        assert_close(&a, &b, "saxpy");
    }

    #[test]
    fn matmul_is_the_unfused_scalar_loop() {
        let mut s = 11u32;
        for &(m, k, nn) in &[(3usize, 17usize, 45usize), (2, 5, 7), (4, 64, 96), (1, 3, 8)] {
            let a = vec_f32(m * k, &mut s);
            let b = vec_f32(k * nn, &mut s);
            let mut got = vec![0f32; m * nn];
            matmul_rows(&mut got, &a, &b, m, k, nn);
            for i in 0..m {
                for j in 0..nn {
                    let mut acc = 0f32;
                    for p in 0..k {
                        acc += a[i * k + p] * b[p * nn + j];
                    }
                    assert_eq!(got[i * nn + j].to_bits(), acc.to_bits(), "matmul {m}x{k}x{nn} at {i},{j}");
                }
            }
        }
    }

    #[test]
    fn the_packed_1x1_panel_is_the_block_kernel() {
        let mut s = 5u32;
        for &(cg, m, plane) in &[(70usize, 8usize, 100usize), (16, 4, 31), (130, 12, 24)] {
            let x = vec_f32(cg * plane, &mut s);
            let w = vec_f32(m * cg, &mut s);
            let bias = vec_f32(m, &mut s);
            let mut want = vec![0f32; m * plane];
            for ob in 0..m / OCBLK {
                let oc0 = ob * OCBLK;
                conv_1x1_block(&mut want[oc0 * plane..(oc0 + OCBLK) * plane], &x, &w[oc0 * cg..], &bias[oc0..oc0 + OCBLK], cg, plane);
            }
            let mut got = vec![0f32; m * plane];
            let done = conv_1x1_panel(got.as_mut_ptr(), &x, &w, &bias, None, 0, cg, m, plane, 0, plane);
            if let Some(from) = panel_rest(done, 0, plane) {
                for ob in 0..m / OCBLK {
                    let oc0 = ob * OCBLK;
                    conv_1x1_block_range(&mut got[oc0 * plane..(oc0 + OCBLK) * plane], &x, &w[oc0 * cg..], &bias[oc0..oc0 + OCBLK], cg, plane, from, plane);
                }
            }
            for (i, (g, w)) in got.iter().zip(&want).enumerate() {
                assert_eq!(g.to_bits(), w.to_bits(), "panel {cg}x{m}x{plane} at {i}");
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn avx512_gives_the_avx2_bytes() {
        if !avx512() {
            return;
        }
        let mut s = 29u32;
        for &(cg, ow, oh) in &[(1usize, 16usize, 3usize), (1, 41, 4), (3, 100, 5), (24, 71, 2)] {
            let (k, ph, pw) = (5usize, oh + 4, ow + 5 + PAD_LANES);
            let x = vec_f32(cg * ph * pw, &mut s);
            let w = vec_f32(4 * cg * k * k, &mut s);
            let b = vec_f32(4, &mut s);
            for oc in [1usize, 4] {
                let (mut a, mut z) = (vec![0f32; oc * oh * ow], vec![0f32; oc * oh * ow]);
                // SAFETY: the CPU reports AVX-512F, which implies AVX2 and FMA here.
                unsafe {
                    if oc == 1 {
                        taps_avx2::<5, 5, 1, 4>(&mut a, &x, &w, &b, cg, k, k, oh, ow, 1, ph, pw, 0, oh);
                        taps_avx512::<5, 5, 1>(&mut z, &x, &w, &b, cg, k, k, oh, ow, 1, ph, pw, 0, oh);
                    } else {
                        taps_avx2::<5, 5, 4, 2>(&mut a, &x, &w, &b, cg, k, k, oh, ow, 1, ph, pw, 0, oh);
                        taps_avx512::<5, 5, 4>(&mut z, &x, &w, &b, cg, k, k, oh, ow, 1, ph, pw, 0, oh);
                    }
                }
                assert!(a.iter().zip(&z).all(|(a, z)| a.to_bits() == z.to_bits()), "{cg}x{ow}x{oh} oc {oc}");
            }
        }
    }

    #[test]
    fn hswish_matches_the_scalar_form() {
        let mut s = 91u32;
        let x = vec_f32(67, &mut s);
        let mut a = x.clone();
        hswish(&mut a);
        for (a, &v) in a.iter().zip(&x) {
            assert_eq!(a.to_bits(), (v * (v + 3.0).clamp(0.0, 6.0) / 6.0).to_bits());
        }
    }

    #[test]
    fn conv_matches_the_scalar_reference() {
        // 2 input channels, 3x3 kernel, "same" padding, stride 1.
        let (cg, kh, kw, h, ww) = (2usize, 3usize, 3usize, 7usize, 9usize);
        let (pt, pl) = (1usize, 1usize);
        let (oh, ow) = (h, ww);
        let (ph, pw) = (h + 2 * pt, ow + kw + LANES);
        let mut s = 3u32;
        let x = vec_f32(cg * h * ww, &mut s);
        let w = vec_f32(cg * kh * kw, &mut s);
        let b1: Vec<f32> = vec_f32(1, &mut s);
        // padded copy, the way onnx.rs builds it
        let mut xp = vec![0f32; cg * ph * pw];
        for ic in 0..cg {
            for y in 0..h {
                let d = ic * ph * pw + (y + pt) * pw + pl;
                xp[d..d + ww].copy_from_slice(&x[ic * h * ww + y * ww..][..ww]);
            }
        }
        let mut got = vec![0f32; ow * oh];
        conv_sw1_rows::<1, 4>(&mut got, &xp, &w, &b1, cg, kh, kw, oh, ow, 1, ph, pw, 0, 0, oh);
        // the direct transcription of the scalar loop
        for oy in 0..oh {
            for ox in 0..ow {
                let mut acc = b1[0];
                for ic in 0..cg {
                    for ky in 0..kh {
                        let iy = oy + ky;
                        if iy < pt {
                            continue;
                        }
                        let iy = iy - pt;
                        if iy >= h {
                            continue;
                        }
                        for kx in 0..kw {
                            let ix = ox + kx;
                            if ix < pl {
                                continue;
                            }
                            let ix = ix - pl;
                            if ix >= ww {
                                continue;
                            }
                            acc += w[ic * kh * kw + ky * kw + kx] * x[ic * h * ww + iy * ww + ix];
                        }
                    }
                }
                assert_close(&got[oy * ow + ox..oy * ow + ox + 1], &[acc], "conv");
            }
        }
    }

    /// The plain transcription of the plane loop, used as the reference for
    /// every kernel in this file.
    #[allow(clippy::too_many_arguments)]
    fn ref_plane(
        o: &mut [f32],
        x: &[f32],
        w: &[f32],
        cg: usize,
        kh: usize,
        kw: usize,
        h: usize,
        ww: usize,
        oh: usize,
        ow: usize,
        pt: usize,
        pl: usize,
    ) {
        for ic in 0..cg {
            for ky in 0..kh {
                for kx in 0..kw {
                    let wt = w[ic * kh * kw + ky * kw + kx];
                    for oy in 0..oh {
                        let iy = oy + ky;
                        if iy < pt {
                            continue;
                        }
                        let iy = iy - pt;
                        if iy >= h {
                            continue;
                        }
                        for ox in 0..ow {
                            let ix = ox + kx;
                            if ix < pl {
                                continue;
                            }
                            let ix = ix - pl;
                            if ix >= ww {
                                continue;
                            }
                            o[oy * ow + ox] += wt * x[ic * h * ww + iy * ww + ix];
                        }
                    }
                }
            }
        }
    }

    fn pad(x: &[f32], cg: usize, h: usize, ww: usize, ph: usize, pw: usize, pt: usize, pl: usize) -> Vec<f32> {
        let mut xp = vec![0f32; cg * ph * pw];
        for ic in 0..cg {
            for y in 0..h {
                let d = ic * ph * pw + (y + pt) * pw + pl;
                xp[d..d + ww].copy_from_slice(&x[ic * h * ww + y * ww..][..ww]);
            }
        }
        xp
    }

    #[test]
    fn blocked_3x3_matches_plane_by_plane() {
        // four output channels blocked together, one row range at a time
        let (cg, m, kh, kw, h, ww) = (5usize, 4usize, 3usize, 3usize, 9usize, 13usize);
        let (pt, pl) = (1usize, 1usize);
        let (oh, ow) = (h, ww);
        let (ph, pw) = (h + 2 * pt, ow + kw + LANES);
        let mut s = 17u32;
        let x = vec_f32(cg * h * ww, &mut s);
        let w = vec_f32(m * cg * kh * kw, &mut s);
        let bias = vec_f32(m, &mut s);
        let xp = pad(&x, cg, h, ww, ph, pw, pt, pl);
        let plane = oh * ow;

        let mut got = vec![0f32; m * plane];
        conv_sw1_rows::<4, 2>(&mut got, &xp, &w, &bias, cg, kh, kw, oh, ow, 1, ph, pw, 0, 0, oh);
        let mut want = vec![0f32; m * plane];
        for k in 0..m {
            want[k * plane..(k + 1) * plane].fill(bias[k]);
        }
        for k in 0..m {
            ref_plane(
                &mut want[k * plane..(k + 1) * plane],
                &x,
                &w[k * cg * kh * kw..],
                cg,
                kh,
                kw,
                h,
                ww,
                oh,
                ow,
                pt,
                pl,
            );
        }
        assert_close(&got, &want, "3x3 block");

        // and the same work split into row ranges lands on the same values
        let mut split = vec![0f32; m * plane];
        for (oy0, oy1) in [(0usize, 3usize), (3, 7), (7, oh)] {
            conv_sw1_rows::<4, 2>(
                &mut split, &xp, &w, &bias, cg, kh, kw, oh, ow, 1, ph, pw, 0, oy0, oy1,
            );
        }
        assert_close(&split, &want, "3x3 row split");
    }

    #[test]
    fn blocked_5x5_and_hardswish_match() {
        let (cg, m, kh, kw, h, ww) = (3usize, 4usize, 5usize, 5usize, 7usize, 11usize);
        let (pt, pl) = (2usize, 2usize);
        let (oh, ow) = (h, ww);
        let (ph, pw) = (h + 2 * pt, ow + kw + LANES);
        let mut s = 55u32;
        let x = vec_f32(cg * h * ww, &mut s);
        let w = vec_f32(m * cg * kh * kw, &mut s);
        let bias = vec_f32(m, &mut s);
        let xp = pad(&x, cg, h, ww, ph, pw, pt, pl);
        let plane = oh * ow;
        let mut got = vec![0f32; m * plane];
        conv_sw1_rows::<4, 2>(&mut got, &xp, &w, &bias, cg, kh, kw, oh, ow, 1, ph, pw, 0, 0, oh);
        epilogue(&mut got, None, 1, plane, 4, 0, plane);
        let mut want = vec![0f32; m * plane];
        for k in 0..m {
            want[k * plane..(k + 1) * plane].fill(bias[k]);
        }
        for k in 0..m {
            ref_plane(
                &mut want[k * plane..(k + 1) * plane],
                &x,
                &w[k * cg * kh * kw..],
                cg,
                kh,
                kw,
                h,
                ww,
                oh,
                ow,
                pt,
                pl,
            );
        }
        hswish(&mut want);
        assert_close(&got, &want, "5x5 + hardswish");
    }

    #[test]
    fn one_by_one_block_matches_the_scalar_loop() {
        let (cg, m, plane) = (7usize, 4usize, 37usize);
        let mut s = 23u32;
        let x = vec_f32(cg * plane, &mut s);
        let w = vec_f32(m * cg, &mut s);
        let bias = vec_f32(m, &mut s);
        let mut got = vec![0f32; m * plane];
        conv_1x1_block(&mut got, &x, &w, &bias, cg, plane);
        let mut want = vec![0f32; m * plane];
        for k in 0..m {
            want[k * plane..(k + 1) * plane].fill(bias[k]);
        }
        for k in 0..m {
            for ic in 0..cg {
                let wt = w[k * cg + ic];
                for p in 0..plane {
                    want[k * plane + p] += wt * x[ic * plane + p];
                }
            }
        }
        assert_close(&got, &want, "1x1 block");
    }
}

// ------------------------------------------------------- 2x2 stride-2 ConvTranspose

/// Rows `y0..y1` of a 2x2 stride-2 ConvTranspose for one output channel: each input pixel is four
/// output pixels, one per phase. The four phase rows are summed over the input channels in
/// registers, then interleaved straight into `o` (rows `2*y0..2*y1` of the output plane, `2*ww`
/// wide) with the bias added: the phase planes never exist in memory.
///
/// `x` is the batch item's input (`c` planes of `hw`), `w` the weights from this channel's first
/// phase (input channel `ic` at `ic * wstride`), `tmp` room for `4 * ww` floats. The arithmetic
/// is the saxpy chain it replaced: fused on the vector part of the flat plane, unfused after it.
#[allow(clippy::too_many_arguments)]
pub fn convt2_rows(
    o: &mut [f32],
    x: &[f32],
    w: &[f32],
    wstride: usize,
    bias: f32,
    c: usize,
    hw: usize,
    ww: usize,
    y0: usize,
    y1: usize,
    tmp: &mut [f32],
) {
    assert!(ww >= 8 && x.len() >= c * hw && o.len() >= (y1 - y0) * 4 * ww && tmp.len() >= 4 * ww);
    assert!(c == 0 || w.len() >= (c - 1) * wstride + 4);
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        // SAFETY: the CPU reports AVX2 and FMA.
        return unsafe { convt2_avx2(o, x, w, wstride, bias, c, hw, ww, y0, y1, tmp) };
    }
    convt2_g::<B4>(o, x, w, wstride, bias, c, hw, ww, y0, y1, tmp, hw & !3);
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
#[allow(clippy::too_many_arguments)]
unsafe fn convt2_avx2(
    o: &mut [f32],
    x: &[f32],
    w: &[f32],
    wstride: usize,
    bias: f32,
    c: usize,
    hw: usize,
    ww: usize,
    y0: usize,
    y1: usize,
    tmp: &mut [f32],
) {
    convt2_g::<B8>(o, x, w, wstride, bias, c, hw, ww, y0, y1, tmp, hw & !7);
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn convt2_g<B: Be>(
    o: &mut [f32],
    x: &[f32],
    w: &[f32],
    wstride: usize,
    bias: f32,
    c: usize,
    hw: usize,
    ww: usize,
    y0: usize,
    y1: usize,
    tmp: &mut [f32],
    vend: usize,
) {
    const PB: usize = 3;
    let lanes = B::LANES;
    let (xp, wp) = (x.as_ptr(), w.as_ptr());
    let tp = tmp.as_mut_ptr();
    for y in y0..y1 {
        let row = y * ww;
        let mut t = 0;
        // SAFETY: every load stays inside `x` (`t + lanes <= ww`, row `y < h`), every store
        // inside `tmp`'s four rows; the asserts above size them.
        unsafe {
            while t + PB * lanes <= ww {
                let mut a = [[B::splat(0.0); PB]; 4];
                for ic in 0..c {
                    let xb = xp.add(ic * hw + row + t);
                    let wb = wp.add(ic * wstride);
                    let xv: [B::V; PB] = core::array::from_fn(|j| B::ld(xb.add(j * lanes)));
                    for p in 0..4 {
                        let wv = B::splat(*wb.add(p));
                        for j in 0..PB {
                            a[p][j] = B::madd(wv, xv[j], a[p][j]);
                        }
                    }
                }
                for p in 0..4 {
                    for j in 0..PB {
                        B::st(tp.add(p * ww + t + j * lanes), a[p][j]);
                    }
                }
                t += PB * lanes;
            }
            while t < ww {
                // The last vector ends at the row's end; what it overlaps it recomputes identically.
                let s = if t + lanes <= ww { t } else { ww - lanes };
                let mut a = [B::splat(0.0); 4];
                for ic in 0..c {
                    let xv = B::ld(xp.add(ic * hw + row + s));
                    let wb = wp.add(ic * wstride);
                    for p in 0..4 {
                        a[p] = B::madd(B::splat(*wb.add(p)), xv, a[p]);
                    }
                }
                for p in 0..4 {
                    B::st(tp.add(p * ww + s), a[p]);
                }
                t = s + lanes;
            }
        }
        // Past the vector part of the flat plane the old loop was a plain multiply then add.
        if row + ww > vend {
            for xx in vend.saturating_sub(row)..ww {
                for p in 0..4 {
                    let mut acc = 0f32;
                    for ic in 0..c {
                        acc += w[ic * wstride + p] * x[ic * hw + row + xx];
                    }
                    tmp[p * ww + xx] = acc;
                }
            }
        }
        let ow = 2 * ww;
        let base = (y - y0) * 2 * ow;
        for ky in 0..2 {
            let (e, od) = (&tmp[(ky * 2) * ww..(ky * 2 + 1) * ww], &tmp[(ky * 2 + 1) * ww..(ky * 2 + 2) * ww]);
            let orow = &mut o[base + ky * ow..base + (ky + 1) * ow];
            for xx in 0..ww {
                orow[2 * xx] = bias + e[xx];
                orow[2 * xx + 1] = bias + od[xx];
            }
        }
    }
}

// ------------------------------------------------------------------- packed 1x1 panels

/// A 1x1 conv over plane positions `p0..p1` for every output channel of one batch item, with the
/// input of each tile packed contiguously once and read by every channel block: the loads then
/// run down one stream in the first-level cache instead of one per input channel.
///
/// Only whole vector tiles are done; returns where it stopped, and the caller finishes the rest
/// with the per-block kernel. The arithmetic per output is the block kernel's: the bias, then the
/// input channels in order, each one a multiply-add. `o` holds `m` planes of `plane`, `x` the
/// `cg` input planes, `w` the `m` weight rows, `bias` has `m` values; `m` is a multiple of
/// `OCBLK`. Rows of `o` outside `p0..p1` are not touched, so jobs may split the plane.
#[allow(clippy::too_many_arguments)]
pub fn conv_1x1_panel(
    o: *mut f32,
    x: &[f32],
    w: &[f32],
    bias: &[f32],
    skip: Option<&[f32]>,
    epi: u8,
    cg: usize,
    m: usize,
    plane: usize,
    p0: usize,
    p1: usize,
) -> usize {
    assert!(m % OCBLK == 0 && bias.len() >= m && w.len() >= m * cg && x.len() >= cg * plane);
    #[cfg(target_arch = "x86_64")]
    if avx512() {
        // SAFETY: the CPU reports AVX-512F.
        return unsafe { panel_avx512(o, x, w, bias, skip, epi, cg, m, plane, p0, p1) };
    }
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        // SAFETY: the CPU reports AVX2 and FMA.
        return unsafe { panel_avx2(o, x, w, bias, skip, epi, cg, m, plane, p0, p1) };
    }
    panel_g::<B4, { PANEL_PB_B4 }>(o, x, w, bias, skip, epi, cg, m, plane, p0, p1)
}

/// Vectors per tile row for the 4-lane backend: sixteen vector registers (SSE2) hold eight
/// accumulators plus operands; on NEON, sixteen accumulators keep four FMA pipes busy through
/// their latency.
#[cfg(target_arch = "aarch64")]
const PANEL_PB_B4: usize = 4;
#[cfg(not(target_arch = "aarch64"))]
const PANEL_PB_B4: usize = 2;

/// The widest panel tile: four AVX-512 vectors on x86.
#[cfg(target_arch = "x86_64")]
const PACK_STEP: usize = 64;
#[cfg(not(target_arch = "x86_64"))]
const PACK_STEP: usize = 24;

/// Where the block kernel starts for what the panel left, so that its vectors cover the same
/// elements the whole-range call would have: whole vectors, then one ending at `p1`.
pub fn panel_rest(done: usize, p0: usize, p1: usize) -> Option<usize> {
    #[cfg(target_arch = "x86_64")]
    let lanes = if avx2() { 8 } else { v::LANES };
    #[cfg(not(target_arch = "x86_64"))]
    let lanes = v::LANES;
    if done >= p1 {
        None
    } else if p1 - p0 >= lanes && p1 - done < lanes {
        Some(p1 - lanes)
    } else {
        Some(done)
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
#[allow(clippy::too_many_arguments)]
unsafe fn panel_avx2(
    o: *mut f32,
    x: &[f32],
    w: &[f32],
    bias: &[f32],
    skip: Option<&[f32]>,
    epi: u8,
    cg: usize,
    m: usize,
    plane: usize,
    p0: usize,
    p1: usize,
) -> usize {
    panel_g::<B8, 2>(o, x, w, bias, skip, epi, cg, m, plane, p0, p1)
}

/// Stops where the AVX2 panel does (whole runs of 16), so both give the same bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
#[allow(clippy::too_many_arguments)]
unsafe fn panel_avx512(
    o: *mut f32,
    x: &[f32],
    w: &[f32],
    bias: &[f32],
    skip: Option<&[f32]>,
    epi: u8,
    cg: usize,
    m: usize,
    plane: usize,
    p0: usize,
    p1: usize,
) -> usize {
    let p = panel_g::<B16, 4>(o, x, w, bias, skip, epi, cg, m, plane, p0, p1);
    panel_g::<B16, 1>(o, x, w, bias, skip, epi, cg, m, plane, p, p1)
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn panel_g<B: Be, const PB: usize>(
    o: *mut f32,
    x: &[f32],
    w: &[f32],
    bias: &[f32],
    skip: Option<&[f32]>,
    epi: u8,
    cg: usize,
    m: usize,
    plane: usize,
    p0: usize,
    p1: usize,
) -> usize {
    let lanes = B::LANES;
    let step = PB * lanes;
    assert!(step <= PACK_STEP);
    let wp = w.as_ptr();
    let mut pack = [0f32; KC * PACK_STEP];
    let mut p = p0;
    while p + step <= p1 {
        let mut ic0 = 0;
        while ic0 < cg {
            let ic1 = (ic0 + KC).min(cg);
            for ic in ic0..ic1 {
                pack[(ic - ic0) * step..(ic - ic0 + 1) * step]
                    .copy_from_slice(&x[ic * plane + p..ic * plane + p + step]);
            }
            let pk = pack.as_ptr();
            for ob in 0..m / OCBLK {
                let oc0 = ob * OCBLK;
                // SAFETY: loads stay inside `pack` (`ic1 - ic0 <= KC`), `w` and `o` (`oc0 + 4 <= m`,
                // `p + step <= p1 <= plane`); the asserts above size them.
                unsafe {
                    let mut acc = [[B::splat(0.0); PB]; OCBLK];
                    for k in 0..OCBLK {
                        for j in 0..PB {
                            acc[k][j] = if ic0 == 0 {
                                B::splat(bias[oc0 + k])
                            } else {
                                B::ld(o.add((oc0 + k) * plane + p + j * lanes))
                            };
                        }
                    }
                    for ic in 0..ic1 - ic0 {
                        let xb = pk.add(ic * step);
                        let xv: [B::V; PB] = core::array::from_fn(|j| B::ld(xb.add(j * lanes)));
                        for k in 0..OCBLK {
                            let wv = B::splat(*wp.add((oc0 + k) * cg + ic0 + ic));
                            for j in 0..PB {
                                acc[k][j] = B::madd(wv, xv[j], acc[k][j]);
                            }
                        }
                    }
                    for k in 0..OCBLK {
                        for j in 0..PB {
                            B::st(o.add((oc0 + k) * plane + p + j * lanes), acc[k][j]);
                        }
                    }
                    if ic1 == cg && epi != 0 {
                        let ob_planes = std::slice::from_raw_parts_mut(o.add(oc0 * plane), OCBLK * plane);
                        epilogue(ob_planes, skip.map(|s| &s[oc0 * plane..]), epi, plane, OCBLK, p, p + step);
                    }
                }
            }
            ic0 = ic1;
        }
        p += step;
    }
    p
}

// ------------------------------------------------------------- stride-2 convolution

/// One output plane of a stride-2-column convolution, read from the even/odd column split of the
/// input (`[ic][parity][h][ew]`, zero where the padding is): each tap is then a unit-stride run.
/// Rows the padding puts outside the input are skipped, as the loop it replaced skipped them.
///
/// The arithmetic is that loop's: the bias, then input channels, taps by row and column, each
/// multiply-add fused on the vector part of the row and a plain multiply then add after it.
/// Returns false, writing nothing, when the row is too narrow for a vector.
#[allow(clippy::too_many_arguments)]
pub fn conv_s2_plane(
    o: &mut [f32],
    eo: &[f32],
    w: &[f32],
    bias: f32,
    cg: usize,
    kh: usize,
    kw: usize,
    h: usize,
    ew: usize,
    oh: usize,
    ow: usize,
    sh: usize,
    pt: usize,
) -> bool {
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        if ow < 8 {
            return false;
        }
        // SAFETY: the CPU reports AVX2 and FMA.
        unsafe { s2_avx2(o, eo, w, bias, cg, kh, kw, h, ew, oh, ow, sh, pt) };
        return true;
    }
    if ow < v::LANES {
        return false;
    }
    s2_g::<B4, 3>(o, eo, w, bias, cg, kh, kw, h, ew, oh, ow, sh, pt, ow & !(v::LANES - 1));
    true
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
#[allow(clippy::too_many_arguments)]
unsafe fn s2_avx2(
    o: &mut [f32],
    eo: &[f32],
    w: &[f32],
    bias: f32,
    cg: usize,
    kh: usize,
    kw: usize,
    h: usize,
    ew: usize,
    oh: usize,
    ow: usize,
    sh: usize,
    pt: usize,
) {
    s2_g::<B8, 4>(o, eo, w, bias, cg, kh, kw, h, ew, oh, ow, sh, pt, ow & !7);
}

#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn s2_g<B: Be, const PB: usize>(
    o: &mut [f32],
    eo: &[f32],
    w: &[f32],
    bias: f32,
    cg: usize,
    kh: usize,
    kw: usize,
    h: usize,
    ew: usize,
    oh: usize,
    ow: usize,
    sh: usize,
    pt: usize,
    vend: usize,
) {
    assert!(o.len() >= oh * ow && w.len() >= cg * kh * kw && eo.len() >= cg * 2 * h * ew);
    assert!(ew >= ow + (kw - 1) / 2 + 1 || ow == 0);
    let lanes = B::LANES;
    let (ep, wp, op) = (eo.as_ptr(), w.as_ptr(), o.as_mut_ptr());
    let bv = B::splat(bias);
    for oy in 0..oh {
        let mut t = 0;
        // SAFETY: a load at column `t + (kx >> 1) + lanes` stays below `ow + (kw - 1) / 2 <= ew`
        // (`t + lanes <= vend <= ow`), rows are checked against `h`, planes below `cg`.
        unsafe {
            while t + PB * lanes <= vend {
                let mut a = [bv; PB];
                for ic in 0..cg {
                    for ky in 0..kh {
                        let iy = oy * sh + ky;
                        if iy < pt || iy - pt >= h {
                            continue;
                        }
                        let iy = iy - pt;
                        for kx in 0..kw {
                            let wv = B::splat(*wp.add((ic * kh + ky) * kw + kx));
                            let xb = ep.add(((ic * 2 + (kx & 1)) * h + iy) * ew + (kx >> 1) + t);
                            for j in 0..PB {
                                a[j] = B::madd(wv, B::ld(xb.add(j * lanes)), a[j]);
                            }
                        }
                    }
                }
                for j in 0..PB {
                    B::st(op.add(oy * ow + t + j * lanes), a[j]);
                }
                t += PB * lanes;
            }
            while t + lanes <= vend {
                let mut a = bv;
                for ic in 0..cg {
                    for ky in 0..kh {
                        let iy = oy * sh + ky;
                        if iy < pt || iy - pt >= h {
                            continue;
                        }
                        let iy = iy - pt;
                        for kx in 0..kw {
                            let wv = B::splat(*wp.add((ic * kh + ky) * kw + kx));
                            let xb = ep.add(((ic * 2 + (kx & 1)) * h + iy) * ew + (kx >> 1) + t);
                            a = B::madd(wv, B::ld(xb), a);
                        }
                    }
                }
                B::st(op.add(oy * ow + t), a);
                t += lanes;
            }
        }
        // Past the fused part: four columns at a time as a multiply then an add, then singly.
        let mut t = vend;
        unsafe {
            while t + v::LANES <= ow {
                let mut a = v::splat(bias);
                for ic in 0..cg {
                    for ky in 0..kh {
                        let iy = oy * sh + ky;
                        if iy < pt || iy - pt >= h {
                            continue;
                        }
                        let iy = iy - pt;
                        for kx in 0..kw {
                            let wv = v::splat(*wp.add((ic * kh + ky) * kw + kx));
                            let xb = ep.add(((ic * 2 + (kx & 1)) * h + iy) * ew + (kx >> 1) + t);
                            a = v::add(v::mul(wv, v::ld(xb)), a);
                        }
                    }
                }
                v::st(op.add(oy * ow + t), a);
                t += v::LANES;
            }
        }
        for t in t..ow {
            let mut acc = bias;
            for ic in 0..cg {
                for ky in 0..kh {
                    let iy = oy * sh + ky;
                    if iy < pt || iy - pt >= h {
                        continue;
                    }
                    let iy = iy - pt;
                    for kx in 0..kw {
                        acc += w[(ic * kh + ky) * kw + kx] * eo[((ic * 2 + (kx & 1)) * h + iy) * ew + (kx >> 1) + t];
                    }
                }
            }
            o[oy * ow + t] = acc;
        }
    }
}

// ------------------------------------------------------------------------ matmul

/// `c = a * b` for one `m x k` by `k x nn` pair: each output is the sum over `p` in order, every
/// term a multiply rounded and then an add (never fused), starting from zero. Rows of `c` are
/// kept in registers across `p` a few vectors at a time.
pub fn matmul_rows(c: &mut [f32], a: &[f32], b: &[f32], m: usize, k: usize, nn: usize) {
    assert!(c.len() >= m * nn && a.len() >= m * k && b.len() >= k * nn);
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        // SAFETY: the CPU reports AVX2.
        return unsafe { matmul_avx2(c, a, b, m, k, nn) };
    }
    matmul_g::<B4>(c, a, b, m, k, nn);
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn matmul_avx2(c: &mut [f32], a: &[f32], b: &[f32], m: usize, k: usize, nn: usize) {
    matmul_g::<B8>(c, a, b, m, k, nn);
}

#[inline(always)]
fn matmul_g<B: Be>(c: &mut [f32], a: &[f32], b: &[f32], m: usize, k: usize, nn: usize) {
    const PB: usize = 4;
    let lanes = B::LANES;
    let vend = nn - nn % lanes;
    for i in 0..m {
        let arow = &a[i * k..(i + 1) * k];
        let crow = &mut c[i * nn..(i + 1) * nn];
        let mut j = 0;
        // SAFETY: loads and stores stay inside the row of `b` / `c` (`j + width <= vend <= nn`).
        unsafe {
            while j + PB * lanes <= vend {
                let mut acc = [B::splat(0.0); PB];
                for p in 0..k {
                    let av = B::splat(arow[p]);
                    let bp = b.as_ptr().add(p * nn + j);
                    for q in 0..PB {
                        acc[q] = B::add(acc[q], B::mul(av, B::ld(bp.add(q * lanes))));
                    }
                }
                for q in 0..PB {
                    B::st(crow.as_mut_ptr().add(j + q * lanes), acc[q]);
                }
                j += PB * lanes;
            }
            while j + lanes <= vend {
                let mut acc = B::splat(0.0);
                for p in 0..k {
                    let av = B::splat(arow[p]);
                    acc = B::add(acc, B::mul(av, B::ld(b.as_ptr().add(p * nn + j))));
                }
                B::st(crow.as_mut_ptr().add(j), acc);
                j += lanes;
            }
        }
        for j in vend..nn {
            let mut acc = 0f32;
            for p in 0..k {
                acc += arow[p] * b[p * nn + j];
            }
            crow[j] = acc;
        }
    }
}

//! Eight-bit (ggml's Q8_0) matrices times float vectors, tiled as [`crate::q4`] is.

use crate::q4::{Kernel, half};

const BLOCK: usize = 32;
const TILE: usize = 16;
/// A tile's block: 16 half-float scales, then 16 rows of 32 bytes in groups of four.
const PACKED: usize = TILE * 2 + TILE * BLOCK;
/// ggml's Q8_0 block: a half-float scale and 32 bytes.
const Q8_BLOCK: usize = 2 + BLOCK;

/// Quantised vectors in memory the caller shares between threads: per block of 32 its bytes, the
/// scale that brings them back and their sum.
#[derive(Clone, Copy)]
pub struct Vectors {
    pub blocks: usize,
    pub n: usize,
    pub values: *mut i8,
    pub scale: *mut f32,
    pub sum: *mut i32,
}

impl Vectors {
    /// Quantises vector `v` from `x`.
    ///
    /// # Safety
    /// The pointers must hold `n` vectors, `v` among them, and no one else may use vector `v`
    /// while this runs.
    pub unsafe fn set(&self, v: usize, x: &[f32]) {
        assert!(v < self.n && x.len() == self.blocks * BLOCK);
        for (b, block) in x.chunks_exact(BLOCK).enumerate() {
            let i = v * self.blocks + b;
            let mut q = [0i8; BLOCK];
            let (scale, sum) = crate::q4::quantise(block, &mut q);
            // SAFETY: block `i` belongs to vector `v`.
            unsafe {
                self.values.add(i * BLOCK).cast::<[i8; BLOCK]>().write_unaligned(q);
                self.scale.add(i).write(scale);
                self.sum.add(i).write(sum);
            }
        }
    }

    /// Block `i`'s scale and sum.
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    pub(crate) unsafe fn block(&self, i: usize) -> (f32, i32) {
        unsafe { (*self.scale.add(i), *self.sum.add(i)) }
    }
}

/// The kernel to run here. None on Arm with dot products, where ggml's KleidiAI does better.
pub fn best() -> Option<Kernel> {
    #[cfg(target_arch = "aarch64")]
    return (!std::arch::is_aarch64_feature_detected!("dotprod")).then_some(Kernel::Neon);
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    return Some(Kernel::Wasm);
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "wasm32", target_feature = "simd128"))))]
    Kernel::best()
}

/// Regroups `q8`, `rows` rows of `cols` values as ggml lays out Q8_0, into `out` of the same
/// size rounded up to whole tiles.
pub fn pack(q8: &[u8], cols: usize, rows: usize, out: &mut [u8]) {
    let blocks = cols / BLOCK;
    assert!(q8.len() == rows * blocks * Q8_BLOCK && out.len() == size(cols, rows));
    for (row, src) in q8.chunks_exact(blocks * Q8_BLOCK).enumerate() {
        let (tile, lane) = (row / TILE, row % TILE);
        for (b, block) in src.chunks_exact(Q8_BLOCK).enumerate() {
            let dst = &mut out[(tile * blocks + b) * PACKED..][..PACKED];
            dst[lane * 2..lane * 2 + 2].copy_from_slice(&block[..2]);
            for (j, four) in block[2..].chunks_exact(4).enumerate() {
                dst[TILE * 2 + j * TILE * 4 + lane * 4..][..4].copy_from_slice(four);
            }
        }
    }
}

/// Row `r` of a matrix [`pack`] laid out, `cols` wide, as floats.
pub fn row_into(packed: &[u8], cols: usize, r: usize, out: &mut [f32]) {
    assert!(out.len() == cols);
    let blocks = cols / BLOCK;
    let (tile, lane) = (r / TILE, r % TILE);
    for (b, out) in out.chunks_exact_mut(BLOCK).enumerate() {
        let src = &packed[(tile * blocks + b) * PACKED..][..PACKED];
        let scale = crate::q4::half(u16::from_le_bytes([src[lane * 2], src[lane * 2 + 1]]));
        for (j, four) in out.chunks_exact_mut(4).enumerate() {
            let q = &src[TILE * 2 + j * TILE * 4 + lane * 4..][..4];
            for (o, &q) in four.iter_mut().zip(q) {
                *o = f32::from(q as i8) * scale;
            }
        }
    }
}

/// Bytes [`pack`] writes.
pub fn size(cols: usize, rows: usize) -> usize {
    rows.div_ceil(TILE) * (cols / BLOCK) * PACKED
}

/// Writes rows `tiles` of the product of `packed` (`rows` rows, `x`'s length wide) with each of
/// `x`'s vectors: row `r` of vector `v` goes to `out[v * rows + r]`.
///
/// # Safety
/// `kernel` must be available, `out` must hold `rows * x.len()` floats, and no one else may touch
/// the rows of `tiles` while this runs.
pub unsafe fn mul(kernel: Kernel, packed: &[u8], rows: usize, x: Vectors, tiles: std::ops::Range<usize>, out: *mut f32) {
    assert!(packed.len() == size(x.blocks * BLOCK, rows) && tiles.end <= rows.div_ceil(TILE));
    #[cfg(target_arch = "x86_64")]
    unsafe {
        let n = x.n;
        for tile in tiles {
            let data = packed.as_ptr().add(tile * x.blocks * PACKED);
            let left = (rows - tile * TILE).min(TILE);
            let at = out.add(tile * TILE);
            let mut v = 0;
            while v < n {
                let to = at.add(v * rows);
                v += match (kernel, n - v) {
                    (Kernel::Avx512, 4..) => wide::<4>(data, x, v, to, rows, left),
                    (Kernel::Avx512, 2..) => wide::<2>(data, x, v, to, rows, left),
                    (Kernel::Avx512, _) => wide::<1>(data, x, v, to, rows, left),
                    (Kernel::AvxVnni, 2..) => vnni::<2>(data, x, v, to, rows, left),
                    (Kernel::AvxVnni, _) => vnni::<1>(data, x, v, to, rows, left),
                    (Kernel::Avx2, 2..) => plain::<2>(data, x, v, to, rows, left),
                    (Kernel::Avx2, _) => plain::<1>(data, x, v, to, rows, left),
                    (Kernel::Neon | Kernel::Dot | Kernel::I8mm | Kernel::Wasm, _) => unreachable!("an x86 processor"),
                };
            }
        }
    }
    #[cfg(target_arch = "aarch64")]
    unsafe {
        assert_eq!(kernel, Kernel::Neon, "unsupported processor");
        let n = x.n;
        for tile in tiles {
            let data = packed.as_ptr().add(tile * x.blocks * PACKED);
            let left = (rows - tile * TILE).min(TILE);
            let at = out.add(tile * TILE);
            let mut v = 0;
            while v < n {
                let to = at.add(v * rows);
                v += match n - v {
                    2.. => neon::<2>(data, x, v, to, rows, left),
                    _ => neon::<1>(data, x, v, to, rows, left),
                };
            }
        }
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    unsafe {
        assert_eq!(kernel, Kernel::Wasm, "unsupported processor");
        let n = x.n;
        for tile in tiles {
            let data = packed.as_ptr().add(tile * x.blocks * PACKED);
            let left = (rows - tile * TILE).min(TILE);
            let at = out.add(tile * TILE);
            let mut v = 0;
            while v < n {
                let to = at.add(v * rows);
                v += match n - v {
                    2.. => simd128::<2>(data, x, v, to, rows, left),
                    _ => simd128::<1>(data, x, v, to, rows, left),
                };
            }
        }
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", all(target_arch = "wasm32", target_feature = "simd128"))))]
    {
        let _ = (kernel, out);
        unreachable!("unsupported processor");
    }
}

/// `N` vectors from `first` against one tile of 16 rows: each row's 32 products are summed as
/// exact integers, then scaled.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn simd128<const N: usize>(mut block: *const u8, x: Vectors, first: usize, out: *mut f32, stride: usize, left: usize) -> usize {
    use std::arch::wasm32::*;
    unsafe {
        let blocks = x.blocks;
        let mut totals = [[f32x4_splat(0.0); 4]; N];
        for b in 0..blocks {
            // Each vector's eight groups of four inputs, widened once for all four rows' groups.
            let from: [[v128; BLOCK / 4]; N] = std::array::from_fn(|n| {
                let values = x.values.add((first + n) * blocks * BLOCK + b * BLOCK);
                std::array::from_fn(|j| i16x8_extend_low_i8x16(v128_load32_splat(values.add(j * 4).cast())))
            });
            let scales = [block, block.add(16)].map(|at| crate::wasm::load_halves(at.cast()));
            // Four rows at a time, so the running sums stay in registers.
            for k in 0..4 {
                let mut acc = [[i32x4_splat(0); 2]; N];
                for j in 0..BLOCK / 4 {
                    let w = v128_load(block.add(TILE * 2 + j * TILE * 4 + k * 16).cast());
                    let (low, high) = (i16x8_extend_low_i8x16(w), i16x8_extend_high_i8x16(w));
                    for n in 0..N {
                        acc[n][0] = i32x4_add(acc[n][0], i32x4_dot_i16x8(low, from[n][j]));
                        acc[n][1] = i32x4_add(acc[n][1], i32x4_dot_i16x8(high, from[n][j]));
                    }
                }
                for n in 0..N {
                    // Each row's sum arrives in two halves, two rows to a register.
                    let [a, c] = acc[n];
                    let sums = i32x4_add(i32x4_shuffle::<0, 2, 4, 6>(a, c), i32x4_shuffle::<1, 3, 5, 7>(a, c));
                    let scale = f32x4_mul(scales[k / 2][k % 2], f32x4_splat(*x.scale.add((first + n) * blocks + b)));
                    totals[n][k] = f32x4_add(totals[n][k], f32x4_mul(f32x4_convert_i32x4(sums), scale));
                }
            }
            block = block.add(PACKED);
        }
        for (n, totals) in totals.into_iter().enumerate() {
            let mut rows = [0f32; TILE];
            for (k, four) in totals.into_iter().enumerate() {
                v128_store(rows.as_mut_ptr().add(k * 4).cast(), four);
            }
            std::ptr::copy_nonoverlapping(rows.as_ptr(), out.add(n * stride), left);
        }
        N
    }
}

/// [`wide`] on plain Arm: each product of four weights and four inputs is made eight at a time,
/// with two of them summed in sixteen bits, which 127 × 127 twice still fits.
#[cfg(target_arch = "aarch64")]
unsafe fn neon<const N: usize>(mut block: *const u8, x: Vectors, first: usize, out: *mut f32, stride: usize, left: usize) -> usize {
    use std::arch::aarch64::*;
    unsafe {
        let blocks = x.blocks;
        let mut total = [[vdupq_n_f32(0.0); 4]; N];
        for b in 0..blocks {
            // Two lanes of rows to a register.
            let mut sum = [[vdupq_n_s32(0); 8]; N];
            let at = |v: usize| x.values.add((v * blocks + b) * BLOCK).cast_const();
            if N == 2 {
                dot2(block.add(TILE * 2), at(first), at(first + 1), sum.as_mut_ptr().cast());
            } else {
                for j in [0, 2, 4, 6] {
                    let group = block.add(TILE * 2 + j * TILE * 4).cast::<i8>();
                    let a: [int8x16_t; 4] = std::array::from_fn(|q| vld1q_s8(group.add(q * 16)));
                    let c: [int8x16_t; 4] = std::array::from_fn(|q| vld1q_s8(group.add(TILE * 4 + q * 16)));
                    for (k, sum) in sum.iter_mut().enumerate() {
                        let at = at(first + k).add(4 * j).cast::<i32>();
                        let xa = vreinterpret_s8_s32(vdup_n_s32(at.read_unaligned()));
                        let xc = vreinterpret_s8_s32(vdup_n_s32(at.add(1).read_unaligned()));
                        for q in 0..4 {
                            let low = vmlal_s8(vmull_s8(vget_low_s8(a[q]), xa), vget_low_s8(c[q]), xc);
                            let high = vmlal_s8(vmull_s8(vget_high_s8(a[q]), xa), vget_high_s8(c[q]), xc);
                            sum[2 * q] = vpadalq_s16(sum[2 * q], low);
                            sum[2 * q + 1] = vpadalq_s16(sum[2 * q + 1], high);
                        }
                    }
                }
            }
            let scales: [float32x4_t; 4] = std::array::from_fn(|q| widen(vld1_u16(block.add(q * 8).cast())));
            for (k, (total, sum)) in total.iter_mut().zip(&sum).enumerate() {
                let (xs, _) = x.block((first + k) * blocks + b);
                for q in 0..4 {
                    let value = vpaddq_s32(sum[2 * q], sum[2 * q + 1]);
                    total[q] = vfmaq_f32(total[q], vcvtq_f32_s32(value), vmulq_n_f32(scales[q], xs));
                }
            }
            block = block.add(PACKED);
        }
        for (k, total) in total.into_iter().enumerate() {
            let mut lanes = [0f32; TILE];
            for (q, total) in total.into_iter().enumerate() {
                vst1q_f32(lanes.as_mut_ptr().add(q * 4), total);
            }
            std::ptr::copy_nonoverlapping(lanes.as_ptr(), out.add(k * stride), left);
        }
    }
    N
}

/// Two rows of weights (`$w`, then `$v` for the next four elements) times one vector's two groups.
/// Each result is read four instructions after it is made, which an in-order core needs.
#[cfg(target_arch = "aarch64")]
macro_rules! pair {
    ($w0:literal, $w1:literal, $v0:literal, $v1:literal, $x:literal, $y:literal, $s0:literal, $s1:literal, $s2:literal, $s3:literal) => {
        concat!(
            "smull v12.8h, ", $w0, ".8b, ", $x, ".8b\n",
            "smull2 v13.8h, ", $w0, ".16b, ", $x, ".16b\n",
            "smull v14.8h, ", $w1, ".8b, ", $x, ".8b\n",
            "smull2 v15.8h, ", $w1, ".16b, ", $x, ".16b\n",
            "smlal v12.8h, ", $v0, ".8b, ", $y, ".8b\n",
            "smlal2 v13.8h, ", $v0, ".16b, ", $y, ".16b\n",
            "smlal v14.8h, ", $v1, ".8b, ", $y, ".8b\n",
            "smlal2 v15.8h, ", $v1, ".16b, ", $y, ".16b\n",
            "sadalp ", $s0, ".4s, v12.8h\n",
            "sadalp ", $s1, ".4s, v13.8h\n",
            "sadalp ", $s2, ".4s, v14.8h\n",
            "sadalp ", $s3, ".4s, v15.8h\n",
        )
    };
}

/// One tile's block against two vectors' blocks: eight sums of two rows each per vector, into
/// `out`'s 64 integers.
///
/// # Safety
/// `weights` holds the block's 512 bytes, `x0` and `x1` 32 each.
#[cfg(target_arch = "aarch64")]
#[inline(never)]
unsafe fn dot2(weights: *const u8, x0: *const i8, x1: *const i8, out: *mut i32) {
    // SAFETY: four turns read 128 bytes of weights and 8 of each vector.
    unsafe {
        std::arch::asm!(
            "movi v16.4s, #0", "movi v17.4s, #0", "movi v18.4s, #0", "movi v19.4s, #0",
            "movi v20.4s, #0", "movi v21.4s, #0", "movi v22.4s, #0", "movi v23.4s, #0",
            "movi v24.4s, #0", "movi v25.4s, #0", "movi v26.4s, #0", "movi v27.4s, #0",
            "movi v28.4s, #0", "movi v29.4s, #0", "movi v30.4s, #0", "movi v31.4s, #0",
            "mov {turns:w}, #4",
            "2:",
            "ld1 {{v0.16b, v1.16b, v2.16b, v3.16b}}, [{w}], #64",
            "ld1r {{v8.4s}}, [{x0}], #4",
            "ld1r {{v10.4s}}, [{x1}], #4",
            "ld1 {{v4.16b, v5.16b, v6.16b, v7.16b}}, [{w}], #64",
            "ld1r {{v9.4s}}, [{x0}], #4",
            "ld1r {{v11.4s}}, [{x1}], #4",
            "prfm pldl1keep, [{w}, #320]",
            pair!("v0", "v1", "v4", "v5", "v8", "v9", "v16", "v17", "v18", "v19"),
            pair!("v2", "v3", "v6", "v7", "v8", "v9", "v20", "v21", "v22", "v23"),
            pair!("v0", "v1", "v4", "v5", "v10", "v11", "v24", "v25", "v26", "v27"),
            pair!("v2", "v3", "v6", "v7", "v10", "v11", "v28", "v29", "v30", "v31"),
            "subs {turns:w}, {turns:w}, #1",
            "b.ne 2b",
            "st1 {{v16.4s, v17.4s, v18.4s, v19.4s}}, [{out}], #64",
            "st1 {{v20.4s, v21.4s, v22.4s, v23.4s}}, [{out}], #64",
            "st1 {{v24.4s, v25.4s, v26.4s, v27.4s}}, [{out}], #64",
            "st1 {{v28.4s, v29.4s, v30.4s, v31.4s}}, [{out}], #64",
            w = inout(reg) weights => _,
            x0 = inout(reg) x0 => _,
            x1 = inout(reg) x1 => _,
            out = inout(reg) out => _,
            turns = out(reg) _,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            out("v24") _, out("v25") _, out("v26") _, out("v27") _, out("v28") _, out("v29") _, out("v30") _, out("v31") _,
            options(nostack),
        );
    }
}

/// Four half floats as floats. `fcvtl` is in every Arm64, though Rust's intrinsic for it is not
/// yet stable.
#[cfg(target_arch = "aarch64")]
#[inline]
fn widen(half: std::arch::aarch64::uint16x4_t) -> std::arch::aarch64::float32x4_t {
    let out;
    // SAFETY: a register-to-register conversion.
    unsafe { std::arch::asm!("fcvtl {out:v}.4s, {half:v}.4h", out = out(vreg) out, half = in(vreg) half, options(pure, nomem, nostack)) };
    out
}

/// One tile against `N` vectors from `first`, row `r` of vector `k` to `out[k * stride + r]`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni,f16c")]
unsafe fn wide<const N: usize>(mut block: *const u8, x: Vectors, first: usize, out: *mut f32, stride: usize, left: usize) -> usize {
    use std::arch::x86_64::*;
    unsafe {
        let blocks = x.blocks;
        // `vpdpbusd` wants one side unsigned: the weights go up by 128 and the sum comes back down.
        let flip = _mm512_set1_epi8(-128);
        let mut total = [_mm512_setzero_ps(); N];
        for b in 0..blocks {
            let mut sum = [_mm512_setzero_si512(); N];
            for j in 0..8 {
                let w = _mm512_xor_si512(_mm512_loadu_si512(block.add(TILE * 2 + j * 64).cast()), flip);
                for (k, sum) in sum.iter_mut().enumerate() {
                    let at = x.values.add(((first + k) * blocks + b) * BLOCK + 4 * j).cast::<i32>();
                    *sum = _mm512_dpbusd_epi32(*sum, w, _mm512_set1_epi32(at.read_unaligned()));
                }
            }
            let scale = _mm512_cvtph_ps(_mm256_loadu_si256(block.cast()));
            for (k, (total, sum)) in total.iter_mut().zip(sum).enumerate() {
                let (xs, bias) = x.block((first + k) * blocks + b);
                let value = _mm512_sub_epi32(sum, _mm512_set1_epi32(bias * 128));
                *total = _mm512_fmadd_ps(_mm512_cvtepi32_ps(value), _mm512_mul_ps(scale, _mm512_set1_ps(xs)), *total);
            }
            block = block.add(PACKED);
        }
        let mask = (u32::MAX >> (32 - left)) as __mmask16;
        for (k, total) in total.into_iter().enumerate() {
            _mm512_mask_storeu_ps(out.add(k * stride), mask, total);
        }
    }
    N
}

/// [`wide`] eight lanes at a time. `$dot` adds the products of four signed bytes of weights and
/// four of input to each lane of a sum.
macro_rules! narrow {
    ($name:ident, $features:literal, $dot:ident) => {
        #[cfg(target_arch = "x86_64")]
        #[target_feature(enable = $features)]
        // Parallel arrays indexed by vector.
        #[allow(clippy::needless_range_loop)]
        unsafe fn $name<const N: usize>(mut block: *const u8, x: Vectors, first: usize, out: *mut f32, stride: usize, left: usize) -> usize {
            use std::arch::x86_64::*;
            unsafe {
                let blocks = x.blocks;
                let mut total = [[_mm256_setzero_ps(); N]; 2];
                for b in 0..blocks {
                    let mut sum = [[_mm256_setzero_si256(); N]; 2];
                    for j in 0..8 {
                        for (half, sum) in sum.iter_mut().enumerate() {
                            let w = _mm256_loadu_si256(block.add(TILE * 2 + j * 64 + half * 32).cast());
                            for (k, sum) in sum.iter_mut().enumerate() {
                                let at = x.values.add(((first + k) * blocks + b) * BLOCK + 4 * j).cast::<i32>();
                                *sum = $dot(*sum, w, _mm256_set1_epi32(at.read_unaligned()));
                            }
                        }
                    }
                    for half in 0..2 {
                        let scale = _mm256_cvtph_ps(_mm_loadu_si128(block.add(half * 16).cast()));
                        for k in 0..N {
                            let (xs, _) = x.block((first + k) * blocks + b);
                            let s = _mm256_mul_ps(scale, _mm256_set1_ps(xs));
                            total[half][k] = _mm256_fmadd_ps(_mm256_cvtepi32_ps(sum[half][k]), s, total[half][k]);
                        }
                    }
                    block = block.add(PACKED);
                }
                for k in 0..N {
                    let mut lanes = [0f32; TILE];
                    _mm256_storeu_ps(lanes.as_mut_ptr(), total[0][k]);
                    _mm256_storeu_ps(lanes.as_mut_ptr().add(TILE / 2), total[1][k]);
                    std::ptr::copy_nonoverlapping(lanes.as_ptr(), out.add(k * stride), left);
                }
            }
            N
        }
    };
}

narrow!(vnni, "avx2,avxvnni,fma,f16c", dot_vnni);
narrow!(plain, "avx2,fma,f16c", dot_avx2);

/// Signed by signed: the weight's sign moves to the input, leaving `vpdpbusd` its unsigned side.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avxvnni")]
#[inline]
fn dot_vnni(sum: std::arch::x86_64::__m256i, w: std::arch::x86_64::__m256i, x: std::arch::x86_64::__m256i) -> std::arch::x86_64::__m256i {
    use std::arch::x86_64::*;
    _mm256_dpbusd_avx_epi32(sum, _mm256_sign_epi8(w, w), _mm256_sign_epi8(x, w))
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn dot_avx2(sum: std::arch::x86_64::__m256i, w: std::arch::x86_64::__m256i, x: std::arch::x86_64::__m256i) -> std::arch::x86_64::__m256i {
    use std::arch::x86_64::*;
    let pairs = _mm256_maddubs_epi16(_mm256_sign_epi8(w, w), _mm256_sign_epi8(x, w));
    _mm256_add_epi32(sum, _mm256_madd_epi16(pairs, _mm256_set1_epi16(1)))
}

/// Writes row `r` of `packed` as floats into `out`.
pub fn row(packed: &[u8], blocks: usize, r: usize, out: &mut [f32]) {
    let (tile, lane) = (r / TILE, r % TILE);
    for (b, out) in out.chunks_exact_mut(BLOCK).enumerate() {
        let block = &packed[(tile * blocks + b) * PACKED..][..PACKED];
        let scale = half(u16::from_le_bytes([block[lane * 2], block[lane * 2 + 1]]));
        for (j, four) in out.chunks_exact_mut(4).enumerate() {
            for (c, out) in four.iter_mut().enumerate() {
                *out = f32::from(block[TILE * 2 + j * TILE * 4 + lane * 4 + c] as i8) * scale;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *seed >> 33
    }

    #[test]
    fn matches_the_plain_product() {
        let mut seed = 11;
        for kernel in [Kernel::Avx512, Kernel::AvxVnni, Kernel::Avx2, Kernel::Neon, Kernel::Wasm].into_iter().filter(|k| k.available()) {
            for (cols, rows, vectors) in [(32, 1, 1), (64, 16, 2), (96, 17, 3), (128, 33, 7), (256, 50, 9)] {
                let blocks = cols / BLOCK;
                let q8: Vec<u8> = (0..rows * blocks)
                    .flat_map(|_| {
                        let scale = 0x3000u16 + (noise(&mut seed) % 0x0800) as u16;
                        let mut block = scale.to_le_bytes().to_vec();
                        block.extend((0..32).map(|_| (noise(&mut seed) % 255) as u8).map(|v| v.wrapping_add(0x81)));
                        block
                    })
                    .collect();
                let x: Vec<f32> = (0..cols * vectors).map(|_| (noise(&mut seed) % 2000) as f32 / 500.0 - 2.0).collect();
                let mut packed = vec![0; size(cols, rows)];
                pack(&q8, cols, rows, &mut packed);
                let mut values = vec![0i8; cols * vectors];
                let mut scales = vec![0f32; blocks * vectors];
                let mut sums = vec![0i32; blocks * vectors];
                let q = Vectors { blocks, n: vectors, values: values.as_mut_ptr(), scale: scales.as_mut_ptr(), sum: sums.as_mut_ptr() };
                for (v, x) in x.chunks_exact(cols).enumerate() {
                    // SAFETY: the scratch holds every vector.
                    unsafe { q.set(v, x) };
                }
                let mut out = vec![f32::NAN; rows * vectors];
                // SAFETY: `out` holds rows × vectors, and nothing else touches it.
                unsafe { mul(kernel, &packed, rows, q, 0..rows.div_ceil(TILE), out.as_mut_ptr()) };
                let mut floats = vec![0.0; cols];
                for r in 0..rows {
                    row(&packed, blocks, r, &mut floats);
                    for v in 0..vectors {
                        let mut want = 0f32;
                        for b in 0..blocks {
                            let xs = scales[v * blocks + b];
                            let block = &q8[(r * blocks + b) * Q8_BLOCK..][..Q8_BLOCK];
                            // SAFETY: inside the vectors just quantised.
                            let dot: i32 = (0..BLOCK).map(|e| i32::from(block[2 + e] as i8) * i32::from(unsafe { *q.values.add((v * blocks + b) * BLOCK + e) })).sum();
                            let ws = half(u16::from_le_bytes([block[0], block[1]]));
                            for e in 0..BLOCK {
                                assert_eq!(floats[b * BLOCK + e], f32::from(block[2 + e] as i8) * ws);
                            }
                            want += dot as f32 * (ws * xs);
                        }
                        let got = out[v * rows + r];
                        assert!((got - want).abs() <= want.abs() * 1e-5 + 1e-2, "{kernel:?} {cols}x{rows} v{v} r{r}: {got} vs {want}");
                    }
                }
            }
        }
    }
}

//! Five-bit (ggml's Q5_0) matrices times float vectors, as [`crate::q8`] multiplies eight-bit
//! ones and to the same bit, in two thirds of the memory. x86 only.

use crate::q4::{Kernel, half};
use crate::q8::Vectors;

const BLOCK: usize = 32;
const TILE: usize = 16;
/// Where a tile's block keeps its parts: 16 half-float scales, a byte of high bits to each lane
/// of 16 rows by 4 weights (bit `j` for group `j`), then the low nibbles, 64 bytes to a pair of
/// groups `j` and `j + 4`.
const HIGH: usize = TILE * 2;
const LOW: usize = HIGH + TILE * 4;
const PACKED: usize = LOW + TILE * BLOCK / 2;
/// ggml's Q5_0 block: a half-float scale, 32 high bits and 32 nibbles.
const Q5_BLOCK: usize = 2 + 4 + BLOCK / 2;

/// The kernel to run here, where there is one.
pub fn best() -> Option<Kernel> {
    Kernel::best().filter(|k| matches!(k, Kernel::Avx512 | Kernel::AvxVnni | Kernel::Avx2))
}

/// Bytes [`pack`] writes.
pub fn size(cols: usize, rows: usize) -> usize {
    rows.div_ceil(TILE) * (cols / BLOCK) * PACKED
}

/// Regroups `q5`, `rows` rows of `cols` values as ggml lays out Q5_0, into `out`, zeroed and of
/// [`size`] bytes. A lane past the last row is never read back.
pub fn pack(q5: &[u8], cols: usize, rows: usize, out: &mut [u8]) {
    let blocks = cols / BLOCK;
    assert!(q5.len() == rows * blocks * Q5_BLOCK && out.len() == size(cols, rows));
    for (row, src) in q5.chunks_exact(blocks * Q5_BLOCK).enumerate() {
        let (tile, lane) = (row / TILE, row % TILE);
        for (b, block) in src.chunks_exact(Q5_BLOCK).enumerate() {
            let dst = &mut out[(tile * blocks + b) * PACKED..][..PACKED];
            dst[lane * 2..lane * 2 + 2].copy_from_slice(&block[..2]);
            let mut high = u32::from_le_bytes([block[2], block[3], block[4], block[5]]);
            let lanes = &mut dst[HIGH + lane * 4..][..4];
            let mut bits = u32::from_le_bytes([lanes[0], lanes[1], lanes[2], lanes[3]]);
            for j in 0..8 {
                // Four bits spread to the low bit of four bytes.
                bits |= ((high & 15).wrapping_mul(0x0020_4081) & 0x0101_0101) << j;
                high >>= 4;
            }
            lanes.copy_from_slice(&bits.to_le_bytes());
            // ggml's byte `i` holds value `i` low and value `i + 16` high, as ours do.
            for (j, four) in block[6..].chunks_exact(4).enumerate() {
                dst[LOW + j * TILE * 4 + lane * 4..][..4].copy_from_slice(four);
            }
        }
    }
}

/// Value `e` of the row in `lane` of one tile's block, unscaled.
fn value(block: &[u8], lane: usize, e: usize) -> i8 {
    let (j, at) = (e / 4, lane * 4 + e % 4);
    let low = block[LOW + (j % 4) * TILE * 4 + at] >> (4 * (j / 4)) & 15;
    (low | (block[HIGH + at] >> j & 1) << 4) as i8 - 16
}

/// Row `r` of a matrix [`pack`] laid out, `cols` wide, as floats.
pub fn row_into(packed: &[u8], cols: usize, r: usize, out: &mut [f32]) {
    assert!(out.len() == cols);
    let blocks = cols / BLOCK;
    let (tile, lane) = (r / TILE, r % TILE);
    for (b, out) in out.chunks_exact_mut(BLOCK).enumerate() {
        let src = &packed[(tile * blocks + b) * PACKED..][..PACKED];
        let scale = half(u16::from_le_bytes([src[lane * 2], src[lane * 2 + 1]]));
        for (e, o) in out.iter_mut().enumerate() {
            *o = f32::from(value(src, lane, e)) * scale;
        }
    }
}

/// [`crate::q8::mul`] for a matrix [`pack`] laid out.
///
/// # Safety
/// As [`crate::q8::mul`].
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
                    (Kernel::Avx512, 8..) => wide::<8>(data, x, v, to, rows, left),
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
    #[cfg(not(target_arch = "x86_64"))]
    {
        let _ = (kernel, out);
        unreachable!("unsupported processor");
    }
}

/// One tile against `N` vectors from `first`, row `r` of vector `k` to `out[k * stride + r]`.
/// A weight is kept 16 up, which suits `vpdpbusd`'s unsigned side.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni,f16c")]
unsafe fn wide<const N: usize>(mut block: *const u8, x: Vectors, first: usize, out: *mut f32, stride: usize, left: usize) -> usize {
    use std::arch::x86_64::*;
    unsafe {
        let blocks = x.blocks;
        let nibble = _mm512_set1_epi8(15);
        let fifth = _mm512_set1_epi8(16);
        let mut total = [_mm512_setzero_ps(); N];
        for b in 0..blocks {
            let mut sum = [_mm512_setzero_si512(); N];
            let high = _mm512_loadu_si512(block.add(HIGH).cast());
            // `a | (b & c)`, the fifth bit laid over the nibble.
            macro_rules! group {
                ($j:literal, $low:expr, $bit:expr) => {{
                    let w = _mm512_ternarylogic_epi32::<0xf8>(_mm512_and_si512($low, nibble), $bit, fifth);
                    for (k, sum) in sum.iter_mut().enumerate() {
                        let at = x.values.add(((first + k) * blocks + b) * BLOCK + 4 * $j).cast::<i32>();
                        *sum = _mm512_dpbusd_epi32(*sum, w, _mm512_set1_epi32(at.read_unaligned()));
                    }
                }};
            }
            macro_rules! pair {
                ($j:literal, $other:literal, $up:literal) => {{
                    let n = _mm512_loadu_si512(block.add(LOW + $j * 64).cast());
                    group!($j, n, _mm512_slli_epi16::<$up>(high));
                    group!($other, _mm512_srli_epi16::<4>(n), _mm512_srli_epi16::<$j>(high));
                }};
            }
            pair!(0, 4, 4);
            pair!(1, 5, 3);
            pair!(2, 6, 2);
            pair!(3, 7, 1);
            let scale = _mm512_cvtph_ps(_mm256_loadu_si256(block.cast()));
            for (k, (total, sum)) in total.iter_mut().zip(sum).enumerate() {
                let (xs, bias) = x.block((first + k) * blocks + b);
                let value = _mm512_sub_epi32(sum, _mm512_set1_epi32(bias * 16));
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

/// [`wide`] eight lanes at a time.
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
                let nibble = _mm256_set1_epi8(15);
                let fifth = _mm256_set1_epi8(16);
                let mut total = [[_mm256_setzero_ps(); N]; 2];
                for b in 0..blocks {
                    let mut sum = [[_mm256_setzero_si256(); N]; 2];
                    for (half, sum) in sum.iter_mut().enumerate() {
                        let high = _mm256_loadu_si256(block.add(HIGH + half * 32).cast());
                        macro_rules! group {
                            ($j:literal, $low:expr, $bit:expr) => {{
                                let w = _mm256_or_si256(_mm256_and_si256($low, nibble), _mm256_and_si256($bit, fifth));
                                for (k, sum) in sum.iter_mut().enumerate() {
                                    let at = x.values.add(((first + k) * blocks + b) * BLOCK + 4 * $j).cast::<i32>();
                                    *sum = $dot(*sum, w, _mm256_set1_epi32(at.read_unaligned()));
                                }
                            }};
                        }
                        macro_rules! pair {
                            ($j:literal, $other:literal, $up:literal) => {{
                                let n = _mm256_loadu_si256(block.add(LOW + $j * 64 + half * 32).cast());
                                group!($j, n, _mm256_slli_epi16::<$up>(high));
                                group!($other, _mm256_srli_epi16::<4>(n), _mm256_srli_epi16::<$j>(high));
                            }};
                        }
                        pair!(0, 4, 4);
                        pair!(1, 5, 3);
                        pair!(2, 6, 2);
                        pair!(3, 7, 1);
                    }
                    for half in 0..2 {
                        let scale = _mm256_cvtph_ps(_mm_loadu_si128(block.add(half * 16).cast()));
                        for k in 0..N {
                            let (xs, bias) = x.block((first + k) * blocks + b);
                            let value = _mm256_sub_epi32(sum[half][k], _mm256_set1_epi32(bias * 16));
                            let s = _mm256_mul_ps(scale, _mm256_set1_ps(xs));
                            total[half][k] = _mm256_fmadd_ps(_mm256_cvtepi32_ps(value), s, total[half][k]);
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

/// Unsigned weights of at most 31 by signed inputs, four to a lane.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avxvnni")]
#[inline]
fn dot_vnni(sum: std::arch::x86_64::__m256i, w: std::arch::x86_64::__m256i, x: std::arch::x86_64::__m256i) -> std::arch::x86_64::__m256i {
    std::arch::x86_64::_mm256_dpbusd_avx_epi32(sum, w, x)
}

/// As [`dot_vnni`]: two products of 31 and 127 fit the sixteen bits they are summed in.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn dot_avx2(sum: std::arch::x86_64::__m256i, w: std::arch::x86_64::__m256i, x: std::arch::x86_64::__m256i) -> std::arch::x86_64::__m256i {
    use std::arch::x86_64::*;
    _mm256_add_epi32(sum, _mm256_madd_epi16(_mm256_maddubs_epi16(w, x), _mm256_set1_epi16(1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::q8;

    fn noise(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *seed >> 33
    }

    #[test]
    fn matches_the_eight_bit_product_to_the_bit() {
        let mut seed = 5;
        for kernel in [Kernel::Avx512, Kernel::AvxVnni, Kernel::Avx2].into_iter().filter(|k| k.available()) {
            for (cols, rows, vectors) in [(32, 1, 1), (64, 16, 2), (96, 17, 3), (128, 33, 7), (256, 50, 9)] {
                let blocks = cols / BLOCK;
                let (mut q5, mut wide) = (Vec::new(), Vec::new());
                for _ in 0..rows * blocks {
                    let scale = 0x3000u16 + (noise(&mut seed) % 0x0800) as u16;
                    let high = noise(&mut seed) as u32 ^ ((noise(&mut seed) as u32) << 31);
                    let low: [u8; 16] = std::array::from_fn(|_| noise(&mut seed) as u8);
                    q5.extend(scale.to_le_bytes());
                    q5.extend(high.to_le_bytes());
                    q5.extend(low);
                    wide.extend(scale.to_le_bytes());
                    wide.extend((0..BLOCK).map(|e| {
                        let nibble = low[e % 16] >> (4 * (e / 16)) & 15;
                        ((nibble | ((high >> e & 1) as u8) << 4) as i8 - 16) as u8
                    }));
                }
                let x: Vec<f32> = (0..cols * vectors).map(|_| (noise(&mut seed) % 2000) as f32 / 500.0 - 2.0).collect();
                let mut packed = vec![0; size(cols, rows)];
                pack(&q5, cols, rows, &mut packed);
                let mut eight = vec![0; q8::size(cols, rows)];
                q8::pack(&wide, cols, rows, &mut eight);
                let mut values = vec![0i8; cols * vectors];
                let mut scales = vec![0f32; blocks * vectors];
                let mut sums = vec![0i32; blocks * vectors];
                let q = Vectors { blocks, n: vectors, values: values.as_mut_ptr(), scale: scales.as_mut_ptr(), sum: sums.as_mut_ptr() };
                for (v, x) in x.chunks_exact(cols).enumerate() {
                    // SAFETY: the scratch holds every vector.
                    unsafe { q.set(v, x) };
                }
                let (mut out, mut want) = (vec![f32::NAN; rows * vectors], vec![f32::NAN; rows * vectors]);
                // SAFETY: both hold rows × vectors, and nothing else touches them.
                unsafe {
                    mul(kernel, &packed, rows, q, 0..rows.div_ceil(TILE), out.as_mut_ptr());
                    q8::mul(kernel, &eight, rows, q, 0..rows.div_ceil(TILE), want.as_mut_ptr());
                }
                assert!(out.iter().zip(&want).all(|(a, b)| a.to_bits() == b.to_bits()), "{kernel:?} {cols}x{rows}x{vectors}");
                let (mut a, mut b) = (vec![0.0; cols], vec![0.0; cols]);
                for r in 0..rows {
                    row_into(&packed, cols, r, &mut a);
                    q8::row_into(&eight, cols, r, &mut b);
                    assert_eq!(a, b, "row {r}");
                }
            }
        }
    }

}

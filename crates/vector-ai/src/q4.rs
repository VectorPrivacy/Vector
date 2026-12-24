//! Four-bit (ggml's Q4_0) matrices times float vectors, using AVX-512 VNNI where the CPU has it.
//! The weights are regrouped into tiles of 16 rows, so one register holds a row in each lane.

/// Columns in a ggml block, which shares one scale.
const BLOCK: usize = 32;
/// Rows in a tile.
const TILE: usize = 16;
/// A tile's block: 16 half-float scales, then 16 rows of 32 nibbles.
const PACKED: usize = TILE * 2 + TILE * BLOCK / 2;
/// ggml's Q4_0 block: a half-float scale and 32 nibbles.
const Q4_BLOCK: usize = 2 + BLOCK / 2;

/// Whether [`Matrix::mul`] can run here.
pub fn supported() -> bool {
    #[cfg(target_arch = "x86_64")]
    return std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512vnni")
        && std::arch::is_x86_feature_detected!("f16c");
    #[cfg(not(target_arch = "x86_64"))]
    false
}

pub struct Matrix {
    rows: usize,
    blocks: usize,
    data: Vec<u8>,
}

impl Matrix {
    /// `q4` holds `rows` rows of `cols` values as ggml lays out Q4_0. `None` where the sizes
    /// don't agree.
    pub fn pack(q4: &[u8], cols: usize, rows: usize) -> Option<Matrix> {
        let blocks = cols / BLOCK;
        if blocks == 0 || !cols.is_multiple_of(BLOCK) || rows == 0 || q4.len() != rows.checked_mul(blocks)?.checked_mul(Q4_BLOCK)? {
            return None;
        }
        let tiles = rows.div_ceil(TILE);
        let mut data = vec![0u8; tiles * blocks * PACKED];
        for (row, src) in q4.chunks_exact(blocks * Q4_BLOCK).enumerate() {
            let (tile, lane) = (row / TILE, row % TILE);
            for (b, block) in src.chunks_exact(Q4_BLOCK).enumerate() {
                let dst = &mut data[(tile * blocks + b) * PACKED..][..PACKED];
                dst[lane * 2..lane * 2 + 2].copy_from_slice(&block[..2]);
                // Element `i` is the low nibble of byte `i`, or the high nibble of byte `i - 16`.
                let value = |i: usize| (block[2 + i % 16] >> (4 * (i / 16))) & 0x0F;
                for j in 0..4 {
                    for c in 0..4 {
                        dst[TILE * 2 + j * 64 + lane * 4 + c] = value(8 * j + c) | value(8 * j + 4 + c) << 4;
                    }
                }
            }
        }
        Some(Matrix { rows, blocks, data })
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.blocks * BLOCK
    }

    /// Row tiles, the unit [`Matrix::mul`] is split by.
    pub fn tiles(&self) -> usize {
        self.rows.div_ceil(TILE)
    }

    /// Writes rows `tiles` of the product with each of `x`'s vectors: row `r` of vector `v` goes
    /// to `out[v * rows + r]`.
    ///
    /// # Safety
    /// `out` must hold `rows * x.len()` floats, and no one else may touch the rows of `tiles`
    /// while this runs. [`supported`] must be true.
    pub unsafe fn mul(&self, x: &Vectors, tiles: std::ops::Range<usize>, out: *mut f32) {
        assert_eq!(x.blocks, self.blocks, "vector length");
        assert!(tiles.end <= self.tiles());
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let n = x.len();
            for tile in tiles {
                let mut v = 0;
                while v + 4 <= n {
                    self.tile::<4>(x, v, tile, out);
                    v += 4;
                }
                match n - v {
                    3 => self.tile::<3>(x, v, tile, out),
                    2 => self.tile::<2>(x, v, tile, out),
                    1 => self.tile::<1>(x, v, tile, out),
                    _ => {}
                }
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            let _ = out;
            unreachable!("unsupported processor");
        }
    }

    /// One tile against `N` vectors, which share the unpacking of the weights.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx512f,avx512bw,avx512vnni,f16c")]
    unsafe fn tile<const N: usize>(&self, x: &Vectors, first: usize, tile: usize, out: *mut f32) {
        use std::arch::x86_64::*;
        unsafe {
            let nibble = _mm512_set1_epi8(0x0F);
            let mut total = [_mm512_setzero_ps(); N];
            let mut block = self.data.as_ptr().add(tile * self.blocks * PACKED);
            for b in 0..self.blocks {
                let scale = _mm512_cvtph_ps(_mm256_loadu_si256(block.cast()));
                let mut sum = [_mm512_setzero_si512(); N];
                for j in 0..4 {
                    let packed = _mm512_loadu_si512(block.add(TILE * 2 + j * 64).cast());
                    let lo = _mm512_and_si512(packed, nibble);
                    let hi = _mm512_and_si512(_mm512_srli_epi16(packed, 4), nibble);
                    for k in 0..N {
                        let v = first + k;
                        let at = x.values.as_ptr().add((v * self.blocks + b) * BLOCK + 8 * j).cast::<i32>();
                        sum[k] = _mm512_dpbusd_epi32(sum[k], lo, _mm512_set1_epi32(at.read_unaligned()));
                        sum[k] = _mm512_dpbusd_epi32(sum[k], hi, _mm512_set1_epi32(at.add(1).read_unaligned()));
                    }
                }
                for k in 0..N {
                    let i = (first + k) * self.blocks + b;
                    // The nibbles are unsigned, eight above the weights they stand for.
                    let value = _mm512_sub_epi32(sum[k], _mm512_set1_epi32(x.bias[i]));
                    let s = _mm512_mul_ps(scale, _mm512_set1_ps(x.scale[i]));
                    total[k] = _mm512_fmadd_ps(_mm512_cvtepi32_ps(value), s, total[k]);
                }
                block = block.add(PACKED);
            }
            let row = tile * TILE;
            let mask = (u32::MAX >> (32 - (self.rows - row).min(TILE))) as __mmask16;
            for k in 0..N {
                _mm512_mask_storeu_ps(out.add((first + k) * self.rows + row), mask, total[k]);
            }
        }
    }
}

/// Float vectors quantised to ggml's Q8_0, as its own products take them.
#[derive(Default)]
pub struct Vectors {
    blocks: usize,
    values: Vec<i8>,
    scale: Vec<f32>,
    /// Eight times each block's sum.
    bias: Vec<i32>,
}

impl Vectors {
    pub fn len(&self) -> usize {
        self.scale.len().checked_div(self.blocks).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Takes `x` as vectors of `cols` values each, reusing what this already holds.
    pub fn set(&mut self, x: &[f32], cols: usize) {
        assert!(cols > 0 && cols.is_multiple_of(BLOCK) && x.len().is_multiple_of(cols));
        self.blocks = cols / BLOCK;
        self.values.clear();
        self.scale.clear();
        self.bias.clear();
        for block in x.chunks_exact(BLOCK) {
            let max = block.iter().fold(0f32, |m, &v| m.max(v.abs()));
            let to = if max != 0.0 { 127.0 / max } else { 0.0 };
            let mut sum = 0i32;
            self.values.extend(block.iter().map(|&v| {
                let q = (v * to).round_ties_even() as i8;
                sum += i32::from(q);
                q
            }));
            self.scale.push(if to != 0.0 { 1.0 / to } else { 0.0 });
            self.bias.push(8 * sum);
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

    fn half(v: u16) -> f32 {
        // The test's scales are normal half floats.
        f32::from_bits(u32::from(v & 0x8000) << 16 | (u32::from(v & 0x7FFF) << 13) + (112 << 23))
    }

    #[test]
    fn matches_the_plain_product() {
        if !supported() {
            return;
        }
        let mut seed = 7;
        for (cols, rows, vectors) in [(32, 1, 1), (64, 16, 2), (96, 17, 3), (128, 33, 4), (256, 50, 9)] {
            let q4: Vec<u8> = (0..rows * cols / BLOCK)
                .flat_map(|_| {
                    let scale = 0x3000u16 + (noise(&mut seed) % 0x0800) as u16;
                    let mut block = scale.to_le_bytes().to_vec();
                    block.extend((0..16).map(|_| noise(&mut seed) as u8));
                    block
                })
                .collect();
            let x: Vec<f32> = (0..cols * vectors).map(|_| (noise(&mut seed) % 2000) as f32 / 500.0 - 2.0).collect();
            let m = Matrix::pack(&q4, cols, rows).unwrap();
            let mut q = Vectors::default();
            q.set(&x, cols);
            let mut out = vec![f32::NAN; rows * vectors];
            // SAFETY: `out` holds rows × vectors, and nothing else touches it.
            unsafe { m.mul(&q, 0..m.tiles(), out.as_mut_ptr()) };
            for v in 0..vectors {
                for r in 0..rows {
                    let mut want = 0f32;
                    for b in 0..cols / BLOCK {
                        let block = &q4[(r * (cols / BLOCK) + b) * Q4_BLOCK..][..Q4_BLOCK];
                        let i = v * (cols / BLOCK) + b;
                        let dot: i32 = (0..BLOCK).map(|e| (i32::from((block[2 + e % 16] >> (4 * (e / 16))) & 15) - 8) * i32::from(q.values[i * BLOCK + e])).sum();
                        want += dot as f32 * (half(u16::from_le_bytes([block[0], block[1]])) * q.scale[i]);
                    }
                    let got = out[v * rows + r];
                    assert!((got - want).abs() <= want.abs() * 1e-5 + 1e-4, "{cols}x{rows} v{v} r{r}: {got} vs {want}");
                }
            }
        }
    }

    #[test]
    fn refuses_sizes_that_disagree() {
        assert!(Matrix::pack(&[0; 18], 32, 2).is_none());
        assert!(Matrix::pack(&[0; 18], 31, 1).is_none());
        assert!(Matrix::pack(&[], 32, 0).is_none());
    }
}

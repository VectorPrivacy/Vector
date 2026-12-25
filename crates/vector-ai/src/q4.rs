//! Four-bit (ggml's Q4_0) matrices times float vectors. The weights are regrouped into tiles of 16
//! rows, so a register holds a row in each lane: a whole tile with AVX-512, half of one with AVX2.

/// Columns in a ggml block, which shares one scale.
const BLOCK: usize = 32;
/// Rows in a tile.
const TILE: usize = 16;
/// A tile's block: 16 half-float scales, then 16 rows of 32 nibbles.
const PACKED: usize = TILE * 2 + TILE * BLOCK / 2;
/// ggml's Q4_0 block: a half-float scale and 32 nibbles.
const Q4_BLOCK: usize = 2 + BLOCK / 2;

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

/// The instructions [`Matrix::mul`] runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kernel {
    /// AVX-512 VNNI: server Intel, Ryzen 7000 and newer.
    Avx512,
    /// 256-bit AVX-VNNI: Intel's desktop and laptop chips since the 12th generation.
    AvxVnni,
    /// Everything else since Haswell and Excavator.
    Avx2,
    /// Arm without the dot-product instructions; [`crate::q8`] only.
    Neon,
}

impl Kernel {
    /// Fastest first.
    pub const ALL: [Kernel; 3] = [Kernel::Avx512, Kernel::AvxVnni, Kernel::Avx2];

    pub fn available(self) -> bool {
        #[cfg(target_arch = "x86_64")]
        {
            use std::arch::is_x86_feature_detected as has;
            match self {
                Kernel::Avx512 => has!("avx512f") && has!("avx512bw") && has!("avx512vnni") && has!("f16c"),
                Kernel::AvxVnni => has!("avx2") && has!("avxvnni") && has!("fma") && has!("f16c"),
                Kernel::Avx2 => has!("avx2") && has!("fma") && has!("f16c"),
                Kernel::Neon => false,
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            cfg!(target_arch = "aarch64") && self == Kernel::Neon
        }
    }

    pub fn best() -> Option<Kernel> {
        Kernel::ALL.into_iter().find(|k| k.available())
    }
}

/// Whether [`Matrix::mul`] can run here.
pub fn supported() -> bool {
    Kernel::best().is_some()
}

/// [`Matrix::tile`] eight lanes at a time. `$dot` adds a register of products to a running sum and
/// `$finish` turns that sum into one integer a lane.
#[cfg(target_arch = "x86_64")]
macro_rules! tile_256 {
    ($name:ident, $features:literal, $dot:ident, $finish:ident) => {
        #[target_feature(enable = $features)]
        // Parallel arrays indexed by vector.
        #[allow(clippy::needless_range_loop)]
        unsafe fn $name<const N: usize>(&self, x: &Vectors, first: usize, tile: usize, out: *mut f32) {
            use std::arch::x86_64::*;
            unsafe {
                let nibble = _mm256_set1_epi8(0x0F);
                let mut total = [[_mm256_setzero_ps(); N]; 2];
                let mut block = self.data.as_ptr().add(tile * self.blocks * PACKED);
                for b in 0..self.blocks {
                    let mut sum = [[_mm256_setzero_si256(); N]; 2];
                    for j in 0..4 {
                        for (half, sum) in sum.iter_mut().enumerate() {
                            let packed = _mm256_loadu_si256(block.add(TILE * 2 + j * 64 + half * 32).cast());
                            let lo = _mm256_and_si256(packed, nibble);
                            let hi = _mm256_and_si256(_mm256_srli_epi16(packed, 4), nibble);
                            for (k, sum) in sum.iter_mut().enumerate() {
                                let at = x.values.as_ptr().add(((first + k) * self.blocks + b) * BLOCK + 8 * j).cast::<i32>();
                                *sum = $dot(*sum, lo, _mm256_set1_epi32(at.read_unaligned()));
                                *sum = $dot(*sum, hi, _mm256_set1_epi32(at.add(1).read_unaligned()));
                            }
                        }
                    }
                    for (half, (total, sum)) in total.iter_mut().zip(&sum).enumerate() {
                        let scale = _mm256_cvtph_ps(_mm_loadu_si128(block.add(half * 16).cast()));
                        for (k, (total, sum)) in total.iter_mut().zip(sum).enumerate() {
                            let i = (first + k) * self.blocks + b;
                            let value = _mm256_sub_epi32($finish(*sum), _mm256_set1_epi32(x.bias[i]));
                            let s = _mm256_mul_ps(scale, _mm256_set1_ps(x.scale[i]));
                            *total = _mm256_fmadd_ps(_mm256_cvtepi32_ps(value), s, *total);
                        }
                    }
                    block = block.add(PACKED);
                }
                let row = tile * TILE;
                let left = (self.rows - row).min(TILE);
                for k in 0..N {
                    let mut lanes = [0f32; TILE];
                    _mm256_storeu_ps(lanes.as_mut_ptr(), total[0][k]);
                    _mm256_storeu_ps(lanes.as_mut_ptr().add(TILE / 2), total[1][k]);
                    std::ptr::copy_nonoverlapping(lanes.as_ptr(), out.add((first + k) * self.rows + row), left);
                }
            }
        }
    };
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,avxvnni")]
#[inline]
fn dot_vnni(sum: __m256i, u: __m256i, s: __m256i) -> __m256i {
    _mm256_dpbusd_avx_epi32(sum, u, s)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn keep(sum: __m256i) -> __m256i {
    sum
}

/// Sums stay in 16 bits for a whole block: eight products of nibbles and bytes reach 30480.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn dot_avx2(sum: __m256i, u: __m256i, s: __m256i) -> __m256i {
    _mm256_add_epi16(sum, _mm256_maddubs_epi16(u, s))
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn pairs(sum: __m256i) -> __m256i {
    _mm256_madd_epi16(sum, _mm256_set1_epi16(1))
}

pub struct Matrix {
    kernel: Option<Kernel>,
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
                // Element `i` is the low nibble of byte `i`, or the high nibble of byte `i - 16`,
                // so four bytes at a time pair up as `vpdpbusd` wants them.
                let w = |i: usize| u32::from_le_bytes(block[2 + 4 * i..6 + 4 * i].try_into().unwrap());
                let (low, high) = (0x0F0F_0F0F, 0xF0F0_F0F0);
                let regrouped = [
                    (w(0) & low) | (w(1) & low) << 4,
                    (w(2) & low) | (w(3) & low) << 4,
                    ((w(0) & high) >> 4) | (w(1) & high),
                    ((w(2) & high) >> 4) | (w(3) & high),
                ];
                for (j, four) in regrouped.iter().enumerate() {
                    dst[TILE * 2 + j * 64 + lane * 4..][..4].copy_from_slice(&four.to_le_bytes());
                }
            }
        }
        Some(Matrix { kernel: Kernel::best(), rows, blocks, data })
    }

    /// Runs on `kernel` rather than the best one here, for tests and benches. `None` where this
    /// CPU lacks it.
    pub fn using(mut self, kernel: Kernel) -> Option<Matrix> {
        self.kernel = Some(kernel).filter(|k| *k != Kernel::Neon && k.available());
        self.kernel.map(|_| self)
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.blocks * BLOCK
    }

    /// Writes row `r` as floats into `out`.
    pub fn row(&self, r: usize, out: &mut [f32]) {
        assert!(r < self.rows && out.len() == self.cols());
        let (tile, lane) = (r / TILE, r % TILE);
        for (b, out) in out.chunks_exact_mut(BLOCK).enumerate() {
            let block = &self.data[(tile * self.blocks + b) * PACKED..][..PACKED];
            let scale = half(u16::from_le_bytes([block[lane * 2], block[lane * 2 + 1]]));
            for j in 0..4 {
                for c in 0..4 {
                    let byte = block[TILE * 2 + j * 64 + lane * 4 + c];
                    out[8 * j + c] = (i32::from(byte & 15) - 8) as f32 * scale;
                    out[8 * j + 4 + c] = (i32::from(byte >> 4) - 8) as f32 * scale;
                }
            }
        }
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
            let kernel = self.kernel.expect("unsupported processor");
            for tile in tiles {
                let mut v = 0;
                match kernel {
                    Kernel::Neon => unreachable!("no four-bit kernel"),
                    Kernel::Avx512 => {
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
                    // Two vectors are all that sixteen registers hold at once.
                    Kernel::AvxVnni => {
                        while v + 2 <= n {
                            self.tile_vnni::<2>(x, v, tile, out);
                            v += 2;
                        }
                        if v < n {
                            self.tile_vnni::<1>(x, v, tile, out);
                        }
                    }
                    Kernel::Avx2 => {
                        while v + 2 <= n {
                            self.tile_avx2::<2>(x, v, tile, out);
                            v += 2;
                        }
                        if v < n {
                            self.tile_avx2::<1>(x, v, tile, out);
                        }
                    }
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
    // Parallel arrays indexed by vector.
    #[allow(clippy::needless_range_loop)]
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

    #[cfg(target_arch = "x86_64")]
    tile_256!(tile_vnni, "avx2,avxvnni,fma,f16c", dot_vnni, keep);
    #[cfg(target_arch = "x86_64")]
    tile_256!(tile_avx2, "avx2,fma,f16c", dot_avx2, pairs);
}

/// A half-precision float.
pub(crate) fn half(v: u16) -> f32 {
    let sign = u32::from(v & 0x8000) << 16;
    let (exp, frac) = (u32::from(v >> 10) & 31, u32::from(v & 0x3FF));
    match exp {
        0 => f32::from_bits(sign | (frac as f32 / (1 << 24) as f32).to_bits()),
        31 => f32::from_bits(sign | 0x7F80_0000 | frac << 13),
        _ => f32::from_bits(sign | (exp + 112) << 23 | frac << 13),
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
            let mut q = [0i8; BLOCK];
            let (scale, sum) = quantise(block, &mut q);
            self.values.extend_from_slice(&q);
            self.scale.push(scale);
            self.bias.push(8 * sum);
        }
    }
}

/// A block of floats as ggml's Q8_0 has them: the scale that brings `out` back, and `out`'s sum.
pub(crate) fn quantise(block: &[f32], out: &mut [i8; BLOCK]) -> (f32, i32) {
    let max = block.iter().fold(0f32, |m, &v| m.max(v.abs()));
    let to = if max != 0.0 { 127.0 / max } else { 0.0 };
    let mut sum = 0i32;
    for (out, &v) in out.iter_mut().zip(block) {
        *out = (v * to).round_ties_even() as i8;
        sum += i32::from(*out);
    }
    (if to != 0.0 { 1.0 / to } else { 0.0 }, sum)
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
        for kernel in Kernel::ALL.into_iter().filter(|k| k.available()) {
            against_plain(kernel);
        }
    }

    fn against_plain(kernel: Kernel) {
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
            let m = Matrix::pack(&q4, cols, rows).unwrap().using(kernel).unwrap();
            let mut q = Vectors::default();
            q.set(&x, cols);
            let mut out = vec![f32::NAN; rows * vectors];
            // SAFETY: `out` holds rows × vectors, and nothing else touches it.
            unsafe { m.mul(&q, 0..m.tiles(), out.as_mut_ptr()) };
            let mut row = vec![0f32; cols];
            for r in 0..rows {
                m.row(r, &mut row);
                for (e, &got) in row.iter().enumerate() {
                    let block = &q4[(r * (cols / BLOCK) + e / BLOCK) * Q4_BLOCK..][..Q4_BLOCK];
                    let i = e % BLOCK;
                    let value = i32::from((block[2 + i % 16] >> (4 * (i / 16))) & 15) - 8;
                    assert_eq!(got, value as f32 * half(u16::from_le_bytes([block[0], block[1]])));
                }
            }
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
                    assert!((got - want).abs() <= want.abs() * 1e-5 + 1e-4, "{kernel:?} {cols}x{rows} v{v} r{r}: {got} vs {want}");
                }
            }
        }
    }

    #[test]
    fn the_largest_products_do_not_saturate() {
        for kernel in Kernel::ALL.into_iter().filter(|k| k.available()) {
            // Every nibble at fifteen against every input at the edge of its range.
            let q4: Vec<u8> = [&0x3C00u16.to_le_bytes()[..], &[0xFF; 16]].concat();
            for edge in [1.0f32, -1.0] {
                let mut q = Vectors::default();
                q.set(&[edge; 32], 32);
                let mut out = [0f32];
                // SAFETY: one row, one vector.
                unsafe { Matrix::pack(&q4, 32, 1).unwrap().using(kernel).unwrap().mul(&q, 0..1, out.as_mut_ptr()) };
                assert!((out[0] - 7.0 * 32.0 * edge).abs() < 1e-3, "{kernel:?}: {}", out[0]);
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

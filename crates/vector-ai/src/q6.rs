//! ggml's Q6_K matrices times float vectors, the weights read where the file holds them.
//!
//! A block is 256 six-bit values: their low and high bits apart, an 8-bit scale for each 16 and a
//! half-float scale over all.

use crate::q4::{Store, Tiles, half};

/// Values and bytes in a block.
const BLOCK: usize = 256;
const BYTES: usize = 210;
/// Where a block's high bits, sub-scales and scale begin.
const HIGH: usize = 128;
const SCALES: usize = 192;
const SCALE: usize = 208;
/// Values taken at a time.
const GROUP: usize = 32;
/// Vectors taken together, sharing the decoding of the weights.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
const TOGETHER: usize = 4;

/// Float vectors quantised to eight bits, a scale to each 256 values as ggml has for these
/// matrices.
#[derive(Default)]
pub struct Input {
    blocks: usize,
    values: Vec<i8>,
    scale: Vec<f32>,
    /// Each sixteen values' sum.
    sums: Vec<i16>,
}

impl Input {
    /// Takes `x` as vectors of `cols` values each, reusing what this already holds.
    pub fn set(&mut self, x: &[f32], cols: usize) {
        assert!(cols > 0 && cols.is_multiple_of(BLOCK) && x.len().is_multiple_of(cols));
        self.blocks = cols / BLOCK;
        self.values.clear();
        self.scale.clear();
        for block in x.chunks_exact(BLOCK) {
            let max = block.iter().fold(0f32, |m, v| m.max(v.abs()));
            let to = if max != 0.0 { 127.0 / max } else { 0.0 };
            self.values.extend(block.iter().map(|&v| (v * to).round_ties_even() as i8));
            self.scale.push(if max != 0.0 { max / 127.0 } else { 0.0 });
        }
        self.sums.clear();
        self.sums.extend(self.values.chunks_exact(16).map(|c| c.iter().map(|&v| i16::from(v)).sum::<i16>()));
    }

    /// How many vectors it holds.
    pub fn len(&self) -> usize {
        self.scale.len().checked_div(self.blocks).unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub struct Matrix {
    rows: usize,
    blocks: usize,
    data: Tiles,
}

/// Group `g` of a block as bytes of 0 to 63.
fn group(block: &[u8], g: usize) -> [u8; GROUP] {
    let (half, part) = (g / 4, g % 4);
    let low = &block[half * 64 + (part % 2) * 32..][..GROUP];
    let high = &block[HIGH + half * 32..][..GROUP];
    std::array::from_fn(|l| (low[l] >> (4 * (part / 2)) & 15) | (high[l] >> (2 * part) & 3) << 4)
}

/// The scales of group `g`'s two sixteens.
fn sub_scales(block: &[u8], g: usize) -> [i8; 2] {
    let (half, part) = (g / 4, g % 4);
    let at = SCALES + half * 8 + 2 * part;
    [block[at] as i8, block[at + 1] as i8]
}

/// Values of a block's row as floats.
fn dequantise(block: &[u8], out: &mut [f32]) {
    let d = half(u16::from_le_bytes([block[SCALE], block[SCALE + 1]]));
    for (g, out) in out.chunks_exact_mut(GROUP).enumerate() {
        let (values, scales) = (group(block, g), sub_scales(block, g));
        for (l, o) in out.iter_mut().enumerate() {
            *o = d * f32::from(scales[l / 16]) * (i32::from(values[l]) - 32) as f32;
        }
    }
}

impl Matrix {
    /// The bytes a `cols` by `rows` matrix takes. `None` for shapes Q6_K has no layout for.
    pub fn len_for(cols: usize, rows: usize) -> Option<usize> {
        (cols != 0 && cols.is_multiple_of(BLOCK) && rows != 0).then(|| (cols / BLOCK).checked_mul(rows)?.checked_mul(BYTES))?
    }

    /// A matrix at `at` in `store`, as ggml lays it out. `None` where the range is not its size.
    pub fn held(store: Store, at: std::ops::Range<usize>, cols: usize, rows: usize) -> Option<Matrix> {
        let fits = at.end <= (*store).as_ref().len() && at.end.checked_sub(at.start) == Matrix::len_for(cols, rows);
        fits.then(|| Matrix { rows, blocks: cols / BLOCK, data: Tiles::Held(store, at) })
    }

    /// A matrix of its own bytes.
    pub fn new(data: Vec<u8>, cols: usize, rows: usize) -> Option<Matrix> {
        (Some(data.len()) == Matrix::len_for(cols, rows)).then(|| Matrix { rows, blocks: cols / BLOCK, data: Tiles::Own(data) })
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.blocks * BLOCK
    }

    fn row_bytes(&self, r: usize) -> &[u8] {
        &self.data[r * self.blocks * BYTES..][..self.blocks * BYTES]
    }

    /// Writes row `r` as floats into `out`.
    pub fn row(&self, r: usize, out: &mut [f32]) {
        assert!(r < self.rows && out.len() == self.cols());
        for (block, out) in self.row_bytes(r).chunks_exact(BYTES).zip(out.chunks_exact_mut(BLOCK)) {
            dequantise(block, out);
        }
    }

    /// Writes rows `rows` of the product with each of `x`'s vectors: row `r` of vector `v` goes to
    /// `out[v * self.rows() + r]`.
    ///
    /// # Safety
    /// `out` must hold `self.rows() * x.len()` floats, and no one else may touch the rows written
    /// while this runs.
    pub unsafe fn mul(&self, x: &Input, rows: std::ops::Range<usize>, out: *mut f32) {
        assert_eq!(x.blocks, self.blocks, "vector length");
        assert!(rows.end <= self.rows);
        #[cfg(target_arch = "x86_64")]
        if crate::cpu::avx2_fma() && std::arch::is_x86_feature_detected!("f16c") {
            // SAFETY: the processor has them; the caller answers for `out`.
            return unsafe { self.mul_avx2(x, rows, out) };
        }
        #[cfg(target_arch = "aarch64")]
        if std::arch::is_aarch64_feature_detected!("dotprod") {
            // SAFETY: the processor has it; the caller answers for `out`.
            return unsafe { self.mul_dot(x, rows, out) };
        }
        #[cfg(target_arch = "aarch64")]
        // SAFETY: NEON is part of every aarch64; the caller answers for `out`.
        unsafe {
            self.mul_neon(x, rows, out)
        }
        #[cfg(not(target_arch = "aarch64"))]
        // SAFETY: the caller answers for `out`.
        unsafe {
            self.mul_plain(x, rows, out)
        }
    }

    /// # Safety
    /// As [`Matrix::mul`].
    #[cfg_attr(target_arch = "aarch64", allow(dead_code))]
    unsafe fn mul_plain(&self, x: &Input, rows: std::ops::Range<usize>, out: *mut f32) {
        let mut row = vec![0f32; BLOCK];
        for r in rows {
            for (v, at) in (0..x.len()).map(|v| (v, v * self.rows + r)) {
                let mut total = 0f32;
                for (b, block) in self.row_bytes(r).chunks_exact(BYTES).enumerate() {
                    dequantise(block, &mut row);
                    let i = v * x.blocks + b;
                    let sum: f32 = row.iter().zip(&x.values[i * BLOCK..][..BLOCK]).map(|(&w, &q)| w * f32::from(q)).sum();
                    total += sum * x.scale[i];
                }
                // SAFETY: the caller sized `out` for every vector's rows.
                unsafe { *out.add(at) = total };
            }
        }
    }

    /// # Safety
    /// As [`Matrix::mul`], on a processor with AVX2, FMA and F16C.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma,f16c")]
    unsafe fn mul_avx2(&self, x: &Input, rows: std::ops::Range<usize>, out: *mut f32) {
        use std::arch::x86_64::*;
        // SAFETY: every load stays inside a block of 210 bytes, a vector's values or its sums.
        unsafe {
            let low4 = _mm256_set1_epi8(0x0F);
            let high2 = _mm256_set1_epi8(0x30);
            let mut first = 0;
            while first < x.len() {
                let n = (x.len() - first).min(TOGETHER);
                for r in rows.clone() {
                    let mut total = [_mm256_setzero_ps(); TOGETHER];
                    for (b, block) in self.row_bytes(r).chunks_exact(BYTES).enumerate() {
                        let p = block.as_ptr();
                        let d = half(u16::from_le_bytes([block[SCALE], block[SCALE + 1]]));
                        let mut dots = [_mm256_setzero_si256(); TOGETHER];
                        for h in 0..2 {
                            let lows = [_mm256_loadu_si256(p.add(h * 64).cast()), _mm256_loadu_si256(p.add(h * 64 + 32).cast())];
                            let high = _mm256_loadu_si256(p.add(HIGH + h * 32).cast());
                            // The eight sub-scales, widened.
                            let scales = _mm_cvtepi8_epi16(_mm_loadl_epi64(p.add(SCALES + h * 8).cast()));
                            macro_rules! part {
                                ($g:literal, $low:expr, $high:expr) => {{
                                    // The weights as 0 to 63: 32 of each comes off below.
                                    let w = _mm256_or_si256(_mm256_and_si256($low, low4), _mm256_and_si256($high, high2));
                                    // Sub-scale 2g for the low eight pairs, 2g+1 for the high.
                                    let pick = _mm_shuffle_epi8(scales, _mm_set1_epi16(i16::from_le_bytes([4 * $g, 4 * $g + 1])));
                                    let next = _mm_shuffle_epi8(scales, _mm_set1_epi16(i16::from_le_bytes([4 * $g + 2, 4 * $g + 3])));
                                    let by = _mm256_set_m128i(next, pick);
                                    for k in 0..n {
                                        let i = ((first + k) * x.blocks + b) * BLOCK + (h * 4 + $g) * GROUP;
                                        let q = _mm256_loadu_si256(x.values.as_ptr().add(i).cast());
                                        dots[k] = _mm256_add_epi32(dots[k], _mm256_madd_epi16(_mm256_maddubs_epi16(w, q), by));
                                    }
                                }};
                            }
                            part!(0, lows[0], _mm256_slli_epi16::<4>(high));
                            part!(1, lows[1], _mm256_slli_epi16::<2>(high));
                            part!(2, _mm256_srli_epi16::<4>(lows[0]), high);
                            part!(3, _mm256_srli_epi16::<4>(lows[1]), _mm256_srli_epi16::<2>(high));
                        }
                        let scales = _mm256_cvtepi8_epi16(_mm_loadu_si128(p.add(SCALES).cast()));
                        for k in 0..n {
                            let i = (first + k) * x.blocks + b;
                            let excess = _mm256_madd_epi16(scales, _mm256_loadu_si256(x.sums.as_ptr().add(i * 16).cast()));
                            let dot = _mm256_sub_epi32(dots[k], _mm256_slli_epi32::<5>(excess));
                            total[k] = _mm256_fmadd_ps(_mm256_cvtepi32_ps(dot), _mm256_set1_ps(d * x.scale[i]), total[k]);
                        }
                    }
                    for (k, t) in total.iter().take(n).enumerate() {
                        let four = _mm_add_ps(_mm256_castps256_ps128(*t), _mm256_extractf128_ps::<1>(*t));
                        let two = _mm_add_ps(four, _mm_movehl_ps(four, four));
                        let one = _mm_add_ss(two, _mm_shuffle_ps::<1>(two, two));
                        _mm_store_ss(out.add((first + k) * self.rows + r), one);
                    }
                }
                first += n;
            }
        }
    }

    /// # Safety
    /// As [`Matrix::mul`], on a processor with `dotprod`.
    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon,dotprod")]
    unsafe fn mul_dot(&self, x: &Input, rows: std::ops::Range<usize>, out: *mut f32) {
        use std::arch::aarch64::*;
        // SAFETY: every load stays inside a block of 210 bytes or a vector's values.
        unsafe {
            let (four, two) = (vdupq_n_u8(15), vdupq_n_u8(0x30));
            let offset = vdupq_n_u8(32);
            let mut first = 0;
            while first < x.len() {
                let n = (x.len() - first).min(TOGETHER);
                for r in rows.clone() {
                    let mut total = [0f32; TOGETHER];
                    for (b, block) in self.row_bytes(r).chunks_exact(BYTES).enumerate() {
                        let p = block.as_ptr();
                        let d = half(u16::from_le_bytes([block[SCALE], block[SCALE + 1]]));
                        // Four lanes of each vector's sum, reduced once a block.
                        let mut sums = [vdupq_n_s32(0); TOGETHER];
                        for h in 0..2 {
                            for s in 0..2 {
                                let low = vld1q_u8(p.add(h * 64 + s * 16));
                                let next = vld1q_u8(p.add(h * 64 + 32 + s * 16));
                                let high = vld1q_u8(p.add(HIGH + h * 32 + s * 16));
                                // The four groups these bytes hold, less the 32 each carries.
                                let w = [
                                    vorrq_u8(vandq_u8(low, four), vandq_u8(vshlq_n_u8::<4>(high), two)),
                                    vorrq_u8(vandq_u8(next, four), vandq_u8(vshlq_n_u8::<2>(high), two)),
                                    vorrq_u8(vshrq_n_u8::<4>(low), vandq_u8(high, two)),
                                    vorrq_u8(vshrq_n_u8::<4>(next), vandq_u8(vshrq_n_u8::<2>(high), two)),
                                ]
                                .map(|w| vreinterpretq_s8_u8(vsubq_u8(w, offset)));
                                for (part, w) in w.into_iter().enumerate() {
                                    let scale = i32::from(block[SCALES + h * 8 + 2 * part + s] as i8);
                                    for (k, sum) in sums.iter_mut().enumerate().take(n) {
                                        let i = ((first + k) * x.blocks + b) * BLOCK + (h * 4 + part) * GROUP + s * 16;
                                        let q = vld1q_s8(x.values.as_ptr().add(i));
                                        *sum = vmlaq_n_s32(*sum, vdotq_s32(vdupq_n_s32(0), w, q), scale);
                                    }
                                }
                            }
                        }
                        for k in 0..n {
                            total[k] += vaddvq_s32(sums[k]) as f32 * d * x.scale[(first + k) * x.blocks + b];
                        }
                    }
                    for (k, &t) in total.iter().take(n).enumerate() {
                        *out.add((first + k) * self.rows + r) = t;
                    }
                }
                first += n;
            }
        }
    }

    /// # Safety
    /// As [`Matrix::mul`].
    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    unsafe fn mul_neon(&self, x: &Input, rows: std::ops::Range<usize>, out: *mut f32) {
        use std::arch::aarch64::*;
        // SAFETY: every load stays inside a block of 210 bytes or a vector's values.
        unsafe {
            let offset = vdupq_n_s8(32);
            let mut first = 0;
            while first < x.len() {
                let n = (x.len() - first).min(TOGETHER);
                for r in rows.clone() {
                    let mut total = [0f32; TOGETHER];
                    for (b, block) in self.row_bytes(r).chunks_exact(BYTES).enumerate() {
                        let p = block.as_ptr();
                        let d = half(u16::from_le_bytes([block[SCALE], block[SCALE + 1]]));
                        let mut sums = [0i32; TOGETHER];
                        for g in 0..BLOCK / GROUP {
                            let (h, part) = (g / 4, g % 4);
                            let scales = sub_scales(block, g);
                            // Two sixteens of this group, each with its own sub-scale.
                            let w: [int8x16_t; 2] = std::array::from_fn(|s| {
                                let low = vld1q_u8(p.add(h * 64 + (part % 2) * 32 + s * 16));
                                let high = vld1q_u8(p.add(HIGH + h * 32 + s * 16));
                                let low = vandq_u8(vshlq_u8(low, vdupq_n_s8(-4 * (part / 2) as i8)), vdupq_n_u8(15));
                                let top = vandq_u8(vshlq_u8(high, vdupq_n_s8(4 - 2 * part as i8)), vdupq_n_u8(0x30));
                                vsubq_s8(vreinterpretq_s8_u8(vorrq_u8(low, top)), offset)
                            });
                            for k in 0..n {
                                let i = ((first + k) * x.blocks + b) * BLOCK + g * GROUP;
                                for (s, w) in w.iter().enumerate() {
                                    let q = vld1q_s8(x.values.as_ptr().add(i + s * 16));
                                    let mut acc = vpaddlq_s16(vmull_s8(vget_low_s8(*w), vget_low_s8(q)));
                                    acc = vpadalq_s16(acc, vmull_high_s8(*w, q));
                                    sums[k] += vaddvq_s32(acc) * i32::from(scales[s]);
                                }
                            }
                        }
                        for k in 0..n {
                            total[k] += sums[k] as f32 * d * x.scale[(first + k) * x.blocks + b];
                        }
                    }
                    for (k, &t) in total.iter().take(n).enumerate() {
                        *out.add((first + k) * self.rows + r) = t;
                    }
                }
                first += n;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(state: &mut u32) -> u32 {
        *state ^= *state << 13;
        *state ^= *state >> 17;
        *state ^= *state << 5;
        *state
    }

    #[test]
    fn products_match_plain_arithmetic() {
        let mut state = 7;
        let (cols, rows) = (512, 33);
        let mut data = vec![0u8; Matrix::len_for(cols, rows).unwrap()];
        for block in data.chunks_exact_mut(BYTES) {
            block.iter_mut().for_each(|b| *b = noise(&mut state) as u8);
            block[SCALE..].copy_from_slice(&crate::q4::to_half(0.003).to_le_bytes());
        }
        let m = Matrix::new(data, cols, rows).unwrap();
        for vectors in [1, 3, 6] {
            let floats: Vec<f32> = (0..cols * vectors).map(|_| (noise(&mut state) % 2001) as f32 / 1000.0 - 1.0).collect();
            let mut x = Input::default();
            x.set(&floats, cols);
            let (mut got, mut want) = (vec![0.0; rows * vectors], vec![0.0; rows * vectors]);
            // SAFETY: both hold a row per vector, and only this thread writes them.
            unsafe {
                m.mul(&x, 0..rows, got.as_mut_ptr());
                m.mul_plain(&x, 0..rows, want.as_mut_ptr());
            }
            for (r, (g, w)) in got.iter().zip(&want).enumerate() {
                assert!((g - w).abs() <= 1e-3 * w.abs().max(1.0), "{vectors} vectors, at {r}: {g} {w}");
            }
        }
    }

    #[test]
    fn a_row_reads_back_as_the_product_sees_it() {
        let mut state = 11;
        let mut data = vec![0u8; BYTES];
        data.iter_mut().for_each(|b| *b = noise(&mut state) as u8);
        data[SCALE..].copy_from_slice(&crate::q4::to_half(1.0).to_le_bytes());
        // The layout ggml's own reader takes.
        let block = data.clone();
        let m = Matrix::new(data, BLOCK, 1).unwrap();
        let mut row = vec![0.0; BLOCK];
        m.row(0, &mut row);
        for half in 0..2 {
            for l in 0..32 {
                let (ql, qh, sc) = (&block[half * 64..], &block[HIGH + half * 32..], &block[SCALES + half * 8..]);
                let y = half * 128;
                let is = l / 16;
                let q = [
                    (ql[l] & 15 | (qh[l] & 3) << 4),
                    (ql[l + 32] & 15 | (qh[l] >> 2 & 3) << 4),
                    (ql[l] >> 4 | (qh[l] >> 4 & 3) << 4),
                    (ql[l + 32] >> 4 | (qh[l] >> 6 & 3) << 4),
                ];
                for (k, q) in q.into_iter().enumerate() {
                    let want = f32::from(sc[is + 2 * k] as i8) * (i32::from(q) - 32) as f32;
                    assert_eq!(row[y + 32 * k + l], want, "half {half}, {k}, {l}");
                }
            }
        }
    }
}

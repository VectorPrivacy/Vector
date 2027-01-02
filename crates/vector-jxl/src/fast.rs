//! The fast lossless mode: the clamped gradient predictor, runs of zeros and short prefix codes,
//! sixteen samples a step.

use crate::Layout;
use crate::bits::BitWriter;
use crate::entropy::{PrefixCode, UintConfig, write_context_map, write_prefix_codes};
use crate::frame::{GROUP_SIDE, LF_GROUP_SIDE, assemble};
use crate::par::parallel;
use crate::tree::{self, GRADIENT, Node, leaf, split};

/// Samples per step.
const STEP: usize = 16;
/// The first run-length symbol; residual tokens stay below it.
const RUNS: usize = 16;
/// The shortest copy. Shorter runs cost less as literals.
const MIN_RUN: usize = 7;
/// Whether a step's zeros hold a run of eight, worth coding one sample at a time.
#[inline(always)]
fn runny(zeros: u32) -> bool {
    let pairs = zeros & zeros >> 1;
    let fours = pairs & pairs >> 2;
    fours & fours >> 4 != 0
}
/// Literal codes this short keep a code and its extra bits within 16, four samples to a word.
const CODE_LIMIT: u32 = 7;
/// Every symbol here is its bit length, followed by the bits under the top one.
const CONFIG: UintConfig = UintConfig {
    split_exponent: 0,
    msb: 0,
    lsb: 0,
};
/// Rows between those the codes are fitted to.
const SAMPLE_EVERY: usize = 16;

/// One channel's code, and its literal half as byte tables.
pub(crate) struct Code {
    prefix: PrefixCode,
    codes: [u8; STEP],
    lengths: [u8; STEP],
    /// `1 << lengths[token]`, which shifts a token's extra bits past its code.
    shifts: [u8; STEP],
}

/// Sixteen samples as four words of bits, and which of them are zero residuals.
struct Packed<S> {
    bits: [u64; 4],
    lengths: [u32; 4],
    zeros: u32,
    /// Each sample's own bits, for a step with runs in it, as the kernel holds them.
    singles: S,
}

/// Each sample's bits and how many of them there are.
type Singles = [[u16; STEP]; 2];

/// A bit writer over a buffer sized for the worst case, taking up to 64 bits at once.
struct Sink {
    out: Vec<u8>,
    at: usize,
    held: u64,
    used: u32,
}

impl Sink {
    fn empty() -> Self {
        Self {
            out: Vec::new(),
            at: 0,
            held: 0,
            used: 0,
        }
    }

    #[inline(always)]
    fn put(&mut self, n: u32, value: u64) {
        let held = self.held | value << self.used;
        let total = self.used + n;
        // Written every time and only kept once full: which call fills it is unpredictable.
        self.out[self.at..self.at + 8].copy_from_slice(&held.to_le_bytes());
        let full = total >= 64;
        self.at += usize::from(full) * 8;
        let carry = (value >> 1) >> (63 - self.used);
        self.held = if full { carry } else { held };
        self.used = total & 63;
    }

    /// The buffer, for reuse, and a copy of what was written.
    fn finish(mut self) -> (Vec<u8>, Vec<u8>) {
        let tail = self.used.div_ceil(8) as usize;
        self.out[self.at..self.at + tail].copy_from_slice(&self.held.to_le_bytes()[..tail]);
        let coded = self.out[..self.at + tail].to_vec();
        (self.out, coded)
    }

    #[inline(always)]
    fn literal(&mut self, code: &Code, value: u32) {
        let (token, n, extra) = CONFIG.split(value);
        let length = u32::from(code.lengths[token as usize]);
        self.put(
            length + n,
            u64::from(code.codes[token as usize]) | u64::from(extra) << length,
        );
    }

    /// `count` zero residuals: one literal, then a copy of it.
    #[inline(always)]
    fn run(&mut self, code: &Code, count: usize) {
        if count <= MIN_RUN {
            let length = u32::from(code.lengths[0]);
            let mut bits = 0;
            for i in 0..count {
                bits |= u64::from(code.codes[0]) << (i as u32 * length);
            }
            self.put(count as u32 * length, bits);
            return;
        }
        self.literal(code, 0);
        let (token, n, extra) = CONFIG.split((count - 1 - MIN_RUN) as u32);
        let symbol = RUNS + token as usize;
        // The distance has a code of one symbol, which takes no bits.
        let length = u32::from(code.prefix.lengths[symbol]);
        self.put(
            length + n,
            u64::from(code.prefix.codes[symbol]) | u64::from(extra) << length,
        );
    }
}

/// The residual of `row[1]` against its neighbours, as the unsigned number the stream carries.
/// `row[0]` is to its left, `above` the row before.
#[inline(always)]
fn residual(row: [i16; 2], above: [i16; 2]) -> u32 {
    let (west, north, corner) = (row[0], above[1], above[0]);
    let guess = (west + north - corner).clamp(west.min(north), west.max(north));
    let r = i32::from(row[1] - guess);
    ((r << 1) ^ (r >> 31)) as u32
}

/// A group's channels, each row led by one spare sample for the left neighbour.
struct Planes {
    width: usize,
    height: usize,
    samples: Vec<i16>,
}

impl Planes {
    fn stride(&self) -> usize {
        self.width + 1
    }

    fn channel(&mut self, c: usize) -> &mut [i16] {
        let len = self.stride() * self.height;
        &mut self.samples[c * len..][..len]
    }

    /// Splits rows of group `g` into planes: luma and two chroma differences (YCoCg), then
    /// alpha. `rows` picks them, counted from the group's top and cut to the group.
    #[inline(always)]
    fn load(
        &mut self,
        picture: &Picture,
        g: usize,
        rows: std::ops::Range<usize>,
        split: impl Fn(&[u8], &mut [i16], &mut [i16], &mut [i16]),
    ) {
        let &Picture {
            pixels,
            width,
            step,
        } = picture;
        let across = width.div_ceil(GROUP_SIDE);
        let (left, top) = ((g % across) * GROUP_SIDE, (g / across) * GROUP_SIDE);
        let height = (pixels.len() / (width * step) - top).min(GROUP_SIDE);
        self.width = (width - left).min(GROUP_SIDE);
        let rows = rows.start.min(height - 1)..rows.end.min(height);
        self.height = rows.len();
        let (w, stride) = (self.width, self.stride());
        let len = stride * self.height;
        // Only ever grows, so that a thread's buffer is zeroed once.
        if self.samples.len() < len * step {
            self.samples.resize(len * step, 0);
        }
        let (luma, rest) = self.samples.split_at_mut(len);
        let (orange, rest) = rest.split_at_mut(len);
        let (green, alpha) = rest.split_at_mut(len);
        for (y, from) in rows.enumerate() {
            let row = &pixels[((top + from) * width + left) * step..][..w * step];
            let luma = &mut luma[y * stride + 1..][..w];
            let orange = &mut orange[y * stride + 1..][..w];
            let green = &mut green[y * stride + 1..][..w];
            if step == 3 {
                split(row, luma, orange, green);
                continue;
            }
            for (x, p) in row.as_chunks::<4>().0.iter().enumerate() {
                [luma[x], orange[x], green[x]] = ycocg(p[0], p[1], p[2]);
                alpha[y * stride + 1 + x] = i16::from(p[3]);
            }
        }
    }
}

#[inline(always)]
fn ycocg(r: u8, g: u8, b: u8) -> [i16; 3] {
    let (r, g, b) = (i16::from(r), i16::from(g), i16::from(b));
    let co = r - b;
    let t = b + (co >> 1);
    let cg = g - t;
    [t + (cg >> 1), co, cg]
}

/// The portable row of RGB pixels into three planes.
#[inline(always)]
fn split_scalar(row: &[u8], luma: &mut [i16], orange: &mut [i16], green: &mut [i16]) {
    for (((p, y), co), cg) in row
        .as_chunks::<3>()
        .0
        .iter()
        .zip(luma)
        .zip(orange)
        .zip(green)
    {
        [*y, *co, *cg] = ycocg(p[0], p[1], p[2]);
    }
}

struct Picture<'a> {
    pixels: &'a [u8],
    width: usize,
    /// Bytes a pixel.
    step: usize,
}

/// Gives row `y` and the one above it their left neighbours: at the left edge both are the sample
/// above.
#[inline(always)]
fn lead(plane: &mut [i16], stride: usize, y: usize) {
    if y == 0 {
        plane[0] = 0;
    } else {
        let above = plane[(y - 1) * stride + 1];
        plane[(y - 1) * stride] = above;
        plane[y * stride] = above;
    }
}

/// Counts the symbols of row `y`, which [`lead`] has prepared.
fn count_row(plane: &[i16], stride: usize, y: usize, counts: &mut [u64; RUNS + 19]) {
    let row = &plane[y * stride..][..stride];
    let above = if y == 0 {
        row
    } else {
        &plane[(y - 1) * stride..][..stride]
    };
    let mut run = 0;
    for x in 0..stride - 1 {
        let value = if y == 0 {
            pack(row[x + 1] - row[x])
        } else {
            residual([row[x], row[x + 1]], [above[x], above[x + 1]])
        };
        if value == 0 {
            run += 1;
            continue;
        }
        count_run(run, counts);
        run = 0;
        counts[CONFIG.split(value).0 as usize] += 1;
    }
    count_run(run, counts);
}

fn count_run(run: usize, counts: &mut [u64; RUNS + 19]) {
    if run <= MIN_RUN {
        counts[0] += run as u64;
    } else {
        counts[0] += 1;
        counts[RUNS + CONFIG.split((run - 1 - MIN_RUN) as u32).0 as usize] += 1;
    }
}

#[inline(always)]
fn pack(r: i16) -> u32 {
    let r = i32::from(r);
    ((r << 1) ^ (r >> 31)) as u32
}

/// Writes one channel. `step` packs sixteen samples of a row that has one above it.
#[inline(always)]
fn write_plane<S>(
    plane: &mut [i16],
    width: usize,
    code: &Code,
    sink: &mut Sink,
    step: impl Fn(&[i16; STEP + 1], &[i16; STEP + 1], &Code) -> Packed<S>,
    spill: impl Fn(S) -> Singles,
) {
    let stride = width + 1;
    let height = plane.len() / stride;
    let mut run = 0;
    // Held here rather than through the reference, so that its state stays in registers.
    let mut own = std::mem::replace(sink, Sink::empty());
    for y in 0..height {
        lead(plane, stride, y);
        if y == 0 {
            for pair in plane[..stride].windows(2) {
                match pack(pair[1] - pair[0]) {
                    0 => run += 1,
                    value => {
                        own.run(code, run);
                        run = 0;
                        own.literal(code, value);
                    }
                }
            }
            continue;
        }
        let (above, row) = plane[(y - 1) * stride..][..2 * stride].split_at(stride);
        let mut x = 0;
        while x + STEP <= width {
            let cur: &[i16; STEP + 1] = row[x..x + STEP + 1].try_into().expect("a step");
            let top: &[i16; STEP + 1] = above[x..x + STEP + 1].try_into().expect("a step");
            let packed = step(cur, top, code);
            x += STEP;
            if packed.zeros == u32::MAX >> (32 - STEP) {
                run += STEP;
                continue;
            }
            // A run ending here closes at once unless these zeros would lengthen it much.
            if !runny(packed.zeros) && (run == 0 || packed.zeros & 0xF != 0xF) {
                if run != 0 {
                    own.run(code, run);
                    run = 0;
                }
                for (bits, length) in packed.bits.into_iter().zip(packed.lengths) {
                    own.put(length, bits);
                }
                continue;
            }
            // One sample at a time: the zeros before each other sample join the run.
            let mut others = !packed.zeros & (u32::MAX >> (32 - STEP));
            let [single, lengths] = spill(packed.singles);
            let mut next = 0;
            while others != 0 {
                let i = others.trailing_zeros() as usize;
                others &= others - 1;
                run += i - next;
                next = i + 1;
                if run != 0 {
                    own.run(code, run);
                    run = 0;
                }
                let i = i % STEP;
                own.put(u32::from(lengths[i]), u64::from(single[i]));
            }
            run += STEP - next;
        }
        for i in x..width {
            match residual([row[i], row[i + 1]], [above[i], above[i + 1]]) {
                0 => run += 1,
                value => {
                    own.run(code, run);
                    run = 0;
                    own.literal(code, value);
                }
            }
        }
    }
    own.run(code, run);
    *sink = own;
}

/// The portable step.
#[inline(always)]
fn step_scalar(row: &[i16; STEP + 1], above: &[i16; STEP + 1], code: &Code) -> Packed<Singles> {
    let mut packed = Packed {
        bits: [0; 4],
        lengths: [0; 4],
        zeros: 0,
        singles: [[0; STEP]; 2],
    };
    for i in 0..STEP {
        let value = residual([row[i], row[i + 1]], [above[i], above[i + 1]]);
        packed.zeros |= u32::from(value == 0) << i;
        let (token, n, extra) = CONFIG.split(value);
        let length = u32::from(code.lengths[token as usize]);
        let bits = u64::from(code.codes[token as usize]) | u64::from(extra) << length;
        packed.bits[i / 4] |= bits << packed.lengths[i / 4];
        packed.lengths[i / 4] += length + n;
        packed.singles[0][i] = bits as u16;
        packed.singles[1][i] = (length + n) as u16;
    }
    packed
}

#[cfg(target_arch = "x86_64")]
#[allow(unsafe_code)]
mod avx2 {
    use super::{Code, Packed, STEP, Singles};
    use std::arch::x86_64::*;

    #[target_feature(enable = "avx2")]
    #[inline]
    fn samples(from: &[i16]) -> __m256i {
        let from: &[i16; STEP] = from.try_into().expect("sixteen samples");
        // SAFETY: the array is 32 readable bytes, and the load takes any alignment.
        unsafe { _mm256_loadu_si256(from.as_ptr().cast()) }
    }

    /// Sixteen bytes in both halves, for lookups by `vpshufb`.
    #[target_feature(enable = "avx2")]
    #[inline]
    fn table(from: &[u8; 16]) -> __m256i {
        // SAFETY: the array is 16 readable bytes, and the load takes any alignment.
        _mm256_broadcastsi128_si256(unsafe { _mm_loadu_si128(from.as_ptr().cast()) })
    }

    const BITS: [u8; 16] = [0, 1, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4];
    const BITS_AT_4: [u8; 16] = [0, 5, 6, 6, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8];
    const BITS_AT_8: [u8; 16] = [0, 9, 10, 10, 11, 11, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12];
    /// The low and high bytes of each token's top bit.
    const TOP_LOW: [u8; 16] = [0, 1, 2, 4, 8, 16, 32, 64, 128, 0, 0, 0, 0, 0, 0, 0];
    const TOP_HIGH: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 4, 8, 16, 32, 64];

    /// Which of 48 interleaved bytes, taken sixteen at a time, hold one colour.
    const fn gather(colour: usize) -> [[u8; 16]; 3] {
        let mut picks = [[0x80u8; 16]; 3];
        let mut x = 0;
        while x < 16 {
            let at = x * 3 + colour;
            picks[at / 16][x] = (at % 16) as u8;
            x += 1;
        }
        picks
    }

    const GATHER: [[[u8; 16]; 3]; 3] = [gather(0), gather(1), gather(2)];

    #[target_feature(enable = "avx2")]
    #[inline]
    fn bytes(from: &[u8]) -> __m128i {
        let from: &[u8; 16] = from.try_into().expect("sixteen bytes");
        // SAFETY: the array is 16 readable bytes, and the load takes any alignment.
        unsafe { _mm_loadu_si128(from.as_ptr().cast()) }
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    fn store(to: &mut [i16], value: __m256i) {
        let to: &mut [i16; STEP] = to.try_into().expect("sixteen samples");
        // SAFETY: the array is 32 writable bytes, and the store takes any alignment.
        unsafe { _mm256_storeu_si256(to.as_mut_ptr().cast(), value) }
    }

    /// [`super::split_scalar`], sixteen pixels a step.
    #[target_feature(enable = "avx2")]
    #[inline]
    pub(super) fn split(row: &[u8], luma: &mut [i16], orange: &mut [i16], green: &mut [i16]) {
        let width = luma.len();
        let mut x = 0;
        while x + STEP <= width {
            let from = &row[x * 3..][..48];
            let (a, b, c) = (bytes(&from[..16]), bytes(&from[16..32]), bytes(&from[32..]));
            let [r, g, blue] = GATHER.map(|[i, j, k]| {
                let first = _mm_shuffle_epi8(a, bytes(&i));
                let second = _mm_shuffle_epi8(b, bytes(&j));
                let third = _mm_shuffle_epi8(c, bytes(&k));
                _mm256_cvtepu8_epi16(_mm_or_si128(_mm_or_si128(first, second), third))
            });
            let co = _mm256_sub_epi16(r, blue);
            let t = _mm256_add_epi16(blue, _mm256_srai_epi16(co, 1));
            let cg = _mm256_sub_epi16(g, t);
            let y = _mm256_add_epi16(t, _mm256_srai_epi16(cg, 1));
            store(&mut luma[x..x + STEP], y);
            store(&mut orange[x..x + STEP], co);
            store(&mut green[x..x + STEP], cg);
            x += STEP;
        }
        super::split_scalar(
            &row[x * 3..],
            &mut luma[x..],
            &mut orange[x..],
            &mut green[x..],
        );
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    pub(super) fn spill(singles: [__m256i; 2]) -> Singles {
        singles.map(|v| {
            let mut to = [0u16; STEP];
            // SAFETY: the array is 32 writable bytes, and the store takes any alignment.
            unsafe { _mm256_storeu_si256(to.as_mut_ptr().cast(), v) }
            to
        })
    }

    #[target_feature(enable = "avx2")]
    #[inline]
    pub(super) fn step(
        row: &[i16; STEP + 1],
        above: &[i16; STEP + 1],
        code: &Code,
    ) -> Packed<[__m256i; 2]> {
        let (west, here) = (samples(&row[..STEP]), samples(&row[1..]));
        let (corner, north) = (samples(&above[..STEP]), samples(&above[1..]));
        let gradient = _mm256_sub_epi16(_mm256_add_epi16(west, north), corner);
        let low = _mm256_min_epi16(west, north);
        let high = _mm256_max_epi16(west, north);
        let guess = _mm256_max_epi16(low, _mm256_min_epi16(high, gradient));
        let r = _mm256_sub_epi16(here, guess);
        let value = _mm256_xor_si256(_mm256_slli_epi16(r, 1), _mm256_srai_epi16(r, 15));
        let zero = _mm256_cmpeq_epi16(value, _mm256_setzero_si256());
        // One byte per sample, in order: packing works within each half.
        let narrow = _mm_packs_epi16(
            _mm256_castsi256_si128(zero),
            _mm256_extracti128_si256(zero, 1),
        );
        let zeros = _mm_movemask_epi8(narrow) as u32;

        let nibble = _mm256_set1_epi16(15);
        let ones = _mm256_and_si256(value, nibble);
        let fours = _mm256_and_si256(_mm256_srli_epi16(value, 4), nibble);
        let eights = _mm256_srli_epi16(value, 8);
        let token = _mm256_max_epu8(
            _mm256_max_epu8(
                _mm256_shuffle_epi8(table(&BITS), ones),
                _mm256_shuffle_epi8(table(&BITS_AT_4), fours),
            ),
            _mm256_shuffle_epi8(table(&BITS_AT_8), eights),
        );
        let top = _mm256_or_si256(
            _mm256_shuffle_epi8(table(&TOP_LOW), token),
            _mm256_slli_epi16(_mm256_shuffle_epi8(table(&TOP_HIGH), token), 8),
        );
        let extra = _mm256_sub_epi16(value, top);
        // A set high bit makes `vpshufb` give zero, which clears each lane's upper byte.
        let index = _mm256_or_si256(token, _mm256_set1_epi16(i16::MIN));
        let prefix = _mm256_shuffle_epi8(table(&code.codes), index);
        let length = _mm256_shuffle_epi8(table(&code.lengths), index);
        let shift = _mm256_shuffle_epi8(table(&code.shifts), index);
        let bits = _mm256_or_si256(prefix, _mm256_mullo_epi16(extra, shift));
        let count = _mm256_add_epi16(length, _mm256_subs_epu16(token, _mm256_set1_epi16(1)));
        let singles = [bits, count];

        // Join neighbours: two samples to 32 bits, then two of those to 64.
        let half = _mm256_set1_epi32(0xFFFF);
        let first = _mm256_and_si256(count, half);
        let bits = _mm256_or_si256(
            _mm256_and_si256(bits, half),
            _mm256_sllv_epi32(_mm256_srli_epi32(bits, 16), first),
        );
        let count = _mm256_add_epi32(first, _mm256_srli_epi32(count, 16));
        let half = _mm256_set1_epi64x(0xFFFF_FFFF);
        let first = _mm256_and_si256(count, half);
        let bits = _mm256_or_si256(
            _mm256_and_si256(bits, half),
            _mm256_sllv_epi64(_mm256_srli_epi64(bits, 32), first),
        );
        let count = _mm256_add_epi64(first, _mm256_srli_epi64(count, 32));
        Packed {
            bits: [
                _mm256_extract_epi64(bits, 0) as u64,
                _mm256_extract_epi64(bits, 1) as u64,
                _mm256_extract_epi64(bits, 2) as u64,
                _mm256_extract_epi64(bits, 3) as u64,
            ],
            lengths: [
                _mm256_extract_epi64(count, 0) as u32,
                _mm256_extract_epi64(count, 1) as u32,
                _mm256_extract_epi64(count, 2) as u32,
                _mm256_extract_epi64(count, 3) as u32,
            ],
            zeros,
            singles,
        }
    }
}

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
mod neon {
    use super::{Code, Packed, STEP, Singles};
    use std::arch::aarch64::*;

    #[inline(always)]
    fn samples(from: &[i16]) -> int16x8_t {
        let from: &[i16; 8] = from.try_into().expect("eight samples");
        // SAFETY: the array is 16 readable bytes; NEON is part of this target.
        unsafe { vld1q_s16(from.as_ptr()) }
    }

    #[inline(always)]
    fn table(from: &[u8; 16]) -> uint8x16_t {
        // SAFETY: the array is 16 readable bytes; NEON is part of this target.
        unsafe { vld1q_u8(from.as_ptr()) }
    }

    /// Eight samples as two words of bits, and a mask of the zero residuals.
    #[inline(always)]
    fn half(row: &[i16], above: &[i16], code: &Code) -> ([u64; 2], [u32; 2], u32, [uint16x8_t; 2]) {
        // SAFETY: every intrinsic here is NEON, which is part of this target.
        unsafe {
            let (west, here) = (samples(&row[..8]), samples(&row[1..9]));
            let (corner, north) = (samples(&above[..8]), samples(&above[1..9]));
            let gradient = vsubq_s16(vaddq_s16(west, north), corner);
            let low = vminq_s16(west, north);
            let high = vmaxq_s16(west, north);
            let guess = vmaxq_s16(low, vminq_s16(high, gradient));
            let r = vsubq_s16(here, guess);
            let value = vreinterpretq_u16_s16(veorq_s16(vshlq_n_s16(r, 1), vshrq_n_s16(r, 15)));
            const WEIGHTS: [u16; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
            let zero = vceqzq_u16(value);
            let zeros = u32::from(vaddvq_u16(vandq_u16(zero, vld1q_u16(WEIGHTS.as_ptr()))));

            let token = vsubq_u16(vdupq_n_u16(16), vclzq_u16(value));
            let one = vdupq_n_u16(1);
            // A shift of -1 leaves nothing, so a zero residual has no top bit.
            let top = vshlq_u16(one, vreinterpretq_s16_u16(vsubq_u16(token, one)));
            let extra = vsubq_u16(value, top);
            // An index past the table gives zero, which clears each lane's upper byte.
            let index = vreinterpretq_u8_u16(vorrq_u16(token, vdupq_n_u16(0xFF00)));
            let prefix = vreinterpretq_u16_u8(vqtbl1q_u8(table(&code.codes), index));
            let length = vreinterpretq_u16_u8(vqtbl1q_u8(table(&code.lengths), index));
            let bits = vorrq_u16(prefix, vshlq_u16(extra, vreinterpretq_s16_u16(length)));
            let count = vaddq_u16(length, vqsubq_u16(token, one));
            let singles = [bits, count];

            let bits = vreinterpretq_u32_u16(bits);
            let count = vreinterpretq_u32_u16(count);
            let first = vandq_u32(count, vdupq_n_u32(0xFFFF));
            let bits = vorrq_u32(
                vandq_u32(bits, vdupq_n_u32(0xFFFF)),
                vshlq_u32(vshrq_n_u32(bits, 16), vreinterpretq_s32_u32(first)),
            );
            let count = vreinterpretq_u64_u32(vaddq_u32(first, vshrq_n_u32(count, 16)));
            let bits = vreinterpretq_u64_u32(bits);
            let first = vandq_u64(count, vdupq_n_u64(0xFFFF_FFFF));
            let bits = vorrq_u64(
                vandq_u64(bits, vdupq_n_u64(0xFFFF_FFFF)),
                vshlq_u64(vshrq_n_u64(bits, 32), vreinterpretq_s64_u64(first)),
            );
            let count = vaddq_u64(first, vshrq_n_u64(count, 32));
            (
                [vgetq_lane_u64(bits, 0), vgetq_lane_u64(bits, 1)],
                [
                    vgetq_lane_u64(count, 0) as u32,
                    vgetq_lane_u64(count, 1) as u32,
                ],
                zeros,
                singles,
            )
        }
    }

    /// [`super::split_scalar`], sixteen pixels a step.
    #[inline(always)]
    pub(super) fn split(row: &[u8], luma: &mut [i16], orange: &mut [i16], green: &mut [i16]) {
        let width = luma.len();
        let mut x = 0;
        while x + STEP <= width {
            let from: &[u8; 48] = row[x * 3..][..48].try_into().expect("sixteen pixels");
            let y: &mut [i16; STEP] = (&mut luma[x..x + STEP]).try_into().expect("a step");
            let co: &mut [i16; STEP] = (&mut orange[x..x + STEP]).try_into().expect("a step");
            let cg: &mut [i16; STEP] = (&mut green[x..x + STEP]).try_into().expect("a step");
            // SAFETY: the load reads the array's 48 bytes, each store writes 16 of an array's
            // 32 bytes, and NEON is part of this target.
            unsafe {
                let uint8x16x3_t(r, g, b) = vld3q_u8(from.as_ptr());
                for (at, (r, g, b)) in [
                    (vget_low_u8(r), vget_low_u8(g), vget_low_u8(b)),
                    (vget_high_u8(r), vget_high_u8(g), vget_high_u8(b)),
                ]
                .into_iter()
                .enumerate()
                {
                    let wide = |v| vreinterpretq_s16_u16(vmovl_u8(v));
                    let (r, g, b) = (wide(r), wide(g), wide(b));
                    let orange = vsubq_s16(r, b);
                    let t = vaddq_s16(b, vshrq_n_s16(orange, 1));
                    let green = vsubq_s16(g, t);
                    vst1q_s16(
                        y.as_mut_ptr().add(at * 8),
                        vaddq_s16(t, vshrq_n_s16(green, 1)),
                    );
                    vst1q_s16(co.as_mut_ptr().add(at * 8), orange);
                    vst1q_s16(cg.as_mut_ptr().add(at * 8), green);
                }
            }
            x += STEP;
        }
        super::split_scalar(
            &row[x * 3..],
            &mut luma[x..],
            &mut orange[x..],
            &mut green[x..],
        );
    }

    #[inline(always)]
    pub(super) fn spill(singles: [[uint16x8_t; 2]; 2]) -> Singles {
        let [a, b] = singles;
        [0, 1].map(|k| {
            let mut to = [0u16; STEP];
            // SAFETY: each store writes eight of the array's sixteen samples.
            unsafe {
                vst1q_u16(to.as_mut_ptr(), a[k]);
                vst1q_u16(to.as_mut_ptr().add(8), b[k]);
            }
            to
        })
    }

    #[inline(always)]
    pub(super) fn step(
        row: &[i16; STEP + 1],
        above: &[i16; STEP + 1],
        code: &Code,
    ) -> Packed<[[uint16x8_t; 2]; 2]> {
        let (a, m, x, s) = half(&row[..9], &above[..9], code);
        let (b, n, y, t) = half(&row[8..], &above[8..], code);
        Packed {
            bits: [a[0], a[1], b[0], b[1]],
            lengths: [m[0], m[1], n[0], n[1]],
            zeros: x | y << 8,
            singles: [s, t],
        }
    }
}

/// One thread's buffers.
struct Scratch {
    planes: Planes,
    out: Vec<u8>,
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn group_with<S>(
    scratch: &mut Planes,
    picture: &Picture,
    g: usize,
    codes: &[Code],
    sink: &mut Sink,
    split: impl Fn(&[u8], &mut [i16], &mut [i16], &mut [i16]),
    step: impl Fn(&[i16; STEP + 1], &[i16; STEP + 1], &Code) -> Packed<S> + Copy,
    spill: impl Fn(S) -> Singles + Copy,
) {
    scratch.load(picture, g, 0..GROUP_SIDE, split);
    let width = scratch.width;
    for (c, code) in codes.iter().enumerate() {
        write_plane(scratch.channel(c), width, code, sink, step, spill);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn group_avx2(planes: &mut Planes, picture: &Picture, g: usize, codes: &[Code], sink: &mut Sink) {
    group_with(
        planes,
        picture,
        g,
        codes,
        sink,
        |row, y, co, cg| avx2::split(row, y, co, cg),
        |row, above, code| avx2::step(row, above, code),
        |singles| avx2::spill(singles),
    );
}

/// Loads group `g` and appends its samples to `sink`.
#[allow(unsafe_code)]
fn group(planes: &mut Planes, picture: &Picture, g: usize, codes: &[Code], sink: &mut Sink) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor has AVX2.
        return unsafe { group_avx2(planes, picture, g, codes, sink) };
    }
    #[cfg(target_arch = "aarch64")]
    group_with(
        planes,
        picture,
        g,
        codes,
        sink,
        neon::split,
        neon::step,
        neon::spill,
    );
    #[cfg(not(target_arch = "aarch64"))]
    group_with(
        planes,
        picture,
        g,
        codes,
        sink,
        split_scalar,
        step_scalar,
        |singles| singles,
    );
}

/// Fits each channel's code to a sample of rows.
fn fit(picture: &Picture, groups: usize, threads: usize) -> Vec<Code> {
    let step = picture.step;
    let (_, sampled) = parallel(
        groups,
        threads,
        || (Planes::empty(), vec![[0u64; RUNS + 19]; step]),
        |(planes, counts), g| {
            for y in (SAMPLE_EVERY / 2..GROUP_SIDE).step_by(SAMPLE_EVERY) {
                // The row and the one above it.
                planes.load(picture, g, y - 1..y + 1, split_scalar);
                let (stride, last) = (planes.stride(), planes.height - 1);
                for (c, counts) in counts.iter_mut().enumerate() {
                    let plane = planes.channel(c);
                    lead(plane, stride, last);
                    count_row(plane, stride, last, counts);
                }
                // A short group has no further rows.
                if last == 0 {
                    break;
                }
            }
        },
    );
    (0..step)
        .map(|c| {
            // Every symbol that can occur needs a code.
            let mut counts = [1u64; RUNS + 19];
            counts[11..RUNS].fill(0);
            for (_, one) in &sampled {
                for (all, n) in counts.iter_mut().zip(one[c]) {
                    *all += n * 8;
                }
            }
            let prefix = PrefixCode::branched(&counts, RUNS, CODE_LIMIT);
            Code::new(prefix)
        })
        .collect()
}

impl Code {
    fn new(prefix: PrefixCode) -> Self {
        let mut code = Self {
            codes: [0; STEP],
            lengths: [0; STEP],
            shifts: [0; STEP],
            prefix,
        };
        for token in 0..11 {
            code.codes[token] = code.prefix.codes[token] as u8;
            code.lengths[token] = code.prefix.lengths[token];
            code.shifts[token] = 1 << code.prefix.lengths[token];
        }
        code
    }
}

impl Planes {
    fn empty() -> Self {
        Self {
            width: 0,
            height: 0,
            samples: Vec::new(),
        }
    }
}

/// A leaf for each channel, told apart by the channel's number.
fn channel_tree(low: usize, high: usize) -> Node {
    if low == high {
        return leaf(low, GRADIENT, 0);
    }
    let mid = (low + high) / 2;
    split(
        0,
        mid as i32,
        channel_tree(mid + 1, high),
        channel_tree(low, mid),
    )
}

/// The tree, the codes and the colour transform that every group shares.
fn global(codes: &[Code]) -> BitWriter {
    let mut w = BitWriter::default();
    w.put(1, 1); // default LF quantisation
    w.put(1, 1); // a tree for all groups follows
    let (tokens, channels) = tree::serialise(&channel_tree(0, codes.len() - 1));
    tree::write(&mut w, &tokens);

    w.put(1, 1); // run lengths
    w.put(2, 3);
    w.put(15, RUNS as u64 - 8);
    w.put(2, 2);
    w.put(2, MIN_RUN as u64 - 5);
    CONFIG.write(&mut w, 8);
    // Each leaf has its channel's code; distances have their own, the last.
    let mut map: Vec<u8> = channels.iter().map(|&c| c as u8).collect();
    map.push(codes.len() as u8);
    write_context_map(&mut w, &map);
    let mut prefixes: Vec<PrefixCode> = codes.iter().map(|c| c.prefix.clone()).collect();
    // Distance symbol 1 is the sample just before.
    prefixes.push(PrefixCode::from_counts(&[0, 1]));
    write_prefix_codes(&mut w, CONFIG, &prefixes);

    w.put(1, 1); // use the global tree
    w.put(1, 1); // default weighted predictor
    w.put(2, 1); // one transform
    w.put(2, 0); // RCT
    w.put(5, 0); // from channel 0
    w.put(2, 0); // YCoCg
    w
}

/// Room for a group's worst case: sixteen bits a sample.
fn room(width: usize, height: usize, channels: usize) -> usize {
    width * height * channels * 2 + 64
}

pub(crate) fn encode(
    pixels: &[u8],
    width: usize,
    height: usize,
    layout: Layout,
    threads: usize,
) -> Vec<u8> {
    let step = layout.channels();
    let picture = Picture {
        pixels,
        width,
        step,
    };
    let groups = width.div_ceil(GROUP_SIDE) * height.div_ceil(GROUP_SIDE);
    let codes = fit(&picture, groups, threads);
    let shared = global(&codes);
    if groups == 1 {
        let (mut out, held, used) = shared.into_parts();
        let at = out.len();
        out.resize(at + room(width, height, step), 0);
        let mut sink = Sink {
            out,
            at,
            held,
            used,
        };
        group(&mut Planes::empty(), &picture, 0, &codes, &mut sink);
        return assemble(width, height, layout, 1, &[sink.finish().1]);
    }
    let lf_groups = width.div_ceil(LF_GROUP_SIDE) * height.div_ceil(LF_GROUP_SIDE);
    let mut sections = Vec::with_capacity(2 + lf_groups + groups);
    sections.push(shared.finish());
    // Modular pictures have nothing in the LF groups or the HF global section.
    sections.resize(2 + lf_groups, Vec::new());
    let (coded, _) = parallel(
        groups,
        threads,
        || Scratch {
            planes: Planes::empty(),
            out: vec![0; room(GROUP_SIDE, GROUP_SIDE, step)],
        },
        |scratch, g| {
            let mut sink = Sink {
                out: std::mem::take(&mut scratch.out),
                at: 0,
                held: 0,
                used: 0,
            };
            // The global tree, default weighted predictor, no transforms of its own.
            sink.put(4, 0b0011);
            group(&mut scratch.planes, &picture, g, &codes, &mut sink);
            let (out, coded) = sink.finish();
            scratch.out = out;
            coded
        },
    );
    sections.extend(coded);
    assemble(width, height, layout, 1, &sections)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The vector steps must write what the portable one does.
    #[test]
    fn vector_and_portable_steps_agree() {
        let mut counts = [1u64; RUNS + 19];
        counts[11..RUNS].fill(0);
        let prefix = PrefixCode::branched(&counts, RUNS, CODE_LIMIT);
        let code = Code::new(prefix);
        let mut seed = 7u64;
        let mut sample = |spread: u32| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((seed >> 40) as u32 % spread) as i16 - (spread / 2) as i16
        };
        for round in 0..4000 {
            let spread = [1, 3, 9, 100, 511][round % 5];
            let row: [i16; STEP + 1] = std::array::from_fn(|_| sample(spread));
            let above: [i16; STEP + 1] = std::array::from_fn(|_| sample(spread));
            let want = step_scalar(&row, &above, &code);
            #[cfg(target_arch = "x86_64")]
            if std::arch::is_x86_feature_detected!("avx2") {
                // SAFETY: the processor has AVX2.
                #[allow(unsafe_code)]
                let (got, singles) = unsafe {
                    let got = avx2::step(&row, &above, &code);
                    let singles = avx2::spill(got.singles);
                    (got, singles)
                };
                assert_eq!(
                    (got.bits, got.lengths, got.zeros, singles),
                    (want.bits, want.lengths, want.zeros, want.singles)
                );
            }
            #[cfg(target_arch = "aarch64")]
            {
                let got = neon::step(&row, &above, &code);
                assert_eq!(
                    (got.bits, got.lengths, got.zeros, neon::spill(got.singles)),
                    (want.bits, want.lengths, want.zeros, want.singles)
                );
            }
        }
    }
}

//! One 256x256 group: convert, sharpen against the decoder's blur, transform, quantise, and turn
//! the AC coefficients into tokens. DC values are handed back for the LF group to code.

use super::color::xyb;
use super::dct::forward;
use super::quant::{B, ORDER, Quant, X, Y};
use crate::ans::Token;
use crate::frame::GROUP_SIDE;
use crate::simd::F8;

/// Pixels read beyond each edge, for the sharpening filter.
const BORDER: usize = 2;
const STRIDE: usize = GROUP_SIDE + 16;
const BLOCKS: usize = GROUP_SIDE / 8;

/// Block contexts: luma has its own, the two chroma channels share one.
pub(crate) const BLOCK_CONTEXTS: usize = 2;
const NONZERO_BUCKETS: usize = 37;
const ZERO_CONTEXTS: usize = 458;
pub(crate) const AC_CONTEXTS: usize = BLOCK_CONTEXTS * (NONZERO_BUCKETS + ZERO_CONTEXTS);

/// Context offsets by coefficient position and by how many nonzeros remain.
#[rustfmt::skip]
const FREQUENCY: [u16; 64] = [
    0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 15, 16, 16, 17, 17, 18, 18, 19, 19,
    20, 20, 21, 21, 22, 22, 23, 23, 23, 23, 24, 24, 24, 24, 25, 25, 25, 25, 26, 26, 26, 26, 27, 27,
    27, 27, 28, 28, 28, 28, 29, 29, 29, 29, 30, 30, 30, 30,
];
const REMAINING: [u16; 64] = {
    let mut t = [0u16; 64];
    let mut i = 1;
    while i < 64 {
        t[i] = match i {
            1 => 0,
            2 => 31,
            3..5 => 62,
            5..9 => 93,
            9..13 => 123,
            13..21 => 152,
            21..33 => 180,
            _ => 206,
        };
        i += 1;
    }
    t
};

/// Where a group sits and the picture it is cut from.
pub(crate) struct Source<'a> {
    pub pixels: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub linear: &'a [f32; 256],
}

pub(crate) struct Group {
    pub tokens: Vec<Token>,
    /// Quantised DC of each channel, one per block, row by row.
    pub dc: [Vec<i32>; 3],
}

/// Working memory one thread reuses from group to group.
pub(crate) struct Scratch {
    /// X, Y and B with their borders.
    raw: [Vec<f32>; 3],
    /// The same, sharpened, a whole number of blocks each way.
    sharp: [Vec<f32>; 3],
}

impl Scratch {
    pub fn new() -> Self {
        let plane = || vec![0.0; STRIDE * (GROUP_SIDE + 2 * BORDER)];
        Self {
            raw: std::array::from_fn(|_| plane()),
            sharp: std::array::from_fn(|_| plane()),
        }
    }
}

/// Fills the planes with the group's XYB, repeating the picture's edges where it runs out.
#[inline(always)]
fn convert(src: &Source, x0: usize, y0: usize, w: usize, h: usize, planes: &mut [Vec<f32>; 3]) {
    let across = w + 2 * BORDER;
    let mut linear = [[0.0f32; STRIDE]; 3];
    for row in 0..h + 2 * BORDER {
        let y = (y0 + row).saturating_sub(BORDER).min(src.height - 1);
        let line = &src.pixels[y * src.width * 3..][..src.width * 3];
        let first = x0.saturating_sub(BORDER);
        let lead = BORDER - (x0 - first);
        let count = (x0 + w + BORDER).min(src.width) - first;
        for (i, p) in line[first * 3..][..count * 3].chunks_exact(3).enumerate() {
            for c in 0..3 {
                linear[c][lead + i] = src.linear[p[c] as usize];
            }
        }
        for plane in &mut linear {
            let (left, right) = (plane[lead], plane[lead + count - 1]);
            plane[..lead].fill(left);
            plane[lead + count..across.next_multiple_of(8)].fill(right);
        }
        let at = row * STRIDE;
        for i in (0..across).step_by(8) {
            let (x, yy, b) = xyb(
                F8::load(&linear[0][i..]),
                F8::load(&linear[1][i..]),
                F8::load(&linear[2][i..]),
            );
            x.store(&mut planes[X][at + i..]);
            yy.store(&mut planes[Y][at + i..]);
            b.store(&mut planes[B][at + i..]);
        }
    }
}

/// The decoder blurs each pixel with its neighbours; this 5x5 filter undoes most of that first.
#[inline(always)]
fn sharpen(raw: &[f32], w: usize, h: usize, out: &mut [f32]) {
    // Centre, then by distance: beside, diagonal, two along, knight's move, two diagonal.
    const K: [f32; 5] = [
        -0.094_958_156,
        -0.041_031_725,
        0.013_710_005,
        0.006_510_206,
        -0.001_478_906_3,
    ];
    let norm = 1.0 / (1.0 + 4.0 * (K[0] + K[1] + K[2] + K[4] + 2.0 * K[3]));
    for y in 0..h {
        let rows: [&[f32]; 5] = std::array::from_fn(|i| &raw[(y + i) * STRIDE..][..STRIDE]);
        let out = &mut out[y * STRIDE..][..w];
        for x in (0..w).step_by(8) {
            let at = |row: usize, dx: usize| F8::load(&rows[row][x + dx..]);
            let beside = at(1, 2) + at(3, 2) + at(2, 1) + at(2, 3);
            let diagonal = at(1, 1) + at(1, 3) + at(3, 1) + at(3, 3);
            let two = at(0, 2) + at(4, 2) + at(2, 0) + at(2, 4);
            let knight = at(0, 1)
                + at(0, 3)
                + at(1, 0)
                + at(1, 4)
                + at(3, 0)
                + at(3, 4)
                + at(4, 1)
                + at(4, 3);
            let corner = at(0, 0) + at(0, 4) + at(4, 0) + at(4, 4);
            let sum = at(2, 2)
                + beside * K[0]
                + diagonal * K[1]
                + two * K[2]
                + knight * K[3]
                + corner * K[4];
            (sum * norm).store(&mut out[x..]);
        }
    }
}

/// Rounds each coefficient, dropping those too small to be worth their bits.
#[inline(always)]
fn quantise(coefficients: &[F8; 8], multipliers: &[f32], qf: f32, out: &mut [i32; 64]) {
    for u in 0..8 {
        let v = coefficients[u] * F8::load(&multipliers[u * 8..]) * qf;
        for j in 0..8 {
            let value = v.0[j];
            // Higher frequencies are zeroed a little more readily.
            let threshold = if u < 4 && j < 4 { 0.58 } else { 0.62 };
            let rounded = (value + 0.5f32.copysign(value)) as i32;
            out[u * 8 + j] = if value.abs() >= threshold { rounded } else { 0 };
        }
    }
}

/// What the decoder will rebuild from `q`: small magnitudes are pulled toward zero.
#[inline(always)]
fn rebuild_luma(q: i32) -> f32 {
    let f = q as f32;
    match q {
        0 => 0.0,
        1 => 0.929_95,
        -1 => -0.929_95,
        _ => f - 0.145 / f,
    }
}

/// Appends one channel of one block, and returns how many of its AC coefficients are not zero.
#[inline(always)]
fn tokenise(q: &[i32; 64], block_context: usize, predicted: u32, tokens: &mut Vec<Token>) -> u32 {
    let count = q[1..].iter().map(|&v| u32::from(v != 0)).sum::<u32>();
    let bucket = if predicted < 8 {
        predicted
    } else {
        4 + predicted.min(64) / 2
    };
    tokens.push(Token::new(
        bucket as usize * BLOCK_CONTEXTS + block_context,
        count,
    ));
    let base = BLOCK_CONTEXTS * NONZERO_BUCKETS + ZERO_CONTEXTS * block_context;
    let mut left = count;
    let mut previous = usize::from(count <= 4);
    let mut k = 1;
    while left > 0 {
        let v = q[ORDER[k] as usize & 63];
        let context =
            base + (REMAINING[left as usize & 63] + FREQUENCY[k & 63]) as usize * 2 + previous;
        tokens.push(Token::new(context, crate::tree::pack_signed(v)));
        previous = usize::from(v != 0);
        left -= previous as u32;
        k += 1;
    }
    count
}

#[inline(always)]
fn encode_impl(src: &Source, quant: &Quant, x0: usize, y0: usize, scratch: &mut Scratch) -> Group {
    let (w, h) = (
        (src.width - x0).min(GROUP_SIDE),
        (src.height - y0).min(GROUP_SIDE),
    );
    let (bw, bh) = (w.div_ceil(8), h.div_ceil(8));
    let (full_w, full_h) = (bw * 8, bh * 8);
    convert(src, x0, y0, full_w, full_h, &mut scratch.raw);
    for c in 0..3 {
        sharpen(&scratch.raw[c], full_w, full_h, &mut scratch.sharp[c]);
    }

    let mut tokens = Vec::with_capacity(bw * bh * 48);
    let mut dc: [Vec<i32>; 3] = std::array::from_fn(|_| vec![0; bw * bh]);
    // Nonzero counts of the row of blocks above, then of this one as it is filled.
    let mut counts = [[0u32; BLOCKS]; 3];
    let qf = quant.qf as f32;
    let mut inverse_luma = [0.0f32; 64];
    for (out, &m) in inverse_luma.iter_mut().zip(&quant.ac[Y]) {
        *out = 1.0 / (m * qf);
    }
    let mut q = [[0i32; 64]; 3];
    for by in 0..bh {
        for bx in 0..bw {
            let index = by * bw + bx;
            let block = |c: usize| -> [F8; 8] {
                let at = by * 8 * STRIDE + bx * 8;
                let mut rows: [F8; 8] =
                    std::array::from_fn(|r| F8::load(&scratch.sharp[c][at + r * STRIDE..]));
                forward(&mut rows);
                rows
            };

            let luma = block(Y);
            quantise(&luma, &quant.ac[Y], qf, &mut q[Y]);
            let luma_dc = round(luma[0].0[0] * quant.dc[Y]);
            dc[Y][index] = luma_dc;

            let chroma = block(X);
            quantise(&chroma, &quant.ac[X], qf, &mut q[X]);
            dc[X][index] = round(chroma[0].0[0] * quant.dc[X]);

            // B is coded as what is left after the luma the decoder will have.
            let mut blue = block(B);
            dc[B][index] = round(blue[0].0[0] * quant.dc[B] - luma_dc as f32 * 0.5);
            for u in 0..8 {
                for v in 0..8 {
                    blue[u].0[v] -= rebuild_luma(q[Y][u * 8 + v]) * inverse_luma[u * 8 + v];
                }
            }
            quantise(&blue, &quant.ac[B], qf, &mut q[B]);

            for c in [Y, X, B] {
                let above = (by > 0).then(|| counts[c][bx]);
                let beside = (bx > 0).then(|| counts[c][bx - 1]);
                let predicted = match (beside, above) {
                    (None, None) => 32,
                    (None, Some(a)) => a,
                    (Some(l), None) => l,
                    (Some(l), Some(a)) => (l + a + 1) / 2,
                };
                let block_context = usize::from(c != Y);
                counts[c][bx] = tokenise(&q[c], block_context, predicted, &mut tokens);
            }
        }
    }
    Group { tokens, dc }
}

#[inline(always)]
fn round(v: f32) -> i32 {
    (v + 0.5f32.copysign(v)) as i32
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn encode_avx2(src: &Source, quant: &Quant, x0: usize, y0: usize, scratch: &mut Scratch) -> Group {
    encode_impl(src, quant, x0, y0, scratch)
}

/// Encodes the group whose top left pixel is `(x0, y0)`.
#[allow(unsafe_code)]
pub(crate) fn encode(
    src: &Source,
    quant: &Quant,
    x0: usize,
    y0: usize,
    scratch: &mut Scratch,
) -> Group {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor was just found to have AVX2, the only thing the call needs.
        return unsafe { encode_avx2(src, quant, x0, y0, scratch) };
    }
    encode_impl(src, quant, x0, y0, scratch)
}

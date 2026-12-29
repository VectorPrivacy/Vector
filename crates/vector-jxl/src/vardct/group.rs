//! One 256x256 group: convert, sharpen against the decoder's blur, transform, quantise, and turn
//! the AC coefficients into tokens. DC values are handed back for the LF group to code.

use super::aq::{self, Cells};
use super::color::xyb;
use super::dct::forward;
use super::quant::{B, Quant, X, Y};
use crate::ans::{Histograms, Token};
use crate::frame::GROUP_SIDE;
use crate::simd::F8;

/// Pixels read beyond each edge, for the sharpening filter.
const BORDER: usize = 2;
const STRIDE: usize = GROUP_SIDE + 16;
const BLOCKS: usize = GROUP_SIDE / 8;
/// Blocks along the side of the tiles that chroma prediction is chosen for.
const TILE: usize = 8;
const COLOUR_FACTOR: f32 = 84.0;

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

/// A group after quantisation: everything its sections are made from.
pub(crate) struct Group {
    /// Blocks across and down.
    bw: usize,
    bh: usize,
    /// Quantised DC of each channel, one per block, row by row.
    pub dc: [Vec<i32>; 3],
    /// The AC scale of each block.
    pub scales: Vec<u8>,
    /// How much of the luma X and B are predicted by in each 64x64 tile, in 84ths.
    pub x_from_y: Vec<u8>,
    pub b_from_y: Vec<u8>,
    /// Which AC coefficients of each block are not zero, for Y, X and B in turn.
    masks: Vec<u64>,
    /// Those coefficients, by position, in the same order.
    values: Vec<i16>,
    /// How many of each channel's blocks have a coefficient at each position.
    pub used: [[u32; 64]; 3],
}

/// The order each channel's AC coefficients are sent in; channels as Y, X, B.
pub(crate) type Orders = [[u8; 64]; 3];

/// Working memory one thread reuses from group to group.
pub(crate) struct Scratch {
    /// X, Y and B with their borders.
    raw: [Vec<f32>; 3],
    /// The same, sharpened, a whole number of blocks each way.
    sharp: [Vec<f32>; 3],
    cells: Cells,
    field: Vec<f32>,
    /// One row of tiles' coefficients: X, Y and B of every block in turn.
    coefficients: Vec<[[F8; 8]; 3]>,
}

impl Scratch {
    pub fn new() -> Self {
        let plane = || vec![0.0; STRIDE * (GROUP_SIDE + 2 * BORDER)];
        Self {
            raw: std::array::from_fn(|_| plane()),
            sharp: std::array::from_fn(|_| plane()),
            cells: Cells::new(),
            field: vec![0.0; BLOCKS * BLOCKS],
            coefficients: vec![[[F8([0.0; 8]); 8]; 3]; TILE * BLOCKS],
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

/// Below these magnitudes a coefficient is dropped, by quadrant of the block: low frequencies,
/// then the two mixed, then the highest.
type Thresholds = [f32; 4];

/// Rounds each coefficient, dropping those too small to be worth their bits.
#[inline(always)]
fn quantise(
    coefficients: &[F8; 8],
    multipliers: &[f32],
    qf: f32,
    thresholds: &Thresholds,
    out: &mut [i32; 64],
) {
    for u in 0..8 {
        let v = coefficients[u] * F8::load(&multipliers[u * 8..]) * qf;
        for j in 0..8 {
            let value = v.0[j];
            let threshold = thresholds[u / 4 * 2 + j / 4];
            let rounded = (value + 0.5f32.copysign(value)) as i32;
            out[u * 8 + j] = if value.abs() >= threshold { rounded } else { 0 };
        }
    }
}

/// Looks at what one channel of a block would lose at the scale `qf`, and returns the scale it
/// asks for instead: finer where a flat or lone detail would show, coarser where the block is busy.
/// The rules and their constants are libjxl's (see LICENSE-libjxl).
#[inline(always)]
fn adjust(
    coefficients: &[F8; 8],
    multipliers: &[f32],
    qf: i32,
    channel: usize,
    thresholds: &mut Thresholds,
) -> i32 {
    // Sums of magnitudes kept, and the largest amount dropped to zero, by quadrant.
    let mut kept = [0.0f32; 4];
    let mut lost = [0.0f32; 4];
    // How much sits in the corner of the highest frequencies.
    let mut corner = 0.0f32;
    for u in 0..8 {
        let v = coefficients[u] * F8::load(&multipliers[u * 8..]) * qf as f32;
        for j in 0..8 {
            if u == 0 && j == 0 {
                continue;
            }
            let value = v.0[j].abs();
            let quadrant = u / 4 * 2 + j / 4;
            if value >= thresholds[quadrant] {
                let rounded = (value + 0.5) as i32 as f32;
                kept[quadrant] += rounded;
                if (u == 7 && j >= 4) || (j == 7 && u >= 4) {
                    corner += value;
                }
            } else {
                lost[quadrant] = lost[quadrant].max(value);
            }
        }
    }
    let total: f32 = kept.iter().sum();
    let mut scale = qf;
    if channel == Y && total * 8.0 < 1.0 {
        let worth = |i: usize| kept[i] == 0.0 && lost[i] > 0.46;
        if (1..4).any(worth) {
            scale += 1;
        }
        // Keep the largest of what would all have vanished.
        let finer = scale as f32 / qf as f32 * 0.9999;
        if worth(3) {
            thresholds[3] = lost[3] * finer;
        } else if worth(1) || worth(2) {
            thresholds[1] = lost[1].max(lost[2]) * finer;
            thresholds[2] = thresholds[1];
        } else if worth(0) {
            thresholds[0] = lost[0] * finer;
        }
    }
    let weight = [70.0, 30.0, 60.0][channel];
    if weight * corner >= total + 1.0 {
        scale = (scale as f32 + weight * corner / (total + 1.0)) as i32;
    }
    if total < 11.0 {
        scale += 1;
    }
    let activity = kept.iter().fold(15.0f32, |a, &k| a.min(k)) as i32;
    if channel == Y {
        for t in &mut thresholds[1..] {
            *t += 0.01 * activity as f32;
        }
    }
    (scale - activity).max((scale / 2).max(4)).min(255)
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

/// Keeps the nonzero AC coefficients of one channel of one block.
#[inline(always)]
fn keep(q: &[i32; 64], group: &mut Group, channel: usize) {
    let mut mask = 0u64;
    for (i, &v) in q.iter().enumerate() {
        mask |= u64::from(v != 0) << i;
    }
    mask &= !1;
    group.masks.push(mask);
    let mut left = mask;
    while left != 0 {
        let i = left.trailing_zeros() as usize;
        group.values.push(q[i].clamp(-32767, 32767) as i16);
        group.used[channel][i] += 1;
        left &= left - 1;
    }
}

/// The least-squares share of luma in each chroma channel over a tile's AC coefficients,
/// weighted as they will be quantised and leaning towards the default when there is little to go on.
#[inline(always)]
fn fit_chroma<'a>(blocks: impl Iterator<Item = &'a [[F8; 8]; 3]>, quant: &Quant) -> (i8, i8) {
    const LEAN: f32 = 1.0;
    let zero = F8([0.0; 8]);
    // Products with luma, and luma squared, under X's weights and under B's.
    let [mut xy, mut xx, mut by, mut bb] = [zero; 4];
    for block in blocks {
        for u in 0..8 {
            let weigh = |c: usize| F8::load(&quant.ac[c][u * 8..]);
            let (mx, mb) = (weigh(X), weigh(B));
            let mut luma = block[Y][u];
            let (mut x, mut b) = (block[X][u], block[B][u] - block[Y][u]);
            if u == 0 {
                (luma.0[0], x.0[0], b.0[0]) = (0.0, 0.0, 0.0);
            }
            let (lx, lb) = (luma * mx, luma * mb);
            xy = xy + x * mx * lx;
            xx = xx + lx * lx;
            by = by + b * mb * lb;
            bb = bb + lb * lb;
        }
    }
    let fit = |products: F8, squares: F8| {
        let ratio = products.0.iter().sum::<f32>() / (squares.0.iter().sum::<f32>() + LEAN);
        (ratio * COLOUR_FACTOR).round().clamp(-127.0, 127.0) as i8
    };
    (fit(xy, xx), fit(by, bb))
}

/// The group's AC tokens, each block's channels in turn, counted into `histograms`.
pub(crate) fn tokenise(group: &Group, orders: &Orders, histograms: &mut Histograms) -> Vec<Token> {
    let (bw, bh) = (group.bw, group.bh);
    let mut tokens = Vec::with_capacity(group.values.len() * 2 + bw * bh * 3);
    // Nonzero counts of the row of blocks above, then of this one as it is filled.
    let mut counts = [[0u32; BLOCKS]; 3];
    let mut dense = [0i16; 64];
    let mut masks = group.masks.iter();
    let mut values = group.values.iter();
    for by in 0..bh {
        for bx in 0..bw {
            for c in 0..3 {
                let mask = *masks.next().expect("a mask per block and channel");
                let count = mask.count_ones();
                let above = (by > 0).then(|| counts[c][bx]);
                let beside = (bx > 0).then(|| counts[c][bx - 1]);
                let predicted = match (beside, above) {
                    (None, None) => 32,
                    (None, Some(a)) => a,
                    (Some(l), None) => l,
                    (Some(l), Some(a)) => (l + a + 1) / 2,
                };
                counts[c][bx] = count;
                let block_context = usize::from(c != 0);
                let bucket = if predicted < 8 {
                    predicted
                } else {
                    4 + predicted.min(64) / 2
                };
                tokens.push(Token::new(
                    bucket as usize * BLOCK_CONTEXTS + block_context,
                    count,
                ));
                let mut set = mask;
                while set != 0 {
                    dense[set.trailing_zeros() as usize] = *values.next().expect("a value");
                    set &= set - 1;
                }
                let base = BLOCK_CONTEXTS * NONZERO_BUCKETS + ZERO_CONTEXTS * block_context;
                let mut left = count;
                let mut previous = usize::from(count <= 4);
                let mut k = 1;
                while left > 0 {
                    let v = i32::from(dense[usize::from(orders[c][k]) & 63]);
                    let context = base
                        + (REMAINING[left as usize & 63] + FREQUENCY[k & 63]) as usize * 2
                        + previous;
                    tokens.push(Token::new(context, crate::tree::pack_signed(v)));
                    previous = usize::from(v != 0);
                    left -= previous as u32;
                    k += 1;
                }
                let mut set = mask;
                while set != 0 {
                    dense[set.trailing_zeros() as usize] = 0;
                    set &= set - 1;
                }
            }
        }
    }
    histograms.count(&tokens);
    tokens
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

    let planes = aq::Planes {
        x: &scratch.raw[X],
        y: &scratch.raw[Y],
        stride: STRIDE,
        border: BORDER,
    };
    aq::field(
        &planes,
        bw,
        bh,
        quant.distance,
        &mut scratch.cells,
        &mut scratch.field,
    );
    let scales: Vec<u8> = scratch.field[..bw * bh]
        .iter()
        .map(|&f| (f * quant.per_block + 0.5).clamp(1.0, 255.0) as u8)
        .collect();

    let mut group = Group {
        bw,
        bh,
        dc: std::array::from_fn(|_| vec![0; bw * bh]),
        scales,
        x_from_y: vec![0; bw.div_ceil(TILE) * bh.div_ceil(TILE)],
        b_from_y: vec![0; bw.div_ceil(TILE) * bh.div_ceil(TILE)],
        masks: Vec::with_capacity(bw * bh * 3),
        values: Vec::with_capacity(bw * bh * 24),
        used: [[0; 64]; 3],
    };
    let mut inverse_luma = [0.0f32; 64];
    for (out, &m) in inverse_luma.iter_mut().zip(&quant.ac[Y]) {
        *out = 1.0 / m;
    }
    let mut q = [[0i32; 64]; 3];
    for by in 0..bh {
        if by % TILE == 0 {
            // Transform a row of tiles, then fit each tile's chroma prediction.
            let rows = TILE.min(bh - by);
            for ty in 0..rows {
                for bx in 0..bw {
                    let at = (by + ty) * 8 * STRIDE + bx * 8;
                    for c in [X, Y, B] {
                        let block = &mut scratch.coefficients[ty * BLOCKS + bx][c];
                        *block =
                            std::array::from_fn(|r| F8::load(&scratch.sharp[c][at + r * STRIDE..]));
                        forward(block);
                    }
                }
            }
            for tx in 0..bw.div_ceil(TILE) {
                let tile = by / TILE * bw.div_ceil(TILE) + tx;
                let blocks = (0..rows).flat_map(|ty| {
                    let row = &scratch.coefficients[ty * BLOCKS..];
                    row[tx * TILE..((tx + 1) * TILE).min(bw)].iter()
                });
                let (x, b) = fit_chroma(blocks, quant);
                (group.x_from_y[tile], group.b_from_y[tile]) = (x as u8, b as u8);
            }
        }
        for bx in 0..bw {
            let index = by * bw + bx;
            let tile = by / TILE * bw.div_ceil(TILE) + bx / TILE;
            let x_ratio = f32::from(group.x_from_y[tile] as i8) / COLOUR_FACTOR;
            let b_ratio = 1.0 + f32::from(group.b_from_y[tile] as i8) / COLOUR_FACTOR;
            let [mut chroma, luma, mut blue] = scratch.coefficients[by % TILE * BLOCKS + bx];

            // The finest scale any channel asks for serves the block.
            let asked = i32::from(group.scales[index]);
            let mut luma_thresholds = [0.58, 0.64, 0.64, 0.64];
            let mut scale = adjust(&luma, &quant.ac[Y], asked, Y, &mut luma_thresholds);
            for (coefficients, c) in [(&chroma, X), (&blue, B)] {
                let mut unused = [0.58, 0.62, 0.62, 0.62];
                scale = scale.max(adjust(coefficients, &quant.ac[c], asked, c, &mut unused));
            }
            group.scales[index] = scale as u8;
            let qf = scale as f32;
            let step = 1.0 / qf;

            quantise(&luma, &quant.ac[Y], qf, &luma_thresholds, &mut q[Y]);
            let luma_dc = round(luma[0].0[0] * quant.dc[Y]);
            group.dc[Y][index] = luma_dc;

            // X and B are coded as what is left after predicting them from the luma the
            // decoder will have. Their DC takes a fixed prediction instead.
            group.dc[X][index] = round(chroma[0].0[0] * quant.dc[X]);
            group.dc[B][index] = round(blue[0].0[0] * quant.dc[B] - luma_dc as f32 * 0.5);
            for u in 0..8 {
                let rebuilt = F8(std::array::from_fn(|v| rebuild_luma(q[Y][u * 8 + v])))
                    * F8::load(&inverse_luma[u * 8..])
                    * step;
                chroma[u] = chroma[u] - rebuilt * x_ratio;
                blue[u] = blue[u] - rebuilt * b_ratio;
            }
            let flat = [0.58, 0.62, 0.62, 0.62];
            quantise(&chroma, &quant.ac[X], qf, &flat, &mut q[X]);
            quantise(&blue, &quant.ac[B], qf, &flat, &mut q[B]);

            for (channel, c) in [Y, X, B].into_iter().enumerate() {
                keep(&q[c], &mut group, channel);
            }
        }
    }
    group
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

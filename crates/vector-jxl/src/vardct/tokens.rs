//! A group's quantised AC coefficients as tokens, each read in a context that says how many
//! nonzeros are left and how far along the block is (annex I.5).

use super::group::{Group, SKIP};
use super::quant::Quant;
use super::shape::{MOST, SHAPES, Shape};
use crate::ans::{Histograms, Token};
use crate::tree::pack_signed;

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

/// The order each channel's 8x8 blocks are sent in; channels as Y, X, B.
pub(crate) type Orders = [[u16; 64]; 3];

/// The group's AC tokens, each block's channels in turn, counted into `histograms`.
pub(crate) fn tokenise(
    group: &Group,
    quant: &Quant,
    orders: &Orders,
    histograms: &mut Histograms,
) -> Vec<Token> {
    let (bw, bh) = (group.bw, group.bh);
    let mut tokens = Vec::with_capacity(group.values.len() * 2 + bw * bh * 3);
    // What each block predicts its neighbours' counts to be.
    let mut nearby: [Vec<u32>; 3] = std::array::from_fn(|_| vec![0; bw * bh]);
    let mut dense = [0i16; MOST];
    let mut counts = group.counts.iter();
    let mut values = group.values.iter();
    for by in 0..bh {
        for bx in 0..bw {
            let at = by * bw + bx;
            if group.shapes[at] == SKIP {
                continue;
            }
            let shape = SHAPES[usize::from(group.shapes[at])];
            let (cx, cy) = shape.blocks();
            let blocks = cx * cy;
            let log_blocks = blocks.trailing_zeros();
            for c in 0..3 {
                let count = u32::from(*counts.next().expect("a count per block and channel"));
                let above = (by > 0).then(|| nearby[c][at - bw]);
                let beside = (bx > 0).then(|| nearby[c][at - 1]);
                let predicted = match (beside, above) {
                    (None, None) => 32,
                    (None, Some(a)) => a,
                    (Some(l), None) => l,
                    (Some(l), Some(a)) => (l + a).div_ceil(2),
                };
                let share = (count + blocks as u32 - 1) >> log_blocks;
                for row in nearby[c][at..].chunks_mut(bw).take(cy) {
                    row[..cx].fill(share);
                }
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
                let own = values.as_slice()[..count as usize].iter();
                for &v in own.clone() {
                    dense[(v >> 16) as usize] = v as u16 as i16;
                }
                let order: &[u16] = if shape == Shape::Square8 {
                    &orders[c]
                } else {
                    &quant.table(shape).order
                };
                let base = BLOCK_CONTEXTS * NONZERO_BUCKETS + ZERO_CONTEXTS * block_context;
                let mut left = count;
                let mut previous = usize::from(count as usize <= blocks * 4);
                let mut k = blocks;
                while left > 0 {
                    let v = i32::from(dense[usize::from(order[k]) & (MOST - 1)]);
                    let remaining = (left as usize + blocks - 1) >> log_blocks;
                    let context = base
                        + (REMAINING[remaining & 63] + FREQUENCY[(k >> log_blocks) & 63]) as usize
                            * 2
                        + previous;
                    tokens.push(Token::new(context, pack_signed(v)));
                    previous = usize::from(v != 0);
                    left -= previous as u32;
                    k += 1;
                }
                for &v in own {
                    dense[(v >> 16) as usize] = 0;
                }
                if count > 0 {
                    values.nth(count as usize - 1);
                }
            }
        }
    }
    histograms.count(&tokens);
    tokens
}

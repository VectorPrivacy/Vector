//! Coefficient orders fitted to the picture: positions that are rarely used are sent last, so a
//! block's tokens end sooner (annex I.3).

use super::tokens::Orders;
use crate::ans::{Ans, Histograms, Token};
use crate::bits::BitWriter;

/// Below this many blocks an order costs more to send than it saves.
const WORTH_FROM: usize = 64;

/// The fitted order of each channel, from how many of `blocks` blocks used each position.
pub(crate) fn fit(used: &[[u32; 64]; 3], blocks: usize, natural: &[u16; 64]) -> Option<Orders> {
    (blocks >= WORTH_FROM).then(|| {
        std::array::from_fn(|c| {
            let mut order = *natural;
            // Coarse counts: positions used about as often keep the default order, which is
            // cheaper to send.
            let weight =
                |p: u16| (u64::from(used[c][usize::from(p)]) * 128).div_ceil(blocks as u64);
            order[1..].sort_by_key(|&p| std::cmp::Reverse(weight(p)));
            order
        })
    })
}

/// Sends the orders, each as a Lehmer code of the default order's positions.
pub(crate) fn write(orders: &Orders, natural: &[u16; 64], w: &mut BitWriter) {
    let mut rank = [0u8; 64];
    for (i, &p) in natural.iter().enumerate() {
        rank[usize::from(p)] = i as u8;
    }
    let context = |value: u32| (u32::BITS - value.leading_zeros()).min(7) as usize;
    let mut tokens = Vec::new();
    // The format takes X, Y, B; ours are Y, X, B.
    for c in [1, 0, 2] {
        let mut used = 0u64;
        let lehmer: [u32; 64] = std::array::from_fn(|k| {
            let r = rank[usize::from(orders[c][k])];
            let below = (used & ((1u64 << r) - 1)).count_ones();
            used |= 1 << r;
            u32::from(r) - below
        });
        let end = lehmer.iter().rposition(|&l| l != 0).map_or(1, |i| i + 1);
        tokens.push(Token::new(context(64), end as u32 - 1));
        let mut last = 0;
        for &l in &lehmer[1..end] {
            tokens.push(Token::new(context(last), l));
            last = l;
        }
    }
    let mut histograms = Histograms::new(8);
    histograms.count(&tokens);
    let codes = Ans::new(&histograms);
    codes.write_header(w);
    codes.write_stream(&tokens, w);
}

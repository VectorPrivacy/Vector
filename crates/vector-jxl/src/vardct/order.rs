//! Coefficient orders fitted to the picture: positions that are rarely used are sent last, so a
//! block's tokens end sooner (annex I.3).

use super::shape::{KINDS, MOST, POSITIONS};
use crate::ans::{Ans, Histograms, Token};
use crate::bits::BitWriter;

/// Below this many shapes of a kind, its order costs more to send than it saves.
const WORTH_FROM: usize = 64;

/// How many shapes of each kind there are, and how many of them used each position, per channel.
pub(crate) struct Used {
    pub shapes: [usize; KINDS.len()],
    pub positions: [Vec<u32>; 3],
}

impl Default for Used {
    fn default() -> Self {
        Self {
            shapes: [0; KINDS.len()],
            positions: std::array::from_fn(|_| vec![0; POSITIONS]),
        }
    }
}

impl Used {
    pub fn add(&mut self, other: &Used) {
        for (total, part) in self.shapes.iter_mut().zip(other.shapes) {
            *total += part;
        }
        for (total, part) in self.positions.iter_mut().zip(&other.positions) {
            total.iter_mut().zip(part).for_each(|(t, p)| *t += p);
        }
    }
}

/// The order each kind's shapes are sent in.
pub(crate) struct Orders {
    pub natural: [Vec<u16>; KINDS.len()],
    pub fitted: [[Vec<u16>; 3]; KINDS.len()],
    /// Which kinds depart from the default, by the format's numbering.
    pub used: u32,
}

impl Orders {
    pub fn fit(used: &Used) -> Self {
        let natural = KINDS.map(|(_, shape, _)| shape.natural_order());
        let mut mask = 0;
        let fitted = std::array::from_fn(|kind| {
            let (number, shape, at) = KINDS[kind];
            let shapes = used.shapes[kind];
            let (cx, cy) = shape.blocks();
            if shapes >= WORTH_FROM {
                mask |= 1 << number;
            }
            std::array::from_fn(|c| {
                let mut order = natural[kind].clone();
                if shapes >= WORTH_FROM {
                    // Coarse counts: positions used about as often keep the default order, which
                    // is cheaper to send.
                    let weight = |p: u16| {
                        let count = used.positions[c][at + usize::from(p)];
                        (u64::from(count) * 128).div_ceil(shapes as u64)
                    };
                    order[cx * cy..].sort_by_key(|&p| std::cmp::Reverse(weight(p)));
                }
                order
            })
        });
        Self {
            natural,
            fitted,
            used: mask,
        }
    }

    /// Sends the fitted orders, each as a Lehmer code of the default order's positions.
    pub fn write(&self, w: &mut BitWriter) {
        let context = |value: u32| (u32::BITS - value.leading_zeros()).min(7) as usize;
        let mut tokens = Vec::new();
        for (kind, &(number, shape, _)) in KINDS.iter().enumerate() {
            if self.used & (1 << number) == 0 {
                continue;
            }
            let natural = &self.natural[kind];
            let size = natural.len();
            let (cx, cy) = shape.blocks();
            let skip = cx * cy;
            let mut rank = [0u16; MOST];
            for (i, &p) in natural.iter().enumerate() {
                rank[usize::from(p)] = i as u16;
            }
            // The format takes X, Y, B; ours are Y, X, B.
            for c in [1, 0, 2] {
                let order = &self.fitted[kind][c];
                let mut taken = [0u64; MOST / 64];
                let lehmer: Vec<u32> = order
                    .iter()
                    .map(|&p| {
                        let r = usize::from(rank[usize::from(p)]);
                        let below = taken[..r / 64].iter().map(|t| t.count_ones()).sum::<u32>()
                            + (taken[r / 64] & ((1 << (r % 64)) - 1)).count_ones();
                        taken[r / 64] |= 1 << (r % 64);
                        r as u32 - below
                    })
                    .collect();
                let lehmer = &lehmer[skip..];
                let end = lehmer.iter().rposition(|&l| l != 0).map_or(0, |i| i + 1);
                tokens.push(Token::new(context(size as u32), end as u32));
                let mut last = 0;
                for &l in &lehmer[..end] {
                    tokens.push(Token::new(context(last), l));
                    last = l;
                }
            }
        }
        let mut histograms = Histograms::new(8);
        histograms.count(&tokens);
        let codes = Ans::new(&histograms);
        codes.write_header(w);
        codes.write_stream(&tokens, w);
    }
}

//! What a 2048x2048 LF group sends: every block's DC, and the per-block choices, both as modular
//! streams sharing one tree.

use super::group::SKIP;
use super::shape::SHAPES;
use crate::ans::{Ans, Histograms, Token};
use crate::bits::BitWriter;
use crate::tree::{self, GRADIENT, LEFT, Node, ZERO, ladder, leaf, pack_signed, split};

/// Blocks along an LF group's side.
pub(crate) const SIDE: usize = 256;

const SPLITS: &[i16] = &[-3, 2];
const DC_CONTEXTS: usize = 3 * 9;
/// Contexts of the choices: chroma-from-luma maps, block types, block scales, filter strengths.
const MAPS: usize = DC_CONTEXTS;
const TYPES: usize = DC_CONTEXTS + 1;
const SCALES: usize = DC_CONTEXTS + 2;
const SHARPNESS: usize = DC_CONTEXTS + 3;
const CONTEXTS: usize = DC_CONTEXTS + 4;

/// The filter strength every block asks for, the format's middle one.
const SHARP: i32 = 4;

/// The DC of one LF group, in the order the format sends it: Y, X, B.
pub(crate) struct LfGroup {
    pub bw: usize,
    pub bh: usize,
    pub dc: [Vec<i32>; 3],
    /// The shape starting at each block, or [`SKIP`], and that shape's scale.
    pub shapes: Vec<u8>,
    pub scales: Vec<u8>,
    /// Chroma prediction of each 64x64 tile.
    pub x_from_y: Vec<i8>,
    pub b_from_y: Vec<i8>,
}

pub(crate) struct Tree {
    tokens: Vec<u32>,
    /// The leaf number the decoder gives each context.
    leaf_of: [usize; CONTEXTS],
}

impl Tree {
    /// `lf_groups` separates the two kinds of stream, which are numbered apart.
    pub fn new(lf_groups: usize) -> Self {
        let channel = |c: usize| -> Node {
            ladder(10, SPLITS, 0, 2, &|a| {
                ladder(11, SPLITS, 0, 2, &|d| leaf(c * 9 + a * 3 + d, GRADIENT, 0))
            })
        };
        let dc = split(0, 1, channel(2), split(0, 0, channel(1), channel(0)));
        // Row 0 of the third channel holds block types, row 1 the scales less one.
        let choices = split(
            0,
            2,
            leaf(SHARPNESS, ZERO, SHARP),
            split(
                0,
                1,
                split(2, 0, leaf(SCALES, LEFT, 0), leaf(TYPES, ZERO, 0)),
                leaf(MAPS, ZERO, 0),
            ),
        );
        let (tokens, leaves) = tree::serialise(&split(1, 2 * lf_groups as i32, choices, dc));
        let mut leaf_of = [0; CONTEXTS];
        for (number, &context) in leaves.iter().enumerate() {
            leaf_of[context] = number;
        }
        Self { tokens, leaf_of }
    }

    pub fn write(&self, w: &mut BitWriter) {
        tree::write(w, &self.tokens);
    }

    pub fn histograms(&self) -> Histograms {
        Histograms::new(CONTEXTS)
    }
}

/// The DC stream: each value's distance from the clamped gradient of its neighbours.
pub(crate) fn dc_tokens(group: &LfGroup, tree: &Tree) -> Vec<Token> {
    let (w, h) = (group.bw, group.bh);
    let mut tokens = Vec::with_capacity(w * h * 3);
    for (c, plane) in group.dc.iter().enumerate() {
        for y in 0..h {
            for x in 0..w {
                let at = y * w + x;
                let left = if x > 0 {
                    plane[at - 1]
                } else if y > 0 {
                    plane[at - w]
                } else {
                    0
                };
                let top = if y > 0 { plane[at - w] } else { left };
                let corner = if x > 0 && y > 0 {
                    plane[at - w - 1]
                } else {
                    left
                };
                let guess = (left + top - corner).clamp(left.min(top), left.max(top));
                let class = |v: i32| usize::from(v > -3) + usize::from(v > 2);
                let context = c * 9 + class(left - corner) * 3 + class(corner - top);
                tokens.push(Token::new(
                    tree.leaf_of[context],
                    pack_signed(plane[at] - guess),
                ));
            }
        }
    }
    tokens
}

/// How many shapes an LF group is cut into.
fn count(group: &LfGroup) -> usize {
    group.shapes.iter().filter(|&&s| s != SKIP).count()
}

/// The stream of choices: the chroma maps, each shape and its scale, and each block's filter.
pub(crate) fn choice_tokens(group: &LfGroup, tree: &Tree) -> Vec<Token> {
    let (w, h) = (group.bw, group.bh);
    let blocks = w * h;
    let tiles = w.div_ceil(8) * h.div_ceil(8);
    let mut tokens = Vec::with_capacity(2 * tiles + 3 * blocks);
    let token = |context: usize, v: i32| Token::new(tree.leaf_of[context], pack_signed(v));
    let maps = group.x_from_y.iter().chain(&group.b_from_y);
    tokens.extend(maps.map(|&v| token(MAPS, i32::from(v))));
    let chosen = || {
        group
            .shapes
            .iter()
            .zip(&group.scales)
            .filter(|&(&s, _)| s != SKIP)
    };
    tokens.extend(chosen().map(|(&s, _)| token(TYPES, i32::from(SHAPES[usize::from(s)].code()))));
    // Each scale is predicted from the one before, the first from the type above it.
    let mut before = chosen()
        .next()
        .map_or(0, |(&s, _)| i32::from(SHAPES[usize::from(s)].code()));
    for (_, &scale) in chosen() {
        let value = i32::from(scale) - 1;
        tokens.push(token(SCALES, value - before));
        before = value;
    }
    tokens.resize(tokens.len() + blocks, token(SHARPNESS, 0));
    tokens
}

/// The start of every modular stream here: the shared tree, plain weights, no transforms.
fn stream_header(w: &mut BitWriter) {
    w.put(1, 1);
    w.put(1, 1);
    w.put(2, 0);
}

pub(crate) fn write(
    group: &LfGroup,
    dc: &[Token],
    choices: &[Token],
    codes: &Ans,
    w: &mut BitWriter,
) {
    w.put(2, 0); // no extra DC precision
    stream_header(w);
    codes.write_stream(dc, w);
    let blocks = group.bw * group.bh;
    let bits = usize::BITS - (blocks - 1).leading_zeros();
    w.put(bits, count(group) as u64 - 1);
    stream_header(w);
    codes.write_stream(choices, w);
}

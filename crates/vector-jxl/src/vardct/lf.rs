//! What a 2048x2048 LF group sends: every block's DC, and the per-block choices, both as modular
//! streams sharing one tree.

use super::group::SKIP;
use super::shape::SHAPES;
use crate::ans::{Ans, Histograms, Token, estimate};
use crate::bits::BitWriter;
use crate::par::parallel;
use crate::tree::{self, GRADIENT, LEFT, Node, WEIGHTED, ZERO, ladder, leaf, pack_signed, split};
use crate::weighted::{Around, Weighted};

/// Blocks along an LF group's side.
pub(crate) const SIDE: usize = 256;

const SPLITS: &[i16] = &[-3, 2];
/// How many bits the self-correcting predictor must save to be worth taking.
const MARGIN: f32 = 256.0;
/// Where the self-correcting predictor's recent error changes context.
const ERRORS: [i16; 8] = [-48, -20, -8, -2, 2, 8, 20, 48];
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

struct Tree {
    /// DC predicted by the self-correcting predictor, in contexts of its own error.
    weighted: bool,
    tokens: Vec<u32>,
    /// The leaf number the decoder gives each context.
    leaf_of: [usize; CONTEXTS],
}

impl Tree {
    /// `lf_groups` separates the two kinds of stream, which are numbered apart.
    fn new(lf_groups: usize, weighted: bool) -> Self {
        let channel = |c: usize| -> Node {
            if weighted {
                return ladder(15, &ERRORS, 0, ERRORS.len(), &|e| {
                    leaf(c * 9 + e, WEIGHTED, 0)
                });
            }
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
        Self {
            weighted,
            tokens,
            leaf_of,
        }
    }
}

/// Every LF group's streams under one tree.
pub(crate) struct Coded {
    tree: Tree,
    /// Each group's DC and choices.
    tokens: Vec<(Vec<Token>, Vec<Token>)>,
    codes: Ans,
}

impl Coded {
    /// The tree and the codes, which the whole frame shares.
    pub fn write_header(&self, w: &mut BitWriter) {
        tree::write(w, &self.tree.tokens);
        self.codes.write_header(w);
    }

    pub fn write(&self, group: &LfGroup, l: usize, w: &mut BitWriter) {
        let (dc, choices) = &self.tokens[l];
        w.put(2, 0); // no extra DC precision
        stream_header(w);
        self.codes.write_stream(dc, w);
        let blocks = group.bw * group.bh;
        let bits = usize::BITS - (blocks - 1).leading_zeros();
        w.put(bits, count(group) as u64 - 1);
        stream_header(w);
        self.codes.write_stream(choices, w);
    }
}

/// Tokenises the LF groups. With `try_weighted`, both ways of predicting DC, keeping the smaller:
/// the self-correcting one wins on soft and noisy pictures, the gradient on flat graphics.
pub(crate) fn code(groups: &[LfGroup], try_weighted: bool, threads: usize) -> Coded {
    let ways = 1 + usize::from(try_weighted);
    let trees: Vec<Tree> = (0..ways)
        .map(|way| Tree::new(groups.len(), way == 1))
        .collect();
    // A job a channel: the self-correcting predictor is the slow part and each has its own.
    let jobs = 3 * groups.len();
    let (mut dc, _) = parallel(
        ways * jobs,
        threads,
        || (),
        |_, i| dc_tokens(&groups[i % jobs / 3], i % 3, &trees[i / jobs]),
    );
    let cost = |way: usize| {
        let parts = dc[way * jobs..][..jobs].iter();
        estimate(CONTEXTS, parts.map(Vec::as_slice))
    };
    // The estimate leaves out what the codes themselves cost, so only a clear win counts.
    let way = usize::from(try_weighted && cost(1) + MARGIN < cost(0));
    let tree = trees.into_iter().nth(way).expect("a way just costed");
    let mut parts = dc.drain(way * jobs..).take(jobs);
    let (choices, _) = parallel(
        groups.len(),
        threads,
        || (),
        |_, l| choice_tokens(&groups[l], &tree),
    );
    let tokens: Vec<_> = choices
        .into_iter()
        .map(|choices| {
            (
                parts.by_ref().take(3).flatten().collect::<Vec<_>>(),
                choices,
            )
        })
        .collect();
    drop(parts);
    let mut histograms = Histograms::new(CONTEXTS);
    for (dc, choices) in &tokens {
        histograms.count(dc);
        histograms.count(choices);
    }
    Coded {
        codes: Ans::new(&histograms),
        tree,
        tokens,
    }
}

/// The DC stream: each value's distance from what its neighbours predict.
fn dc_tokens(group: &LfGroup, c: usize, tree: &Tree) -> Vec<Token> {
    let (w, h) = (group.bw, group.bh);
    let mut tokens = Vec::with_capacity(w * h);
    let plane = &group.dc[c];
    let mut predictor = tree.weighted.then(|| Weighted::new(w));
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
            let (guess, context) = match &mut predictor {
                Some(p) => {
                    let ne = if y > 0 && x + 1 < w {
                        plane[at - w + 1]
                    } else {
                        top
                    };
                    let around = Around {
                        w: left,
                        n: top,
                        ne,
                    };
                    let (guess, error) = p.predict(x, y, around);
                    p.update(x, y, plane[at]);
                    let e = ERRORS.iter().filter(|&&t| error > i32::from(t)).count();
                    (guess, c * 9 + e)
                }
                None => {
                    let corner = if x > 0 && y > 0 {
                        plane[at - w - 1]
                    } else {
                        left
                    };
                    let guess = (left + top - corner).clamp(left.min(top), left.max(top));
                    let class = |v: i32| usize::from(v > -3) + usize::from(v > 2);
                    (
                        guess,
                        c * 9 + class(left - corner) * 3 + class(corner - top),
                    )
                }
            };
            tokens.push(Token::new(
                tree.leaf_of[context],
                pack_signed(plane[at] - guess),
            ));
        }
    }
    tokens
}

/// How many shapes an LF group is cut into.
fn count(group: &LfGroup) -> usize {
    group.shapes.iter().filter(|&&s| s != SKIP).count()
}

/// The stream of choices: the chroma maps, each shape and its scale, and each block's filter.
fn choice_tokens(group: &LfGroup, tree: &Tree) -> Vec<Token> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn group(dc: impl Fn(usize, usize) -> i32) -> LfGroup {
        let (bw, bh) = (64, 64);
        let plane = || (0..bw * bh).map(|i| dc(i % bw, i / bw)).collect();
        LfGroup {
            bw,
            bh,
            dc: [plane(), plane(), plane()],
            shapes: vec![0; bw * bh],
            scales: vec![5; bw * bh],
            x_from_y: vec![0; 64],
            b_from_y: vec![0; 64],
        }
    }

    #[test]
    fn each_way_of_predicting_dc_is_kept_where_it_is_smaller() {
        // Grain of two strengths, which the self-correcting predictor's error tells apart.
        let mut seed = 7u32;
        let noise: Vec<i32> = (0..64 * 64)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed >> 16) as i32 & 0x3fff
            })
            .collect();
        let sky = group(|x, y| (x + y) as i32 + noise[y * 64 + x] % if x < 32 { 3 } else { 41 });
        assert!(code(&[sky], true, 2).tree.weighted);

        // A clean ramp, which the gradient predicts exactly.
        assert!(!code(&[group(|x, y| (x + y) as i32)], true, 2).tree.weighted);
    }
}

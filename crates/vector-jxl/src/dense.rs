//! Lossless coding for size: a decision tree learnt from the picture picks each sample's
//! predictor and context, and the residuals are coded with ANS.

use crate::Layout;
use crate::ans::{Ans, Histograms, Token};
use crate::bits::BitWriter;
use crate::entropy::CONFIG;
use crate::frame::{GROUP_SIDE, LF_GROUP_SIDE, assemble};
use crate::par::parallel;
use crate::tree::{self, GRADIENT, Node, leaf, pack_signed, serialise, split};
use crate::weighted::{Around, Weighted};

/// The predictors a leaf chooses between, by their numbers in the format.
const PREDICTORS: [u32; 2] = [GRADIENT, 6];
const WP: usize = 1;
const WP_ERROR: usize = 11;

/// Properties 4 to 23: the neighbourhood, then the two previous channels.
const PROPERTIES: usize = 20;
const FIRST_PROPERTY: u32 = 4;

/// Where a property may be split.
const THRESHOLDS: [i32; 43] = [
    -255, -191, -127, -95, -63, -47, -31, -23, -15, -11, -7, -5, -3, -2, -1, 0, 1, 2, 3, 5, 7, 11,
    15, 23, 31, 47, 63, 79, 95, 111, 127, 143, 159, 175, 191, 207, 223, 239, 255, 319, 383, 447,
    511,
];
const BUCKETS: usize = THRESHOLDS.len() + 1;
/// Every token an 8-bit residual can make.
const TOKENS: usize = 48;

/// Samples the tree is learnt from, over all channels.
const SAMPLES: usize = 300_000;
/// Leaves split together. Fixed, so the tree does not depend on the thread count.
const BATCH: usize = 6;
/// Colour transforms worth trying, by the format's numbering; 6 is YCoCg.
const TRANSFORMS: [u32; 3] = [6, 10, 13];
/// Contexts per channel; the format's context map holds 255 in all.
const LEAVES: [usize; 4] = [120, 56, 56, 16];
/// Bits a split must save over the whole picture to pay for its header.
const PENALTY: f32 = 120.0;

/// The reversible colour transform numbered `kind`: a permutation times seven, plus a type.
#[inline(always)]
fn transform(kind: u32, rgb: [i32; 3]) -> [i32; 3] {
    let (order, kind) = ((kind / 7) as usize, kind % 7);
    let first = rgb[order % 3];
    let second = rgb[(order + 1 + order / 3) % 3];
    let third = rgb[(order + 2 - order / 3) % 3];
    if kind == 6 {
        let co = first - third;
        let t = third + (co >> 1);
        let cg = second - t;
        return [t + (cg >> 1), co, cg];
    }
    let third_out = if kind & 1 != 0 { third - first } else { third };
    let second = match kind >> 1 {
        1 => second - first,
        2 => second - ((first + third) >> 1),
        _ => second,
    };
    [first, second, third_out]
}

/// Levels of activity around a sample, and of the previous channel's residual beside it.
const BUSY: usize = 9;
const BESIDE: usize = 6;

/// The transform whose gradient residuals, over a few rows, would code smallest, each
/// residual's statistics taken with what its neighbourhood and the channel before it say.
fn choose(pixels: &[u8], stride: usize, step: usize) -> u32 {
    let height = pixels.len() / stride;
    let width = stride / step;
    let every = (height / 128).max(1);
    let level = |v: i32, top: usize| ((32 - (v as u32).leading_zeros()) as usize).min(top - 1);
    let mut counts = vec![vec![[0u32; TOKENS]; 3 * BUSY * BESIDE]; TRANSFORMS.len()];
    for y in (1..height).step_by(every) {
        let (above, row) = pixels[(y - 1) * stride..(y + 1) * stride].split_at(stride);
        for x in 1..width.saturating_sub(1) {
            let at = |line: &[u8], x: usize| -> [i32; 3] {
                std::array::from_fn(|c| i32::from(line[x * step + c]))
            };
            let around = [
                at(row, x - 1),
                at(above, x),
                at(above, x - 1),
                at(above, x + 1),
                at(row, x),
            ];
            for (&kind, counts) in TRANSFORMS.iter().zip(&mut counts) {
                let [w, n, nw, ne, v] = around.map(|p| transform(kind, p));
                let mut beside = 0;
                for c in 0..3 {
                    let residual = v[c] - gradient(w[c], n[c], nw[c]);
                    let busy = (w[c] - nw[c]).abs() + (nw[c] - n[c]).abs() + (n[c] - ne[c]).abs();
                    let context = (c * BUSY + level(busy, BUSY)) * BESIDE + beside;
                    counts[context][CONFIG.split(pack_signed(residual)).0 as usize % TOKENS] += 1;
                    beside = level(residual.abs(), BESIDE);
                }
            }
        }
    }
    let bits = |contexts: &[[u32; TOKENS]]| -> f32 {
        let mut bits = 0.0;
        for tokens in contexts {
            let total: u32 = tokens.iter().sum();
            for (token, &n) in tokens.iter().enumerate() {
                if n != 0 {
                    // Tokens past the direct values carry raw bits as well.
                    let raw = if token >= 16 { (token - 16) / 4 + 2 } else { 0 };
                    bits += n as f32 * ((total as f32 / n as f32).log2() + raw as f32);
                }
            }
        }
        bits
    };
    let all: Vec<f32> = counts.iter().map(|c| bits(c)).collect();
    let best = (0..TRANSFORMS.len())
        .min_by(|&a, &b| all[a].total_cmp(&all[b]))
        .expect("a transform");
    TRANSFORMS[best]
}

/// One group's channels after the colour transform.
struct Group {
    width: usize,
    height: usize,
    channels: [Vec<i32>; 4],
}

impl Group {
    fn load(pixels: &[u8], stride: usize, step: usize, rct: u32, g: usize) -> Self {
        let across = (stride / step).div_ceil(GROUP_SIDE);
        let (left, top) = ((g % across) * GROUP_SIDE, (g / across) * GROUP_SIDE);
        let width = (stride / step - left).min(GROUP_SIDE);
        let height = (pixels.len() / stride - top).min(GROUP_SIDE);
        let mut channels: [Vec<i32>; 4] = Default::default();
        for c in channels.iter_mut().take(step) {
            c.resize(width * height, 0);
        }
        for y in 0..height {
            let row = &pixels[(top + y) * stride + left * step..][..width * step];
            let [a, b, c, d] = &mut channels;
            let (a, b, c) = (
                &mut a[y * width..][..width],
                &mut b[y * width..][..width],
                &mut c[y * width..][..width],
            );
            for (x, px) in row.chunks_exact(step).enumerate() {
                let rgb = [i32::from(px[0]), i32::from(px[1]), i32::from(px[2])];
                [a[x], b[x], c[x]] = transform(rct, rgb);
                if step == 4 {
                    d[y * width + x] = i32::from(px[3]);
                }
            }
        }
        Self {
            width,
            height,
            channels,
        }
    }
}

#[inline(always)]
fn gradient(w: i32, n: i32, nw: i32) -> i32 {
    (w + n - nw).clamp(w.min(n), w.max(n))
}

/// What a previous channel says at `(x, y)`: properties 16 to 19 for the nearest.
#[inline(always)]
fn reference(of: &[i32], width: usize, x: usize, y: usize) -> [i32; 4] {
    let at = y * width + x;
    let v = of[at];
    let guess = match (x, y) {
        (0, 0) => 0,
        (_, 0) => of[at - 1],
        (0, _) => of[at - width],
        _ => gradient(of[at - 1], of[at - width], of[at - width - 1]),
    };
    [v.abs(), v, (v - guess).abs(), v - guess]
}

/// Walks one channel in decoding order, handing `visit` each sample's properties and every
/// predictor's guess.
#[inline(always)]
fn walk(
    group: &Group,
    c: usize,
    weighted: bool,
    mut visit: impl FnMut(&[i32; PROPERTIES], i32, [i32; 4]),
) {
    let (width, height) = (group.width, group.height);
    let data = &group.channels[c][..];
    let mut state = Weighted::new(width);
    let mut p = [0i32; PROPERTIES];
    for y in 0..height {
        let row = &data[y * width..][..width];
        let above = &data[y.saturating_sub(1) * width..][..width];
        let higher = &data[y.saturating_sub(2) * width..][..width];
        let mut previous = 0;
        for x in 0..width {
            let w = if x > 0 {
                row[x - 1]
            } else if y > 0 {
                above[0]
            } else {
                0
            };
            let n = if y > 0 { above[x] } else { w };
            let nw = if x > 0 && y > 0 { above[x - 1] } else { w };
            let ne = if x + 1 < width && y > 0 {
                above[x + 1]
            } else {
                n
            };
            let ww = if x > 1 { row[x - 2] } else { w };
            let nn = if y > 1 { higher[x] } else { n };
            let value = row[x];
            let (prediction, error) = if weighted {
                state.predict(x, y, Around { w, n, ne })
            } else {
                (0, 0)
            };
            let flat = w + n - nw;
            p[0] = n.abs();
            p[1] = w.abs();
            p[2] = n;
            p[3] = w;
            p[4] = w - previous;
            p[5] = flat;
            p[6] = w - nw;
            p[7] = nw - n;
            p[8] = n - ne;
            p[9] = n - nn;
            p[10] = w - ww;
            p[WP_ERROR] = error;
            previous = flat;
            for back in 0..2 {
                if c > back {
                    let r = reference(&group.channels[c - 1 - back], width, x, y);
                    p[12 + 4 * back..16 + 4 * back].copy_from_slice(&r);
                }
            }
            visit(&p, value, [gradient(w, n, nw), prediction, w, n]);
            if weighted {
                state.update(x, y, value);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Sample {
    bucket: [u8; PROPERTIES],
    token: [u8; PREDICTORS.len()],
    extra: [u8; PREDICTORS.len()],
}

#[inline(always)]
fn bucket(value: i32) -> u8 {
    THRESHOLDS.partition_point(|&t| t < value) as u8
}

#[derive(Clone, Copy)]
struct Split {
    gain: f32,
    property: usize,
    threshold: usize,
    above: (usize, f32),
    rest: (usize, f32),
}

struct Branch {
    start: usize,
    end: usize,
    predictor: usize,
    split: Option<Split>,
    children: Option<(usize, usize)>,
}

#[derive(Clone, Copy)]
struct Bin {
    tokens: [[u32; TOKENS]; PREDICTORS.len()],
    extra: [u32; PREDICTORS.len()],
    count: u32,
}

const EMPTY: Bin = Bin {
    tokens: [[0; TOKENS]; PREDICTORS.len()],
    extra: [0; PREDICTORS.len()],
    count: 0,
};

impl Bin {
    #[inline(always)]
    fn sample(&mut self, s: &Sample) {
        self.count += 1;
        for p in 0..PREDICTORS.len() {
            self.tokens[p][usize::from(s.token[p]) % TOKENS] += 1;
            self.extra[p] += u32::from(s.extra[p]);
        }
    }

    fn add(&mut self, other: &Bin) {
        self.count += other.count;
        for p in 0..PREDICTORS.len() {
            for (t, f) in self.tokens[p].iter_mut().zip(&other.tokens[p]) {
                *t += f;
            }
            self.extra[p] += other.extra[p];
        }
    }

    fn subtract(&mut self, other: &Bin) {
        self.count -= other.count;
        for p in 0..PREDICTORS.len() {
            for (t, f) in self.tokens[p].iter_mut().zip(&other.tokens[p]) {
                *t -= f;
            }
            self.extra[p] -= other.extra[p];
        }
    }

    /// Bits an ideal code and the raw bits spend under the cheapest predictor. `table` holds
    /// `n log2 n`, and `used` bounds the tokens that occur.
    fn cheapest(&self, table: &[f32], used: usize) -> (usize, f32) {
        let mut best = (0, f32::MAX);
        for p in 0..PREDICTORS.len() {
            let mut sum = 0.0;
            for &c in &self.tokens[p][..used] {
                sum += table[c as usize];
            }
            let bits = table[self.count as usize] - sum + self.extra[p] as f32;
            if bits < best.1 {
                best = (p, bits);
            }
        }
        best
    }
}

/// What every search of one channel's samples shares.
struct Search {
    table: Vec<f32>,
    properties: usize,
    used: usize,
    penalty: f32,
}

impl Search {
    /// The most profitable split of `samples`, which cost `cost` bits together.
    fn best(&self, samples: &[Sample], cost: f32) -> Option<Split> {
        // A split cannot save more than there is to spend.
        if cost <= self.penalty {
            return None;
        }
        let mut best: Option<Split> = None;
        let mut bins = [EMPTY; BUCKETS];
        for property in 0..self.properties {
            bins.fill(EMPTY);
            for s in samples {
                bins[usize::from(s.bucket[property]) % BUCKETS].sample(s);
            }
            let mut total = EMPTY;
            for bin in bins.iter().filter(|b| b.count != 0) {
                total.add(bin);
            }
            let mut rest = EMPTY;
            for (threshold, bin) in bins.iter().enumerate().take(BUCKETS - 1) {
                if bin.count == 0 {
                    continue;
                }
                rest.add(bin);
                if rest.count == total.count {
                    break;
                }
                let mut above = total;
                above.subtract(&rest);
                let a = above.cheapest(&self.table, self.used);
                let r = rest.cheapest(&self.table, self.used);
                let gain = cost - a.1 - r.1;
                if best.is_none_or(|b| gain > b.gain) {
                    best = Some(Split {
                        gain,
                        property,
                        threshold,
                        above: a,
                        rest: r,
                    });
                }
            }
        }
        best.filter(|b| b.gain > self.penalty)
    }
}

/// Grows one channel's tree, the most profitable splits first. Reorders `samples`.
fn learn(
    samples: &mut [Sample],
    properties: usize,
    leaves: usize,
    penalty: f32,
    threads: usize,
) -> Vec<Branch> {
    let table = (0..=samples.len())
        .map(|c| {
            if c == 0 {
                0.0
            } else {
                c as f32 * (c as f32).log2()
            }
        })
        .collect();
    let mut whole = EMPTY;
    let mut used = 1;
    for s in samples.iter() {
        whole.sample(s);
        for &t in &s.token {
            used = used.max(usize::from(t) + 1);
        }
    }
    let search = Search {
        table,
        properties,
        used: used.min(TOKENS),
        penalty,
    };
    let (predictor, cost) = if samples.is_empty() {
        (0, 0.0)
    } else {
        whole.cheapest(&search.table, search.used)
    };
    let mut tree = vec![Branch {
        start: 0,
        end: samples.len(),
        predictor,
        split: search.best(samples, cost),
        children: None,
    }];
    let mut count = 1;
    while count < leaves {
        let mut open: Vec<(usize, Split)> = tree
            .iter()
            .enumerate()
            .filter(|(_, b)| b.children.is_none())
            .filter_map(|(i, b)| Some((i, b.split?)))
            .collect();
        if open.is_empty() {
            break;
        }
        open.sort_by(|a, b| b.1.gain.total_cmp(&a.1.gain));
        open.truncate(BATCH.min(leaves - count));
        let mut born = Vec::with_capacity(open.len() * 2);
        for &(at, split) in &open {
            let (start, end) = (tree[at].start, tree[at].end);
            // Those above the threshold to the front.
            let mut middle = start;
            for i in start..end {
                if usize::from(samples[i].bucket[split.property]) > split.threshold {
                    samples.swap(i, middle);
                    middle += 1;
                }
            }
            tree[at].children = Some((tree.len() + born.len(), tree.len() + born.len() + 1));
            born.push((start, middle, split.above));
            born.push((middle, end, split.rest));
            count += 1;
        }
        let samples = &*samples;
        let (searched, _) = parallel(
            born.len(),
            threads,
            || (),
            |(), i| {
                let (start, end, (_, cost)) = born[i];
                search.best(&samples[start..end], cost)
            },
        );
        for (&(start, end, (predictor, _)), split) in born.iter().zip(searched) {
            tree.push(Branch {
                start,
                end,
                predictor,
                split,
                children: None,
            });
        }
    }
    tree
}

fn node(tree: &[Branch], at: usize, contexts: &mut usize) -> Node {
    let branch = &tree[at];
    match (branch.children, branch.split) {
        (Some((above, rest)), Some(s)) => split(
            s.property as u32 + FIRST_PROPERTY,
            THRESHOLDS[s.threshold],
            node(tree, above, contexts),
            node(tree, rest, contexts),
        ),
        _ => {
            *contexts += 1;
            leaf(*contexts - 1, PREDICTORS[branch.predictor], 0)
        }
    }
}

fn channels(trees: &[Vec<Branch>], low: usize, high: usize, contexts: &mut usize) -> Node {
    if low == high {
        return node(&trees[low], 0, contexts);
    }
    let mid = (low + high) / 2;
    let above = channels(trees, mid + 1, high, contexts);
    let rest = channels(trees, low, mid, contexts);
    split(0, mid as i32, above, rest)
}

/// The tree as the encoder walks it.
#[derive(Clone, Copy)]
enum Step {
    Split {
        property: u8,
        value: i32,
        above: u32,
        rest: u32,
    },
    Leaf {
        context: u8,
        predictor: u8,
    },
}

/// One channel's tree flattened, and whether it needs the weighted predictor.
struct Flat {
    steps: Vec<Step>,
    weighted: bool,
}

/// `numbers` gives each context the number the decoder knows its leaf by.
fn flatten(node: &Node, numbers: &[u8], out: &mut Flat) -> u32 {
    let at = out.steps.len();
    match node {
        Node::Leaf {
            context, predictor, ..
        } => {
            let predictor = PREDICTORS
                .iter()
                .position(|p| p == predictor)
                .expect("a predictor");
            out.weighted |= predictor == WP;
            out.steps.push(Step::Leaf {
                context: numbers[*context],
                predictor: predictor as u8,
            });
        }
        Node::Split {
            property,
            value,
            above,
            rest,
        } => {
            let property = (*property - FIRST_PROPERTY) as u8;
            out.weighted |= usize::from(property) == WP_ERROR;
            out.steps.push(Step::Leaf {
                context: 0,
                predictor: 0,
            });
            let above = flatten(above, numbers, out);
            let rest = flatten(rest, numbers, out);
            out.steps[at] = Step::Split {
                property,
                value: *value,
                above,
                rest,
            };
        }
    }
    at as u32
}

/// The subtree the root's channel splits send channel `c` to.
fn subtree(node: &Node, c: usize) -> &Node {
    match node {
        Node::Split {
            property: 0,
            value,
            above,
            rest,
        } => subtree(if c as i32 > *value { above } else { rest }, c),
        other => other,
    }
}

fn tokenise(group: &Group, trees: &[Flat], step: usize) -> Vec<Token> {
    let mut tokens = Vec::with_capacity(group.width * group.height * step);
    for (c, tree) in trees.iter().enumerate().take(step) {
        walk(group, c, tree.weighted, |p, value, guesses| {
            let mut at = 0;
            loop {
                match tree.steps[at] {
                    Step::Split {
                        property,
                        value,
                        above,
                        rest,
                    } => {
                        at = if p[property as usize] > value {
                            above
                        } else {
                            rest
                        } as usize;
                    }
                    Step::Leaf { context, predictor } => {
                        let residual = value - guesses[usize::from(predictor & 3)];
                        tokens.push(Token::new(usize::from(context), pack_signed(residual)));
                        return;
                    }
                }
            }
        });
    }
    tokens
}

pub(crate) fn encode(
    pixels: &[u8],
    width: usize,
    height: usize,
    layout: Layout,
    threads: usize,
) -> Vec<u8> {
    let step = layout.channels();
    let (across, down) = (width.div_ceil(GROUP_SIDE), height.div_ceil(GROUP_SIDE));
    let groups = across * down;
    let rct = choose(pixels, width * step, step);
    let load = |g: usize| Group::load(pixels, width * step, step, rct, g);

    // Learn from groups spread over the picture, a sample of each.
    let total = width * height * step;
    let learnt = groups.min((SAMPLES * 4 / (GROUP_SIDE * GROUP_SIDE * step)).max(8));
    let chosen: Vec<usize> = (0..learnt).map(|i| i * groups / learnt).collect();
    let seen = (total * learnt / groups).max(1);
    let stride = (seen / SAMPLES).max(1) | 1;
    let (sampled, _) = parallel(
        learnt,
        threads,
        || (),
        |(), i| {
            let group = load(chosen[i]);
            let mut out: [Vec<Sample>; 4] = Default::default();
            for (c, out) in out.iter_mut().enumerate().take(step) {
                let mut next = stride / 2;
                walk(&group, c, true, |p, value, guesses| {
                    if next > 0 {
                        next -= 1;
                        return;
                    }
                    next = stride - 1;
                    let mut sample = Sample {
                        bucket: [0; PROPERTIES],
                        token: [0; PREDICTORS.len()],
                        extra: [0; PREDICTORS.len()],
                    };
                    for (b, &v) in sample.bucket.iter_mut().zip(p) {
                        *b = bucket(v);
                    }
                    for i in 0..PREDICTORS.len() {
                        let (token, n, _) = CONFIG.split(pack_signed(value - guesses[i]));
                        sample.token[i] = token as u8;
                        sample.extra[i] = n as u8;
                    }
                    out.push(sample);
                });
            }
            out
        },
    );
    let mut samples: [Vec<Sample>; 4] = Default::default();
    for group in sampled {
        for (all, some) in samples.iter_mut().zip(group) {
            all.extend(some);
        }
    }
    let taken: usize = samples.iter().map(Vec::len).sum();
    let penalty = (PENALTY * taken as f32 / total as f32).max(12.0);
    let learned: Vec<Vec<Branch>> = samples
        .iter_mut()
        .enumerate()
        .take(step)
        .map(|(c, samples)| {
            // Only the second and third channels have earlier ones to look at.
            let properties = 12 + 4 * c.min(2);
            learn(samples, properties, LEAVES[c], penalty, threads)
        })
        .collect();

    let mut contexts = 0;
    let root = channels(&learned, 0, step - 1, &mut contexts);
    let (tokens_of_tree, order) = serialise(&root);
    let mut numbers = vec![0u8; contexts];
    for (number, &context) in order.iter().enumerate() {
        numbers[context] = number as u8;
    }
    let trees: Vec<Flat> = (0..step)
        .map(|c| {
            let mut flat = Flat {
                steps: Vec::new(),
                weighted: false,
            };
            flatten(subtree(&root, c), &numbers, &mut flat);
            flat
        })
        .collect();

    let (coded, counts) = parallel(
        groups,
        threads,
        || Histograms::new(contexts),
        |histograms, g| {
            let tokens = tokenise(&load(g), &trees, step);
            histograms.count(&tokens);
            tokens
        },
    );
    let mut histograms = Histograms::new(contexts);
    for c in &counts {
        histograms.add(c);
    }
    let ans = Ans::new(&histograms);

    let mut global = BitWriter::default();
    global.put(1, 1); // default LF quantisation
    global.put(1, 1); // a tree for all groups follows
    tree::write(&mut global, &tokens_of_tree);
    ans.write_header(&mut global);
    global.put(1, 1); // use the global tree
    global.put(1, 1); // default weighted predictor
    global.put(2, 1); // one transform
    global.put(2, 0); // RCT
    global.put(5, 0); // from channel 0
    // The transform's number, in the format's four ranges.
    match rct {
        6 => global.put(2, 0),
        0..=3 => {
            global.put(2, 1);
            global.put(2, u64::from(rct));
        }
        4..=17 => {
            global.put(2, 2);
            global.put(4, u64::from(rct - 2));
        }
        _ => {
            global.put(2, 3);
            global.put(6, u64::from(rct - 10));
        }
    }

    if groups == 1 {
        // A picture of one group is coded whole in the global section.
        ans.write_stream(&coded[0], &mut global);
        return assemble(width, height, layout, 1, &[global.finish()]);
    }
    let lf_groups = width.div_ceil(LF_GROUP_SIDE) * height.div_ceil(LF_GROUP_SIDE);
    let mut sections = Vec::with_capacity(2 + lf_groups + groups);
    sections.push(global.finish());
    // Modular pictures have nothing in the LF groups or the HF global section.
    sections.resize(2 + lf_groups, Vec::new());
    let (streams, _) = parallel(
        groups,
        threads,
        || (),
        |(), g| {
            let mut w = BitWriter::with_capacity(coded[g].len() / 2);
            w.put(1, 1); // use the global tree
            w.put(1, 1); // default weighted predictor
            w.put(2, 0); // no transforms of its own
            ans.write_stream(&coded[g], &mut w);
            w.finish()
        },
    );
    sections.extend(streams);
    assemble(width, height, layout, 1, &sections)
}

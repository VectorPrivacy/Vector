//! Lossless coding: the reversible YCoCg transform, the clamped gradient predictor, and a fixed
//! decision tree that picks a prefix code by channel and local activity (annex H).

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::Layout;
use crate::bits::BitWriter;
use crate::entropy::{
    LENGTH_CONFIG, LZ77_MIN_LENGTH, LZ77_SYMBOL, PrefixCode, UintConfig, write_codes,
};
use crate::frame::{GROUP_SIDE, LF_GROUP_SIDE, assemble};

const CONFIG: UintConfig = UintConfig {
    split_exponent: 4,
    msb: 2,
    lsb: 0,
};
/// Literal tokens stay far below [`LZ77_SYMBOL`]; run lengths reach a little past it.
const ALPHABET: usize = 256;

/// Pictures of this many pixels or more are sampled for their statistics: two rows in eight.
const SAMPLE_FROM: usize = 1 << 20;
const SAMPLE_ROWS: usize = 2;
const SAMPLE_STRIDE: usize = 4;
/// Every token a literal or a run within one group can produce.
const LITERAL_TOKENS: usize = 40;
const RUN_TOKENS: usize = 30;

/// Properties 10 (`W - NW`) and 11 (`NW - N`) together say how busy the neighbourhood is.
const ACROSS: u32 = 10;
const DOWN: u32 = 11;

/// Where one channel's two properties are split, ascending.
struct Splits {
    across: &'static [i16],
    down: &'static [i16],
}

impl Splits {
    const fn classes(&self) -> usize {
        (self.across.len() + 1) * (self.down.len() + 1)
    }
}

const FIVE: &[i16] = &[-5, -1, 0, 4];
const THREE: &[i16] = &[-3, 2];
/// Luma carries most of the file, so it gets the finest split.
const SPLITS: [Splits; 4] = [
    Splits {
        across: FIVE,
        down: FIVE,
    },
    Splits {
        across: FIVE,
        down: THREE,
    },
    Splits {
        across: FIVE,
        down: THREE,
    },
    Splits {
        across: THREE,
        down: THREE,
    },
];

/// The first context of channel `c`.
const fn base(c: usize) -> usize {
    let (mut i, mut sum) = (0, 0);
    while i < c {
        sum += SPLITS[i].classes();
        i += 1;
    }
    sum
}

const _: () = assert!(base(4) <= 1 << (16 - CONTEXT_SHIFT));

enum Node {
    Leaf(usize),
    /// Goes to `above` when the property exceeds `value`.
    Split {
        property: u32,
        value: i32,
        above: Box<Node>,
        rest: Box<Node>,
    },
}

fn split(property: u32, value: i32, above: Node, rest: Node) -> Node {
    Node::Split {
        property,
        value,
        above: Box::new(above),
        rest: Box::new(rest),
    }
}

/// A balanced tree over the classes `low..=high` of one property; class `n` is above `n` thresholds.
fn ladder(
    property: u32,
    at: &[i16],
    low: usize,
    high: usize,
    leaf: &dyn Fn(usize) -> Node,
) -> Node {
    if low == high {
        return leaf(low);
    }
    let mid = (low + high) / 2;
    split(
        property,
        at[mid] as i32,
        ladder(property, at, mid + 1, high, leaf),
        ladder(property, at, low, mid, leaf),
    )
}

fn classes(c: usize) -> Node {
    let s = &SPLITS[c];
    ladder(ACROSS, s.across, 0, s.across.len(), &|a| {
        ladder(DOWN, s.down, 0, s.down.len(), &|d| {
            Node::Leaf(base(c) + a * (s.down.len() + 1) + d)
        })
    })
}

fn channels(low: usize, high: usize) -> Node {
    if low == high {
        return classes(low);
    }
    let mid = (low + high) / 2;
    split(0, mid as i32, channels(mid + 1, high), channels(low, mid))
}

fn pack_signed(v: i32) -> u32 {
    ((v << 1) ^ (v >> 31)) as u32
}

/// The tree in the order the decoder reads it (breadth first), and each leaf's context in the
/// order the decoder numbers the leaves.
fn serialise_tree(channel_count: usize) -> (Vec<u32>, Vec<usize>) {
    let root = channels(0, channel_count - 1);
    let mut queue = std::collections::VecDeque::from([&root]);
    let (mut tokens, mut leaves) = (Vec::new(), Vec::new());
    while let Some(node) = queue.pop_front() {
        match node {
            Node::Leaf(context) => {
                const GRADIENT: u32 = 5;
                tokens.extend([0, GRADIENT, 0, 0, 0]);
                leaves.push(*context);
            }
            Node::Split {
                property,
                value,
                above,
                rest,
            } => {
                tokens.extend([property + 1, pack_signed(*value)]);
                queue.push_back(above);
                queue.push_back(rest);
            }
        }
    }
    (tokens, leaves)
}

/// One group's rectangle of the picture.
#[derive(Clone, Copy)]
struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

/// A residual's packed value and its context, in one word.
const CONTEXT_SHIFT: u32 = 10;
const VALUE_MASK: u16 = (1 << CONTEXT_SHIFT) - 1;

/// Splits a row of interleaved pixels into Y, Co, Cg and alpha.
#[inline(always)]
fn planes(pixels: &[u8], step: usize, rows: &mut [[i16; GROUP_SIDE + 1]; 4]) {
    let [y, co, cg, a] = rows;
    let n = pixels.len() / step;
    let (y, co, cg) = (&mut y[1..=n], &mut co[1..=n], &mut cg[1..=n]);
    macro_rules! transform {
        ($step:literal) => {
            for (((px, y), co), cg) in pixels.chunks_exact($step).zip(y).zip(co).zip(cg) {
                let (r, g, b) = (px[0] as i16, px[1] as i16, px[2] as i16);
                *co = r - b;
                let t = b + (*co >> 1);
                *cg = g - t;
                *y = t + (*cg >> 1);
            }
        };
    }
    if step == 4 {
        transform!(4);
        for (px, a) in pixels.chunks_exact(4).zip(&mut a[1..=n]) {
            *a = px[3] as i16;
        }
    } else {
        transform!(3);
    }
}

/// One sample's packed residual under its context. `A` and `D` are the thresholds per property.
#[inline(always)]
fn residual<const A: usize, const D: usize>(
    value: i16,
    w: i16,
    n: i16,
    nw: i16,
    at: &([i16; A], [i16; D]),
    base: u16,
) -> u16 {
    let gradient = (w + n - nw).clamp(w.min(n), w.max(n));
    let r = value - gradient;
    let packed = ((r << 1) ^ (r >> 15)) as u16;
    let (mut across, mut down) = (0u16, 0u16);
    for t in at.0 {
        across += u16::from(w - nw > t);
    }
    for t in at.1 {
        down += u16::from(nw - n > t);
    }
    packed | ((base + across * (D as u16 + 1) + down) << CONTEXT_SHIFT)
}

/// Residuals of one channel's row. `row` and `above` carry one sample of margin on the left,
/// filled here with what the format says stands there.
#[inline(always)]
fn predict<const A: usize, const D: usize>(
    row: &mut [i16],
    above: Option<&mut [i16]>,
    out: &mut [u16],
    splits: &Splits,
    base: u16,
) {
    let at: ([i16; A], [i16; D]) = (
        splits.across.try_into().expect("across"),
        splits.down.try_into().expect("down"),
    );
    let n = out.len();
    match above {
        Some(above) => {
            row[0] = above[1];
            above[0] = above[1];
            let (cur, left) = (&row[1..=n], &row[..n]);
            let (up, corner) = (&above[1..=n], &above[..n]);
            for i in 0..n {
                out[i] = residual(cur[i], left[i], up[i], corner[i], &at, base);
            }
        }
        None => {
            row[0] = 0;
            let (cur, left) = (&row[1..=n], &row[..n]);
            for i in 0..n {
                out[i] = residual(cur[i], left[i], left[i], left[i], &at, base);
            }
        }
    }
}

/// Residuals of rows `from..to` of a group in decoding order: channel by channel, row by row.
fn residuals(
    pixels: &[u8],
    stride: usize,
    step: usize,
    rect: Rect,
    rows: (usize, usize),
    out: &mut Vec<u16>,
) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        /// The same code, compiled for wider registers.
        #[target_feature(enable = "avx2")]
        fn wide(
            pixels: &[u8],
            stride: usize,
            step: usize,
            rect: Rect,
            rows: (usize, usize),
            out: &mut Vec<u16>,
        ) {
            residuals_with(pixels, stride, step, rect, rows, out)
        }
        // SAFETY: AVX2 was just detected.
        #[allow(unsafe_code)]
        return unsafe { wide(pixels, stride, step, rect, rows, out) };
    }
    residuals_with(pixels, stride, step, rect, rows, out)
}

#[inline(always)]
fn residuals_with(
    pixels: &[u8],
    stride: usize,
    step: usize,
    rect: Rect,
    rows: (usize, usize),
    out: &mut Vec<u16>,
) {
    let (from, to) = rows;
    let height = to - from;
    // Every word is overwritten below, so only growth is filled.
    out.resize(rect.w * height * step, 0);
    let mut current = [[0i16; GROUP_SIDE + 1]; 4];
    let mut previous = [[0i16; GROUP_SIDE + 1]; 4];
    let load = |y: usize, into: &mut [[i16; GROUP_SIDE + 1]; 4]| {
        let start = (rect.y + y) * stride + rect.x * step;
        planes(&pixels[start..start + rect.w * step], step, into);
    };
    if from > 0 {
        load(from - 1, &mut previous);
    }
    for y in from..to {
        load(y, &mut current);
        for c in 0..step {
            let at = (c * height + y - from) * rect.w;
            let above = (y > 0).then(|| &mut previous[c][..]);
            let (row, out) = (&mut current[c][..], &mut out[at..at + rect.w]);
            let (splits, base) = (&SPLITS[c], base(c) as u16);
            match (splits.across.len(), splits.down.len()) {
                (4, 4) => predict::<4, 4>(row, above, out, splits, base),
                (4, 2) => predict::<4, 2>(row, above, out, splits, base),
                (2, 2) => predict::<2, 2>(row, above, out, splits, base),
                _ => unreachable!("an unlisted split"),
            }
        }
        std::mem::swap(&mut current, &mut previous);
    }
}

trait Sink {
    fn literal(&mut self, word: u16);
    fn four(&mut self, words: &[u16; 4]);
    /// `length` more of the value just written.
    fn run(&mut self, context: usize, length: u32);
}

/// Shorter repeats cost less as literals.
const MIN_RUN: usize = 4;

#[inline(always)]
fn repeats(residuals: &[u16], from: usize, value: u16) -> usize {
    const EACH: u64 = 0x0001_0001_0001_0001;
    let want = u64::from(value) * EACH;
    let mask = u64::from(VALUE_MASK) * EACH;
    let mut i = from;
    for chunk in residuals[from..].chunks_exact(4) {
        let four = chunk
            .iter()
            .rev()
            .fold(0u64, |a, &w| a << 16 | u64::from(w));
        let differ = (four & mask) ^ want;
        if differ != 0 {
            return i - from + differ.trailing_zeros() as usize / 16;
        }
        i += 4;
    }
    while i < residuals.len() && residuals[i] & VALUE_MASK == value {
        i += 1;
    }
    i - from
}

/// Walks a group's residuals as literals and runs.
fn tokens<S: Sink>(residuals: &[u16], sink: &mut S) {
    let n = residuals.len();
    let mut i = 0;
    while i < n {
        // A run starting at any of the next four samples repeats across this pair.
        if i + MIN_RUN < n && (residuals[i + 3] ^ residuals[i + 4]) & VALUE_MASK != 0 {
            sink.four(residuals[i..i + 4].try_into().expect("four"));
            i += 4;
            continue;
        }
        let word = residuals[i];
        sink.literal(word);
        i += 1;
        let run = repeats(residuals, i, word & VALUE_MASK);
        if run >= MIN_RUN {
            sink.run(usize::from(residuals[i] >> CONTEXT_SHIFT), run as u32);
            i += run;
        }
    }
}

/// How often each context saw each value and each run length token.
struct Count {
    values: Vec<u32>,
    runs: Vec<[u32; 32]>,
}

impl Count {
    fn new(contexts: usize) -> Self {
        Self {
            values: vec![0; contexts << CONTEXT_SHIFT],
            runs: vec![[0; 32]; contexts],
        }
    }

    /// Adds to each context's symbol counts.
    fn add_to(&self, totals: &mut [[u64; ALPHABET]]) {
        for (context, total) in totals.iter_mut().enumerate() {
            let values = &self.values[context << CONTEXT_SHIFT..][..1 << CONTEXT_SHIFT];
            for (value, &count) in values.iter().enumerate() {
                if count != 0 {
                    total[CONFIG.split(value as u32).0 as usize] += u64::from(count);
                }
            }
            for (token, &count) in self.runs[context].iter().enumerate() {
                if count != 0 {
                    total[LZ77_SYMBOL as usize + token] += u64::from(count);
                }
            }
        }
    }
}

impl Sink for Count {
    #[inline(always)]
    fn literal(&mut self, word: u16) {
        self.values[usize::from(word)] += 1;
    }
    #[inline(always)]
    fn four(&mut self, words: &[u16; 4]) {
        for &word in words {
            self.values[usize::from(word)] += 1;
        }
    }
    #[inline(always)]
    fn run(&mut self, context: usize, length: u32) {
        self.runs[context][LENGTH_CONFIG.split(length - LZ77_MIN_LENGTH).0 as usize] += 1;
    }
}

/// Every word's whole code, its length in the low byte and its bits above.
fn word_codes(codes: &[PrefixCode]) -> Vec<u32> {
    let mut table = vec![0u32; codes.len() << CONTEXT_SHIFT];
    for (entries, code) in table.chunks_exact_mut(1 << CONTEXT_SHIFT).zip(codes) {
        for (value, entry) in entries.iter_mut().enumerate() {
            let (token, n, extra) = CONFIG.split(value as u32);
            let length = code
                .lengths
                .get(token as usize)
                .copied()
                .map_or(0, u32::from);
            let bits = code.codes.get(token as usize).copied().map_or(0, u32::from);
            *entry = (length + n) | (bits | extra << length) << 8;
        }
    }
    table
}

struct Write<'a> {
    w: BitWriter,
    words: &'a [u32],
    codes: &'a [PrefixCode],
}

impl Sink for Write<'_> {
    #[inline(always)]
    fn literal(&mut self, word: u16) {
        let entry = self.words[usize::from(word)];
        self.w.put(entry & 0xFF, u64::from(entry >> 8));
    }
    #[inline(always)]
    fn four(&mut self, words: &[u16; 4]) {
        // At most 24 bits each, so two go at once.
        for pair in words.chunks_exact(2) {
            let (a, b) = (
                self.words[usize::from(pair[0])],
                self.words[usize::from(pair[1])],
            );
            let first = a & 0xFF;
            self.w.put(
                first + (b & 0xFF),
                u64::from(a >> 8) | u64::from(b >> 8) << first,
            );
        }
    }
    #[inline(always)]
    fn run(&mut self, context: usize, length: u32) {
        let (token, n, extra) = LENGTH_CONFIG.split(length - LZ77_MIN_LENGTH);
        // The distance, always one back, has a code of one symbol and so takes no bits.
        self.codes[context].put(&mut self.w, LZ77_SYMBOL + token);
        self.w.put(n, u64::from(extra));
    }
}

/// Runs `job` for every index on up to `threads` threads, each with state of its own. Returns
/// the results in index order and every thread's state.
fn parallel<T: Send, S: Send>(
    count: usize,
    threads: usize,
    state: impl Fn() -> S + Sync,
    job: impl Fn(&mut S, usize) -> T + Sync,
) -> (Vec<T>, Vec<S>) {
    let threads = threads.min(count);
    let next = AtomicUsize::new(0);
    let worker = || {
        let (mut own, mut done) = (state(), Vec::new());
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= count {
                return (done, own);
            }
            done.push((i, job(&mut own, i)));
        }
    };
    let (mut all, states): (Vec<(usize, T)>, Vec<S>) = std::thread::scope(|s| {
        let others: Vec<_> = (1..threads).map(|_| s.spawn(worker)).collect();
        let (mut all, own) = worker();
        let mut states = vec![own];
        for other in others {
            match other.join() {
                Ok((done, own)) => {
                    all.extend(done);
                    states.push(own);
                }
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        (all, states)
    });
    all.sort_unstable_by_key(|(i, _)| *i);
    (all.into_iter().map(|(_, t)| t).collect(), states)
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
    let rect = |g: usize| {
        let (x, y) = ((g % across) * GROUP_SIDE, (g / across) * GROUP_SIDE);
        Rect {
            x,
            y,
            w: (width - x).min(GROUP_SIDE),
            h: (height - y).min(GROUP_SIDE),
        }
    };
    let (tree, leaves) = serialise_tree(step);
    let contexts = base(step);

    // First pass: count tokens. A large picture's are counted over a sample of its rows.
    let sampled = width * height >= SAMPLE_FROM;
    let (_, counts) = parallel(
        groups,
        threads,
        || (Count::new(contexts), Vec::new()),
        |(count, buffer), g| {
            let r = rect(g);
            let mut from = 0;
            while from < r.h {
                let to = if sampled {
                    (from + SAMPLE_ROWS).min(r.h)
                } else {
                    r.h
                };
                residuals(pixels, width * step, step, r, (from, to), buffer);
                tokens(buffer, count);
                from = if sampled {
                    from + SAMPLE_ROWS * SAMPLE_STRIDE
                } else {
                    r.h
                };
            }
        },
    );
    let mut totals = vec![[0u64; ALPHABET]; contexts];
    for (count, _) in &counts {
        count.add_to(&mut totals);
    }
    if sampled {
        // What the sample missed still needs a code.
        for total in &mut totals {
            let literals = &mut total[..LITERAL_TOKENS];
            literals.iter_mut().for_each(|c| *c = *c * 8 + 1);
            let runs = &mut total[LZ77_SYMBOL as usize..][..RUN_TOKENS];
            runs.iter_mut().for_each(|c| *c = *c * 8 + 1);
        }
    }
    let codes: Vec<PrefixCode> = totals.iter().map(|c| PrefixCode::from_counts(c)).collect();
    let words = word_codes(&codes);

    let mut global = BitWriter::default();
    global.put(1, 1); // default LF quantisation
    global.put(1, 1); // a tree for all groups follows
    write_tree(&mut global, &tree);
    // Contexts in leaf order, then the one that codes run distances.
    let mut context_map: Vec<u8> = leaves.iter().map(|&l| l as u8).collect();
    context_map.push(contexts as u8);
    let mut all = codes.clone();
    all.push(distance_code());
    write_codes(&mut global, true, &context_map, CONFIG, &all);
    global.put(1, 1); // use the global tree
    global.put(1, 1); // default weighted predictor
    global.put(2, 1); // one transform
    global.put(2, 0); // RCT
    global.put(5, 0); // from channel 0
    global.put(2, 0); // YCoCg

    // Second pass: write each group's tokens.
    let write = |g: usize, mut w: BitWriter, buffer: &mut Vec<u16>| {
        let r = rect(g);
        residuals(pixels, width * step, step, r, (0, r.h), buffer);
        let mut sink = Write {
            codes: &codes,
            words: &words,
            w: std::mem::take(&mut w),
        };
        tokens(buffer, &mut sink);
        sink.w.finish()
    };
    if groups == 1 {
        // A picture of one group is coded whole in the global section.
        let section = write(0, global, &mut Vec::new());
        return assemble(width, height, layout, &[section]);
    }
    let lf_groups = width.div_ceil(LF_GROUP_SIDE) * height.div_ceil(LF_GROUP_SIDE);
    let mut sections = Vec::with_capacity(2 + lf_groups + groups);
    sections.push(global.finish());
    // Modular pictures have nothing in the LF groups or the HF global section.
    sections.resize(2 + lf_groups, Vec::new());
    let (coded, _) = parallel(groups, threads, Vec::new, |buffer, g| {
        let mut w = BitWriter::with_capacity(rect(g).w * rect(g).h * step / 2);
        w.put(1, 1); // use the global tree
        w.put(1, 1); // default weighted predictor
        w.put(2, 0); // no transforms of its own
        write(g, w, buffer)
    });
    sections.extend(coded);
    assemble(width, height, layout, &sections)
}

/// Distance symbol 1 is "the previous sample".
fn distance_code() -> PrefixCode {
    PrefixCode {
        lengths: vec![0, 0],
        codes: vec![0, 0],
    }
}

fn write_tree(w: &mut BitWriter, tokens: &[u32]) {
    let mut counts = [0u64; 64];
    for &t in tokens {
        counts[CONFIG.split(t).0 as usize] += 1;
    }
    let code = PrefixCode::from_counts(&counts);
    write_codes(w, false, &[0; 6], CONFIG, std::slice::from_ref(&code));
    for &t in tokens {
        let (token, n, bits) = CONFIG.split(t);
        code.put(w, token);
        w.put(n, bits as u64);
    }
}

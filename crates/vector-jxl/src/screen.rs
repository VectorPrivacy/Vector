//! Lossless coding for pictures of few colours (screens, diagrams): the colours go once into a
//! palette and each pixel is its place there, with whatever has been seen before copied.

use crate::Layout;
use crate::ans::{Ans, Histograms, Symbol};
use crate::bits::BitWriter;
use crate::frame::{LF_GROUP_SIDE_SHIFT, assemble};
use crate::par::parallel;
use crate::tree::{self, ZERO, ladder, leaf};

/// Past this many colours a picture is coded some other way.
const COLOURS: usize = 32768;
/// Groups of 1024 pixels a side: copies cannot reach outside their own group.
const SHIFT: u32 = 3;
const SIDE: usize = 128 << SHIFT;
/// Pixels to the left and above are each sorted by how common their colour is: the commonest,
/// the next, a few more, and the rest.
const CLASSES: [i16; 3] = [0, 1, 5];
const CONTEXTS: usize = 16;
const DISTANCE: usize = CONTEXTS;
/// Symbols from here on are lengths of copies.
const LENGTHS: u32 = 64;
const SHORTEST: usize = 3;
/// The longest whose length symbol still fits the alphabet.
const LONGEST: usize = SHORTEST + 0xFFFF;
/// Earlier places tried for each copy.
const TRIES: usize = 48;

/// Distances the format has short names for, as (across, down).
#[rustfmt::skip]
const NEAR: [(i8, u8); 120] = [
    (0, 1), (1, 0), (1, 1), (-1, 1), (0, 2), (2, 0), (1, 2), (-1, 2), (2, 1), (-2, 1),
    (2, 2), (-2, 2), (0, 3), (3, 0), (1, 3), (-1, 3), (3, 1), (-3, 1), (2, 3), (-2, 3),
    (3, 2), (-3, 2), (0, 4), (4, 0), (1, 4), (-1, 4), (4, 1), (-4, 1), (3, 3), (-3, 3),
    (2, 4), (-2, 4), (4, 2), (-4, 2), (0, 5), (3, 4), (-3, 4), (4, 3), (-4, 3), (5, 0),
    (1, 5), (-1, 5), (5, 1), (-5, 1), (2, 5), (-2, 5), (5, 2), (-5, 2), (4, 4), (-4, 4),
    (3, 5), (-3, 5), (5, 3), (-5, 3), (0, 6), (6, 0), (1, 6), (-1, 6), (6, 1), (-6, 1),
    (2, 6), (-2, 6), (6, 2), (-6, 2), (4, 5), (-4, 5), (5, 4), (-5, 4), (3, 6), (-3, 6),
    (6, 3), (-6, 3), (0, 7), (7, 0), (1, 7), (-1, 7), (5, 5), (-5, 5), (7, 1), (-7, 1),
    (4, 6), (-4, 6), (6, 4), (-6, 4), (2, 7), (-2, 7), (7, 2), (-7, 2), (3, 7), (-3, 7),
    (7, 3), (-7, 3), (5, 6), (-5, 6), (6, 5), (-6, 5), (8, 0), (4, 7), (-4, 7), (7, 4),
    (-7, 4), (8, 1), (8, 2), (6, 6), (-6, 6), (8, 3), (5, 7), (-5, 7), (7, 5), (-7, 5),
    (8, 4), (6, 7), (-6, 7), (7, 6), (-7, 6), (8, 5), (7, 7), (-7, 7), (8, 6), (8, 7),
];

/// The colours of a picture, commonest first, and where each sits.
struct Palette {
    colours: Vec<u32>,
    /// Open addressing, colour and place; a place of `u16::MAX` marks a free slot.
    slots: Vec<(u32, u16)>,
}

const SLOTS: usize = 4 * COLOURS;
const SLOT_BITS: u32 = SLOTS.trailing_zeros();

fn slot(slots: &[(u32, u16)], colour: u32) -> usize {
    let mut at = (colour.wrapping_mul(0x9E37_79B1) >> (32 - SLOT_BITS)) as usize;
    while slots[at].1 != u16::MAX && slots[at].0 != colour {
        at = (at + 1) % SLOTS;
    }
    at
}

#[inline(always)]
fn colour_of(pixel: &[u8]) -> u32 {
    match *pixel {
        [r, g, b] => u32::from_le_bytes([r, g, b, 0]),
        [r, g, b, a] => u32::from_le_bytes([r, g, b, a]),
        _ => 0,
    }
}

impl Palette {
    /// `None` once a picture shows more than [`COLOURS`].
    fn of(pixels: &[u8], channels: usize) -> Option<Self> {
        let mut slots = vec![(0u32, u16::MAX); SLOTS];
        let mut found: Vec<(u32, u32)> = Vec::new();
        let mut last = (u32::MAX, 0usize);
        for (i, pixel) in pixels.chunks_exact(channels).enumerate() {
            let colour = colour_of(pixel);
            if i > 0 && colour == last.0 {
                found[last.1].1 += 1;
                continue;
            }
            let at = slot(&slots, colour);
            if slots[at].1 == u16::MAX {
                if found.len() == COLOURS {
                    return None;
                }
                slots[at] = (colour, found.len() as u16);
                found.push((colour, 0));
            }
            let index = usize::from(slots[at].1);
            found[index].1 += 1;
            last = (colour, index);
        }
        found.sort_unstable_by_key(|&(colour, count)| (std::cmp::Reverse(count), colour));
        let colours: Vec<u32> = found.into_iter().map(|(c, _)| c).collect();
        for (place, &colour) in colours.iter().enumerate() {
            let at = slot(&slots, colour);
            slots[at].1 = place as u16;
        }
        Some(Self { colours, slots })
    }

    fn place(&self, colour: u32) -> u16 {
        self.slots[slot(&self.slots, colour)].1
    }
}

/// What one group, or the palette, sends: values and copies, in order.
#[derive(Default)]
struct Coded {
    symbols: Vec<Symbol>,
}

impl Coded {
    #[inline(always)]
    fn push(&mut self, histograms: &mut Histograms, context: usize, symbol: (u32, u32, u32)) {
        histograms.0[context][symbol.0 as usize] += 1;
        self.symbols.push(Symbol::new(context, symbol));
    }

    #[inline(always)]
    fn value(&mut self, histograms: &mut Histograms, context: usize, value: u32) {
        // Sent as a residual from nothing, which the format signs: twice the value.
        self.push(histograms, context, crate::entropy::CONFIG.split(2 * value));
    }

    fn copy(&mut self, histograms: &mut Histograms, context: usize, length: usize, code: u32) {
        let (symbol, n, extra) = crate::entropy::CONFIG.split((length - SHORTEST) as u32);
        self.push(histograms, context, (LENGTHS + symbol, n, extra));
        self.push(histograms, DISTANCE, crate::entropy::CONFIG.split(code));
    }
}

/// The distances that have short names in a picture `width` wide, sorted by distance.
fn near_codes(width: usize) -> Vec<(u32, u32)> {
    let mut codes: Vec<(u32, u32)> = NEAR
        .iter()
        .enumerate()
        .map(|(code, &(x, y))| {
            let distance = i64::from(x) + width as i64 * i64::from(y);
            (distance.max(1) as u32, code as u32)
        })
        .collect();
    codes.sort_unstable();
    codes.dedup_by_key(|c| c.0);
    codes
}

#[inline(always)]
fn distance_code(near: &[(u32, u32)], distance: u32) -> u32 {
    if distance <= near[near.len() - 1].0
        && let Ok(i) = near.binary_search_by_key(&distance, |c| c.0)
    {
        return near[i].1;
    }
    distance - 1 + NEAR.len() as u32
}

/// How far `a` and `b` onwards agree.
#[inline(always)]
fn agreement(places: &[u16], a: usize, b: usize) -> usize {
    let (x, y) = (&places[a..], &places[b..]);
    let limit = y.len().min(x.len());
    let mut n = 0;
    while n + 8 <= limit && x[n..n + 8] == y[n..n + 8] {
        n += 8;
    }
    while n < limit && x[n] == y[n] {
        n += 1;
    }
    n
}

/// Earlier places by what began there.
struct Finder {
    heads: Vec<u32>,
    chain: Vec<u32>,
}

const HASH_BITS: u32 = 16;

impl Finder {
    fn hash(places: &[u16], at: usize) -> usize {
        let four: u64 = places[at..at + 4]
            .iter()
            .fold(0, |v, &p| v << 16 | u64::from(p));
        (four.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - HASH_BITS)) as usize
    }

    fn add(&mut self, places: &[u16], at: usize) {
        if at + 4 <= places.len() {
            let h = Self::hash(places, at);
            self.chain[at] = self.heads[h];
            self.heads[h] = at as u32;
        }
    }

    /// The best copy for `at`, as (length, distance), worth more the longer and the nearer.
    fn best(&self, places: &[u16], at: usize, width: usize) -> (usize, usize) {
        let mut best = (0usize, 0usize, 0i32);
        let mut weigh = |distance: usize| {
            if distance == 0 || distance > at {
                return;
            }
            let length = agreement(places, at - distance, at).min(LONGEST);
            // A copy from elsewhere spells its distance out, so one from close by wins a tie.
            let score = length as i32 - i32::from(distance != 1 && distance != width);
            if length >= SHORTEST && score > best.2 {
                best = (length, distance, score);
            }
        };
        weigh(1);
        weigh(width);
        if at + 4 <= places.len() {
            let mut from = self.heads[Self::hash(places, at)];
            for _ in 0..TRIES {
                if from == u32::MAX {
                    break;
                }
                weigh(at - from as usize);
                from = self.chain[from as usize];
            }
        }
        (best.0, best.1)
    }
}

/// Which context a pixel is read in, as the tree sorts it.
#[inline(always)]
fn context(places: &[u16], at: usize, x: usize, width: usize) -> usize {
    let up = at >= width;
    let left = if x > 0 {
        places[at - 1]
    } else if up {
        places[at - width]
    } else {
        0
    };
    let top = if up { places[at - width] } else { left };
    let class = |v: u16| CLASSES.iter().filter(|&&t| v > t as u16).count();
    class(left) * 4 + class(top)
}

/// Codes a group's places; `multiplier` is the width the decoder measures short distances by.
fn tokenise(
    places: &[u16],
    width: usize,
    multiplier: usize,
    coded: &mut Coded,
    counts: &mut Histograms,
) {
    let near = near_codes(multiplier);
    let n = places.len();
    let mut finder = Finder {
        heads: vec![u32::MAX; 1 << HASH_BITS],
        chain: vec![u32::MAX; n],
    };
    let mut at = 0;
    while at < n {
        let (mut length, mut distance) = finder.best(places, at, width);
        finder.add(places, at);
        // A copy starting one pixel later may reach much further.
        while length > 0 && length < 64 && at + 1 < n {
            let next = finder.best(places, at + 1, width);
            if next.0 <= length + 1 {
                break;
            }
            coded.value(
                counts,
                context(places, at, at % width, width),
                u32::from(places[at]),
            );
            at += 1;
            (length, distance) = next;
            finder.add(places, at);
        }
        if length == 0 {
            coded.value(
                counts,
                context(places, at, at % width, width),
                u32::from(places[at]),
            );
            at += 1;
            continue;
        }
        coded.copy(
            counts,
            context(places, at, at % width, width),
            length,
            distance_code(&near, distance as u32),
        );
        for i in at + 1..at + length {
            // The insides of long runs add nothing a later copy could not find at their ends.
            if length < 256 || i < at + 16 || i + 16 >= at + length {
                finder.add(places, i);
            }
        }
        at += length;
    }
}

/// The picture as a palette and copies, or `None` if that would not suit it: too many colours, or
/// a photograph in greys, whose smooth steps a predicting coder follows and a palette cannot.
pub(crate) fn encode(
    pixels: &[u8],
    width: usize,
    height: usize,
    layout: Layout,
    photograph: bool,
    threads: usize,
) -> Option<Vec<u8>> {
    let channels = layout.channels();
    let palette = Palette::of(pixels, channels)?;
    let grey = |c: &u32| {
        let [r, g, b, _] = c.to_le_bytes();
        r == g && g == b
    };
    if photograph && palette.colours.iter().all(grey) {
        return None;
    }
    let count = palette.colours.len();
    let (across, down) = (width.div_ceil(SIDE), height.div_ceil(SIDE));
    let groups = across * down;

    // The palette is a picture of its own: a row of each channel's values.
    let mut table = Coded::default();
    let mut totals = Histograms::new(CONTEXTS + 1);
    let rows: Vec<u16> = (0..channels)
        .flat_map(|c| {
            palette
                .colours
                .iter()
                .map(move |v| u16::from(v.to_le_bytes()[c]))
        })
        .collect();
    for (at, &v) in rows.iter().enumerate() {
        table.value(
            &mut totals,
            context(&rows, at, at % count, count),
            u32::from(v),
        );
    }

    let (coded, counts) = parallel(
        groups,
        threads,
        || Histograms::new(CONTEXTS + 1),
        |counts, g| {
            let (x0, y0) = ((g % across) * SIDE, (g / across) * SIDE);
            let (w, h) = ((width - x0).min(SIDE), (height - y0).min(SIDE));
            let mut places = Vec::with_capacity(w * h);
            let mut last = (0u32, u16::MAX);
            for row in pixels.chunks_exact(width * channels).skip(y0).take(h) {
                for pixel in row[x0 * channels..][..w * channels].chunks_exact(channels) {
                    let colour = colour_of(pixel);
                    if last.1 == u16::MAX || colour != last.0 {
                        last = (colour, palette.place(colour));
                    }
                    places.push(last.1);
                }
            }
            let mut coded = Coded::default();
            // A lone group shares its stream with the palette, whose row may be the wider.
            let multiplier = if groups == 1 { w.max(count) } else { w };
            tokenise(&places, w, multiplier, &mut coded, counts);
            coded
        },
    );
    for c in &counts {
        totals.add(c);
    }
    let ans = Ans::new(&totals);

    // Sorted by the pixel to the left, then the one above.
    let above = |left: usize| ladder(6, &CLASSES, 0, 3, &|top| leaf(left * 4 + top, ZERO, 0));
    let (tree_tokens, order) = tree::serialise(&ladder(7, &CLASSES, 0, 3, &above));

    let mut global = BitWriter::default();
    global.put(1, 1); // default LF quantisation
    global.put(1, 1); // a tree for all groups follows
    tree::write(&mut global, &tree_tokens);
    ans.write_header_copying(&mut global, &order, LENGTHS, SHORTEST as u32);
    global.put(1, 1); // use the global tree
    global.put(1, 1); // default weighted predictor
    global.put(2, 1); // one transform
    global.put(2, 1); // a palette
    global.put(5, 0); // from channel 0
    global.put(2, if channels == 3 { 1 } else { 2 }); // over this many channels
    match count {
        0..256 => {
            global.put(2, 0);
            global.put(8, count as u64);
        }
        256..1280 => {
            global.put(2, 1);
            global.put(10, count as u64 - 256);
        }
        1280..5376 => {
            global.put(2, 2);
            global.put(12, count as u64 - 1280);
        }
        _ => {
            global.put(2, 3);
            global.put(16, count as u64 - 5376);
        }
    }
    global.put(2, 0); // no delta entries
    global.put(4, 0); // nor their predictor

    if groups == 1 {
        table.symbols.extend_from_slice(&coded[0].symbols);
        ans.write_symbols(&table.symbols, &mut global);
        return Some(assemble(width, height, layout, SHIFT, &[global.finish()]));
    }
    ans.write_symbols(&table.symbols, &mut global);
    let lf_side = SIDE << LF_GROUP_SIDE_SHIFT;
    let lf_groups = width.div_ceil(lf_side) * height.div_ceil(lf_side);
    let mut sections = Vec::with_capacity(2 + lf_groups + groups);
    sections.push(global.finish());
    sections.resize(2 + lf_groups, Vec::new());
    let (streams, _) = parallel(
        groups,
        threads,
        || (),
        |(), g| {
            let mut w = BitWriter::with_capacity(coded[g].symbols.len());
            w.put(1, 1); // use the global tree
            w.put(1, 1); // default weighted predictor
            w.put(2, 0); // no transforms of its own
            ans.write_symbols(&coded[g].symbols, &mut w);
            w.finish()
        },
    );
    sections.extend(streams);
    Some(assemble(width, height, layout, SHIFT, &sections))
}

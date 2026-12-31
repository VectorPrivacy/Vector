//! One 256x256 group: convert, sharpen against the decoder's blur, choose each region's block
//! shapes, transform and quantise. Tokens and DC are made from what this keeps.

use super::aq::{self, Cells};
use super::color::xyb;
use super::order::Used;
use super::profile::Small;
use super::quant::{B, Quant, X, Y};
use super::quantise::{adjust, quantise, rebuild_luma, relaxed};
use super::select::{cost, pixel_cost};
use super::shape::{KINDS, MOST, SHAPES, Shape};
use super::small::{self, SMALL_SHAPES};
use super::transform;
use crate::frame::GROUP_SIDE;
use crate::simd::F8;

/// Pixels read beyond each edge, for the sharpening filter.
pub(super) const BORDER: usize = 2;
pub(super) const STRIDE: usize = GROUP_SIDE + 16;
pub(super) const BLOCKS: usize = GROUP_SIDE / 8;
/// Blocks along the side of the tiles that chroma prediction is chosen for.
pub(super) const TILE: usize = 8;
pub(super) const COLOUR_FACTOR: f32 = 84.0;
/// Marks a block that an earlier one's shape covers.
pub(crate) const SKIP: u8 = 255;
/// The coefficients of one 8x8 block's three channels.
pub(super) const SMALL: usize = 3 * 64;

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
    pub bw: usize,
    pub bh: usize,
    /// Quantised DC of each channel, one per block, row by row.
    pub dc: [Vec<i32>; 3],
    /// The shape starting at each block, as an index into [`SHAPES`], or [`SKIP`].
    pub shapes: Vec<u8>,
    /// The AC scale of the block each shape starts at.
    pub scales: Vec<u8>,
    /// How much of the luma X and B are predicted by in each 64x64 tile, in 84ths.
    pub x_from_y: Vec<u8>,
    pub b_from_y: Vec<u8>,
    /// How many AC coefficients are not zero in each shape, for Y, X and B in turn.
    pub counts: Vec<u16>,
    /// Those coefficients, each a position and a value, in the same order.
    pub values: Vec<u32>,
    /// How many of each channel's 8x8 blocks have a coefficient at each position, and how many
    /// such blocks there are.
    pub used: Used,
}

/// Working memory one thread reuses from group to group.
pub(crate) struct Scratch {
    /// X, Y and B with their borders.
    pub(super) raw: [Vec<f32>; 3],
    /// The same, sharpened, a whole number of blocks each way.
    pub(super) sharp: [Vec<f32>; 3],
    cells: Cells,
    field: Vec<f32>,
    /// One row of tiles' coefficients: every 8x8 block's, then those of the larger shapes chosen.
    pub(super) coefficients: Vec<f32>,
    /// Where the shape starting at each block of the row of tiles has its coefficients.
    offsets: Vec<usize>,
    /// Coefficients of the shapes being compared.
    trial: Vec<f32>,
    emitted: Emitted,
}

/// What quantising one shape works in.
struct Emitted {
    quantised: [i32; MOST],
    /// Luma as the decoder will have it, and a chroma channel less its share of that.
    luma: [f32; MOST],
    rest: [f32; MOST],
}

/// A 16x16 cheaper than this share of its four 8x8 blocks is taken as it is.
const CLEAR: f32 = 0.9;

/// Room in `trial` for two tall, two wide, one 16x16 and one 32x32 shape.
const TALL_AT: usize = 0;
const WIDE_AT: usize = TALL_AT + 2 * 2 * SMALL;
const SQUARE16_AT: usize = WIDE_AT + 2 * 2 * SMALL;
const SQUARE32_AT: usize = SQUARE16_AT + 4 * SMALL;
const TRIAL: usize = SQUARE32_AT + 16 * SMALL;

impl Scratch {
    pub fn new() -> Self {
        let plane = || vec![0.0; STRIDE * (GROUP_SIDE + 2 * BORDER)];
        Self {
            raw: std::array::from_fn(|_| plane()),
            sharp: std::array::from_fn(|_| plane()),
            cells: Cells::new(),
            field: vec![0.0; BLOCKS * BLOCKS],
            coefficients: vec![0.0; 3 * TILE * BLOCKS * SMALL],
            offsets: vec![0; TILE * BLOCKS],
            trial: vec![0.0; TRIAL],
            emitted: Emitted {
                quantised: [0; MOST],
                luma: [0.0; MOST],
                rest: [0.0; MOST],
            },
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
        for (i, p) in line[first * 3..][..count * 3]
            .as_chunks::<3>()
            .0
            .iter()
            .enumerate()
        {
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
        -0.094_958_16,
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

/// Transforms the three channels of the shape whose top left block is `(bx, by)`.
#[inline(always)]
fn transform(sharp: &[Vec<f32>; 3], shape: Shape, bx: usize, by: usize, out: &mut [f32]) {
    let at = by * 8 * STRIDE + bx * 8;
    let (rows, columns) = shape.layout();
    for (plane, out) in sharp.iter().zip(out.chunks_exact_mut(rows * columns)) {
        let pixels = &plane[at..];
        match shape {
            Shape::Two | Shape::FourByEight | Shape::EightByFour => {
                let rows = std::array::from_fn(|row| F8::load(&pixels[row * STRIDE..]));
                small::forward(shape, &rows, out);
            }
            Shape::Square8 => transform::forward8(pixels, STRIDE, out),
            Shape::Square16 => transform::forward16(pixels, STRIDE, out),
            Shape::Square32 => transform::forward32(pixels, STRIDE, out),
            Shape::Tall => transform::forward8x16(pixels, STRIDE, out),
            Shape::Wide => transform::forward16x8(pixels, STRIDE, out),
        }
    }
}

/// Tries the transforms that stay inside the block at `(x, y)` of the row of tiles, keeps the best,
/// and returns what it costs as a share of the whole-block DCT's cost.
#[inline(always)]
fn refine(
    quant: &Quant,
    scratch: &mut Scratch,
    group: &mut Group,
    place: Place,
    (x, y): (usize, usize),
    weighed: &Small,
) -> f32 {
    let at = (place.top + y) * place.bw + x;
    let qf = f32::from(group.scales[at]);
    let keep = (y * BLOCKS + x) * SMALL;
    let whole = &scratch.coefficients[keep..keep + SMALL];
    let first = pixel_cost(whole, quant, (0, weighed), qf, place.ratios);
    let mut best = (first, 0);
    // A block with next to nothing in it has nothing to gain.
    let worth = first > weighed.least;
    for of in 1..if worth { SMALL_SHAPES.len() } else { 0 } {
        let trial = &mut scratch.trial[..SMALL];
        transform(&scratch.sharp, SMALL_SHAPES[of], x, place.top + y, trial);
        let cost = pixel_cost(trial, quant, (of, weighed), qf, place.ratios);
        if cost < best.0 {
            best = (cost, of);
            scratch.coefficients[keep..keep + SMALL].copy_from_slice(&scratch.trial[..SMALL]);
        }
    }
    group.shapes[at] = SHAPES
        .iter()
        .position(|&s| s == SMALL_SHAPES[best.1])
        .unwrap_or(0) as u8;
    best.0 / first
}

/// One scale for all the blocks a shape covers, leaning to the finest any asked for.
#[inline(always)]
fn shared_scale(scales: &[u8], bw: usize, at: usize, shape: Shape) -> i32 {
    let (cx, cy) = shape.blocks();
    let (mut most, mut sum) = (0, 0);
    for row in scales[at..].chunks(bw).take(cy) {
        for &s in &row[..cx] {
            most = most.max(i32::from(s));
            sum += i32::from(s);
        }
    }
    let count = (cx * cy) as i32;
    if count <= 2 {
        most
    } else {
        (most + (sum + count / 2) / count + 1) / 2
    }
}

/// The least-squares share of luma in each chroma channel over a tile's AC coefficients,
/// weighted as they will be quantised and leaning towards the default when there is little to go on.
#[inline(always)]
fn fit_chroma<'a>(blocks: impl Iterator<Item = &'a [f32]>, quant: &Quant) -> (i8, i8) {
    const LEAN: f32 = 1.0;
    let zero = F8([0.0; 8]);
    // Products with luma, and luma squared, under X's weights and under B's.
    let [mut xy, mut xx, mut by, mut bb] = [zero; 4];
    for block in blocks {
        for u in 0..8 {
            let multiply = &quant.table(Shape::Square8).multiply;
            let weigh = |c: usize| F8::load(&multiply[c][u * 8..]);
            let (mx, mb) = (weigh(X), weigh(B));
            let load = |c: usize| F8::load(&block[c * 64 + u * 8..]);
            let mut luma = load(Y);
            let (mut x, mut b) = (load(X), load(B) - load(Y));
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

/// Where in the picture shapes are being compared.
#[derive(Clone, Copy)]
struct Place {
    bw: usize,
    top: usize,
    ratios: (f32, f32),
}

/// What a shape at `(x, y)` in the row of tiles would cost, transforming it into the trial buffer.
#[inline(always)]
fn try_shape(
    quant: &Quant,
    scratch: &mut Scratch,
    scales: &[u8],
    place: Place,
    shape: Shape,
    (x, y): (usize, usize),
    into: usize,
) -> f32 {
    let (rows, columns) = shape.layout();
    let out = &mut scratch.trial[into..into + 3 * rows * columns];
    transform(&scratch.sharp, shape, x, place.top + y, out);
    let qf = shared_scale(scales, place.bw, (place.top + y) * place.bw + x, shape);
    cost(out, quant, shape, qf as f32, place.ratios)
}

/// Records a shape's place and keeps its coefficients.
#[inline(always)]
fn take(
    scratch: &mut Scratch,
    group: &mut Group,
    place: Place,
    shape: Shape,
    (x, y): (usize, usize),
    from: usize,
    end: &mut usize,
) {
    let (cx, cy) = shape.blocks();
    let at = (place.top + y) * place.bw + x;
    for row in group.shapes[at..].chunks_mut(place.bw).take(cy) {
        row[..cx].fill(SKIP);
    }
    group.shapes[at] = shape as u8;
    let length = 3 * cx * cy * 64;
    scratch.coefficients[*end..*end + length].copy_from_slice(&scratch.trial[from..from + length]);
    scratch.offsets[y * BLOCKS + x] = *end;
    *end += length;
}

/// Chooses the shapes of one region of up to 4x4 blocks, whose top left is `(rx, ry)` within the
/// row of tiles starting at block row `top`.
#[inline(always)]
fn choose(
    quant: &Quant,
    scratch: &mut Scratch,
    group: &mut Group,
    top: usize,
    (rx, ry): (usize, usize),
    rows: usize,
    ratios: (f32, f32),
    end: &mut usize,
) {
    let bw = group.bw;
    let place = Place { bw, top, ratios };

    let mut quadrants = 0.0;
    let mut squares = 0;
    for (qx, qy) in [(0, 0), (2, 0), (0, 2), (2, 2)] {
        let (x, y) = (rx + qx, ry + qy);
        if x + 2 > bw || y + 2 > rows {
            continue;
        }
        let mut small = [0.0f32; 4];
        for (i, cost8) in small.iter_mut().enumerate() {
            let (x, y) = (x + i % 2, y + i / 2);
            let at = (y * BLOCKS + x) * SMALL;
            let qf = f32::from(group.scales[(top + y) * bw + x]);
            let block = &scratch.coefficients[at..at + SMALL];
            *cost8 = cost(block, quant, Shape::Square8, qf, ratios);
            if let Some(weighed) = &quant.profile.small {
                *cost8 *= refine(quant, scratch, group, place, (x, y), weighed);
            }
        }
        let shape = Shape::Square16;
        let square = try_shape(
            quant,
            scratch,
            &group.scales,
            place,
            shape,
            (x, y),
            SQUARE16_AT,
        );
        // Where the large square clearly wins, the rectangles between are not worth their trials.
        let unsure = square > CLEAR * small.iter().sum::<f32>();
        let mut tall = [f32::MAX; 2];
        let mut wide = [f32::MAX; 2];
        for i in 0..if unsure { 2 } else { 0 } {
            let into = TALL_AT + i * 2 * SMALL;
            tall[i] = try_shape(
                quant,
                scratch,
                &group.scales,
                place,
                Shape::Tall,
                (x + i, y),
                into,
            );
            let into = WIDE_AT + i * 2 * SMALL;
            wide[i] = try_shape(
                quant,
                scratch,
                &group.scales,
                place,
                Shape::Wide,
                (x, y + i),
                into,
            );
        }

        let columns = [small[0] + small[2], small[1] + small[3]];
        let lines = [small[0] + small[1], small[2] + small[3]];
        let by_columns = tall[0].min(columns[0]) + tall[1].min(columns[1]);
        let by_lines = wide[0].min(lines[0]) + wide[1].min(lines[1]);
        quadrants += square.min(by_columns).min(by_lines);
        if square <= by_columns && square <= by_lines {
            squares += 1;
            take(
                scratch,
                group,
                place,
                Shape::Square16,
                (x, y),
                SQUARE16_AT,
                end,
            );
        } else if by_columns <= by_lines {
            for i in 0..2 {
                if tall[i] < columns[i] {
                    let from = TALL_AT + i * 2 * SMALL;
                    take(scratch, group, place, Shape::Tall, (x + i, y), from, end);
                }
            }
        } else {
            for i in 0..2 {
                if wide[i] < lines[i] {
                    let from = WIDE_AT + i * 2 * SMALL;
                    take(scratch, group, place, Shape::Wide, (x, y + i), from, end);
                }
            }
        }
    }
    // Only a region smooth all over is worth trying whole.
    if squares == 4 {
        let shape = Shape::Square32;
        let whole = try_shape(
            quant,
            scratch,
            &group.scales,
            place,
            shape,
            (rx, ry),
            SQUARE32_AT,
        );
        if whole < quadrants {
            take(scratch, group, place, shape, (rx, ry), SQUARE32_AT, end);
        }
    }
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
        if quant.profile.flat.is_none() {
            sharpen(&scratch.raw[c], full_w, full_h, &mut scratch.sharp[c]);
        } else {
            for y in 0..full_h {
                let from = &scratch.raw[c][(y + BORDER) * STRIDE + BORDER..][..full_w];
                scratch.sharp[c][y * STRIDE..][..full_w].copy_from_slice(from);
            }
        }
    }

    let planes = aq::Planes {
        x: &scratch.raw[X],
        y: &scratch.raw[Y],
        stride: STRIDE,
        border: BORDER,
    };
    let flat = quant.profile.flat;
    match flat {
        Some(level) => scratch.field.fill(level),
        None => aq::field(
            &planes,
            bw,
            bh,
            quant.distance,
            &mut scratch.cells,
            quant.profile,
            &mut scratch.field,
        ),
    }
    let scales: Vec<u8> = scratch.field[..bw * bh]
        .iter()
        .map(|&f| (f * quant.per_block + 0.5).clamp(1.0, 255.0) as u8)
        .collect();

    let tiles = bw.div_ceil(TILE) * bh.div_ceil(TILE);
    let mut group = Group {
        bw,
        bh,
        dc: std::array::from_fn(|_| vec![0; bw * bh]),
        shapes: vec![Shape::Square8 as u8; bw * bh],
        scales,
        x_from_y: vec![0; tiles],
        b_from_y: vec![0; tiles],
        counts: Vec::with_capacity(bw * bh * 3),
        values: Vec::with_capacity(bw * bh * 24),
        used: Used::default(),
    };
    for top in (0..bh).step_by(TILE) {
        let rows = TILE.min(bh - top);
        for ty in 0..rows {
            for bx in 0..bw {
                let at = (ty * BLOCKS + bx) * SMALL;
                let out = &mut scratch.coefficients[at..at + SMALL];
                transform(&scratch.sharp, Shape::Square8, bx, top + ty, out);
                scratch.offsets[ty * BLOCKS + bx] = at;
            }
        }
        let mut end = TILE * BLOCKS * SMALL;
        for tx in 0..bw.div_ceil(TILE) {
            let tile = top / TILE * bw.div_ceil(TILE) + tx;
            let blocks = (0..rows).flat_map(|ty| {
                (tx * TILE..((tx + 1) * TILE).min(bw)).map(move |bx| (ty * BLOCKS + bx) * SMALL)
            });
            let coefficients = &scratch.coefficients;
            let (x, b) = fit_chroma(blocks.map(|at| &coefficients[at..at + SMALL]), quant);
            (group.x_from_y[tile], group.b_from_y[tile]) = (x as u8, b as u8);
            let ratios = ratios(x, b);
            for ry in (0..if flat.is_some() { 0 } else { rows }).step_by(4) {
                for rx in (tx * TILE..((tx + 1) * TILE).min(bw)).step_by(4) {
                    choose(
                        quant,
                        scratch,
                        &mut group,
                        top,
                        (rx, ry),
                        rows,
                        ratios,
                        &mut end,
                    );
                }
            }
        }
        for ty in 0..rows {
            for bx in 0..bw {
                let at = (top + ty) * bw + bx;
                if group.shapes[at] == SKIP {
                    continue;
                }
                let tile = top / TILE * bw.div_ceil(TILE) + bx / TILE;
                let ratios = ratios(group.x_from_y[tile] as i8, group.b_from_y[tile] as i8);
                let from = scratch.offsets[ty * BLOCKS + bx];
                let shape = SHAPES[usize::from(group.shapes[at])];
                let (rows, columns) = shape.layout();
                let coefficients = &scratch.coefficients[from..from + 3 * rows * columns];
                emit(
                    quant,
                    &mut scratch.emitted,
                    &mut group,
                    at,
                    shape,
                    coefficients,
                    ratios,
                );
            }
        }
    }
    group
}

/// The chroma prediction a tile's factors stand for.
#[inline(always)]
fn ratios(x: i8, b: i8) -> (f32, f32) {
    (
        f32::from(x) / COLOUR_FACTOR,
        1.0 + f32::from(b) / COLOUR_FACTOR,
    )
}

/// Settles one shape's scale, quantises it, and keeps what the sections need.
#[inline(always)]
fn emit(
    quant: &Quant,
    emitted: &mut Emitted,
    group: &mut Group,
    at: usize,
    shape: Shape,
    coefficients: &[f32],
    ratios: (f32, f32),
) {
    let bw = group.bw;
    let (rows, columns) = shape.layout();
    let size = rows * columns;
    let (cx, cy) = shape.blocks();
    let table = quant.table(shape);
    let plane = |c: usize| &coefficients[c * size..][..size];

    // The finest scale any channel asks for serves the shape.
    let asked = shared_scale(&group.scales, bw, at, shape);
    let chroma = quant.profile.chroma;
    let mut thresholds = quant.profile.luma;
    let mut scale = asked;
    if quant.profile.flat.is_none() {
        scale = adjust(
            plane(Y),
            &table.multiply[Y],
            asked,
            Y,
            shape,
            &mut thresholds,
        );
        for c in [X, B] {
            let mut unused = chroma;
            scale = scale.max(adjust(
                plane(c),
                &table.multiply[c],
                asked,
                c,
                shape,
                &mut unused,
            ));
        }
    }
    group.scales[at] = scale as u8;
    let qf = scale as f32;

    let Emitted {
        quantised: q,
        luma: rebuilt,
        rest,
    } = emitted;
    let mut luma_means = [0.0; 16];
    transform::means(plane(Y), cx, cy, &mut luma_means);
    let mut chroma_means = [[0.0; 16]; 2];
    transform::means(plane(X), cx, cy, &mut chroma_means[0]);
    transform::means(plane(B), cx, cy, &mut chroma_means[1]);
    for y in 0..cy {
        for x in 0..cx {
            let block = at + y * bw + x;
            let luma = round(luma_means[y * cx + x] * quant.dc[Y]);
            group.dc[Y][block] = luma;
            group.dc[X][block] = round(chroma_means[0][y * cx + x] * quant.dc[X]);
            let (blue, asked) = (
                chroma_means[1][y * cx + x] * quant.dc[B],
                luma_means[y * cx + x] * quant.dc[Y],
            );
            group.dc[B][block] = round(blue_residual(blue, luma, asked));
        }
    }

    let count = quantise(
        plane(Y),
        &table.multiply[Y],
        qf,
        shape,
        &relaxed(thresholds, shape),
        &mut q[..size],
    );
    keep(&q[..size], count, group, shape, 0);
    let fine = 1.0 / qf;
    let steps = table.luma_step[..size].as_chunks::<8>().0;
    let lanes = q[..size].as_chunks::<8>().0;
    let into = rebuilt[..size].as_chunks_mut::<8>().0;
    for ((out, q), step) in into.iter_mut().zip(lanes).zip(steps) {
        for i in 0..8 {
            out[i] = rebuild_luma(q[i]) * step[i] * fine;
        }
    }
    // X and B are coded as what is left after predicting them from that luma.
    for (channel, c, ratio) in [(1, X, ratios.0), (2, B, ratios.1)] {
        for ((out, &v), &luma) in rest[..size].iter_mut().zip(plane(c)).zip(&rebuilt[..size]) {
            *out = v - luma * ratio;
        }
        let count = quantise(
            &rest[..size],
            &table.multiply[c],
            qf,
            shape,
            &relaxed(chroma, shape),
            &mut q[..size],
        );
        keep(&q[..size], count, group, shape, channel);
    }
}

/// Keeps the nonzero coefficients of one channel of one shape.
#[inline(always)]
fn keep(q: &[i32], count: u32, group: &mut Group, shape: Shape, channel: usize) {
    group.counts.push(count as u16);
    let kind = shape.kind();
    group.used.shapes[kind] += usize::from(channel == 0);
    let used = &mut group.used.positions[channel][KINDS[kind].2..];
    let mut left = count;
    for (chunk, values) in q.as_chunks::<8>().0.iter().enumerate() {
        if left == 0 {
            break;
        }
        if values.iter().fold(0, |any, &v| any | v) == 0 {
            continue;
        }
        let mut some = 0u32;
        for (j, &v) in values.iter().enumerate() {
            some |= u32::from(v != 0) << j;
        }
        left -= some.count_ones();
        while some != 0 {
            let j = some.trailing_zeros() as usize;
            some &= some - 1;
            let i = chunk * 8 + j;
            let value = values[j].clamp(-32767, 32767) as i16;
            group
                .values
                .push((i as u32) << 16 | u32::from(value as u16));
            used[i] += 1;
        }
    }
}

/// How much of luma's rounding miss B's DC is made to share: an error both have in common shows
/// less than one in blue alone.
const BLUE_FOLLOWS: f32 = 0.75;

/// What is left of B's DC once predicted from the `luma` level the decoder will have, where
/// `asked` is the luma it stands for.
#[inline(always)]
pub(super) fn blue_residual(blue: f32, luma: i32, asked: f32) -> f32 {
    blue - (luma as f32 - BLUE_FOLLOWS * (luma as f32 - asked)) * 0.5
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
        if let Some(level) = quant.profile.flat {
            // SAFETY: the processor was just found to have AVX2, the only thing the call needs.
            return unsafe { super::fast::group(src, quant, level, x0, y0, scratch) };
        }
        // SAFETY: the processor was just found to have AVX2, the only thing the call needs.
        return unsafe { encode_avx2(src, quant, x0, y0, scratch) };
    }
    #[cfg(target_arch = "aarch64")]
    if let Some(level) = quant.profile.flat {
        // SAFETY: every aarch64 processor this is built for has NEON.
        return unsafe { super::fast::group(src, quant, level, x0, y0, scratch) };
    }
    encode_impl(src, quant, x0, y0, scratch)
}

#[cfg(all(test, any(target_arch = "x86_64", target_arch = "aarch64")))]
mod tests {
    use super::*;
    use crate::vardct::{color, profile};

    /// The fast mode's own kernel must keep what the portable one keeps.
    #[test]
    #[allow(unsafe_code)]
    fn the_vector_group_matches_the_portable_one() {
        #[cfg(target_arch = "x86_64")]
        if !std::arch::is_x86_feature_detected!("avx2") {
            return;
        }
        let linear = color::linear_table();
        let mut seed = 11u32;
        for (w, h) in [(1, 1), (9, 7), (256, 256), (300, 261), (61, 200)] {
            for spread in [3u32, 40, 256] {
                let pixels: Vec<u8> = (0..w * h * 3)
                    .map(|i| {
                        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        ((i / 3 % w) as u32 / 2 + (seed >> 16) % spread) as u8
                    })
                    .collect();
                let source = Source {
                    pixels: &pixels,
                    width: w,
                    height: h,
                    linear: &linear,
                };
                for distance in [0.3, 1.0, 6.0] {
                    let quant = Quant::new(distance, &profile::FAST);
                    for x0 in (0..w).step_by(GROUP_SIDE) {
                        let want = encode_impl(&source, &quant, x0, 0, &mut Scratch::new());
                        // SAFETY: on x86 the processor was just found to have AVX2.
                        #[allow(unused_unsafe)]
                        let got = unsafe {
                            super::super::fast::group(
                                &source,
                                &quant,
                                profile::FAST.flat.expect("the fast mode is flat"),
                                x0,
                                0,
                                &mut Scratch::new(),
                            )
                        };
                        let what = format!("{w}x{h} at {distance}, spread {spread}");
                        assert_eq!(got.dc, want.dc, "{what}");
                        assert_eq!(got.scales, want.scales, "{what}");
                        assert_eq!(got.x_from_y, want.x_from_y, "{what}");
                        assert_eq!(got.b_from_y, want.b_from_y, "{what}");
                        assert_eq!(got.counts, want.counts, "{what}");
                        assert_eq!(got.values, want.values, "{what}");
                        assert_eq!(got.used.shapes, want.used.shapes, "{what}");
                        assert_eq!(got.used.positions, want.used.positions, "{what}");
                    }
                }
            }
        }
    }
}

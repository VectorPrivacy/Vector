//! How finely each block is quantised, from how much its own detail would hide the error. The
//! masking model and its constants are libjxl's (see LICENSE-libjxl).

use super::profile::Profile;
use crate::simd::{F8, log2};

/// Luma offset before asking how steep the eye's response is there.
const GAMMA_OFFSET: f32 = 0.019;

const LOG: f32 = std::f32::consts::LN_2;
const SG_MUL: f32 = 226.772_16;
const SG_SLOPE: f32 = 18.658_093 * LOG / 73.377_13;
const NUMERATOR: f32 = SG_SLOPE * 3.0 * SG_MUL;
const DENOMINATOR: f32 = LOG * SG_MUL;
const OFFSET: f32 = 7.782_599 * LOG + 0.01;

/// The planes a group's blocks are judged on, before sharpening.
pub(crate) struct Planes<'a> {
    pub x: &'a [f32],
    pub y: &'a [f32],
    pub stride: usize,
    /// Pixels around the group on every side.
    pub border: usize,
}

/// Working memory: one value per 4x4 cell of a group.
pub(crate) struct Cells {
    erosion: Vec<f32>,
}

impl Cells {
    pub fn new() -> Self {
        Self {
            erosion: vec![0.0; 64 * 64],
        }
    }
}

/// Each 4x4 cell's local contrast: the mean compressed difference of a pixel from its neighbours.
#[inline(always)]
fn contrast(planes: &Planes, w: usize, h: usize, cells: &mut [f32]) {
    let stride = planes.stride;
    let across = w / 4;
    for cy in 0..h / 4 {
        for x in (0..w).step_by(8) {
            let mut sum = F8([0.0; 8]);
            for dy in 0..4 {
                let at = (planes.border + cy * 4 + dy) * stride + planes.border + x;
                let here = F8::load(&planes.y[at..]);
                let around = (F8::load(&planes.y[at - 1..])
                    + F8::load(&planes.y[at + 1..])
                    + F8::load(&planes.y[at - stride..])
                    + F8::load(&planes.y[at + stride..]))
                    * 0.25;
                let v = F8(std::array::from_fn(|i| (here.0[i] + GAMMA_OFFSET).max(0.0)));
                let v2 = v * v;
                let steep = F8(std::array::from_fn(|i| {
                    (v2.0[i] * v.0[i] * DENOMINATOR + OFFSET) / (v2.0[i] * NUMERATOR + 0.01)
                }));
                let difference = (here - around) * steep;
                let squared = difference * difference;
                sum = sum
                    + F8(std::array::from_fn(|i| {
                        (squared.0[i].min(0.2) * 1.455_05e5 + 27.505_837).sqrt() * 0.25
                    }));
            }
            for half in 0..2 {
                let quarter: f32 = sum.0[half * 4..half * 4 + 4].iter().sum();
                cells[cy * across + x / 4 + half] = quarter / 4.0;
            }
        }
    }
}

/// The weighted four smallest of a cell and its neighbours: one quiet neighbour keeps the error
/// visible, however busy the rest.
#[inline(always)]
fn erode(cells: &[f32], across: usize, down: usize, x: usize, y: usize, weights: &[f32; 4]) -> f32 {
    let mut least = [f32::MAX; 4];
    for ny in [y.saturating_sub(1), y, (y + 1).min(down - 1)] {
        for nx in [x.saturating_sub(1), x, (x + 1).min(across - 1)] {
            let mut v = cells[ny * across + nx];
            for slot in &mut least {
                let smaller = v.min(*slot);
                v = v.max(*slot);
                *slot = smaller;
            }
        }
    }
    least.iter().zip(weights).map(|(v, w)| v * w).sum()
}

/// The exponent a block's masking level earns.
fn mask(level: f32) -> f32 {
    let v = (level * 0.800_617_6).max(1e-3);
    -0.7647
        + 9.470_874 / (v * v + 0.929_491)
        + 17.350_365 / (v + 302.595_9)
        + 6.794_325 / (v * v + 3.717_964)
}

/// Bright and dark areas tolerate different amounts.
#[inline(always)]
fn brightness(planes: &Planes, at: usize) -> f32 {
    const BIAS: f32 = 0.16;
    let mut sum = F8([0.0; 8]);
    for dy in 0..8 {
        let row = at + dy * planes.stride;
        let y = F8::load(&planes.y[row..]) + F8([BIAS; 8]);
        let x = F8::load(&planes.x[row..]);
        for v in [y - x, y + x] {
            sum = sum
                + F8(std::array::from_fn(|i| {
                    let v = v.0[i].max(0.0);
                    (v * v * NUMERATOR + 0.01) / (v * v * v * DENOMINATOR + OFFSET)
                }));
        }
    }
    let mean = sum.0.iter().sum::<f32>() * (0.5 / 64.0);
    0.100_561_336 * log2(mean.max(1e-9))
}

/// Fine detail hides error.
#[inline(always)]
fn detail(planes: &Planes, at: usize) -> f32 {
    const MOST: f32 = 0.0206;
    let mut sum = F8([0.0; 8]);
    for dy in 0..8 {
        let row = at + dy * planes.stride;
        let here = F8::load(&planes.y[row..]);
        let right = F8::load(&planes.y[row + 1..]);
        let below = F8::load(&planes.y[row + if dy == 7 { 0 } else { planes.stride }..]);
        sum = sum
            + F8(std::array::from_fn(|i| {
                let across = if i == 7 {
                    0.0
                } else {
                    (here.0[i] - right.0[i]).abs().min(MOST)
                };
                across + (here.0[i] - below.0[i]).abs().min(MOST)
            }));
    }
    0.42 - 0.38 * sum.0.iter().sum::<f32>()
}

/// Fills `field` with the relative fineness of each of a group's `bw` by `bh` blocks, to be
/// multiplied by the picture's AC scale.
#[inline(always)]
pub(crate) fn field(
    planes: &Planes,
    bw: usize,
    bh: usize,
    distance: f32,
    cells: &mut Cells,
    profile: &Profile,
    field: &mut [f32],
) {
    contrast(planes, bw * 8, bh * 8, &mut cells.erosion);
    let soften = ((2.0 - distance) / 2.0).max(0.0);
    let mut weights: [f32; 4] = std::array::from_fn(|i| {
        [0.125, 0.1, 0.09, 0.06][i] + soften * [0.0, -0.1, -0.09, -0.06][i]
    });
    let total: f32 = weights.iter().sum();
    weights.iter_mut().for_each(|w| *w *= 0.299_597_06 / total);
    // Far from the original, evening out the blocks matters more than following the model.
    let follow = (1.0 - (distance - 2.0) / 12.0).clamp(0.0, 1.0);
    let (across, down) = (bw * 2, bh * 2);
    for by in 0..bh {
        for bx in 0..bw {
            let mut level = 0.0;
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (x, y) = (bx * 2 + dx, by * 2 + dy);
                level += erode(&cells.erosion, across, down, x, y, &weights);
            }
            let at = (planes.border + by * 8) * planes.stride + planes.border + bx * 8;
            let exponent = mask(level) 
                + profile.brightness * brightness(planes, at)
                + profile.detail * detail(planes, at);
            field[by * bw + bx] = exponent.exp() * follow + 0.48 * (1.0 - follow);
        }
    }
}

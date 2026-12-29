//! Rounding coefficients, and libjxl's per-block rules for how finely to do it (see
//! LICENSE-libjxl).

use super::quant::Y;
use super::shape::Shape;
use crate::simd::F8;

/// Below these magnitudes a coefficient is dropped, by quadrant of the block: low frequencies,
/// then the two mixed, then the highest.
pub(crate) type Thresholds = [f32; 4];

pub(crate) const LUMA: Thresholds = [0.5, 0.64, 0.64, 0.64];
pub(crate) const CHROMA: Thresholds = [0.58, 0.62, 0.62, 0.62];

/// Larger blocks keep a little more.
pub(crate) fn relaxed(mut thresholds: Thresholds, shape: Shape) -> Thresholds {
    let (cx, cy) = shape.blocks();
    if cx * cy > 1 {
        for t in &mut thresholds {
            *t = (*t - 0.007_44 * (cx * cy) as f32).max(0.5);
        }
    }
    thresholds
}

/// Rounds each coefficient times `multipliers` times `scale`, dropping those too small to be worth
/// their bits and the lowest frequencies, which DC carries. Returns how many are left.
#[inline(always)]
pub(crate) fn quantise(
    coefficients: &[f32],
    multipliers: &[f32],
    scale: f32,
    shape: Shape,
    thresholds: &Thresholds,
    out: &mut [i32],
) -> u32 {
    let (rows, columns) = shape.layout();
    let mut kept = 0u32;
    for row in 0..rows {
        for from in (0..columns).step_by(8) {
            let at = row * columns + from;
            let v = F8::load(&coefficients[at..]) * F8::load(&multipliers[at..]) * scale;
            let low = usize::from(row >= rows / 2) * 2;
            let out = &mut out[at..at + 8];
            for j in 0..8 {
                let value = v.0[j];
                let threshold = thresholds[low + usize::from(from + j >= columns / 2)];
                let rounded = (value + 0.5f32.copysign(value)) as i32;
                out[j] = if value.abs() >= threshold {
                    rounded
                } else {
                    0
                };
                kept += u32::from(out[j] != 0);
            }
        }
    }
    for row in 0..rows / 8 {
        for column in 0..columns / 8 {
            let q = &mut out[row * columns + column];
            kept -= u32::from(*q != 0);
            *q = 0;
        }
    }
    kept
}

/// What the decoder will rebuild from `q`: small magnitudes are pulled toward zero.
#[inline(always)]
pub(crate) fn rebuild_luma(q: i32) -> f32 {
    let f = q as f32;
    match q {
        0 => 0.0,
        1 => 0.929_95,
        -1 => -0.929_95,
        _ => f - 0.145 / f,
    }
}

/// Looks at what one channel of a block would lose at the scale `qf`, and returns the scale it
/// asks for instead: finer where a flat or lone detail would show, coarser where the block is busy.
#[inline(always)]
pub(crate) fn adjust(
    coefficients: &[f32],
    multipliers: &[f32],
    qf: i32,
    channel: usize,
    shape: Shape,
    thresholds: &mut Thresholds,
) -> i32 {
    let (rows, columns) = shape.layout();
    let (low_rows, low_columns) = (rows / 8, columns / 8);
    let blocks = low_rows * low_columns;
    if blocks > 1 {
        for t in thresholds.iter_mut() {
            *t = (*t - (0.003 * blocks as f32).min(0.08)).max(0.54);
        }
    }
    // Sums of magnitudes kept, and the largest amount dropped to zero, by quadrant.
    let mut kept = [0.0f32; 4];
    let mut lost = [0.0f32; 4];
    // How much sits in the corner of the highest frequencies.
    let mut corner = 0.0f32;
    let mut error = 0.0f32;
    for row in 0..rows {
        for from in (0..columns).step_by(8) {
            let at = row * columns + from;
            let v = F8::load(&coefficients[at..]) * F8::load(&multipliers[at..]) * qf as f32;
            for j in 0..8 {
                let column = from + j;
                if row < low_rows && column < low_columns {
                    continue;
                }
                let value = v.0[j].abs();
                let quadrant =
                    usize::from(row >= rows / 2) * 2 + usize::from(column >= columns / 2);
                if value >= thresholds[quadrant] {
                    let rounded = (value + 0.5) as i32 as f32;
                    kept[quadrant] += rounded;
                    error += (value - rounded).abs();
                    let last = row == rows - 1 || column == columns - 1;
                    if (row >= 7 * low_rows && column >= 7 * low_columns)
                        || (last && row >= 4 * low_rows && column >= 4 * low_columns)
                    {
                        corner += value;
                    }
                } else {
                    lost[quadrant] = lost[quadrant].max(value);
                    error += value;
                }
            }
        }
    }
    let total: f32 = kept.iter().sum();
    let mut scale = qf;
    if channel == Y && total * 8.0 < blocks as f32 {
        let worth = |i: usize| kept[i] == 0.0 && lost[i] > 0.46;
        if (1..4).any(worth) {
            scale += 1;
        }
        // Keep the largest of what would all have vanished.
        let finer = scale as f32 / qf as f32 * 0.9999;
        if worth(3) {
            thresholds[3] = lost[3] * finer;
        } else if worth(1) || worth(2) {
            thresholds[1] = lost[1].max(lost[2]) * finer;
            thresholds[2] = thresholds[1];
        } else if worth(0) {
            thresholds[0] = lost[0] * finer;
        }
    }
    let weight = [70.0, 30.0, 60.0][channel];
    if weight * corner >= total + 1.0 {
        scale = (scale as f32 + weight * corner / (total + 1.0)) as i32;
    }
    if shape == Shape::Square8 && total < 11.0 {
        scale += 1;
    }
    // How much error the big squares may carry before they are refined.
    let allowed: Option<[f32; 6]> = match shape {
        Shape::Square16 => Some([0.220_806, 0.457_974, 0.298_592, 0.274_502, 1.125_576, 0.989_504]),
        Shape::Square32 => Some([0.114_985, 0.446_568, 0.105_876, 0.280_349, 0.918_265, 1.558_153]),
        _ => None,
    };
    if let Some(a) = allowed {
        const NORMALISE: f32 = 2.294_270_8;
        let limit = a[channel] * (blocks * 64) as f32 + a[3 + channel] * total * NORMALISE;
        let sum = error * NORMALISE;
        if sum > limit {
            scale += ((sum / limit) as i32).min(2);
        }
    }
    let least = kept.iter().fold(15.0 * blocks as f32, |a, &k| a.min(k));
    let activity = if least < 15.0 * blocks as f32 {
        (least as i32 + blocks as i32 / 2) / blocks as i32
    } else {
        15
    };
    if channel == Y {
        for t in &mut thresholds[1..] {
            *t += 0.01 * activity as f32;
        }
    }
    (scale - activity).max((scale / 2).max(4)).min(255)
}

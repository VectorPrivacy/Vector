//! Rounding coefficients, and libjxl's per-block rules for how finely to do it (see
//! LICENSE-libjxl).

use super::quant::Y;
use super::shape::Shape;
use crate::simd::F8;

/// Below these magnitudes a coefficient is dropped, by quadrant of the block: low frequencies,
/// then the two mixed, then the highest.
pub(crate) type Thresholds = [f32; 4];

pub(crate) const LUMA: Thresholds = [0.5, 0.74, 0.74, 0.74];
pub(crate) const CHROMA: Thresholds = [0.68, 0.7, 0.7, 0.7];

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
    let size = rows * columns;
    let lines = columns / 8;
    let (from, _) = coefficients[..size].as_chunks::<8>();
    let (multipliers, _) = multipliers[..size].as_chunks::<8>();
    let (into, _) = out[..size].as_chunks_mut::<8>();
    let by_quadrant = halves(thresholds, columns);
    let mut kept = F8::ZERO;
    for (i, ((v, m), out)) in from.iter().zip(multipliers).zip(into).enumerate() {
        let v = F8(*v) * F8(*m) * scale;
        let low = usize::from(i / lines >= rows / 2);
        let high = usize::from(i % lines >= lines.div_ceil(2) && lines > 1);
        let magnitude = v.abs();
        let keep = magnitude.at_least(by_quadrant[low][high]);
        let near = (magnitude + F8::splat(0.5)).floor() * keep;
        kept = kept + near.at_least(F8::splat(0.5));
        // Held to what a coefficient can carry.
        let near = near.zip(F8::splat(32767.0), |a, b| if a < b { a } else { b });
        near.zip(v, f32::copysign).whole_to_int(out);
    }
    let mut kept = kept.sum() as u32;
    for row in 0..rows / 8 {
        for column in 0..columns / 8 {
            let q = &mut out[row * columns + column];
            kept -= u32::from(*q != 0);
            *q = 0;
        }
    }
    kept
}

/// The thresholds a row of eight lanes meets, for the low and high rows and each half of a row. A
/// block eight wide has both halves in the one.
#[inline(always)]
fn halves(thresholds: &Thresholds, columns: usize) -> [[F8; 2]; 2] {
    std::array::from_fn(|low| {
        let [left, right] = [thresholds[low * 2], thresholds[low * 2 + 1]];
        let mut pair = [F8::splat(left), F8::splat(right)];
        if columns == 8 {
            pair[0].0[4..].fill(right);
        }
        pair
    })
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
    let size = rows * columns;
    let lines = columns / 8;
    let (from, _) = coefficients[..size].as_chunks::<8>();
    let (multiplied, _) = multipliers[..size].as_chunks::<8>();
    let by_quadrant = halves(thresholds, columns);
    // Sums of magnitudes kept, and the largest amount dropped to zero, by the row's half and the
    // eight's half of the row.
    let mut sums = [F8::ZERO; 4];
    let mut most = [F8::ZERO; 4];
    // How much sits in the corner of the highest frequencies.
    let mut corner = F8::ZERO;
    let mut error = F8::ZERO;
    for (i, (v, m)) in from.iter().zip(multiplied).enumerate() {
        let (row, at) = (i / lines, i % lines * 8);
        let mut v = (F8(*v) * F8(*m) * qf as f32).abs();
        if row < low_rows && at == 0 {
            v.0[..low_columns].fill(0.0);
        }
        let low = usize::from(row >= rows / 2);
        let high = usize::from(i % lines >= lines.div_ceil(2) && lines > 1);
        let slot = low * 2 + high;
        let keep = v.at_least(by_quadrant[low][high]);
        let rounded = (v + F8::splat(0.5)).floor() * keep;
        sums[slot] = sums[slot] + rounded;
        let dropped = v * (F8::splat(1.0) - keep);
        most[slot] = most[slot].max(dropped);
        error = error + (v - rounded).abs();
        if row >= 4 * low_rows && at + 8 > 4 * low_columns {
            let last = row == rows - 1;
            for j in 0..8 {
                let column = at + j;
                let inside = row >= 7 * low_rows && column >= 7 * low_columns;
                let edge = (last || column == columns - 1) && column >= 4 * low_columns;
                if inside || edge {
                    corner.0[j] += v.0[j] * keep.0[j];
                }
            }
        }
    }
    let corner = corner.sum();
    let error = error.sum();
    let mut kept = [0.0f32; 4];
    let mut lost = [0.0f32; 4];
    for slot in 0..4 {
        for j in 0..8 {
            // Eight wide, a slot's own lanes span both halves.
            let quadrant = if columns == 8 {
                (slot & 2) + usize::from(j >= 4)
            } else {
                slot
            };
            kept[quadrant] += sums[slot].0[j];
            lost[quadrant] = lost[quadrant].max(most[slot].0[j]);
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
        Shape::Square16 => Some([
            0.220_806, 0.457_974, 0.298_592, 0.274_502, 1.125_576, 0.989_504,
        ]),
        Shape::Square32 => Some([
            0.114_985, 0.446_568, 0.105_876, 0.280_349, 0.918_265, 1.558_153,
        ]),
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

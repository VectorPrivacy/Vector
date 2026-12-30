//! The pitch period of the last 20 ms, as CELT finds it: a coarse search on the signal
//! at a quarter rate, a finer one at half rate, then a check for octave errors.

use super::simd::{dot, xcorr};

pub const MIN_PERIOD: usize = 60;
pub const MAX_PERIOD: usize = 768;
pub const FRAME: usize = 960;
const BUF: usize = MAX_PERIOD + FRAME;
/// Lags searched, in full-rate samples.
const SPAN: usize = MAX_PERIOD - 3 * MIN_PERIOD;
/// For each divisor of the period, the second multiple that has to agree.
const SECOND_CHECK: [usize; 16] = [0, 0, 3, 2, 3, 2, 5, 2, 3, 2, 3, 2, 5, 2, 3, 2];

pub struct Pitch {
    last_period: usize,
    last_gain: f32,
    /// The signal at half rate, whitened.
    half: [f32; BUF / 2],
}

impl Pitch {
    pub fn new() -> Self {
        Pitch { last_period: 0, last_gain: 0.0, half: [0.0; BUF / 2] }
    }

    pub fn find(&mut self, input: &[f32; BUF]) -> usize {
        downsample(input, &mut self.half);
        let lag = self.search();
        let (period, gain) = self.undo_doubling(MAX_PERIOD - lag);
        self.last_period = period;
        self.last_gain = gain;
        period
    }

    fn search(&self) -> usize {
        let x = &self.half[MAX_PERIOD / 2..];
        let y = &self.half[..];
        let mut x4 = [0.0; FRAME / 4];
        let mut y4 = [0.0; FRAME / 4 + SPAN / 4];
        for (j, o) in x4.iter_mut().enumerate() {
            *o = x[2 * j];
        }
        for (j, o) in y4.iter_mut().enumerate() {
            *o = y[2 * j];
        }
        let mut scores = [0.0; SPAN / 2];
        let coarse = &mut scores[..SPAN / 4];
        xcorr(&x4, &y4, coarse);
        let (first, second) = best_two(coarse, &y4, FRAME / 4);

        // At half rate only the lags beside the two best are worth computing.
        for (i, s) in scores.iter_mut().enumerate() {
            let near = |c: usize| (i as isize - 2 * c as isize).abs() <= 2;
            *s = if near(first) || near(second) { dot(x, &y[i..], FRAME / 2).max(-1.0) } else { 0.0 };
        }
        let (best, _) = best_two(&scores, y, FRAME / 2);
        let step = if best > 0 && best < SPAN / 2 - 1 { lean(scores[best - 1], scores[best], scores[best + 1]) } else { 0 };
        (2 * best as isize - step) as usize
    }

    fn undo_doubling(&self, period: usize) -> (usize, f32) {
        let x = &self.half[..];
        let (min, max, n) = (MIN_PERIOD / 2, MAX_PERIOD / 2, FRAME / 2);
        let t0 = (period / 2).min(max - 1);
        let previous = self.last_period / 2;
        let at = |lag: usize| dot(&x[max..], &x[max - lag..], n);

        let xx = dot(&x[max..], &x[max..], n);
        let mut energy = [0.0; MAX_PERIOD / 2 + 1];
        energy[0] = xx;
        let mut yy = xx;
        for i in 1..=max {
            yy += x[max - i] * x[max - i] - x[max + n - i] * x[max + n - i];
            energy[i] = yy.max(0.0);
        }

        let mut t = t0;
        let (mut best_xy, mut best_yy) = (at(t0), energy[t0]);
        let first_gain = gain(best_xy, xx, best_yy);
        let mut g = first_gain;
        // Is the true period a fraction of this one?
        for k in 2..=15 {
            let t1 = (2 * t0 + k) / (2 * k);
            if t1 < min {
                break;
            }
            let t1b = if k != 2 {
                (2 * SECOND_CHECK[k] * t0 + k) / (2 * k)
            } else if t1 + t0 > max {
                t0
            } else {
                t0 + t1
            };
            let xy = (at(t1) + at(t1b)) / 2.0;
            let yy = (energy[t1] + energy[t1b]) / 2.0;
            let g1 = gain(xy, xx, yy);
            let off = (t1 as isize - previous as isize).abs();
            let continuity = if off <= 1 {
                self.last_gain
            } else if off <= 2 && 5 * k * k < t0 {
                self.last_gain / 2.0
            } else {
                0.0
            };
            // Very short periods correlate by chance, so they need more.
            let needed = if t1 < 3 * min {
                (0.85 * first_gain - continuity).max(0.4)
            } else {
                (0.7 * first_gain - continuity).max(0.3)
            };
            if g1 > needed {
                (best_xy, best_yy, t, g) = (xy, yy, t1, g1);
            }
        }

        let best_xy = best_xy.max(0.0);
        let pg = if best_yy <= best_xy { 1.0 } else { best_xy / (best_yy + 1.0) };
        let step = lean(at(t - 1), at(t), at(t + 1));
        let period = (2 * t).wrapping_add(step as usize).max(MIN_PERIOD);
        (period, pg.min(g))
    }
}

/// Which side of a peak it leans to.
fn lean(before: f32, peak: f32, after: f32) -> isize {
    if after - before > 0.7 * (peak - before) {
        1
    } else if before - after > 0.7 * (peak - after) {
        -1
    } else {
        0
    }
}

fn gain(xy: f32, xx: f32, yy: f32) -> f32 {
    xy / (1.0 + xx * yy).sqrt()
}

/// The two lags with the largest correlation for their energy.
fn best_two(scores: &[f32], y: &[f32], len: usize) -> (usize, usize) {
    let (mut best_num, mut next_num) = (-1.0, -1.0);
    let (mut best_den, mut next_den) = (0.0, 0.0);
    let (mut best, mut next) = (0, 1);
    let mut energy = 1.0;
    for v in &y[..len] {
        energy += v * v;
    }
    for (i, &score) in scores.iter().enumerate() {
        if score > 0.0 {
            let num = score * score;
            if num * next_den > next_num * energy {
                if num * best_den > best_num * energy {
                    (next_num, next_den, next) = (best_num, best_den, best);
                    (best_num, best_den, best) = (num, energy, i);
                } else {
                    (next_num, next_den, next) = (num, energy, i);
                }
            }
        }
        energy += y[i + len] * y[i + len] - y[i] * y[i];
        energy = energy.max(1.0);
    }
    (best, next)
}

/// Half rate, then flattened by a fourth-order predictor so the pitch stands out.
fn downsample(x: &[f32; BUF], half: &mut [f32; BUF / 2]) {
    for i in 1..BUF / 2 {
        half[i] = ((x[2 * i - 1] + x[2 * i + 1]) / 2.0 + x[2 * i]) / 2.0;
    }
    half[0] = (x[1] / 2.0 + x[0]) / 2.0;

    let mut ac = [0.0; 5];
    let fast = BUF / 2 - 4;
    xcorr(&half[..fast], half, &mut ac);
    for (k, a) in ac.iter_mut().enumerate() {
        let mut tail = 0.0;
        for i in k + fast..BUF / 2 {
            tail += half[i] * half[i - k];
        }
        *a += tail;
    }
    // A noise floor at -40 dB, and a lag window.
    ac[0] *= 1.0001;
    for (i, a) in ac.iter_mut().enumerate().skip(1) {
        *a -= *a * (0.008 * i as f32) * (0.008 * i as f32);
    }

    let mut lpc = predictor(&ac);
    let mut shrink = 1.0;
    for c in &mut lpc {
        shrink *= 0.9;
        *c *= shrink;
    }
    // One zero added.
    let taps = [lpc[0] + 0.8, lpc[1] + 0.8 * lpc[0], lpc[2] + 0.8 * lpc[1], lpc[3] + 0.8 * lpc[2], 0.8 * lpc[3]];
    let mut mem = [0.0f32; 5];
    for v in half.iter_mut() {
        let out = *v + taps[0] * mem[0] + taps[1] * mem[1] + taps[2] * mem[2] + taps[3] * mem[3] + taps[4] * mem[4];
        mem = [*v, mem[0], mem[1], mem[2], mem[3]];
        *v = out;
    }
}

/// Levinson-Durbin, from the autocorrelation.
fn predictor(ac: &[f32; 5]) -> [f32; 4] {
    let mut lpc = [0.0f32; 4];
    if ac[0] == 0.0 {
        return lpc;
    }
    let mut error = ac[0];
    for i in 0..4 {
        let mut rr = 0.0;
        for j in 0..i {
            rr += lpc[j] * ac[i - j];
        }
        rr += ac[i + 1];
        let r = -rr / error;
        lpc[i] = r;
        for j in 0..(i + 1) / 2 {
            let (a, b) = (lpc[j], lpc[i - 1 - j]);
            lpc[j] = a + r * b;
            lpc[i - 1 - j] = b + r * a;
        }
        error -= r * r * error;
        // 30 dB of prediction gain is enough.
        if error < 0.001 * ac[0] {
            break;
        }
    }
    lpc
}

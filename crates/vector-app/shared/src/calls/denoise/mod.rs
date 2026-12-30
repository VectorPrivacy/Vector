//! RNNoise: speech scoring and noise suppression on 10 ms of 48 kHz sound. A port of
//! the network and signal chain to Vector's own SIMD, sharing nnnoiseless's weights and
//! matching its output sample for sample.
//!
//! Copyright (c) 2020 Joe Neeman, 2017 Mozilla, 2007-2017 Jean-Marc Valin,
//! 2005-2017 Xiph.Org Foundation, 2003-2004 Mark Borgerding. BSD 3-Clause.

mod net;
mod pitch;
mod simd;

use net::{Net, FEATURES};
use pitch::Pitch;
use rustfft::num_complex::Complex32;
use rustfft::{Fft, FftPlanner};
use std::sync::{Arc, LazyLock};

/// Samples in one step.
pub const FRAME: usize = 480;
const WINDOW: usize = 2 * FRAME;
const BINS: usize = FRAME + 1;
const BANDS: usize = 22;
const CEPS_MEM: usize = 8;
const DELTAS: usize = 6;
const PITCH_BUF: usize = pitch::MAX_PERIOD + pitch::FRAME;
/// Where each band starts, in FFT bins: roughly the Bark scale up to 20 kHz.
const EDGES: [usize; BANDS] = [0, 4, 8, 12, 16, 20, 24, 28, 32, 40, 48, 56, 64, 80, 96, 112, 136, 160, 192, 240, 312, 400];

struct Tables {
    window: [f32; WINDOW],
    norm: f32,
    /// `dct[j * BANDS + i]` weighs input j in output i.
    dct: [f32; BANDS * BANDS],
    twiddle: [(f32, f32); FRAME],
    /// How far each bin is from its band's edge towards the next.
    slope: [f32; EDGES[BANDS - 1]],
    forward: Arc<dyn Fft<f32>>,
    inverse: Arc<dyn Fft<f32>>,
}

static TABLES: LazyLock<Tables> = LazyLock::new(|| {
    let pi = std::f64::consts::PI;
    let mut window = [0.0; WINDOW];
    for i in 0..FRAME {
        let sin = (0.5 * pi * (i as f64 + 0.5) / FRAME as f64).sin();
        window[i] = (0.5 * pi * sin * sin).sin() as f32;
        window[WINDOW - i - 1] = window[i];
    }
    let norm = 1.0 / window.iter().map(|x| x * x).sum::<f32>();
    let mut dct = [0.0; BANDS * BANDS];
    for i in 0..BANDS {
        for j in 0..BANDS {
            dct[i * BANDS + j] = ((i as f64 + 0.5) * j as f64 * pi / BANDS as f64).cos() as f32;
        }
        dct[i * BANDS] *= 0.5f32.sqrt();
    }
    let mut twiddle = [(0.0, 0.0); FRAME];
    for (k, t) in twiddle.iter_mut().enumerate() {
        let a = k as f64 * pi / FRAME as f64;
        *t = (a.sin() as f32, a.cos() as f32);
    }
    let mut slope = [0.0; EDGES[BANDS - 1]];
    for band in EDGES.windows(2) {
        for (j, s) in slope[band[0]..band[1]].iter_mut().enumerate() {
            *s = j as f32 / (band[1] - band[0]) as f32;
        }
    }
    let mut planner = FftPlanner::new();
    Tables { window, norm, dct, twiddle, slope, forward: planner.plan_fft_forward(FRAME), inverse: planner.plan_fft_inverse(FRAME) }
});

/// A real transform of `WINDOW` samples through a complex one of half the length.
struct RealFft {
    packed: [Complex32; FRAME],
    half: [Complex32; BINS],
    scratch: Vec<Complex32>,
}

impl RealFft {
    fn new() -> Self {
        let n = TABLES.forward.get_outofplace_scratch_len().max(TABLES.inverse.get_outofplace_scratch_len());
        let zero = Complex32::default();
        RealFft { packed: [zero; FRAME], half: [zero; BINS], scratch: vec![zero; n] }
    }

    fn forward(&mut self, input: &[f32; WINDOW], out: &mut [Complex32; BINS]) {
        for (c, s) in self.packed.iter_mut().zip(input.chunks_exact(2)) {
            *c = Complex32::new(s[0], s[1]);
        }
        TABLES.forward.process_outofplace_with_scratch(&mut self.packed, &mut self.half[..FRAME], &mut self.scratch);
        self.half[FRAME] = self.half[0];
        for (k, (&(sin, cos), out)) in TABLES.twiddle.iter().zip(out.iter_mut()).enumerate() {
            let (a, b) = (self.half[k], self.half[FRAME - k]);
            let re = 0.5 * ((a.re + b.re) + cos * (a.im + b.im) - sin * (a.re - b.re));
            let im = 0.5 * ((a.im - b.im) - sin * (a.im + b.im) - cos * (a.re - b.re));
            *out = Complex32::new(re, im);
        }
        out[FRAME] = Complex32::new(self.half[0].re - self.half[0].im, 0.0);
    }

    fn inverse(&mut self, input: &[Complex32; BINS], out: &mut [f32; WINDOW]) {
        for (k, (&(sin, cos), packed)) in TABLES.twiddle.iter().zip(self.packed.iter_mut()).enumerate() {
            let (a, b) = (input[k], input[FRAME - k]);
            let re = 0.5 * ((a.re + b.re) - cos * (a.im + b.im) - sin * (a.re - b.re));
            let im = 0.5 * ((a.im - b.im) + cos * (a.re - b.re) - sin * (a.im + b.im));
            *packed = Complex32::new(re, im);
        }
        TABLES.inverse.process_outofplace_with_scratch(&mut self.packed, &mut self.half[..FRAME], &mut self.scratch);
        for (s, c) in out.chunks_exact_mut(2).zip(&self.half) {
            s[0] = c.re;
            s[1] = c.im;
        }
    }
}

/// The correlation of two spectra, gathered into overlapping triangular bands.
fn band_corr(out: &mut [f32; BANDS], x: &[Complex32; BINS], p: &[Complex32; BINS]) {
    let slope = &TABLES.slope;
    out.fill(0.0);
    for i in 0..BANDS - 1 {
        let (from, to) = (EDGES[i], EDGES[i + 1]);
        let (mut low, mut high) = (out[i], 0.0);
        for ((x, p), frac) in x[from..to].iter().zip(&p[from..to]).zip(&slope[from..to]) {
            let corr = x.re * p.re + x.im * p.im;
            low += (1.0 - frac) * corr;
            high += frac * corr;
        }
        out[i] = low;
        out[i + 1] = high;
    }
    out[0] *= 2.0;
    out[BANDS - 1] *= 2.0;
}

/// Band values spread back over the bins.
fn interpolate(out: &mut [f32; BINS], bands: &[f32; BANDS]) {
    let slope = &TABLES.slope;
    out.fill(0.0);
    for i in 0..BANDS - 1 {
        let (from, to) = (EDGES[i], EDGES[i + 1]);
        for (o, frac) in out[from..to].iter_mut().zip(&slope[from..to]) {
            *o = (1.0 - frac) * bands[i] + frac * bands[i + 1];
        }
    }
}

fn dct(out: &mut [f32; BANDS], x: &[f32; BANDS]) {
    let mut sum = [0.0f32; BANDS];
    for (row, x) in TABLES.dct.chunks_exact(BANDS).zip(x) {
        for (s, w) in sum.iter_mut().zip(row) {
            *s += x * w;
        }
    }
    for (o, s) in out.iter_mut().zip(sum) {
        *o = (s as f64 * (2.0 / BANDS as f64).sqrt()) as f32;
    }
}

/// The second-order high-pass ahead of everything else, kept in doubles.
fn high_pass(out: &mut [f32], mem: &mut [f32; 2], input: &[f32]) {
    let (a0, a1) = (-1.99599f32 as f64, 0.99600f32 as f64);
    let (b0, b1) = (-2.0f64, 1.0f64);
    for (&x, y) in input.iter().zip(out) {
        let x = x as f64;
        let v = x + mem[0] as f64;
        mem[0] = (mem[1] as f64 + (b0 * x - a0 * v)) as f32;
        mem[1] = (b1 * x - a1 * v) as f32;
        *y = v as f32;
    }
}

pub struct Denoiser {
    net: Net,
    pitch: Pitch,
    fft: RealFft,
    input: [f32; PITCH_BUF],
    high_pass: [f32; 2],
    /// The second half of the last synthesis window, still to be added in.
    overlap: [f32; FRAME],
    /// The last few cepstra, `newest` the next to be overwritten.
    cepstra: [[f32; BANDS]; CEPS_MEM],
    newest: usize,
    last_gains: [f32; BANDS],
    window: [f32; WINDOW],
    /// Spectrum of the current window, and of the one a pitch period earlier.
    x: [Complex32; BINS],
    p: [Complex32; BINS],
    ex: [f32; BANDS],
    ep: [f32; BANDS],
    corr: [f32; BANDS],
    features: [f32; FEATURES],
}

impl Denoiser {
    pub fn new() -> Box<Self> {
        let zero = [Complex32::default(); BINS];
        Box::new(Denoiser {
            net: Net::new(),
            pitch: Pitch::new(),
            fft: RealFft::new(),
            input: [0.0; PITCH_BUF],
            high_pass: [0.0; 2],
            overlap: [0.0; FRAME],
            cepstra: [[0.0; BANDS]; CEPS_MEM],
            newest: 0,
            last_gains: [0.0; BANDS],
            window: [0.0; WINDOW],
            x: zero,
            p: zero,
            ex: [0.0; BANDS],
            ep: [0.0; BANDS],
            corr: [0.0; BANDS],
            features: [0.0; FEATURES],
        })
    }

    /// Takes a step of sound, in 16-bit range, and returns how much like speech it is.
    /// `clean` receives the step before it with the noise taken out; without it only
    /// the score is worked out.
    pub fn process(&mut self, input: &[f32; FRAME], clean: Option<&mut [f32; FRAME]>) -> f32 {
        self.input.copy_within(FRAME.., 0);
        high_pass(&mut self.input[PITCH_BUF - FRAME..], &mut self.high_pass, input);
        let mut voice = 0.0;
        let silent = self.analyse();
        let Some(clean) = clean else {
            if !silent {
                voice = self.net.run(&self.features, None);
            }
            self.overlap.fill(0.0);
            return voice;
        };
        if !silent {
            let mut gains = [0.0; BANDS];
            voice = self.net.run(&self.features, Some(&mut gains));
            self.pitch_filter(&gains);
            for (g, last) in gains.iter_mut().zip(&mut self.last_gains) {
                *g = g.max(0.6 * *last);
                *last = *g;
            }
            let mut per_bin = [1.0; BINS];
            interpolate(&mut per_bin, &gains);
            for (x, g) in self.x.iter_mut().zip(per_bin) {
                *x *= g;
            }
        }
        self.fft.inverse(&self.x, &mut self.window);
        for (s, w) in self.window.iter_mut().zip(&TABLES.window) {
            *s *= w;
        }
        for (i, o) in clean.iter_mut().enumerate() {
            *o = self.window[i] + self.overlap[i];
        }
        self.overlap.copy_from_slice(&self.window[FRAME..]);
        voice
    }

    /// Fills `x` and `ex` (or `p` and `ep`) from the window ending `lag` samples back.
    fn transform(&mut self, lag: usize, delayed: bool) {
        let from = PITCH_BUF - WINDOW - lag;
        for ((o, s), w) in self.window.iter_mut().zip(&self.input[from..from + WINDOW]).zip(&TABLES.window) {
            *o = s * w;
        }
        let (spectrum, energy) = if delayed { (&mut self.p, &mut self.ep) } else { (&mut self.x, &mut self.ex) };
        self.fft.forward(&self.window, spectrum);
        for c in spectrum.iter_mut() {
            *c *= TABLES.norm;
        }
        band_corr(energy, spectrum, spectrum);
    }

    /// Works out the network's inputs. True for a frame with next to nothing in it.
    fn analyse(&mut self) -> bool {
        self.transform(0, false);
        let lag = self.pitch.find(&self.input);
        self.transform(lag, true);
        band_corr(&mut self.corr, &self.x, &self.p);
        for ((c, ex), ep) in self.corr.iter_mut().zip(&self.ex).zip(&self.ep) {
            *c /= (0.001 + ex * ep).sqrt();
        }

        let mut pitch_ceps = [0.0; BANDS];
        dct(&mut pitch_ceps, &self.corr);
        self.features[BANDS + 2 * DELTAS..BANDS + 3 * DELTAS].copy_from_slice(&pitch_ceps[..DELTAS]);
        self.features[BANDS + 2 * DELTAS] -= 1.3;
        self.features[BANDS + 2 * DELTAS + 1] -= 0.9;
        self.features[BANDS + 3 * DELTAS] = 0.01 * (lag as f32 - 300.0);

        let mut log_energy = [0.0; BANDS];
        let (mut max, mut follow, mut total) = (-2.0f32, -2.0f32, 0.0);
        for (l, e) in log_energy.iter_mut().zip(&self.ex) {
            *l = (1e-2 + e).log10().max(max - 7.0).max(follow - 1.5);
            max = max.max(*l);
            follow = (follow - 1.5).max(*l);
            total += e;
        }
        // Nothing there: leave the history alone.
        if total < 0.04 {
            self.features.fill(0.0);
            return true;
        }
        let mut ceps = [0.0; BANDS];
        dct(&mut ceps, &log_energy);
        ceps[0] -= 12.0;
        ceps[1] -= 4.0;
        self.features[..BANDS].copy_from_slice(&ceps);
        let (now, one, two) = (self.newest, (self.newest + CEPS_MEM - 1) % CEPS_MEM, (self.newest + CEPS_MEM - 2) % CEPS_MEM);
        self.cepstra[now] = ceps;
        self.newest = (self.newest + 1) % CEPS_MEM;
        for i in 0..DELTAS {
            let (a, b, c) = (self.cepstra[now][i], self.cepstra[one][i], self.cepstra[two][i]);
            self.features[i] = a + b + c;
            self.features[BANDS + i] = a - c;
            self.features[BANDS + DELTAS + i] = a - 2.0 * b + c;
        }

        // How much the spectrum has been changing: each cepstrum's nearest neighbour.
        let mut variability = 0.0;
        for (i, a) in self.cepstra.iter().enumerate() {
            let mut distance = [0.0f32; CEPS_MEM];
            for (k, a) in a.iter().enumerate() {
                for (d, b) in distance.iter_mut().zip(&self.cepstra) {
                    let gap = a - b[k];
                    *d += gap * gap;
                }
            }
            distance[i] = 1e15;
            variability += distance.into_iter().fold(1e15, f32::min);
        }
        self.features[BANDS + 3 * DELTAS + 1] = variability / CEPS_MEM as f32 - 2.1;
        false
    }

    /// Reinforces the harmonics of the voice from a period earlier, in bands where the
    /// network wants less than the two have in common.
    fn pitch_filter(&mut self, gains: &[f32; BANDS]) {
        let mut r = [0.0f32; BANDS];
        for i in 0..BANDS {
            let (c, g) = (self.corr[i], gains[i]);
            r[i] = if c > g {
                1.0
            } else {
                let (c, g) = (c * c, g * g);
                c * (1.0 - g) / (0.001 + g * (1.0 - c))
            };
            r[i] = r[i].clamp(0.0, 1.0).sqrt();
            r[i] *= (self.ex[i] / (1e-8 + self.ep[i])).sqrt();
        }
        let mut per_bin = [0.0; BINS];
        interpolate(&mut per_bin, &r);
        for ((x, p), w) in self.x.iter_mut().zip(&self.p).zip(per_bin) {
            *x += w * p;
        }
        let mut now = [0.0; BANDS];
        band_corr(&mut now, &self.x, &self.x);
        for i in 0..BANDS {
            r[i] = (self.ex[i] / (1e-8 + now[i])).sqrt();
        }
        interpolate(&mut per_bin, &r);
        for (x, w) in self.x.iter_mut().zip(per_bin) {
            *x *= w;
        }
    }
}

#[cfg(test)]
mod tests;

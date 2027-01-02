//! The log-mel spectrogram, computed as whisper.cpp computes it so the network hears the same.

use crate::file::Filters;

pub const SAMPLE_RATE: usize = 16_000;
const FFT: usize = 400;
pub const HOP: usize = 160;
const CHUNK: usize = 30 * SAMPLE_RATE;
/// The size the halving stops at, where a direct transform takes over.
const LEAF: usize = 25;

pub struct Mel {
    pub n_mel: usize,
    /// Frames, including the 30 s of silence padded on.
    pub frames: usize,
    /// Frames that hold the audio itself.
    pub audio_frames: usize,
    /// `[n_mel][frames]`.
    pub data: Vec<f32>,
}

struct Tables {
    sin: [f32; FFT],
    cos: [f32; FFT],
    hann: [f32; FFT],
}

fn tables() -> &'static Tables {
    static TABLES: std::sync::OnceLock<Tables> = std::sync::OnceLock::new();
    TABLES.get_or_init(|| {
        let mut t = Tables { sin: [0.0; FFT], cos: [0.0; FFT], hann: [0.0; FFT] };
        for i in 0..FFT {
            let theta = (std::f64::consts::TAU * i as f64 / FFT as f64) as f32;
            t.sin[i] = theta.sin();
            t.cos[i] = theta.cos();
            let phase = (std::f64::consts::TAU * i as f64 / FFT as f64) as f32;
            t.hann[i] = (0.5 * (1.0 - f64::from(phase.cos()))) as f32;
        }
        t
    })
}

/// The 25-point transform of real input.
fn leaf(t: &Tables, input: &[f32; LEAF], out: &mut [f32]) {
    let mut re = [0f32; LEAF];
    let mut im = [0f32; LEAF];
    for (n, &x) in input.iter().enumerate() {
        for k in 0..LEAF {
            let at = k * n * (FFT / LEAF) % FFT;
            re[k] += x * t.cos[at];
            im[k] -= x * t.sin[at];
        }
    }
    for k in 0..LEAF {
        out[2 * k] = re[k];
        out[2 * k + 1] = im[k];
    }
}

/// Complex transform of `N` real values, `N` being 25 times a power of two.
fn fft(t: &Tables, input: &[f32], out: &mut [f32]) {
    let n = input.len();
    if n == LEAF {
        return leaf(t, input.try_into().expect("a leaf"), out);
    }
    let half = n / 2;
    let (mut even, mut odd) = ([0f32; FFT / 2], [0f32; FFT / 2]);
    for i in 0..half {
        even[i] = input[2 * i];
        odd[i] = input[2 * i + 1];
    }
    let (mut a, mut b) = ([0f32; FFT], [0f32; FFT]);
    fft(t, &even[..half], &mut a[..n]);
    fft(t, &odd[..half], &mut b[..n]);
    let step = FFT / n;
    for k in 0..half {
        let (re, im) = (t.cos[k * step], -t.sin[k * step]);
        let (bre, bim) = (b[2 * k], b[2 * k + 1]);
        out[2 * k] = a[2 * k] + re * bre - im * bim;
        out[2 * k + 1] = a[2 * k + 1] + re * bim + im * bre;
        out[2 * (k + half)] = a[2 * k] - re * bre + im * bim;
        out[2 * (k + half) + 1] = a[2 * k + 1] - re * bim - im * bre;
    }
}

pub fn spectrogram(samples: &[f32], filters: &Filters, threads: usize) -> Mel {
    let pad = FFT / 2;
    let n = samples.len();
    let mut padded = vec![0f32; n + CHUNK + 2 * pad];
    padded[pad..pad + n].copy_from_slice(samples);
    let reflect = pad.min(n.saturating_sub(1));
    for i in 0..reflect {
        padded[pad - 1 - i] = samples[1 + i];
    }

    let n_mel = filters.n_mel;
    let frames = (padded.len() - FFT) / HOP;
    let audio_frames = (1 + (n as i64 + pad as i64 - FFT as i64) / HOP as i64).max(0) as usize;
    let n_fft = filters.n_fft.min(1 + FFT / 2);

    // Each filter's nonzero span, in groups of four from its start, as the sums are made.
    let spans: Vec<(usize, usize)> = filters
        .data
        .chunks_exact(filters.n_fft)
        .map(|f| {
            let first = f.iter().position(|&w| w != 0.0).unwrap_or(0);
            let end = f.iter().rposition(|&w| w != 0.0).map_or(0, |i| i + 1);
            (first & !3, end.min(n_fft))
        })
        .collect();

    // Frames past the audio are silence: computing them would only give the floor.
    let heard = ((n + pad) / HOP + 1).min(frames);
    let quiet = 1e-10f64.log10() as f32;
    let mut columns = vec![quiet; frames * n_mel];
    let t = tables();
    let threads = if heard < 64 { 1 } else { threads.max(1) };
    let per = heard.div_ceil(threads).max(1);
    let one = |first: usize, chunk: &mut [f32]| {
        let mut input = [0f32; FFT];
        let mut out = [0f32; 2 * FFT];
        for (i, column) in chunk.chunks_exact_mut(n_mel).enumerate() {
            let from = (first + i) * HOP;
            let have = FFT.min(n + pad - from.min(n + pad));
            for j in 0..have {
                input[j] = t.hann[j] * padded[from + j];
            }
            input[have..].fill(0.0);
            fft(t, &input, &mut out);
            for j in 0..n_fft {
                out[j] = out[2 * j] * out[2 * j] + out[2 * j + 1] * out[2 * j + 1];
            }
            for (m, slot) in column.iter_mut().enumerate() {
                let (start, end) = spans[m];
                let weights = &filters.data[m * filters.n_fft..][..filters.n_fft];
                let mut sum = 0f64;
                let mut k = start;
                while k + 3 < n_fft && k < end {
                    sum += f64::from(out[k] * weights[k] + out[k + 1] * weights[k + 1] + out[k + 2] * weights[k + 2] + out[k + 3] * weights[k + 3]);
                    k += 4;
                }
                for k in k.max(n_fft & !3)..end {
                    sum += f64::from(out[k] * weights[k]);
                }
                *slot = sum.max(1e-10).log10() as f32;
            }
        }
    };
    let audible = &mut columns[..heard * n_mel];
    if threads == 1 {
        one(0, audible);
    } else {
        let chunks: Vec<_> = audible.chunks_mut(per * n_mel).map(std::sync::Mutex::new).collect();
        vector_ai::pool::shared().run(chunks.len(), |i| one(i * per, &mut chunks[i].lock().unwrap_or_else(|e| e.into_inner())));
    }

    let mut data = vec![0f32; frames * n_mel];
    for (f, column) in columns.chunks_exact(n_mel).enumerate() {
        for (m, &v) in column.iter().enumerate() {
            data[m * frames + f] = v;
        }
    }
    let floor = data.iter().copied().fold(f32::NEG_INFINITY, f32::max) as f64 - 8.0;
    for v in &mut data {
        let x = if f64::from(*v) < floor { floor as f32 } else { *v };
        *v = ((f64::from(x) + 4.0) / 4.0) as f32;
    }
    Mel { n_mel, frames, audio_frames, data }
}

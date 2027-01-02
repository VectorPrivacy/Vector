//! The network on the processor: the encoder, the decoder and its attention caches.

use std::sync::{Arc, Mutex};

use vector_ai::gemm::{self, Isa, Panels};
use vector_ai::q4::{half, to_half};

use vector_ai::math::{add, add_rows, axpy_half, dot_half, gelu, layer_norm, softmax, to_halves};
use crate::model::{Attention, Linear, Mlp, Model, Norm};
use crate::net::{Cells, Token};
use crate::weights::{Scratch, Weight};

struct LayerCache {
    k: Vec<u16>,
    v: Vec<u16>,
}

struct SelfCache {
    cells: Cells,
    layers: Vec<LayerCache>,
}

/// What the encoder leaves for one decoder layer: `k` as `[head][dim][frame]`, `v` as
/// `[head][frame][dim]`.
struct Cross {
    k: Vec<u16>,
    v: Vec<u16>,
}

/// One head's room for self-attention over the audio.
struct HeadScratch {
    keys: Panels,
    values: Panels,
    scores: Vec<f32>,
}

impl Default for HeadScratch {
    fn default() -> HeadScratch {
        HeadScratch { keys: Panels::empty(), values: Panels::empty(), scores: Vec::new() }
    }
}

#[derive(Default)]
struct Buffers {
    q: Vec<f32>,
    k: Vec<f32>,
    v: Vec<f32>,
    attended: Vec<f32>,
    h: Vec<f32>,
    up: Vec<f32>,
    out: Vec<f32>,
    weights: Scratch,
    heads: Vec<Mutex<HeadScratch>>,
}

pub struct Cpu {
    model: Arc<Model<Weight>>,
    pub threads: usize,
    cache: SelfCache,
    cross: Vec<Cross>,
    /// Frames the last encode covered.
    frames: usize,
    buffers: Buffers,
    encoded: Vec<f32>,
    /// Cross-attention weights of the alignment heads, `[head][token][frame]`.
    pub alignment: Vec<Vec<f32>>,
}

fn resize(v: &mut Vec<f32>, len: usize) -> &mut [f32] {
    v.resize(len, 0.0);
    v
}

impl Buffers {
    /// `out[m][w.rows] = x · wᵀ + bias`.
    fn linear(linear: &Linear<Weight>, x: &[f32], m: usize, out: &mut Vec<f32>, threads: usize, scratch: &mut Scratch) {
        let rows = linear.weight.rows();
        linear.weight.mul(x, m, resize(out, m * rows), threads, scratch);
        add_rows(out, &linear.bias);
    }

    fn normed(&mut self, norm: &Norm, x: &[f32]) {
        self.h.clear();
        self.h.extend_from_slice(x);
        layer_norm(&mut self.h, &norm.gain, &norm.bias);
    }

    /// `q`, `k` and `v` from `x`, normed first.
    fn project(&mut self, attn: &Attention<Weight>, x: &[f32], m: usize, threads: usize) {
        self.normed(&attn.norm, x);
        Self::linear(&attn.q, &self.h, m, &mut self.q, threads, &mut self.weights);
        let n = attn.k.rows();
        attn.k.mul(&self.h, m, resize(&mut self.k, m * n), threads, &mut self.weights);
        Self::linear(&attn.v, &self.h, m, &mut self.v, threads, &mut self.weights);
    }

    /// Adds `attn`'s output projection of `self.attended` to `x`.
    fn finish(&mut self, attn: &Attention<Weight>, x: &mut [f32], m: usize, threads: usize) {
        Self::linear(&attn.out, &self.attended, m, &mut self.out, threads, &mut self.weights);
        add(x, &self.out);
    }

    fn feed_forward(&mut self, mlp: &Mlp<Weight>, x: &mut [f32], m: usize, threads: usize) {
        self.normed(&mlp.norm, x);
        Self::linear(&mlp.up, &self.h, m, &mut self.up, threads, &mut self.weights);
        gelu(&mut self.up);
        Self::linear(&mlp.down, &self.up, m, &mut self.out, threads, &mut self.weights);
        add(x, &self.out);
    }
}

/// Lets jobs write disjoint parts of one buffer.
struct Shared<T>(*mut T);
// SAFETY: every use writes its own part.
unsafe impl<T> Sync for Shared<T> {}
unsafe impl<T> Send for Shared<T> {}

impl<T> Shared<T> {
    fn at(&self, offset: usize) -> *mut T {
        // SAFETY: callers stay inside the buffer.
        unsafe { self.0.add(offset) }
    }
}

/// Runs `f(part)` for `parts` parts, on the pool when `work` is worth handing out.
fn split(parts: usize, threads: usize, work: usize, f: impl Fn(usize, usize) + Sync) {
    let jobs = if work < 1 << 20 { 1 } else { threads.min(parts).max(1) };
    let run = |job: usize| (parts * job / jobs..parts * (job + 1) / jobs).for_each(|part| f(job, part));
    if jobs == 1 {
        run(0);
    } else {
        vector_ai::pool::shared().run(jobs, run);
    }
}

impl Cpu {
    pub fn new(model: Arc<Model<Weight>>) -> Cpu {
        let layers = (0..model.hparams.n_text_layer).map(|_| LayerCache { k: Vec::new(), v: Vec::new() }).collect();
        let cross = (0..model.hparams.n_text_layer).map(|_| Cross { k: Vec::new(), v: Vec::new() }).collect();
        Cpu {
            model,
            threads: 4,
            cache: SelfCache { cells: Cells::default(), layers },
            cross,
            frames: 0,
            buffers: Buffers::default(),
            encoded: Vec::new(),
            alignment: Vec::new(),
        }
    }

    /// Encodes `n_ctx` frames from `mel`, `[n_mels][2 * n_ctx]`.
    pub fn encode(&mut self, mel: &[f32], n_ctx: usize, stop: &dyn Fn() -> bool) -> Result<(), crate::Error> {
        let model = self.model.clone();
        let (n, mels, threads) = (model.hparams.n_audio_state, model.hparams.n_mels, self.threads);
        let b = &mut self.buffers;
        let t = 2 * n_ctx;
        assert!(mel.len() == mels * t && n_ctx <= model.hparams.n_audio_ctx);

        // The convolutions as matrix products over each output's three input columns.
        let columns = conv_columns(mel, mels, t);
        let mut first = Vec::new();
        Buffers::linear(&model.conv[0], &columns, t, &mut first, threads, &mut b.weights);
        gelu(&mut first);
        let mut halves = vec![0; first.len()];
        to_halves(&first, &mut halves);

        let mut columns = vec![0.0; n_ctx * n * 3];
        for (ti, row) in columns.chunks_exact_mut(n * 3).enumerate() {
            for k in 0..3 {
                let Some(at) = (2 * ti + k).checked_sub(1).filter(|&at| at < t) else { continue };
                for c in 0..n {
                    row[c * 3 + k] = half(halves[at * n + c]);
                }
            }
        }
        let mut x = std::mem::take(&mut self.encoded);
        Buffers::linear(&model.conv[1], &columns, n_ctx, &mut x, threads, &mut b.weights);
        gelu(&mut x);
        add(&mut x, &model.audio_positions[..n_ctx * n]);

        self.frames = 0;
        for layer in &model.encoder {
            if stop() {
                self.encoded = x;
                return Err(crate::Error::Aborted);
            }
            b.project(&layer.attn, &x, n_ctx, threads);
            attend_audio(b, n_ctx, n, model.hparams.n_audio_head, threads);
            b.finish(&layer.attn, &mut x, n_ctx, threads);
            b.feed_forward(&layer.mlp, &mut x, n_ctx, threads);
        }
        layer_norm(&mut x, &model.encoder_norm.gain, &model.encoder_norm.bias);

        let heads = model.hparams.n_text_head;
        let d = n / heads;
        for (layer, cross) in model.decoder.iter().zip(&mut self.cross) {
            layer.cross.k.mul(&x, n_ctx, resize(&mut b.k, n_ctx * n), threads, &mut b.weights);
            Buffers::linear(&layer.cross.v, &x, n_ctx, &mut b.v, threads, &mut b.weights);
            cross.k.resize(n_ctx * n, 0);
            cross.v.resize(n_ctx * n, 0);
            let mut column = vec![0.0; n_ctx];
            for h in 0..heads {
                for dim in 0..d {
                    for (f, slot) in column.iter_mut().enumerate() {
                        *slot = b.k[f * n + h * d + dim];
                    }
                    to_halves(&column, &mut cross.k[(h * d + dim) * n_ctx..][..n_ctx]);
                }
                for f in 0..n_ctx {
                    to_halves(&b.v[f * n + h * d..][..d], &mut cross.v[(h * n_ctx + f) * d..][..d]);
                }
            }
        }
        self.encoded = x;
        self.frames = n_ctx;
        Ok(())
    }

    /// Frames of the last encode.
    pub fn frames(&self) -> usize {
        self.frames
    }

    pub fn cells(&mut self) -> &mut Cells {
        &mut self.cache.cells
    }

    /// Room for `sequences` sequences of a transcript, forgetting what was cached.
    pub fn reset_cache(&mut self, sequences: usize) {
        self.cache.cells.reset(self.model.hparams.n_text_ctx, sequences);
    }

    /// Runs `tokens` through the decoder, writing the scores of each output token's successor to
    /// `logits`. With `align` it records the alignment heads' attention and stops at the last of
    /// them, scoring nothing.
    pub fn decode(
        &mut self,
        tokens: &[Token],
        logits: &mut Vec<f32>,
        align: Option<&[(usize, usize)]>,
        stop: &dyn Fn() -> bool,
    ) -> Result<(), crate::Error> {
        let model = self.model.clone();
        let hp = model.hparams;
        let (n, heads, m, threads) = (hp.n_text_state, hp.n_text_head, tokens.len(), self.threads);
        let d = n / heads;
        let start = self.cache.cells.place(tokens).ok_or(crate::Error::Cache)?;
        let used = self.cache.cells.used();

        let mut x = vec![0.0; m * n];
        for (row, t) in x.chunks_exact_mut(n).zip(tokens) {
            if t.id as usize >= hp.n_vocab || t.pos as usize >= hp.n_text_ctx {
                return Err(crate::Error::Cache);
            }
            model.token_embedding.row_into(t.id as usize, row);
            add(row, &model.text_positions[t.pos as usize * n..][..n]);
        }

        self.alignment.clear();
        let deepest = align.and_then(|heads| heads.iter().map(|&(l, _)| l).filter(|&l| l < hp.n_text_layer).max());
        let frames = self.frames;
        let scale = 1.0 / (d as f32).sqrt();
        let b = &mut self.buffers;
        for (il, (layer, cache)) in model.decoder.iter().zip(&mut self.cache.layers).enumerate() {
            if stop() {
                return Err(crate::Error::Aborted);
            }
            b.project(&layer.attn, &x, m, threads);
            let room = self.cache.cells.all().len() * n;
            if cache.k.len() < room {
                cache.k.resize(room, 0);
                cache.v.resize(room, 0);
            }
            to_halves(&b.k, &mut cache.k[start * n..][..m * n]);
            to_halves(&b.v, &mut cache.v[start * n..][..m * n]);

            b.attended.clear();
            b.attended.resize(m * n, 0.0);
            let out = Shared(b.attended.as_mut_ptr());
            let (q, cells) = (&b.q, self.cache.cells.all());
            split(m * heads, threads, m * heads * used * d * 2, |_, part| {
                let (j, h) = (part / heads, part % heads);
                let t = tokens[j];
                let q = &q[j * n + h * d..][..d];
                                let mut scores = vec![f32::NEG_INFINITY; used];
                for (i, (score, cell)) in scores.iter_mut().zip(cells).enumerate() {
                    if cell.sees(&t) {
                        *score = dot_half(q, &cache.k[i * n + h * d..][..d]);
                    }
                }
                softmax(&mut scores, scale);
                // SAFETY: token `j`'s head `h` is this job's alone.
                let out = unsafe { std::slice::from_raw_parts_mut(out.at(j * n + h * d), d) };
                for (i, &s) in scores.iter().enumerate() {
                    if s != 0.0 {
                        axpy_half(out, s, &cache.v[i * n + h * d..][..d]);
                    }
                }
            });
            b.finish(&layer.attn, &mut x, m, threads);

            b.normed(&layer.cross.norm, &x);
            Buffers::linear(&layer.cross.q, &b.h, m, &mut b.q, threads, &mut b.weights);
            let aligned: Vec<usize> = align.into_iter().flatten().filter(|&&(l, _)| l == il).map(|&(_, h)| h).collect();
            let first = self.alignment.len();
            self.alignment.extend(aligned.iter().map(|_| vec![0.0; m * frames]));
            let records: Vec<Shared<f32>> = self.alignment[first..].iter_mut().map(|v| Shared(v.as_mut_ptr())).collect();
            b.attended.fill(0.0);
            let out = Shared(b.attended.as_mut_ptr());
            let (q, cross) = (&b.q, &self.cross[il]);
            split(m * heads, threads, m * heads * frames * d * 2, |_, part| {
                let (j, h) = (part / heads, part % heads);
                let q = &q[j * n + h * d..][..d];
                let mut scores = vec![0.0; frames];
                for (dim, &q) in q.iter().enumerate() {
                    axpy_half(&mut scores, q, &cross.k[(h * d + dim) * frames..][..frames]);
                }
                softmax(&mut scores, scale);
                for (record, &head) in records.iter().zip(&aligned) {
                    if head == h {
                        // SAFETY: head `h`'s row for token `j` is this job's alone.
                        unsafe { std::ptr::copy_nonoverlapping(scores.as_ptr(), record.at(j * frames), frames) };
                    }
                }
                // SAFETY: token `j`'s head `h` is this job's alone.
                let out = unsafe { std::slice::from_raw_parts_mut(out.at(j * n + h * d), d) };
                let values = &cross.v[h * frames * d..][..frames * d];
                for (&s, v) in scores.iter().zip(values.chunks_exact(d)) {
                    if s > 1e-9 {
                        axpy_half(out, s, v);
                    }
                }
            });
            if deepest == Some(il) {
                logits.clear();
                return Ok(());
            }
            b.finish(&layer.cross, &mut x, m, threads);
            b.feed_forward(&layer.mlp, &mut x, m, threads);
        }

        b.h.clear();
        for (row, t) in x.chunks_exact(n).zip(tokens) {
            if t.output {
                b.h.extend_from_slice(row);
            }
        }
        let outputs = b.h.len() / n;
        layer_norm(&mut b.h, &model.decoder_norm.gain, &model.decoder_norm.bias);
        model.token_embedding.mul(&b.h, outputs, resize(logits, outputs * hp.n_vocab), threads, &mut b.weights);
        Ok(())
    }
}

/// The first convolution's input, `[frame][band][3]` from `[band][frame]`: each output's three
/// input columns, rounded to half floats as whisper.cpp feeds them.
pub fn conv_columns(mel: &[f32], mels: usize, t: usize) -> Vec<f32> {
    let mut columns = vec![0.0; t * mels * 3];
    for (ti, row) in columns.chunks_exact_mut(mels * 3).enumerate() {
        for c in 0..mels {
            for k in 0..3 {
                let at = (ti + k).checked_sub(1).filter(|&at| at < t);
                row[c * 3 + k] = at.map_or(0.0, |at| half(to_half(mel[c * t + at])));
            }
        }
    }
    columns
}

/// Queries scored together.
const QUERIES: usize = 16;

/// Self-attention over the audio: every frame against every other, a head a job.
fn attend_audio(b: &mut Buffers, frames: usize, n: usize, heads: usize, threads: usize) {
    let d = n / heads;
    b.attended.clear();
    b.attended.resize(frames * n, 0.0);
    let jobs = threads.min(heads).max(1);
    if b.heads.len() < jobs {
        b.heads.resize_with(jobs, Default::default);
    }
    let out = Shared(b.attended.as_mut_ptr());
    let (q, k, v, scratch) = (&b.q, &b.k, &b.v, &b.heads);
    let isa = Isa::best();
    let scale = 1.0 / (d as f32).sqrt();
    split(heads, jobs, frames * frames * n, |job, h| {
        let s = &mut *scratch[job].lock().unwrap_or_else(|e| e.into_inner());
        s.keys.refill(frames, d, |f, dim| k[f * n + h * d + dim]);
        s.values.refill(d, frames, |dim, f| v[f * n + h * d + dim]);
        s.scores.resize(QUERIES * frames, 0.0);
        // A few queries at a time, so their scores stay in cache.
        for first in (0..frames).step_by(QUERIES) {
            let count = QUERIES.min(frames - first);
            // SAFETY: `q` holds `frames` rows `n` apart, `scores` is `count` rows of `frames`,
            // and head `h`'s columns of `out` are this job's alone.
            unsafe {
                let queries = q.as_ptr().add(first * n + h * d);
                gemm::mul_raw(isa, s.scores.as_mut_ptr(), frames, queries, n, 0..count, &s.keys, 0..s.keys.panels());
                for row in s.scores.chunks_exact_mut(frames).take(count) {
                    softmax(row, scale);
                }
                let to = out.at(first * n + h * d);
                gemm::mul_raw(isa, to, n, s.scores.as_ptr(), frames, 0..count, &s.values, 0..s.values.panels());
            }
        }
    });
}

//! The encoder and decoder as dispatches: the same steps as the processor's, with the caches and
//! every activation staying on the card.

use vector_ai::gpu::Products;
use std::sync::Arc;

use wgpu::{Buffer, BufferUsages};

use super::run::{Format, Numbers, Op, Queue};
use super::shaders::{BLOCK_M, BLOCK_N, KEYS, TILE_M, TILE_N};
use super::weights::{AttentionBiases, Loaded, MlpBiases, Scale, Weight};
use crate::Error;
use crate::cpu::conv_columns;
use crate::model::{Attention, Mlp};
use crate::net::{Cells, Token};

/// The buffers one state works in.
struct Room {
    /// A convolution's input columns.
    input: Buffer,
    /// The first convolution's output.
    first: Buffer,
    x: Buffer,
    h: Buffer,
    q: Buffer,
    k: Buffer,
    v: Buffer,
    attended: Buffer,
    out: Buffer,
    up: Buffer,
    halves: Buffer,
    weights: Buffer,
    scores: Buffer,
    /// Token ids and positions of a decode.
    ids: Buffer,
    /// The cache's cells and a decode's tokens, for attention to tell what each sees.
    meta: Buffer,
    logits: Buffer,
    cross_k: Vec<Buffer>,
    cross_v: Vec<Buffer>,
    cache_k: Vec<Buffer>,
    cache_v: Vec<Buffer>,
    /// Cache slots `cache_k` and `cache_v` have room for.
    cached: usize,
    staging: Buffer,
}

/// Rows of slack after a matrix, which Metal's tiles may read past its end.
const SLACK: usize = 64;

/// Rows from which a product is worth tiling.
const TILED: usize = 16;

/// Queries over the audio whose scores are held at once.
const QUERY_CHUNK: usize = 128;

pub struct Engine {
    loaded: Arc<Loaded>,
    queue: Queue,
    room: Room,
    cells: Cells,
    frames: usize,
    answer: Vec<u8>,
    pub alignment: Vec<Vec<f32>>,
}

fn buffer(loaded: &Loaded, values: usize) -> Buffer {
    loaded.gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 4 * values.max(4) as u64,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn staging(loaded: &Loaded, bytes: u64) -> Buffer {
    loaded.gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: bytes,
        usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Room {
    fn new(loaded: &Loaded) -> Room {
        let hp = loaded.model.hparams;
        let (n, frames) = (hp.n_audio_state, hp.n_audio_ctx);
        let rows = frames.max(hp.n_text_ctx);
        let wide = || buffer(loaded, (rows + SLACK) * n);
        let layers = |values: usize| (0..hp.n_text_layer).map(|_| buffer(loaded, values)).collect::<Vec<_>>();
        Room {
            input: buffer(loaded, ((2 * frames + SLACK) * hp.n_mels * 3).max((frames + SLACK) * n * 3)),
            first: buffer(loaded, (2 * frames + SLACK) * n),
            x: wide(),
            h: wide(),
            q: wide(),
            k: wide(),
            v: wide(),
            attended: wide(),
            out: wide(),
            up: buffer(loaded, (rows + SLACK) * n * 4),
            halves: buffer(loaded, (rows + SLACK) * n * 2),
            weights: buffer(loaded, n * n * 2),
            scores: buffer(loaded, hp.n_audio_head * QUERY_CHUNK * frames),
            ids: buffer(loaded, 2 * hp.n_text_ctx),
            meta: buffer(loaded, 4),
            logits: buffer(loaded, hp.n_vocab),
            cross_k: layers(frames * n / 2),
            cross_v: layers(frames * n / 2),
            cache_k: Vec::new(),
            cache_v: Vec::new(),
            cached: 0,
            staging: staging(loaded, 4 * hp.n_vocab as u64),
        }
    }
}

/// Where attention's keys come from.
#[derive(Clone, Copy)]
enum Keys<'a> {
    /// `f32` rows, all seen.
    Audio { k: &'a Buffer, v: &'a Buffer },
    /// Packed halves, all seen.
    Cross { k: &'a Buffer, v: &'a Buffer },
    /// Packed halves, seen as `meta` says from `queries` on.
    Cached { k: &'a Buffer, v: &'a Buffer, meta: &'a Buffer, queries: usize },
}

/// Alignment heads whose scores are copied out: which head, and where its rows go.
struct Record<'a> {
    heads: &'a [(usize, u64)],
    to: &'a Buffer,
}

/// What follows a product.
#[derive(Clone, Copy)]
enum Then<'a> {
    Keep,
    Gelu,
    /// Add the result to these rows; `out` is then only a way there.
    AddTo(&'a Buffer),
    /// Round the result to half floats, from row `at` of `to`.
    Halves { to: &'a Buffer, at: usize },
}

/// The dispatches of the network's steps.
struct Steps<'a> {
    queue: &'a mut Queue,
    /// Room for a product's input as half floats.
    halves: &'a Buffer,
    /// Room for a product's weights as half floats.
    weights: &'a Buffer,
}

impl Steps<'_> {
    /// `out[b + i][rows] = x[a + i][cols] · wᵀ`, plus `bias`.
    #[allow(clippy::too_many_arguments)]
    fn mul(&mut self, w: &Weight, rows: usize, cols: usize, x: &Buffer, bias: Option<&Buffer>, out: &Buffer, m: usize) {
        // The vocabulary's logits: rows enough for a thread each, with nothing to add.
        if !self.queue.has_metal() && m < TILED && rows >= 8192 && bias.is_none() {
            let numbers = Numbers { m: m as u32, n: rows as u32, k: cols as u32, ..Default::default() };
            let groups = [rows.div_ceil(64) as u32, m as u32, 1];
            self.queue.run(Op::Long(w.format), [Some(&w.buffer), Some(x), None, Some(out)], numbers, groups);
            return;
        }
        self.product(w, rows, cols, x, bias, out, m, Then::Keep);
    }

    #[allow(clippy::too_many_arguments)]
    fn product(&mut self, w: &Weight, rows: usize, cols: usize, x: &Buffer, bias: Option<&Buffer>, out: &Buffer, m: usize, then: Then) {
        let fused = self.queue.has_metal() && cols % 32 == 0;
        let halved = fused && m < TILED && matches!(then, Then::Halves { .. });
        let (to, flags, at) = match then {
            Then::AddTo(sum) if fused => (sum, 2, 0),
            Then::Halves { to, at } if halved => (to, 4, at),
            _ => (out, 0, 0),
        };
        let numbers = Numbers {
            m: m as u32,
            n: rows as u32,
            k: cols as u32,
            c: u32::from(bias.is_some()) | flags,
            b: at as u32,
            d: u32::from(fused && matches!(then, Then::Gelu)),
            ..Default::default()
        };
        let coop = !fused && m >= TILED && self.queue.has_tiles(cols);
        // Without Metal's kernels, a few rows still go a workgroup to each output.
        let wide = !fused && m < TILED;
        // Every kernel but Metal's adds and activates as it stores.
        let (to, flags) = match then {
            Then::AddTo(sum) if !fused => (sum, 2),
            _ => (to, flags),
        };
        let numbers = Numbers { c: numbers.c | flags, d: numbers.d | u32::from(!fused && matches!(then, Then::Gelu)), ..numbers };
        let (op, groups) = match fused {
            true if m >= TILED => (Op::Product(w.format), [rows.div_ceil(32) as u32, m.div_ceil(64) as u32, 1]),
            true => (Op::Matvec(w.format), Products::metal_few(rows, m)),
            false if coop => (Op::Product(w.format), [rows.div_ceil(TILE_N) as u32, m.div_ceil(TILE_M) as u32, 1]),
            false if wide => (Op::Matvec(w.format), [rows as u32, m as u32, 1]),
            false => (Op::Mul(w.format), [rows.div_ceil(BLOCK_N) as u32, m.div_ceil(BLOCK_M) as u32, 1]),
        };
        if coop {
            // The matrix units read half floats: the weights as the file has them, or written out
            // once for all the tiles.
            if w.format != Format::F16 {
                let numbers = Numbers { n: rows as u32, k: cols as u32, ..Default::default() };
                let groups = [(cols / 4).div_ceil(64) as u32, rows as u32, 1];
                self.queue.run(Op::Unpacked(w.format), [Some(&w.buffer), None, None, Some(self.weights)], numbers, groups);
            }
            // Zeros where a tile runs past the rows.
            let packed = Numbers { m: m as u32, n: cols as u32, ..Default::default() };
            let padded = [(cols / 2).div_ceil(64) as u32, m.next_multiple_of(TILE_M) as u32, 1];
            self.queue.run(Op::Pack, [Some(x), None, None, Some(self.halves)], packed, padded);
        }
        let x = if coop { self.halves } else { x };
        let held = if coop && w.format != Format::F16 { self.weights } else { &w.buffer };
        self.queue.run(op, [Some(held), Some(x), bias, Some(to)], numbers, groups);
        if let Then::Halves { to, at } = then
            && !halved
        {
            self.pack(out, to, at, m, rows);
        }
    }

    fn each(&mut self, op: Op, from: Option<&Buffer>, to: &Buffer, values: usize) {
        let groups = [values.div_ceil(64).min(4096) as u32, values.div_ceil(4096 * 64) as u32, 1];
        self.queue.run(op, [from, None, None, Some(to)], Numbers { m: values as u32, ..Default::default() }, groups);
    }

    fn gelu(&mut self, x: &Buffer, values: usize) {
        self.each(Op::Gelu, None, x, values);
    }

    fn add(&mut self, from: &Buffer, to: &Buffer, values: usize) {
        self.each(Op::Add, Some(from), to, values);
    }

    fn norm(&mut self, scale: &Scale, x: &Buffer, out: &Buffer, m: usize, n: usize) {
        let numbers = Numbers { m: m as u32, n: n as u32, ..Default::default() };
        self.queue.run(Op::Norm, [Some(x), Some(&scale.gain), Some(&scale.bias), Some(out)], numbers, [m as u32, 1, 1]);
    }

    /// Rounds `m` rows of `x` into `to` as half floats, from row `at` of it.
    fn pack(&mut self, x: &Buffer, to: &Buffer, at: usize, m: usize, n: usize) {
        let numbers = Numbers { m: m as u32, n: n as u32, a: at as u32, ..Default::default() };
        self.queue.run(Op::Pack, [Some(x), None, None, Some(to)], numbers, [(n / 2).div_ceil(64) as u32, m as u32, 1]);
    }

    /// Adds `attn`'s output projection of the attended values to `x`.
    fn finish(&mut self, room: &Room, attn: &Attention<Weight>, biases: &AttentionBiases, m: usize, n: usize) {
        self.product(&attn.out.weight, n, n, &room.attended, Some(&biases.out), &room.out, m, Then::AddTo(&room.x));
    }

    fn feed_forward(&mut self, room: &Room, mlp: &Mlp<Weight>, biases: &MlpBiases, m: usize, n: usize) {
        self.norm(&biases.norm, &room.x, &room.h, m, n);
        self.product(&mlp.up.weight, 4 * n, n, &room.h, Some(&biases.up), &room.up, m, Then::Gelu);
        self.product(&mlp.down.weight, n, 4 * n, &room.up, Some(&biases.down), &room.out, m, Then::AddTo(&room.x));
    }

    /// Attention of the `m` queries in `room.q` over `keys`, into `room.attended`, a few queries
    /// at a time so their scores fit.
    #[allow(clippy::too_many_arguments)]
    fn attend(&mut self, room: &Room, keys: Keys, m: usize, count: usize, n: usize, heads: usize, record: Option<Record>) {
        let d = n / heads;
        if let Keys::Audio { k, v } = keys
            && record.is_none()
            && self.queue.has_attention()
            && d == 64
            && m >= TILED
        {
            let numbers = Numbers { m: m as u32, n: n as u32, k: count as u32, s: 1.0 / (d as f32).sqrt(), ..Default::default() };
            let bound = [Some(&room.q), Some(k), Some(v), Some(&room.attended)];
            let groups = [m.div_ceil(16) as u32, heads as u32, 1];
            if self.queue.has_metal() {
                self.queue.run(Op::Attention, bound, numbers, groups);
                return;
            }
            // The matrix units read half floats: pack the three into the feed forward's room.
            let rows = count.max(m).next_multiple_of(KEYS as usize);
            // A last block reads past the audio, where nothing may be left that is not a number.
            let padded = count.next_multiple_of(KEYS as usize);
            for (at, from, real) in [(0, &room.q, m), (rows, k, count), (2 * rows, v, count)] {
                let numbers = Numbers { m: real as u32, n: n as u32, a: at as u32, ..Default::default() };
                let groups = [(n / 2).div_ceil(64) as u32, padded as u32, 1];
                self.queue.run(Op::Pack, [Some(from), None, None, Some(&room.up)], numbers, groups);
            }
            let numbers = Numbers { a: rows as u32, b: 2 * rows as u32, ..numbers };
            self.queue.run(Op::Attention, [Some(&room.up), None, None, Some(&room.attended)], numbers, groups);
            return;
        }
        if !matches!(keys, Keys::Audio { .. })
            && record.as_ref().is_none_or(|r| r.heads.is_empty())
            && d == 64
            && m < TILED
            && count <= 4096
        {
            let (k, v, meta, f) = match keys {
                Keys::Cross { k, v } => (k, v, None, None),
                Keys::Cached { k, v, meta, queries } => (k, v, Some(meta), Some(queries)),
                Keys::Audio { .. } => unreachable!(),
            };
            let numbers = Numbers {
                m: m as u32,
                n: n as u32,
                k: count as u32,
                d: meta.is_some().into(),
                f: f.unwrap_or(0) as u32,
                s: 1.0 / (d as f32).sqrt(),
                ..Default::default()
            };
            let bound = [Some(&room.q), Some(k), Some(v), Some(&room.attended), meta];
            self.queue.run_five(Op::AttendOne, bound, numbers, [m as u32, heads as u32, 1]);
            return;
        }
        let stride = count.next_multiple_of(4);
        let chunk = (room.scores.size() as usize / 4 / (heads * stride)).clamp(1, m);
        for first in (0..m).step_by(chunk) {
            let queries = chunk.min(m - first);
            let numbers = Numbers {
                m: queries as u32,
                n: n as u32,
                k: count as u32,
                a: first as u32,
                b: d as u32,
                c: heads as u32,
                e: stride as u32,
                s: 1.0 / (d as f32).sqrt(),
                ..Default::default()
            };
            let scores = &room.scores;
            let (rows, h) = (queries as u32, heads as u32);
            let (op, bound, groups, f, v) = match keys {
                Keys::Audio { k, v } => (Op::ScoresF32, [Some(&room.q), Some(k), None, Some(scores)], count.div_ceil(64), 0, v),
                Keys::Cross { k, v } => (Op::ScoresCross, [Some(&room.q), Some(k), None, Some(scores)], count.div_ceil(64), 0, v),
                Keys::Cached { k, v, meta, queries } => {
                    (Op::ScoresCached, [Some(&room.q), Some(k), Some(meta), Some(scores)], count.div_ceil(64), queries, v)
                }
            };
            let tall = match op {
                Op::ScoresF32 => rows.div_ceil(64),
                _ => rows,
            };
            self.queue.run(op, bound, Numbers { f: f as u32, ..numbers }, [groups as u32, tall, h]);
            self.queue.run(Op::Softmax, [None, None, None, Some(scores)], numbers, [rows, h, 1]);
            for &(head, into) in record.iter().flat_map(|r| r.heads) {
                for query in 0..queries {
                    let at = 4 * ((head * queries + query) * stride) as u64;
                    let into = into + 4 * ((first + query) * count) as u64;
                    let to = record.as_ref().expect("has heads").to;
                    self.queue.copy(scores, at, to, into, 4 * count as u64);
                }
            }
            let weigh = if matches!(keys, Keys::Audio { .. }) { Op::WeighF32 } else { Op::WeighF16 };
            let groups = match (self.queue.has_metal(), weigh) {
                (true, _) => [rows, h, 1],
                (false, Op::WeighF32) => [1, rows.div_ceil(32), h],
                (false, _) => [(d / 4).div_ceil(16) as u32, rows, h],
            };
            self.queue.run(weigh, [Some(scores), Some(v), None, Some(&room.attended)], numbers, groups);
        }
    }
}

impl Engine {
    pub fn new(loaded: Arc<Loaded>) -> Engine {
        let queue = Queue::new(loaded.gpu.clone());
        let room = Room::new(&loaded);
        Engine { loaded, queue, room, cells: Cells::default(), frames: 0, answer: Vec::new(), alignment: Vec::new() }
    }

    pub fn frames(&self) -> usize {
        self.frames
    }

    pub fn cells(&mut self) -> &mut Cells {
        &mut self.cells
    }

    pub fn reset_cache(&mut self, sequences: usize) {
        self.cells.reset(self.loaded.model.hparams.n_text_ctx, sequences);
    }

    pub async fn encode(&mut self, mel: &[f32], n_ctx: usize, stop: &dyn Fn() -> bool) -> Result<(), Error> {
        let loaded = self.loaded.clone();
        let (model, hp) = (&loaded.model, loaded.model.hparams);
        let (n, mels, t) = (hp.n_audio_state, hp.n_mels, 2 * n_ctx);
        assert!(mel.len() == mels * t && n_ctx <= hp.n_audio_ctx);
        self.frames = 0;
        let room = &self.room;
        loaded.gpu.queue.write_buffer(&room.input, 0, bytemuck::cast_slice(&conv_columns(mel, mels, t)));

        let mut steps = Steps { queue: &mut self.queue, halves: &room.halves, weights: &room.weights };
        steps.mul(&model.conv[0].weight, n, mels * 3, &room.input, Some(&loaded.conv[0]), &room.first, t);
        steps.gelu(&room.first, t * n);
        let numbers = Numbers { m: n_ctx as u32, n: n as u32, b: t as u32, ..Default::default() };
        let groups = [n.div_ceil(64) as u32, n_ctx as u32, 1];
        steps.queue.run(Op::Columns, [Some(&room.first), None, None, Some(&room.input)], numbers, groups);
        steps.mul(&model.conv[1].weight, n, n * 3, &room.input, Some(&loaded.conv[1]), &room.x, n_ctx);
        steps.gelu(&room.x, n_ctx * n);
        steps.add(&loaded.audio_positions, &room.x, n_ctx * n);

        for (layer, biases) in model.encoder.iter().zip(&loaded.encoder) {
            if stop() {
                return Err(Error::Aborted);
            }
            steps.norm(&biases.attn.norm, &room.x, &room.h, n_ctx, n);
            steps.mul(&layer.attn.q.weight, n, n, &room.h, Some(&biases.attn.q), &room.q, n_ctx);
            steps.mul(&layer.attn.k, n, n, &room.h, None, &room.k, n_ctx);
            steps.mul(&layer.attn.v.weight, n, n, &room.h, Some(&biases.attn.v), &room.v, n_ctx);
            let keys = Keys::Audio { k: &room.k, v: &room.v };
            steps.attend(room, keys, n_ctx, n_ctx, n, hp.n_audio_head, None);
            steps.finish(room, &layer.attn, &biases.attn, n_ctx, n);
            steps.feed_forward(room, &layer.mlp, &biases.mlp, n_ctx, n);
            // A submission a layer, so no card's watchdog takes the whole encoder for a hang.
            steps.queue.submit();
        }

        steps.norm(&loaded.encoder_norm, &room.x, &room.h, n_ctx, n);
        let decoder = model.decoder.iter().zip(&loaded.decoder);
        for ((layer, biases), (k, v)) in decoder.zip(room.cross_k.iter().zip(&room.cross_v)) {
            steps.mul(&layer.cross.k, n, n, &room.h, None, &room.k, n_ctx);
            steps.pack(&room.k, k, 0, n_ctx, n);
            steps.mul(&layer.cross.v.weight, n, n, &room.h, Some(&biases.cross.v), &room.v, n_ctx);
            steps.pack(&room.v, v, 0, n_ctx, n);
        }
        steps.queue.submit();
        self.frames = n_ctx;
        Ok(())
    }

    /// Room in the caches for every slot of the cells.
    fn fit_cache(&mut self) {
        let slots = self.cells.all().len();
        if slots <= self.room.cached {
            return;
        }
        let hp = self.loaded.model.hparams;
        let loaded = &self.loaded;
        let layers = || (0..hp.n_text_layer).map(|_| buffer(loaded, slots * hp.n_text_state / 2)).collect::<Vec<_>>();
        let (k, v) = (layers(), layers());
        // What the cache holds is kept: a beam's room is asked for before its first token.
        for (old, new) in self.room.cache_k.iter().chain(&self.room.cache_v).zip(k.iter().chain(&v)) {
            self.queue.copy(old, 0, new, 0, old.size());
        }
        self.queue.submit();
        self.queue.forget();
        self.room.cache_k = k;
        self.room.cache_v = v;
        self.room.meta = buffer(loaded, 2 * (slots + hp.n_text_ctx));
        self.room.cached = slots;
    }

    pub async fn decode(
        &mut self,
        tokens: &[Token],
        logits: &mut Vec<f32>,
        align: Option<&[(usize, usize)]>,
        stop: &dyn Fn() -> bool,
    ) -> Result<(), Error> {
        let loaded = self.loaded.clone();
        let (model, hp) = (&loaded.model, loaded.model.hparams);
        let (n, heads, m) = (hp.n_text_state, hp.n_text_head, tokens.len());
        if tokens.iter().any(|t| t.id as usize >= hp.n_vocab || t.pos as usize >= hp.n_text_ctx) || m > hp.n_text_ctx {
            return Err(Error::Cache);
        }
        self.fit_cache();
        let start = self.cells.place(tokens).ok_or(Error::Cache)?;
        let used = self.cells.used();
        let outputs: Vec<usize> = (0..m).filter(|&j| tokens[j].output).collect();
        let frames = self.frames;

        let aligned: Vec<(usize, usize)> =
            (0..hp.n_text_layer).flat_map(|il| align.into_iter().flatten().copied().filter(move |&(l, h)| l == il && h < heads)).collect();
        let deepest = aligned.last().map(|&(l, _)| l);
        let scores_len = if deepest.is_some() { 0 } else { 4 * (outputs.len() * hp.n_vocab) as u64 };
        let head_len = 4 * (m * frames) as u64;
        let answer_len = scores_len + head_len * aligned.len() as u64;
        if self.room.staging.size() < answer_len {
            self.room.staging = staging(&loaded, answer_len);
        }
        if self.room.logits.size() < scores_len {
            self.queue.forget();
            self.room.logits = buffer(&loaded, outputs.len() * hp.n_vocab);
        }

        let room = &self.room;
        let write = |to: &Buffer, values: &[u32]| loaded.gpu.queue.write_buffer(to, 0, bytemuck::cast_slice(values));
        let ids: Vec<u32> = tokens.iter().flat_map(|t| [t.id, t.pos]).collect();
        write(&room.ids, &ids);
        let meta: Vec<u32> = (self.cells.all()[..used].iter().flat_map(|c| [c.pos, c.seqs]))
            .chain(tokens.iter().flat_map(|t| [t.pos, t.seq]))
            .collect();
        write(&room.meta, &meta);

        let mut steps = Steps { queue: &mut self.queue, halves: &room.halves, weights: &room.weights };
        let numbers = Numbers { m: m as u32, k: n as u32, ..Default::default() };
        let embed = &model.token_embedding;
        let bound = [Some(&embed.buffer), Some(&room.ids), Some(&loaded.text_positions), Some(&room.x)];
        steps.queue.run(Op::Embed(embed.format), bound, numbers, [(n / 4).div_ceil(64) as u32, m as u32, 1]);

        let mut record = 0;
        for (il, (layer, biases)) in model.decoder.iter().zip(&loaded.decoder).enumerate() {
            if stop() {
                return Err(Error::Aborted);
            }
            steps.norm(&biases.attn.norm, &room.x, &room.h, m, n);
            steps.mul(&layer.attn.q.weight, n, n, &room.h, Some(&biases.attn.q), &room.q, m);
            let into = Then::Halves { to: &room.cache_k[il], at: start };
            steps.product(&layer.attn.k, n, n, &room.h, None, &room.k, m, into);
            let into = Then::Halves { to: &room.cache_v[il], at: start };
            steps.product(&layer.attn.v.weight, n, n, &room.h, Some(&biases.attn.v), &room.v, m, into);
            let keys = Keys::Cached { k: &room.cache_k[il], v: &room.cache_v[il], meta: &room.meta, queries: 2 * used };
            steps.attend(room, keys, m, used, n, heads, None);
            steps.finish(room, &layer.attn, &biases.attn, m, n);

            steps.norm(&biases.cross.norm, &room.x, &room.h, m, n);
            steps.mul(&layer.cross.q.weight, n, n, &room.h, Some(&biases.cross.q), &room.q, m);
            let wanted: Vec<(usize, u64)> = aligned
                .iter()
                .filter(|&&(l, _)| l == il)
                .map(|&(_, head)| {
                    record += 1;
                    (head, scores_len + head_len * (record - 1))
                })
                .collect();
            let keys = Keys::Cross { k: &room.cross_k[il], v: &room.cross_v[il] };
            steps.attend(room, keys, m, frames, n, heads, Some(Record { heads: &wanted, to: &room.staging }));
            if deepest == Some(il) {
                break;
            }
            steps.finish(room, &layer.cross, &biases.cross, m, n);
            steps.feed_forward(room, &layer.mlp, &biases.mlp, m, n);
            // The card starts on this layer while the next is recorded.
            if !steps.queue.has_metal() {
                steps.queue.submit();
            }
        }

        if deepest.is_none() {
            for (to, &row) in outputs.iter().enumerate() {
                let len = 4 * n as u64;
                steps.queue.copy(&room.x, row as u64 * len, &room.out, to as u64 * len, len);
            }
            steps.norm(&loaded.decoder_norm, &room.out, &room.h, outputs.len(), n);
            steps.mul(embed, hp.n_vocab, n, &room.h, None, &room.logits, outputs.len());
            steps.queue.copy(&room.logits, 0, &room.staging, 0, scores_len);
        }
        self.queue.read(&room.staging, answer_len, &mut self.answer).await?;

        let (first, rest) = self.answer.split_at(scores_len as usize);
        logits.resize(first.len() / 4, 0.0);
        bytemuck::cast_slice_mut::<f32, u8>(logits).copy_from_slice(first);
        self.alignment = rest.chunks_exact(head_len as usize).map(bytemuck::pod_collect_to_vec).collect();
        Ok(())
    }
}

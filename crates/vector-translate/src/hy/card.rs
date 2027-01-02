//! Hunyuan-dense on a graphics card, the processor network's steps as dispatches, with the
//! attention cache and every activation staying on the card.

use std::sync::Arc;

use vector_ai::gguf::{Gguf, Tensor};
use vector_ai::gpu::wgpu::{Buffer, ComputePipeline};
use vector_ai::gpu::{Card, Format, Numbers, Products, Queue, Weight, flush, shaders, upload};
use vector_ai::q6;

use super::model::{HParams, N_CTX};

const F32: u32 = 0;
const Q4_0: u32 = 2;
const Q6_K: u32 = 14;

/// Tokens one submission takes; longer inputs go a piece at a time.
const CHUNK: usize = 256;
/// Sequences one call's logits are gathered for.
const SEQUENCES: usize = 16;
/// Rows of a product from which it is worth tiling.
const TILED: usize = 16;
/// The shared products' block, rows of the input by rows of the weights.
const BLOCK: (usize, usize) = (64, 128);
/// The block the matrix units take.
const TILE: (usize, usize) = (shaders::TILE_M, shaders::TILE_N);

struct Ops {
    rms: ComputePipeline,
    turn_q: ComputePipeline,
    turn_k: ComputePipeline,
    pack: ComputePipeline,
    attend: ComputePipeline,
    silu: ComputePipeline,
    halve: ComputePipeline,
}

struct Layer {
    attn_norm: Buffer,
    wq: Weight,
    wk: Weight,
    wv: Weight,
    wo: Weight,
    q_norm: Buffer,
    k_norm: Buffer,
    ffn_norm: Buffer,
    gate: Weight,
    up: Weight,
    down: Weight,
}

/// One sequence's attention cache: K and V per layer as half floats, a row a token.
struct Cache {
    len: usize,
    layers: Vec<(Buffer, Buffer)>,
}

/// What a step works in.
struct Room {
    x: Buffer,
    h: Buffer,
    /// Queries and keys as the matrices give them, before rotation.
    q_raw: Buffer,
    k_raw: Buffer,
    q: Buffer,
    v: Buffer,
    attended: Buffer,
    gate: Buffer,
    up: Buffer,
    /// Each sequence's last row.
    last: Buffer,
    staging: Buffer,
    /// The angle each pair of a head turns by per position.
    steps: Buffer,
    /// A product's input and weights as half floats, where the card has matrix units.
    halves: Option<(Buffer, Buffer)>,
}

struct Sizes {
    e: usize,
    d: usize,
    heads: usize,
    kv_heads: usize,
    ff: usize,
    vocab: usize,
}

/// Rows of the vocabulary's matrix: a binding holds only so much on some cards, and the logits
/// are a product per part.
struct Vocabulary {
    first: usize,
    rows: usize,
    weight: Weight,
    logits: Buffer,
}

/// What a product is dispatched with.
struct Matmul<'a> {
    products: &'a Products,
    ops: &'a Ops,
    halves: Option<&'a (Buffer, Buffer)>,
}

impl Matmul<'_> {
    /// `out[i] = x[i] · wᵀ` for `m` rows `cols` wide, added to what `out` holds when `add`.
    #[allow(clippy::too_many_arguments)]
    fn run(&self, queue: &mut Queue, w: &Weight, rows: usize, cols: usize, x: &Buffer, out: &Buffer, m: usize, add: bool) {
        let numbers = Numbers { m: m as u32, n: rows as u32, k: cols as u32, c: if add { 2 } else { 0 }, ..Default::default() };
        let products = self.products;
        if m >= TILED
            && let Some((tiled, (halves, unpacked))) = products.tiled().zip(self.halves)
        {
            // The matrix units read half floats: the input rounded, and the weights written out
            // once for all the tiles.
            let packed = Numbers { m: m as u32, n: cols as u32, ..Default::default() };
            let padded = m.next_multiple_of(TILE.0);
            queue.run(&self.ops.halve, [Some(x), None, None, Some(halves), None], packed, [(cols / 2).div_ceil(64) as u32, padded as u32, 1]);
            let groups = [(cols / 4).div_ceil(64) as u32, rows as u32, 1];
            queue.run(products.unpacked(w.format), [Some(&w.buffer), None, None, Some(unpacked), None], numbers, groups);
            let groups = [rows.div_ceil(TILE.1) as u32, m.div_ceil(TILE.0) as u32, 1];
            queue.run(tiled, [Some(unpacked), Some(halves), None, Some(out), None], numbers, groups);
            return;
        }
        let (pipeline, groups) = match products.metal(w.format) {
            Some((product, _)) if m >= TILED => (product, [rows.div_ceil(32) as u32, m.div_ceil(64) as u32, 1]),
            Some((_, matvec)) => (matvec, [rows.div_ceil(4) as u32, m as u32, 1]),
            None if m >= TILED => (products.mul(w.format), [rows.div_ceil(BLOCK.1) as u32, m.div_ceil(BLOCK.0) as u32, 1]),
            None => (products.matvec(w.format), [rows as u32, m as u32, 1]),
        };
        queue.run(pipeline, [Some(&w.buffer), Some(x), None, Some(out), None], numbers, groups);
    }
}

pub struct Network {
    hp: HParams,
    sizes: Sizes,
    card: Arc<Card>,
    products: Products,
    ops: Ops,
    vocabulary: Vec<Vocabulary>,
    /// The same matrix in the file, where the processor looks tokens' rows up.
    embed: q6::Matrix,
    /// Those rows on their way to the card.
    rows: Vec<f32>,
    out_norm: Buffer,
    layers: Vec<Layer>,
    caches: Vec<Cache>,
    room: Room,
    queue: Queue,
    answer: Vec<u8>,
    pub weight_bytes: usize,
}

/// Part of a sequence's tokens in one submission: where they sit in it and in the cache.
struct Piece<'a> {
    sequence: usize,
    slot: usize,
    past: usize,
    at: usize,
    tokens: &'a [u32],
    last: bool,
}

impl Network {
    /// Whether the kernels here read this file.
    pub fn reads(gg: &Gguf) -> bool {
        gg.tensors.iter().all(|t| {
            match t.name == "token_embd.weight" {
                true => t.kind == Q6_K,
                false => t.n_dims != 2 || t.kind == F32 || t.kind == Q4_0,
            }
        })
    }

    pub fn load(gg: &Gguf, map: &Arc<memmap2::Mmap>, hp: HParams) -> Result<Network, String> {
        let card = Arc::new(vector_ai::block_on(Card::request("translate"))?);
        let find = |name: &str| gg.tensors.iter().find(|t| t.name == name).ok_or_else(|| format!("missing tensor {name}"));
        let place = |t: &Tensor, len: usize| {
            let at = usize::try_from(t.offset).ok().and_then(|o| o.checked_add(gg.data_offset));
            let end = at.and_then(|at| at.checked_add(len)).filter(|&end| end <= map.len());
            at.zip(end).map(|(at, end)| &map[at..end]).ok_or("truncated model file")
        };
        let size = |v: i64| usize::try_from(v).ok().filter(|&v| v > 0 && v <= 1 << 20).ok_or("the model's sizes are off");
        let (e, d, heads, kv_heads, vocab) = (size(hp.n_embd)?, size(hp.head_dim)?, size(hp.n_head)?, size(hp.n_head_kv)?, size(hp.n_vocab)?);
        // The shaders take heads of whole vectors, at most 128 wide.
        if !heads.is_multiple_of(kv_heads) || !d.is_multiple_of(8) || !128usize.is_multiple_of(d) || !e.is_multiple_of(256) {
            return Err("the model's sizes don't suit the card".into());
        }
        let ff = usize::try_from(find("blk.0.ffn_down.weight")?.dims[0]).map_err(|_| "the model's sizes are off")?;
        let (mut staged, mut weight_bytes) = (0, 0);
        let floats = |name: &str, len: usize| -> Result<Buffer, String> {
            let t = find(name)?;
            if t.kind != F32 || t.dims[0] != len as u64 || t.n_dims != 1 {
                return Err(format!("{name} is not the shape expected"));
            }
            Ok(upload(&card, place(t, len * 4)?))
        };
        let limit = card.device.limits().max_storage_buffer_binding_size;
        let table = find("token_embd.weight")?;
        if table.kind != Q6_K || table.dims[0] != e as u64 || table.dims[1] != vocab as u64 {
            return Err("token_embd.weight is not the shape expected".into());
        }
        let bytes = q6::Matrix::len_for(e, vocab).ok_or("token_embd.weight is not the size expected")?;
        let from = place(table, bytes)?;
        let store: vector_ai::q4::Store = map.clone();
        let at = gg.data_offset + table.offset as usize;
        let embed = q6::Matrix::held(store, at..at + bytes, e, vocab).ok_or("token_embd.weight is not the size expected")?;
        let row = e / 256 * 210;
        let words = e / 256 * 212;
        let part = usize::try_from(limit).unwrap_or(usize::MAX) / words / 64 * 64;
        if part == 0 {
            return Err("the model is too large for the card".into());
        }
        let mut vocabulary = Vec::new();
        for first in (0..vocab).step_by(part) {
            let rows = part.min(vocab - first);
            let words = Format::Q6.words(&from[first * row..(first + rows) * row]);
            let weight = Weight { buffer: upload(&card, &words), format: Format::Q6 };
            flush(&card, &mut staged, weight.buffer.size())?;
            vocabulary.push(Vocabulary { first, rows, weight, logits: card.storage(4 * (SEQUENCES * rows) as u64) });
        }
        weight_bytes += vocab * words;
        let mut matrix = |name: &str, cols: usize, rows: usize| -> Result<Weight, String> {
            let t = find(name)?;
            if t.n_dims != 2 || t.dims[0] != cols as u64 || t.dims[1] != rows as u64 || !cols.is_multiple_of(256) {
                return Err(format!("{name} is not the shape expected"));
            }
            let (format, len) = match t.kind {
                Q4_0 => (Format::Q4, rows * (cols / 32) * 18),
                Q6_K => (Format::Q6, rows * (cols / 256) * 210),
                _ => return Err(format!("{name} is in an unsupported format")),
            };
            let words = format.words(place(t, len)?);
            if words.len() as u64 > limit {
                return Err("the model is too large for the card".into());
            }
            weight_bytes += words.len();
            let buffer = upload(&card, &words);
            flush(&card, &mut staged, buffer.size())?;
            Ok(Weight { buffer, format })
        };
        let out_norm = floats("output_norm.weight", e)?;
        let mut layers = Vec::new();
        for l in 0..hp.n_layer {
            let name = |s: &str| format!("blk.{l}.{s}.weight");
            layers.push(Layer {
                attn_norm: floats(&name("attn_norm"), e)?,
                wq: matrix(&name("attn_q"), e, heads * d)?,
                wk: matrix(&name("attn_k"), e, kv_heads * d)?,
                wv: matrix(&name("attn_v"), e, kv_heads * d)?,
                wo: matrix(&name("attn_output"), heads * d, e)?,
                q_norm: floats(&name("attn_q_norm"), d)?,
                k_norm: floats(&name("attn_k_norm"), d)?,
                ffn_norm: floats(&name("ffn_norm"), e)?,
                gate: matrix(&name("ffn_gate"), e, ff)?,
                up: matrix(&name("ffn_up"), e, ff)?,
                down: matrix(&name("ffn_down"), ff, e)?,
            });
        }
        let products = Products::new(&card, &[Format::Q4, Format::Q6]);
        // SAFETY: the shaders keep to the sizes their numbers say, which come from the buffers'.
        let module = unsafe { card.module(include_str!("card.wgsl").to_string()) };
        let pipeline = |entry| card.pipeline(&module, entry);
        let ops = Ops {
            rms: pipeline("rms"),
            turn_q: pipeline("turn_q"),
            turn_k: pipeline("turn_k"),
            pack: pipeline("pack"),
            attend: pipeline("attend"),
            silu: pipeline("silu"),
            halve: pipeline("halve"),
        };
        let floats_of = |n: usize| card.storage(4 * n as u64);
        let step = hp.rope_base.powf(-2.0 / d as f32);
        let mut turn = 1.0f32;
        let steps: Vec<f32> = (0..d / 2)
            .map(|_| {
                let now = turn;
                turn *= step;
                now
            })
            .collect();
        let room = Room {
            x: floats_of(CHUNK * e),
            h: floats_of(CHUNK.max(SEQUENCES) * e),
            q_raw: floats_of(CHUNK * heads * d),
            k_raw: floats_of(CHUNK * kv_heads * d),
            q: floats_of(CHUNK * heads * d),
            v: floats_of(CHUNK * kv_heads * d),
            attended: floats_of(CHUNK * heads * d),
            gate: floats_of(CHUNK * ff),
            up: floats_of(CHUNK * ff),
            last: floats_of(SEQUENCES * e),
            staging: card.staging(4 * (SEQUENCES * vocab) as u64),
            steps: upload(&card, &steps.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<_>>()),
            halves: products.tiled().is_some().then(|| {
                let wide = (heads * d).max(ff).max(e);
                // The largest matrix, whose rows and columns are the model's and the feed-forward's.
                (card.storage((2 * CHUNK * wide) as u64), card.storage((2 * e * ff.max(heads * d)) as u64))
            }),
        };
        let queue = Queue::new(card.clone());
        let mut network = Network {
            hp,
            sizes: Sizes { e, d, heads, kv_heads, ff, vocab },
            card,
            products,
            ops,
            vocabulary,
            embed,
            rows: Vec::new(),
            out_norm,
            layers,
            caches: Vec::new(),
            room,
            queue,
            answer: Vec::new(),
            weight_bytes,
        };
        network.add_slot(N_CTX)?;
        Ok(network)
    }

    pub fn slots(&self) -> usize {
        self.caches.len()
    }

    pub fn capacity(&self, slot: usize) -> usize {
        self.caches[slot].len
    }

    pub fn add_slot(&mut self, len: usize) -> Result<(), String> {
        let bytes = (2 * self.sizes.kv_heads * self.sizes.d * len) as u64;
        let layers = (0..self.hp.n_layer).map(|_| (self.card.storage(bytes), self.card.storage(bytes))).collect();
        self.caches.push(Cache { len, layers });
        self.card.check()
    }

    /// Feeds each `(slot, past, tokens)` its tokens after the `past` its cache holds. `logits`
    /// gets a vocabulary's worth per sequence.
    pub fn eval(&mut self, seqs: &[(usize, usize, &[u32])], logits: &mut Vec<f32>) -> Result<(), String> {
        if seqs.len() > SEQUENCES {
            return Err("too many sequences at once".into());
        }
        let mut pieces = Vec::new();
        let mut filled = 0;
        for (sequence, &(slot, past, tokens)) in seqs.iter().enumerate() {
            let mut done = 0;
            while done < tokens.len() {
                if filled == CHUNK {
                    self.decode(&pieces);
                    self.queue.submit();
                    pieces.clear();
                    filled = 0;
                }
                let n = (tokens.len() - done).min(CHUNK - filled);
                pieces.push(Piece { sequence, slot, past: past + done, at: filled, tokens: &tokens[done..done + n], last: done + n == tokens.len() });
                done += n;
                filled += n;
            }
        }
        self.decode(&pieces);

        // Each sequence's last row, normed, against the whole vocabulary.
        let Sizes { e, vocab, .. } = self.sizes;
        let n = seqs.len();
        self.norm(&self.out_norm.clone(), &self.room.last.clone(), &self.room.h.clone(), n, 0, 0);
        for part in &self.vocabulary {
            let numbers = Numbers { m: n as u32, n: part.rows as u32, k: e as u32, ..Default::default() };
            let groups = [part.rows.div_ceil(64) as u32, n as u32, 1];
            let bound = [Some(&part.weight.buffer), Some(&self.room.h), None, Some(&part.logits), None];
            self.queue.run(self.products.long(part.weight.format), bound, numbers, groups);
            for sequence in 0..n {
                let (from, to) = (sequence * part.rows, sequence * vocab + part.first);
                self.queue.copy(&part.logits, 4 * from as u64, &self.room.staging, 4 * to as u64, 4 * part.rows as u64);
            }
        }
        let bytes = (4 * n * vocab) as u64;
        vector_ai::block_on(self.queue.read(&self.room.staging, bytes, &mut self.answer))?;
        logits.clear();
        logits.extend(self.answer.as_chunks::<4>().0.iter().map(|&b| f32::from_le_bytes(b)));
        Ok(())
    }

    /// `out[b + i] = rms(x[a + i]) * gain` for `m` rows as wide as the model.
    fn norm(&mut self, gain: &Buffer, x: &Buffer, out: &Buffer, m: usize, a: usize, b: usize) {
        let numbers = Numbers { m: m as u32, n: self.sizes.e as u32, a: a as u32, b: b as u32, s: self.hp.eps, ..Default::default() };
        self.queue.run(&self.ops.rms, [Some(x), Some(gain), None, Some(out), None], numbers, [m as u32, 1, 1]);
    }

    /// The layers over one submission's pieces, leaving each finished sequence's last row.
    fn decode(&mut self, pieces: &[Piece]) {
        let Sizes { e, d, heads, kv_heads, ff, .. } = self.sizes;
        let n: usize = pieces.iter().map(|p| p.tokens.len()).sum();
        self.rows.resize(n * e, 0.0);
        for (&id, out) in pieces.iter().flat_map(|p| p.tokens).zip(self.rows.chunks_exact_mut(e)) {
            // An id outside the vocabulary must not be read.
            self.embed.row((id as usize).min(self.embed.rows() - 1), out);
        }
        let room = &self.room;
        let bytes: Vec<u8> = self.rows.iter().flat_map(|v| v.to_le_bytes()).collect();
        self.card.queue.write_buffer(&room.x, 0, &bytes);

        let (qs, kvs) = (heads * d, kv_heads * d);
        let (queue, ops) = (&mut self.queue, &self.ops);
        let matmul = Matmul { products: &self.products, ops, halves: room.halves.as_ref() };
        let scale = 1.0 / (d as f32).sqrt();
        let norm = |queue: &mut Queue, gain: &Buffer| {
            let numbers = Numbers { m: n as u32, n: e as u32, s: self.hp.eps, ..Default::default() };
            queue.run(&ops.rms, [Some(&room.x), Some(gain), None, Some(&room.h), None], numbers, [n as u32, 1, 1]);
        };
        for (il, layer) in self.layers.iter().enumerate() {
            norm(queue, &layer.attn_norm);
            matmul.run(queue, &layer.wq, qs, e, &room.h, &room.q_raw, n, false);
            matmul.run(queue, &layer.wk, kvs, e, &room.h, &room.k_raw, n, false);
            matmul.run(queue, &layer.wv, kvs, e, &room.h, &room.v, n, false);
            for p in pieces {
                let (k, v) = &self.caches[p.slot].layers[il];
                let m = p.tokens.len();
                let turned = Numbers { m: m as u32, n: d as u32, a: p.at as u32, f: p.past as u32, s: self.hp.eps, ..Default::default() };
                let bound = [Some(&room.q_raw), Some(&layer.q_norm), Some(&room.steps), Some(&room.q), None];
                queue.run(&ops.turn_q, bound, Numbers { k: heads as u32, ..turned }, [m as u32, heads as u32, 1]);
                let bound = [Some(&room.k_raw), Some(&layer.k_norm), Some(&room.steps), Some(k), None];
                queue.run(&ops.turn_k, bound, Numbers { k: kv_heads as u32, ..turned }, [m as u32, kv_heads as u32, 1]);
                let packed = Numbers { m: m as u32, n: kvs as u32, a: p.at as u32, f: p.past as u32, ..Default::default() };
                queue.run(&ops.pack, [Some(&room.v), None, None, Some(v), None], packed, [(kvs / 2).div_ceil(64) as u32, m as u32, 1]);
            }
            for p in pieces {
                let (k, v) = &self.caches[p.slot].layers[il];
                let m = p.tokens.len();
                let numbers = Numbers {
                    m: m as u32,
                    n: qs as u32,
                    a: p.at as u32,
                    f: p.past as u32,
                    b: d as u32,
                    c: (heads / kv_heads) as u32,
                    e: kvs as u32,
                    s: scale,
                    ..Default::default()
                };
                let bound = [Some(&room.q), Some(k), Some(v), Some(&room.attended), None];
                queue.run(&ops.attend, bound, numbers, [m as u32, heads as u32, 1]);
            }
            matmul.run(queue, &layer.wo, e, qs, &room.attended, &room.x, n, true);

            norm(queue, &layer.ffn_norm);
            matmul.run(queue, &layer.gate, ff, e, &room.h, &room.gate, n, false);
            matmul.run(queue, &layer.up, ff, e, &room.h, &room.up, n, false);
            let values = n * ff;
            let groups = [values.div_ceil(64).min(4096) as u32, values.div_ceil(4096 * 64) as u32, 1];
            queue.run(&ops.silu, [Some(&room.up), None, None, Some(&room.gate), None], Numbers { m: values as u32, ..Default::default() }, groups);
            matmul.run(queue, &layer.down, e, ff, &room.gate, &room.x, n, true);
        }
        for p in pieces.iter().filter(|p| p.last) {
            let row = (4 * e) as u64;
            let from = (p.at + p.tokens.len() - 1) as u64 * row;
            queue.copy(&room.x, from, &room.last, p.sequence as u64 * row, row);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_shaders_are_valid() {
        let source = include_str!("card.wgsl");
        let module = naga::front::wgsl::parse_str(source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
        let mut validator = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::SHADER_FLOAT16_IN_FLOAT32);
        validator.validate(&module).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
    }
}

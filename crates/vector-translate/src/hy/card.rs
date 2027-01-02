//! Hunyuan-dense on a graphics card, the processor network's steps as dispatches, with the
//! attention cache and every activation staying on the card.

use std::borrow::Cow;
use std::sync::Arc;

use vector_ai::gguf::{Gguf, Tensor};
use vector_ai::gpu::wgpu::{Buffer, ComputePipeline};
use vector_ai::gpu::{Card, Format, Numbers, Products, Queue, Staged, Weight, packed, shaders, upload};
use vector_ai::{q5k, q6};

use super::model::{HParams, N_CTX};

const F32: u32 = 0;
const Q5_K: u32 = 13;
const Q6_K: u32 = 14;

/// Tokens one submission takes; longer inputs go a piece at a time.
const CHUNK: usize = 256;
/// Sequences one call's logits are gathered for.
const SEQUENCES: usize = 16;
/// Rows of a product from which it is worth tiling.
const TILED: usize = 16;
/// The rows of the input from which Metal's block product beats its one for a few.
const METAL_ROWS: usize = 6;
/// Layers to a submission.
const SENT: usize = 8;
/// Below this many rows Metal's small steps are used.
const FEW: usize = 6;
/// The shared products' block, rows of the input by rows of the weights.
const BLOCK: (usize, usize) = (64, 128);
/// The block the matrix units take.
const TILE: (usize, usize) = (shaders::TILE_M, shaders::TILE_N);

/// The small steps that reduce over a row.
struct Reducing {
    rms: ComputePipeline,
    turn_q: ComputePipeline,
    turn_k: ComputePipeline,
    attend: ComputePipeline,
}

impl Ops {
    /// Those steps for `m` rows.
    fn reducing(&self, m: usize) -> &Reducing {
        match &self.few {
            Some(few) if m < FEW => few,
            _ => &self.wide,
        }
    }
}

struct Ops {
    wide: Reducing,
    /// Metal's own, quicker for a few rows.
    few: Option<Reducing>,
    pack: ComputePipeline,
    silu: ComputePipeline,
    silu_joined: ComputePipeline,
    halve: ComputePipeline,
}

struct Layer {
    attn_norm: Buffer,
    projections: Projections,
    wo: Weight,
    q_norm: Buffer,
    k_norm: Buffer,
    ffn_norm: Buffer,
    feed: Feed,
    down: Weight,
}

/// The matrices for queries, keys and values: one with their rows on end where the file's
/// formats match, which the card gets through sooner than three, each small.
enum Projections {
    Joined(Weight),
    Apart([Weight; 3]),
}

/// The feed-forward's gate and its other half, joined likewise.
enum Feed {
    Joined(Weight),
    Apart([Weight; 2]),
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
            Some((product, _)) if m >= METAL_ROWS => (product, [rows.div_ceil(32) as u32, m.div_ceil(64) as u32, 1]),
            Some((_, matvec)) => (matvec, [rows.div_ceil(4) as u32, m as u32, 1]),
            None if m >= TILED => (products.mul(w.format), [rows.div_ceil(BLOCK.1) as u32, m.div_ceil(BLOCK.0) as u32, 1]),
            None => (products.matvec(w.format), [rows as u32, m as u32, 1]),
        };
        queue.run(pipeline, [Some(&w.buffer), Some(x), None, Some(out), None], numbers, groups);
    }
}

/// The vocabulary's matrix in the file, where the processor looks tokens' rows up.
enum Table {
    Q6(q6::Matrix),
    Q5K { map: Arc<memmap2::Mmap>, at: usize, row: usize, rows: usize },
}

impl Table {
    fn row(&self, r: usize, out: &mut [f32]) {
        match self {
            // An id outside the vocabulary must not be read.
            Table::Q6(m) => m.row(r.min(m.rows() - 1), out),
            &Table::Q5K { ref map, at, row, rows } => q5k::row(&map[at + r.min(rows - 1) * row..][..row], out),
        }
    }
}

pub struct Network {
    hp: HParams,
    sizes: Sizes,
    card: Arc<Card>,
    products: Products,
    ops: Ops,
    vocabulary: Vec<Vocabulary>,
    embed: Table,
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
        gg.tensors.iter().all(|t| match t.name == "token_embd.weight" {
            true => t.kind == Q6_K || t.kind == Q5_K,
            false => t.n_dims != 2 || Format::of(t.kind).is_some(),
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
        let (mut staged, mut weight_bytes) = (Staged::default(), 0);
        let floats = |name: &str, len: usize| -> Result<Buffer, String> {
            let t = find(name)?;
            if t.kind != F32 || t.dims[0] != len as u64 || t.n_dims != 1 {
                return Err(format!("{name} is not the shape expected"));
            }
            Ok(upload(&card, place(t, len * 4)?))
        };
        let limit = card.device.limits().max_storage_buffer_binding_size;
        let table = find("token_embd.weight")?;
        let kind = Format::of(table.kind).filter(|_| table.dims[0] == e as u64 && table.dims[1] == vocab as u64);
        let format = kind.ok_or("token_embd.weight is not the shape expected")?;
        let bytes = format.file_len(e, vocab).ok_or("token_embd.weight is not the size expected")?;
        let from = place(table, bytes)?;
        let row = bytes / vocab;
        let at = gg.data_offset + table.offset as usize;
        let embed = match format {
            Format::Q6 => {
                let store: vector_ai::q4::Store = map.clone();
                let held = q6::Matrix::held(store, at..at + bytes, e, vocab);
                Table::Q6(held.ok_or("token_embd.weight is not the size expected")?)
            }
            Format::Q5K => Table::Q5K { map: map.clone(), at, row, rows: vocab },
            _ => return Err("token_embd.weight is in an unsupported format".into()),
        };
        let words = format.card_len(row);
        let part = usize::try_from(limit).unwrap_or(usize::MAX) / words / 64 * 64;
        if part == 0 {
            return Err("the model is too large for the card".into());
        }
        let mut vocabulary = Vec::new();
        for first in (0..vocab).step_by(part) {
            let rows = part.min(vocab - first);
            let weight = Weight { buffer: packed(&card, format, &from[first * row..(first + rows) * row])?, format };
            staged.add(&card, weight.buffer.size())?;
            vocabulary.push(Vocabulary { first, rows, weight, logits: card.storage(4 * (SEQUENCES * rows) as u64) });
        }
        weight_bytes += vocab * words;
        // Matrices of `cols` columns and one format, their rows on end.
        let mut matrix = |names: &[(&str, usize)], cols: usize| -> Result<Weight, String> {
            let mut format = None;
            let mut parts = Vec::new();
            for &(name, rows) in names {
                let t = find(name)?;
                if t.n_dims != 2 || t.dims[0] != cols as u64 || t.dims[1] != rows as u64 || !cols.is_multiple_of(256) {
                    return Err(format!("{name} is not the shape expected"));
                }
                let here = Format::of(t.kind).ok_or_else(|| format!("{name} is in an unsupported format"))?;
                format = Some(here);
                let len = here.file_len(cols, rows).ok_or_else(|| format!("{name} is not the size expected"))?;
                parts.push(place(t, len)?);
            }
            let format = format.ok_or("no matrix named")?;
            let data = if let [one] = parts[..] { Cow::Borrowed(one) } else { Cow::Owned(parts.concat()) };
            let bytes = format.card_len(data.len());
            if bytes as u64 > limit {
                return Err("the model is too large for the card".into());
            }
            weight_bytes += bytes;
            let buffer = packed(&card, format, &data)?;
            staged.add(&card, buffer.size())?;
            Ok(Weight { buffer, format })
        };
        let out_norm = floats("output_norm.weight", e)?;
        let mut layers = Vec::new();
        for l in 0..hp.n_layer {
            let name = |s: &str| format!("blk.{l}.{s}.weight");
            let (q, k, v) = (name("attn_q"), name("attn_k"), name("attn_v"));
            let three = [(q.as_str(), heads * d), (k.as_str(), kv_heads * d), (v.as_str(), kv_heads * d)];
            let kinds = [find(&q)?.kind, find(&k)?.kind, find(&v)?.kind];
            let projections = if kinds == [kinds[0]; 3] {
                Projections::Joined(matrix(&three, e)?)
            } else {
                Projections::Apart([matrix(&three[..1], e)?, matrix(&three[1..2], e)?, matrix(&three[2..], e)?])
            };
            layers.push(Layer {
                attn_norm: floats(&name("attn_norm"), e)?,
                projections,
                wo: matrix(&[(&name("attn_output"), e)], heads * d)?,
                q_norm: floats(&name("attn_q_norm"), d)?,
                k_norm: floats(&name("attn_k_norm"), d)?,
                ffn_norm: floats(&name("ffn_norm"), e)?,
                feed: {
                    let (gate, up) = (name("ffn_gate"), name("ffn_up"));
                    let both = [(gate.as_str(), ff), (up.as_str(), ff)];
                    if find(&gate)?.kind == find(&up)?.kind {
                        Feed::Joined(matrix(&both, e)?)
                    } else {
                        Feed::Apart([matrix(&both[..1], e)?, matrix(&both[1..], e)?])
                    }
                },
                down: matrix(&[(&name("ffn_down"), e)], ff)?,
            });
        }
        let mut formats = vec![format];
        for layer in &layers {
            let projections = match &layer.projections {
                Projections::Joined(w) => std::slice::from_ref(w),
                Projections::Apart(three) => three,
            };
            let feed = match &layer.feed {
                Feed::Joined(w) => std::slice::from_ref(w),
                Feed::Apart(two) => two,
            };
            for w in projections.iter().chain(feed).chain([&layer.wo, &layer.down]) {
                if !formats.contains(&w.format) {
                    formats.push(w.format);
                }
            }
        }
        let products = Products::new(&card, &formats);
        // SAFETY: the shaders keep to the sizes their numbers say, which come from the buffers'.
        let module = unsafe { card.module(include_str!("card.wgsl").to_string()) };
        let pipeline = |entry| card.pipeline(&module, entry);
        let reducing = |module: &_| {
            let own = |entry| card.pipeline(module, entry);
            Reducing { rms: own("rms"), turn_q: own("turn_q"), turn_k: own("turn_k"), attend: own("attend") }
        };
        let few = card.metal.then(|| {
            let entries = vec![("rms", 32), ("turn_q", 32), ("turn_k", 32), ("attend", 128)];
            // SAFETY: as above, its bindings the layout's.
            reducing(&unsafe { card.metal_module(include_str!("card.metal").to_string(), entries) })
        });
        let ops = Ops {
            wide: reducing(&module),
            few,
            pack: pipeline("pack"),
            silu: pipeline("silu"),
            silu_joined: pipeline("silu_joined"),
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
            q_raw: floats_of(CHUNK * (heads + 2 * kv_heads) * d),
            k_raw: floats_of(CHUNK * kv_heads * d),
            q: floats_of(CHUNK * heads * d),
            v: floats_of(CHUNK * kv_heads * d),
            attended: floats_of(CHUNK * heads * d),
            gate: floats_of(CHUNK * ff),
            up: floats_of(2 * CHUNK * ff),
            last: floats_of(SEQUENCES * e),
            staging: card.staging(4 * (SEQUENCES * vocab) as u64),
            steps: upload(&card, &steps.iter().flat_map(|s| s.to_le_bytes()).collect::<Vec<_>>()),
            halves: products.tiled().is_some().then(|| {
                let wide = ((heads + 2 * kv_heads) * d).max(2 * ff).max(e);
                // The largest matrix, whose rows and columns are the model's and the feed-forward's.
                (card.storage((2 * CHUNK * wide) as u64), card.storage((2 * e * (2 * ff).max((heads + 2 * kv_heads) * d)) as u64))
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
            // A row of the vocabulary to a thread, or on Metal four to a SIMD group.
            let (pipeline, groups) = match self.products.metal(part.weight.format) {
                Some((_, matvec)) => (matvec, [part.rows.div_ceil(4) as u32, n as u32, 1]),
                None => (self.products.long(part.weight.format), [part.rows.div_ceil(64) as u32, n as u32, 1]),
            };
            let bound = [Some(&part.weight.buffer), Some(&self.room.h), None, Some(&part.logits), None];
            self.queue.run(pipeline, bound, numbers, groups);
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
        self.queue.run(&self.ops.reducing(m).rms, [Some(x), Some(gain), None, Some(out), None], numbers, [m as u32, 1, 1]);
    }

    /// The layers over one submission's pieces, leaving each finished sequence's last row.
    fn decode(&mut self, pieces: &[Piece]) {
        let Sizes { e, d, heads, kv_heads, ff, .. } = self.sizes;
        let n: usize = pieces.iter().map(|p| p.tokens.len()).sum();
        self.rows.resize(n * e, 0.0);
        for (&id, out) in pieces.iter().flat_map(|p| p.tokens).zip(self.rows.chunks_exact_mut(e)) {
            self.embed.row(id as usize, out);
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
            queue.run(&ops.reducing(n).rms, [Some(&room.x), Some(gain), None, Some(&room.h), None], numbers, [n as u32, 1, 1]);
        };
        for (il, layer) in self.layers.iter().enumerate() {
            norm(queue, &layer.attn_norm);
            // Where each of the three landed: the buffer, the width of its rows and the column.
            let [q_at, k_at, v_at] = match &layer.projections {
                Projections::Joined(w) => {
                    let wide = qs + 2 * kvs;
                    matmul.run(queue, w, wide, e, &room.h, &room.q_raw, n, false);
                    [0, qs, qs + kvs].map(|column| (&room.q_raw, wide, column))
                }
                Projections::Apart([q, k, v]) => {
                    matmul.run(queue, q, qs, e, &room.h, &room.q_raw, n, false);
                    matmul.run(queue, k, kvs, e, &room.h, &room.k_raw, n, false);
                    matmul.run(queue, v, kvs, e, &room.h, &room.v, n, false);
                    [(&room.q_raw, qs, 0), (&room.k_raw, kvs, 0), (&room.v, kvs, 0)]
                }
            };
            let from = |(_, wide, column): (&Buffer, usize, usize), numbers| Numbers { g: wide as u32, h: column as u32, ..numbers };
            for p in pieces {
                let (k, v) = &self.caches[p.slot].layers[il];
                let m = p.tokens.len();
                let turned = Numbers { m: m as u32, n: d as u32, a: p.at as u32, f: p.past as u32, s: self.hp.eps, ..Default::default() };
                let bound = [Some(q_at.0), Some(&layer.q_norm), Some(&room.steps), Some(&room.q), None];
                queue.run(&ops.reducing(m).turn_q, bound, from(q_at, Numbers { k: heads as u32, ..turned }), [m as u32, heads as u32, 1]);
                let bound = [Some(k_at.0), Some(&layer.k_norm), Some(&room.steps), Some(k), None];
                queue.run(&ops.reducing(m).turn_k, bound, from(k_at, Numbers { k: kv_heads as u32, ..turned }), [m as u32, kv_heads as u32, 1]);
                let packed = Numbers { m: m as u32, n: kvs as u32, a: p.at as u32, f: p.past as u32, ..Default::default() };
                queue.run(&ops.pack, [Some(v_at.0), None, None, Some(v), None], from(v_at, packed), [(kvs / 2).div_ceil(64) as u32, m as u32, 1]);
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
                queue.run(&ops.reducing(m).attend, bound, numbers, [m as u32, heads as u32, 1]);
            }
            matmul.run(queue, &layer.wo, e, qs, &room.attended, &room.x, n, true);

            norm(queue, &layer.ffn_norm);
            let values = n * ff;
            let groups = [values.div_ceil(64).min(4096) as u32, values.div_ceil(4096 * 64) as u32, 1];
            let numbers = Numbers { m: values as u32, k: ff as u32, ..Default::default() };
            match &layer.feed {
                Feed::Joined(w) => {
                    matmul.run(queue, w, 2 * ff, e, &room.h, &room.up, n, false);
                    queue.run(&ops.silu_joined, [Some(&room.up), None, None, Some(&room.gate), None], numbers, groups);
                }
                Feed::Apart([gate, up]) => {
                    matmul.run(queue, gate, ff, e, &room.h, &room.gate, n, false);
                    matmul.run(queue, up, ff, e, &room.h, &room.up, n, false);
                    queue.run(&ops.silu, [Some(&room.up), None, None, Some(&room.gate), None], numbers, groups);
                }
            }
            matmul.run(queue, &layer.down, e, ff, &room.gate, &room.x, n, true);
            // The card starts on these while the rest are still being written down.
            if il % SENT == SENT - 1 {
                queue.submit();
            }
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
    use super::*;

    const Q4_0: u32 = 2;

    #[test]
    fn the_shaders_are_valid() {
        let source = include_str!("card.wgsl");
        let module = naga::front::wgsl::parse_str(source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
        let mut validator = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::SHADER_FLOAT16_IN_FLOAT32);
        validator.validate(&module).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)));
    }

    /// Each format as the card reads it against ggml's own reading, on blocks of any bytes.
    #[test]
    fn the_card_reads_each_format_as_ggml_does() {
        use vector_ai::gpu::Format;
        use whisper_rs_sys as g;
        let Ok(card) = vector_ai::block_on(Card::request("test")) else {
            eprintln!("no graphics card: skipped");
            return;
        };
        let card = Arc::new(card);
        let (rows, cols) = (40usize, 512usize);
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 32) as u8
        };
        for kind in [Q4_0, 12, 13, Q6_K, 18, 21, 22] {
            let format = Format::of(kind).unwrap();
            let len = format.file_len(cols, rows).unwrap();
            let mut data: Vec<u8> = (0..len).map(|_| next()).collect();
            let block = len / rows / (cols / if kind == Q4_0 { 32 } else { 256 });
            // Small finite scales and minima, where each format keeps them.
            let small = vector_ai::q4::to_half(0.01).to_le_bytes();
            for b in data.chunks_exact_mut(block) {
                match kind {
                    Q6_K => b[208..].copy_from_slice(&small),
                    12 | 13 => b[..4].copy_from_slice(&[small[0], small[1], small[0], small[1]]),
                    _ => b[..2].copy_from_slice(&small),
                }
            }
            let mut floats = vec![0.0f32; rows * cols];
            // SAFETY: the type's own reader over whole rows of its blocks.
            unsafe {
                let traits = g::ggml_get_type_traits(kind as g::ggml_type);
                let read = (*traits).to_float.expect("a reader");
                for (from, to) in data.chunks_exact(len / rows).zip(floats.chunks_exact_mut(cols)) {
                    read(from.as_ptr().cast(), to.as_mut_ptr(), cols as i64);
                }
            }
            let products = Products::new(&card, &[format]);
            let weight = packed(&card, format, &data).unwrap();
            for m in [3usize, 20, 45, 70] {
                let x: Vec<f32> = (0..m * cols).map(|i| ((i * 37 % 101) as f32 - 50.0) / 50.0).collect();
                let input = upload(&card, &x.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>());
                let numbers = Numbers { m: m as u32, n: rows as u32, k: cols as u32, ..Default::default() };
                let portable = match m {
                    0..16 => (products.matvec(format), [rows as u32, m as u32, 1]),
                    _ => (products.mul(format), [rows.div_ceil(BLOCK.1) as u32, m.div_ceil(BLOCK.0) as u32, 1]),
                };
                let metal = products.metal(format).map(|(product, matvec)| match m {
                    0..METAL_ROWS => (matvec, [rows.div_ceil(4) as u32, m as u32, 1]),
                    _ => (product, [rows.div_ceil(32) as u32, m.div_ceil(64) as u32, 1]),
                });
                for (which, (pipeline, groups)) in std::iter::once(("portable", portable)).chain(metal.map(|m| ("Metal", m))) {
                    let out = card.storage((4 * m * rows) as u64);
                    let staging = card.staging((4 * m * rows) as u64);
                    let mut queue = Queue::new(card.clone());
                    queue.run(pipeline, [Some(&weight), Some(&input), None, Some(&out), None], numbers, groups);
                    queue.copy(&out, 0, &staging, 0, (4 * m * rows) as u64);
                    let mut bytes = Vec::new();
                    vector_ai::block_on(queue.read(&staging, (4 * m * rows) as u64, &mut bytes)).unwrap();
                    let got: Vec<f32> = bytes.as_chunks::<4>().0.iter().map(|&b| f32::from_le_bytes(b)).collect();
                    for i in 0..m {
                        for r in 0..rows {
                            let terms = || (0..cols).map(|c| floats[r * cols + c] * x[i * cols + c]);
                            let (want, size): (f32, f32) = (terms().sum(), terms().map(f32::abs).sum());
                            let got = got[i * rows + r];
                            assert!((got - want).abs() <= 1e-3 * (1.0 + size), "{which}, type {kind}, {m} rows, [{i}][{r}]: {got} not {want}");
                        }
                    }
                }
            }
            card.check().unwrap();
        }
    }
}

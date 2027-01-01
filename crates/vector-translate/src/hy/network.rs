//! Hunyuan-dense on the processor: RMSNorm blocks with grouped-query attention (NeoX RoPE, then a
//! per-head RMSNorm on Q and K), SwiGLU feed-forward, and the embedding tied as the output.

use std::sync::Arc;

use vector_ai::gguf::{Gguf, Tensor};
use vector_ai::math::{add, axpy_half, dot_half, rms_norm, silu_mul, softmax, to_halves};
use vector_ai::pool::Pool;
use vector_ai::{q4, q6};

use super::model::{HParams, N_CTX};

const F32: u32 = 0;
const Q4_0: u32 = 2;
const Q6_K: u32 = 14;

/// Float vectors quantised for a [`Matrix`]: ggml's four- and six-bit matrices take theirs with a
/// scale to each 32 and each 256 values.
#[derive(Clone, Copy)]
enum Vectors<'a> {
    Narrow(&'a q4::Vectors),
    Wide(&'a q6::Input),
}

/// A matrix the model multiplies by.
enum Matrix {
    Q4(q4::Matrix),
    Q6(q6::Matrix),
}

impl Matrix {
    fn rows(&self) -> usize {
        match self {
            Matrix::Q4(m) => m.rows(),
            Matrix::Q6(m) => m.rows(),
        }
    }

    fn row(&self, r: usize, out: &mut [f32]) {
        match self {
            Matrix::Q4(m) => m.row(r, out),
            Matrix::Q6(m) => m.row(r, out),
        }
    }

    /// `out[v * rows + r] = x[v] . w[r]`, shared between the pool's threads a few rows at a time, so
    /// cores of unequal speed finish together. `x` is the vectors as this matrix's kind takes them.
    fn mul(&self, pool: &Pool, threads: usize, x: Vectors, out: &mut Vec<f32>) {
        let count = match x {
            Vectors::Narrow(x) => x.len(),
            Vectors::Wide(x) => x.len(),
        };
        out.resize(self.rows() * count, 0.0);
        let out = Out(out.as_mut_ptr());
        let parts = match self {
            Matrix::Q4(m) => m.tiles(),
            Matrix::Q6(m) => m.rows(),
        };
        let jobs = (threads * 8).min(parts).max(1);
        pool.run(jobs, |j| {
            let range = parts * j / jobs..parts * (j + 1) / jobs;
            // SAFETY: `out` holds a row of the matrix per vector and each job has its own rows.
            // `Matrix::Q4` is only made where the kernel is supported.
            unsafe {
                match (self, x) {
                    (Matrix::Q4(m), Vectors::Narrow(x)) => m.mul(x, range, out.get()),
                    (Matrix::Q6(m), Vectors::Wide(x)) => m.mul(x, range, out.get()),
                    _ => unreachable!("vectors quantised for another kind"),
                }
            }
        });
    }
}

/// Lets jobs write their own parts of one buffer.
struct Out(*mut f32);
// SAFETY: every use writes a part no other does.
unsafe impl Sync for Out {}
unsafe impl Send for Out {}

impl Out {
    fn get(&self) -> *mut f32 {
        self.0
    }
}

struct Layer {
    attn_norm: Vec<f32>,
    wq: Matrix,
    wk: Matrix,
    wv: Matrix,
    wo: Matrix,
    q_norm: Vec<f32>,
    k_norm: Vec<f32>,
    ffn_norm: Vec<f32>,
    gate: Matrix,
    up: Matrix,
    down: Matrix,
}

/// One sequence's attention cache: K and V per layer as half floats, a row a token.
struct Cache {
    len: usize,
    k: Vec<Vec<u16>>,
    v: Vec<Vec<u16>>,
}

/// What a step works in, kept from one to the next.
#[derive(Default)]
struct Work {
    x: Vec<f32>,
    normed: Vec<f32>,
    quantised: q4::Vectors,
    /// What the six-bit output layer takes, quantised its own way.
    wide: q6::Input,
    q: Vec<f32>,
    k: Vec<f32>,
    v: Vec<f32>,
    attended: Vec<f32>,
    gate: Vec<f32>,
    up: Vec<f32>,
    out: Vec<f32>,
}

pub struct Network {
    hp: HParams,
    pool: Pool,
    threads: usize,
    embed: Matrix,
    out_norm: Vec<f32>,
    layers: Vec<Layer>,
    caches: Vec<Cache>,
    work: Work,
    pub weight_bytes: usize,
}

/// A token being fed: which sequence's cache, and where in it.
#[derive(Clone, Copy)]
struct Seat {
    slot: usize,
    pos: usize,
}

impl Network {
    /// Whether this processor and this file have what the kernels here take.
    pub fn reads(gg: &Gguf) -> bool {
        q4::supported()
            && gg.tensors.iter().all(|t| {
                t.n_dims != 2 || t.kind == F32 || t.kind == Q4_0 || (t.kind == Q6_K && t.name == "token_embd.weight")
            })
    }

    /// The weights of `gg`, read where they lie in `map`, whose Q4_0 matrices are already in this
    /// processor's order.
    pub fn load(gg: &Gguf, map: &Arc<memmap2::Mmap>, hp: HParams, threads: usize) -> Result<Network, String> {
        let find = |name: &str| gg.tensors.iter().find(|t| t.name == name).ok_or_else(|| format!("missing tensor {name}"));
        let place = |t: &Tensor, len: usize| {
            let at = usize::try_from(t.offset).ok().and_then(|o| o.checked_add(gg.data_offset));
            let end = at.and_then(|at| at.checked_add(len)).filter(|&end| end <= map.len());
            at.zip(end).map(|(at, end)| at..end).ok_or("truncated model file")
        };
        let mut weight_bytes = 0;
        let mut floats = |name: &str, len: usize| -> Result<Vec<f32>, String> {
            let t = find(name)?;
            if t.kind != F32 || t.dims[0] != len as u64 || t.n_dims != 1 {
                return Err(format!("{name} is not the shape expected"));
            }
            let at = place(t, len * 4)?;
            weight_bytes += at.len();
            Ok(map[at].as_chunks::<4>().0.iter().map(|&b| f32::from_le_bytes(b)).collect())
        };
        let mut matrix_bytes = 0;
        let mut matrix = |name: &str, cols: usize, rows: usize| -> Result<Matrix, String> {
            let t = find(name)?;
            if t.n_dims != 2 || t.dims[0] != cols as u64 || t.dims[1] != rows as u64 {
                return Err(format!("{name} is not the shape expected"));
            }
            let store: q4::Store = map.clone();
            let bad = || format!("{name} is not the size expected");
            Ok(match t.kind {
                Q4_0 => {
                    let at = place(t, q4::Matrix::packed_len(cols, rows).filter(|_| rows.is_multiple_of(16)).ok_or_else(bad)?)?;
                    matrix_bytes += at.len();
                    Matrix::Q4(q4::Matrix::held(store, at, cols, rows).ok_or_else(bad)?)
                }
                Q6_K => {
                    let at = place(t, q6::Matrix::len_for(cols, rows).ok_or_else(bad)?)?;
                    matrix_bytes += at.len();
                    Matrix::Q6(q6::Matrix::held(store, at, cols, rows).ok_or_else(bad)?)
                }
                _ => return Err(format!("{name} is in an unsupported format")),
            })
        };
        let size = |v: i64| usize::try_from(v).ok().filter(|&v| v > 0 && v <= 1 << 20).ok_or("the model's sizes are off");
        let (e, d, nh, nkv, vocab) = (size(hp.n_embd)?, size(hp.head_dim)?, size(hp.n_head)?, size(hp.n_head_kv)?, size(hp.n_vocab)?);
        if !nh.is_multiple_of(nkv) || !d.is_multiple_of(2) {
            return Err("the model's heads don't divide".into());
        }
        let ff = usize::try_from(find("blk.0.ffn_down.weight")?.dims[0]).map_err(|_| "the model's sizes are off")?;
        let embed = matrix("token_embd.weight", e, vocab)?;
        let out_norm = floats("output_norm.weight", e)?;
        let mut layers = Vec::new();
        for l in 0..hp.n_layer {
            let name = |s: &str| format!("blk.{l}.{s}.weight");
            layers.push(Layer {
                attn_norm: floats(&name("attn_norm"), e)?,
                wq: matrix(&name("attn_q"), e, nh * d)?,
                wk: matrix(&name("attn_k"), e, nkv * d)?,
                wv: matrix(&name("attn_v"), e, nkv * d)?,
                wo: matrix(&name("attn_output"), nh * d, e)?,
                q_norm: floats(&name("attn_q_norm"), d)?,
                k_norm: floats(&name("attn_k_norm"), d)?,
                ffn_norm: floats(&name("ffn_norm"), e)?,
                gate: matrix(&name("ffn_gate"), e, ff)?,
                up: matrix(&name("ffn_up"), e, ff)?,
                down: matrix(&name("ffn_down"), ff, e)?,
            });
        }
        let mut network = Network {
            hp,
            pool: Pool::new(threads),
            threads,
            embed,
            out_norm,
            layers,
            caches: Vec::new(),
            work: Work::default(),
            weight_bytes: weight_bytes + matrix_bytes,
        };
        network.add_slot(N_CTX);
        Ok(network)
    }

    pub fn slots(&self) -> usize {
        self.caches.len()
    }

    pub fn capacity(&self, slot: usize) -> usize {
        self.caches[slot].len
    }

    pub fn add_slot(&mut self, len: usize) {
        let row = (self.hp.head_dim * self.hp.n_head_kv) as usize;
        let empty = || (0..self.hp.n_layer).map(|_| vec![0u16; row * len]).collect();
        let cache = Cache { len, k: empty(), v: empty() };
        self.caches.push(cache);
    }

    /// The bytes that hold the first `n` tokens of each layer's K, then V.
    pub fn kept(&mut self, slot: usize, n: usize) -> Vec<&mut [u8]> {
        let row = (self.hp.head_dim * self.hp.n_head_kv) as usize;
        let cache = &mut self.caches[slot];
        cache
            .k
            .iter_mut()
            .zip(&mut cache.v)
            .flat_map(|(k, v)| [k, v])
            // SAFETY: the same memory seen as bytes, which any halves are.
            .map(|t| unsafe { std::slice::from_raw_parts_mut(t[..n * row].as_mut_ptr().cast::<u8>(), n * row * 2) })
            .collect()
    }

    /// Feeds each `(slot, past, tokens)` its tokens after the `past` its cache holds, reading the
    /// weights once for all of them. `logits` gets a vocabulary's worth per sequence.
    pub fn eval(&mut self, seqs: &[(usize, usize, &[u32])], logits: &mut Vec<f32>) -> Result<(), String> {
        let hp = self.hp;
        let (e, d, nh, nkv) = (hp.n_embd as usize, hp.head_dim as usize, hp.n_head as usize, hp.n_head_kv as usize);
        let (qs, kvs) = (nh * d, nkv * d);
        let seats: Vec<Seat> = seqs.iter().flat_map(|&(slot, past, t)| (past..past + t.len()).map(move |pos| Seat { slot, pos })).collect();
        let n = seats.len();
        let (pool, threads, w) = (&self.pool, self.threads, &mut self.work);

        w.x.resize(n * e, 0.0);
        for (&id, out) in seqs.iter().flat_map(|s| s.2).zip(w.x.chunks_exact_mut(e)) {
            // An id outside the vocabulary must not be read.
            self.embed.row((id as usize).min(self.embed.rows() - 1), out);
        }
        // Each position's rotation: cosine and sine of each half pair.
        let step = hp.rope_base.powf(-2.0 / d as f32);
        let turns: Vec<(f32, f32)> = seats
            .iter()
            .flat_map(|s| {
                let mut theta = s.pos as f32;
                (0..d / 2).map(move |_| {
                    let turn = (theta.cos(), theta.sin());
                    theta *= step;
                    turn
                })
            })
            .collect();
        // Rotates each head of each token's row and norms it.
        let turn = |rows: &mut [f32], norm: &[f32]| {
            for (row, turns) in rows.chunks_exact_mut(rows.len() / n).zip(turns.chunks_exact(d / 2)) {
                for head in row.chunks_exact_mut(d) {
                    let (a, b) = head.split_at_mut(d / 2);
                    for ((a, b), &(c, s)) in a.iter_mut().zip(b).zip(turns) {
                        (*a, *b) = (*a * c - *b * s, *a * s + *b * c);
                    }
                }
                rms_norm(row, norm, hp.eps);
            }
        };

        for (il, layer) in self.layers.iter().enumerate() {
            w.normed.clone_from(&w.x);
            rms_norm(&mut w.normed, &layer.attn_norm, hp.eps);
            w.quantised.set(&w.normed, e);
            layer.wq.mul(pool, threads, Vectors::Narrow(&w.quantised), &mut w.q);
            layer.wk.mul(pool, threads, Vectors::Narrow(&w.quantised), &mut w.k);
            layer.wv.mul(pool, threads, Vectors::Narrow(&w.quantised), &mut w.v);
            turn(&mut w.q, &layer.q_norm);
            turn(&mut w.k, &layer.k_norm);
            for ((seat, k), v) in seats.iter().zip(w.k.chunks_exact(kvs)).zip(w.v.chunks_exact(kvs)) {
                let cache = &mut self.caches[seat.slot];
                to_halves(k, &mut cache.k[il][seat.pos * kvs..][..kvs]);
                to_halves(v, &mut cache.v[il][seat.pos * kvs..][..kvs]);
            }

            // Each token's heads attend to their own sequence up to itself, four query heads to a
            // key head.
            w.attended.clear();
            w.attended.resize(n * qs, 0.0);
            let out = Out(w.attended.as_mut_ptr());
            let (q, caches) = (&w.q, &self.caches);
            let scale = 1.0 / (d as f32).sqrt();
            let parts = n * nh;
            let seen: usize = seats.iter().map(|s| s.pos + 1).sum();
            let jobs = if seen * nh * d < 1 << 17 { 1 } else { threads.min(parts).max(1) };
            pool.run(jobs, |job| {
                let mut scores = Vec::new();
                for part in parts * job / jobs..parts * (job + 1) / jobs {
                    let (j, h) = (part / nh, part % nh);
                    let (seat, kv) = (seats[j], h / (nh / nkv) * d);
                    let (keys, values) = (&caches[seat.slot].k[il], &caches[seat.slot].v[il]);
                    let q = &q[j * qs + h * d..][..d];
                    scores.clear();
                    scores.extend((0..=seat.pos).map(|i| dot_half(q, &keys[i * kvs + kv..][..d])));
                    softmax(&mut scores, scale);
                    // SAFETY: token `j`'s head `h` is this job's alone.
                    let out = unsafe { std::slice::from_raw_parts_mut(out.get().add(j * qs + h * d), d) };
                    for (i, &s) in scores.iter().enumerate() {
                        if s != 0.0 {
                            axpy_half(out, s, &values[i * kvs + kv..][..d]);
                        }
                    }
                }
            });
            w.quantised.set(&w.attended, qs);
            layer.wo.mul(pool, threads, Vectors::Narrow(&w.quantised), &mut w.out);
            add(&mut w.x, &w.out);

            w.normed.clone_from(&w.x);
            rms_norm(&mut w.normed, &layer.ffn_norm, hp.eps);
            w.quantised.set(&w.normed, e);
            layer.gate.mul(pool, threads, Vectors::Narrow(&w.quantised), &mut w.gate);
            layer.up.mul(pool, threads, Vectors::Narrow(&w.quantised), &mut w.up);
            silu_mul(&mut w.gate, &w.up);
            w.quantised.set(&w.gate, layer.gate.rows());
            layer.down.mul(pool, threads, Vectors::Narrow(&w.quantised), &mut w.out);
            add(&mut w.x, &w.out);
        }

        // Each sequence's last token picks what comes next.
        w.normed.clear();
        let mut end = 0;
        for &(_, _, t) in seqs {
            end += t.len();
            w.normed.extend_from_slice(&w.x[(end - 1) * e..end * e]);
        }
        rms_norm(&mut w.normed, &self.out_norm, hp.eps);
        let x = match self.embed {
            Matrix::Q4(_) => {
                w.quantised.set(&w.normed, e);
                Vectors::Narrow(&w.quantised)
            }
            Matrix::Q6(_) => {
                w.wide.set(&w.normed, e);
                Vectors::Wide(&w.wide)
            }
        };
        self.embed.mul(pool, threads, x, logits);
        Ok(())
    }
}

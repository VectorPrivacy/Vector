//! Tensors in the shapes the processor's kernels read.

use vector_ai::gemm::{self, Panels};
use vector_ai::q4::{Kernel, half};
use vector_ai::{q5, q8};

use crate::Error;
use crate::file::{Kind, Tensor};

const Q8_BLOCK: usize = 34;

/// A quantised block as floats.
fn block_floats(kind: Kind, block: &[u8], out: &mut [f32; 32]) {
    let scale = half(u16::from_le_bytes([block[0], block[1]]));
    match kind {
        Kind::Q8_0 => {
            for (o, &q) in out.iter_mut().zip(&block[2..34]) {
                *o = f32::from(q as i8) * scale;
            }
        }
        Kind::Q4_0 | Kind::Q4_1 => {
            let (min, qs, bias) = if kind == Kind::Q4_1 {
                (half(u16::from_le_bytes([block[2], block[3]])), &block[4..20], 0)
            } else {
                (0.0, &block[2..18], 8)
            };
            for (i, &b) in qs.iter().enumerate() {
                out[i] = f32::from((b & 15) as i8 - bias) * scale + min;
                out[i + 16] = f32::from((b >> 4) as i8 - bias) * scale + min;
            }
        }
        Kind::Q5_0 | Kind::Q5_1 => {
            let (min, at, bias) = if kind == Kind::Q5_1 {
                (half(u16::from_le_bytes([block[2], block[3]])), 4, 0)
            } else {
                (0.0, 2, 16)
            };
            let high = u32::from_le_bytes(block[at..at + 4].try_into().expect("4 bytes"));
            for (i, &b) in block[at + 4..at + 20].iter().enumerate() {
                let low = (b & 15) | ((high >> i & 1) as u8) << 4;
                let up = (b >> 4) | ((high >> (i + 16) & 1) as u8) << 4;
                out[i] = f32::from(low as i8 - bias) * scale + min;
                out[i + 16] = f32::from(up as i8 - bias) * scale + min;
            }
        }
        Kind::F32 | Kind::F16 => unreachable!("not a block type"),
    }
}

/// Q4_0 and Q5_0 values are small integers times the block's scale, so Q8_0 holds them exactly.
fn as_q8(kind: Kind, data: &[u8]) -> Option<Vec<u8>> {
    let bias = match kind {
        Kind::Q8_0 => return Some(data.to_vec()),
        Kind::Q4_0 => 8,
        Kind::Q5_0 => 16,
        _ => return None,
    };
    let (_, bytes) = kind.block();
    let mut out = vec![0u8; data.len() / bytes * Q8_BLOCK];
    for (src, dst) in data.chunks_exact(bytes).zip(out.chunks_exact_mut(Q8_BLOCK)) {
        dst[..2].copy_from_slice(&src[..2]);
        let (high, qs) = if kind == Kind::Q5_0 {
            (u32::from_le_bytes(src[2..6].try_into().expect("4 bytes")), &src[6..22])
        } else {
            (0, &src[2..18])
        };
        for (i, &b) in qs.iter().enumerate() {
            let low = (b & 15) | ((high >> i & 1) as u8) << 4;
            let up = (b >> 4) | ((high >> (i + 16) & 1) as u8) << 4;
            dst[2 + i] = (low as i8 - bias) as u8;
            dst[18 + i] = (up as i8 - bias) as u8;
        }
    }
    Some(out)
}

/// Every value of the tensor as floats.
pub fn floats(t: &Tensor) -> Vec<f32> {
    match t.kind {
        Kind::F32 => t.data.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().expect("4 bytes"))).collect(),
        Kind::F16 => t.data.chunks_exact(2).map(|b| half(u16::from_le_bytes([b[0], b[1]]))).collect(),
        kind => {
            let (_, bytes) = kind.block();
            let mut out = Vec::with_capacity(t.ne.iter().product());
            let mut block = [0f32; 32];
            for src in t.data.chunks_exact(bytes) {
                block_floats(kind, src, &mut block);
                out.extend_from_slice(&block);
            }
            out
        }
    }
}

/// A `[rows][cols]` weight.
pub enum Weight {
    Float(Panels),
    /// [`q8::pack`]'s layout.
    Q8 { kernel: Kernel, packed: Vec<u8>, rows: usize, cols: usize },
    /// [`q5::pack`]'s layout.
    Q5 { kernel: Kernel, packed: Vec<u8>, rows: usize, cols: usize },
}

/// Room for a Q8 product's quantised inputs.
#[derive(Default)]
pub struct Scratch {
    values: Vec<i8>,
    scale: Vec<f32>,
    sum: Vec<i32>,
}

impl Weight {
    pub fn load(t: &Tensor, rows: usize, cols: usize) -> Result<Weight, Error> {
        if let (Kind::Q5_0, Some(kernel), 0) = (t.kind, q5::best(), cols % 32) {
            let mut packed = vec![0; q5::size(cols, rows)];
            q5::pack(t.data, cols, rows, &mut packed);
            return Ok(Weight::Q5 { kernel, packed, rows, cols });
        }
        if let (Some(kernel), 0) = (q8::best(), cols % 32) {
            if let Some(q) = as_q8(t.kind, t.data) {
                let mut packed = vec![0; q8::size(cols, rows)];
                q8::pack(&q, cols, rows, &mut packed);
                return Ok(Weight::Q8 { kernel, packed, rows, cols });
            }
        }
        Ok(Weight::Float(match t.kind {
            Kind::F32 => Panels::f32(&floats(t), rows, cols),
            Kind::F16 => {
                let halves: Vec<u16> = t.data.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
                Panels::f16(&halves, rows, cols)
            }
            _ => {
                let mut halves = vec![0; rows * cols];
                vector_ai::math::to_halves(&floats(t), &mut halves);
                Panels::f16(&halves, rows, cols)
            }
        }))
    }

    pub fn rows(&self) -> usize {
        match self {
            Weight::Float(p) => p.n(),
            Weight::Q8 { rows, .. } | Weight::Q5 { rows, .. } => *rows,
        }
    }

    pub fn row_into(&self, r: usize, out: &mut [f32]) {
        match self {
            Weight::Float(p) => p.row_into(r, out),
            Weight::Q8 { packed, cols, .. } => q8::row_into(packed, *cols, r, out),
            Weight::Q5 { packed, cols, .. } => q5::row_into(packed, *cols, r, out),
        }
    }

    /// `out[m][rows] = x[m][cols] · wᵀ`.
    pub fn mul(&self, x: &[f32], m: usize, out: &mut [f32], threads: usize, scratch: &mut Scratch) {
        match self {
            Weight::Float(p) => gemm::mul(out, x, m, p, threads),
            Weight::Q8 { kernel, packed, rows, cols } | Weight::Q5 { kernel, packed, rows, cols } => {
                let product = match self {
                    Weight::Q5 { .. } => q5::mul,
                    _ => q8::mul,
                };
                let (rows, cols) = (*rows, *cols);
                assert!(x.len() >= m * cols && out.len() >= m * rows);
                let blocks = cols / 32;
                scratch.values.resize(m * blocks * 32, 0);
                scratch.scale.resize(m * blocks, 0.0);
                scratch.sum.resize(m * blocks, 0);
                let vectors = q8::Vectors {
                    blocks,
                    n: m,
                    values: scratch.values.as_mut_ptr(),
                    scale: scratch.scale.as_mut_ptr(),
                    sum: scratch.sum.as_mut_ptr(),
                };
                let shared = Shared(vectors, out.as_mut_ptr());
                let threads = if m * rows * cols < 1 << 18 { 1 } else { threads.max(1) };
                let tiles = rows.div_ceil(16);
                let jobs = if threads == 1 { 1 } else { (threads * 4).min(tiles) };
                let pool = vector_ai::pool::shared();
                // A few vectors quantise sooner than a worker wakes.
                let parts = if m * cols < 1 << 16 { 1 } else { jobs.min(m) };
                pool.run(parts, |i| {
                    let (vectors, _) = shared.get();
                    for v in m * i / parts..m * (i + 1) / parts {
                        // SAFETY: the scratch holds `m` vectors and each job has its own.
                        unsafe { vectors.set(v, &x[v * cols..(v + 1) * cols]) };
                    }
                });
                pool.run(jobs, |i| {
                    let (vectors, out) = shared.get();
                    // SAFETY: `kernel` was available at load, `out` holds the whole product and
                    // the tile ranges don't overlap.
                    unsafe { product(*kernel, packed, rows, vectors, tiles * i / jobs..tiles * (i + 1) / jobs, out) };
                });
            }
        }
    }
}

struct Shared(q8::Vectors, *mut f32);
// SAFETY: each job writes its own vectors and rows.
unsafe impl Sync for Shared {}

impl Shared {
    fn get(&self) -> (q8::Vectors, *mut f32) {
        (self.0, self.1)
    }
}

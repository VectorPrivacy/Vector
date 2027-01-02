//! Whisper's pipelines beside the shared matrix products, and its queue of dispatches.

use std::sync::Arc;

pub use vector_ai::gpu::{Format, Numbers};
use vector_ai::gpu::{Card, Products};
use wgpu::{Buffer, ComputePipeline};

use super::{Inner, shaders};
use crate::Error;

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Mul(Format),
    Embed(Format),
    /// [`Op::Mul`] of one row against very many.
    Long(Format),
    /// A weight written out as half floats.
    Unpacked(Format),
    Gelu,
    Add,
    Norm,
    Columns,
    Pack,
    ScoresF32,
    ScoresCross,
    ScoresCached,
    Softmax,
    WeighF32,
    WeighF16,
    /// [`Op::Mul`] a tile at a time, in Metal.
    Product(Format),
    /// Attention over the audio in one pass, in Metal.
    Attention,
    /// [`Op::Mul`] of a few rows, in Metal.
    Matvec(Format),
    /// A query's whole attention over half-float keys, in Metal.
    AttendOne,
}

const FORMATS: [Format; 4] = [Format::F16, Format::Q8, Format::Q5, Format::Q4];

const PLAIN: [&str; 12] = [
    "gelu",
    "add",
    "norm",
    "columns",
    "pack",
    "scores_f32",
    "scores_cross",
    "scores_cached",
    "softmax",
    "weigh_f32",
    "weigh_f16",
    "attend_one",
];

pub struct Pipelines {
    products: Products,
    plain: Vec<ComputePipeline>,
    metal: Option<Metal>,
    /// [`Op::Attention`] on the card's matrix units.
    tiled: Option<ComputePipeline>,
}

struct Metal {
    attention: ComputePipeline,
    norm: ComputePipeline,
    softmax: ComputePipeline,
    weigh_f32: ComputePipeline,
    weigh_f16: ComputePipeline,
    attend_one: ComputePipeline,
}

impl Metal {
    const SOURCE: &str = include_str!("kernels.metal");
    /// Kernels a single SIMD group runs.
    const SINGLE: [&str; 5] = ["attention", "norm", "softmax_rows", "weigh_rows_f32", "weigh_rows_f16"];

    fn new(card: &Card) -> Metal {
        let entries = Self::SINGLE.into_iter().map(|name| (name, 32)).chain([("attend_one", 256)]).collect();
        // SAFETY: the source is ours, and its bindings are the layout's.
        let module = unsafe { card.metal_module(Self::SOURCE.into(), entries) };
        let pipeline = |entry| card.pipeline(&module, entry);
        Metal {
            attention: pipeline("attention"),
            norm: pipeline("norm"),
            softmax: pipeline("softmax_rows"),
            weigh_f32: pipeline("weigh_rows_f32"),
            weigh_f16: pipeline("weigh_rows_f16"),
            attend_one: pipeline("attend_one"),
        }
    }

    /// The kernel run in place of a WGSL one, over the same workgroups but for the weighing.
    fn replaces(&self, op: Op) -> Option<&ComputePipeline> {
        Some(match op {
            Op::Attention => &self.attention,
            Op::Norm => &self.norm,
            Op::Softmax => &self.softmax,
            Op::WeighF32 => &self.weigh_f32,
            Op::WeighF16 => &self.weigh_f16,
            Op::AttendOne => &self.attend_one,
            _ => return None,
        })
    }
}

impl Pipelines {
    pub fn new(card: &Card) -> Pipelines {
        let products = Products::new(card, &FORMATS);
        // SAFETY: every index the shaders form is bounded by the numbers they are told, which
        // the engine takes from the sizes of the buffers it binds.
        let ops = unsafe { card.module([shaders::COMMON, shaders::OPS].concat()) };
        let plain = PLAIN.iter().map(|entry| card.pipeline(&ops, entry)).collect();
        let metal = card.metal.then(|| Metal::new(card));
        // SAFETY: as above.
        let tiled = card.tiles.then(|| card.pipeline(&unsafe { card.module(shaders::coop_attention()) }, "attention"));
        Pipelines { products, plain, metal, tiled }
    }

    /// Whether [`Op::Product`] runs on matrix units, for a matrix `k` wide.
    pub fn has_tiles(&self, k: usize) -> bool {
        self.products.tiled().is_some() && k % 16 == 0
    }

    /// Whether [`Op::Attention`] may be run.
    pub fn has_attention(&self) -> bool {
        self.metal.is_some() || self.tiled.is_some()
    }

    /// Whether the ops only Metal has may be run.
    pub fn has_metal(&self) -> bool {
        self.metal.is_some()
    }

    fn get(&self, op: Op) -> &ComputePipeline {
        if let Some(pipeline) = self.metal.as_ref().and_then(|metal| metal.replaces(op)) {
            return pipeline;
        }
        const ONLY: &str = "only chosen where there is one";
        let plain = match op {
            Op::Mul(f) => return self.products.mul(f),
            Op::Embed(f) => return self.products.embed(f),
            Op::Matvec(f) => return self.products.metal(f).map_or_else(|| self.products.matvec(f), |(_, matvec)| matvec),
            Op::Long(f) => return self.products.long(f),
            Op::Unpacked(f) => return self.products.unpacked(f),
            Op::Product(f) => return self.products.metal(f).map(|(product, _)| product).or(self.products.tiled()).expect(ONLY),
            Op::Attention => return self.tiled.as_ref().expect(ONLY),
            Op::AttendOne => 11,
            Op::Gelu => 0,
            Op::Add => 1,
            Op::Norm => 2,
            Op::Columns => 3,
            Op::Pack => 4,
            Op::ScoresF32 => 5,
            Op::ScoresCross => 6,
            Op::ScoresCached => 7,
            Op::Softmax => 8,
            Op::WeighF32 => 9,
            Op::WeighF16 => 10,
        };
        &self.plain[plain]
    }
}

/// The work waiting to be sent to the card.
pub struct Queue {
    gpu: Arc<Inner>,
    queue: vector_ai::gpu::Queue,
}

impl Queue {
    pub fn new(gpu: Arc<Inner>) -> Queue {
        let queue = vector_ai::gpu::Queue::new(gpu.card.clone());
        Queue { gpu, queue }
    }

    pub fn has_tiles(&self, k: usize) -> bool {
        self.gpu.pipelines.has_tiles(k)
    }

    pub fn has_attention(&self) -> bool {
        self.gpu.pipelines.has_attention()
    }

    pub fn has_metal(&self) -> bool {
        self.gpu.pipelines.has_metal()
    }

    /// Forgets the bind groups, for when buffers they name are replaced.
    pub fn forget(&mut self) {
        self.queue.forget();
    }

    /// Runs `op` over `groups` workgroups; `bound` are the shader's bindings 1 to 4.
    pub fn run(&mut self, op: Op, bound: [Option<&Buffer>; 4], numbers: Numbers, groups: [u32; 3]) {
        let [a, b, c, d] = bound;
        self.run_five(op, [a, b, c, d, None], numbers, groups);
    }

    /// [`Queue::run`] with a fifth binding.
    pub fn run_five(&mut self, op: Op, bound: [Option<&Buffer>; 5], numbers: Numbers, groups: [u32; 3]) {
        self.queue.run(self.gpu.pipelines.get(op), bound, numbers, groups);
    }

    pub fn copy(&mut self, from: &Buffer, at: u64, to: &Buffer, into: u64, len: u64) {
        self.queue.copy(from, at, to, into, len);
    }

    /// Sends what is waiting to the card.
    pub fn submit(&mut self) {
        self.queue.submit();
    }

    /// Submits, then reads the first `len` bytes of `staging` once the card has finished.
    pub async fn read(&mut self, staging: &Buffer, len: u64, out: &mut Vec<u8>) -> Result<(), Error> {
        self.queue.read(staging, len, out).await.map_err(Error::Gpu)
    }
}

//! Pipelines, and a list of dispatches and copies sent to the card as one submission.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use wgpu::{Buffer, BufferUsages};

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

/// How a weight is packed on the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    F16,
    Q8,
    Q5,
    Q4,
}

const FORMATS: [(Format, &str); 4] =
    [(Format::F16, shaders::F16), (Format::Q8, shaders::Q8), (Format::Q5, shaders::Q5), (Format::Q4, shaders::Q4)];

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
    layout: wgpu::BindGroupLayout,
    weighted: [[wgpu::ComputePipeline; 5]; 4],
    plain: Vec<wgpu::ComputePipeline>,
    metal: Option<Metal>,
    /// [`Op::Product`] on the card's matrix units.
    /// [`Op::Product`] and [`Op::Attention`] on the card's matrix units.
    tiled: Option<Tiled>,
    /// Whether [`Op::Mul`] multiplies in half floats.
    half: bool,
    /// Bound where a shader reads nothing.
    empty: Buffer,
}

struct Tiled {
    product: wgpu::ComputePipeline,
    attention: wgpu::ComputePipeline,
}

struct Metal {
    products: [wgpu::ComputePipeline; 4],
    matvecs: [wgpu::ComputePipeline; 4],
    attention: wgpu::ComputePipeline,
    norm: wgpu::ComputePipeline,
    softmax: wgpu::ComputePipeline,
    weigh_f32: wgpu::ComputePipeline,
    weigh_f16: wgpu::ComputePipeline,
    attend_one: wgpu::ComputePipeline,
}

impl Metal {
    const SOURCE: &str = include_str!("kernels.metal");
    const PRODUCTS: [&str; 4] = ["product_f16", "product_q8", "product_q5", "product_q4"];
    const MATVECS: [&str; 4] = ["matvec_f16", "matvec_q8", "matvec_q5", "matvec_q4"];
    /// Kernels a single SIMD group runs.
    const SINGLE: [&str; 6] = ["attention", "norm", "softmax_rows", "weigh_rows_f32", "weigh_rows_f16", "matvec_f16"];

    fn new(device: &wgpu::Device, layout: &wgpu::PipelineLayout) -> Metal {
        let entry = |name: &'static str, width| wgpu::PassthroughShaderEntryPoint { name: name.into(), workgroup_size: (width, 1, 1) };
        let products = Self::PRODUCTS.into_iter().map(|name| entry(name, 128)).chain([entry("attend_one", 256)]);
        let single = Self::SINGLE.into_iter().chain(Self::MATVECS.into_iter().skip(1)).map(|name| entry(name, 32));
        // SAFETY: the source is ours, and its bindings are the layout's.
        let module = unsafe {
            device.create_shader_module_passthrough(wgpu::ShaderModuleDescriptorPassthrough {
                label: None,
                entry_points: products.chain(single).collect::<Vec<_>>().into(),
                msl: Some(Self::SOURCE.into()),
                ..Default::default()
            })
        };
        let pipeline = |entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(layout),
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        Metal {
            products: Self::PRODUCTS.map(pipeline),
            matvecs: Self::MATVECS.map(pipeline),
            attention: pipeline("attention"),
            norm: pipeline("norm"),
            softmax: pipeline("softmax_rows"),
            weigh_f32: pipeline("weigh_rows_f32"),
            weigh_f16: pipeline("weigh_rows_f16"),
            attend_one: pipeline("attend_one"),
        }
    }

    /// The kernel run in place of a WGSL one, over the same workgroups but for the weighing.
    fn replaces(&self, op: Op) -> Option<&wgpu::ComputePipeline> {
        Some(match op {
            Op::Product(f) => &self.products[f as usize],
            Op::Matvec(f) => &self.matvecs[f as usize],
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
    pub fn new(device: &wgpu::Device, metal: bool, tiles: bool) -> Pipelines {
        let entry = |binding, ty, dynamic| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer { ty, has_dynamic_offset: dynamic, min_binding_size: None },
            count: None,
        };
        let read = wgpu::BufferBindingType::Storage { read_only: true };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                entry(0, wgpu::BufferBindingType::Uniform, true),
                entry(1, read, false),
                entry(2, read, false),
                entry(3, read, false),
                entry(4, wgpu::BufferBindingType::Storage { read_only: false }, false),
                entry(5, read, false),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = |source: String| {
            let descriptor = wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(source.into()) };
            // SAFETY: every index the shaders form is bounded by the numbers they are told, which
            // the engine takes from the sizes of the buffers it binds.
            unsafe { device.create_shader_module_trusted(descriptor, wgpu::ShaderRuntimeChecks::unchecked()) }
        };
        let pipeline = |module: &wgpu::ShaderModule, entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&pipeline_layout),
                module,
                entry_point: Some(entry),
                compilation_options: wgpu::PipelineCompilationOptions { zero_initialize_workgroup_memory: false, ..Default::default() },
                cache: None,
            })
        };
        let half = device.features().contains(wgpu::Features::SHADER_F16);
        let weighted = FORMATS.map(|(_, quad)| {
            let enable = if half { "enable f16;\n" } else { "" };
            let product = shaders::product(half);
            let module = module([enable, shaders::COMMON, shaders::BINDINGS, shaders::WEIGHTED, &product, quad].concat());
            [pipeline(&module, "mul"), pipeline(&module, "embed"), pipeline(&module, "matvec"), pipeline(&module, "long"), pipeline(&module, "unpacked")]
        });
        let ops = module([shaders::COMMON, shaders::OPS].concat());
        let plain = PLAIN.iter().map(|entry| pipeline(&ops, entry)).collect();
        let empty = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 64,
            usage: BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let metal = metal.then(|| Metal::new(device, &pipeline_layout));
        let tiled = tiles.then(|| Tiled {
            product: pipeline(&module(shaders::coop_product()), "product"),
            attention: pipeline(&module(shaders::coop_attention()), "attention"),
        });
        Pipelines { layout, weighted, plain, metal, tiled, half, empty }
    }

    #[cfg(test)]
    pub fn multiplies_halves(&self) -> bool {
        self.half
    }

    /// Whether [`Op::Product`] runs on matrix units, for a matrix `k` wide.
    pub fn has_tiles(&self, k: usize) -> bool {
        self.tiled.is_some() && k % 16 == 0
    }

    /// Whether [`Op::Attention`] may be run.
    pub fn has_attention(&self) -> bool {
        self.metal.is_some() || self.tiled.is_some()
    }

    /// Whether the ops only Metal has may be run.
    pub fn has_metal(&self) -> bool {
        self.metal.is_some()
    }

    fn get(&self, op: Op) -> &wgpu::ComputePipeline {
        if let Some(pipeline) = self.metal.as_ref().and_then(|metal| metal.replaces(op)) {
            return pipeline;
        }
        if let (Op::Product(_), Some(tiled)) = (op, &self.tiled) {
            return &tiled.product;
        }
        if let (Op::Attention, Some(tiled)) = (op, &self.tiled) {
            return &tiled.attention;
        }
        let plain = match op {
            Op::Mul(f) => return &self.weighted[f as usize][0],
            Op::Embed(f) => return &self.weighted[f as usize][1],
            Op::Matvec(f) => return &self.weighted[f as usize][2],
            Op::Long(f) => return &self.weighted[f as usize][3],
            Op::Unpacked(f) => return &self.weighted[f as usize][4],
            Op::Product(_) | Op::Attention => unreachable!("only chosen where there is one"),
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

/// A dispatch's numbers, the shaders' `P`.
#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Numbers {
    pub m: u32,
    pub n: u32,
    pub k: u32,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
    pub e: u32,
    pub s: f32,
    pub f: u32,
    pub g: u32,
    pub h: u32,
}

/// Room between two dispatches' numbers, the strictest alignment a card asks.
const STRIDE: usize = 256;
/// Dispatches one submission holds.
const STEPS: usize = 2048;

type Bound = [Option<Buffer>; 5];

enum Step {
    Run { op: Op, bound: [Buffer; 5], groups: [u32; 3] },
    Copy { from: Buffer, at: u64, to: Buffer, into: u64, len: u64 },
}

/// The work waiting to be sent, and the bind groups made for it so far.
pub struct Queue {
    gpu: Arc<Inner>,
    steps: Vec<Step>,
    numbers: Vec<u8>,
    uniforms: Buffer,
    groups: HashMap<[Buffer; 5], wgpu::BindGroup>,
}

impl Queue {
    pub fn new(gpu: Arc<Inner>) -> Queue {
        let uniforms = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (STEPS * STRIDE) as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Queue { gpu, steps: Vec::new(), numbers: Vec::new(), uniforms, groups: HashMap::new() }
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
        self.groups.clear();
    }

    /// Runs `op` over `groups` workgroups; `bound` are the shader's bindings 1 to 4.
    pub fn run(&mut self, op: Op, bound: [Option<&Buffer>; 4], numbers: Numbers, groups: [u32; 3]) {
        let [a, b, c, d] = bound;
        self.run_five(op, [a, b, c, d, None], numbers, groups);
    }

    /// [`Queue::run`] with a fifth binding.
    pub fn run_five(&mut self, op: Op, bound: [Option<&Buffer>; 5], numbers: Numbers, groups: [u32; 3]) {
        if self.numbers.len() == STEPS * STRIDE {
            self.submit();
        }
        let bound: Bound = bound.map(|b| b.cloned());
        let bound = bound.map(|b| b.unwrap_or_else(|| self.gpu.pipelines.empty.clone()));
        let at = self.numbers.len();
        self.numbers.resize(at + STRIDE, 0);
        self.numbers[at..at + size_of::<Numbers>()].copy_from_slice(bytemuck::bytes_of(&numbers));
        self.steps.push(Step::Run { op, bound, groups });
    }

    pub fn copy(&mut self, from: &Buffer, at: u64, to: &Buffer, into: u64, len: u64) {
        self.steps.push(Step::Copy { from: from.clone(), at, to: to.clone(), into, len });
    }

    /// Sends what is waiting to the card.
    pub fn submit(&mut self) {
        if self.steps.is_empty() {
            return;
        }
        let device = &self.gpu.device;
        if !self.numbers.is_empty() {
            self.gpu.queue.write_buffer(&self.uniforms, 0, &self.numbers);
        }
        let pipelines = &self.gpu.pipelines;
        let mut encoder = device.create_command_encoder(&Default::default());
        let mut dispatched = 0;
        let mut steps = self.steps.drain(..).peekable();
        while let Some(step) = steps.peek() {
            if let Step::Copy { .. } = step {
                let Some(Step::Copy { from, at, to, into, len }) = steps.next() else { unreachable!() };
                encoder.copy_buffer_to_buffer(&from, at, &to, into, len);
                continue;
            }
            let mut pass = encoder.begin_compute_pass(&Default::default());
            while let Some(Step::Run { .. }) = steps.peek() {
                let Some(Step::Run { op, bound, groups }) = steps.next() else { unreachable!() };
                let uniforms = &self.uniforms;
                let group = self.groups.entry(bound).or_insert_with_key(|bound| {
                    let mut entries = vec![wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: uniforms,
                            offset: 0,
                            size: wgpu::BufferSize::new(size_of::<Numbers>() as u64),
                        }),
                    }];
                    entries.extend(
                        bound.iter().zip(1..).map(|(b, binding)| wgpu::BindGroupEntry { binding, resource: b.as_entire_binding() }),
                    );
                    device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pipelines.layout, entries: &entries })
                });
                pass.set_pipeline(pipelines.get(op));
                pass.set_bind_group(0, &*group, &[(dispatched * STRIDE) as u32]);
                pass.dispatch_workgroups(groups[0], groups[1], groups[2]);
                dispatched += 1;
            }
        }
        drop(steps);
        self.numbers.clear();
        self.gpu.queue.submit([encoder.finish()]);
    }

    /// Submits, then reads the first `len` bytes of `staging` once the card has finished.
    pub async fn read(&mut self, staging: &Buffer, len: u64, out: &mut Vec<u8>) -> Result<(), Error> {
        self.submit();
        let slice = staging.slice(..len);
        let mapped = Mapped::default();
        let tell = mapped.0.clone();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let mut state = tell.lock().unwrap_or_else(|e| e.into_inner());
            state.0 = Some(result);
            if let Some(waker) = state.1.take() {
                waker.wake();
            }
        });
        // A browser answers from its event loop; elsewhere the wait is ours to drive.
        #[cfg(not(target_family = "wasm"))]
        self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| Error::Gpu(e.to_string()))?;
        mapped.await.map_err(|e| Error::Gpu(e.to_string()))?;
        self.gpu.check()?;
        out.clear();
        out.extend_from_slice(&slice.get_mapped_range().map_err(|e| Error::Gpu(e.to_string()))?);
        staging.unmap();
        Ok(())
    }
}

type Answer = (Option<Result<(), wgpu::BufferAsyncError>>, Option<Waker>);

#[derive(Default)]
struct Mapped(Arc<Mutex<Answer>>);

impl Future for Mapped {
    type Output = Result<(), wgpu::BufferAsyncError>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        match state.0.take() {
            Some(result) => Poll::Ready(result),
            None => {
                state.1 = Some(context.waker().clone());
                Poll::Pending
            }
        }
    }
}

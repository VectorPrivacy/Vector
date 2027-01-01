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

const PLAIN: [&str; 11] = [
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
];

pub struct Pipelines {
    layout: wgpu::BindGroupLayout,
    weighted: [[wgpu::ComputePipeline; 2]; 4],
    plain: Vec<wgpu::ComputePipeline>,
    /// Bound where a shader reads nothing.
    empty: Buffer,
}

impl Pipelines {
    pub fn new(device: &wgpu::Device) -> Pipelines {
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
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = |source: String| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
        };
        let pipeline = |module: &wgpu::ShaderModule, entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&pipeline_layout),
                module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let weighted = FORMATS.map(|(_, quad)| {
            let module = module([shaders::COMMON, shaders::WEIGHTED, quad].concat());
            [pipeline(&module, "mul"), pipeline(&module, "embed")]
        });
        let ops = module([shaders::COMMON, shaders::OPS].concat());
        let plain = PLAIN.iter().map(|entry| pipeline(&ops, entry)).collect();
        let empty = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 64,
            usage: BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        Pipelines { layout, weighted, plain, empty }
    }

    fn get(&self, op: Op) -> &wgpu::ComputePipeline {
        let plain = match op {
            Op::Mul(f) => return &self.weighted[f as usize][0],
            Op::Embed(f) => return &self.weighted[f as usize][1],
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

type Bound = [Option<Buffer>; 4];

enum Step {
    Run { op: Op, bound: [Buffer; 4], groups: [u32; 3] },
    Copy { from: Buffer, at: u64, to: Buffer, into: u64, len: u64 },
}

/// The work waiting to be sent, and the bind groups made for it so far.
pub struct Queue {
    gpu: Arc<Inner>,
    steps: Vec<Step>,
    numbers: Vec<u8>,
    uniforms: Buffer,
    groups: HashMap<[Buffer; 4], wgpu::BindGroup>,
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

    /// Forgets the bind groups, for when buffers they name are replaced.
    pub fn forget(&mut self) {
        self.groups.clear();
    }

    /// Runs `op` over `groups` workgroups; `bound` are the shader's bindings 1 to 4.
    pub fn run(&mut self, op: Op, bound: [Option<&Buffer>; 4], numbers: Numbers, groups: [u32; 3]) {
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

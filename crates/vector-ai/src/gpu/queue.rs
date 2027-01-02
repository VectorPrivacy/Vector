//! Dispatches and copies gathered and sent to the card as one submission.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use wgpu::{Buffer, BufferUsages, ComputePipeline};

use super::Card;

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

type Bound = [Buffer; 5];

enum Step {
    Run { pipeline: ComputePipeline, bound: Bound, groups: [u32; 3] },
    Copy { from: Buffer, at: u64, to: Buffer, into: u64, len: u64 },
}

/// The work waiting to be sent, and the bind groups made for it so far.
pub struct Queue {
    card: Arc<Card>,
    steps: Vec<Step>,
    numbers: Vec<u8>,
    uniforms: Buffer,
    groups: HashMap<Bound, wgpu::BindGroup>,
}

impl Queue {
    pub fn new(card: Arc<Card>) -> Queue {
        let uniforms = card.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (STEPS * STRIDE) as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Queue { card, steps: Vec::new(), numbers: Vec::new(), uniforms, groups: HashMap::new() }
    }

    /// Forgets the bind groups, for when buffers they name are replaced.
    pub fn forget(&mut self) {
        self.groups.clear();
    }

    /// Runs `pipeline` over `groups` workgroups; `bound` are the shader's bindings 1 to 5.
    pub fn run(&mut self, pipeline: &ComputePipeline, bound: [Option<&Buffer>; 5], numbers: Numbers, groups: [u32; 3]) {
        if self.numbers.len() == STEPS * STRIDE {
            self.submit();
        }
        let bound = bound.map(|b| b.unwrap_or(&self.card.empty).clone());
        let at = self.numbers.len();
        self.numbers.resize(at + STRIDE, 0);
        self.numbers[at..at + size_of::<Numbers>()].copy_from_slice(bytemuck::bytes_of(&numbers));
        self.steps.push(Step::Run { pipeline: pipeline.clone(), bound, groups });
    }

    pub fn copy(&mut self, from: &Buffer, at: u64, to: &Buffer, into: u64, len: u64) {
        self.steps.push(Step::Copy { from: from.clone(), at, to: to.clone(), into, len });
    }

    /// Sends what is waiting to the card.
    pub fn submit(&mut self) {
        if self.steps.is_empty() {
            return;
        }
        let device = &self.card.device;
        if !self.numbers.is_empty() {
            self.card.queue.write_buffer(&self.uniforms, 0, &self.numbers);
        }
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
                let Some(Step::Run { pipeline, bound, groups }) = steps.next() else { unreachable!() };
                let (uniforms, layout) = (&self.uniforms, &self.card.layout);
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
                    device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
                });
                pass.set_pipeline(&pipeline);
                pass.set_bind_group(0, &*group, &[(dispatched * STRIDE) as u32]);
                pass.dispatch_workgroups(groups[0], groups[1], groups[2]);
                dispatched += 1;
            }
        }
        drop(steps);
        self.numbers.clear();
        self.card.queue.submit([encoder.finish()]);
    }

    /// Submits, then reads the first `len` bytes of `staging` once the card has finished.
    pub async fn read(&mut self, staging: &Buffer, len: u64, out: &mut Vec<u8>) -> Result<(), String> {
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
        self.card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        mapped.await.map_err(|e| e.to_string())?;
        self.card.check()?;
        out.clear();
        out.extend_from_slice(&slice.get_mapped_range().map_err(|e| e.to_string())?);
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

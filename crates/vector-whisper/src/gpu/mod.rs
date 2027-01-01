//! The network on a graphics card, through the same `wgpu` the client draws with.

mod engine;
mod run;
mod shaders;
mod weights;

pub use engine::Engine;
pub use weights::Loaded;

use std::sync::Arc;

use crate::Error;
use run::Pipelines;

/// A graphics card, ready to load models onto. Cheap to clone.
#[derive(Clone)]
pub struct Gpu {
    pub(crate) inner: Arc<Inner>,
}

pub(crate) struct Inner {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub pipelines: Pipelines,
    pub name: String,
}

impl Gpu {
    /// The machine's fastest card.
    #[cfg(not(target_family = "wasm"))]
    pub fn new() -> Result<Gpu, Error> {
        crate::block_on(Gpu::request())
    }

    pub async fn request() -> Result<Gpu, Error> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
            .map_err(|_| Error::Gpu("there is no graphics card to use".into()))?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("whisper"),
                required_limits: adapter.limits(),
                memory_hints: wgpu::MemoryHints::Performance,
                ..Default::default()
            })
            .await
            .map_err(|e| Error::Gpu(e.to_string()))?;
        let pipelines = Pipelines::new(&device);
        Ok(Gpu { inner: Arc::new(Inner { device, queue, pipelines, name: adapter.get_info().name }) })
    }

    pub fn name(&self) -> &str {
        &self.inner.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file::{Kind, Tensor};
    use run::{Numbers, Op, Queue};

    /// Bytes of a quantised or half tensor with no particular meaning.
    fn noise(kind: Kind, values: usize) -> Vec<u8> {
        let (per, bytes) = kind.block();
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut data = vec![0u8; values / per * bytes];
        for b in &mut data {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            *b = (seed >> 32) as u8;
        }
        // Scales and minima are half floats: keep them small and finite.
        if per > 1 {
            for block in data.chunks_exact_mut(bytes) {
                block[..2].copy_from_slice(&vector_ai::q4::to_half(0.03).to_le_bytes());
            }
        } else {
            for half in data.chunks_exact_mut(2) {
                half[1] = 0x3c | (half[1] & 0x83);
            }
        }
        data
    }

    /// Each format's decoding in the shaders against the same weights as plain floats.
    #[test]
    fn products_match_plain_arithmetic() {
        let Ok(gpu) = Gpu::new() else {
            eprintln!("no graphics card: skipped");
            return;
        };
        let (rows, cols, m) = (96, 64, 7);
        let x: Vec<f32> = (0..m * cols).map(|i| ((i * 37 % 101) as f32 - 50.0) / 50.0).collect();
        for kind in [Kind::F16, Kind::Q8_0, Kind::Q5_0, Kind::Q4_0] {
            let data = noise(kind, rows * cols);
            let tensor = Tensor { kind, ne: [cols, rows, 1], data: &data };
            let floats = crate::weights::floats(&tensor);
            let g = &gpu.inner;
            let w = weights::weight(g, &tensor, rows, cols);
            let input = weights::upload(g, bytemuck::cast_slice(&x));
            let buffer = |usage| {
                g.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (4 * m * rows) as u64, usage, mapped_at_creation: false })
            };
            let out = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
            let staging = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
            let mut queue = Queue::new(g.clone());
            let numbers = Numbers { m: m as u32, n: rows as u32, k: cols as u32, ..Default::default() };
            let groups = [rows.div_ceil(64) as u32, m.div_ceil(4) as u32, 1];
            queue.run(Op::Mul(w.format), [Some(&w.buffer), Some(&input), None, Some(&out)], numbers, groups);
            queue.copy(&out, 0, &staging, 0, out.size());
            let mut bytes = Vec::new();
            crate::block_on(queue.read(&staging, out.size(), &mut bytes)).unwrap();
            let got: Vec<f32> = bytemuck::pod_collect_to_vec(&bytes);
            for i in 0..m {
                for r in 0..rows {
                    let want: f32 = (0..cols).map(|c| floats[r * cols + c] * x[i * cols + c]).sum();
                    let got = got[i * rows + r];
                    assert!((got - want).abs() <= 1e-4 * (1.0 + want.abs()), "{kind:?} [{i}][{r}]: {got} not {want}");
                }
            }
        }
    }
}

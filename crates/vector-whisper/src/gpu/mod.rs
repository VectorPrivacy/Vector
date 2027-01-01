//! The network on a graphics card, through the same `wgpu` the client draws with.

mod engine;
mod run;
mod shaders;
mod weights;

pub use engine::Engine;
pub use weights::Loaded;

use std::sync::{Arc, Mutex};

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
    software: bool,
    /// What the card first refused or lost.
    failed: Arc<Mutex<Option<String>>>,
}

impl Inner {
    /// An error once the card has failed: what it was given since is void.
    pub fn check(&self) -> Result<(), Error> {
        match &*self.failed.lock().unwrap_or_else(|e| e.into_inner()) {
            Some(why) => Err(Error::Gpu(why.clone())),
            None => Ok(()),
        }
    }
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
        let info = adapter.get_info();
        let passthrough = adapter.features() & wgpu::Features::PASSTHROUGH_SHADERS;
        // The Metal kernels need `simdgroup_matrix` and SIMD groups of 32, which Apple's own
        // cards have and the others in a Mac may not.
        let metal = info.backend == wgpu::Backend::Metal
            && info.name.starts_with("Apple")
            && !passthrough.is_empty()
            && adapter.features().contains(wgpu::Features::EXPERIMENTAL_COOPERATIVE_MATRIX);
        let tiles = !metal && shaders::has_tiles(&adapter);
        let wanted = if tiles { wgpu::Features::EXPERIMENTAL_COOPERATIVE_MATRIX | wgpu::Features::SHADER_F16 } else { adapter.features() & wgpu::Features::SHADER_F16 };
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("whisper"),
                required_features: passthrough | wanted,
                // SAFETY: passthrough is used for our own Metal kernels only, and cooperative matrices by
                // shaders that stay inside their bindings.
                experimental_features: unsafe { wgpu::ExperimentalFeatures::enabled() },
                required_limits: adapter.limits(),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await
            .map_err(|e| Error::Gpu(e.to_string()))?;
        // wgpu panics on errors nothing takes: running out of memory has to reach the caller instead.
        let failed = Arc::new(Mutex::new(None));
        let told = failed.clone();
        let record = move |why: String| {
            told.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert(why);
        };
        let lost = record.clone();
        device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| record(e.to_string())));
        device.set_device_lost_callback(move |reason, why| {
            if reason != wgpu::DeviceLostReason::Destroyed {
                lost(format!("the device was lost: {why}"));
            }
        });
        let pipelines = Pipelines::new(&device, metal, tiles);
        let software = info.device_type == wgpu::DeviceType::Cpu;
        let inner = Inner { device, queue, pipelines, name: info.name, software, failed };
        inner.check()?;
        Ok(Gpu { inner: Arc::new(inner) })
    }

    /// Whether the "card" is a program on the processor, which our own kernels beat.
    pub fn is_software(&self) -> bool {
        self.inner.software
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
            let groups = [rows.div_ceil(shaders::BLOCK_N) as u32, m.div_ceil(shaders::BLOCK_M) as u32, 1];
            queue.run(Op::Mul(w.format), [Some(&w.buffer), Some(&input), None, Some(&out)], numbers, groups);
            queue.copy(&out, 0, &staging, 0, out.size());
            let mut bytes = Vec::new();
            crate::block_on(queue.read(&staging, out.size(), &mut bytes)).unwrap();
            let got: Vec<f32> = bytemuck::pod_collect_to_vec(&bytes);
            for i in 0..m {
                for r in 0..rows {
                    let want: f32 = (0..cols).map(|c| floats[r * cols + c] * x[i * cols + c]).sum();
                    let got = got[i * rows + r];
                    // Where it multiplies in half floats, the bound follows the size of the terms.
                    let size: f32 = (0..cols).map(|c| (floats[r * cols + c] * x[i * cols + c]).abs()).sum();
                    let bound = if g.device.features().contains(wgpu::Features::SHADER_F16) { 1e-3 * (1.0 + size) } else { 1e-4 * (1.0 + want.abs()) };
                    assert!((got - want).abs() <= bound, "{kind:?} [{i}][{r}]: {got} not {want}");
                }
            }
        }
    }

    /// Runs one op and reads its output back.
    fn floats(g: &Arc<Inner>, op: Op, bound: [Option<&wgpu::Buffer>; 3], len: usize, numbers: Numbers, groups: [u32; 3]) -> Vec<f32> {
        let buffer = |usage| {
            g.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 4 * len as u64, usage, mapped_at_creation: false })
        };
        let out = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
        let staging = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
        let mut queue = Queue::new(g.clone());
        queue.run(op, [bound[0], bound[1], bound[2], Some(&out)], numbers, groups);
        queue.copy(&out, 0, &staging, 0, out.size());
        let mut bytes = Vec::new();
        crate::block_on(queue.read(&staging, out.size(), &mut bytes)).unwrap();
        bytemuck::pod_collect_to_vec(&bytes)
    }

    fn values(len: usize, step: usize) -> Vec<f32> {
        (0..len).map(|i| ((i * step % 101) as f32 - 50.0) / 50.0).collect()
    }

    /// The tiled product over sizes that aren't whole tiles.
    #[test]
    fn tiled_products_match_plain_arithmetic() {
        let Ok(gpu) = Gpu::new() else { return };
        let g = &gpu.inner;
        if !g.pipelines.has_metal() {
            return;
        }
        let (rows, cols, m) = (96 + 32, 160, 150);
        let x = values(m * cols, 37);
        let bias = values(rows, 11);
        for kind in [Kind::F16, Kind::Q8_0, Kind::Q5_0, Kind::Q4_0] {
            let data = noise(kind, rows * cols);
            let tensor = Tensor { kind, ne: [cols, rows, 1], data: &data };
            let floats_ = crate::weights::floats(&tensor);
            let w = weights::weight(g, &tensor, rows, cols);
            let input = weights::upload(g, bytemuck::cast_slice(&x));
            let added = weights::upload(g, bytemuck::cast_slice(&bias));
            let numbers = Numbers { m: m as u32, n: rows as u32, k: cols as u32, c: 1, ..Default::default() };
            let groups = [rows.div_ceil(32) as u32, m.div_ceil(64) as u32, 1];
            let bound = [Some(&w.buffer), Some(&input), Some(&added)];
            let got = floats(g, Op::Product(w.format), bound, m * rows, numbers, groups);
            for i in 0..m {
                for r in 0..rows {
                    let want: f32 = bias[r] + (0..cols).map(|c| floats_[r * cols + c] * x[i * cols + c]).sum::<f32>();
                    let got = got[i * rows + r];
                    assert!((got - want).abs() <= 2e-3 * (1.0 + want.abs()), "{kind:?} [{i}][{r}]: {got} not {want}");
                }
            }
        }
    }

    /// The matrix units' product over sizes that aren't whole tiles, adding to what is there.
    #[test]
    fn matrix_unit_products_match_plain_arithmetic() {
        let Ok(gpu) = Gpu::new() else { return };
        let g = &gpu.inner;
        if !g.pipelines.has_tiles(160) {
            return;
        }
        let (rows, cols, m) = (96 + 16, 160, 150);
        let x = values(m * cols, 37);
        let bias = values(rows, 11);
        // The product reads half floats, zeros to the end of its last tile.
        let mut halves: Vec<u16> = x.iter().map(|&v| vector_ai::q4::to_half(v)).collect();
        halves.resize(m.next_multiple_of(shaders::TILE_M) * cols, 0);
        for kind in [Kind::F16, Kind::Q8_0, Kind::Q5_0, Kind::Q4_0] {
            let data = noise(kind, rows * cols);
            let tensor = Tensor { kind, ne: [cols, rows, 1], data: &data };
            let floats_ = crate::weights::floats(&tensor);
            let w = weights::weight(g, &tensor, rows, cols);
            let input = weights::upload(g, bytemuck::cast_slice(&halves));
            let added = weights::upload(g, bytemuck::cast_slice(&bias));
            let numbers = Numbers { m: m as u32, n: rows as u32, k: cols as u32, c: 1, ..Default::default() };
            let groups = [rows.div_ceil(shaders::TILE_N) as u32, m.div_ceil(shaders::TILE_M) as u32, 1];
            let bound = [Some(&w.buffer), Some(&input), Some(&added)];
            let held = g.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: (2 * rows * cols) as u64,
                usage: wgpu::BufferUsages::STORAGE,
                mapped_at_creation: false,
            });
            let mut bound = bound;
            if w.format != run::Format::F16 {
                let numbers = Numbers { n: rows as u32, k: cols as u32, ..Default::default() };
                let mut queue = Queue::new(g.clone());
                let groups = [(cols / 4).div_ceil(64) as u32, rows as u32, 1];
                queue.run(Op::Unpacked(w.format), [Some(&w.buffer), None, None, Some(&held)], numbers, groups);
                queue.submit();
                bound[0] = Some(&held);
            }
            let got = floats(g, Op::Product(w.format), bound, m * rows, numbers, groups);
            for i in 0..m {
                for r in 0..rows {
                    let want: f32 = bias[r] + (0..cols).map(|c| floats_[r * cols + c] * x[i * cols + c]).sum::<f32>();
                    let got = got[i * rows + r];
                    // Both inputs are rounded to halves, so the bound follows the size of the terms.
                    let size: f32 = (0..cols).map(|c| (floats_[r * cols + c] * x[i * cols + c]).abs()).sum();
                    assert!((got - want).abs() <= 1e-3 * (1.0 + size), "{kind:?} [{i}][{r}]: {got} not {want}");
                }
            }
        }
    }

    /// A few rows, a workgroup to each output.
    #[test]
    fn few_row_products_match_plain_arithmetic() {
        let Ok(gpu) = Gpu::new() else { return };
        let g = &gpu.inner;
        if g.pipelines.has_metal() {
            return;
        }
        let (rows, cols, m) = (96 + 5, 160, 3);
        let x = values(m * cols, 37);
        for kind in [Kind::F16, Kind::Q8_0, Kind::Q5_0, Kind::Q4_0] {
            let data = noise(kind, rows * cols);
            let tensor = Tensor { kind, ne: [cols, rows, 1], data: &data };
            let floats_ = crate::weights::floats(&tensor);
            let w = weights::weight(g, &tensor, rows, cols);
            let input = weights::upload(g, bytemuck::cast_slice(&x));
            let numbers = Numbers { m: m as u32, n: rows as u32, k: cols as u32, ..Default::default() };
            let bound = [Some(&w.buffer), Some(&input), None];
            let got = floats(g, Op::Matvec(w.format), bound, m * rows, numbers, [rows as u32, m as u32, 1]);
            for i in 0..m {
                for r in 0..rows {
                    let want: f32 = (0..cols).map(|c| floats_[r * cols + c] * x[i * cols + c]).sum();
                    let got = got[i * rows + r];
                    assert!((got - want).abs() <= 2e-3 * (1.0 + want.abs()), "{kind:?} [{i}][{r}]: {got} not {want}");
                }
            }
        }
    }

    #[test]
    fn attention_matches_plain_arithmetic() {
        let Ok(gpu) = Gpu::new() else { return };
        let g = &gpu.inner;
        if !g.pipelines.has_attention() {
            return;
        }
        let (m, heads, d) = (203, 3, 64);
        let n = heads * d;
        let padded = |step| values((m + 64) * n, step);
        let (q, k, v) = (padded(37), padded(53), padded(29));
        let up = |x: &[f32]| weights::upload(g, bytemuck::cast_slice(x));
        let (qb, kb, vb) = (up(&q), up(&k), up(&v));
        let numbers = Numbers { m: m as u32, n: n as u32, k: m as u32, s: 1.0 / (d as f32).sqrt(), ..Default::default() };
        let groups = [m.div_ceil(16) as u32, heads as u32, 1];
        let got = if g.pipelines.has_metal() {
            floats(g, Op::Attention, [Some(&qb), Some(&kb), Some(&vb)], m * n, numbers, groups)
        } else {
            // One buffer of half floats: queries, then keys, then values.
            let halves: Vec<u16> = [&q, &k, &v].into_iter().flatten().map(|&x| vector_ai::q4::to_half(x)).collect();
            let all = weights::upload(g, bytemuck::cast_slice(&halves));
            let rows = (m + 64) as u32;
            let numbers = Numbers { a: rows, b: 2 * rows, ..numbers };
            floats(g, Op::Attention, [Some(&all), None, None], m * n, numbers, groups)
        };
        for query in 0..m {
            for head in 0..heads {
                let at = |row: usize, i: usize| row * n + head * d + i;
                let mut scores: Vec<f32> =
                    (0..m).map(|key| (0..d).map(|i| q[at(query, i)] * k[at(key, i)]).sum::<f32>() / 8.0).collect();
                let top = scores.iter().fold(f32::MIN, |a, &b| a.max(b));
                scores.iter_mut().for_each(|s| *s = (*s - top).exp());
                let total: f32 = scores.iter().sum();
                for i in 0..d {
                    let want: f32 = (0..m).map(|key| scores[key] * v[at(key, i)]).sum::<f32>() / total;
                    let got = got[at(query, i)];
                    assert!((got - want).abs() <= 2e-3, "[{query}][{head}][{i}]: {got} not {want}");
                }
            }
        }
    }
}

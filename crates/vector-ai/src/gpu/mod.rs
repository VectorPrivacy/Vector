//! A graphics card through the same `wgpu` the client draws with: the device, a queue of
//! dispatches, weights in their files' formats and the matrix products over them.
//!
//! Every shader binds the same six slots: a dispatch's [`Numbers`] and five buffers, of which
//! only the fourth is written.

mod free;
mod grids;
mod products;
mod queue;
pub mod shaders;
mod weights;

pub use free::{Memory, memory};
pub use products::Products;
pub use queue::{Numbers, Queue};
pub use weights::{Format, Staged, Weight, packed, upload};
pub use wgpu;

use std::sync::{Arc, Mutex};

use wgpu::{Buffer, BufferUsages};

/// A graphics card, ready for pipelines and weights.
pub struct Card {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub name: String,
    /// Whether the "card" is a program on the processor, which our own kernels beat.
    pub software: bool,
    /// Apple's own cards, which run our Metal kernels.
    pub metal: bool,
    /// Matrix units for 16 by 16 half-float tiles.
    pub tiles: bool,
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    /// Bound where a shader reads nothing.
    empty: Buffer,
    /// What the card first refused or lost.
    failed: Arc<Mutex<Option<String>>>,
}

impl Card {
    /// The machine's fastest card.
    pub async fn request(label: &str) -> Result<Card, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                ..Default::default()
            })
            .await
            .map_err(|_| "there is no graphics card to use".to_string())?;
        let info = adapter.get_info();
        let passthrough = adapter.features() & wgpu::Features::PASSTHROUGH_SHADERS;
        // The Metal kernels need `simdgroup_matrix` and SIMD groups of 32, which Apple's own
        // cards have and the others in a Mac may not.
        let metal = info.backend == wgpu::Backend::Metal
            && info.name.starts_with("Apple")
            && !passthrough.is_empty()
            && adapter.features().contains(wgpu::Features::EXPERIMENTAL_COOPERATIVE_MATRIX);
        let tiles = !metal && shaders::has_tiles(&adapter);
        let wanted = if tiles {
            wgpu::Features::EXPERIMENTAL_COOPERATIVE_MATRIX | wgpu::Features::SHADER_F16
        } else {
            adapter.features() & wgpu::Features::SHADER_F16
        };
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some(label),
                required_features: passthrough | wanted,
                // SAFETY: passthrough is used for our own Metal kernels only, and cooperative matrices by
                // shaders that stay inside their bindings.
                experimental_features: unsafe { wgpu::ExperimentalFeatures::enabled() },
                required_limits: adapter.limits(),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await
            .map_err(|e| e.to_string())?;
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
        let empty = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 64,
            usage: BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let software = info.device_type == wgpu::DeviceType::Cpu;
        let card = Card { device, queue, name: info.name, software, metal, tiles, layout, pipeline_layout, empty, failed };
        card.check()?;
        Ok(card)
    }

    /// An error once the card has failed: what it was given since is void.
    pub fn check(&self) -> Result<(), String> {
        match &*self.failed.lock().unwrap_or_else(|e| e.into_inner()) {
            Some(why) => Err(why.clone()),
            None => Ok(()),
        }
    }

    /// Whether it multiplies in half floats.
    pub fn half(&self) -> bool {
        self.device.features().contains(wgpu::Features::SHADER_F16)
    }

    /// A WGSL module.
    ///
    /// # Safety
    /// Every index its shaders form is bounded by the numbers they are told, which the caller
    /// takes from the sizes of the buffers it binds.
    pub unsafe fn module(&self, source: String) -> wgpu::ShaderModule {
        let descriptor = wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(source.into()) };
        // SAFETY: as this function's.
        unsafe { self.device.create_shader_module_trusted(descriptor, wgpu::ShaderRuntimeChecks::unchecked()) }
    }

    /// A Metal module, its entry points each with the width of its threadgroups.
    ///
    /// # Safety
    /// As [`Card::module`], its bindings those of the layout.
    pub unsafe fn metal_module(&self, source: String, entries: Vec<(&'static str, u32)>) -> wgpu::ShaderModule {
        let entry_points = entries
            .into_iter()
            .map(|(name, width)| wgpu::PassthroughShaderEntryPoint { name: name.into(), workgroup_size: (width, 1, 1) })
            .collect::<Vec<_>>();
        // SAFETY: as this function's.
        unsafe {
            self.device.create_shader_module_passthrough(wgpu::ShaderModuleDescriptorPassthrough {
                label: None,
                entry_points: entry_points.into(),
                msl: Some(source.into()),
                ..Default::default()
            })
        }
    }

    pub fn pipeline(&self, module: &wgpu::ShaderModule, entry: &str) -> wgpu::ComputePipeline {
        self.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(entry),
            layout: Some(&self.pipeline_layout),
            module,
            entry_point: Some(entry),
            compilation_options: wgpu::PipelineCompilationOptions { zero_initialize_workgroup_memory: false, ..Default::default() },
            cache: None,
        })
    }

    /// A storage buffer of `bytes`, which copies can fill and read.
    pub fn storage(&self, bytes: u64) -> Buffer {
        self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: bytes.max(16),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// A buffer the processor reads results from.
    pub fn staging(&self, bytes: u64) -> Buffer {
        self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: bytes,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
}

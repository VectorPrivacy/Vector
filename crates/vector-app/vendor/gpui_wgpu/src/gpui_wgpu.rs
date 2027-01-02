mod backdrop;
mod colr;
mod damage;
mod cosmic_text_system;
#[cfg(not(target_family = "wasm"))]
mod gl_quads;
#[cfg(target_os = "android")]
pub mod hardware_buffers;
mod atlas_uploads;
mod shader_stages;
mod wgpu_atlas;

/// GPU bytes the renderer holds, by owner, for a memory census.
pub mod gpu_bytes {
    use std::sync::atomic::{AtomicI64, Ordering::Relaxed};
    /// Atlas textures.
    pub static ATLAS: AtomicI64 = AtomicI64::new(0);
    /// The path texture and its multisampled twin.
    pub static PATHS: AtomicI64 = AtomicI64::new(0);

    /// (atlas, paths), in bytes.
    pub fn now() -> (i64, i64) {
        (ATLAS.load(Relaxed), PATHS.load(Relaxed))
    }
}
mod wgpu_context;
mod wgpu_renderer;

pub use cosmic_text_system::*;
#[cfg(not(target_family = "wasm"))]
pub use shader_stages::read_shaders_ahead;
#[cfg(not(target_family = "wasm"))]
pub use wgpu_renderer::prepare_gpu;
#[cfg(target_os = "android")]
pub use wgpu_renderer::prepare_android_gpu;
pub use wgpu;
pub use wgpu_atlas::*;
pub use wgpu_context::*;
#[cfg(all(
    not(target_family = "wasm"),
    any(test, feature = "bench-support", feature = "test-support")
))]
pub use wgpu_renderer::WgpuHeadlessRenderer;
#[cfg(not(target_family = "wasm"))]
pub use wgpu_renderer::WgpuOffscreenRenderer;
pub use wgpu_renderer::{GpuContext, WgpuRenderer, WgpuSurfaceConfig};

use crate::shader_stages::Stages;
use crate::{CompositorGpuHint, DeviceErrorState, WgpuAtlas, WgpuContext};
use anyhow::{Context as _, Result};
use bytemuck::{Pod, Zeroable};
use collections::FxHashMap;
use gpui::{
    AtlasTextureId, Background, Bounds, DevicePixels, GpuSpecs, Path, Point, PrimitiveBatch,
    ScaledPixels, Scene, Shading, Size, get_gamma_correction_ratios,
};
use log::warn;
#[cfg(not(target_family = "wasm"))]
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use smallvec::SmallVec;
use std::cell::RefCell;
use std::num::NonZeroU64;
use std::ops::Range;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

#[cfg(not(target_family = "wasm"))]
#[path = "self_test.rs"]
mod self_test;

const MAX_INSTANCE_BUFFER_SIZE: u64 = 256 * 1024 * 1024;
/// Path textures are window-sized, four times over for MSAA, and most frames draw no paths, so
/// they go after this many frames without one; a spinner that comes and goes keeps them.
const PATH_TEXTURE_IDLE_FRAMES: u32 = 60;
/// A path texture this many pixels or fewer is kept whatever the frame's paths need.
const PATH_TEXTURE_KEPT: u64 = 256 * 256;

/// `[x, y, width, height]` of the frame that the paths reach, in whole device pixels.
fn path_reach<'a>(paths: impl Iterator<Item = &'a gpui::Path<ScaledPixels>>, size: Size<DevicePixels>) -> [u32; 4] {
    let (fw, fh) = (size.width.0.max(1) as f32, size.height.0.max(1) as f32);
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for p in paths {
        let c = p.clipped_bounds();
        b = [b[0].min(c.origin.x.0), b[1].min(c.origin.y.0), b[2].max(c.origin.x.0 + c.size.width.0), b[3].max(c.origin.y.0 + c.size.height.0)];
    }
    let x0 = b[0].floor().clamp(0., fw - 1.);
    let y0 = b[1].floor().clamp(0., fh - 1.);
    let x1 = b[2].ceil().clamp(x0 + 1., fw);
    let y1 = b[3].ceil().clamp(y0 + 1., fh);
    [x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32]
}

const INSTANCE_TEXTURE_TEXEL_SIZE: u64 = 16;

/// Shader variant for backends with storage buffer support: the shared shader
/// logic plus the storage-buffer instance transport.
pub(crate) const STORAGE_BUFFER_SHADERS: &str = concat!(
    include_str!("shaders.wgsl"),
    include_str!("shaders_storage.wgsl"),
);

/// What [`WgpuRendererCore::create_late_pipeline`] is asked for.
pub(crate) const LATE_STAGES: [&str; 4] = ["vs_path_rasterization", "fs_feathered_path", "vs_poly_sprite", "fs_poly_hole"];

/// The shaders of `Scene::quad_runs` and `glyph_runs`' cheaper runs with the rest, or on their own
/// for GL: naga's GLSL would carry them into the other stages as dead code.
pub(crate) const PLAIN_SHADERS: &str = concat!(
    include_str!("shaders.wgsl"),
    include_str!("shaders_storage.wgsl"),
    include_str!("shaders_plain.wgsl"),
    include_str!("shaders_plain_storage.wgsl"),
);

/// Shader variant for WebGL2, which has no storage buffers: the shared shader
/// logic plus the texture-based instance transport.
const WEBGL_SHADERS: &str = concat!(
    include_str!("shaders.wgsl"),
    include_str!("shaders_webgl.wgsl"),
    include_str!("shaders_plain.wgsl"),
    include_str!("shaders_plain_webgl.wgsl"),
);

/// Subpixel text rendering requires dual-source blending, which WebGL2 lacks, so
/// this variant only ever runs with the storage-buffer transport. The `enable`
/// directive must precede all declarations.
pub(crate) const SUBPIXEL_SHADERS: &str = concat!(
    "enable dual_source_blending;\n",
    include_str!("shaders.wgsl"),
    include_str!("shaders_storage.wgsl"),
    include_str!("shaders_subpixel.wgsl"),
);

fn least_common_multiple(left: u64, right: u64) -> u64 {
    let mut first = left;
    let mut second = right;
    while second != 0 {
        let remainder = first % second;
        first = second;
        second = remainder;
    }
    left / first * right
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GlobalParams {
    viewport_size: [f32; 2],
    premultiplied_alpha: u32,
    pad: u32,
    /// `Scene::projections`, row by row.
    proj: [[f32; 4]; 48],
}

fn projection_rows(scene: &Scene) -> [[f32; 4]; 48] {
    let mut rows = [[0f32; 4]; 48];
    for (slot, p) in scene.projections.iter().enumerate() {
        rows[slot * 6..slot * 6 + 6].copy_from_slice(&p.rows);
    }
    rows
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PodBounds {
    origin: [f32; 2],
    size: [f32; 2],
}

impl From<Bounds<ScaledPixels>> for PodBounds {
    fn from(bounds: Bounds<ScaledPixels>) -> Self {
        Self {
            origin: [bounds.origin.x.0, bounds.origin.y.0],
            size: [bounds.size.width.0, bounds.size.height.0],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SurfaceParams {
    bounds: PodBounds,
    content_mask: PodBounds,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GammaParams {
    gamma_ratios: [f32; 4],
    grayscale_enhanced_contrast: f32,
    subpixel_enhanced_contrast: f32,
    is_bgr: u32,
    _pad: u32,
}

#[derive(Clone, Debug)]
#[repr(C)]
struct PathSprite {
    bounds: Bounds<ScaledPixels>,
}

#[derive(Clone, Debug)]
#[repr(C)]
struct PathRasterizationVertex {
    xy_position: Point<ScaledPixels>,
    st_position: Point<f32>,
    color: Background,
    bounds: Bounds<ScaledPixels>,
    pad: [u32; 2],
}

fn path_vertices<'a>(paths: impl Iterator<Item = &'a Path<ScaledPixels>>) -> Vec<PathRasterizationVertex> {
    paths
        .flat_map(|path| {
            let bounds = path.clipped_bounds();
            path.vertices.iter().map(move |v| PathRasterizationVertex {
                xy_position: v.xy_position,
                st_position: v.st_position,
                color: path.color,
                bounds,
                pad: [0; 2],
            })
        })
        .collect()
}

pub struct WgpuSurfaceConfig {
    pub size: Size<DevicePixels>,
    pub transparent: bool,
    /// Preferred presentation mode. When `Some`, the renderer will use this
    /// mode if supported by the surface, falling back to `Fifo`.
    /// When `None`, defaults to `Fifo` (VSync).
    ///
    /// Mobile platforms may prefer `Mailbox` (triple-buffering) to avoid
    /// blocking in `get_current_texture()` during lifecycle transitions.
    pub preferred_present_mode: Option<wgpu::PresentMode>,
}

/// `gpui::set_fill_savings` as asked for a comparison: `debug.vector.fill` on Android,
/// `GPUI_FILL` elsewhere.
fn fill_savings() -> Option<u32> {
    #[cfg(target_os = "android")]
    return crate::wgpu_context::android_property(c"debug.vector.fill").trim().parse().ok();
    #[cfg(not(target_os = "android"))]
    std::env::var("GPUI_FILL").ok()?.trim().parse().ok()
}

/// What draws the runs `Scene::quad_runs` and `glyph_runs` find need little.
struct PlainPipelines {
    opaque_quads: wgpu::RenderPipeline,
    quads: wgpu::RenderPipeline,
    glyphs: wgpu::RenderPipeline,
}

/// A pipeline on its way: built already, or on a thread of its own.
enum Building<'s, T> {
    Built(T),
    #[cfg(not(target_family = "wasm"))]
    Apart(std::thread::ScopedJoinHandle<'s, T>),
    #[cfg(target_family = "wasm")]
    #[allow(dead_code)]
    Apart(std::marker::PhantomData<&'s ()>, std::convert::Infallible),
}

impl<T> Building<'_, T> {
    fn done(self) -> T {
        match self {
            Building::Built(t) => t,
            #[cfg(not(target_family = "wasm"))]
            Building::Apart(t) => t.join().unwrap_or_else(|e| std::panic::resume_unwind(e)),
            #[cfg(target_family = "wasm")]
            Building::Apart(_, never) => match never {},
        }
    }
}

#[cfg(not(target_family = "wasm"))]
fn building<'s, T: Send + 's>(
    scope: &'s std::thread::Scope<'s, '_>,
    apart: bool,
    build: impl FnOnce() -> T + Send + 's,
) -> Building<'s, T> {
    if apart { Building::Apart(scope.spawn(build)) } else { Building::Built(build()) }
}

#[cfg(target_family = "wasm")]
fn building<'s, T>(_: &'s std::thread::Scope<'s, '_>, _: bool, build: impl FnOnce() -> T) -> Building<'s, T> {
    Building::Built(build())
}

/// Takes the source's coverage out of what is drawn, color and alpha alike.
const ERASE: wgpu::BlendState = {
    let erase = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState { color: erase, alpha: erase }
};

/// Frames drawn, by which [`WgpuRenderer::prepare_late`] knows when nothing moves.
static FRAMES: AtomicU32 = AtomicU32::new(0);

struct WgpuPipelines {
    quads: wgpu::RenderPipeline,
    /// `None` where the driver refused them: the full shaders draw everything.
    plain: Option<PlainPipelines>,
    /// Draw the opaque and the plain runs of `Scene::picture_runs`; `None` as for `plain`.
    solid_pictures: Option<wgpu::RenderPipeline>,
    clear_pictures: Option<wgpu::RenderPipeline>,
    /// Draws gradients without corners or borders, blended and opaque; `None` as for `plain`.
    gradients: Option<[wgpu::RenderPipeline; 2]>,
    shadows: wgpu::RenderPipeline,
    path_rasterization: wgpu::RenderPipeline,
    paths: wgpu::RenderPipeline,
    underlines: wgpu::RenderPipeline,
    mono_sprites: wgpu::RenderPipeline,
    subpixel_sprites: Option<wgpu::RenderPipeline>,
    poly_sprites: wgpu::RenderPipeline,
    /// Built with the first frame that punches a hole, or ahead of it:
    /// [`WgpuRenderer::prepare_late`].
    poly_holes: Arc<OnceLock<wgpu::RenderPipeline>>,
    /// On GL, holes drawn by the sprites' own program until `poly_holes` is built: a program
    /// already linked costs nothing, and a hole's tile is opaque, so it takes out the same.
    first_holes: Option<wgpu::RenderPipeline>,
    /// [`gpui::Path::feathered`] paths, built ahead with the holes or for the first of them.
    feathered_paths: Arc<OnceLock<wgpu::RenderPipeline>>,
    #[allow(dead_code)]
    surfaces: wgpu::RenderPipeline,
}

/// One frame allocation of instance data, ready to bind.
struct InstanceBinding {
    bind_group: wgpu::BindGroup,
    /// Where the allocation starts in the bound data, in instances (or vertices).
    first_instance: u32,
}

struct InstanceBindings {
    quads: InstanceBinding,
    shadows: InstanceBinding,
    underlines: InstanceBinding,
    monochrome_sprites: InstanceBinding,
    subpixel_sprites: InstanceBinding,
    polychrome_sprites: InstanceBinding,
}

#[derive(Clone)]
struct WgpuBindGroupLayouts {
    globals: wgpu::BindGroupLayout,
    instances: wgpu::BindGroupLayout,
    texture: wgpu::BindGroupLayout,
    surfaces: wgpu::BindGroupLayout,
}

/// Shared GPU context reference, used to coordinate device recovery across multiple windows.
pub type GpuContext = Rc<RefCell<Option<WgpuContext>>>;

enum InstanceData {
    Storage(wgpu::Buffer),
    // WebGL2 has no storage buffers. A uint texture keeps the records available to both shader
    // stages while preserving integer and floating-point bit patterns exactly.
    Texture {
        texture: wgpu::Texture,
        view: wgpu::TextureView,
        width: u32,
        height: u32,
    },
}

impl InstanceData {
    fn bind(&self, device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("instances_bind_group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: match self {
                    InstanceData::Storage(buffer) => buffer.as_entire_binding(),
                    InstanceData::Texture { view, .. } => wgpu::BindingResource::TextureView(view),
                },
            }],
        })
    }
}

/// GPU resources that must be dropped together during device recovery.
struct WgpuResources {
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    pipelines: WgpuPipelines,
    bind_group_layouts: WgpuBindGroupLayouts,
    atlas_sampler: wgpu::Sampler,
    atlas_texture_bind_groups: FxHashMap<AtlasTextureId, CachedTextureBindGroup>,
    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,
    path_globals_bind_group: wgpu::BindGroup,
    instance_data: InstanceData,
    /// The whole of `instance_data`; draws find their records by first instance.
    instances_bind_group: wgpu::BindGroup,
    path_intermediate_texture: Option<wgpu::Texture>,
    path_intermediate_view: Option<wgpu::TextureView>,
    path_msaa_texture: Option<wgpu::Texture>,
    path_msaa_view: Option<wgpu::TextureView>,
    path_intermediate_bind_group: Option<wgpu::BindGroup>,
}

struct CachedTextureBindGroup {
    texture_generation: u64,
    bind_group: wgpu::BindGroup,
}

impl WgpuResources {
    fn invalidate_intermediate_textures(&mut self) {
        self.path_intermediate_texture = None;
        self.path_intermediate_view = None;
        self.path_msaa_texture = None;
        self.path_msaa_view = None;
        self.path_intermediate_bind_group = None;
        crate::gpu_bytes::PATHS.store(0, std::sync::atomic::Ordering::Relaxed);
    }
}

struct WgpuRendererCore {
    resources: WgpuResources,
    atlas: Arc<WgpuAtlas>,
    path_globals_offset: u64,
    gamma_offset: u64,
    instance_data_capacity: u64,
    /// On GL, the instance textures or buffers earlier frames wrote, oldest first, with their
    /// capacities. A tiler draws a frame behind, so writing what it still reads stalls or makes
    /// the driver copy it; each frame writes the one read longest ago.
    instance_spares: std::collections::VecDeque<(InstanceData, wgpu::BindGroup, u64)>,
    /// The uniforms the GPU holds.
    globals_written: Option<([GlobalParams; 2], GammaParams)>,
    max_instance_data_size: u64,
    instance_data_alignment: u64,
    uses_webgl_instance_data: bool,
    rendering_params: RenderingParameters,
    is_bgr: bool,
    dual_source_blending: bool,
    adapter_info: wgpu::AdapterInfo,
    target_format: wgpu::TextureFormat,
    max_texture_size: u32,
    pathless_frames: u32,
    /// Where this frame's path texture sits on screen and the frame's size: the texture covers
    /// only what the frame's paths reach, not the whole frame.
    path_origin: (u32, u32),
    path_frame: (u32, u32),
    backdrops: Option<crate::backdrop::Backdrops>,
    frame_size: (u32, u32),
    /// Where the main pass draws, over what it held, when only part of the frame changed.
    scissor: Vec<crate::damage::Rect>,
    /// Redraws only what changed: a CPU rasterizer pays per pixel drawn.
    limit_redraws: bool,
    damage: crate::damage::Damage,
    /// The frame a swap chain is copied from, as its images come back holding anything.
    canvas: Option<wgpu::Texture>,
    /// Where the canvas goes once the frame being recorded is drawn into it.
    canvas_to: Option<wgpu::Texture>,
    clear_pipeline: Option<wgpu::RenderPipeline>,
}

/// GPU resources of a windowed renderer. A surface is only ever configured against the
/// device that owns `core`, so it cannot outlive it: there is no surface-only state.
enum RendererState {
    /// Frames can be drawn.
    Ready {
        surface: wgpu::Surface<'static>,
        core: WgpuRendererCore,
    },
    /// The native surface is gone (Android `TerminateWindow`, browser context loss) but
    /// the device, pipelines, and atlas remain so `replace_surface` can resume without
    /// re-uploading cached textures.
    Unconfigured { core: WgpuRendererCore },
    /// Released by `destroy`, or dropped for a device recovery that has not succeeded yet.
    Released,
}

pub struct WgpuRenderer {
    /// Shared GPU context for device recovery coordination (unused on WASM).
    #[allow(dead_code)]
    context: Option<GpuContext>,
    /// Compositor GPU hint for adapter selection (unused on WASM).
    #[allow(dead_code)]
    compositor_gpu: Option<CompositorGpuHint>,
    state: RendererState,
    surface_config: wgpu::SurfaceConfiguration,
    atlas: Arc<WgpuAtlas>,
    transparent_alpha_mode: wgpu::CompositeAlphaMode,
    opaque_alpha_mode: wgpu::CompositeAlphaMode,
    /// What the first surface offered: a replacement surface on the same device offers the same.
    present_modes: Vec<wgpu::PresentMode>,
    max_texture_size: u32,
    is_bgr: bool,
    failed_frame_count: u32,
    device_errors: Arc<DeviceErrorState>,
    observed_error_generation: u64,
    last_surface_error: Option<String>,
    needs_redraw: bool,
    /// The last frame's surface acquire, recording and submit, and present.
    frame_timing: [std::time::Duration; 3],
}

impl WgpuRenderer {
    fn core(&self) -> Option<&WgpuRendererCore> {
        match &self.state {
            RendererState::Ready { core, .. } | RendererState::Unconfigured { core } => Some(core),
            RendererState::Released => None,
        }
    }

    fn core_mut(&mut self) -> Option<&mut WgpuRendererCore> {
        match &mut self.state {
            RendererState::Ready { core, .. } | RendererState::Unconfigured { core } => Some(core),
            RendererState::Released => None,
        }
    }

    /// Creates a new WgpuRenderer from raw window handles.
    ///
    /// The `gpu_context` is a shared reference that coordinates GPU context across
    /// multiple windows. The first window to create a renderer will initialize the
    /// context; subsequent windows will share it.
    ///
    /// # Safety
    /// The caller must ensure that the window handle remains valid for the lifetime
    /// of the returned renderer.
    #[cfg(not(target_family = "wasm"))]
    pub fn new<W>(
        gpu_context: GpuContext,
        window: &W,
        config: WgpuSurfaceConfig,
        compositor_gpu: Option<CompositorGpuHint>,
    ) -> anyhow::Result<Self>
    where
        W: HasWindowHandle + HasDisplayHandle + std::fmt::Debug + Send + Sync + Clone + 'static,
    {
        let window_handle = window
            .window_handle()
            .map_err(|e| anyhow::anyhow!("Failed to get window handle: {e}"))?;

        let target = wgpu::SurfaceTargetUnsafe::RawHandle {
            // Fall back to the display handle already provided via InstanceDescriptor::display.
            raw_display_handle: None,
            raw_window_handle: window_handle.as_raw(),
        };

        // Use the existing context's instance if available, otherwise create a new one.
        // The surface must be created with the same instance that will be used for
        // adapter selection, otherwise wgpu will panic.
        let mut prepared = None;
        if gpu_context.borrow().is_none()
            && let Some((context, pipelines)) = prepared_gpu()
        {
            gpu_context.replace(Some(context));
            prepared = Some(pipelines);
        }
        let instance = gpu_context
            .borrow()
            .as_ref()
            .map(|ctx| ctx.instance.clone())
            .unwrap_or_else(|| WgpuContext::instance(|| Some(Box::new(window.clone()))));

        // Safety: The caller guarantees that the window handle is valid for the
        // lifetime of this renderer. In practice, the RawWindow struct is created
        // from the native window handles and the surface is dropped before the window.
        let surface = unsafe { instance.create_surface_unsafe(target) }
            .map_err(|e| anyhow::anyhow!("Failed to create surface: {e}"));
        let fits = match (&surface, gpu_context.borrow().as_ref()) {
            (Ok(surface), Some(context)) => context.check_compatible_with_surface(surface),
            _ => Ok(()),
        };
        let surface = match (surface.and_then(|s| fits.map(|()| s)), prepared.is_some()) {
            (Ok(surface), _) => surface,
            (Err(e), false) => return Err(e),
            (Err(e), true) => {
                log::warn!("the GPU prepared can't draw to this window, starting over: {e:#}");
                drop((gpu_context.take(), instance, prepared));
                return Self::new(gpu_context, window, config, compositor_gpu);
            }
        };

        let mut ctx_ref = gpu_context.borrow_mut();
        let surface_configured = ctx_ref.is_none();
        let context = match ctx_ref.as_mut() {
            Some(context) => context,
            None => ctx_ref.insert(WgpuContext::new(
                instance,
                &surface,
                &config,
                compositor_gpu,
            )?),
        };

        let atlas = Arc::new(WgpuAtlas::from_context(context));

        Self::new_internal(
            Some(Rc::clone(&gpu_context)),
            context,
            surface,
            config,
            surface_configured,
            compositor_gpu,
            atlas,
            prepared,
        )
    }

    #[cfg(target_family = "wasm")]
    pub fn new_from_canvas(
        context: &WgpuContext,
        canvas: &web_sys::HtmlCanvasElement,
        config: WgpuSurfaceConfig,
    ) -> anyhow::Result<Self> {
        let surface = context
            .instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
            .map_err(|e| anyhow::anyhow!("Failed to create surface: {e}"))?;
        Self::new_from_surface(context, surface, config)
    }

    #[cfg(target_family = "wasm")]
    #[allow(clippy::arc_with_non_send_sync)]
    pub fn new_from_surface(
        context: &WgpuContext,
        surface: wgpu::Surface<'static>,
        config: WgpuSurfaceConfig,
    ) -> anyhow::Result<Self> {
        let atlas = Arc::new(WgpuAtlas::from_context(context));
        Self::new_internal(None, context, surface, config, false, None, atlas, None)
    }

    /// Returns the surface configuration for `config`, along with the transparent and
    /// opaque alpha modes that the surface supports.
    pub(crate) fn surface_configuration(
        surface: &wgpu::Surface<'_>,
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        config: &WgpuSurfaceConfig,
    ) -> anyhow::Result<(
        wgpu::SurfaceConfiguration,
        wgpu::CompositeAlphaMode,
        wgpu::CompositeAlphaMode,
    )> {
        let surface_caps = surface.get_capabilities(adapter);
        let preferred_formats = [
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Rgba8Unorm,
        ];
        let surface_format = preferred_formats
            .iter()
            .find(|f| surface_caps.formats.contains(f))
            .copied()
            .or_else(|| {
                surface_caps
                    .formats
                    .iter()
                    .find(|format| !format.has_srgb_suffix())
                    .copied()
            })
            .or_else(|| surface_caps.formats.first().copied())
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "Surface reports no supported texture formats for adapter {:?}",
                    adapter.get_info().name
                )
            })?;

        let pick_alpha_mode =
            |preferences: &[wgpu::CompositeAlphaMode]| -> anyhow::Result<wgpu::CompositeAlphaMode> {
                preferences
                    .iter()
                    .find(|p| surface_caps.alpha_modes.contains(p))
                    .copied()
                    .or_else(|| surface_caps.alpha_modes.first().copied())
                    .ok_or_else(|| {
                        anyhow::anyhow!(
                            "Surface reports no supported alpha modes for adapter {:?}",
                            adapter.get_info().name
                        )
                    })
            };

        let transparent_alpha_mode = pick_alpha_mode(&[
            wgpu::CompositeAlphaMode::PreMultiplied,
            wgpu::CompositeAlphaMode::Inherit,
        ])?;

        let opaque_alpha_mode = pick_alpha_mode(&[
            wgpu::CompositeAlphaMode::Opaque,
            wgpu::CompositeAlphaMode::Inherit,
        ])?;

        let alpha_mode = if config.transparent {
            transparent_alpha_mode
        } else {
            opaque_alpha_mode
        };

        let max_texture_size = device.limits().max_texture_dimension_2d;

        let requested_width = config.size.width.0 as u32;
        let requested_height = config.size.height.0 as u32;
        let clamped_width = requested_width.min(max_texture_size);
        let clamped_height = requested_height.min(max_texture_size);

        if clamped_width != requested_width || clamped_height != requested_height {
            warn!(
                "Requested surface size ({}, {}) exceeds maximum texture dimension {}. \
                 Clamping to ({}, {}). Window content may not fill the entire window.",
                requested_width, requested_height, max_texture_size, clamped_width, clamped_height
            );
        }

        // Copying out of the frame is how a backdrop blur reads what lies under it.
        // Copying into it is how a frame drawn only where it changed reaches it.
        let copy_src = surface_caps.usages.contains(wgpu::TextureUsages::COPY_SRC);
        let copy_dst = if crate::damage::wanted(adapter) {
            surface_caps.usages & wgpu::TextureUsages::COPY_DST
        } else {
            wgpu::TextureUsages::empty()
        };
        let surface_config = wgpu::SurfaceConfiguration {
            usage: copy_dst
                | if copy_src {
                    wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC
                } else {
                    wgpu::TextureUsages::RENDER_ATTACHMENT
                },
            format: surface_format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: clamped_width.max(1),
            height: clamped_height.max(1),
            present_mode: config
                .preferred_present_mode
                .filter(|mode| surface_caps.present_modes.contains(mode))
                .unwrap_or(wgpu::PresentMode::Fifo),
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
        };

        Ok((surface_config, transparent_alpha_mode, opaque_alpha_mode))
    }

    fn new_internal(
        gpu_context: Option<GpuContext>,
        context: &WgpuContext,
        surface: wgpu::Surface<'static>,
        config: WgpuSurfaceConfig,
        surface_configured: bool,
        compositor_gpu: Option<CompositorGpuHint>,
        atlas: Arc<WgpuAtlas>,
        prepared: Option<Prepared>,
    ) -> anyhow::Result<Self> {
        let (surface_config, transparent_alpha_mode, opaque_alpha_mode) =
            Self::surface_configuration(&surface, &context.adapter, &context.device, &config)?;
        // Adapter selection configures the surface with this same configuration when it
        // creates the context, so only configure it here when that did not happen.
        if !surface_configured {
            surface.configure(&context.device, &surface_config);
        }
        let present_modes = surface.get_capabilities(&context.adapter).present_modes;

        let surface_format = surface_config.format;
        let alpha_mode = surface_config.alpha_mode;
        let max_texture_size = context.device.limits().max_texture_dimension_2d;
        let core = WgpuRendererCore::new(context, atlas.clone(), surface_format, alpha_mode, prepared);

        Ok(Self {
            context: gpu_context,
            compositor_gpu,
            state: RendererState::Ready { surface, core },
            surface_config,
            atlas,
            transparent_alpha_mode,
            opaque_alpha_mode,
            present_modes,
            max_texture_size,
            is_bgr: false,
            failed_frame_count: 0,
            device_errors: Arc::clone(context.errors()),
            observed_error_generation: 0,
            last_surface_error: None,
            needs_redraw: false,
            frame_timing: Default::default(),
        })
    }
}

impl WgpuRendererCore {
    fn create_bind_group_layouts(
        device: &wgpu::Device,
        uses_webgl_instance_data: bool,
    ) -> WgpuBindGroupLayouts {
        let globals =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("globals_layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: NonZeroU64::new(
                                std::mem::size_of::<GlobalParams>() as u64
                            ),
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: NonZeroU64::new(
                                std::mem::size_of::<GammaParams>() as u64
                            ),
                        },
                        count: None,
                    },
                ],
            });

        let instance_data_entry = wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: if uses_webgl_instance_data {
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Uint,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                }
            } else {
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                }
            },
            count: None,
        };

        let instances = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("instances_layout"),
            entries: &[instance_data_entry],
        });

        let texture = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("texture_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let surfaces = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("surfaces_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: NonZeroU64::new(
                            std::mem::size_of::<SurfaceParams>() as u64
                        ),
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        WgpuBindGroupLayouts {
            globals,
            instances,
            texture,
            surfaces,
        }
    }

    fn create_instance_texture(
        device: &wgpu::Device,
        requested_capacity: u64,
        max_texture_dimension: u32,
    ) -> (InstanceData, u64) {
        let texel_count = requested_capacity.div_ceil(INSTANCE_TEXTURE_TEXEL_SIZE);
        let width = texel_count.min(u64::from(max_texture_dimension)).max(1) as u32;
        let height = texel_count
            .div_ceil(u64::from(width))
            .min(u64::from(max_texture_dimension))
            .max(1) as u32;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("instance_texture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Uint,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let capacity = u64::from(width) * u64::from(height) * INSTANCE_TEXTURE_TEXEL_SIZE;
        (
            InstanceData::Texture {
                texture,
                view,
                width,
                height,
            },
            capacity,
        )
    }

    fn create_pipelines(
        device: &wgpu::Device,
        layouts: &WgpuBindGroupLayouts,
        surface_format: wgpu::TextureFormat,
        alpha_mode: wgpu::CompositeAlphaMode,
        path_sample_count: u32,
        dual_source_blending: bool,
        uses_webgl_instance_data: bool,
    ) -> WgpuPipelines {
        // Diagnostic guard: verify the device actually has
        // DUAL_SOURCE_BLENDING. We have a crash report (ZED-5G1) where a
        // feature mismatch caused a wgpu-hal abort, but we haven't
        // identified the code path that produces the mismatch. This
        // guard prevents the crash and logs more evidence.
        // Remove this check once:
        // a) We find and fix the root cause, or
        // b) There are no reports of this warning appearing for some time.
        let device_has_feature = device
            .features()
            .contains(wgpu::Features::DUAL_SOURCE_BLENDING);
        if dual_source_blending && !device_has_feature {
            log::error!(
                "BUG: dual_source_blending flag is true but device does not \
                 have DUAL_SOURCE_BLENDING enabled (device features: {:?}). \
                 Falling back to mono text rendering. Please report this at \
                 https://github.com/zed-industries/zed/issues",
                device.features(),
            );
        }
        let dual_source_blending =
            dual_source_blending && device_has_feature && !uses_webgl_instance_data;

        let gl = !uses_webgl_instance_data && device.adapter_info().backend == wgpu::Backend::Gl;
        let shader_source = if uses_webgl_instance_data {
            WEBGL_SHADERS
        } else if gl {
            STORAGE_BUFFER_SHADERS
        } else {
            PLAIN_SHADERS
        };
        let shaders = Stages::new(device, shader_source);
        let subpixel_shaders = dual_source_blending.then(|| Stages::new(device, SUBPIXEL_SHADERS));

        let blend_mode = match alpha_mode {
            wgpu::CompositeAlphaMode::PreMultiplied => {
                wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING
            }
            _ => wgpu::BlendState::ALPHA_BLENDING,
        };

        let color_target = wgpu::ColorTargetState {
            format: surface_format,
            blend: Some(blend_mode),
            write_mask: wgpu::ColorWrites::ALL,
        };

        let create_pipeline = |name: &str,
                               vs_entry: &str,
                               fs_entry: &str,
                               globals_layout: &wgpu::BindGroupLayout,
                               data_layout: &wgpu::BindGroupLayout,
                               texture_layout: Option<&wgpu::BindGroupLayout>,
                               topology: wgpu::PrimitiveTopology,
                               color_targets: &[Option<wgpu::ColorTargetState>],
                               sample_count: u32,
                               shaders: &Stages<'_>| {
            let mut bind_group_layouts = vec![Some(globals_layout), Some(data_layout)];
            bind_group_layouts.extend(texture_layout.map(Some));
            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(&format!("{name}_layout")),
                bind_group_layouts: &bind_group_layouts,
                immediate_size: 0,
            });

            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(name),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shaders.module(vs_entry),
                    entry_point: Some(vs_entry),
                    buffers: &[],
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shaders.module(fs_entry),
                    entry_point: Some(fs_entry),
                    targets: color_targets,
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology,
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: None,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    unclipped_depth: false,
                    conservative: false,
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState {
                    count: sample_count,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                multiview_mask: None,
                cache: None,
            })
        };

        let quads_with = |label: &str, vs: &str, fs: &str, shaders: &Stages<'_>| {
            create_pipeline(
                label,
                vs,
                fs,
                &layouts.globals,
                &layouts.instances,
                None,
                wgpu::PrimitiveTopology::TriangleStrip,
                &[Some(color_target.clone())],
                1,
                shaders,
            )
        };
        let plain = |shaders: &Stages<'_>| {
            let opaque = wgpu::ColorTargetState { blend: None, ..color_target.clone() };
            let quads = |label: &str, target: &wgpu::ColorTargetState| {
                create_pipeline(
                    label,
                    "vs_plain_quad",
                    "fs_plain",
                    &layouts.globals,
                    &layouts.instances,
                    None,
                    wgpu::PrimitiveTopology::TriangleStrip,
                    &[Some(target.clone())],
                    1,
                    shaders,
                )
            };
            PlainPipelines {
                opaque_quads: quads("opaque_quads", &opaque),
                quads: quads("plain_quads", &color_target),
                glyphs: create_pipeline(
                    "plain_glyphs",
                    "vs_plain_glyph",
                    "fs_plain_glyph",
                    &layouts.globals,
                    &layouts.instances,
                    Some(&layouts.texture),
                    wgpu::PrimitiveTopology::TriangleStrip,
                    &[Some(color_target.clone())],
                    1,
                    shaders,
                ),
            }
        };
        let solid_pictures = |shaders: &Stages<'_>| {
            create_pipeline(
                "solid_pictures",
                "vs_plain_picture",
                "fs_plain_picture",
                &layouts.globals,
                &layouts.instances,
                Some(&layouts.texture),
                wgpu::PrimitiveTopology::TriangleStrip,
                &[Some(wgpu::ColorTargetState { blend: None, ..color_target.clone() })],
                1,
                shaders,
            )
        };
        let clear_pictures = |shaders: &Stages<'_>| {
            create_pipeline(
                "clear_pictures",
                "vs_plain_picture",
                "fs_clear_picture",
                &layouts.globals,
                &layouts.instances,
                Some(&layouts.texture),
                wgpu::PrimitiveTopology::TriangleStrip,
                &[Some(color_target.clone())],
                1,
                shaders,
            )
        };
        let gradients = |shaders: &Stages<'_>| {
            [color_target.clone(), wgpu::ColorTargetState { blend: None, ..color_target.clone() }].map(|target| {
                create_pipeline(
                    "plain_gradients",
                    "vs_plain_gradient",
                    "fs_plain_gradient",
                    &layouts.globals,
                    &layouts.instances,
                    None,
                    wgpu::PrimitiveTopology::TriangleStrip,
                    &[Some(target)],
                    1,
                    shaders,
                )
            })
        };

        // A GL context takes one thread at a time; anywhere else the driver compiles them side by side.
        let apart = !gl && !uses_webgl_instance_data;
        let pipelines = std::thread::scope(|s| {
            #[cfg(not(target_family = "wasm"))]
            let quads = building(s, apart, || {
                if gl {
                    crate::gl_quads::pipeline(device, &shaders, quads_with)
                } else {
                    quads_with("quads", "vs_quad", "fs_quad", &shaders)
                }
            });
            #[cfg(target_family = "wasm")]
            let quads = building(s, apart, || quads_with("quads", "vs_quad", "fs_quad", &shaders));

            let shadows = building(s, apart, || create_pipeline(
                "shadows",
                "vs_shadow",
                "fs_shadow",
                &layouts.globals,
                &layouts.instances,
                None,
                wgpu::PrimitiveTopology::TriangleStrip,
                &[Some(color_target.clone())],
                1,
                &shaders,
            ));

            let path_rasterization = building(s, apart, || create_pipeline(
                "path_rasterization",
                "vs_path_rasterization",
                "fs_path_rasterization",
                &layouts.globals,
                &layouts.instances,
                None,
                wgpu::PrimitiveTopology::TriangleList,
                &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                path_sample_count,
                &shaders,
            ));

            let paths = building(s, apart, || create_pipeline(
                "paths",
                "vs_path",
                "fs_path",
                &layouts.globals,
                &layouts.instances,
                Some(&layouts.texture),
                wgpu::PrimitiveTopology::TriangleStrip,
                &[Some(wgpu::ColorTargetState {
                    format: surface_format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                1,
                &shaders,
            ));

            let underlines = building(s, apart, || create_pipeline(
                "underlines",
                "vs_underline",
                "fs_underline",
                &layouts.globals,
                &layouts.instances,
                None,
                wgpu::PrimitiveTopology::TriangleStrip,
                &[Some(color_target.clone())],
                1,
                &shaders,
            ));

            let mono_sprites = building(s, apart, || create_pipeline(
                "mono_sprites",
                "vs_mono_sprite",
                "fs_mono_sprite",
                &layouts.globals,
                &layouts.instances,
                Some(&layouts.texture),
                wgpu::PrimitiveTopology::TriangleStrip,
                &[Some(color_target.clone())],
                1,
                &shaders,
            ));

            let subpixel_sprites = if let Some(subpixel) = &subpixel_shaders {
                let subpixel_blend = wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::Src1,
                        dst_factor: wgpu::BlendFactor::OneMinusSrc1,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::One,
                        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                        operation: wgpu::BlendOperation::Add,
                    },
                };

                Some(building(s, apart, move || create_pipeline(
                    "subpixel_sprites",
                    "vs_subpixel_sprite",
                    "fs_subpixel_sprite",
                    &layouts.globals,
                    &layouts.instances,
                    Some(&layouts.texture),
                    wgpu::PrimitiveTopology::TriangleStrip,
                    &[Some(wgpu::ColorTargetState {
                        format: surface_format,
                        blend: Some(subpixel_blend),
                        write_mask: wgpu::ColorWrites::COLOR,
                    })],
                    1,
                    subpixel,
                )))
            } else {
                None
            };

            let poly_sprites = building(s, apart, || create_pipeline(
                "poly_sprites",
                "vs_poly_sprite",
                "fs_poly_sprite",
                &layouts.globals,
                &layouts.instances,
                Some(&layouts.texture),
                wgpu::PrimitiveTopology::TriangleStrip,
                &[Some(color_target.clone())],
                1,
                &shaders,
            ));

            let first_holes = gl.then(|| {
                create_pipeline(
                    "first_holes",
                    "vs_poly_sprite",
                    "fs_poly_sprite",
                    &layouts.globals,
                    &layouts.instances,
                    Some(&layouts.texture),
                    wgpu::PrimitiveTopology::TriangleStrip,
                    &[Some(wgpu::ColorTargetState { blend: Some(ERASE), ..color_target.clone() })],
                    1,
                    &shaders,
                )
            });

            let surfaces = building(s, apart, || create_pipeline(
                "surfaces",
                "vs_surface",
                "fs_surface",
                &layouts.globals,
                &layouts.surfaces,
                None,
                wgpu::PrimitiveTopology::TriangleStrip,
                &[Some(color_target.clone())],
                1,
                &shaders,
            ));

            #[cfg(not(target_family = "wasm"))]
            let (plain, solid_pictures, clear_pictures, gradients) = if gl {
                let shaders = Stages::new(device, PLAIN_SHADERS);
                (
                    Building::Built(crate::gl_quads::accepted(device, || plain(&shaders))),
                    Building::Built(crate::gl_quads::accepted(device, || solid_pictures(&shaders))),
                    Building::Built(crate::gl_quads::accepted(device, || clear_pictures(&shaders))),
                    Building::Built(crate::gl_quads::accepted(device, || gradients(&shaders))),
                )
            } else {
                (
                    building(s, apart, || Some(plain(&shaders))),
                    building(s, apart, || Some(solid_pictures(&shaders))),
                    building(s, apart, || Some(clear_pictures(&shaders))),
                    building(s, apart, || Some(gradients(&shaders))),
                )
            };
            #[cfg(target_family = "wasm")]
            let (plain, solid_pictures, clear_pictures, gradients) = (
                building(s, apart, || Some(plain(&shaders))),
                building(s, apart, || Some(solid_pictures(&shaders))),
                building(s, apart, || Some(clear_pictures(&shaders))),
                building(s, apart, || Some(gradients(&shaders))),
            );
            WgpuPipelines {
                quads: quads.done(),
                plain: plain.done(),
                solid_pictures: solid_pictures.done(),
                clear_pictures: clear_pictures.done(),
                gradients: gradients.done(),
                shadows: shadows.done(),
                path_rasterization: path_rasterization.done(),
                paths: paths.done(),
                underlines: underlines.done(),
                mono_sprites: mono_sprites.done(),
                subpixel_sprites: subpixel_sprites.map(Building::done),
                poly_sprites: poly_sprites.done(),
                poly_holes: Arc::default(),
                first_holes,
                feathered_paths: Arc::default(),
                surfaces: surfaces.done(),
            }
        });
        crate::shader_stages::finish();
        pipelines
    }

    /// Sprites marked [`gpui::PolychromeSprite::hole`] take their coverage out of the target's
    /// color and alpha alike, so a compositor picture below the window shows through as the
    /// sprite would have drawn it.
    fn create_hole_pipeline(
        device: &wgpu::Device,
        layouts: &WgpuBindGroupLayouts,
        format: wgpu::TextureFormat,
        uses_webgl_instance_data: bool,
    ) -> wgpu::RenderPipeline {
        Self::create_late_pipeline(
            device,
            "poly_holes",
            ["vs_poly_sprite", "fs_poly_hole"],
            &[Some(&layouts.globals), Some(&layouts.instances), Some(&layouts.texture)],
            wgpu::PrimitiveTopology::TriangleStrip,
            wgpu::ColorTargetState {
                format,
                blend: Some(ERASE),
                write_mask: wgpu::ColorWrites::ALL,
            },
            uses_webgl_instance_data,
        )
    }

    fn create_feathered_pipeline(
        device: &wgpu::Device,
        layouts: &WgpuBindGroupLayouts,
        format: wgpu::TextureFormat,
        uses_webgl_instance_data: bool,
    ) -> wgpu::RenderPipeline {
        Self::create_late_pipeline(
            device,
            "feathered_paths",
            ["vs_path_rasterization", "fs_feathered_path"],
            &[Some(&layouts.globals), Some(&layouts.instances)],
            wgpu::PrimitiveTopology::TriangleList,
            wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            },
            uses_webgl_instance_data,
        )
    }

    /// A pipeline made after the start, from no more than its own `stages`: GL compiles all a
    /// module holds.
    fn create_late_pipeline(
        device: &wgpu::Device,
        name: &'static str,
        stages: [&'static str; 2],
        bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
        topology: wgpu::PrimitiveTopology,
        target: wgpu::ColorTargetState,
        uses_webgl_instance_data: bool,
    ) -> wgpu::RenderPipeline {
        let wgsl = if uses_webgl_instance_data { WEBGL_SHADERS } else { STORAGE_BUFFER_SHADERS };
        let module = |source| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(name), source });
        #[cfg(not(target_family = "wasm"))]
        let cut = crate::shader_stages::cut(wgsl, stages).map(|m| m.map(|m| module(wgpu::ShaderSource::Naga(std::borrow::Cow::Owned(m)))));
        #[cfg(target_family = "wasm")]
        let cut = None::<[wgpu::ShaderModule; 2]>;
        let [vertex, fragment] = cut.unwrap_or_else(|| {
            let whole = module(wgpu::ShaderSource::Wgsl(wgsl.into()));
            [whole.clone(), whole]
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(name),
            bind_group_layouts,
            immediate_size: 0,
        });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(name),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &vertex,
                entry_point: Some(stages[0]),
                buffers: &[],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &fragment,
                entry_point: Some(stages[1]),
                targets: &[Some(target)],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    }

    fn create_path_intermediate(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> (wgpu::Texture, wgpu::TextureView) {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("path_intermediate"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        (texture, view)
    }

    fn create_msaa_if_needed(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        sample_count: u32,
    ) -> Option<(wgpu::Texture, wgpu::TextureView)> {
        if sample_count <= 1 {
            return None;
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("path_msaa"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Some((texture, view))
    }
}

impl WgpuRenderer {
    /// Records the new drawable size and reconfigures the surface when one is present.
    /// The size is kept even without GPU resources so that recovery restores it.
    pub fn update_drawable_size(&mut self, size: Size<DevicePixels>) {
        let width = size.width.0 as u32;
        let height = size.height.0 as u32;

        if width == self.surface_config.width && height == self.surface_config.height {
            return;
        }

        let clamped_width = width.min(self.max_texture_size);
        let clamped_height = height.min(self.max_texture_size);
        if clamped_width != width || clamped_height != height {
            warn!(
                "Requested surface size ({}, {}) exceeds maximum texture dimension {}. \
                 Clamping to ({}, {}). Window content may not fill the entire window.",
                width, height, self.max_texture_size, clamped_width, clamped_height
            );
        }
        self.surface_config.width = clamped_width.max(1);
        self.surface_config.height = clamped_height.max(1);

        let Some(core) = self.core_mut() else {
            return;
        };
        let resources = &mut core.resources;

        // Wait for any in-flight GPU work to complete before destroying textures
        if let Err(e) = resources.device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        }) {
            warn!("Failed to poll device during resize: {e:?}");
        }

        // Destroy old textures before allocating new ones to avoid GPU memory spikes
        if let Some(ref texture) = resources.path_intermediate_texture {
            texture.destroy();
        }
        if let Some(ref texture) = resources.path_msaa_texture {
            texture.destroy();
        }

        // Invalidate intermediate textures - they will be lazily recreated
        // in draw() after we confirm the surface is healthy. This avoids
        // panics when the device/surface is in an invalid state during resize.
        resources.invalidate_intermediate_textures();

        if let RendererState::Ready { surface, core } = &self.state {
            surface.configure(&core.resources.device, &self.surface_config);
        }
    }

    pub fn set_subpixel_layout(&mut self, is_bgr: bool) {
        self.is_bgr = is_bgr;
        if let Some(core) = self.core_mut() {
            core.is_bgr = is_bgr;
        }
    }

    pub fn update_transparency(&mut self, transparent: bool) {
        let new_alpha_mode = if transparent {
            self.transparent_alpha_mode
        } else {
            self.opaque_alpha_mode
        };
        if new_alpha_mode == self.surface_config.alpha_mode {
            return;
        }
        self.surface_config.alpha_mode = new_alpha_mode;
        let format = self.surface_config.format;

        let Some(core) = self.core_mut() else {
            return;
        };
        let resources = &mut core.resources;
        resources.pipelines = WgpuRendererCore::create_pipelines(
            &resources.device,
            &resources.bind_group_layouts,
            format,
            new_alpha_mode,
            core.rendering_params.path_sample_count,
            core.dual_source_blending,
            core.uses_webgl_instance_data,
        );

        if let RendererState::Ready { surface, core } = &self.state {
            surface.configure(&core.resources.device, &self.surface_config);
        }
    }

    #[allow(dead_code)]
    pub fn viewport_size(&self) -> Size<DevicePixels> {
        Size {
            width: DevicePixels(self.surface_config.width as i32),
            height: DevicePixels(self.surface_config.height as i32),
        }
    }

    pub fn sprite_atlas(&self) -> &Arc<WgpuAtlas> {
        &self.atlas
    }

    pub fn supports_dual_source_blending(&self) -> bool {
        self.core().is_some_and(|core| core.dual_source_blending)
    }

    /// Returns `None` once GPU resources have been released by `destroy` or a pending
    /// device recovery.
    pub fn gpu_specs(&self) -> Option<GpuSpecs> {
        let adapter_info = &self.core()?.adapter_info;
        Some(GpuSpecs {
            is_software_emulated: adapter_info.device_type == wgpu::DeviceType::Cpu,
            device_name: adapter_info.name.clone(),
            driver_name: adapter_info.driver.clone(),
            driver_info: adapter_info.driver_info.clone(),
        })
    }

    pub fn max_texture_size(&self) -> u32 {
        self.max_texture_size
    }

    /// Hands over what the atlas took in for a frame that isn't drawn, or it would pile up.
    pub fn upload_only(&mut self) {
        if let Some(core) = self.core() {
            core.resources.queue.submit(core.atlas.take_uploads());
        }
    }

    /// Builds what the first ring and the first compositor picture need on a thread of its own, once
    /// `after` has let the start-up pass and nothing is moving: on GL the drawing thread waits for
    /// the build.
    #[cfg(not(target_family = "wasm"))]
    pub fn prepare_late(&self, after: std::time::Duration) {
        let Some(core) = self.core() else { return };
        let r = &core.resources;
        if r.pipelines.poly_holes.get().is_some() && r.pipelines.feathered_paths.get().is_some() {
            return;
        }
        let feathered = r.pipelines.feathered_paths.clone();
        let (made, device, layouts) = (r.pipelines.poly_holes.clone(), r.device.clone(), r.bind_group_layouts.clone());
        let (format, webgl) = (core.target_format, core.uses_webgl_instance_data);
        let build = move || {
            const REST: std::time::Duration = std::time::Duration::from_millis(400);
            std::thread::sleep(after);
            let mut frames = FRAMES.load(Ordering::Relaxed);
            for _ in 0..25 {
                std::thread::sleep(REST);
                let now = FRAMES.load(Ordering::Relaxed);
                if now == frames || (made.get().is_some() && feathered.get().is_some()) {
                    break;
                }
                frames = now;
            }
            feathered.get_or_init(|| WgpuRendererCore::create_feathered_pipeline(&device, &layouts, format, webgl));
            made.get_or_init(|| WgpuRendererCore::create_hole_pipeline(&device, &layouts, format, webgl));
        };
        if let Err(error) = std::thread::Builder::new().name("gpu".into()).spawn(build) {
            log::warn!("compositor pictures' pipeline is left for the first of them: {error}");
        }
    }

    pub fn draw(&mut self, scene: &Scene) -> bool {
        #[cfg(target_family = "wasm")]
        if self.device_lost() {
            if matches!(self.state, RendererState::Ready { .. }) {
                log::error!(
                    "Browser graphics context was lost; rendering has stopped. Reload the page to recover."
                );
                self.unconfigure_surface();
            }
            return false;
        }

        // Bail out early if the surface has been unconfigured (e.g. during
        // Android background/rotation transitions).  Attempting to acquire
        // a texture from an unconfigured surface can block indefinitely on
        // some drivers (Adreno).
        let RendererState::Ready { surface, core } = &mut self.state else {
            return false;
        };

        if let Some(error) = self.last_surface_error.take().or_else(|| {
            self.device_errors
                .observe_error(&mut self.observed_error_generation)
        }) {
            self.failed_frame_count = self.failed_frame_count.saturating_add(1);
            // An error that outlives a rebuilt atlas (an invalid pipeline) won't heal by
            // rebuilding it every few frames, which re-rasterizes every glyph each time.
            if self.failed_frame_count <= 6 || self.failed_frame_count.is_power_of_two() {
                log::error!(
                    "GPU error during frame ({} in a row): {error}",
                    self.failed_frame_count
                );
            }
            if self.failed_frame_count == 6 {
                core.resources.invalidate_intermediate_textures();
                self.atlas.clear();
                self.needs_redraw = true;
                return false;
            }
        } else {
            self.failed_frame_count = 0;
        }

        let started = web_time::Instant::now();
        let frame = match surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame) => frame,
            wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
                // Textures must be destroyed before the surface can be reconfigured.
                drop(frame);
                surface.configure(&core.resources.device, &self.surface_config);
                return false;
            }
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                surface.configure(&core.resources.device, &self.surface_config);
                return false;
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return false;
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                self.last_surface_error = Some("Surface texture validation error".to_string());
                return false;
            }
        };

        // The acquired texture is the authority on frame dimensions; the surface
        // configuration is only a request.
        let size = Size {
            width: DevicePixels(frame.texture.width() as i32),
            height: DevicePixels(frame.texture.height() as i32),
        };
        let acquired = web_time::Instant::now();
        let frame_view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let premultiplied_alpha =
            self.surface_config.alpha_mode == wgpu::CompositeAlphaMode::PreMultiplied;
        let readable = self
            .surface_config
            .usage
            .contains(wgpu::TextureUsages::COPY_SRC)
            .then_some(&frame.texture);
        let limited = core.limit_redraws && self.surface_config.usage.contains(wgpu::TextureUsages::COPY_DST);
        let rendered = if limited {
            core.render_limited(scene, &frame.texture, size, premultiplied_alpha)
        } else {
            core.render_frame(scene, &frame_view, readable, size, premultiplied_alpha, wgpu::Color::TRANSPARENT).map(|_| ())
        };
        if let Err(error) = rendered {
            log::error!("{error:#}");
            return false;
        }

        let submitted = web_time::Instant::now();
        core.resources.queue.present(frame);
        self.frame_timing = [acquired - started, submitted - acquired, submitted.elapsed()];
        gpui::hitch::part(gpui::hitch::DRAWABLE_WAIT, self.frame_timing[0]);
        gpui::hitch::part(gpui::hitch::HAND_OFF, self.frame_timing[2]);
        true
    }

    /// Draws `scene` into `target` instead of the surface, over `clear`: for a window that
    /// presents its own buffers. `age` is how many frames ago `target` was last drawn into,
    /// `None` when unknown, which redraws it whole. Whether it was submitted.
    /// Works with the surface unconfigured too, its swap chain then unused.
    pub fn draw_into(&mut self, scene: &Scene, target: &wgpu::Texture, clear: wgpu::Color, age: Option<usize>) -> bool {
        let (RendererState::Ready { core, .. } | RendererState::Unconfigured { core }) = &mut self.state else {
            return false;
        };
        let size = Size {
            width: DevicePixels(target.width() as i32),
            height: DevicePixels(target.height() as i32),
        };
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        // The pipelines' blend follows the surface's alpha mode; either way, drawn over a
        // transparent clear, the result is premultiplied.
        let premultiplied = self.surface_config.alpha_mode == wgpu::CompositeAlphaMode::PreMultiplied;
        if core.limit_redraws {
            let key = crate::damage::key(target.format(), premultiplied, cleared_to(scene, clear));
            core.damage.frame(scene, (size.width.0 as u32, size.height.0 as u32), key, &*core.atlas);
            match core.damage.since(age) {
                // The buffer already shows this frame.
                crate::damage::Region::Nothing => return true,
                crate::damage::Region::Rects(r) => core.set_scissor(r),
                crate::damage::Region::All => {}
            }
        }
        let drawn = core.render_frame(scene, &view, None, size, premultiplied, clear);
        core.scissor.clear();
        match drawn {
            Ok(_) => true,
            Err(error) => {
                log::error!("{error:#}");
                false
            }
        }
    }

    /// Whether a swap chain is configured on the surface.
    pub fn is_configured(&self) -> bool {
        matches!(self.state, RendererState::Ready { .. })
    }

    /// The format frames are drawn in.
    pub fn surface_format(&self) -> wgpu::TextureFormat {
        self.surface_config.format
    }

    /// The last frame's surface acquire, recording and submit, and present.
    pub fn frame_timing(&self) -> [std::time::Duration; 3] {
        self.frame_timing
    }
}

/// What a frame of `scene` clears to: its base colour, or `otherwise`.
fn cleared_to(scene: &Scene, otherwise: wgpu::Color) -> wgpu::Color {
    scene.base.map_or(otherwise, |base| {
        let [r, g, b, a] = base.shader_rgba().map(f64::from);
        wgpu::Color { r, g, b, a }
    })
}

/// Pipelines built before the window they are for: see [`prepare_gpu`].
struct Prepared {
    format: wgpu::TextureFormat,
    alpha_mode: wgpu::CompositeAlphaMode,
    layouts: WgpuBindGroupLayouts,
    pipelines: WgpuPipelines,
}

#[cfg(not(target_family = "wasm"))]
type Preparing = std::thread::JoinHandle<Option<(WgpuContext, Prepared)>>;
#[cfg(not(target_family = "wasm"))]
static PREPARING: std::sync::Mutex<Option<Preparing>> = std::sync::Mutex::new(None);

/// Brings the GPU up and builds the pipelines on a thread of its own while the first window is
/// still on its way, guessing how its surface is drawn to. A wrong guess costs only this work.
#[cfg(not(target_family = "wasm"))]
pub fn prepare_gpu(display: impl Fn() -> Option<Box<dyn wgpu::wgt::WgpuHasDisplayHandle>> + Send + 'static) {
    let prepare = move || {
        let context = WgpuContext::before_a_window(WgpuContext::instance(display))
            .inspect_err(|e| log::warn!("the GPU waits for a window: {e:#}"))
            .ok()?;
        let (format, alpha_mode) = if context.adapter.get_info().backend == wgpu::Backend::Gl {
            (wgpu::TextureFormat::Bgra8Unorm, wgpu::CompositeAlphaMode::Opaque)
        } else {
            (wgpu::TextureFormat::Rgba8Unorm, wgpu::CompositeAlphaMode::Inherit)
        };
        let (layouts, pipelines) = WgpuRendererCore::layouts_and_pipelines(&context, format, alpha_mode);
        Some((context, Prepared { format, alpha_mode, layouts, pipelines }))
    };
    if let Ok(preparing) = std::thread::Builder::new().name("gpu".into()).spawn(prepare) {
        *PREPARING.lock().unwrap_or_else(|e| e.into_inner()) = Some(preparing);
    }
}

/// [`prepare_gpu`] for the one display Android has.
#[cfg(target_os = "android")]
pub fn prepare_android_gpu() {
    #[derive(Debug)]
    struct Display;
    impl HasDisplayHandle for Display {
        fn display_handle(&self) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
            Ok(raw_window_handle::DisplayHandle::android())
        }
    }
    prepare_gpu(|| Some(Box::new(Display)));
}

/// What [`prepare_gpu`] made, once.
#[cfg(not(target_family = "wasm"))]
fn prepared_gpu() -> Option<(WgpuContext, Prepared)> {
    let preparing = PREPARING.lock().unwrap_or_else(|e| e.into_inner()).take()?;
    preparing.join().ok().flatten()
}

impl WgpuRendererCore {
    fn layouts_and_pipelines(
        context: &WgpuContext,
        target_format: wgpu::TextureFormat,
        alpha_mode: wgpu::CompositeAlphaMode,
    ) -> (WgpuBindGroupLayouts, WgpuPipelines) {
        let uses_webgl_instance_data = context.uses_webgl_instance_data();
        let layouts = Self::create_bind_group_layouts(&context.device, uses_webgl_instance_data);
        let pipelines = Self::create_pipelines(
            &context.device,
            &layouts,
            target_format,
            alpha_mode,
            RenderingParameters::new(&context.adapter, target_format).path_sample_count,
            context.supports_dual_source_blending() && !uses_webgl_instance_data,
            uses_webgl_instance_data,
        );
        (layouts, pipelines)
    }

    fn new(
        context: &WgpuContext,
        atlas: Arc<WgpuAtlas>,
        target_format: wgpu::TextureFormat,
        alpha_mode: wgpu::CompositeAlphaMode,
        prepared: Option<Prepared>,
    ) -> Self {
        let device = Arc::clone(&context.device);
        let queue = Arc::clone(&context.queue);
        let rendering_params = RenderingParameters::new(&context.adapter, target_format);
        let uses_webgl_instance_data = context.uses_webgl_instance_data();
        gpui::draw_stats::set_instance_transport(uses_webgl_instance_data);
        let dual_source_blending =
            context.supports_dual_source_blending() && !uses_webgl_instance_data;
        let prepared = prepared.filter(|p| (p.format, p.alpha_mode) == (target_format, alpha_mode));
        let (bind_group_layouts, pipelines) = match prepared {
            Some(p) => (p.layouts, p.pipelines),
            None => Self::layouts_and_pipelines(context, target_format, alpha_mode),
        };
        let dims = pipelines.solid_pictures.is_some();
        if let Some(bits) = fill_savings() {
            log::info!("fill savings: {bits}");
            gpui::set_fill_savings(if dims { bits } else { bits & !gpui::FILL_DIM });
        } else {
            gpui::soften_shadows();
            if dims {
                gpui::dim_pictures();
            }
        }
        let atlas_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("atlas_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniform_alignment = device.limits().min_uniform_buffer_offset_alignment as u64;
        let globals_size = std::mem::size_of::<GlobalParams>() as u64;
        let gamma_size = std::mem::size_of::<GammaParams>() as u64;
        let path_globals_offset = globals_size.next_multiple_of(uniform_alignment);
        let gamma_offset = (path_globals_offset + globals_size).next_multiple_of(uniform_alignment);
        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals_buffer"),
            size: gamma_offset + gamma_size,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (
            instance_data,
            instance_data_capacity,
            max_instance_data_size,
            instance_data_alignment,
        ) = if uses_webgl_instance_data {
            let max_texture_dimension = device.limits().max_texture_dimension_2d;
            let max_instance_data_size = (u64::from(max_texture_dimension).pow(2)
                * INSTANCE_TEXTURE_TEXEL_SIZE)
                .min(MAX_INSTANCE_BUFFER_SIZE);
            let initial_capacity = (2 * 1024 * 1024).min(max_instance_data_size);
            let (instance_data, capacity) =
                Self::create_instance_texture(&device, initial_capacity, max_texture_dimension);
            (
                instance_data,
                capacity,
                max_instance_data_size,
                INSTANCE_TEXTURE_TEXEL_SIZE,
            )
        } else {
            let max_buffer_size = device
                .limits()
                .max_buffer_size
                .min(device.limits().max_storage_buffer_binding_size)
                .min(MAX_INSTANCE_BUFFER_SIZE);
            let initial_capacity = (2 * 1024 * 1024).min(max_buffer_size);
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("instance_buffer"),
                size: initial_capacity,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            (
                InstanceData::Storage(buffer),
                initial_capacity,
                max_buffer_size,
                wgpu::COPY_BUFFER_ALIGNMENT,
            )
        };
        let globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals_bind_group"),
            layout: &bind_group_layouts.globals,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &globals_buffer,
                        offset: 0,
                        size: NonZeroU64::new(globals_size),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &globals_buffer,
                        offset: gamma_offset,
                        size: NonZeroU64::new(gamma_size),
                    }),
                },
            ],
        });
        let path_globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("path_globals_bind_group"),
            layout: &bind_group_layouts.globals,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &globals_buffer,
                        offset: path_globals_offset,
                        size: NonZeroU64::new(globals_size),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &globals_buffer,
                        offset: gamma_offset,
                        size: NonZeroU64::new(gamma_size),
                    }),
                },
            ],
        });
        let max_texture_size = device.limits().max_texture_dimension_2d;

        let instances_bind_group = instance_data.bind(&device, &bind_group_layouts.instances);

        Self {
            resources: WgpuResources {
                device,
                queue,
                pipelines,
                bind_group_layouts,
                atlas_sampler,
                atlas_texture_bind_groups: FxHashMap::default(),
                globals_buffer,
                globals_bind_group,
                path_globals_bind_group,
                instance_data,
                instances_bind_group,
                path_intermediate_texture: None,
                path_intermediate_view: None,
                path_msaa_texture: None,
                path_msaa_view: None,
                path_intermediate_bind_group: None,
            },
            atlas,
            path_globals_offset,
            gamma_offset,
            instance_data_capacity,
            max_instance_data_size,
            instance_data_alignment,
            uses_webgl_instance_data,
            rendering_params,
            is_bgr: false,
            dual_source_blending,
            adapter_info: context.adapter.get_info(),
            target_format,
            max_texture_size,
            pathless_frames: 0,
            path_origin: (0, 0),
            path_frame: (0, 0),
            instance_spares: std::collections::VecDeque::new(),
            globals_written: None,
            backdrops: None,
            frame_size: (0, 0),
            scissor: Vec::new(),
            limit_redraws: crate::damage::wanted(&context.adapter),
            damage: Default::default(),
            canvas: None,
            canvas_to: None,
            clear_pipeline: None,
        }
    }

    fn resources(&self) -> &WgpuResources {
        &self.resources
    }

    fn resources_mut(&mut self) -> &mut WgpuResources {
        &mut self.resources
    }

    /// Path rendering goes through an intermediate texture (and its multisampled twin) at
    /// least `width`×`height`: one large enough is kept, unless it is far larger than needed.
    fn ensure_intermediate_textures(&mut self, width: u32, height: u32) {
        if self.resources.path_intermediate_texture.as_ref().is_some_and(|texture| {
            let (w, h) = (texture.width(), texture.height());
            w >= width && h >= height && (w as u64 * h as u64) <= (width as u64 * height as u64 * 4).max(PATH_TEXTURE_KEPT)
        }) {
            return;
        }
        let max = self.max_texture_size;
        let (width, height) = (width.next_multiple_of(64).min(max), height.next_multiple_of(64).min(max));
        if let Some(texture) = &self.resources.path_intermediate_texture {
            texture.destroy();
        }
        if let Some(texture) = &self.resources.path_msaa_texture {
            texture.destroy();
        }

        let format = self.target_format;
        let path_sample_count = self.rendering_params.path_sample_count;
        let resources = &mut self.resources;

        let (texture, view) =
            Self::create_path_intermediate(&resources.device, format, width, height);
        resources.path_intermediate_texture = Some(texture);
        resources.path_intermediate_view = Some(view);

        let (path_msaa_texture, path_msaa_view) = Self::create_msaa_if_needed(
            &resources.device,
            format,
            width,
            height,
            path_sample_count,
        )
        .map(|(texture, view)| (Some(texture), Some(view)))
        .unwrap_or((None, None));
        resources.path_msaa_texture = path_msaa_texture;
        resources.path_msaa_view = path_msaa_view;
        resources.path_intermediate_bind_group = None;
        let samples = u64::from(path_sample_count.max(1)) + u64::from(path_sample_count > 1);
        crate::gpu_bytes::PATHS.store((u64::from(width) * u64::from(height) * 4 * samples) as i64, std::sync::atomic::Ordering::Relaxed);
    }

    fn render_frame(
        &mut self,
        scene: &Scene,
        target_view: &wgpu::TextureView,
        target_texture: Option<&wgpu::Texture>,
        size: Size<DevicePixels>,
        premultiplied_alpha: bool,
        clear_color: wgpu::Color,
    ) -> Result<wgpu::SubmissionIndex> {
        let clear_color = cleared_to(scene, clear_color);
        anyhow::ensure!(
            size.width.0 > 0 && size.height.0 > 0,
            "invalid render target size: {size:?}"
        );
        anyhow::ensure!(
            size.width.0 as u32 <= self.max_texture_size
                && size.height.0 as u32 <= self.max_texture_size,
            "render target size {size:?} exceeds maximum texture dimension {}",
            self.max_texture_size
        );

        if gpui::hitch::counting() {
            let (w, h) = (size.width.0 as f32, size.height.0 as f32);
            let redrawn = if self.scissor.is_empty() {
                1.
            } else {
                self.scissor.iter().map(|r| (r[2] as f32) * (r[3] as f32)).sum::<f32>() / (w * h).max(1.)
            };
            gpui::draw_stats::fill(scene.fill(gpui::size(gpui::ScaledPixels(w), gpui::ScaledPixels(h))), redrawn);
        }
        FRAMES.fetch_add(1, Ordering::Relaxed);
        if self.resources.pipelines.first_holes.is_none() && scene.polychrome_sprites.iter().any(|s| s.hole != 0) {
            let r = &self.resources;
            r.pipelines.poly_holes.get_or_init(|| {
                Self::create_hole_pipeline(&r.device, &r.bind_group_layouts, self.target_format, self.uses_webgl_instance_data)
            });
        }
        if scene.paths.iter().any(|p| p.feathered) {
            let r = &self.resources;
            r.pipelines.feathered_paths.get_or_init(|| {
                Self::create_feathered_pipeline(&r.device, &r.bind_group_layouts, self.target_format, self.uses_webgl_instance_data)
            });
        }
        if !scene.paths.iter().any(|p| p.needs_texture()) {
            self.pathless_frames = self.pathless_frames.saturating_add(1);
            if self.pathless_frames >= PATH_TEXTURE_IDLE_FRAMES {
                self.resources.invalidate_intermediate_textures();
            }
        } else {
            self.pathless_frames = 0;
            let reach = path_reach(scene.paths.iter().filter(|p| p.needs_texture()), size);
            self.path_origin = (reach[0], reach[1]);
            self.path_frame = (size.width.0 as u32, size.height.0 as u32);
            self.ensure_intermediate_textures(reach[2], reach[3]);
        }

        let gamma_params = GammaParams {
            gamma_ratios: self.rendering_params.gamma_ratios,
            grayscale_enhanced_contrast: self.rendering_params.grayscale_enhanced_contrast,
            subpixel_enhanced_contrast: self.rendering_params.subpixel_enhanced_contrast,
            is_bgr: self.is_bgr as u32,
            _pad: 0,
        };
        let globals = GlobalParams {
            viewport_size: [size.width.0 as f32, size.height.0 as f32],
            premultiplied_alpha: premultiplied_alpha as u32,
            pad: self.path_origin.0 | (self.path_origin.1 << 16),
            proj: projection_rows(scene),
        };
        let path_globals = GlobalParams {
            premultiplied_alpha: 0,
            ..globals
        };
        let written = ([globals, path_globals], gamma_params);
        if self.globals_written.as_ref().is_none_or(|w| bytemuck::bytes_of(&w.0) != bytemuck::bytes_of(&written.0) || bytemuck::bytes_of(&w.1) != bytemuck::bytes_of(&written.1)) {
            let (queue, buffer) = (&self.resources.queue, &self.resources.globals_buffer);
            queue.write_buffer(buffer, 0, bytemuck::bytes_of(&globals));
            queue.write_buffer(buffer, self.path_globals_offset, bytemuck::bytes_of(&path_globals));
            queue.write_buffer(buffer, self.gamma_offset, bytemuck::bytes_of(&gamma_params));
            self.globals_written = Some(written);
        }

        self.frame_size = (size.width.0 as u32, size.height.0 as u32);
        self.record_frame(scene, target_view, target_texture, clear_color)
            .inspect_err(|_| {
                // Queue writes are staged before encoding; flush them even if the frame fails.
                self.resources.queue.submit(self.atlas.take_uploads());
            })
    }

    fn set_scissor(&mut self, rects: Vec<crate::damage::Rect>) {
        if self.clear_pipeline.is_none() {
            self.clear_pipeline = Some(crate::damage::clear_pipeline(&self.resources.device, self.target_format));
        }
        self.scissor = rects;
    }

    /// Draws `scene` into the canvas where it differs from the last frame, then copies the
    /// canvas to `frame`.
    fn render_limited(
        &mut self,
        scene: &Scene,
        frame: &wgpu::Texture,
        size: Size<DevicePixels>,
        premultiplied_alpha: bool,
    ) -> Result<()> {
        let (width, height) = (size.width.0 as u32, size.height.0 as u32);
        let device = self.resources.device.clone();
        if self
            .canvas
            .as_ref()
            .is_none_or(|c| (c.width(), c.height(), c.format()) != (width, height, frame.format()))
        {
            self.canvas = Some(device.create_texture(&wgpu::TextureDescriptor {
                label: Some("canvas"),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: frame.format(),
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            }));
            self.damage.reset();
        }
        let canvas = self.canvas.clone().expect("made above");
        let key = crate::damage::key(frame.format(), premultiplied_alpha, cleared_to(scene, wgpu::Color::TRANSPARENT));
        self.damage.frame(scene, (width, height), key, &*self.atlas);
        let region = self.damage.latest();
        let view = canvas.create_view(&wgpu::TextureViewDescriptor::default());
        self.canvas_to = Some(frame.clone());
        match region {
            crate::damage::Region::Nothing => {
                let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("canvas_copy") });
                self.copy_canvas(&mut encoder);
                self.resources.queue.submit(std::iter::once(encoder.finish()));
            }
            crate::damage::Region::Rects(r) => {
                self.set_scissor(r);
                let drawn = self.render_frame(scene, &view, Some(&canvas), size, premultiplied_alpha, wgpu::Color::TRANSPARENT);
                self.scissor.clear();
                drawn.inspect_err(|_| self.damage.reset())?;
            }
            crate::damage::Region::All => {
                self.render_frame(scene, &view, Some(&canvas), size, premultiplied_alpha, wgpu::Color::TRANSPARENT)
                    .inspect_err(|_| self.damage.reset())?;
            }
        }
        Ok(())
    }

    fn copy_canvas(&mut self, encoder: &mut wgpu::CommandEncoder) {
        if let (Some(canvas), Some(to)) = (&self.canvas, self.canvas_to.take()) {
            encoder.copy_texture_to_texture(canvas.as_image_copy(), to.as_image_copy(), canvas.size());
        }
    }

    fn record_frame(
        &mut self,
        scene: &Scene,
        frame_view: &wgpu::TextureView,
        frame_texture: Option<&wgpu::Texture>,
        clear_color: wgpu::Color,
    ) -> Result<wgpu::SubmissionIndex> {
        let mut instance_offset = 0;
        let instance_bindings = self
            .write_instances(scene, &mut instance_offset)
            .with_context(|| {
                format!(
                    "scene too large: {} paths, {} shadows, {} quads, {} underlines, {} monochrome sprites, {} subpixel sprites, {} polychrome sprites",
                    scene.paths.len(),
                    scene.shadows.len(),
                    scene.quads.len(),
                    scene.underlines.len(),
                    scene.monochrome_sprites.len(),
                    scene.subpixel_sprites.len(),
                    scene.polychrome_sprites.len(),
                )
            })?;
        self.prepare_texture_bind_groups(scene);

        let mut encoder =
            self.resources()
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("main_encoder"),
                });

        // A surface that can't be copied from (GL) draws a frame that must blur offscreen, then
        // copies it over; with held blurs that is one frame per showing.
        let mut offscreen = None;
        if scene.backdrops.is_empty() {
            if let Some(backdrops) = &mut self.backdrops {
                backdrops.begin_frame(scene);
            }
        } else {
            let device = &self.resources.device;
            let format = frame_texture.map_or(self.target_format, |t| t.format());
            let backdrops = match &mut self.backdrops {
                Some(b) if b.format() == format => b,
                slot => slot.insert(crate::backdrop::Backdrops::new(device, format)),
            };
            backdrops.reserve(device, scene.backdrops.len() + 1);
            backdrops.begin_frame(scene);
            if frame_texture.is_none() && backdrops.must_read(scene) {
                let (width, height) = self.frame_size;
                let texture = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("backdrop_frame"),
                    size: wgpu::Extent3d { width: width.max(1), height: height.max(1), depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::COPY_SRC
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                });
                let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
                offscreen = Some((texture, view));
            }
        }
        let surface_view = frame_view;
        let frame_view = offscreen.as_ref().map_or(frame_view, |(_, view)| view);
        let backdrop_frame = offscreen
            .as_ref()
            .map(|(texture, _)| texture)
            .or(frame_texture)
            .filter(|_| !scene.backdrops.is_empty());
        let mut backdrops_drawn = 0;

        // Each break in the main pass makes a tiled GPU write the whole frame out and read it
        // back, so paths are rasterized up front whenever their batches can share the texture.
        let breaking = scene.paths.iter().any(|p| p.needs_texture());
        let paths_rasterized = if breaking && scene.textured_runs_disjoint() {
            let paths = scene.paths.iter().filter(|p| p.needs_texture());
            Some(self.draw_paths_to_intermediate(&mut encoder, paths, &mut instance_offset)?)
        } else {
            None
        };

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: frame_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: if self.scissor.is_empty() { wgpu::LoadOp::Clear(clear_color) } else { wgpu::LoadOp::Load },
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });
            // Paths break the pass to rasterize, so with them the rectangles are drawn as one.
            if breaking && self.scissor.len() > 1 {
                let b = self.scissor.iter().fold([u32::MAX, u32::MAX, 0, 0], |b, r| {
                    [b[0].min(r[0]), b[1].min(r[1]), b[2].max(r[0] + r[2]), b[3].max(r[1] + r[3])]
                });
                self.scissor = vec![[b[0], b[1], b[2] - b[0], b[3] - b[1]]];
            }
            let rects = if self.scissor.is_empty() { vec![None] } else { self.scissor.iter().copied().map(Some).collect() };
            for rect in rects {
                if let Some([x, y, w, h]) = rect {
                    pass.set_scissor_rect(x, y, w, h);
                    if let Some(clear) = &self.clear_pipeline {
                        pass.set_pipeline(clear);
                        pass.set_blend_constant(clear_color);
                        pass.draw(0..3, 0..1);
                    }
                }

                for batch in scene.batches() {
                    match batch {
                        PrimitiveBatch::Quads(range) => {
                            let pipelines = &self.resources().pipelines;
                            for (shading, run) in scene.quad_runs(range) {
                                let pipeline = match (shading, &pipelines.plain, &pipelines.gradients) {
                                    (Shading::Opaque, Some(plain), _) => &plain.opaque_quads,
                                    (Shading::Plain, Some(plain), _) => &plain.quads,
                                    (Shading::Gradient, _, Some([blended, _])) => blended,
                                    (Shading::OpaqueGradient, _, Some([_, opaque])) => opaque,
                                    _ => &pipelines.quads,
                                };
                                self.draw_instances(&instance_bindings.quads, pipeline, instance_range(run), &mut pass);
                            }
                        }
                        PrimitiveBatch::Shadows(range) => self.draw_instances(
                            &instance_bindings.shadows,
                            &self.resources().pipelines.shadows,
                            instance_range(range),
                            &mut pass,
                        ),
                        PrimitiveBatch::Paths(range) => {
                            for (textured, run) in scene.path_runs(range) {
                                let paths = &scene.paths[run];
                                if !textured {
                                    self.draw_feathered_paths(paths, &mut instance_offset, &mut pass)?;
                                    continue;
                                }
                                if let Some(rasterized) = paths_rasterized {
                                    if rasterized {
                                        self.draw_paths_from_intermediate(paths, &mut instance_offset, &mut pass)?;
                                    }
                                    continue;
                                }

                                drop(pass);
                                let rasterized = self.draw_paths_to_intermediate(&mut encoder, paths.iter(), &mut instance_offset)?;

                                pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                                    label: Some("main_pass_continued"),
                                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                        view: frame_view,
                                        resolve_target: None,
                                        ops: wgpu::Operations {
                                            load: wgpu::LoadOp::Load,
                                            store: wgpu::StoreOp::Store,
                                        },
                                        depth_slice: None,
                                    })],
                                    depth_stencil_attachment: None,
                                    ..Default::default()
                                });
                                if let Some([x, y, w, h]) = rect {
                                    pass.set_scissor_rect(x, y, w, h);
                                }

                                if rasterized {
                                    self.draw_paths_from_intermediate(paths, &mut instance_offset, &mut pass)?;
                                }
                            }
                        }
                        PrimitiveBatch::Underlines(range) => self.draw_instances(
                            &instance_bindings.underlines,
                            &self.resources().pipelines.underlines,
                            instance_range(range),
                            &mut pass,
                        ),
                        PrimitiveBatch::MonochromeSprites { texture_id, range } => {
                            let pipelines = &self.resources().pipelines;
                            for (shading, run) in scene.glyph_runs(range) {
                                let pipeline = match (shading, &pipelines.plain) {
                                    (Shading::Plain, Some(plain)) => &plain.glyphs,
                                    _ => &pipelines.mono_sprites,
                                };
                                self.draw_sprites(
                                    &instance_bindings.monochrome_sprites,
                                    texture_id,
                                    pipeline,
                                    instance_range(run),
                                    &mut pass,
                                )?;
                            }
                        }
                        PrimitiveBatch::SubpixelSprites { texture_id, range } => {
                            let resources = self.resources();
                            self.draw_sprites(
                                &instance_bindings.subpixel_sprites,
                                texture_id,
                                resources
                                    .pipelines
                                    .subpixel_sprites
                                    .as_ref()
                                    .unwrap_or(&resources.pipelines.mono_sprites),
                                instance_range(range),
                                &mut pass,
                            )?;
                        }
                        PrimitiveBatch::PolychromeSprites { texture_id, range } => {
                            // Runs of holes and plain sprites, each on its own pipeline.
                            let pipelines = &self.resources().pipelines;
                            let sprites = &scene.polychrome_sprites[range.clone()];
                            let mut start = 0;
                            while start < sprites.len() {
                                let hole = sprites[start].hole != 0;
                                let len = sprites[start..].iter().take_while(|s| (s.hole != 0) == hole).count();
                                let pipeline = match (hole, pipelines.poly_holes.get().or(pipelines.first_holes.as_ref())) {
                                    (false, _) => &pipelines.poly_sprites,
                                    (true, Some(holes)) => holes,
                                    (true, None) => {
                                        start += len;
                                        continue;
                                    }
                                };
                                let at = range.start + start;
                                start += len;
                                for (shading, run) in scene.picture_runs(at..at + len) {
                                    let pipeline = match shading {
                                        Shading::Opaque => pipelines.solid_pictures.as_ref(),
                                        Shading::Plain => pipelines.clear_pictures.as_ref(),
                                        _ => None,
                                    }
                                    .unwrap_or(pipeline);
                                    self.draw_sprites(
                                        &instance_bindings.polychrome_sprites,
                                        texture_id,
                                        pipeline,
                                        instance_range(run),
                                        &mut pass,
                                    )?;
                                }
                            }
                        }
                        // Surfaces are macOS-only for video playback and are not
                        // implemented by the WGPU renderer.
                        PrimitiveBatch::Surfaces(_surfaces) => {}
                        PrimitiveBatch::Backdrops(range) => {
                            let Some(backdrops) = self.backdrops.as_mut() else {
                                continue;
                            };
                            for backdrop in &scene.backdrops[range] {
                                // A held blur draws back with the pass whole; only a fresh one breaks it.
                                // It needs no frame to read, so it must be counted drawn even when there is
                                // none (an offscreen window's frame without a fresh blur): left uncounted it
                                // is dropped, and the blur alternates with a sharp frame.
                                if backdrops.held(backdrop) {
                                    backdrops.composite_latest(backdrop, &mut pass);
                                    continue;
                                }
                                // A surface that can't be copied from leaves the backdrop sharp.
                                let Some(frame) = backdrop_frame else {
                                    continue;
                                };
                                drop(pass);
                                let (device, queue) = (&self.resources.device, &self.resources.queue);
                                let composite = backdrops.blur(device, queue, &mut encoder, frame, backdrop, backdrops_drawn);
                                backdrops_drawn += 1;
                                pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                                    label: Some("main_pass_after_backdrop"),
                                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                        view: frame_view,
                                        resolve_target: None,
                                        ops: wgpu::Operations {
                                            load: wgpu::LoadOp::Load,
                                            store: wgpu::StoreOp::Store,
                                        },
                                        depth_slice: None,
                                    })],
                                    depth_stencil_attachment: None,
                                    ..Default::default()
                                });
                                if let Some([x, y, w, h]) = rect {
                                    pass.set_scissor_rect(x, y, w, h);
                                }
                                if composite {
                                    backdrops.composite_latest(backdrop, &mut pass);
                                }
                            }
                        }
                    }
                }
            }
        }

        if let (Some((_, view)), Some(backdrops)) = (&offscreen, &self.backdrops) {
            let (device, queue) = (&self.resources.device, &self.resources.queue);
            backdrops.copy_over(device, queue, &mut encoder, view, surface_view, self.frame_size, scene.backdrops.len());
        }

        self.copy_canvas(&mut encoder);
        let frame = self.atlas.take_uploads().into_iter().chain(std::iter::once(encoder.finish()));
        let submitting = web_time::Instant::now();
        let submission = self.resources().queue.submit(frame);
        gpui::hitch::part(gpui::hitch::SUBMIT, submitting.elapsed());
        Ok(submission)
    }

    fn write_instances(
        &mut self,
        scene: &Scene,
        instance_offset: &mut u64,
    ) -> Result<InstanceBindings> {
        self.rotate_instance_texture();
        let lists = unsafe {
            [
                Self::instance_records(&scene.quads),
                Self::instance_records(&scene.shadows),
                Self::instance_records(&scene.underlines),
                Self::instance_records(&scene.monochrome_sprites),
                Self::instance_records(&scene.subpixel_sprites),
                Self::instance_records(&scene.polychrome_sprites),
            ]
        };
        let mut end = 0u64;
        let offsets = lists.map(|(data, stride)| {
            let at = end.next_multiple_of(self.instance_alignment(stride));
            if data.is_empty() {
                return at;
            }
            end = at + self.instance_allocation(data);
            at
        });
        if end > self.instance_data_capacity {
            self.grow_instance_data(end)?;
        }
        *instance_offset = end;

        let resources = self.resources();
        match &resources.instance_data {
            InstanceData::Storage(buffer) => {
                if let Some(size) = NonZeroU64::new(end) {
                    let mut upload = resources
                        .queue
                        .write_buffer_with(buffer, 0, size)
                        .context("no memory for the frame's instances")?;
                    for ((data, _), at) in lists.iter().zip(offsets) {
                        if !data.is_empty() {
                            upload.slice(at as usize..at as usize + data.len()).copy_from_slice(data);
                        }
                    }
                }
            }
            InstanceData::Texture { .. } => {
                for ((data, _), at) in lists.iter().zip(offsets) {
                    Self::write_instance_texture(resources, at, data);
                }
            }
        }

        let mut bindings = lists.iter().zip(offsets).map(|((_, stride), at)| self.instance_binding(at, *stride));
        let mut next = || bindings.next().context("a binding for each list")?;
        Ok(InstanceBindings {
            quads: next()?,
            shadows: next()?,
            underlines: next()?,
            monochrome_sprites: next()?,
            subpixel_sprites: next()?,
            polychrome_sprites: next()?,
        })
    }

    /// A list's bytes and the size of one record.
    unsafe fn instance_records<T>(instances: &[T]) -> (&[u8], u64) {
        (unsafe { Self::instance_bytes(instances) }, (std::mem::size_of::<T>() as u64).max(1))
    }

    /// The whole buffer is bound, so an allocation starts on a multiple of its own record.
    fn instance_alignment(&self, stride: u64) -> u64 {
        least_common_multiple(self.instance_data_alignment, stride)
    }

    /// The texture transport ends on a whole texel: its last one is padded with zeroes.
    fn instance_allocation(&self, data: &[u8]) -> u64 {
        let size = data.len() as u64;
        if self.uses_webgl_instance_data { size.next_multiple_of(INSTANCE_TEXTURE_TEXEL_SIZE) } else { size }
    }

    fn instance_binding(&self, offset: u64, stride: u64) -> Result<InstanceBinding> {
        Ok(InstanceBinding {
            bind_group: self.resources().instances_bind_group.clone(),
            first_instance: u32::try_from(offset / stride).context("instance index exceeds u32 range")?,
        })
    }

    fn create_texture_bind_group(
        &self,
        label: &str,
        texture_view: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        let resources = self.resources();
        resources
            .device
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &resources.bind_group_layouts.texture,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(texture_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&resources.atlas_sampler),
                    },
                ],
            })
    }

    fn prepare_texture_bind_groups(&mut self, scene: &Scene) {
        let mut texture_ids = SmallVec::<[AtlasTextureId; 8]>::new();
        for batch in scene.batches() {
            let texture_id = match batch {
                PrimitiveBatch::MonochromeSprites { texture_id, .. }
                | PrimitiveBatch::SubpixelSprites { texture_id, .. }
                | PrimitiveBatch::PolychromeSprites { texture_id, .. } => texture_id,
                _ => continue,
            };
            if !texture_ids.contains(&texture_id) {
                texture_ids.push(texture_id);
            }
        }

        self.resources_mut()
            .atlas_texture_bind_groups
            .retain(|texture_id, _| texture_ids.contains(texture_id));

        for texture_id in texture_ids {
            let Some(texture_info) = self.atlas.get_texture_info(texture_id) else {
                self.resources_mut()
                    .atlas_texture_bind_groups
                    .remove(&texture_id);
                continue;
            };
            let is_current = self
                .resources()
                .atlas_texture_bind_groups
                .get(&texture_id)
                .is_some_and(|cached| cached.texture_generation == texture_info.generation);
            if is_current {
                continue;
            }

            let bind_group =
                self.create_texture_bind_group("atlas_texture_bind_group", &texture_info.view);
            self.resources_mut().atlas_texture_bind_groups.insert(
                texture_id,
                CachedTextureBindGroup {
                    texture_generation: texture_info.generation,
                    bind_group,
                },
            );
        }
    }

    fn draw_instances(
        &self,
        instances: &InstanceBinding,
        pipeline: &wgpu::RenderPipeline,
        range: Range<u32>,
        pass: &mut wgpu::RenderPass<'_>,
    ) {
        if range.is_empty() {
            return;
        }
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.resources().globals_bind_group, &[]);
        pass.set_bind_group(1, &instances.bind_group, &[]);
        pass.draw(
            0..4,
            instances.first_instance + range.start..instances.first_instance + range.end,
        );
    }

    fn draw_sprites(
        &self,
        sprite_instances: &InstanceBinding,
        texture_id: AtlasTextureId,
        pipeline: &wgpu::RenderPipeline,
        range: Range<u32>,
        pass: &mut wgpu::RenderPass<'_>,
    ) -> Result<()> {
        if range.is_empty() {
            return Ok(());
        }
        let resources = self.resources();
        // The atlas has released this texture; the batch belongs to a stale
        // paint that will be replaced once its view re-renders.
        let Some(texture) = resources.atlas_texture_bind_groups.get(&texture_id) else {
            return Ok(());
        };
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &resources.globals_bind_group, &[]);
        pass.set_bind_group(1, &sprite_instances.bind_group, &[]);
        pass.set_bind_group(2, &texture.bind_group, &[]);
        pass.draw(
            0..4,
            sprite_instances.first_instance + range.start
                ..sprite_instances.first_instance + range.end,
        );
        Ok(())
    }

    unsafe fn instance_bytes<T>(instances: &[T]) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                instances.as_ptr() as *const u8,
                std::mem::size_of_val(instances),
            )
        }
    }

    fn draw_paths_from_intermediate(
        &mut self,
        paths: &[Path<ScaledPixels>],
        instance_offset: &mut u64,
        pass: &mut wgpu::RenderPass<'_>,
    ) -> Result<()> {
        let first_path = &paths[0];
        let sprites: Vec<PathSprite> = if paths.last().map(|p| &p.order) == Some(&first_path.order)
        {
            paths
                .iter()
                .map(|p| PathSprite {
                    bounds: p.clipped_bounds(),
                })
                .collect()
        } else {
            let mut bounds = first_path.clipped_bounds();
            for path in paths.iter().skip(1) {
                bounds = bounds.union(&path.clipped_bounds());
            }
            vec![PathSprite { bounds }]
        };

        let Some(path_intermediate_view) = self.resources().path_intermediate_view.clone() else {
            return Ok(());
        };
        let instances =
            self.write_instance_binding(instance_offset, &sprites)?;
        if self.resources().path_intermediate_bind_group.is_none() {
            let bind_group = self.create_texture_bind_group(
                "path_intermediate_texture_bind_group",
                &path_intermediate_view,
            );
            self.resources_mut().path_intermediate_bind_group = Some(bind_group);
        }
        let resources = self.resources();
        let Some(texture) = resources.path_intermediate_bind_group.as_ref() else {
            return Ok(());
        };
        pass.set_pipeline(&resources.pipelines.paths);
        pass.set_bind_group(0, &resources.globals_bind_group, &[]);
        pass.set_bind_group(1, &instances.bind_group, &[]);
        pass.set_bind_group(2, texture, &[]);
        pass.draw(
            0..4,
            instances.first_instance..instances.first_instance + sprites.len() as u32,
        );
        Ok(())
    }

    /// Draws feathered paths where they lie: no pass of their own, no texture between.
    fn draw_feathered_paths(
        &mut self,
        paths: &[Path<ScaledPixels>],
        instance_offset: &mut u64,
        pass: &mut wgpu::RenderPass<'_>,
    ) -> Result<()> {
        let vertices = path_vertices(paths.iter());
        if vertices.is_empty() {
            return Ok(());
        }
        let binding = self.write_instance_binding(instance_offset, &vertices)?;
        let resources = self.resources();
        let Some(pipeline) = resources.pipelines.feathered_paths.get() else {
            return Ok(());
        };
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &resources.path_globals_bind_group, &[]);
        pass.set_bind_group(1, &binding.bind_group, &[]);
        pass.draw(binding.first_instance..binding.first_instance + vertices.len() as u32, 0..1);
        Ok(())
    }

    fn draw_paths_to_intermediate<'a>(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        paths: impl Iterator<Item = &'a Path<ScaledPixels>>,
        instance_offset: &mut u64,
    ) -> Result<bool> {
        let vertices = path_vertices(paths);
        if vertices.is_empty() {
            return Ok(false);
        }

        let vertex_binding = self.write_instance_binding(
            instance_offset,
            &vertices,
        )?;

        let resources = self.resources();
        let Some(path_intermediate_view) = resources.path_intermediate_view.as_ref() else {
            return Ok(false);
        };

        let (target_view, resolve_target) = if let Some(ref msaa_view) = resources.path_msaa_view {
            (msaa_view, Some(path_intermediate_view))
        } else {
            (path_intermediate_view, None)
        };

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("path_rasterization_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    resolve_target,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        // Only the resolve is read; storing the samples too would write 4x the frame.
                        store: if resolve_target.is_some() { wgpu::StoreOp::Discard } else { wgpu::StoreOp::Store },
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                ..Default::default()
            });

            // The frame drawn shifted so the texture's corner is the paths' reach's.
            let ((ox, oy), (fw, fh)) = (self.path_origin, self.path_frame);
            pass.set_viewport(-(ox as f32), -(oy as f32), fw as f32, fh as f32, 0., 1.);
            pass.set_pipeline(&resources.pipelines.path_rasterization);
            pass.set_bind_group(0, &resources.path_globals_bind_group, &[]);
            pass.set_bind_group(1, &vertex_binding.bind_group, &[]);
            // The path rasterization shader loads records by vertex index
            // rather than instance index, so the allocation's base shifts the
            // vertex range here.
            pass.draw(
                vertex_binding.first_instance
                    ..vertex_binding.first_instance + vertices.len() as u32,
                0..1,
            );
        }

        Ok(true)
    }

    fn write_instance_binding<T>(
        &mut self,
        instance_offset: &mut u64,
        instances: &[T],
    ) -> Result<InstanceBinding> {
        let (data, stride) = unsafe { Self::instance_records(instances) };
        let size = self.instance_allocation(data);
        let mut offset = (*instance_offset).next_multiple_of(self.instance_alignment(stride));
        if offset + size > self.instance_data_capacity {
            self.grow_instance_data(size)?;
            offset = 0;
        }
        *instance_offset = offset + size;

        let resources = self.resources();
        if !data.is_empty() {
            match &resources.instance_data {
                InstanceData::Storage(buffer) => resources.queue.write_buffer(buffer, offset, data),
                InstanceData::Texture { .. } => {
                    Self::write_instance_texture(resources, offset, data)
                }
            }
        }
        self.instance_binding(offset, stride)
    }

    fn write_instance_texture(resources: &WgpuResources, offset: u64, data: &[u8]) {
        let InstanceData::Texture {
            texture,
            width,
            height,
            ..
        } = &resources.instance_data
        else {
            return;
        };
        let mut byte_offset = 0usize;
        let mut texel_offset = offset / INSTANCE_TEXTURE_TEXEL_SIZE;
        while byte_offset < data.len() {
            let x = (texel_offset % u64::from(*width)) as u32;
            let y = (texel_offset / u64::from(*width)) as u32;
            if y >= *height {
                // The capacity check in write_instance_binding should make this
                // unreachable. Truncating silently would leave stale bytes in the
                // texture and draw garbage for the remaining instances.
                debug_assert!(
                    false,
                    "instance texture write out of bounds: row {y} >= height {}",
                    *height
                );
                log::error!(
                    "instance texture write out of bounds; dropping {} bytes of instance data",
                    data.len() - byte_offset
                );
                return;
            }
            let available_texels = u64::from(*width - x);
            let remaining_bytes = data.len() - byte_offset;
            let complete_texels = remaining_bytes as u64 / INSTANCE_TEXTURE_TEXEL_SIZE;
            let texels = complete_texels.min(available_texels);
            if texels > 0 {
                let byte_count = (texels * INSTANCE_TEXTURE_TEXEL_SIZE) as usize;
                resources.queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d { x, y, z: 0 },
                        aspect: wgpu::TextureAspect::All,
                    },
                    &data[byte_offset..byte_offset + byte_count],
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(byte_count as u32),
                        rows_per_image: None,
                    },
                    wgpu::Extent3d {
                        width: texels as u32,
                        height: 1,
                        depth_or_array_layers: 1,
                    },
                );
                byte_offset += byte_count;
                texel_offset += texels;
                continue;
            }

            let mut final_texel = [0; INSTANCE_TEXTURE_TEXEL_SIZE as usize];
            final_texel[..remaining_bytes].copy_from_slice(&data[byte_offset..]);
            resources.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d { x, y, z: 0 },
                    aspect: wgpu::TextureAspect::All,
                },
                &final_texel,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(INSTANCE_TEXTURE_TEXEL_SIZE as u32),
                    rows_per_image: None,
                },
                wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
            );
            break;
        }
    }

    /// On GL, this frame's instances go where no frame in flight reads.
    fn rotate_instance_texture(&mut self) {
        const SPARES: usize = 2;
        // Vulkan, Metal and DX12 order buffer writes against the frames in flight themselves.
        if self.adapter_info.backend != wgpu::Backend::Gl {
            return;
        }
        let capacity = self.instance_data_capacity;
        let spare = if self.instance_spares.len() >= SPARES { self.instance_spares.pop_front() } else { None };
        let (data, bind_group, next_capacity) = match spare {
            Some((data, bind_group, held)) if held >= capacity => (data, Some(bind_group), held),
            _ if self.uses_webgl_instance_data => {
                let max_texture_dimension = self.resources.device.limits().max_texture_dimension_2d;
                let (data, capacity) =
                    Self::create_instance_texture(&self.resources.device, capacity, max_texture_dimension);
                (data, None, capacity)
            }
            _ => {
                let buffer = self.resources.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("instance_buffer"),
                    size: capacity,
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                (InstanceData::Storage(buffer), None, capacity)
            }
        };
        let resources = &mut self.resources;
        let bind_group = bind_group
            .unwrap_or_else(|| data.bind(&resources.device, &resources.bind_group_layouts.instances));
        let old = std::mem::replace(&mut resources.instance_data, data);
        let old_group = std::mem::replace(&mut resources.instances_bind_group, bind_group);
        self.instance_spares.push_back((old, old_group, capacity));
        self.instance_data_capacity = next_capacity;
    }

    fn grow_instance_data(&mut self, required: u64) -> Result<()> {
        let capacity = (self.instance_data_capacity * 2)
            .max(required.next_power_of_two())
            .min(self.max_instance_data_size);
        anyhow::ensure!(
            capacity >= required,
            "instance data needs {required} bytes, above the maximum of {}",
            self.max_instance_data_size
        );
        anyhow::ensure!(
            capacity > self.instance_data_capacity,
            "frame instance data exceeds the {}-byte maximum",
            self.max_instance_data_size
        );
        log::debug!(
            "instance data grown from {} to {capacity}",
            self.instance_data_capacity
        );
        // Bindings made earlier in the frame keep the previous buffer or
        // texture alive, so allocations written before the grow remain valid;
        // only subsequent writes land in the new allocation.
        let uses_webgl_instance_data = self.uses_webgl_instance_data;
        let resources = self.resources_mut();
        if uses_webgl_instance_data {
            let max_texture_dimension = resources.device.limits().max_texture_dimension_2d;
            let (instance_data, actual_capacity) =
                Self::create_instance_texture(&resources.device, capacity, max_texture_dimension);
            resources.instance_data = instance_data;
            self.instance_data_capacity = actual_capacity;
        } else {
            resources.instance_data =
                InstanceData::Storage(resources.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("instance_buffer"),
                    size: capacity,
                    usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
            self.instance_data_capacity = capacity;
        }
        let resources = self.resources_mut();
        resources.instances_bind_group =
            resources.instance_data.bind(&resources.device, &resources.bind_group_layouts.instances);
        Ok(())
    }
}

impl WgpuRenderer {
    /// Mark the surface as unconfigured so rendering is skipped until a new
    /// surface is provided via [`replace_surface`](Self::replace_surface).
    ///
    /// This does **not** drop the renderer — the device, queue, atlas, and
    /// pipelines stay alive.  Use this when the native window is destroyed
    /// (e.g. Android `TerminateWindow`) but you intend to re-create the
    /// surface later without losing cached atlas textures.
    pub fn unconfigure_surface(&mut self) {
        self.state = match std::mem::replace(&mut self.state, RendererState::Released) {
            RendererState::Ready { core, surface } => {
                drop(surface);
                RendererState::Unconfigured { core }
            }
            state @ (RendererState::Unconfigured { .. } | RendererState::Released) => state,
        };
        // Drop intermediate textures since they reference the old surface size.
        if let Some(core) = self.core_mut() {
            core.resources.invalidate_intermediate_textures();
        }
    }

    /// Replace the wgpu surface with a new one (e.g. after Android destroys
    /// and recreates the native window).  Keeps the device, queue, atlas, and
    /// all pipelines intact so cached `AtlasTextureId`s remain valid.
    ///
    /// The `instance` **must** be the same [`wgpu::Instance`] that was used to
    /// create the adapter and device (i.e. from the [`WgpuContext`]).  Using a
    /// different instance will cause a "Device does not exist" panic because
    /// the wgpu device is bound to its originating instance.
    #[cfg(not(target_family = "wasm"))]
    pub fn replace_surface<W: HasWindowHandle>(
        &mut self,
        window: &W,
        config: WgpuSurfaceConfig,
        instance: &wgpu::Instance,
    ) -> anyhow::Result<()> {
        let window_handle = window
            .window_handle()
            .map_err(|e| anyhow::anyhow!("Failed to get window handle: {e}"))?;

        let surface = create_surface(instance, window_handle.as_raw())?;

        let width = (config.size.width.0 as u32).max(1);
        let height = (config.size.height.0 as u32).max(1);

        let alpha_mode = if config.transparent {
            self.transparent_alpha_mode
        } else {
            self.opaque_alpha_mode
        };

        self.surface_config.width = width;
        self.surface_config.height = height;
        self.surface_config.alpha_mode = alpha_mode;
        if let Some(mode) = config.preferred_present_mode {
            self.surface_config.present_mode = if self.present_modes.contains(&mode) {
                mode
            } else {
                wgpu::PresentMode::Fifo
            };
        }

        let mut core = match std::mem::replace(&mut self.state, RendererState::Released) {
            RendererState::Ready {
                core,
                surface: old_surface,
            } => {
                drop(old_surface);
                core
            }
            RendererState::Unconfigured { core } => core,
            RendererState::Released => {
                anyhow::bail!("Cannot replace the surface: GPU resources have been released")
            }
        };
        // Acquiring from a surface whose configure failed panics inside wgpu.
        let scope = core.resources.device.push_error_scope(wgpu::ErrorFilter::Validation);
        surface.configure(&core.resources.device, &self.surface_config);
        let error = gpui::block_on(scope.pop());
        core.resources.invalidate_intermediate_textures();
        if let Some(error) = error {
            self.state = RendererState::Unconfigured { core };
            anyhow::bail!("surface configuration failed: {error}");
        }
        self.state = RendererState::Ready { surface, core };

        Ok(())
    }

    pub fn destroy(&mut self) {
        // Release surface-bound GPU resources eagerly so the underlying native
        // window can be destroyed before the renderer itself is dropped.
        self.state = RendererState::Released;
    }

    /// Returns true if the GPU device was lost and recovery is needed.
    pub fn device_lost(&self) -> bool {
        self.device_errors.device_lost()
    }

    /// Returns true if a redraw is needed because GPU state was cleared.
    /// Calling this method clears the flag.
    pub fn needs_redraw(&mut self) -> bool {
        std::mem::take(&mut self.needs_redraw)
    }

    /// Recovers from a lost GPU device by recreating the renderer with a new context.
    ///
    /// Call this after detecting `device_lost()` returns true.
    ///
    /// This method coordinates recovery across multiple windows:
    /// - The first window to call this will recreate the shared context
    /// - Subsequent windows will adopt the already-recovered context
    /// Moves the renderer onto a new context after the browser took the old one away (a lost
    /// WebGL context or WebGPU device). The atlas is kept, emptied, so tiles re-upload lazily.
    #[cfg(target_family = "wasm")]
    pub fn replace_context(&mut self, context: &WgpuContext, surface: wgpu::Surface<'static>) -> anyhow::Result<()> {
        let config = WgpuSurfaceConfig {
            size: gpui::Size {
                width: gpui::DevicePixels(self.surface_config.width as i32),
                height: gpui::DevicePixels(self.surface_config.height as i32),
            },
            transparent: self.surface_config.alpha_mode != wgpu::CompositeAlphaMode::Opaque,
            preferred_present_mode: Some(self.surface_config.present_mode),
        };
        self.state = RendererState::Released;
        self.atlas.handle_device_lost(context);
        let is_bgr = self.is_bgr;
        *self = Self::new_internal(None, context, surface, config, false, None, self.atlas.clone(), None)?;
        self.set_subpixel_layout(is_bgr);
        Ok(())
    }

    #[cfg(not(target_family = "wasm"))]
    pub fn recover<W>(&mut self, window: &W) -> anyhow::Result<()>
    where
        W: HasWindowHandle + HasDisplayHandle + std::fmt::Debug + Send + Sync + Clone + 'static,
    {
        let gpu_context = self.context.as_ref().expect("recover requires gpu_context");

        // Check if another window already recovered the context
        let needs_new_context = gpu_context
            .borrow()
            .as_ref()
            .is_none_or(|ctx| ctx.device_lost());

        let window_handle = window
            .window_handle()
            .map_err(|e| anyhow::anyhow!("Failed to get window handle: {e}"))?;

        let config = WgpuSurfaceConfig {
            size: gpui::Size {
                width: gpui::DevicePixels(self.surface_config.width as i32),
                height: gpui::DevicePixels(self.surface_config.height as i32),
            },
            transparent: self.surface_config.alpha_mode != wgpu::CompositeAlphaMode::Opaque,
            preferred_present_mode: Some(self.surface_config.present_mode),
        };

        let surface = if needs_new_context {
            log::warn!("GPU device lost, recreating context...");

            // Drop old resources to release Arc<Device>/Arc<Queue> and GPU resources
            self.state = RendererState::Released;
            *gpu_context.borrow_mut() = None;

            // Wait briefly for the GPU driver to stabilize, then try to
            // recreate the context without software renderers. If this fails
            // the caller should request another frame and retry — the real GPU
            // may need more time to come back (e.g. after suspend/resume).
            std::thread::sleep(std::time::Duration::from_millis(350));

            let instance = WgpuContext::instance(|| Some(Box::new(window.clone())));
            let surface = create_surface(&instance, window_handle.as_raw())?;
            let new_context = WgpuContext::new_rejecting_software(
                instance,
                &surface,
                &config,
                self.compositor_gpu,
            )?;
            *gpu_context.borrow_mut() = Some(new_context);
            surface
        } else {
            let ctx_ref = gpu_context.borrow();
            let instance = &ctx_ref.as_ref().unwrap().instance;
            create_surface(instance, window_handle.as_raw())?
        };

        let gpu_context = Rc::clone(gpu_context);
        let ctx_ref = gpu_context.borrow();
        let context = ctx_ref.as_ref().expect("context should exist");

        self.state = RendererState::Released;
        self.atlas.handle_device_lost(context);

        let is_bgr = self.is_bgr;
        *self = Self::new_internal(
            Some(gpu_context.clone()),
            context,
            surface,
            config,
            needs_new_context,
            self.compositor_gpu,
            self.atlas.clone(),
            None,
        )?;
        self.set_subpixel_layout(is_bgr);

        log::info!("GPU recovery complete");
        Ok(())
    }
}

#[cfg(all(
    not(target_family = "wasm"),
    any(test, feature = "bench-support", feature = "test-support")
))]
struct HeadlessRenderTarget {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

#[cfg(all(
    not(target_family = "wasm"),
    any(test, feature = "bench-support", feature = "test-support")
))]
impl HeadlessRenderTarget {
    fn size(&self) -> Size<DevicePixels> {
        Size {
            width: DevicePixels(self.texture.width() as i32),
            height: DevicePixels(self.texture.height() as i32),
        }
    }
}

#[cfg(all(
    not(target_family = "wasm"),
    any(test, feature = "bench-support", feature = "test-support")
))]
pub struct WgpuHeadlessRenderer {
    context: WgpuContext,
    core: WgpuRendererCore,
    render_target: Option<HeadlessRenderTarget>,
    observed_error_generation: u64,
}

#[cfg(all(
    not(target_family = "wasm"),
    any(test, feature = "bench-support", feature = "test-support")
))]
impl WgpuHeadlessRenderer {
    pub fn new() -> anyhow::Result<Self> {
        let (context, target_format) = WgpuContext::new_headless()?;
        // The device may be shared with earlier renderers; observe only errors raised from
        // here on, including any while this renderer builds its pipelines.
        let observed_error_generation = context.errors().current_generation();
        let atlas = Arc::new(WgpuAtlas::from_context(&context));
        let core = WgpuRendererCore::new(
            &context,
            atlas,
            target_format,
            wgpu::CompositeAlphaMode::Opaque,
            None,
        );

        Ok(Self {
            context,
            core,
            render_target: None,
            observed_error_generation,
        })
    }

    fn ensure_render_target(&mut self, size: Size<DevicePixels>) -> anyhow::Result<()> {
        anyhow::ensure!(
            size.width.0 > 0 && size.height.0 > 0,
            "invalid headless render target size: {size:?}"
        );
        anyhow::ensure!(
            size.width.0 as u32 <= self.core.max_texture_size
                && size.height.0 as u32 <= self.core.max_texture_size,
            "headless render target size {size:?} exceeds maximum texture dimension {}",
            self.core.max_texture_size
        );
        if self
            .render_target
            .as_ref()
            .is_some_and(|target| target.size() == size)
        {
            return Ok(());
        }

        let texture = self
            .core
            .resources
            .device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("headless_render_target"),
                size: wgpu::Extent3d {
                    width: size.width.0 as u32,
                    height: size.height.0 as u32,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.core.target_format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.render_target = Some(HeadlessRenderTarget { texture, view });
        Ok(())
    }

    fn check_gpu_errors(&mut self) -> anyhow::Result<()> {
        anyhow::ensure!(
            !self.context.device_lost(),
            "GPU device was lost during headless rendering"
        );
        if let Some(error) = self
            .context
            .errors()
            .observe_error(&mut self.observed_error_generation)
        {
            anyhow::bail!("GPU error during headless rendering: {error}");
        }
        Ok(())
    }

    fn render(&mut self, scene: &Scene, size: Size<DevicePixels>) -> anyhow::Result<()> {
        self.check_gpu_errors()?;
        self.ensure_render_target(size)?;
        let view = self
            .render_target
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Headless render target was not created"))?
            .view
            .clone();
        self.core
            .render_frame(scene, &view, None, size, false, wgpu::Color::BLACK)?;
        Ok(())
    }

    /// Copies the current render target back to the CPU. Dimensions come from the
    /// target texture itself, so the copy can never disagree with what was rendered.
    fn read_image(&mut self) -> anyhow::Result<image::RgbaImage> {
        let target = self
            .render_target
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Headless render target was not created"))?;
        let width = target.texture.width();
        let height = target.texture.height();
        let bytes_per_row = width
            .checked_mul(4)
            .ok_or_else(|| anyhow::anyhow!("Headless render target row size overflowed"))?;
        let padded_bytes_per_row = bytes_per_row
            .checked_next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            .ok_or_else(|| anyhow::anyhow!("Headless padded row size overflowed"))?;
        let buffer_size = u64::from(padded_bytes_per_row)
            .checked_mul(u64::from(height))
            .ok_or_else(|| anyhow::anyhow!("Headless readback buffer size overflowed"))?;
        anyhow::ensure!(
            buffer_size <= self.core.resources.device.limits().max_buffer_size,
            "Headless readback buffer size {buffer_size} exceeds maximum buffer size {}",
            self.core.resources.device.limits().max_buffer_size
        );
        let readback_buffer = self
            .core
            .resources
            .device
            .create_buffer(&wgpu::BufferDescriptor {
                label: Some("headless_readback_buffer"),
                size: buffer_size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
        let mut encoder =
            self.core
                .resources
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("headless_readback_encoder"),
                });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback_buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        let submission = self
            .core
            .resources
            .queue
            .submit(std::iter::once(encoder.finish()));
        let (sender, receiver) = std::sync::mpsc::channel();
        readback_buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                if sender.send(result).is_err() {
                    log::error!("Headless readback receiver was dropped before mapping completed");
                }
            });
        self.core
            .resources
            .device
            .poll(wgpu::PollType::Wait {
                submission_index: Some(submission),
                timeout: Some(std::time::Duration::from_secs(30)),
            })
            .map_err(|error| anyhow::anyhow!("Failed to wait for headless rendering: {error}"))?;
        receiver
            .recv_timeout(std::time::Duration::from_secs(30))
            .map_err(|error| anyhow::anyhow!("Failed to receive headless mapping result: {error}"))?
            .map_err(|error| anyhow::anyhow!("Failed to map headless readback buffer: {error}"))?;
        self.check_gpu_errors()?;

        let mapped_data = readback_buffer.slice(..).get_mapped_range()?;
        let pixel_capacity = usize::try_from(u64::from(bytes_per_row) * u64::from(height))
            .map_err(|_| anyhow::anyhow!("Headless image size exceeds addressable memory"))?;
        let mut pixels = Vec::with_capacity(pixel_capacity);
        for row in mapped_data
            .chunks_exact(padded_bytes_per_row as usize)
            .take(height as usize)
        {
            pixels.extend_from_slice(&row[..bytes_per_row as usize]);
        }
        drop(mapped_data);
        readback_buffer.unmap();

        if self.core.target_format == wgpu::TextureFormat::Bgra8Unorm {
            for pixel in pixels.chunks_exact_mut(4) {
                pixel.swap(0, 2);
            }
        }

        image::RgbaImage::from_raw(width, height, pixels)
            .ok_or_else(|| anyhow::anyhow!("Failed to create image from headless pixel data"))
    }
}

#[cfg(all(
    not(target_family = "wasm"),
    any(test, feature = "bench-support", feature = "test-support")
))]
impl gpui::PlatformHeadlessRenderer for WgpuHeadlessRenderer {
    fn render_scene_to_image(
        &mut self,
        scene: &Scene,
        size: Size<DevicePixels>,
    ) -> anyhow::Result<image::RgbaImage> {
        self.render(scene, size)?;
        self.read_image()
    }

    fn render_scene(&mut self, scene: &Scene, size: Size<DevicePixels>) -> anyhow::Result<()> {
        self.render(scene, size)
    }

    fn sprite_atlas(&self) -> Arc<dyn gpui::PlatformAtlas> {
        self.core.atlas.clone()
    }
}

fn instance_range(range: Range<usize>) -> Range<u32> {
    range.start as u32..range.end as u32
}

#[cfg(not(target_family = "wasm"))]
fn create_surface(
    instance: &wgpu::Instance,
    raw_window_handle: raw_window_handle::RawWindowHandle,
) -> anyhow::Result<wgpu::Surface<'static>> {
    unsafe {
        instance
            .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                // Fall back to the display handle already provided via InstanceDescriptor::display.
                raw_display_handle: None,
                raw_window_handle,
            })
            .map_err(|e| anyhow::anyhow!("{e}"))
    }
}

struct RenderingParameters {
    path_sample_count: u32,
    gamma_ratios: [f32; 4],
    grayscale_enhanced_contrast: f32,
    subpixel_enhanced_contrast: f32,
}

impl RenderingParameters {
    fn new(adapter: &wgpu::Adapter, surface_format: wgpu::TextureFormat) -> Self {
        use std::env;

        let format_features = adapter.get_texture_format_features(surface_format);
        let path_sample_count = [4, 2, 1]
            .into_iter()
            .find(|&n| format_features.flags.sample_count_supported(n))
            .unwrap_or(1);

        let gamma = env::var("ZED_FONTS_GAMMA")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.8_f32)
            .clamp(1.0, 2.2);
        let gamma_ratios = get_gamma_correction_ratios(gamma);

        let grayscale_enhanced_contrast = env::var("ZED_FONTS_GRAYSCALE_ENHANCED_CONTRAST")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0_f32)
            .max(0.0);

        let subpixel_enhanced_contrast = env::var("ZED_FONTS_SUBPIXEL_ENHANCED_CONTRAST")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.5_f32)
            .max(0.0);

        Self {
            path_sample_count,
            gamma_ratios,
            grayscale_enhanced_contrast,
            subpixel_enhanced_contrast,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        BorderStyle, ColorSpace, ContentMask, Corners, Edges, Hsla, MonochromeSprite,
        PolychromeSprite, Quad, Shadow, Size, SubpixelSprite, Underline, linear_color_stop,
        linear_gradient,
    };
    #[cfg(target_os = "linux")]
    use gpui::{DevicePixels, PlatformHeadlessRenderer, Scene};

    #[cfg(target_os = "linux")]
    fn device_size(width: i32, height: i32) -> Size<DevicePixels> {
        Size {
            width: DevicePixels(width),
            height: DevicePixels(height),
        }
    }

    #[cfg(target_os = "linux")]
    fn solid_quad(x: f32, y: f32, width: f32, height: f32, color: Hsla) -> Quad {
        let bounds = Bounds {
            origin: Point {
                x: x.into(),
                y: y.into(),
            },
            size: Size {
                width: width.into(),
                height: height.into(),
            },
        };
        Quad {
            order: 0,
            border_style: BorderStyle::Solid,
            bounds,
            content_mask: ContentMask::new(bounds),
            background: color.into(),
            border_color: color,
            corner_radii: Corners::default(),
            border_widths: Edges::default(),
        }
    }

    /// Channels are compared with a small tolerance so the assertions hold across
    /// drivers without pinning exact rasterizer output.
    #[cfg(target_os = "linux")]
    fn assert_pixel(image: &image::RgbaImage, x: u32, y: u32, expected: [u8; 4]) {
        let actual = image.get_pixel(x, y).0;
        assert!(
            actual
                .iter()
                .zip(expected)
                .all(|(actual, expected)| actual.abs_diff(expected) <= 3),
            "pixel ({x}, {y}) was {actual:?}, expected {expected:?}"
        );
    }

    #[cfg(target_os = "linux")]
    const RED: [u8; 4] = [255, 0, 0, 255];
    #[cfg(target_os = "linux")]
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    #[cfg(target_os = "linux")]
    const BLACK: [u8; 4] = [0, 0, 0, 255];

    #[cfg(target_os = "linux")]
    #[test]
    fn headless_renderer_draws_quads_with_distinct_colors() -> anyhow::Result<()> {
        let mut renderer = WgpuHeadlessRenderer::new()?;
        let mut scene = Scene::default();
        scene.insert_primitive(solid_quad(0.0, 0.0, 32.0, 32.0, gpui::red()));
        scene.insert_primitive(solid_quad(32.0, 0.0, 32.0, 32.0, gpui::blue()));
        scene.finish();

        let image = renderer.render_scene_to_image(&scene, device_size(64, 32))?;
        assert_eq!(image.dimensions(), (64, 32));
        assert_pixel(&image, 8, 16, RED);
        assert_pixel(&image, 24, 16, RED);
        assert_pixel(&image, 40, 16, BLUE);
        assert_pixel(&image, 56, 16, BLUE);
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn headless_renderer_captures_each_requested_size() -> anyhow::Result<()> {
        let mut renderer = WgpuHeadlessRenderer::new()?;
        let mut scene = Scene::default();
        scene.insert_primitive(solid_quad(2.0, 2.0, 4.0, 3.0, gpui::red()));
        scene.finish();

        // 13 px rows are 52 bytes, forcing readback to strip copy-row padding.
        let image = renderer.render_scene_to_image(&scene, device_size(13, 7))?;
        assert_eq!(image.dimensions(), (13, 7));
        assert_pixel(&image, 0, 0, BLACK);
        assert_pixel(&image, 3, 3, RED);
        assert_pixel(&image, 12, 6, BLACK);

        let image = renderer.render_scene_to_image(&scene, device_size(17, 9))?;
        assert_eq!(image.dimensions(), (17, 9));
        assert_pixel(&image, 3, 3, RED);
        assert_pixel(&image, 16, 8, BLACK);

        let image = renderer.render_scene_to_image(&Scene::default(), device_size(13, 7))?;
        assert_eq!(image.dimensions(), (13, 7));
        assert!(image.pixels().all(|pixel| pixel.0 == BLACK));
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn headless_renderer_reuses_target_for_same_size() -> anyhow::Result<()> {
        let mut renderer = WgpuHeadlessRenderer::new()?;
        let target_texture = |renderer: &WgpuHeadlessRenderer| {
            renderer
                .render_target
                .as_ref()
                .map(|target| target.texture.clone())
        };

        renderer.render_scene(&Scene::default(), device_size(16, 16))?;
        let first = target_texture(&renderer);
        assert!(first.is_some());

        renderer.render_scene(&Scene::default(), device_size(16, 16))?;
        assert_eq!(target_texture(&renderer), first);

        renderer.render_scene(&Scene::default(), device_size(16, 17))?;
        assert_ne!(target_texture(&renderer), first);
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn headless_renderer_rejects_invalid_sizes() -> anyhow::Result<()> {
        let mut renderer = WgpuHeadlessRenderer::new()?;
        let too_large = renderer.core.max_texture_size as i32 + 1;

        for size in [
            device_size(0, 8),
            device_size(8, 0),
            device_size(-1, 8),
            device_size(too_large, 8),
        ] {
            assert!(
                renderer.render_scene(&Scene::default(), size).is_err(),
                "{size:?} should be rejected"
            );
            assert!(
                renderer
                    .render_scene_to_image(&Scene::default(), size)
                    .is_err(),
                "{size:?} should be rejected"
            );
        }

        // Rejection must leave the renderer usable.
        let image = renderer.render_scene_to_image(&Scene::default(), device_size(4, 4))?;
        assert_eq!(image.dimensions(), (4, 4));
        Ok(())
    }

    #[test]
    fn webgl_shader_is_valid_wgsl_without_storage_buffers() {
        assert!(!WEBGL_SHADERS.contains("var<storage"));
        validate_wgsl(WEBGL_SHADERS, naga::valid::Capabilities::empty());
    }

    #[test]
    fn storage_buffer_shader_is_valid_wgsl() {
        validate_wgsl(STORAGE_BUFFER_SHADERS, naga::valid::Capabilities::empty());
        validate_wgsl(PLAIN_SHADERS, naga::valid::Capabilities::empty());
    }

    #[test]
    fn quad_lean_shader_is_valid_wgsl() {
        validate_wgsl(crate::gl_quads::LEAN_SHADERS, naga::valid::Capabilities::empty());
    }

    #[test]
    fn subpixel_shader_is_valid_wgsl() {
        validate_wgsl(
            SUBPIXEL_SHADERS,
            naga::valid::Capabilities::DUAL_SOURCE_BLENDING,
        );
    }

    fn validate_wgsl(source: &str, capabilities: naga::valid::Capabilities) {
        let module = naga::front::wgsl::parse_str(source).expect("shader should parse");
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), capabilities)
            .validate(&module)
            .expect("shader should validate");
    }

    #[test]
    fn webgl_record_sizes_match_shader_word_strides() {
        assert_eq!(std::mem::size_of::<Quad>(), 52 * 4);
        assert_eq!(std::mem::size_of::<Shadow>(), 40 * 4);
        assert_eq!(std::mem::size_of::<PathRasterizationVertex>(), 28 * 4);
        assert_eq!(std::mem::size_of::<PathSprite>(), 4 * 4);
        assert_eq!(std::mem::size_of::<Underline>(), 28 * 4);
        assert_eq!(std::mem::size_of::<MonochromeSprite>(), 40 * 4);
        assert_eq!(std::mem::size_of::<SubpixelSprite>(), 40 * 4);
        assert_eq!(std::mem::size_of::<PolychromeSprite>(), 36 * 4);
    }

    #[test]
    fn webgl_quad_layout_matches_fixed_decoder() {
        let quad = Quad {
            order: 41,
            border_style: BorderStyle::Dashed,
            bounds: Bounds {
                origin: Point {
                    x: 1.0.into(),
                    y: 2.0.into(),
                },
                size: Size {
                    width: 3.0.into(),
                    height: 4.0.into(),
                },
            },
            content_mask: ContentMask {
                bounds: Bounds {
                    origin: Point {
                        x: 5.0.into(),
                        y: 6.0.into(),
                    },
                    size: Size {
                        width: 7.0.into(),
                        height: 8.0.into(),
                    },
                },
                corner_radii: Corners::default(),
                fade: Default::default(),
            },
            background: linear_gradient(
                11.0,
                linear_color_stop(
                    Hsla {
                        h: 12.0,
                        s: 13.0,
                        l: 14.0,
                        a: 15.0,
                    },
                    16.0,
                ),
                linear_color_stop(
                    Hsla {
                        h: 17.0,
                        s: 18.0,
                        l: 19.0,
                        a: 20.0,
                    },
                    21.0,
                ),
            )
            .color_space(ColorSpace::Oklab),
            border_color: Hsla {
                h: 22.0,
                s: 23.0,
                l: 24.0,
                a: 25.0,
            },
            corner_radii: Corners {
                top_left: 26.0.into(),
                top_right: 27.0.into(),
                bottom_right: 28.0.into(),
                bottom_left: 29.0.into(),
            },
            border_widths: Edges {
                top: 30.0.into(),
                right: 31.0.into(),
                bottom: 32.0.into(),
                left: 33.0.into(),
            },
        };

        let bytes = unsafe { WgpuRendererCore::instance_bytes(std::slice::from_ref(&quad)) };
        let words: &[u32] = bytemuck::cast_slice(bytes);
        assert_eq!(
            words,
            &[
                41,
                1,
                1.0_f32.to_bits(),
                2.0_f32.to_bits(),
                3.0_f32.to_bits(),
                4.0_f32.to_bits(),
                5.0_f32.to_bits(),
                6.0_f32.to_bits(),
                7.0_f32.to_bits(),
                8.0_f32.to_bits(),
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                1,
                1,
                0,
                0,
                0,
                0,
                11.0_f32.to_bits(),
                12.0_f32.to_bits(),
                13.0_f32.to_bits(),
                14.0_f32.to_bits(),
                15.0_f32.to_bits(),
                16.0_f32.to_bits(),
                17.0_f32.to_bits(),
                18.0_f32.to_bits(),
                19.0_f32.to_bits(),
                20.0_f32.to_bits(),
                21.0_f32.to_bits(),
                0,
                22.0_f32.to_bits(),
                23.0_f32.to_bits(),
                24.0_f32.to_bits(),
                25.0_f32.to_bits(),
                26.0_f32.to_bits(),
                27.0_f32.to_bits(),
                28.0_f32.to_bits(),
                29.0_f32.to_bits(),
                30.0_f32.to_bits(),
                31.0_f32.to_bits(),
                32.0_f32.to_bits(),
                33.0_f32.to_bits(),
            ]
        );
    }
}

/// Renders a window's scenes into memory on the device its process already uses, for a window
/// another process composites (an overlay drawn over a game). Each frame is read back as
/// premultiplied BGRA with the rectangle that changed since the last.
#[cfg(not(target_family = "wasm"))]
pub struct WgpuOffscreenRenderer {
    core: WgpuRendererCore,
    target: Option<(wgpu::Texture, wgpu::TextureView)>,
    readback: Option<(wgpu::Buffer, u64)>,
    pixels: Vec<u8>,
    last: Vec<u8>,
    /// The last frame handed over drew nothing: another empty one costs no GPU work at all.
    blank: bool,
    /// Drawn, and on its way back from the GPU.
    flight: Option<Flight>,
}

#[cfg(not(target_family = "wasm"))]
struct Flight {
    size: (u32, u32),
    /// What was copied, `None` for the whole frame.
    parts: Option<Vec<crate::damage::Rect>>,
    buffer: wgpu::Buffer,
    submission: wgpu::SubmissionIndex,
    mapped: std::sync::mpsc::Receiver<Result<(), wgpu::BufferAsyncError>>,
    sent: std::time::Instant,
}

#[cfg(not(target_family = "wasm"))]
impl WgpuOffscreenRenderer {
    /// On `gpu_context`'s device; a headless one when no window has made one yet.
    pub fn new(gpu_context: &GpuContext) -> anyhow::Result<Self> {
        let context = match gpu_context.borrow().as_ref() {
            Some(c) => c.clone(),
            None => anyhow::bail!("no GPU device yet: open a window first"),
        };
        let atlas = Arc::new(WgpuAtlas::from_context(&context));
        let core = WgpuRendererCore::new(&context, atlas, wgpu::TextureFormat::Bgra8Unorm, wgpu::CompositeAlphaMode::PreMultiplied, None);
        Ok(Self { core, target: None, readback: None, pixels: Vec::new(), last: Vec::new(), blank: false, flight: None })
    }

    pub fn sprite_atlas(&self) -> Arc<WgpuAtlas> {
        self.core.atlas.clone()
    }

    /// Draws `scene` at `size` and starts its pixels back from the GPU: [`Self::collect`] hands
    /// them over. A frame still on its way is waited for and handed to `out` first.
    pub fn render(&mut self, scene: &Scene, size: Size<DevicePixels>, out: &mut dyn FnMut(&[u8], u32, u32, [u32; 4])) -> anyhow::Result<()> {
        let (w, h) = (size.width.0.max(1) as u32, size.height.0.max(1) as u32);
        let sized = self.target.as_ref().is_some_and(|(t, _)| t.width() == w && t.height() == h);
        if sized && self.blank && scene.len() == 0 {
            return Ok(());
        }
        self.blank = scene.len() == 0;
        // Its pixels are what this frame's damage is patched onto.
        if let Err(e) = self.collect(true, out) {
            log::warn!("offscreen frame lost: {e:#}");
        }
        if !sized {
            let texture = self.core.resources.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("offscreen_target"),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Bgra8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            self.target = Some((texture, view));
            self.last.clear();
        }
        let (texture, view) = self.target.as_ref().expect("made above");
        let (texture, view) = (texture.clone(), view.clone());
        let row = w * 4;
        let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let bytes = u64::from(padded) * u64::from(h);
        // What differs from the frame before: only that is drawn and read back.
        let mut region = crate::damage::Region::All;
        if !crate::damage::refused() {
            let key = crate::damage::key(texture.format(), true, cleared_to(scene, wgpu::Color::TRANSPARENT));
            self.core.damage.frame(scene, (w, h), key, &*self.core.atlas);
            region = self.core.damage.latest();
        }
        // Without the frame before in memory there is nothing to patch.
        let held = self.last.len() == (row * h) as usize;
        let parts = match region {
            crate::damage::Region::Nothing if held => return Ok(()),
            // Rows padded for the copy can outgrow the buffer a whole frame needs.
            crate::damage::Region::Rects(r) if held && r.iter().map(|r| readback_bytes(r)).sum::<u64>() <= bytes => Some(r),
            _ => None,
        };
        if let Some(parts) = &parts {
            self.core.set_scissor(parts.clone());
        }
        let drawn = self.core.render_frame(scene, &view, None, size, true, wgpu::Color::TRANSPARENT);
        self.core.scissor.clear();
        if let Err(e) = drawn {
            self.forget();
            return Err(e);
        }
        self.read_back(&texture, (w, h), parts, bytes);
        Ok(())
    }

    /// Hands `out` the frame on its way, if it has arrived or `wait` is set. `Ok(true)` while it
    /// is still coming.
    pub fn collect(&mut self, wait: bool, out: &mut dyn FnMut(&[u8], u32, u32, [u32; 4])) -> anyhow::Result<bool> {
        const LIMIT: std::time::Duration = std::time::Duration::from_secs(5);
        let Some(flight) = self.flight.take() else { return Ok(false) };
        let poll = if wait { wgpu::PollType::Wait { submission_index: Some(flight.submission.clone()), timeout: Some(LIMIT) } } else { wgpu::PollType::Poll };
        if let Err(e) = self.core.resources.device.poll(poll) {
            self.forget();
            anyhow::bail!("offscreen frame wait failed: {e}");
        }
        let arrived = if wait { flight.mapped.recv_timeout(LIMIT).ok() } else { flight.mapped.try_recv().ok() };
        match arrived {
            Some(Ok(())) => {}
            None if !wait && flight.sent.elapsed() < LIMIT => {
                self.flight = Some(flight);
                return Ok(true);
            }
            other => {
                self.forget();
                anyhow::bail!("offscreen frame map failed: {other:?}");
            }
        }
        let Flight { size: (w, h), parts, buffer, .. } = flight;
        let row = w * 4;
        let damage = {
            let mapped = buffer.slice(..).get_mapped_range()?;
            match &parts {
                Some(parts) => {
                    let mut at = 0;
                    for &[x, y, rw, rh] in parts {
                        let from = (rw * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) as usize;
                        for (line, src) in mapped[at..at + from * rh as usize].chunks_exact(from).enumerate() {
                            let to = (y as usize + line) * row as usize + x as usize * 4;
                            self.last[to..to + rw as usize * 4].copy_from_slice(&src[..rw as usize * 4]);
                        }
                        at += from * rh as usize;
                    }
                    around(parts)
                }
                None => {
                    let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) as usize;
                    self.pixels.clear();
                    self.pixels.reserve((row * h) as usize);
                    for r in mapped.chunks_exact(padded).take(h as usize) {
                        self.pixels.extend_from_slice(&r[..row as usize]);
                    }
                    let damage = changed(&self.last, &self.pixels, w, h);
                    std::mem::swap(&mut self.last, &mut self.pixels);
                    damage
                }
            }
        };
        buffer.unmap();
        if damage[2] > 0 && damage[3] > 0 {
            out(&self.last, w, h, damage);
        }
        Ok(false)
    }

    /// What was drawn or read is unknown: the next frame is drawn and handed over whole.
    fn forget(&mut self) {
        self.core.damage.reset();
        self.last.clear();
    }

    /// Starts `parts` of `texture` back, one after another, in a buffer of at most `bytes`.
    fn read_back(&mut self, texture: &wgpu::Texture, size: (u32, u32), parts: Option<Vec<crate::damage::Rect>>, bytes: u64) {
        if self.readback.as_ref().is_none_or(|(_, n)| *n != bytes) {
            let buffer = self.core.resources.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("offscreen_readback"),
                size: bytes,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            self.readback = Some((buffer, bytes));
        }
        let buffer = self.readback.as_ref().expect("made above").0.clone();
        let mut encoder = self.core.resources.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("offscreen_copy") });
        let mut offset = 0;
        for &[x, y, width, height] in parts.as_deref().unwrap_or(&[[0, 0, size.0, size.1]]) {
            let padded = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
                wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset, bytes_per_row: Some(padded), rows_per_image: Some(height) } },
                wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            );
            offset += u64::from(padded) * u64::from(height);
        }
        let submission = self.core.resources.queue.submit(std::iter::once(encoder.finish()));
        let (tx, rx) = std::sync::mpsc::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.flight = Some(Flight { size, parts, buffer, submission, mapped: rx, sent: std::time::Instant::now() });
    }
}

#[cfg(not(target_family = "wasm"))]
fn readback_bytes([_, _, width, height]: &crate::damage::Rect) -> u64 {
    u64::from((width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)) * u64::from(*height)
}

/// The box round `rects`, as `[x, y, w, h]`.
#[cfg(not(target_family = "wasm"))]
fn around(rects: &[crate::damage::Rect]) -> [u32; 4] {
    let [x0, y0, x1, y1] = rects.iter().fold([u32::MAX, u32::MAX, 0, 0], |b, r| [b[0].min(r[0]), b[1].min(r[1]), b[2].max(r[0] + r[2]), b[3].max(r[1] + r[3])]);
    [x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0)]
}

/// The box round the rows and columns in which `new` differs from `old`.
#[cfg(not(target_family = "wasm"))]
fn changed(old: &[u8], new: &[u8], w: u32, h: u32) -> [u32; 4] {
    if old.len() != new.len() {
        return [0, 0, w, h];
    }
    let row = w as usize * 4;
    let (mut top, mut bottom, mut left, mut right) = (u32::MAX, 0u32, u32::MAX, 0u32);
    for (y, (a, b)) in new.chunks_exact(row).zip(old.chunks_exact(row)).enumerate() {
        if a == b {
            continue;
        }
        let first = a.chunks_exact(4).zip(b.chunks_exact(4)).position(|(p, q)| p != q).unwrap_or(0) as u32;
        let last = (w as usize - a.chunks_exact(4).rev().zip(b.chunks_exact(4).rev()).position(|(p, q)| p != q).unwrap_or(0)) as u32;
        top = top.min(y as u32);
        bottom = y as u32 + 1;
        left = left.min(first);
        right = right.max(last);
    }
    if top == u32::MAX { [0, 0, 0, 0] } else { [left, top, right - left, bottom - top] }
}

//! Android hardware buffers as wgpu render targets, for a window that hands its frames to
//! SurfaceFlinger itself (`ASurfaceTransaction`) rather than through a swap chain: Vulkan on
//! API 29+, unless `debug.vector.ahb` is 0, and GL where `debug.vector.ahb` is 1.

use std::ffi::CStr;
use std::os::fd::{FromRawFd, OwnedFd};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use ash::vk;
use wgpu::hal::api::Vulkan;

pub use crate::wgpu_context::android_property;

static ENABLED: AtomicBool = AtomicBool::new(false);

/// Whether the device was opened able to import hardware buffers and export fences.
pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// API 29+ (`ASurfaceTransaction`), unless `debug.vector.ahb` is 0.
pub fn wanted() -> bool {
    static WANTED: OnceLock<bool> = OnceLock::new();
    *WANTED.get_or_init(|| {
        android_property(c"debug.vector.ahb") != "0" && android_property(c"ro.build.version.sdk").parse::<u32>().is_ok_and(|v| v >= 29)
    })
}

const NEEDED: [&CStr; 3] = [
    ash::android::external_memory_android_hardware_buffer::NAME,
    ash::ext::queue_family_foreign::NAME,
    ash::khr::external_semaphore_fd::NAME,
];

/// The device opened with the extensions hardware buffers need, when asked for and available.
pub(crate) fn open_device(adapter: &wgpu::Adapter, desc: &wgpu::DeviceDescriptor<'_>) -> Option<(wgpu::Device, wgpu::Queue)> {
    if !wanted() {
        return None;
    }
    // SAFETY: the hal adapter is only read here, and opened with wgpu's own extensions plus
    // ones it supports.
    unsafe {
        let hal = adapter.as_hal::<Vulkan>()?;
        let instance = hal.shared_instance().raw_instance();
        let available = instance.enumerate_device_extension_properties(hal.raw_physical_device()).ok()?;
        let has = |name: &CStr| available.iter().any(|e| e.extension_name_as_c_str() == Ok(name));
        let missing: Vec<_> = NEEDED.iter().filter(|n| !has(n)).collect();
        if !missing.is_empty() {
            log::warn!("hardware buffers: the device lacks {missing:?}");
            return None;
        }
        // Their dependencies, where the device still lists them as extensions (core in 1.1).
        let extra: Vec<&'static CStr> = [
            ash::khr::external_memory::NAME,
            ash::khr::external_semaphore::NAME,
            ash::khr::sampler_ycbcr_conversion::NAME,
            ash::khr::dedicated_allocation::NAME,
            ash::khr::get_memory_requirements2::NAME,
            ash::khr::bind_memory2::NAME,
            ash::khr::maintenance1::NAME,
        ]
        .into_iter()
        .filter(|n| has(n))
        .chain(NEEDED)
        .collect();
        let callback = Box::new(move |args: wgpu::hal::vulkan::CreateDeviceCallbackArgs<'_, '_, '_>| {
            for name in &extra {
                if !args.extensions.contains(name) {
                    args.extensions.push(name);
                }
            }
        });
        let opened = hal
            .open_with_callback(desc.required_features, &desc.required_limits, &desc.memory_hints, Some(callback))
            .map_err(|e| log::warn!("hardware buffers: opening the device failed: {e}"))
            .ok()?;
        drop(hal);
        let (device, queue) = adapter
            .create_device_from_hal(opened, desc)
            .map_err(|e| log::warn!("hardware buffers: wrapping the device failed: {e}"))
            .ok()?;
        ENABLED.store(true, Ordering::Relaxed);
        log::info!("hardware buffers: device opened with {NEEDED:?}");
        Some((device, queue))
    }
}

/// `buffer` (an `AHardwareBuffer`, `width` by `height`, 8-bit RGBA) as a texture wgpu can draw
/// into: through Vulkan's import, or an EGLImage on GL.
///
/// # Safety
/// `buffer` must be a live `AHardwareBuffer` of that size and format, allocated for GPU color
/// output and sampling.
pub unsafe fn import(device: &wgpu::Device, buffer: *mut std::ffi::c_void, width: u32, height: u32, format: wgpu::TextureFormat) -> anyhow::Result<wgpu::Texture> {
    // SAFETY: as the caller promises.
    unsafe {
        if device.as_hal::<Vulkan>().is_some() {
            import_vulkan(device, buffer, width, height, format)
        } else {
            gl::import(device, buffer, width, height, format)
        }
    }
}

unsafe fn import_vulkan(device: &wgpu::Device, buffer: *mut std::ffi::c_void, width: u32, height: u32, format: wgpu::TextureFormat) -> anyhow::Result<wgpu::Texture> {
    let vk_format = match format {
        wgpu::TextureFormat::Rgba8Unorm => vk::Format::R8G8B8A8_UNORM,
        wgpu::TextureFormat::Rgba8UnormSrgb => vk::Format::R8G8B8A8_SRGB,
        other => anyhow::bail!("hardware buffers: no import for {other:?}"),
    };
    let desc = wgpu::TextureDescriptor {
        label: Some("hardware_buffer"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    };
    // SAFETY: Vulkan calls on wgpu's device, creating an image bound to the buffer's memory,
    // which the hal texture then owns.
    unsafe {
        let hal_device = device.as_hal::<Vulkan>().ok_or_else(|| anyhow::anyhow!("not Vulkan"))?;
        let raw = hal_device.raw_device();
        let instance = hal_device.shared_instance().raw_instance();
        let ahb = ash::android::external_memory_android_hardware_buffer::Device::new(instance, raw);
        let mut format_props = vk::AndroidHardwareBufferFormatPropertiesANDROID::default();
        let mut props = vk::AndroidHardwareBufferPropertiesANDROID::default().push_next(&mut format_props);
        ahb.get_android_hardware_buffer_properties(buffer.cast(), &mut props)?;
        let (type_bits, allocation_size) = (props.memory_type_bits, props.allocation_size);
        let mut external = vk::ExternalMemoryImageCreateInfo::default()
            .handle_types(vk::ExternalMemoryHandleTypeFlags::ANDROID_HARDWARE_BUFFER_ANDROID);
        let image = raw.create_image(
            &vk::ImageCreateInfo::default()
                .image_type(vk::ImageType::TYPE_2D)
                .format(vk_format)
                .extent(vk::Extent3D { width, height, depth: 1 })
                .mip_levels(1)
                .array_layers(1)
                .samples(vk::SampleCountFlags::TYPE_1)
                .tiling(vk::ImageTiling::OPTIMAL)
                .usage(vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::TRANSFER_SRC)
                .sharing_mode(vk::SharingMode::EXCLUSIVE)
                .initial_layout(vk::ImageLayout::UNDEFINED)
                .push_next(&mut external),
            None,
        )?;
        let mut import = vk::ImportAndroidHardwareBufferInfoANDROID::default().buffer(buffer.cast());
        let mut dedicated = vk::MemoryDedicatedAllocateInfo::default().image(image);
        let memory = match raw.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(allocation_size)
                .memory_type_index(type_bits.trailing_zeros())
                .push_next(&mut import)
                .push_next(&mut dedicated),
            None,
        ) {
            Ok(m) => m,
            Err(e) => {
                raw.destroy_image(image, None);
                return Err(e.into());
            }
        };
        if let Err(e) = raw.bind_image_memory(image, memory, 0) {
            raw.free_memory(memory, None);
            raw.destroy_image(image, None);
            return Err(e.into());
        }
        let hal_desc = wgpu::hal::TextureDescriptor {
            label: desc.label,
            size: desc.size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: desc.dimension,
            format,
            usage: wgpu::TextureUses::COLOR_TARGET | wgpu::TextureUses::COPY_SRC,
            memory_flags: wgpu::hal::MemoryFlags::empty(),
            view_formats: Vec::new(),
        };
        let texture = hal_device.texture_from_raw(image, &hal_desc, None, wgpu::hal::vulkan::TextureMemory::Dedicated(memory));
        drop(hal_device);
        Ok(device.create_texture_from_hal::<Vulkan>(texture, &desc, wgpu::TextureUses::UNINITIALIZED, false))
    }
}

/// One imported buffer's hand-offs between wgpu's queue and SurfaceFlinger: ownership moves
/// to the foreign queue family after each frame drawn into it and back before the next.
struct VkTarget {
    acquire: vk::CommandBuffer,
    release: vk::CommandBuffer,
    /// Released to SurfaceFlinger at least once, so the next draw acquires it first.
    shared: bool,
}

/// Command buffers for the hand-offs and the semaphore whose sync file SurfaceFlinger waits on.
/// Its calls go on the thread that submits wgpu's work.
struct VkHandoff {
    pool: vk::CommandPool,
    semaphore: vk::Semaphore,
    family: u32,
}

const COLOR: vk::ImageSubresourceRange = vk::ImageSubresourceRange {
    aspect_mask: vk::ImageAspectFlags::COLOR,
    base_mip_level: 0,
    level_count: 1,
    base_array_layer: 0,
    layer_count: 1,
};

impl VkHandoff {
    fn new(device: &wgpu::Device) -> Option<Self> {
        // SAFETY: a command pool and an exportable semaphore on wgpu's device, destroyed in
        // `destroy`.
        unsafe {
            let hal = device.as_hal::<Vulkan>()?;
            let raw = hal.raw_device();
            let family = hal.queue_family_index();
            let pool = raw
                .create_command_pool(&vk::CommandPoolCreateInfo::default().queue_family_index(family), None)
                .ok()?;
            let mut export = vk::ExportSemaphoreCreateInfo::default().handle_types(vk::ExternalSemaphoreHandleTypeFlags::SYNC_FD);
            let Ok(semaphore) = raw.create_semaphore(&vk::SemaphoreCreateInfo::default().push_next(&mut export), None) else {
                raw.destroy_command_pool(pool, None);
                return None;
            };
            Some(Self { pool, semaphore, family })
        }
    }

    /// The hand-offs of `texture`, an imported buffer drawn into as a color target.
    fn target(&self, device: &wgpu::Device, texture: &wgpu::Texture) -> Option<VkTarget> {
        // SAFETY: two command buffers from our pool, recorded once with barriers on the
        // texture's image, which outlives them.
        unsafe {
            let image = texture.as_hal::<Vulkan>()?.raw_handle();
            let hal = device.as_hal::<Vulkan>()?;
            let raw = hal.raw_device();
            let buffers = raw
                .allocate_command_buffers(
                    &vk::CommandBufferAllocateInfo::default()
                        .command_pool(self.pool)
                        .level(vk::CommandBufferLevel::PRIMARY)
                        .command_buffer_count(2),
                )
                .ok()?;
            let barrier = |cb: vk::CommandBuffer, b: vk::ImageMemoryBarrier<'_>, from: vk::PipelineStageFlags, to: vk::PipelineStageFlags| {
                raw.begin_command_buffer(cb, &vk::CommandBufferBeginInfo::default())?;
                raw.cmd_pipeline_barrier(cb, from, to, vk::DependencyFlags::empty(), &[], &[], &[b]);
                raw.end_command_buffer(cb)
            };
            // wgpu keeps the image as a color target between frames; SurfaceFlinger reads it in
            // the general layout.
            let acquire = vk::ImageMemoryBarrier::default()
                .src_queue_family_index(vk::QUEUE_FAMILY_FOREIGN_EXT)
                .dst_queue_family_index(self.family)
                .old_layout(vk::ImageLayout::GENERAL)
                .new_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .dst_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
                .image(image)
                .subresource_range(COLOR);
            let release = vk::ImageMemoryBarrier::default()
                .src_queue_family_index(self.family)
                .dst_queue_family_index(vk::QUEUE_FAMILY_FOREIGN_EXT)
                .old_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                .new_layout(vk::ImageLayout::GENERAL)
                .src_access_mask(vk::AccessFlags::COLOR_ATTACHMENT_WRITE)
                .image(image)
                .subresource_range(COLOR);
            let recorded = barrier(buffers[0], acquire, vk::PipelineStageFlags::TOP_OF_PIPE, vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT)
                .and_then(|()| barrier(buffers[1], release, vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT, vk::PipelineStageFlags::BOTTOM_OF_PIPE));
            if recorded.is_err() {
                raw.free_command_buffers(self.pool, &buffers);
                return None;
            }
            Some(VkTarget { acquire: buffers[0], release: buffers[1], shared: false })
        }
    }

    /// Before drawing into `target`: takes it back from SurfaceFlinger, whose release fence
    /// has signalled.
    fn acquire(&self, device: &wgpu::Device, target: &VkTarget) -> bool {
        if !target.shared {
            return true;
        }
        // SAFETY: a recorded command buffer submitted on wgpu's queue from its submitting thread.
        unsafe {
            let Some(hal) = device.as_hal::<Vulkan>() else { return false };
            let cbs = [target.acquire];
            hal.raw_device()
                .queue_submit(hal.raw_queue(), &[vk::SubmitInfo::default().command_buffers(&cbs)], vk::Fence::null())
                .is_ok()
        }
    }

    /// Right after wgpu's submit of a frame drawn into `target`: hands it to SurfaceFlinger,
    /// with a sync file that signals once the frame is done.
    fn release(&self, device: &wgpu::Device, target: &mut VkTarget) -> Option<OwnedFd> {
        // SAFETY: as for `acquire`; the semaphore's payload then moves into a sync file.
        unsafe {
            let hal = device.as_hal::<Vulkan>()?;
            let raw = hal.raw_device();
            let (cbs, semaphores) = ([target.release], [self.semaphore]);
            raw.queue_submit(
                hal.raw_queue(),
                &[vk::SubmitInfo::default().command_buffers(&cbs).signal_semaphores(&semaphores)],
                vk::Fence::null(),
            )
            .ok()?;
            target.shared = true;
            let fd_api = ash::khr::external_semaphore_fd::Device::new(hal.shared_instance().raw_instance(), raw);
            let fd = fd_api
                .get_semaphore_fd(
                    &vk::SemaphoreGetFdInfoKHR::default()
                        .semaphore(self.semaphore)
                        .handle_type(vk::ExternalSemaphoreHandleTypeFlags::SYNC_FD),
                )
                .ok()?;
            (fd >= 0).then(|| OwnedFd::from_raw_fd(fd))
        }
    }

    /// Once nothing of ours is in flight on the device.
    fn destroy(self, device: &wgpu::Device, targets: impl IntoIterator<Item = VkTarget>) {
        // SAFETY: the device is idle, so no submit uses the command buffers or the semaphore.
        unsafe {
            let Some(hal) = device.as_hal::<Vulkan>() else { return };
            let raw = hal.raw_device();
            raw.device_wait_idle().ok();
            for t in targets {
                raw.free_command_buffers(self.pool, &[t.acquire, t.release]);
            }
            raw.destroy_command_pool(self.pool, None);
            raw.destroy_semaphore(self.semaphore, None);
        }
    }
}

/// When a drawn frame may be shown.
pub enum Done {
    /// SurfaceFlinger waits for this sync file itself.
    Fence(OwnedFd),
    /// It already may.
    Ready,
    /// The caller waits, then hands the buffer over.
    Later(gl::GpuWait),
}

/// A buffer's hand-offs to SurfaceFlinger: what wgpu's backend needs around each frame.
pub enum Target {
    Vulkan(VkTarget),
    Gl,
}

/// The hand-offs for the device's backend. Its calls go on the thread that submits wgpu's work.
pub enum Handoff {
    Vulkan(VkHandoff),
    Gl(gl::Fences),
}

impl Handoff {
    pub fn new(device: &wgpu::Device) -> Option<Self> {
        // SAFETY: only asks which backend the device is.
        if unsafe { device.as_hal::<Vulkan>() }.is_some() {
            VkHandoff::new(device).map(Self::Vulkan)
        } else {
            gl::Fences::new().map(Self::Gl)
        }
    }

    /// The hand-offs of `texture`, an imported buffer drawn into as a color target.
    pub fn target(&self, device: &wgpu::Device, texture: &wgpu::Texture) -> Option<Target> {
        match self {
            Self::Vulkan(h) => h.target(device, texture).map(Target::Vulkan),
            Self::Gl(_) => Some(Target::Gl),
        }
    }

    /// Before drawing into `target`, whose release fence has signalled.
    pub fn acquire(&self, device: &wgpu::Device, target: &Target) -> bool {
        match (self, target) {
            (Self::Vulkan(h), Target::Vulkan(t)) => h.acquire(device, t),
            _ => true,
        }
    }

    /// Right after wgpu's submit of a frame drawn into `target`: how to tell when the frame is
    /// done. None when it couldn't.
    pub fn release(&self, device: &wgpu::Device, target: &mut Target) -> Option<Done> {
        match (self, target) {
            (Self::Vulkan(h), Target::Vulkan(t)) => h.release(device, t).map(Done::Fence),
            (Self::Gl(f), _) => f.signal(device),
            _ => None,
        }
    }

    pub fn destroy(self, device: &wgpu::Device, targets: impl IntoIterator<Item = Target>) {
        match self {
            Self::Vulkan(h) => h.destroy(
                device,
                targets.into_iter().filter_map(|t| match t {
                    Target::Vulkan(t) => Some(t),
                    Target::Gl => None,
                }),
            ),
            Self::Gl(_) => {}
        }
    }
}

/// Whether a GL device can draw into hardware buffers: the EGL and GL extensions for an
/// EGLImage of one, checked with its context current. Opt-in, except on PowerVR drivers without
/// native fences: measured on a GE8300 (Android 11), where this draws far more frames than the
/// swap chain. `debug.vector.ahb` 0 or 1 overrides either.
pub(crate) fn check_gl(device: &wgpu::Device, renderer: &str) {
    if !wanted() {
        return;
    }
    let by_default = match android_property(c"debug.vector.ahb").as_str() {
        "1" => false,
        "" if renderer.contains("PowerVR") && gl::lacks_native_fences(device) => true,
        _ => return,
    };
    if gl::supported(device) {
        if by_default {
            // Read when the renderer is made, after this.
            crate::set_android_property_default("debug.vector.damage", "1");
        }
        ENABLED.store(true, Ordering::Relaxed);
        log::info!("hardware buffers: GL can draw into them");
    }
}

pub mod gl {
    //! EGLImages of hardware buffers as GL textures wgpu draws into, and native fences. A
    //! driver without native fences (PowerVR GE8300) has each frame waited for off the drawing
    //! thread instead, with `EGL_KHR_fence_sync`.
    use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
    use std::os::fd::{FromRawFd, OwnedFd};
    use std::sync::OnceLock;

    use super::Done;

    use wgpu::hal::api::Gles;

    const EGL_NATIVE_BUFFER_ANDROID: c_uint = 0x3140;
    const EGL_IMAGE_PRESERVED_KHR: c_int = 0x30D2;
    const EGL_NONE: c_int = 0x3038;
    const EGL_TRUE: c_int = 1;
    const EGL_EXTENSIONS: c_int = 0x3055;
    const EGL_SYNC_NATIVE_FENCE_ANDROID: c_uint = 0x3144;
    const EGL_SYNC_FENCE: c_uint = 0x30F9;
    const EGL_NO_NATIVE_FENCE_FD_ANDROID: c_int = -1;
    const GL_TEXTURE_2D: c_uint = 0x0DE1;
    const GL_TEXTURE_BINDING_2D: c_uint = 0x8069;
    const GL_EXTENSIONS: c_uint = 0x1F03;

    struct Fns {
        get_current_display: unsafe extern "C" fn() -> *mut c_void,
        query_string: unsafe extern "C" fn(*mut c_void, c_int) -> *const c_char,
        client_buffer: unsafe extern "C" fn(*const c_void) -> *mut c_void,
        create_image: unsafe extern "C" fn(*mut c_void, *mut c_void, c_uint, *mut c_void, *const c_int) -> *mut c_void,
        destroy_image: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_uint,
        create_sync: unsafe extern "C" fn(*mut c_void, c_uint, *const c_int) -> *mut c_void,
        destroy_sync: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_uint,
        dup_fence: unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int,
        finish: unsafe extern "C" fn(),
        client_wait: unsafe extern "C" fn(*mut c_void, *mut c_void, c_int, u64) -> c_int,
        image_target: unsafe extern "C" fn(c_uint, *mut c_void),
        gen_textures: unsafe extern "C" fn(c_int, *mut c_uint),
        bind_texture: unsafe extern "C" fn(c_uint, c_uint),
        get_integer: unsafe extern "C" fn(c_uint, *mut c_int),
        get_string: unsafe extern "C" fn(c_uint) -> *const u8,
        flush: unsafe extern "C" fn(),
    }

    fn fns() -> Option<&'static Fns> {
        static FNS: OnceLock<Option<Fns>> = OnceLock::new();
        FNS.get_or_init(|| {
            // SAFETY: the system's EGL and GLES libraries, each symbol cast to its signature.
            unsafe {
                let egl = libc::dlopen(c"libEGL.so".as_ptr(), libc::RTLD_NOW);
                let gles = libc::dlopen(c"libGLESv2.so".as_ptr(), libc::RTLD_NOW);
                if egl.is_null() || gles.is_null() {
                    return None;
                }
                let sym = |lib: *mut c_void, name: &CStr| {
                    let p = libc::dlsym(lib, name.as_ptr());
                    (!p.is_null()).then_some(p)
                };
                let get_proc: unsafe extern "C" fn(*const c_char) -> *mut c_void = std::mem::transmute(sym(egl, c"eglGetProcAddress")?);
                let ext = |name: &CStr| {
                    let p = get_proc(name.as_ptr());
                    (!p.is_null()).then_some(p)
                };
                Some(Fns {
                    get_current_display: std::mem::transmute(sym(egl, c"eglGetCurrentDisplay")?),
                    query_string: std::mem::transmute(sym(egl, c"eglQueryString")?),
                    client_buffer: std::mem::transmute(ext(c"eglGetNativeClientBufferANDROID")?),
                    create_image: std::mem::transmute(ext(c"eglCreateImageKHR")?),
                    destroy_image: std::mem::transmute(ext(c"eglDestroyImageKHR")?),
                    create_sync: std::mem::transmute(ext(c"eglCreateSyncKHR")?),
                    destroy_sync: std::mem::transmute(ext(c"eglDestroySyncKHR")?),
                    dup_fence: std::mem::transmute(ext(c"eglDupNativeFenceFDANDROID")?),
                    image_target: std::mem::transmute(ext(c"glEGLImageTargetTexture2DOES")?),
                    gen_textures: std::mem::transmute(sym(gles, c"glGenTextures")?),
                    bind_texture: std::mem::transmute(sym(gles, c"glBindTexture")?),
                    get_integer: std::mem::transmute(sym(gles, c"glGetIntegerv")?),
                    get_string: std::mem::transmute(sym(gles, c"glGetString")?),
                    flush: std::mem::transmute(sym(gles, c"glFlush")?),
                    finish: std::mem::transmute(sym(gles, c"glFinish")?),
                    client_wait: std::mem::transmute(ext(c"eglClientWaitSyncKHR")?),
                })
            }
        })
        .as_ref()
    }

    /// Runs `f` with the device's GL context current and its EGL display.
    fn with_context<R>(device: &wgpu::Device, f: impl FnOnce(&Fns, *mut c_void) -> Option<R>) -> Option<R> {
        let fns = fns()?;
        // SAFETY: the context's lock makes it current on this thread until dropped.
        unsafe {
            let hal = device.as_hal::<Gles>()?;
            let _current = hal.context().lock();
            let display = (fns.get_current_display)();
            if display.is_null() {
                return None;
            }
            f(fns, display)
        }
    }

    /// Whether frames would have to be waited for on the CPU, with fences to do it by.
    pub(super) fn lacks_native_fences(device: &wgpu::Device) -> bool {
        with_context(device, |fns, display| {
            // SAFETY: the extension string of the current display.
            let all = unsafe { (fns.query_string)(display, EGL_EXTENSIONS) };
            if all.is_null() {
                return None;
            }
            // SAFETY: NUL terminated.
            let all = unsafe { CStr::from_ptr(all) }.to_string_lossy();
            let has = |name: &str| all.split(' ').any(|e| e == name);
            (!has("EGL_ANDROID_native_fence_sync") && has("EGL_KHR_fence_sync")).then_some(())
        })
        .is_some()
    }

    pub(super) fn supported(device: &wgpu::Device) -> bool {
        with_context(device, |fns, display| {
            // SAFETY: extension strings of the current display and context.
            unsafe {
                let egl = (fns.query_string)(display, EGL_EXTENSIONS);
                let gl = (fns.get_string)(GL_EXTENSIONS);
                if egl.is_null() || gl.is_null() {
                    return None;
                }
                let egl = CStr::from_ptr(egl).to_string_lossy();
                let gl = CStr::from_ptr(gl.cast()).to_string_lossy();
                let has = |all: &str, name: &str| all.split(' ').any(|e| e == name);
                let missing: Vec<&str> = [
                    ("EGL_ANDROID_image_native_buffer", has(&egl, "EGL_ANDROID_image_native_buffer")),
                    ("GL_OES_EGL_image", has(&gl, "GL_OES_EGL_image")),
                ]
                .into_iter()
                .filter(|(_, ok)| !ok)
                .map(|(n, _)| n)
                .collect();
                if !missing.is_empty() {
                    log::warn!("hardware buffers: GL lacks {missing:?}");
                    return None;
                }
                Some(())
            }
        })
        .is_some()
    }

    /// # Safety
    /// As for [`super::import`].
    pub(super) unsafe fn import(device: &wgpu::Device, buffer: *mut c_void, width: u32, height: u32, format: wgpu::TextureFormat) -> anyhow::Result<wgpu::Texture> {
        let desc = wgpu::TextureDescriptor {
            label: Some("hardware_buffer"),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        };
        let name = with_context(device, |fns, display| {
            // SAFETY: an EGLImage of the buffer bound to a new texture, after which the image
            // can go: the texture keeps the buffer. The binding wgpu had is put back.
            unsafe {
                let client = (fns.client_buffer)(buffer);
                let attrs = [EGL_IMAGE_PRESERVED_KHR, EGL_TRUE, EGL_NONE];
                let image = (fns.create_image)(display, std::ptr::null_mut(), EGL_NATIVE_BUFFER_ANDROID, client, attrs.as_ptr());
                if image.is_null() {
                    return None;
                }
                let mut name = 0;
                (fns.gen_textures)(1, &mut name);
                let mut bound = 0;
                (fns.get_integer)(GL_TEXTURE_BINDING_2D, &mut bound);
                (fns.bind_texture)(GL_TEXTURE_2D, name);
                (fns.image_target)(GL_TEXTURE_2D, image);
                (fns.bind_texture)(GL_TEXTURE_2D, bound as c_uint);
                (fns.destroy_image)(display, image);
                std::num::NonZeroU32::new(name)
            }
        })
        .ok_or_else(|| anyhow::anyhow!("hardware buffers: no EGLImage of the buffer"))?;
        let hal_desc = wgpu::hal::TextureDescriptor {
            label: desc.label,
            size: desc.size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: desc.dimension,
            format,
            usage: wgpu::TextureUses::COLOR_TARGET | wgpu::TextureUses::COPY_SRC,
            memory_flags: wgpu::hal::MemoryFlags::empty(),
            view_formats: Vec::new(),
        };
        // SAFETY: a texture made above as `desc` describes, which wgpu then owns.
        unsafe {
            let hal = device.as_hal::<Gles>().ok_or_else(|| anyhow::anyhow!("not GL"))?;
            let texture = hal.texture_from_raw(name, &hal_desc, None);
            drop(hal);
            Ok(device.create_texture_from_hal::<Gles>(texture, &desc, wgpu::TextureUses::UNINITIALIZED, false))
        }
    }

    /// A frame's commands, to be waited for on any thread.
    pub struct GpuWait {
        display: *mut c_void,
        sync: *mut c_void,
    }

    // SAFETY: EGL displays and sync objects are used from any thread, with no context current.
    unsafe impl Send for GpuWait {}

    impl GpuWait {
        /// Blocks until the GPU is through them, at most a second.
        pub fn wait(self) {
            let Some(fns) = fns() else { return };
            // SAFETY: a live sync of a live display, destroyed once, here.
            unsafe {
                (fns.client_wait)(self.display, self.sync, 0, 1_000_000_000);
                (fns.destroy_sync)(self.display, self.sync);
            }
        }
    }

    #[derive(Clone, Copy)]
    enum How {
        Native,
        Wait,
        Finish,
    }

    /// Fences after wgpu's GL commands: native ones where the driver has them.
    pub struct Fences(OnceLock<How>);

    impl Fences {
        pub(super) fn new() -> Option<Self> {
            fns().map(|_| Self(OnceLock::new()))
        }

        pub(super) fn signal(&self, device: &wgpu::Device) -> Option<Done> {
            with_context(device, |fns, display| {
                let how = *self.0.get_or_init(|| {
                    // SAFETY: the extension string of the current display.
                    let all = unsafe { (fns.query_string)(display, EGL_EXTENSIONS) };
                    if all.is_null() {
                        return How::Finish;
                    }
                    // SAFETY: NUL terminated.
                    let all = unsafe { CStr::from_ptr(all) }.to_string_lossy();
                    let has = |name: &str| all.split(' ').any(|e| e == name);
                    if has("EGL_ANDROID_native_fence_sync") {
                        How::Native
                    } else if has("EGL_KHR_fence_sync") {
                        log::info!("hardware buffers: no native fences, waiting for each frame off the drawing thread");
                        How::Wait
                    } else {
                        log::info!("hardware buffers: no fences, finishing each frame instead");
                        How::Finish
                    }
                });
                // SAFETY: a fence after the commands so far, flushed so it can signal; a native
                // one's descriptor is duplicated out before it goes.
                unsafe {
                    match how {
                        How::Native => {
                            let attrs = [0x3145 /* EGL_SYNC_NATIVE_FENCE_FD_ANDROID */, EGL_NO_NATIVE_FENCE_FD_ANDROID, EGL_NONE];
                            let sync = (fns.create_sync)(display, EGL_SYNC_NATIVE_FENCE_ANDROID, attrs.as_ptr());
                            if sync.is_null() {
                                return None;
                            }
                            (fns.flush)();
                            let fd = (fns.dup_fence)(display, sync);
                            (fns.destroy_sync)(display, sync);
                            (fd >= 0).then(|| Done::Fence(OwnedFd::from_raw_fd(fd)))
                        }
                        How::Wait => {
                            let sync = (fns.create_sync)(display, EGL_SYNC_FENCE, [EGL_NONE].as_ptr());
                            if sync.is_null() {
                                (fns.finish)();
                                return Some(Done::Ready);
                            }
                            (fns.flush)();
                            Some(Done::Later(GpuWait { display, sync }))
                        }
                        How::Finish => {
                            (fns.finish)();
                            Some(Done::Ready)
                        }
                    }
                }
            })
        }
    }
}

//! Android hardware buffers as wgpu render targets, for a window that hands its frames to
//! SurfaceFlinger itself (`ASurfaceTransaction`) rather than through a swap chain: Vulkan on
//! API 29+, unless `debug.vector.ahb` is 0.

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
/// into and sample. The buffer must outlive the texture.
///
/// # Safety
/// `buffer` must be a live `AHardwareBuffer` of that size and format, allocated for GPU color
/// output.
pub unsafe fn import(device: &wgpu::Device, buffer: *mut std::ffi::c_void, width: u32, height: u32, format: wgpu::TextureFormat) -> anyhow::Result<wgpu::Texture> {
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
pub struct Target {
    acquire: vk::CommandBuffer,
    release: vk::CommandBuffer,
    /// Released to SurfaceFlinger at least once, so the next draw acquires it first.
    shared: bool,
}

/// Command buffers for the hand-offs and the semaphore whose sync file SurfaceFlinger waits on.
/// Its calls go on the thread that submits wgpu's work.
pub struct Handoff {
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

impl Handoff {
    pub fn new(device: &wgpu::Device) -> Option<Self> {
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
    pub fn target(&self, device: &wgpu::Device, texture: &wgpu::Texture) -> Option<Target> {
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
            Some(Target { acquire: buffers[0], release: buffers[1], shared: false })
        }
    }

    /// Before drawing into `target`: takes it back from SurfaceFlinger, whose release fence
    /// has signalled.
    pub fn acquire(&self, device: &wgpu::Device, target: &Target) -> bool {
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
    pub fn release(&self, device: &wgpu::Device, target: &mut Target) -> Option<OwnedFd> {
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
    pub fn destroy(self, device: &wgpu::Device, targets: impl IntoIterator<Item = Target>) {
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

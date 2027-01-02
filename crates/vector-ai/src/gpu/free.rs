//! The card's memory as its driver counts it, asked without making a device.

#[cfg(not(target_family = "wasm"))]
use std::sync::OnceLock;

/// A card [`super::Card::request`] would take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Memory {
    /// Bytes of its own this process can still take, and in all.
    pub free: usize,
    pub total: usize,
    /// Whether that memory is the card's rather than the processor's.
    pub discrete: bool,
}

/// `None` where there is no card to use, or none that tells. Loads the driver once.
pub fn memory() -> Option<Memory> {
    #[cfg(target_os = "macos")]
    return metal();
    #[cfg(not(any(target_os = "macos", target_family = "wasm")))]
    return vulkan();
    #[cfg(target_family = "wasm")]
    None
}

#[cfg(target_os = "macos")]
fn metal() -> Option<Memory> {
    use objc2_metal::{MTLCreateSystemDefaultDevice, MTLDevice};
    // The default device is found through it.
    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {}
    static DEVICE: OnceLock<Option<objc2::rc::Retained<objc2::runtime::ProtocolObject<dyn MTLDevice>>>> = OnceLock::new();
    let device = DEVICE.get_or_init(|| MTLCreateSystemDefaultDevice()).as_ref()?;
    let total = usize::try_from(device.recommendedMaxWorkingSetSize()).ok()?;
    let free = total.saturating_sub(device.currentAllocatedSize());
    Some(Memory { free, total, discrete: true })
}

#[cfg(not(any(target_os = "macos", target_family = "wasm")))]
fn vulkan() -> Option<Memory> {
    use ash::vk;
    use wgpu::hal::api::Vulkan;

    static FOUND: OnceLock<Option<(wgpu::Instance, wgpu::Adapter)>> = OnceLock::new();
    let (instance, adapter) = FOUND
        .get_or_init(|| {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
            let options = wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() };
            let adapter = crate::block_on(instance.request_adapter(&options)).ok()?;
            Some((instance, adapter))
        })
        .as_ref()?;
    let info = adapter.get_info();
    if info.backend != wgpu::Backend::Vulkan || info.device_type == wgpu::DeviceType::Cpu {
        return None;
    }
    let mut budget = vk::PhysicalDeviceMemoryBudgetPropertiesEXT::default();
    let mut properties = vk::PhysicalDeviceMemoryProperties2::default();
    // SAFETY: the adapter is this instance's and both live as long as the process; the structs
    // are the query's own. A driver without the budget leaves it zeroed.
    let heaps = unsafe {
        let raw = instance.as_hal::<Vulkan>()?.shared_instance().raw_instance();
        let device = adapter.as_hal::<Vulkan>()?.raw_physical_device();
        let budgeted = raw
            .enumerate_device_extension_properties(device)
            .is_ok_and(|all| all.iter().any(|e| e.extension_name_as_c_str() == Ok(ash::ext::memory_budget::NAME)));
        if budgeted {
            properties = properties.push_next(&mut budget);
        }
        raw.get_physical_device_memory_properties2(device, &mut properties);
        properties.memory_properties
    };
    let (mut free, mut total) = (0u64, 0u64);
    for (at, heap) in heaps.memory_heaps_as_slice().iter().enumerate() {
        if heap.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL) {
            total += heap.size;
            let (room, used) = (budget.heap_budget[at], budget.heap_usage[at]);
            free += if room == 0 { heap.size } else { room.saturating_sub(used) };
        }
    }
    let narrow = |v: u64| usize::try_from(v).unwrap_or(usize::MAX);
    Some(Memory { free: narrow(free), total: narrow(total), discrete: info.device_type == wgpu::DeviceType::DiscreteGpu })
}

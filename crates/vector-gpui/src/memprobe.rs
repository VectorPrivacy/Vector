//! What the process holds, by ledger and by owner: the kernel's footprint buckets, malloc, SQLite
//! and the renderer's GPU bytes. Read by `dev:mem` and logged as `[mem-probe]` after a login.

/// The process's footprint split as the kernel ledgers it, in MB: the same buckets `footprint`
/// prints, without its developer-tools prompt.
#[cfg(target_os = "macos")]
pub fn mem() -> serde_json::Value {
    // osfmk/mach/task_info.h, task_vm_info rev 7.
    #[repr(C)]
    #[derive(Default)]
    struct TaskVmInfo {
        virtual_size: u64,
        region_count: i32,
        page_size: i32,
        resident_size: u64,
        resident_size_peak: u64,
        device: u64,
        device_peak: u64,
        internal: u64,
        internal_peak: u64,
        external: u64,
        external_peak: u64,
        reusable: u64,
        reusable_peak: u64,
        purgeable_volatile_pmap: u64,
        purgeable_volatile_resident: u64,
        purgeable_volatile_virtual: u64,
        compressed: u64,
        compressed_peak: u64,
        compressed_lifetime: u64,
        phys_footprint: u64,
        min_address: u64,
        max_address: u64,
        ledger_phys_footprint_peak: i64,
        ledger_purgeable_nonvolatile: i64,
        ledger_purgeable_novolatile_compressed: i64,
        ledger_purgeable_volatile: i64,
        ledger_purgeable_volatile_compressed: i64,
        ledger_tag_network_nonvolatile: i64,
        ledger_tag_network_nonvolatile_compressed: i64,
        ledger_tag_network_volatile: i64,
        ledger_tag_network_volatile_compressed: i64,
        ledger_tag_media_footprint: i64,
        ledger_tag_media_footprint_compressed: i64,
        ledger_tag_media_nofootprint: i64,
        ledger_tag_media_nofootprint_compressed: i64,
        ledger_tag_graphics_footprint: i64,
        ledger_tag_graphics_footprint_compressed: i64,
        ledger_tag_graphics_nofootprint: i64,
        ledger_tag_graphics_nofootprint_compressed: i64,
        ledger_tag_neural_footprint: i64,
        ledger_tag_neural_footprint_compressed: i64,
        ledger_tag_neural_nofootprint: i64,
        ledger_tag_neural_nofootprint_compressed: i64,
        limit_bytes_remaining: u64,
        decompressions: i32,
        ledger_swapins: i64,
        ledger_tag_neural_nofootprint_total: i64,
        ledger_tag_neural_nofootprint_peak: i64,
    }
    const TASK_VM_INFO: u32 = 22;
    let mut info = TaskVmInfo::default();
    let mut count = (std::mem::size_of::<TaskVmInfo>() / std::mem::size_of::<libc::natural_t>()) as libc::mach_msg_type_number_t;
    // SAFETY: `info` is task_vm_info's layout and `count` its size in natural_t.
    let kr = unsafe { libc::task_info(libc::mach_task_self(), TASK_VM_INFO, &mut info as *mut _ as libc::task_info_t, &mut count) };
    let mb = |b: i128| (b as f64 / 1048576. * 10.).round() / 10.;
    let metal = {
        use objc2_metal::MTLDevice as _;
        objc2_metal::MTLCreateSystemDefaultDevice().map(|d| mb(d.currentAllocatedSize() as i128))
    };
    serde_json::json!({
        "ok": kr == 0,
        "footprint": mb(info.phys_footprint as i128),
        "footprint_peak": mb(info.ledger_phys_footprint_peak as i128),
        "internal": mb(info.internal as i128),
        "compressed": mb(info.compressed as i128),
        "graphics": mb(info.ledger_tag_graphics_footprint as i128),
        "graphics_compressed": mb(info.ledger_tag_graphics_footprint_compressed as i128),
        "graphics_nofootprint": mb(info.ledger_tag_graphics_nofootprint as i128),
        "media": mb(info.ledger_tag_media_footprint as i128),
        "neural": mb(info.ledger_tag_neural_footprint as i128),
        "purgeable_nonvolatile": mb(info.ledger_purgeable_nonvolatile as i128),
        "metal_allocated": metal,
        "malloc_in_use": malloc_in_use().map(|b| mb(b as i128)),
        "gpu_atlas": mb(gpui_apple::metal_renderer::gpu_bytes::now().0 as i128),
        "gpu_instances": mb(gpui_apple::metal_renderer::gpu_bytes::now().1 as i128),
        "gpu_paths": mb(gpui_apple::metal_renderer::gpu_bytes::now().2 as i128),
        // SAFETY: a counter read, thread-safe in SQLite's default serialized mode.
        "sqlite_used": mb(unsafe { rusqlite::ffi::sqlite3_memory_used() } as i128),
        "sqlite_peak": mb(unsafe { rusqlite::ffi::sqlite3_memory_highwater(0) } as i128),
    })
}

#[cfg(not(target_os = "macos"))]
pub fn mem() -> serde_json::Value {
    let rollup = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let kb = |key: &str| rollup.lines().filter(|l| l.starts_with(key)).filter_map(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok()).sum::<f64>();
    serde_json::json!({
        "private": ((kb("Private_Clean:") + kb("Private_Dirty:")) / 1024. * 10.).round() / 10., // i18n-exempt: /proc field names
        // Clean pages are mostly the binary's code, which a debug build pages in as paths run.
        "dirty": (kb("Private_Dirty:") / 1024. * 10.).round() / 10., // i18n-exempt: /proc field names
        "rss": (kb("Rss:") / 1024. * 10.).round() / 10., // i18n-exempt: /proc field names
    })
}

#[cfg(target_os = "macos")]
/// Bytes every malloc zone holds in use: Rust, SQLite, the system frameworks and the GPU driver.
pub fn malloc_in_use() -> Option<usize> {
    #[repr(C)]
    #[derive(Default)]
    struct MallocStatistics {
        blocks_in_use: libc::c_uint,
        size_in_use: libc::size_t,
        max_size_in_use: libc::size_t,
        size_allocated: libc::size_t,
    }
    unsafe extern "C" {
        fn malloc_zone_statistics(zone: *mut libc::c_void, stats: *mut MallocStatistics);
    }
    let mut s = MallocStatistics::default();
    // SAFETY: a null zone asks for the sum over all zones, written into `s`.
    unsafe { malloc_zone_statistics(std::ptr::null_mut(), &mut s) };
    Some(s.size_in_use)
}

#[cfg(not(target_os = "macos"))]
pub fn malloc_in_use() -> Option<usize> {
    None
}


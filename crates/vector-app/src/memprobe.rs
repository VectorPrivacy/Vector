//! What the process holds, by ledger and by owner: the kernel's footprint buckets, malloc, SQLite
//! and the renderer's GPU bytes. Read by `dev:mem` and logged as `[mem-probe]` after a login.

#[cfg(target_os = "macos")]
use vm::vm_info;

#[cfg(target_os = "macos")]
mod vm {
    // osfmk/mach/task_info.h, task_vm_info rev 7.
    #[repr(C)]
    #[derive(Default)]
    pub struct TaskVmInfo {
        pub virtual_size: u64,
        pub region_count: i32,
        pub page_size: i32,
        pub resident_size: u64,
        pub resident_size_peak: u64,
        pub device: u64,
        pub device_peak: u64,
        pub internal: u64,
        pub internal_peak: u64,
        pub external: u64,
        pub external_peak: u64,
        pub reusable: u64,
        pub reusable_peak: u64,
        pub purgeable_volatile_pmap: u64,
        pub purgeable_volatile_resident: u64,
        pub purgeable_volatile_virtual: u64,
        pub compressed: u64,
        pub compressed_peak: u64,
        pub compressed_lifetime: u64,
        pub phys_footprint: u64,
        pub min_address: u64,
        pub max_address: u64,
        pub ledger_phys_footprint_peak: i64,
        pub ledger_purgeable_nonvolatile: i64,
        pub ledger_purgeable_novolatile_compressed: i64,
        pub ledger_purgeable_volatile: i64,
        pub ledger_purgeable_volatile_compressed: i64,
        pub ledger_tag_network_nonvolatile: i64,
        pub ledger_tag_network_nonvolatile_compressed: i64,
        pub ledger_tag_network_volatile: i64,
        pub ledger_tag_network_volatile_compressed: i64,
        pub ledger_tag_media_footprint: i64,
        pub ledger_tag_media_footprint_compressed: i64,
        pub ledger_tag_media_nofootprint: i64,
        pub ledger_tag_media_nofootprint_compressed: i64,
        pub ledger_tag_graphics_footprint: i64,
        pub ledger_tag_graphics_footprint_compressed: i64,
        pub ledger_tag_graphics_nofootprint: i64,
        pub ledger_tag_graphics_nofootprint_compressed: i64,
        pub ledger_tag_neural_footprint: i64,
        pub ledger_tag_neural_footprint_compressed: i64,
        pub ledger_tag_neural_nofootprint: i64,
        pub ledger_tag_neural_nofootprint_compressed: i64,
        pub limit_bytes_remaining: u64,
        pub decompressions: i32,
        pub ledger_swapins: i64,
        pub ledger_tag_neural_nofootprint_total: i64,
        pub ledger_tag_neural_nofootprint_peak: i64,
    }
    const TASK_VM_INFO: u32 = 22;

    /// The kernel's ledger of this process, if it answered. Microseconds to read.
    pub fn vm_info() -> (TaskVmInfo, bool) {
        let mut info = TaskVmInfo::default();
        let mut count = (std::mem::size_of::<TaskVmInfo>() / std::mem::size_of::<libc::natural_t>()) as libc::mach_msg_type_number_t;
        // SAFETY: `info` is task_vm_info's layout and `count` its size in natural_t.
        let kr = unsafe { libc::task_info(libc::mach_task_self(), TASK_VM_INFO, &mut info as *mut _ as libc::task_info_t, &mut count) };
        (info, kr == 0)
    }
}

/// The most the process has ever held, in MB, where the kernel keeps count.
pub fn footprint_peak() -> Option<f64> {
    #[cfg(target_os = "macos")]
    return Some(vm_info()).filter(|i| i.1).map(|i| i.0.ledger_phys_footprint_peak as f64 / 1048576.);
    #[cfg(not(target_os = "macos"))]
    None
}

/// The process's footprint split as the kernel ledgers it, in MB: the same buckets `footprint`
/// prints, without its developer-tools prompt.
#[cfg(target_os = "macos")]
pub fn mem() -> serde_json::Value {
    let (info, ok) = vm_info();
    let mb = |b: i128| (b as f64 / 1048576. * 10.).round() / 10.;
    // One walk of malloc's zones for both figures.
    let malloc = malloc_stats();
    let metal = {
        use objc2_metal::MTLDevice as _;
        objc2_metal::MTLCreateSystemDefaultDevice().map(|d| mb(d.currentAllocatedSize() as i128))
    };
    serde_json::json!({
        "ok": ok,
        "footprint": mb(info.phys_footprint as i128),
        "resident": mb(info.resident_size as i128),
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
        "malloc_in_use": malloc.map(|s| mb(s.0 as i128)),
        "malloc_allocated": malloc.map(|s| mb(s.1 as i128)),
        "gpu_atlas": mb(gpui_apple::metal_renderer::gpu_bytes::now().0 as i128),
        "gpu_instances": mb(gpui_apple::metal_renderer::gpu_bytes::now().1 as i128),
        "gpu_paths": mb(gpui_apple::metal_renderer::gpu_bytes::now().2 as i128),
        // SAFETY: a counter read, thread-safe in SQLite's default serialized mode.
        "sqlite_used": mb(unsafe { rusqlite::ffi::sqlite3_memory_used() } as i128),
        "sqlite_peak": mb(unsafe { rusqlite::ffi::sqlite3_memory_highwater(0) } as i128),
    })
}

/// The module's linear memory (it only grows) and the page's JavaScript heap where the browser
/// reports one.
#[cfg(target_family = "wasm")]
pub fn mem() -> serde_json::Value {
    use wasm_bindgen::JsCast;
    let mb = |b: f64| (b / 1048576. * 10.).round() / 10.;
    let linear = wasm_bindgen::memory()
        .dyn_into::<js_sys::WebAssembly::Memory>()
        .ok()
        .and_then(|m| js_sys::Reflect::get(&m.buffer(), &"byteLength".into()).ok()) // i18n-exempt: JS property
        .and_then(|v| v.as_f64())
        .unwrap_or(0.);
    let js = js_sys::Reflect::get(&js_sys::global(), &"performance".into()) // i18n-exempt: JS global
        .and_then(|p| js_sys::Reflect::get(&p, &"memory".into())) // i18n-exempt: JS property
        .and_then(|m| js_sys::Reflect::get(&m, &"usedJSHeapSize".into())) // i18n-exempt: JS property
        .ok()
        .and_then(|v| v.as_f64());
    serde_json::json!({ "wasm": mb(linear), "js": js.map(mb) })
}

/// Windows: private working set is Task Manager's "Memory" column; `private` there is the commit.
#[cfg(windows)]
pub fn mem() -> serde_json::Value {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX2};
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS_EX2 { cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32, ..Default::default() };
    // SAFETY: `c` is the EX2 layout and `cb` says so; the pseudo-handle needs no close.
    let ok = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut c as *mut _ as *mut PROCESS_MEMORY_COUNTERS, c.cb) }.is_ok();
    let mb = |b: usize| (b as f64 / 1048576. * 10.).round() / 10.;
    serde_json::json!({
        "ok": ok,
        "private": mb(c.PrivateUsage),
        "dirty": mb(c.PrivateWorkingSetSize),
        "rss": mb(c.WorkingSetSize),
    })
}

#[cfg(not(any(target_os = "macos", target_family = "wasm", windows)))]
pub fn mem() -> serde_json::Value {
    let rollup = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
    let kb = |key: &str| rollup.lines().filter(|l| l.starts_with(key)).filter_map(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok()).sum::<f64>();
    serde_json::json!({
        "private": ((kb("Private_Clean:") + kb("Private_Dirty:")) / 1024. * 10.).round() / 10., // i18n-exempt: /proc field names
        // Clean pages are mostly the binary's code, which a debug build pages in as paths run.
        "dirty": (kb("Private_Dirty:") / 1024. * 10.).round() / 10., // i18n-exempt: /proc field names
        "rss": (kb("Rss:") / 1024. * 10.).round() / 10., // i18n-exempt: /proc field names
        "gpu": gpu(),
    })
}

/// The renderer's own GPU bytes, in MB: atlas pages and the path textures.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn gpu() -> serde_json::Value {
    let (atlas, paths) = gpui_wgpu::gpu_bytes::now();
    let mb = |b: i64| (b as f64 / 1048576. * 10.).round() / 10.;
    serde_json::json!({ "atlas": mb(atlas), "paths": mb(paths) })
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "android", target_family = "wasm", windows)))]
fn gpu() -> serde_json::Value {
    serde_json::Value::Null
}

#[cfg(target_os = "macos")]
/// Bytes every malloc zone holds in use (Rust, SQLite, the system frameworks and the GPU driver),
/// and Rust's large blocks, which are kept apart from them.
pub fn malloc_in_use() -> Option<usize> {
    malloc_stats().map(|s| s.0)
}

/// Bytes malloc holds from the system, live blocks and the free space between them.
#[cfg(target_os = "macos")]
pub fn malloc_allocated() -> Option<usize> {
    malloc_stats().map(|s| s.1)
}

#[cfg(not(target_os = "macos"))]
pub fn malloc_allocated() -> Option<usize> {
    None
}

#[cfg(target_os = "macos")]
fn malloc_stats() -> Option<(usize, usize)> {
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
    let large = crate::shelf::live();
    Some((s.size_in_use + large, s.size_allocated + large))
}

#[cfg(not(target_os = "macos"))]
pub fn malloc_in_use() -> Option<usize> {
    None
}


/// Each malloc zone's name with MB in use and MB allocated: which allocator holds the heap.
#[cfg(target_os = "macos")]
pub fn zones() -> Vec<(String, f64, f64)> {
    #[repr(C)]
    #[derive(Default)]
    struct Stats {
        blocks_in_use: libc::c_uint,
        size_in_use: libc::size_t,
        max_size_in_use: libc::size_t,
        size_allocated: libc::size_t,
    }
    unsafe extern "C" {
        fn malloc_get_all_zones(task: u32, reader: *const std::ffi::c_void, addresses: *mut *mut usize, count: *mut u32) -> i32;
        fn malloc_zone_statistics(zone: *mut libc::c_void, stats: *mut Stats);
        fn malloc_get_zone_name(zone: *mut libc::c_void) -> *const libc::c_char;
    }
    let mut out = Vec::new();
    let (mut list, mut count) = (std::ptr::null_mut::<usize>(), 0u32);
    // SAFETY: a null reader reads this process's own zone list; each zone pointer is live while listed.
    unsafe {
        if malloc_get_all_zones(0, std::ptr::null(), &mut list, &mut count) != 0 {
            return out;
        }
        for &z in std::slice::from_raw_parts(list, count as usize) {
            let (z, mut st) = (z as *mut libc::c_void, Stats::default());
            malloc_zone_statistics(z, &mut st);
            let name = malloc_get_zone_name(z);
            let name = if name.is_null() { "?".into() } else { std::ffi::CStr::from_ptr(name).to_string_lossy().into_owned() };
            out.push((name, st.size_in_use as f64 / 1048576., st.size_allocated as f64 / 1048576.));
        }
    }
    out
}

#[cfg(not(target_os = "macos"))]
pub fn zones() -> Vec<(String, f64, f64)> {
    Vec::new()
}

/// Dirty and resident MB by VM region tag (malloc, stacks, IOKit, IOAccelerator...), largest
/// dirty first: what the footprint's `internal` bucket holds beyond malloc.
#[cfg(target_os = "macos")]
pub fn regions() -> serde_json::Value {
    #[repr(C, packed(4))]
    #[derive(Default, Clone, Copy)]
    struct SubmapInfo64 {
        protection: i32,
        max_protection: i32,
        inheritance: u32,
        offset: u64,
        user_tag: u32,
        pages_resident: u32,
        pages_shared_now_private: u32,
        pages_swapped_out: u32,
        pages_dirtied: u32,
        ref_count: u32,
        shadow_depth: u16,
        external_pager: u8,
        share_mode: u8,
        is_submap: i32,
        behavior: i32,
        object_id: u32,
        user_wired_count: u16,
        pages_reusable: u32,
        object_id_full: u64,
    }
    unsafe extern "C" {
        fn mach_vm_region_recurse(task: libc::mach_port_t, address: *mut u64, size: *mut u64, depth: *mut u32, info: *mut i32, count: *mut u32) -> i32;
    }
    // SAFETY: a read of this process's own port.
    #[allow(deprecated)]
    let task = unsafe { libc::mach_task_self() };
    let page = 16384u64;
    let mut by_tag: std::collections::HashMap<u32, (u64, u64)> = std::collections::HashMap::new();
    let (mut address, mut depth) = (0u64, 0u32);
    let mut surfaces: Vec<(u64, u64)> = Vec::new();
    loop {
        let mut size = 0u64;
        let mut info = SubmapInfo64::default();
        let mut count = (std::mem::size_of::<SubmapInfo64>() / 4) as u32;
        // SAFETY: `info` is vm_region_submap_info_64's packed layout and `count` its size in ints.
        let kr = unsafe { mach_vm_region_recurse(task, &mut address, &mut size, &mut depth, &mut info as *mut _ as *mut i32, &mut count) };
        if kr != 0 {
            break;
        }
        if info.is_submap != 0 {
            depth += 1;
            continue;
        }
        let e = by_tag.entry(info.user_tag).or_default();
        e.0 += u64::from(info.pages_dirtied) * page;
        e.1 += u64::from(info.pages_resident) * page;
        if info.user_tag == 88 {
            surfaces.push((size, u64::from(info.pages_dirtied) * page));
        }
        address += size;
    }
    let mut rows: Vec<_> = by_tag.into_iter().collect();
    rows.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
    let mb = |b: u64| (b as f64 / 1048576. * 10.).round() / 10.;
    serde_json::json!({
        "by_tag": rows.into_iter().take(16).map(|(tag, (dirty, resident))| serde_json::json!([tag, mb(dirty), mb(resident)])).collect::<Vec<_>>(),
        "iosurfaces": surfaces.iter().map(|(size, dirty)| serde_json::json!([mb(*size), mb(*dirty)])).collect::<Vec<_>>(),
    })
}

#[cfg(not(target_os = "macos"))]
pub fn regions() -> serde_json::Value {
    serde_json::Value::Null
}

/// Each thread's CPU time so far, in ms, by name: `(name, user + system)`. Threads without a
/// name are summed as `unnamed`.
#[cfg(target_os = "macos")]
pub fn thread_cpu() -> Vec<(String, f64)> {
    // osfmk/mach/thread_info.h, thread_extended_info.
    #[repr(C)]
    struct ExtendedInfo {
        user_time: u64,
        system_time: u64,
        cpu_usage: i32,
        policy: i32,
        run_state: i32,
        flags: i32,
        sleep_time: i32,
        curpri: i32,
        priority: i32,
        maxpriority: i32,
        name: [u8; 64],
    }
    const THREAD_EXTENDED_INFO: i32 = 5;
    unsafe extern "C" {
        fn task_threads(task: u32, list: *mut *mut u32, count: *mut u32) -> i32;
        fn thread_info(thread: u32, flavor: i32, info: *mut i32, count: *mut u32) -> i32;
        fn mach_port_deallocate(task: u32, name: u32) -> i32;
        fn vm_deallocate(task: u32, address: usize, size: usize) -> i32;
        static mach_task_self_: u32;
    }
    let mut out: Vec<(String, f64)> = Vec::new();
    // SAFETY: mach calls on this task; the thread list and each port are released after use.
    unsafe {
        let task = mach_task_self_;
        let (mut list, mut count) = (std::ptr::null_mut::<u32>(), 0u32);
        if task_threads(task, &mut list, &mut count) != 0 {
            return out;
        }
        for &t in std::slice::from_raw_parts(list, count as usize) {
            let mut info: ExtendedInfo = std::mem::zeroed();
            let mut n = (std::mem::size_of::<ExtendedInfo>() / 4) as u32;
            if thread_info(t, THREAD_EXTENDED_INFO, (&mut info as *mut ExtendedInfo).cast(), &mut n) == 0 {
                let end = info.name.iter().position(|&b| b == 0).unwrap_or(64);
                let name = match std::str::from_utf8(&info.name[..end]) {
                    Ok("") | Err(_) => "unnamed".to_string(),
                    Ok(s) => s.to_string(),
                };
                let ms = (info.user_time + info.system_time) as f64 / 1e6;
                match out.iter_mut().find(|o| o.0 == name) {
                    Some(o) => o.1 += ms,
                    None => out.push((name, ms)),
                }
            }
            mach_port_deallocate(task, t);
        }
        vm_deallocate(task, list as usize, count as usize * 4);
    }
    out
}

#[cfg(not(target_os = "macos"))]
pub fn thread_cpu() -> Vec<(String, f64)> {
    Vec::new()
}

/// Bytes the UI's copy of the account holds, by owner, as one census line: estimates from
/// capacities, counting each map entry's key, value and a word of table overhead.
pub fn store_heap(store: &crate::data::Store) -> String {
    use std::mem::size_of;
    use vector_core::stats::DeepSize;
    let c = |s: &String| s.capacity();
    let mb = |n: usize| n as f64 / 1048576.;
    let entry = |k: usize, v: usize| k + v + 8;
    let (mut about, mut urls, mut names, mut cached, mut other, mut fixed) = (0, 0, 0, 0, 0, 0);
    for (k, p) in &store.profiles {
        let [a, u, n, cache, o] = p.heap_parts();
        (about, urls, names, cached, other) = (about + a, urls + u, names + n, cached + cache, other + o);
        fixed += entry(size_of::<String>() + c(k), size_of::<Box<crate::data::UiProfile>>()) + size_of::<crate::data::UiProfile>();
    }
    about += crate::data::details::census().1;
    fixed += (store.profiles.capacity() - store.profiles.len()) * entry(size_of::<String>(), size_of::<Box<crate::data::UiProfile>>());
    let profiles = about + urls + names + cached + other + fixed;
    let chats: usize = store.chats.iter().map(|ch| {
        size_of::<vector_core::chat::SerializableChat>() + c(&ch.id)
            + ch.participants.iter().map(|p| size_of::<String>() + c(p)).sum::<usize>()
            + ch.messages.capacity() * size_of::<vector_core::Message>()
            + ch.messages.iter().map(|m| m.deep_size() - size_of::<vector_core::Message>()).sum::<usize>()
    }).sum();
    let strs = |v: &Vec<String>| v.capacity() * size_of::<String>() + v.iter().map(c).sum::<usize>();
    let rosters: usize = store.rosters.iter().map(|(k, (a, b, m))| {
        entry(c(k), strs(a) + strs(b) + m.iter().map(|(k, v)| entry(c(k) + size_of::<String>(), c(v) + size_of::<String>())).sum::<usize>())
    }).sum();
    let nicknames: usize = store.nicknames.iter().map(|(k, m)| entry(c(k), m.iter().map(|(k, v)| entry(c(k) + size_of::<String>(), c(v) + size_of::<String>())).sum::<usize>())).sum();
    let members: usize = store.communities.iter().map(|cm| strs(&cm.members) + strs(&cm.relays) + cm.channels.len() * size_of::<crate::data::Channel>()).sum();
    let mutuals: usize = store.mutuals.iter().map(|k| entry(c(k), size_of::<String>())).sum();
    let system: usize = store.system.values().map(|v| v.capacity() * size_of::<crate::data::SysLine>()).sum();
    format!(
        "ui profiles {} {:.1} MB (about {:.1}, urls {:.1}, names {:.1}, cached paths {:.1}, ids+lnurl+nip05+status {:.1}, entries {:.1}) chats {} {:.1} MB rosters {} {:.1} MB nicknames {:.1} MB communities {} {:.1} MB mutuals {:.1} MB system {:.1} MB", // i18n-exempt: diagnostic log
        store.profiles.len(), mb(profiles), mb(about), mb(urls), mb(names), mb(cached), mb(other), mb(fixed),
        store.chats.len(), mb(chats), store.rosters.len(), mb(rosters), mb(nicknames),
        store.communities.len(), mb(members), mb(mutuals), mb(system),
    )
}

/// The same for vector-core's account state, if it is free to read now.
pub fn core_heap() -> String {
    use vector_core::stats::DeepSize;
    let Ok(state) = vector_core::STATE.try_lock() else { return "core busy".into() }; // i18n-exempt: diagnostic log
    let mb = |n: usize| n as f64 / 1048576.;
    let profiles: usize = state.profiles.capacity() * std::mem::size_of::<vector_core::Profile>()
        + state.profiles.iter().map(|p| p.deep_size() - std::mem::size_of::<vector_core::Profile>()).sum::<usize>();
    let chats: usize = state.chats.iter().map(|c| c.deep_size()).sum();
    let messages: usize = state.chats.iter().map(|c| c.messages.len()).sum();
    format!(
        "core profiles {} {:.1} MB chats {} {:.1} MB ({messages} messages) interner {:.1} MB", // i18n-exempt: diagnostic log
        state.profiles.len(), mb(profiles), state.chats.len(), mb(chats), mb(state.interner.deep_size()),
    )
}

/// What Rust holds in blocks of a megabyte and up, where they are counted.
pub fn large_blocks() -> String {
    #[cfg(target_os = "macos")]
    return format!("{:.1} MB", crate::shelf::live() as f64 / 1048576.); // i18n-exempt: diagnostic log
    #[cfg(not(target_os = "macos"))]
    "not counted".into() // i18n-exempt: diagnostic log
}

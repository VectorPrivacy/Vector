//! What the system says about memory, for deciding whether a model may load or stay.

/// macOS's memory pressure: 1 normal, 2 warning, 4 critical. Always 1 elsewhere.
pub fn pressure() -> i32 {
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn sysctlbyname(name: *const std::ffi::c_char, old: *mut std::ffi::c_void, len: *mut usize, new: *mut std::ffi::c_void, new_len: usize) -> i32;
        }
        let mut level = 0i32;
        let mut len = size_of::<i32>();
        // SAFETY: `level` and `len` describe one i32, and nothing is written back to the kernel.
        let r = unsafe { sysctlbyname(c"kern.memorystatus_vm_pressure_level".as_ptr(), (&raw mut level).cast(), &mut len, std::ptr::null_mut(), 0) };
        if r == 0 {
            return level;
        }
    }
    1
}

/// Bytes of memory programs can still take without others being pushed out, counting the file
/// pages the system would drop for them. `None` where it isn't told: macOS has [`pressure`].
pub fn available() -> Option<u64> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let info = std::fs::read_to_string("/proc/meminfo").ok()?;
        let kb: u64 = info.lines().find_map(|l| l.strip_prefix("MemAvailable:"))?.trim().strip_suffix("kB")?.trim().parse().ok()?;
        Some(kb * 1024)
    }
    #[cfg(windows)]
    return windows::available();
    #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
    None
}

#[cfg(windows)]
pub use windows::dedicated_in_use;

#[cfg(windows)]
mod windows {
    //! Memory in use as Task Manager shows it, a graphics card's from the performance counters.

    use std::sync::Mutex;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Item {
        name: *const u16,
        status: u32,
        value: i64,
    }

    #[link(name = "pdh")]
    unsafe extern "system" {
        fn PdhOpenQueryW(source: *const u16, user: usize, query: *mut isize) -> u32;
        fn PdhAddEnglishCounterW(query: isize, path: *const u16, user: usize, counter: *mut isize) -> u32;
        fn PdhCollectQueryData(query: isize) -> u32;
        fn PdhGetFormattedCounterArrayW(counter: isize, format: u32, size: *mut u32, count: *mut u32, items: *mut Item) -> u32;
    }

    const LARGE: u32 = 0x400;
    const MORE_DATA: u32 = 0x8000_07D2;

    /// `MEMORYSTATUSEX`.
    #[repr(C)]
    #[derive(Default)]
    struct Status {
        length: u32,
        load: u32,
        /// Total and available: physical, page file, then virtual, and one always 0.
        bytes: [u64; 7],
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(status: *mut Status) -> i32;
    }

    pub fn available() -> Option<u64> {
        let mut status = Status { length: size_of::<Status>() as u32, ..Status::default() };
        // SAFETY: `status` is the struct asked for, with its length set.
        (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some(status.bytes[1])
    }

    /// The query and its counter, opened once and kept for the process.
    fn open() -> Option<(isize, isize)> {
        let path: Vec<u16> = "\\GPU Adapter Memory(*)\\Dedicated Usage\0".encode_utf16().collect();
        let (mut query, mut counter) = (0, 0);
        // SAFETY: `path` is NUL-terminated and the handles are written before they are read.
        unsafe {
            (PdhOpenQueryW(std::ptr::null(), 0, &mut query) == 0 && PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) == 0)
                .then_some((query, counter))
        }
    }

    /// Bytes of dedicated memory every program holds on the busiest card. With a second card this
    /// may overstate the one used.
    pub fn dedicated_in_use() -> Option<usize> {
        static QUERY: Mutex<Option<Option<(isize, isize)>>> = Mutex::new(None);
        let mut held = QUERY.lock().unwrap_or_else(|e| e.into_inner());
        let (query, counter) = (*held.get_or_insert_with(open))?;
        let (mut size, mut count) = (0u32, 0u32);
        // SAFETY: the first call asks only for the size; the second writes at most `size` bytes into
        // a buffer of at least that many, aligned for `Item`, holding `count` of them.
        unsafe {
            if PdhCollectQueryData(query) != 0
                || PdhGetFormattedCounterArrayW(counter, LARGE, &mut size, &mut count, std::ptr::null_mut()) != MORE_DATA
            {
                return None;
            }
            let mut items = vec![Item { name: std::ptr::null(), status: 0, value: 0 }; (size as usize).div_ceil(size_of::<Item>())];
            if PdhGetFormattedCounterArrayW(counter, LARGE, &mut size, &mut count, items.as_mut_ptr()) != 0 {
                return None;
            }
            items.iter().take(count as usize).filter(|i| i.status <= 1).map(|i| i.value.max(0) as usize).max()
        }
    }

    #[cfg(test)]
    #[test]
    fn windows_counts_what_is_in_use() {
        let used = dedicated_in_use();
        eprintln!("dedicated in use: {used:?}");
        assert!(used.is_some(), "every Windows with a display driver has the counter");
    }
}

#[cfg(test)]
#[test]
fn some_memory_is_available() {
    let room = available();
    assert_eq!(room.is_some(), cfg!(any(target_os = "linux", target_os = "android", windows)));
    assert!(room.is_none_or(|bytes| bytes > 1 << 20 && bytes < 1 << 50), "{room:?}");
}

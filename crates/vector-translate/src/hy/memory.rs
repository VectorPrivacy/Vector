//! Whether the GPU has room for the Highest Quality model now. Asked before every load, so a game
//! or another app that takes the memory is given way to.

use super::{BEST, model};

/// The 7B on the GPU: its weights, the cache and the working buffers.
const NEEDS: usize = BEST.size as usize + (600 << 20);
/// Left free for everything else when it is loaded, and the least that may remain while it is.
const HEADROOM: usize = 768 << 20;
const SQUEEZED: usize = 384 << 20;
/// A "6 GB" card reports a little under.
const LEAST_CARD: usize = 11 << 29;

/// Whether this machine is large enough for the 7B at all: a 6 GB graphics card, or a 16 GB Mac.
pub fn large_enough(memory_mb: u64) -> bool {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return memory_mb >= 15 * 1024;
    }
    !cfg!(target_os = "android") && model::discrete_gpu() && model::gpu().is_some_and(|(_, _, total)| total >= LEAST_CARD)
}

/// Whether the 7B may be loaded now (`loaded` false), or may stay loaded (true).
pub fn room(loaded: bool) -> bool {
    // ggml's Metal figure only counts this process, so ask macOS how the shared memory is doing.
    if cfg!(target_os = "macos") {
        return pressure() <= 1;
    }
    let least = if loaded { SQUEEZED } else { NEEDS + HEADROOM };
    free().is_some_and(|free| free >= least)
}

/// Whether the GPU has `bytes` free, for other models. True where there is no GPU to ask, and on
/// a Mac, where the processor would take the same memory.
pub fn has(bytes: usize) -> bool {
    cfg!(target_os = "macos") || free().is_none_or(|free| free >= bytes)
}

/// The GPU memory free now, where there is a GPU.
fn free() -> Option<usize> {
    let (_, free, total) = model::gpu()?;
    // Vulkan on Windows answers as though no other program held any of a card's memory, so there
    // it is the total less what Windows counts as in use.
    #[cfg(windows)]
    if model::discrete_gpu()
        && let Some(used) = windows::dedicated_in_use()
    {
        return Some(free.min(total.saturating_sub(used)));
    }
    let _ = total;
    Some(free)
}

#[cfg(windows)]
mod windows {
    //! The figure Task Manager shows, from the performance counters.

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
    /// may overstate the one used, which only makes the 7B wait.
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

/// macOS's memory pressure: 1 normal, 2 warning, 4 critical.
#[cfg(target_os = "macos")]
fn pressure() -> i32 {
    unsafe extern "C" {
        fn sysctlbyname(name: *const std::ffi::c_char, old: *mut std::ffi::c_void, len: *mut usize, new: *mut std::ffi::c_void, new_len: usize) -> i32;
    }
    let mut level = 0i32;
    let mut len = size_of::<i32>();
    // SAFETY: `level` and `len` describe one i32, and nothing is written back to the kernel.
    let r = unsafe { sysctlbyname(c"kern.memorystatus_vm_pressure_level".as_ptr(), (&raw mut level).cast(), &mut len, std::ptr::null_mut(), 0) };
    if r == 0 { level } else { 1 }
}

#[cfg(not(target_os = "macos"))]
fn pressure() -> i32 {
    1
}

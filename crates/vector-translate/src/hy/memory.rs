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
    model::gpu().is_some_and(|(_, free, _)| free >= least)
}

/// Whether the GPU has `bytes` free, for other models. True where there is no GPU to ask, and on
/// a Mac, where the processor would take the same memory.
pub fn has(bytes: usize) -> bool {
    cfg!(target_os = "macos") || model::gpu().is_none_or(|(_, free, _)| free >= bytes)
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

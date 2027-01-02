//! Whether there is room for a model now. Asked before every load, so a game or another app that
//! takes the memory is given way to.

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
        return vector_ai::memory::pressure() <= 1;
    }
    // The sum is past a 32-bit address space, where the model never fits anyway.
    let least = if loaded { SQUEEZED } else { NEEDS.saturating_add(HEADROOM) };
    free().is_some_and(|free| free >= least)
}

/// Whether the GPU has `bytes` free, for other models. True where there is no GPU to ask, and on
/// a Mac, where the processor would take the same memory.
pub fn has(bytes: usize) -> bool {
    cfg!(target_os = "macos") || free().is_none_or(|free| free >= bytes)
}

/// Beside its weights, what a model on the processor works in, with a little to spare.
const WORKING: u64 = 256 << 20;

/// Whether the model at `path` fits in the memory free now. The system reads its pages again for
/// each token where it doesn't, which stalls the whole device.
pub fn holds(path: &std::path::Path) -> bool {
    let Ok(file) = std::fs::metadata(path) else { return true };
    vector_ai::memory::available().is_none_or(|room| room >= file.len() + WORKING)
}

/// The GPU memory free now, where there is a GPU.
fn free() -> Option<usize> {
    let (_, free, total) = model::gpu()?;
    // Vulkan on Windows answers as though no other program held any of a card's memory, so there
    // it is the total less what Windows counts as in use.
    #[cfg(windows)]
    if model::discrete_gpu()
        && let Some(used) = vector_ai::memory::dedicated_in_use()
    {
        return Some(free.min(total.saturating_sub(used)));
    }
    let _ = total;
    Some(free)
}

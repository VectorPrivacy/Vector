//! Instruction sets the kernels choose between at run time.

/// AVX2 with fused multiply-add.
pub fn avx2_fma() -> bool {
    #[cfg(target_arch = "x86_64")]
    return std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma");
    #[cfg(not(target_arch = "x86_64"))]
    false
}

/// The AVX-512 foundation set.
pub fn avx512f() -> bool {
    #[cfg(target_arch = "x86_64")]
    return std::arch::is_x86_feature_detected!("avx512f");
    #[cfg(not(target_arch = "x86_64"))]
    false
}

/// Arm's int8 dot product.
pub fn dotprod() -> bool {
    #[cfg(target_arch = "aarch64")]
    return std::arch::is_aarch64_feature_detected!("dotprod");
    #[cfg(not(target_arch = "aarch64"))]
    false
}

/// Logical cores; 1 in a browser unless the module brings its own threads (`web-threads`).
pub fn cores() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        #[cfg(all(target_family = "wasm", feature = "web-threads"))]
        return wasm_thread::available_parallelism().map_or(1, |n| n.get().min(8));
        #[cfg(not(all(target_family = "wasm", feature = "web-threads")))]
        if cfg!(target_family = "wasm") { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get()) }
    })
}

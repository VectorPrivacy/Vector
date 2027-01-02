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

/// Logical cores; in a browser, the threads the host gave the pool.
pub fn cores() -> usize {
    #[cfg(target_family = "wasm")]
    return crate::pool::web::HOST.get().map_or(1, |host| host.threads);
    #[cfg(not(target_family = "wasm"))]
    {
        static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        *N.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
    }
}

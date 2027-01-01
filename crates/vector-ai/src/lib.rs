//! What every on-device engine needs and none should carry its own copy of.

pub mod cpu;
pub mod gemm;
pub mod gguf;
#[cfg(feature = "gpu")]
pub mod gpu;
pub mod math;
pub mod memory;
pub mod pool;
pub mod ggml;
pub mod q4;
pub mod q6;
#[cfg(target_arch = "aarch64")]
mod q4_dot;
#[cfg(target_arch = "aarch64")]
mod q4_neon;
pub mod q8;

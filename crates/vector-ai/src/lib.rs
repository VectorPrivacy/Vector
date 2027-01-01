//! What every on-device engine needs and none should carry its own copy of.

pub mod cpu;
pub mod gemm;
pub mod gguf;
pub mod memory;
pub mod pool;
pub mod ggml;
pub mod q4;
#[cfg(target_arch = "aarch64")]
mod q4_neon;
pub mod q8;

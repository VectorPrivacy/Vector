//! Threads: std's natively; on Vector Web, Web Workers sharing the module's memory.

#[cfg(not(target_family = "wasm"))]
pub use std::thread::{Builder, JoinHandle, spawn};
#[cfg(target_family = "wasm")]
pub use wasm_thread::{Builder, JoinHandle, spawn};

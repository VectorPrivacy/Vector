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
pub mod q5;
pub mod q5k;
pub mod q6;
#[cfg(target_arch = "aarch64")]
mod q4_dot;
#[cfg(target_arch = "aarch64")]
mod q4_neon;
pub mod q8;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
mod wasm;

/// Waits on `future` on this thread.
#[cfg(not(target_family = "wasm"))]
pub fn block_on<F: std::future::Future>(future: F) -> F::Output {
    struct Unpark(std::thread::Thread);
    impl std::task::Wake for Unpark {
        fn wake(self: std::sync::Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = std::sync::Arc::new(Unpark(std::thread::current())).into();
    let mut context = std::task::Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(out) => return out,
            std::task::Poll::Pending => std::thread::park(),
        }
    }
}

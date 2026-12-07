//! Threads: std's natively; on Vector Web, Web Workers sharing the module's memory.

#[cfg(not(target_family = "wasm"))]
pub use std::thread::{Builder, JoinHandle, spawn};
#[cfg(target_family = "wasm")]
pub use wasm_thread::{Builder, JoinHandle, spawn};

#[cfg(not(target_family = "wasm"))]
pub fn recv_timeout<T>(rx: &std::sync::mpsc::Receiver<T>, wait: std::time::Duration) -> Result<T, std::sync::mpsc::RecvTimeoutError> {
    rx.recv_timeout(wait)
}

/// std's timed wait reads the clock wasm32 lacks: there the thread looks in on a short sleep.
#[cfg(target_family = "wasm")]
pub fn recv_timeout<T>(rx: &std::sync::mpsc::Receiver<T>, wait: std::time::Duration) -> Result<T, std::sync::mpsc::RecvTimeoutError> {
    use std::sync::mpsc::{RecvTimeoutError, TryRecvError};
    let until = web_time::Instant::now() + wait;
    loop {
        match rx.try_recv() {
            Ok(v) => return Ok(v),
            Err(TryRecvError::Disconnected) => return Err(RecvTimeoutError::Disconnected),
            Err(TryRecvError::Empty) if web_time::Instant::now() >= until => return Err(RecvTimeoutError::Timeout),
            Err(TryRecvError::Empty) => std::thread::sleep(std::time::Duration::from_millis(25)),
        }
    }
}

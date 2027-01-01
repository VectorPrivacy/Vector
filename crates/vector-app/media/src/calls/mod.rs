//! Calls, on the desktop client's own media engine: its modules compiled in unchanged, with the
//! webview's video socket replaced by an in-process link (this client draws video itself).

#[path = "../../../shared/src/calls/aec.rs"]
pub mod aec;
#[path = "../../../shared/src/calls/capture.rs"]
pub mod capture;
#[path = "../../../shared/src/calls/cleanup.rs"]
pub mod cleanup;
#[path = "../../../shared/src/calls/codec.rs"]
pub mod codec;
#[path = "../../../shared/src/calls/denoise/mod.rs"]
pub mod denoise;
#[path = "../../../shared/src/calls/media.rs"]
pub mod media;
#[path = "../../../shared/src/calls/session.rs"]
pub mod session;
#[path = "../../../shared/src/calls/share_native.rs"]
mod share_native_shared;
/// The desktop's native screen audio. On macOS only where ScreenCaptureKit captures sound: its
/// classes arrive in 12.3, audio capture in 13, and this client runs from 12.
pub mod share_native {
    use super::share_native_shared as shared;
    pub use shared::{permitted, stop};
    #[cfg(target_os = "macos")]
    pub use shared::pcm_of;
    #[cfg(target_os = "windows")]
    pub use shared::{listen, Loopback, Tree, RATE};
    use crate::calls::media::ShareInput;
    use std::sync::Arc;
    use vector_core::calls::share::ShareSource;

    pub fn available() -> bool {
        #[cfg(target_os = "macos")]
        {
            use objc2::runtime::AnyClass;
            shared::available()
                && AnyClass::get(c"SCStreamConfiguration")
                    .is_some_and(|c| c.instance_method(objc2::sel!(setCapturesAudio:)).is_some())
        }
        #[cfg(not(target_os = "macos"))]
        shared::available()
    }

    pub async fn start(share: Arc<ShareInput>, source: ShareSource) -> Result<(), String> {
        if !available() {
            return Err("This system can't share sound".into());
        }
        shared::start(share, source).await
    }
}
#[path = "../../../shared/src/calls/voice.rs"]
pub mod voice;

pub use vector_core::calls::wire as transport;
pub use vector_core::calls::{declick, effects, gate, jitter, level, rate, resample, ring, settings, spatial, stats};
pub use vector_core::calls::{AEC_TAIL_MS, ENGINE_RATE, FRAME, FRAME_MS};

/// Where the session hands a video connection: the call's video track while one runs.
pub mod link {
    use std::sync::Mutex;
    use tokio::sync::mpsc;
    pub use vector_core::calls::platform::LinkConn;

    static TAKER: Mutex<Option<mpsc::Sender<LinkConn>>> = Mutex::new(None);

    pub fn set_taker(taker: Option<mpsc::Sender<LinkConn>>) {
        *TAKER.lock().unwrap_or_else(|e| e.into_inner()) = taker;
    }

    /// Hands a new link to the running track; false when no call wants one.
    pub fn connect(conn: LinkConn) -> bool {
        let taker = TAKER.lock().unwrap_or_else(|e| e.into_inner()).clone();
        taker.is_some_and(|t| t.try_send(conn).is_ok())
    }
}

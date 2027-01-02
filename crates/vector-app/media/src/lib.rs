//! The desktop client's audio engine, device preferences, microphone access and call media,
//! compiled from `shared/` as they are, over a slice of Tauri's API (`tauri-shim`).

#[macro_use]
extern crate vector_core;

/// The desktop's `log_error!` also toasts; here it is a log line.
macro_rules! log_error {
    ($($t:tt)*) => { vector_core::log_warn!($($t)*) };
}

/// The desktop's global accessors, by the paths its modules name them.
pub use vector_core::{STATE, my_public_key};
pub mod db {
    pub use vector_core::db::Session;
    pub use vector_core::db::miniapps::*;
    pub use vector_core::db::settings::{get_sql_setting, set_sql_setting};
}
pub mod util {
    pub use vector_core::crypto::mime_from_magic_bytes;
    pub use vector_core::simd::hex::{bytes_to_hex_16, bytes_to_hex_string, hex_string_to_bytes};
}
pub use vector_core::{blossom, crypto, inbox_relays, nostr_client, stored_event};
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/commands/players.rs"]
pub mod players;
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/net.rs"]
#[allow(dead_code)]
pub mod net;
#[cfg(not(target_family = "wasm"))]
pub mod image_cache;
/// What `listing_icon` asks of the desktop's image module, from the image crate.
pub mod shared {
    pub mod image {
        use image::DynamicImage;

        pub fn decode_image(bytes: &[u8], _min_long_side: u32) -> Result<DynamicImage, String> {
            image::load_from_memory(bytes).map_err(|e| e.to_string())
        }
        pub fn resize_fit(img: &DynamicImage, w: u32, h: u32, filter: image::imageops::FilterType) -> DynamicImage {
            img.resize(w, h, filter)
        }
        pub fn encode_png(pixels: &[u8], w: u32, h: u32) -> Result<Vec<u8>, String> {
            let mut out = Vec::new();
            image::codecs::png::PngEncoder::new(&mut out)
                .write_image(pixels, w, h, image::ExtendedColorType::Rgba8)
                .map_err(|e| e.to_string())?;
            Ok(out)
        }
        use image::ImageEncoder;
    }
}

#[cfg(target_os = "android")]
pub mod android;
#[cfg(not(target_family = "wasm"))]
#[allow(dead_code)]
pub mod audio;
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/audio_codecs.rs"]
pub mod audio_codecs;
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/audio_devices.rs"]
#[allow(dead_code, unused_imports)]
pub mod audio_devices;
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/audio_io.rs"]
pub mod audio_io;
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/audio_engine.rs"]
#[allow(dead_code, clippy::all)]
pub mod audio_engine;
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/awake.rs"]
#[allow(dead_code)]
pub mod awake;
#[cfg(not(target_family = "wasm"))]
#[allow(dead_code, unused_imports, clippy::all)]
pub mod calls;
#[path = "../../shared/src/chapters.rs"]
#[allow(dead_code)]
pub mod chapters;
#[path = "../../shared/src/lyrics.rs"]
#[allow(dead_code)]
pub mod lyrics;
pub mod tags;
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/mic_access.rs"]
#[allow(dead_code)]
pub mod mic_access;
#[cfg(not(target_family = "wasm"))]
pub mod miniapps;
#[cfg(all(feature = "whisper", not(target_family = "wasm")))]
pub mod tinyasr;
#[cfg(all(feature = "whisper", not(target_family = "wasm")))]
#[allow(dead_code)]
pub mod whisper {
    include!("../../shared/src/whisper.rs");

    /// Free the cached context before exit: ggml's Metal teardown aborts while any of its buffers live.
    pub fn unload() {
        if let Ok(mut cache) = WHISPER_CTX_CACHE.try_lock() {
            *cache = None;
        }
    }

    unsafe extern "C" {
        fn _exit(code: i32) -> !;
    }

    /// At quit: stop a running transcription and free the context, waiting up to two seconds
    /// for the transcription to let go.
    /// One still running then would leave ggml's Metal buffers alive into its exit teardown,
    /// which aborts: the process leaves at once instead (`VECTOR_WHISPER_EXIT_WAIT=0`: neither
    /// waits nor leaves early, as before).
    pub fn release_for_exit() {
        aligned::abandon();
        crate::tinyasr::abort();
        if std::env::var_os("VECTOR_WHISPER_EXIT_WAIT").is_some_and(|v| v == "0") {
            unload();
            return;
        }
        // A transcription stops at its next abort check and lets go.
        WHISPER_ABORT.store(true, std::sync::atomic::Ordering::Relaxed);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            match WHISPER_CTX_CACHE.try_lock() {
                // Held from here to exit: a transcription still loading its model can't start
                // ggml after the context is gone.
                Ok(mut cache) => {
                    *cache = None;
                    std::mem::forget(cache);
                    return;
                }
                Err(std::sync::TryLockError::Poisoned(p)) => {
                    let mut cache = p.into_inner();
                    *cache = None;
                    std::mem::forget(cache);
                    return;
                }
                Err(std::sync::TryLockError::WouldBlock) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                // SAFETY: ends the process, as the quit under way was about to.
                Err(std::sync::TryLockError::WouldBlock) => unsafe { _exit(0) },
            }
        }
    }
}
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/opus.rs"]
pub mod opus;
#[path = "../../shared/src/ogg_opus.rs"]
pub mod ogg_opus;
#[path = "../../shared/src/mp4_opus.rs"]
pub mod mp4_opus;
#[path = "../../shared/src/voice_opus.rs"]
pub mod voice_opus;
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/voice.rs"]
#[allow(dead_code, unexpected_cfgs)]
pub mod voice;

#[path = "../../shared/src/simd/audio.rs"]
#[allow(dead_code)]
#[doc(hidden)]
pub mod simd_audio;

#[path = "../../shared/src/simd/html_meta.rs"]
#[allow(dead_code)]
#[doc(hidden)]
pub mod simd_html_meta;

pub mod simd {
    pub use super::simd_audio as audio;
    pub use super::simd_html_meta as html_meta;
}

/// Where the engine's events go: set once by the host before any sound plays.
pub static TAURI_APP: std::sync::OnceLock<tauri::AppHandle> = std::sync::OnceLock::new();

extern crate tauri as tauri_plugin_notification;

/// What the host does for a notification's buttons, by the paths the desktop's notifier names.
pub mod notify_host {
    use std::future::Future;
    use std::pin::Pin;
    use std::sync::OnceLock;

    pub type Fut<T> = Pin<Box<dyn Future<Output = T> + Send>>;

    pub struct Host {
        pub mark_read: fn(String) -> Fut<bool>,
        /// A mute of `ms`, in `set_notify_mute`'s units (negative is indefinite).
        pub mute: fn(String, i64) -> Fut<Result<(), String>>,
        pub reply: fn(String, String) -> Fut<Result<String, String>>,
        /// The chat, at the message if there is one, for the account it was shown for.
        pub open: fn(String, Option<String>, Option<String>),
        /// Linux: the click's xdg-activation token, which lets the window take focus.
        pub activation_token: fn(String),
        pub sound: fn(),
        /// A cached picture as a small PNG, whatever format it came in: the shade reads fewer
        /// than Vector draws, and a post carries only so many pixels.
        pub picture: fn(&[u8]) -> Option<Vec<u8>>,
    }

    static HOST: OnceLock<Host> = OnceLock::new();

    pub fn set(host: Host) {
        let _ = HOST.set(host);
        #[cfg(target_os = "android")]
        crate::android::background_sync::deliver_pending_link();
    }

    pub(crate) fn get() -> Option<&'static Host> {
        HOST.get()
    }
}

pub mod chat {
    pub async fn mark_as_read_headless(chat_id: &str) -> bool {
        match crate::notify_host::get() {
            Some(h) => (h.mark_read)(chat_id.to_string()).await,
            None => false,
        }
    }
}

pub mod commands {
    #[cfg(test)]
    pub mod transport {
        pub mod tests {
            pub static TEST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
        }
    }
    pub mod messaging {
        /// The host recounts on the read itself.
        pub async fn update_unread_counter(_: tauri::AppHandle) -> Result<(), String> {
            Ok(())
        }
    }
    pub mod notify {
        pub async fn set_notify_mute(scope_id: String, duration_ms: i64) -> Result<(), String> {
            match crate::notify_host::get() {
                Some(h) => (h.mute)(scope_id, duration_ms).await,
                None => Err("not ready".into()),
            }
        }
    }
}

pub mod message {
    pub async fn send_text_reply_headless(chat_id: &str, content: &str) -> Result<String, String> {
        match crate::notify_host::get() {
            Some(h) => (h.reply)(chat_id.to_string(), content.to_string()).await,
            None => Err("not ready".into()),
        }
    }
}

pub mod deep_link {
    #[cfg(target_os = "android")]
    pub use vector_core::deep_link::DeepLinkAction;

    /// A tapped call, kept when it launched the app before the client was up to take its event.
    #[cfg(target_os = "android")]
    pub fn set_pending_action(action: DeepLinkAction) {
        crate::android::background_sync::hold_link(&action);
    }

    pub fn open_chat_from_notification<R: tauri::Runtime>(
        _: &tauri::AppHandle<R>,
        chat_id: &str,
        message: Option<&str>,
        account: Option<&str>,
    ) {
        if let Some(h) = crate::notify_host::get() {
            (h.open)(chat_id.to_string(), message.map(str::to_string), account.map(str::to_string));
        }
    }
}

#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/services/notification_service.rs"]
#[allow(dead_code)]
#[doc(hidden)]
pub mod notification_service;
#[cfg(not(target_family = "wasm"))]
#[path = "../../shared/src/services/native_notify/mod.rs"]
#[allow(dead_code)]
#[doc(hidden)]
pub mod native_notify;

/// The desktop's OS notifications: its notification service and one backend per platform.
#[cfg(not(target_family = "wasm"))]
pub mod services {
    pub use super::native_notify;
    pub use super::notification_service;
    pub use super::notification_service::{show_notification_generic, strip_content_for_preview, NotificationData};
}

#[cfg(target_family = "wasm")]
#[path = "../../shared/src/services/notification_data.rs"]
#[allow(dead_code)]
#[doc(hidden)]
pub mod notification_data;

/// The browser's notifications: the shared notification data, shown by the page.
#[cfg(target_family = "wasm")]
pub mod services {
    pub use super::notification_data::{NotificationData, strip_content_for_preview};
    pub use super::web::native_notify;
    pub mod notification_service {
        pub use crate::notification_data::*;
    }
}

/// The call engine Vector Web has run since v0.5.2: datagrams, jitter buffer and rate ladder in
/// Rust, Opus through WebCodecs and the microphone and speaker on AudioWorklets in the page.
#[cfg(target_family = "wasm")]
#[allow(dead_code)]
pub mod web_calls;
/// Vector Web's Mini App core: packages, permissions and realtime channels for the page's frames.
#[cfg(target_family = "wasm")]
pub mod web_miniapps;
#[cfg(target_family = "wasm")]
use web_miniapps::emitter;
/// The browser's stand-ins for the native media engine: Vector Web plays, records and
/// notifies through the page.
#[cfg(target_family = "wasm")]
mod web;
#[cfg(target_family = "wasm")]
pub use web::*;

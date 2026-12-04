//! Vector Web: the page plays, records and places calls, so the native engine's entry points
//! answer "not here" until the browser engine is wired behind them.

const UNAVAILABLE: &str = "not available on Vector Web yet"; // i18n-exempt: developer error

pub mod audio_engine {
    use std::sync::Arc;

    pub enum AudioInput {
        File(std::path::PathBuf),
        Held(Arc<dyn vector_core::media::MediaSource>),
    }

    impl AudioInput {
        pub fn resolve(path_or_ref: &str) -> Result<Self, String> {
            Ok(Self::File(path_or_ref.into()))
        }

        pub fn open(&self) -> Result<Box<dyn symphonia::core::io::MediaSource>, String> {
            use std::io::Read;
            match self {
                AudioInput::File(path) => Ok(Box::new(std::fs::File::open(path).map_err(|e| format!("open: {e}"))?)),
                AudioInput::Held(src) => {
                    let mut bytes = Vec::new();
                    vector_core::media::reader(src.clone()).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
                    Ok(Box::new(std::io::Cursor::new(bytes)))
                }
            }
        }

        pub fn is_remote(&self) -> bool {
            matches!(self, AudioInput::Held(src) if src.remote())
        }

        pub fn read_all(&self) -> Result<Vec<u8>, String> {
            use std::io::Read;
            let mut bytes = Vec::new();
            self.open()?.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            Ok(bytes)
        }

        pub fn extension(&self) -> Option<String> {
            match self {
                AudioInput::File(path) => path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase),
                AudioInput::Held(src) => Some(vector_core::crypto::extension_from_mime(src.mime())).filter(|e| !e.is_empty()),
            }
        }
    }

    pub struct AudioLoadResult {
        pub id: u32,
        pub duration_ms: u64,
        pub waveform_fps: u8,
        pub bins: u8,
    }

    pub struct AudioEngine;

    impl AudioEngine {
        pub fn init() {}

        pub fn get() -> Result<&'static AudioEngine, String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn stop(&self, _id: u32) -> Result<(), String> {
            Ok(())
        }

        pub fn stop_all(&self) -> Result<(), String> {
            Ok(())
        }

        pub fn gain(&self) -> f32 {
            1.0
        }

        pub fn set_gain(&self, _g: f32) {}

        pub fn evict_idle(&self) -> usize {
            0
        }

        pub fn load_from_file(&self, _input: &AudioInput) -> Result<AudioLoadResult, String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn load_from_samples(&self, _samples: Vec<f32>, _sample_rate: u32) -> Result<AudioLoadResult, String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn play(&self, _id: u32) -> Result<u64, String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn pause(&self, _id: u32) -> Result<u64, String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn seek(&self, _id: u32, _position_ms: u64) -> Result<(), String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn set_volume(&self, _id: u32, _volume: f32) -> Result<(), String> {
            Ok(())
        }

        pub fn play_oneshot(&self, _samples: Vec<f32>, _sample_rate: u32) -> Result<(), String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn get_position(&self, _id: u32) -> Result<u64, String> {
            Err(super::UNAVAILABLE.into())
        }
    }

    pub fn probe_duration(_input: &AudioInput) -> Result<u64, String> {
        Err(super::UNAVAILABLE.into())
    }
}

pub mod voice {
    pub use super::audio_engine::AudioLoadResult;

    pub struct PendingRecording {
        pub samples: Vec<i16>,
        pub source_id: u32,
    }

    pub struct AudioRecorder;

    static RECORDER: AudioRecorder = AudioRecorder;

    impl AudioRecorder {
        pub fn global() -> &'static AudioRecorder {
            &RECORDER
        }

        pub fn start(&self) -> Result<(), String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn cancel(&self) {}

        pub fn stop(&self) -> Result<AudioLoadResult, String> {
            Err(super::UNAVAILABLE.into())
        }

        pub fn take_pending(&self) -> Option<PendingRecording> {
            None
        }

        pub fn pending_for_whisper(&self) -> Result<Vec<f32>, String> {
            Err(super::UNAVAILABLE.into())
        }
    }
}

pub mod mic_access {
    pub const DENIED: &str = "MIC_DENIED";

    pub async fn ask() -> bool {
        false
    }

    pub async fn require() -> Result<(), String> {
        Err(DENIED.into())
    }

    pub fn open_settings() -> Result<(), String> {
        Err(super::UNAVAILABLE.into())
    }
}

pub mod audio_devices {
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
    pub struct DevicePrefs {
        pub input: Option<String>,
        pub output: Option<String>,
    }

    #[derive(Serialize, Clone, Debug, Default)]
    pub struct DeviceList {
        pub inputs: Vec<String>,
        pub outputs: Vec<String>,
        pub default_input: String,
        pub default_output: String,
        pub prefs: DevicePrefs,
    }

    pub fn prefs() -> DevicePrefs {
        DevicePrefs::default()
    }

    pub fn load() -> DevicePrefs {
        DevicePrefs::default()
    }

    pub fn set(_p: DevicePrefs) -> Result<(), String> {
        Ok(())
    }

    pub fn list() -> DeviceList {
        DeviceList::default()
    }
}

pub mod players {
    pub async fn player_url(_provider: String, _id: String, _start: Option<u32>) -> Result<String, String> {
        Err(super::UNAVAILABLE.into())
    }
}

pub mod calls {
    pub mod link {
        use std::sync::Mutex;
        use tokio::sync::mpsc;
        pub use vector_core::calls::platform::LinkConn;

        static TAKER: Mutex<Option<mpsc::Sender<LinkConn>>> = Mutex::new(None);

        pub fn set_taker(taker: Option<mpsc::Sender<LinkConn>>) {
            *TAKER.lock().unwrap_or_else(|e| e.into_inner()) = taker;
        }

        pub fn connect(conn: LinkConn) -> bool {
            let taker = TAKER.lock().unwrap_or_else(|e| e.into_inner()).clone();
            taker.is_some_and(|t| t.try_send(conn).is_ok())
        }
    }

    pub mod session {
        pub fn set_video_caps(_caps: Vec<String>, _decode: Vec<String>) {}
    }
}

/// Notifications through the browser: the service worker's where the page has one (an iOS Home
/// Screen app has no `Notification` constructor), else the page's own. Tagged by chat, so a
/// newer message from it replaces the older where the browser replaces by tag.
pub mod native_notify {
    use std::cell::RefCell;

    use wasm_bindgen::prelude::*;

    use crate::notification_data::NotificationData;

    #[wasm_bindgen(inline_js = r#"
const shown = new Map();
let clicked = null;
async function reg() {
    try { return await navigator.serviceWorker?.getRegistration(); } catch { return null; }
}
export function set_clicked(f) { clicked = f; }
export async function present(title, body, tag, chat, message, sender) {
    if (typeof Notification !== 'function' && !navigator.serviceWorker) return;
    if (globalThis.Notification?.permission !== 'granted') return;
    const data = { chat, message, sender };
    const r = await reg();
    if (r) {
        await r.showNotification(title, { body, tag, data, icon: '/icon-192.png' });
        return;
    }
    const n = new Notification(title, { body, tag, data, icon: '/icon-192.png' });
    n.onclick = () => { focus(); n.close(); clicked?.(chat, message); };
    shown.set(n, data);
    n.onclose = () => shown.delete(n);
}
// Closes what matches `key` in `field` ('chat', 'message', 'sender'), or everything for null.
export async function close(field, key) {
    const hit = (d) => field === null || d?.[field] === key;
    for (const [n, d] of shown) if (hit(d)) { n.close(); shown.delete(n); }
    const r = await reg();
    for (const n of (await r?.getNotifications().catch(() => [])) ?? []) if (hit(n.data)) n.close();
}
"#)]
    extern "C" {
        fn set_clicked(f: &Closure<dyn Fn(String, Option<String>)>);
        async fn present(title: &str, body: &str, tag: &str, chat: Option<String>, message: Option<String>, sender: Option<String>);
        async fn close(field: Option<String>, key: &str);
    }

    thread_local! {
        static CLICK: RefCell<Option<Closure<dyn Fn(String, Option<String>)>>> = const { RefCell::new(None) };
    }

    pub fn init<T>(_: &T) {
        CLICK.with(|c| {
            let f = Closure::<dyn Fn(String, Option<String>)>::new(|chat: String, message: Option<String>| {
                if let Some(h) = crate::notify_host::get() {
                    (h.open)(chat, message, None);
                }
            });
            set_clicked(&f);
            *c.borrow_mut() = Some(f);
        });
    }

    pub fn show(data: &NotificationData) -> Result<(), String> {
        let (title, body) = (data.title.clone(), data.body.clone());
        let tag = data.chat_id.clone().unwrap_or_else(|| "vector".into());
        let (chat, message, sender) = (data.chat_id.clone(), data.message_id.clone(), data.sender_npub.clone());
        wasm_bindgen_futures::spawn_local(async move { present(&title, &body, &tag, chat, message, sender).await });
        Ok(())
    }

    fn close_where(field: Option<&str>, key: &str) {
        let (field, key) = (field.map(str::to_string), key.to_string());
        wasm_bindgen_futures::spawn_local(async move { close(field, &key).await });
    }

    pub fn remove_chat(chat_id: &str) {
        close_where(Some("chat"), chat_id);
    }

    pub fn remove_message(message_id: &str) {
        close_where(Some("message"), message_id);
    }

    pub fn remove_sender(npub: &str) {
        close_where(Some("sender"), npub);
    }

    /// One account is on screen at a time: its going takes every notification with it.
    pub fn remove_account(_npub: &str) {
        close_where(None, "");
    }

    /// No reply field on a browser's notification.
    pub fn flush_pending_reply() {}
}

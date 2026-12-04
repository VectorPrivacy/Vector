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

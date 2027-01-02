//! Unified audio engine — persistent cpal output stream with multi-source mixing,
//! streaming decode, and precomputed FFT waveform data.
//!
//! Architecture:
//! - One cpal output stream, opened by the first sound and paused while silent
//! - Mixer callback sums all active sources per buffer with on-the-fly rate conversion
//! - Sources: voice message playback + notification oneshots (desktop)
//! - Non-WAV files stream-decode in background (playback starts immediately)
//! - Files past STREAM_MIN_SECS play from a window around the playhead instead
//! - FFT waveform sent via Tauri event: built during the decode, or by its own pass
//!   for a windowed file

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, OnceLock};

use crate::audio_io;
use serde::Serialize;
use tauri::Emitter;

use crate::TAURI_APP;

/// Where a decoder reads: a file, or media this account holds in memory.
#[derive(Clone)]
pub enum AudioInput {
    File(std::path::PathBuf),
    Held(Arc<dyn vector_core::media::MediaSource>),
}

impl AudioInput {
    /// A file path, or the `vmedia:` ref of audio this account holds.
    pub fn resolve(path_or_ref: &str) -> Result<Self, String> {
        use vector_core::media::MediaRef;
        match MediaRef::parse(path_or_ref) {
            Some(MediaRef::Held(hash)) => vector_core::media::open(&hash).map(AudioInput::Held),
            Some(MediaRef::File(path)) => {
                let path = std::path::PathBuf::from(path);
                path.exists().then_some(AudioInput::File(path))
            }
            None => None,
        }
        .ok_or_else(|| "Audio file not found".to_string())
    }

    pub fn open(&self) -> Result<Box<dyn symphonia::core::io::MediaSource>, String> {
        match self {
            AudioInput::File(path) => Ok(Box::new(std::fs::File::open(path).map_err(|e| format!("open: {}", e))?)),
            AudioInput::Held(src) => Ok(Box::new(HeldAudio(vector_core::media::reader(src.clone())))),
        }
    }

    /// Its bytes are still on the network.
    pub fn is_remote(&self) -> bool {
        matches!(self, AudioInput::Held(src) if src.remote())
    }

    pub fn read_all(&self) -> Result<Vec<u8>, String> {
        use std::io::Read;
        let mut bytes = Vec::new();
        self.open()?.read_to_end(&mut bytes).map_err(|e| format!("Failed to read audio file: {}", e))?;
        Ok(bytes)
    }

    /// The lowercase extension a file has, or the one a held entry's type implies.
    pub fn extension(&self) -> Option<String> {
        match self {
            AudioInput::File(path) => path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase),
            AudioInput::Held(src) => Some(vector_core::crypto::extension_from_mime(src.mime())).filter(|e| !e.is_empty()),
        }
    }

    fn hint(&self) -> symphonia::core::probe::Hint {
        let mut hint = symphonia::core::probe::Hint::new();
        if let Some(ext) = self.extension() {
            hint.with_extension(&ext);
        }
        if let AudioInput::Held(src) = self {
            hint.mime_type(src.mime());
        }
        hint
    }
}

struct HeldAudio(vector_core::media::Reader);

impl std::io::Read for HeldAudio {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        std::io::Read::read(&mut self.0, buf)
    }
}

impl std::io::Seek for HeldAudio {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        std::io::Seek::seek(&mut self.0, to)
    }
}

impl symphonia::core::io::MediaSource for HeldAudio {
    fn is_seekable(&self) -> bool {
        true
    }

    fn byte_len(&self) -> Option<u64> {
        Some(self.0.len())
    }
}

// ============================================================================
// Constants
// ============================================================================

/// FFT window size (matches current fftSize = 256 in JS)
const FFT_WINDOW_SIZE: usize = 256;
/// Number of output frequency bins per frame
const WAVEFORM_BINS: usize = 64;
/// Frames per second for waveform data
const WAVEFORM_FPS: u32 = 30;
/// Temporal smoothing factor (matches current smoothingTimeConstant = 0.85)
const SMOOTHING_FACTOR: f32 = 0.85;
/// Maximum number of decoded sources kept in memory
const MAX_LOADED_SOURCES: usize = 5;
/// A stopped source is let go after this long; a later play reloads it from disk.
const IDLE_SOURCE_TTL: std::time::Duration = std::time::Duration::from_secs(60);
/// Crossfade length after seek (samples at device rate). ~10ms at 48kHz — old audio
/// fades out while new audio fades in, eliminating clicks from sample discontinuities.
const CROSSFADE_SAMPLES: u32 = 480;
/// Number of decoded samples to accumulate before flushing to the source (streaming decode)
const DECODE_BATCH_SIZE: usize = 16384;
/// Files at least this long split their decode across parallel segment workers.
const PARALLEL_MIN_SECS: u64 = 30;
/// Head span decoded first with progressive flushes so playback starts within
/// milliseconds; the tail decodes in parallel behind it.
const PARALLEL_HEAD_SECS: u64 = 12;
/// Seek-back margin before each segment. The discarded run-in re-primes the
/// codec's inter-frame state (MP3 bit reservoir, IMDCT overlap-add) so kept
/// samples match a straight-through decode.
const SEGMENT_WARMUP_SECS: f64 = 0.3;
/// Cap on parallel segment workers (plus the head decode on the coordinator).
const MAX_DECODE_WORKERS: usize = 6;
/// Files at least this long play from a window around the playhead instead of being
/// decoded whole: a four-minute song would otherwise hold 90 MB (an album a gigabyte), and a
/// seek deep into it would wait for everything before.
const STREAM_MIN_SECS: u64 = 90;
/// How far ahead of the playhead a window keeps decoded.
const WINDOW_AHEAD_SECS: u64 = 20;
/// How much already-played audio a window keeps, for a short seek back.
const WINDOW_BEHIND_SECS: u64 = 4;
/// Played audio is let go once this much has built up behind the playhead.
const WINDOW_TRIM_SECS: u64 = 12;


// ============================================================================
// Global singleton
// ============================================================================

static ENGINE: OnceLock<AudioEngine> = OnceLock::new();

/// The most frames one output callback has asked for since its stream opened.
static OUTPUT_STRIDE: AtomicU32 = AtomicU32::new(0);
/// Whether the stream's first callback, which fills the device's whole buffer, has passed.
static OUTPUT_PRIMED: AtomicBool = AtomicBool::new(false);

/// How much a live source must hold to answer the next callback whole (frames at the device rate).
pub fn output_stride() -> u32 {
    OUTPUT_STRIDE.load(Ordering::Relaxed)
}

// ============================================================================
// Types
// ============================================================================

pub struct AudioEngine {
    shared: Arc<SharedState>,
    /// The output stream, opened by the first thing that plays and replaced when the
    /// device changes. Touched only by the device watchdog thread.
    stream: std::sync::Mutex<Option<audio_io::Stream>>,
    /// Names of the default devices the streams were opened on, for the watchdog.
    output_name: std::sync::Mutex<String>,
    input_name: std::sync::Mutex<String>,
    /// Told when either device changes, after the output is rebuilt.
    device_listeners: std::sync::Mutex<Vec<Box<dyn Fn() + Send + Sync>>>,
    /// The watchdog sleeps on this; a dying stream wakes it at once.
    wake: (std::sync::Mutex<bool>, std::sync::Condvar),
    /// Bumped whenever the input device changes, for capture loops to notice.
    input_generation: AtomicU64,
    /// The microphone is followed only once something has opened it: asking which one it is
    /// counts as using it on macOS, whose permission prompt would otherwise greet the login screen.
    input_watched: std::sync::atomic::AtomicBool,
    /// The output is paused while nothing plays: a running stream keeps the audio thread
    /// mixing silence and the system's audio engine awake. The watchdog owns both flips.
    output_paused: std::sync::atomic::AtomicBool,
    /// Asked by anything about to play.
    resume_wanted: std::sync::atomic::AtomicBool,
    /// The watchdog's thread, the one that may open the output itself.
    watchdog: OnceLock<std::thread::ThreadId>,
    /// Bumped by every open attempt, so a waiter hears a failure as fast as a success.
    open_attempts: AtomicU64,
    open_failed_at: std::sync::Mutex<Option<std::time::Instant>>,
    /// Bumped by every resume however it ends, for `device_sample_rate` to wait on.
    resumes: AtomicU64,
    remeasure: AtomicBool,
}

/// Seconds of nothing to play before the output pauses.
const IDLE_PAUSE_SECS: u32 = 5;

/// After a failed open, plays fail at once for this long instead of each retrying.
const OPEN_RETRY: std::time::Duration = std::time::Duration::from_secs(2);
const NO_OUTPUT: &str = "No audio output device could be opened";

/// What a resume does with the held stream.
#[derive(Debug, PartialEq, Eq)]
enum Resume {
    Play,
    Reopen,
}

/// Reopen when nothing is held or the device in use now is another one; an empty name is
/// a failed lookup, not a move.
fn resume_plan(opened: bool, held: &str, resolved: &str) -> Resume {
    if !opened || (!resolved.is_empty() && resolved != held) {
        Resume::Reopen
    } else {
        Resume::Play
    }
}

// SAFETY: cpal::Stream stores a boxed callback that is !Send+!Sync. The stream
// is only ever created, replaced or dropped from the watchdog thread,
// never concurrently; the mixer callback runs on cpal's audio thread using only
// the Arc<SharedState> (which is Send+Sync). All other methods operate on SharedState.
unsafe impl Send for AudioEngine {}
unsafe impl Sync for AudioEngine {}

/// A live call on the mixer: `play` is what the call wants heard. A shared screen's sound is
/// a second source with its own volume, and `share_tap` is what the speaker actually gets
/// (everything mixed, as mono) for the canceller that keeps our own output out of the
/// sound we capture from the screen.
pub struct LiveLink {
    /// Interleaved stereo at the device rate. Pushed and popped in whole frames only: one
    /// odd sample would swap the sides from there on.
    pub play: crate::calls::ring::SpscRing,
    /// Listener-side volume for the call, as f32 bits; 1.0 is unity.
    pub gain: AtomicU32,
    /// Interleaved stereo at the device rate.
    pub share_play: crate::calls::ring::SpscRing,
    pub share_tap: crate::calls::ring::SpscRing,
    pub share_gain: AtomicU32,
}

impl LiveLink {
    pub fn gain(&self) -> f32 {
        f32::from_bits(self.gain.load(Ordering::Relaxed))
    }
    pub fn set_gain(&self, g: f32) {
        self.gain.store(g.clamp(0.0, 4.0).to_bits(), Ordering::Relaxed);
    }
    pub fn share_gain(&self) -> f32 {
        f32::from_bits(self.share_gain.load(Ordering::Relaxed))
    }
    pub fn set_share_gain(&self, g: f32) {
        self.share_gain.store(g.clamp(0.0, 4.0).to_bits(), Ordering::Relaxed);
    }
}

struct SharedState {
    sources: std::sync::Mutex<HashMap<u32, AudioSource>>,
    /// Every call sounding now: a call and a game's voice run side by side.
    live: std::sync::RwLock<Vec<Arc<LiveLink>>>,
    /// The microphone's echo reference: everything the speaker gets, as mono.
    reference: std::sync::RwLock<Option<Arc<crate::calls::ring::SpscRing>>>,
    /// The current output device's rate; sources keep their ratio against it.
    device_sample_rate: AtomicU32,
    next_id: AtomicU32,
    /// Channel for deferring audio_ended events off the real-time audio thread
    ended_tx: mpsc::Sender<u32>,
}

struct AudioSource {
    #[allow(dead_code)]
    id: u32,
    samples: Vec<f32>,           // decoded samples at source_sample_rate; interleaved when src_channels == 2
    src_channels: usize,         // 1 (voice/oneshots) or 2 (music keeps its stereo field)
    source_sample_rate: u32,     // native sample rate of the audio
    rate_ratio: f64,             // source_sample_rate / device_sample_rate
    position: f64,               // current position in source FRAMES (fractional for interpolation)
    playing: bool,
    volume: f32,                 // 0.0–1.0
    duration_ms: u64,            // estimated until decode completes, then actual
    oneshot: bool,               // notification sounds — auto-remove on finish
    crossfade: Option<Crossfade>,
    decode_complete: bool,       // true when all samples have been decoded (a window: up to the file's end)
    /// The file frame `samples` starts at: 0 for a whole decode, the window's start otherwise.
    base_frame: u64,
    /// A streamed file's decoder, which a seek outside the window redirects.
    stream: Option<Arc<StreamCtl>>,
    /// Bumped by each redirect, so a batch decoded for the old place is never added.
    window_gen: u64,
    /// Where a redirect sent the window, until its decoder takes it (with the generation,
    /// in one critical section, so a later redirect is never mistaken for this one).
    pending_seek: Option<u64>,
    /// When the maintenance sweep first saw it stopped; cleared by any play or seek.
    idle_since: Option<std::time::Instant>,
}

/// How the engine redirects a streamed file's decoder.
struct StreamCtl {
    /// A hint that a redirect is waiting, so a batch for the old place is abandoned early.
    /// The redirect itself lives on the source, under its lock.
    redirected: std::sync::atomic::AtomicBool,
    wake: (std::sync::Mutex<bool>, std::sync::Condvar),
}

impl StreamCtl {
    fn nudge(&self) {
        let (lock, cv) = &self.wake;
        *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
        cv.notify_all();
    }
    fn wait(&self, dur: std::time::Duration) {
        let (lock, cv) = &self.wake;
        let mut woken = lock.lock().unwrap_or_else(|e| e.into_inner());
        if !*woken {
            woken = cv.wait_timeout(woken, dur).map(|(g, _)| g).unwrap_or_else(|e| e.into_inner().0);
        }
        *woken = false;
    }
}

/// Active crossfade state: blends old position out while new position fades in
struct Crossfade {
    old_position: f64,   // playback position before seek (in source frames, fractional)
    remaining: u32,      // device-rate samples left in crossfade
}

/// Result returned from audio_load to frontend.
/// Waveform data arrives separately via `audio_waveform` event (computed in background).
#[derive(Serialize, Clone)]
pub struct AudioLoadResult {
    pub id: u32,
    pub duration_ms: u64,
    pub waveform_fps: u8,
    pub bins: u8,
}

/// Event payload emitted when a source finishes playing
#[derive(Serialize, Clone)]
struct AudioEndedPayload {
    id: u32,
}

/// Event payload emitted when waveform precomputation completes
#[derive(Serialize, Clone)]
struct AudioWaveformPayload {
    id: u32,
    /// Base64 of `bins` bytes per frame: a number array is several times larger as JSON.
    waveform: String,
    waveform_fps: f32,
    bins: u8,
}

/// At most this many frames reach the webview (20 minutes at 30 fps): past it frames are
/// pooled, keeping each group's peak, and the rate drops to match. Android's IPC is JSON.
const MAX_WAVEFORM_FRAMES: usize = 36_000;

impl AudioWaveformPayload {
    fn new(id: u32, waveform: Vec<u8>) -> Self {
        let frames = waveform.len() / WAVEFORM_BINS;
        let (data, fps) = if frames > MAX_WAVEFORM_FRAMES {
            let factor = frames.div_ceil(MAX_WAVEFORM_FRAMES);
            let mut pooled = Vec::with_capacity(frames.div_ceil(factor) * WAVEFORM_BINS);
            for group in (0..frames).step_by(factor) {
                let end = (group + factor).min(frames);
                for bin in 0..WAVEFORM_BINS {
                    pooled.push((group..end).map(|f| waveform[f * WAVEFORM_BINS + bin]).max().unwrap_or(0));
                }
            }
            (pooled, WAVEFORM_FPS as f32 / factor as f32)
        } else {
            (waveform, WAVEFORM_FPS as f32)
        };
        AudioWaveformPayload { id, waveform: vector_core::simd::base64::STANDARD.encode_to_string(&data), waveform_fps: fps, bins: WAVEFORM_BINS as u8 }
    }
}

/// Event payload emitted when actual duration is known after streaming decode completes
#[derive(Serialize, Clone)]
struct AudioDurationPayload {
    id: u32,
    duration_ms: u64,
}

// ============================================================================
// Precomputed Hann window (computed once per process)
// ============================================================================

static HANN_WINDOW: OnceLock<Vec<f32>> = OnceLock::new();

fn get_hann_window() -> &'static Vec<f32> {
    HANN_WINDOW.get_or_init(|| {
        (0..FFT_WINDOW_SIZE)
            .map(|i| {
                0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (FFT_WINDOW_SIZE - 1) as f32).cos())
            })
            .collect()
    })
}

// ============================================================================
// Implementation
// ============================================================================

impl AudioEngine {
    /// Initialize the audio engine. Call once during app setup: no device is opened until
    /// something plays, so a session that never sounds never loads the system's audio stack.
    pub fn init() {
        if ENGINE.get().is_some() {
            return; // Already initialized
        }

        match Self::create() {
            Ok(engine) => {
                let _ = ENGINE.set(engine);
                if let Some(engine) = ENGINE.get() {
                    engine.start_device_watchdog();
                }
                println!("[AudioEngine] Initialized successfully");
            }
            Err(e) => {
                eprintln!("[AudioEngine] Failed to initialize: {}", e);
            }
        }
    }

    /// Get reference to the global engine singleton
    pub fn get() -> Result<&'static AudioEngine, String> {
        ENGINE.get().ok_or_else(|| "Audio engine not initialized".to_string())
    }

    /// Opens the mixer's output stream on the resolved output device.
    fn open_output(shared: &Arc<SharedState>) -> Result<(audio_io::Stream, u32, String), String> {
        let output = audio_io::output()?;
        let (rate, channels, name) = (output.rate, output.channels as usize, output.name.clone());

        let shared_for_callback = Arc::clone(shared);
        OUTPUT_STRIDE.store(0, Ordering::Relaxed);
        OUTPUT_PRIMED.store(false, Ordering::Relaxed);

        let call = shared.live.read().is_ok_and(|l| !l.is_empty());
        let latency = if call { audio_io::Latency::Call } else { audio_io::Latency::Media };
        let stream = output.buffered(latency).start(
            move |out| mixer_callback(out, &shared_for_callback, channels),
            |err| {
                // The device went away under us: reopen now, not at the next poll.
                eprintln!("[AudioEngine] Stream error: {}", err);
                AudioEngine::kick();
            },
        )?;
        Ok((stream, rate, name))
    }

    /// Wakes the watchdog: a stream reported its device gone, or a preference changed.
    pub fn kick() {
        if let Some(engine) = ENGINE.get() {
            let (lock, cv) = &engine.wake;
            *lock.lock().unwrap_or_else(|e| e.into_inner()) = true;
            cv.notify_all();
        }
    }

    pub fn input_generation() -> u64 {
        ENGINE.get().map_or(0, |e| e.input_generation.load(Ordering::Relaxed))
    }

    /// A microphone stream opened: from here on the watchdog follows input changes too.
    pub fn input_opened() {
        let Some(engine) = ENGINE.get() else { return };
        if !engine.input_watched.swap(true, Ordering::Relaxed) {
            *engine.input_name.lock().unwrap_or_else(|e| e.into_inner()) = crate::audio_devices::resolved_input_name();
            // A watchdog parked on silence starts following the microphone now.
            let (lock, cv) = &engine.wake;
            drop(lock.lock().unwrap_or_else(|e| e.into_inner()));
            cv.notify_all();
        }
    }

    fn create() -> Result<Self, String> {
        // cpal's AAudio host reads device params through `ndk_context`, which
        // panics unregistered (service-only process, or pre-registration) — and a
        // panic here can abort. Refuse with an error instead.
        #[cfg(target_os = "android")]
        if !crate::android::utils::context_registered() {
            return Err("Audio unavailable: Android context not registered".to_string());
        }

        // Channel for deferring audio_ended events off the cpal real-time thread
        let (ended_tx, ended_rx) = mpsc::channel::<u32>();

        // Background thread emits Tauri events (avoids allocations on the audio thread)
        std::thread::Builder::new()
            .name("audio-events".into())
            .spawn(move || {
                while let Ok(id) = ended_rx.recv() {
                    if let Some(app) = TAURI_APP.get() {
                        let _ = app.emit("audio_ended", AudioEndedPayload { id });
                    }
                }
            })
            .ok();

        let shared = Arc::new(SharedState {
            sources: std::sync::Mutex::new(HashMap::new()),
            live: std::sync::RwLock::new(Vec::new()),
            reference: std::sync::RwLock::new(None),
            device_sample_rate: AtomicU32::new(0),
            next_id: AtomicU32::new(1),
            ended_tx,
        });

        Ok(AudioEngine {
            shared,
            stream: std::sync::Mutex::new(None),
            output_name: std::sync::Mutex::new(String::new()),
            input_name: std::sync::Mutex::new(String::new()),
            device_listeners: std::sync::Mutex::new(Vec::new()),
            wake: (std::sync::Mutex::new(false), std::sync::Condvar::new()),
            input_generation: AtomicU64::new(0),
            input_watched: std::sync::atomic::AtomicBool::new(false),
            output_paused: std::sync::atomic::AtomicBool::new(true),
            resume_wanted: std::sync::atomic::AtomicBool::new(false),
            watchdog: OnceLock::new(),
            open_attempts: AtomicU64::new(0),
            open_failed_at: std::sync::Mutex::new(None),
            resumes: AtomicU64::new(0),
            remeasure: AtomicBool::new(false),
        })
    }

    /// The device's rate, opening the output first if nothing has played yet. The watchdog
    /// opens it, as it does every touch of the stream; the caller waits the ~20 ms that takes.
    fn ensure_output(&self) -> Result<u32, String> {
        let rate = self.shared.device_sample_rate.load(Ordering::Acquire);
        if rate != 0 {
            return Ok(rate);
        }
        if self.watchdog.get() == Some(&std::thread::current().id()) {
            self.rebuild_output()?;
            return Ok(self.shared.device_sample_rate.load(Ordering::Acquire));
        }
        // A burst of sounds with no device fails at once rather than waiting out each attempt.
        if self.open_failed_at.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|t| t.elapsed() < OPEN_RETRY) {
            return Err(NO_OUTPUT.to_string());
        }
        let (lock, cv) = &self.wake;
        let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let attempts = self.open_attempts.load(Ordering::Acquire);
        self.resume_wanted.store(true, Ordering::Release);
        cv.notify_all();
        // Until an attempt lands either way: a waking Bluetooth sink may take seconds.
        let _ = cv
            .wait_timeout_while(guard, std::time::Duration::from_secs(8), |_| {
                self.shared.device_sample_rate.load(Ordering::Acquire) == 0
                    && self.open_attempts.load(Ordering::Acquire) == attempts
            })
            .unwrap_or_else(|e| e.into_inner());
        match self.shared.device_sample_rate.load(Ordering::Acquire) {
            0 => Err(NO_OUTPUT.to_string()),
            rate => Ok(rate),
        }
    }

    /// Watches the resolved devices: the OS does not tell cpal when the user picks
    /// another output or microphone, and a stream opened on the old one plays to
    /// nothing. While anything plays (or a microphone is open) it polls every second;
    /// while silent it sleeps until a play, a kick or a microphone wakes it, and a
    /// resume checks the device before playing. A stream that dies, or a preference
    /// change, wakes it at once; on a change the output is reopened and the listeners told.
    fn start_device_watchdog(&'static self) {
        // The listeners spawn tasks, and a plain thread carries no runtime.
        let rt = tauri::async_runtime::handle();
        std::thread::Builder::new()
            .name("audio-devices".into())
            .spawn(move || {
                let _ = self.watchdog.set(std::thread::current().id());
                let _rt = rt.inner().enter();
                let mut silent_secs = 0u32;
                loop {
                    let kicked = {
                        let (lock, cv) = &self.wake;
                        let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
                        let idle = self.idle();
                        let waiting = |k: &mut bool| {
                            !*k && !self.resume_wanted.load(Ordering::Acquire) && (!idle || self.idle())
                        };
                        let mut guard = if idle {
                            cv.wait_while(guard, waiting).unwrap_or_else(|e| e.into_inner())
                        } else {
                            cv.wait_timeout_while(guard, std::time::Duration::from_secs(1), waiting)
                                .unwrap_or_else(|e| e.into_inner())
                                .0
                        };
                        std::mem::replace(&mut *guard, false)
                    };
                    self.follow_silence(&mut silent_secs);
                    if self.idle() {
                        if kicked {
                            // A dying stream or a preference change: whatever is held may be
                            // dead, so the next play opens afresh on the device in use then.
                            drop(self.stream.lock().unwrap_or_else(|e| e.into_inner()).take());
                            if let Some(app) = TAURI_APP.get() {
                                let _ = app.emit("audio_devices_changed", ());
                            }
                        }
                        continue;
                    }
                    let output_now = crate::audio_devices::resolved_output_name();
                    let input_now = if self.input_watched.load(Ordering::Relaxed) {
                        crate::audio_devices::resolved_input_name()
                    } else {
                        String::new()
                    };
                    // Nothing held is nothing to move: the first play resolves the device itself.
                    let opened = self.stream.lock().unwrap_or_else(|e| e.into_inner()).is_some();
                    let output_changed = opened && {
                        let mut held = self.output_name.lock().unwrap_or_else(|e| e.into_inner());
                        if *held != output_now && !output_now.is_empty() {
                            *held = output_now.clone();
                            true
                        } else {
                            false
                        }
                    };
                    let input_changed = {
                        let mut held = self.input_name.lock().unwrap_or_else(|e| e.into_inner());
                        if *held != input_now && !input_now.is_empty() {
                            *held = input_now.clone();
                            true
                        } else {
                            false
                        }
                    };
                    // A kick with no visible change still means a stream died: reopen anyway.
                    if (output_changed || kicked) && opened {
                        if let Err(e) = self.rebuild_output() {
                            eprintln!("[AudioEngine] Could not open the output device: {e}");
                        }
                    }
                    if input_changed || kicked {
                        self.input_generation.fetch_add(1, Ordering::Relaxed);
                        println!("[AudioEngine] Input on {input_now}");
                    }
                    if output_changed || input_changed || kicked {
                        self.notify_device_change();
                    }
                }
            })
            .ok();
    }

    /// Nothing playing and no microphone to follow: the watchdog has nothing to poll.
    fn idle(&self) -> bool {
        self.output_paused.load(Ordering::Acquire) && !self.input_watched.load(Ordering::Relaxed)
    }

    /// Tells the device listeners (a call restarting its audio) and the UI.
    fn notify_device_change(&self) {
        for f in self.device_listeners.lock().unwrap_or_else(|e| e.into_inner()).iter() {
            // A panicking listener must not take the watchdog with it:
            // the thread dying ends device following for the process.
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).is_err() {
                eprintln!("[AudioEngine] A device listener panicked");
            }
        }
        if let Some(app) = TAURI_APP.get() {
            let _ = app.emit("audio_devices_changed", ());
        }
    }

    /// Pause the output once nothing has played for a while; play it again the moment
    /// something wants it. Watchdog thread only, as every other touch of the stream is.
    fn follow_silence(&self, silent_secs: &mut u32) {
        let wanted = self.resume_wanted.swap(false, Ordering::AcqRel);
        {
            // A failed stream is dead weight: the next sound opens afresh.
            let mut held = self.stream.lock().unwrap_or_else(|e| e.into_inner());
            if held.as_ref().is_some_and(audio_io::Stream::lost) {
                drop(held.take());
                self.output_paused.store(true, Ordering::Release);
            }
        }
        let call = self.shared.live.read().map_or(true, |l| !l.is_empty());
        let audible = call || self.shared.sources.lock().map_or(true, |s| s.values().any(|src| src.playing));
        self.tune_output(call);
        let paused = self.output_paused.load(Ordering::Acquire);
        if wanted || audible {
            *silent_secs = 0;
            if paused {
                self.resume();
            }
            return;
        }
        if paused {
            return;
        }
        *silent_secs += 1;
        if *silent_secs >= IDLE_PAUSE_SECS {
            let mut held = self.stream.lock().unwrap_or_else(|e| e.into_inner());
            if held.as_ref().is_some_and(audio_io::Stream::holds_card) {
                drop(held.take());
                self.output_paused.store(true, Ordering::Release);
            } else if held.as_ref().is_some_and(|s| s.pause().is_ok()) {
                self.output_paused.store(true, Ordering::Release);
            }
        }
    }

    /// Lets the stream's buffer follow what plays. The callback that refills after a gap is
    /// far larger than the usual one, so the stride is measured again a look later.
    fn tune_output(&self, call: bool) {
        if self.output_paused.load(Ordering::Acquire) {
            return;
        }
        let held = self.stream.lock().unwrap_or_else(|e| e.into_inner());
        let Some(stream) = held.as_ref() else { return };
        if self.remeasure.swap(false, Ordering::Relaxed) {
            OUTPUT_STRIDE.store(0, Ordering::Relaxed);
        }
        if stream.tune(call) {
            self.remeasure.store(true, Ordering::Relaxed);
        }
    }

    /// Plays the paused output, or opens one on the device in use now when nothing is
    /// held or the device moved while nothing polled.
    fn resume(&self) {
        self.resume_inner();
        self.resumes.fetch_add(1, Ordering::Release);
        drop(self.wake.0.lock().unwrap_or_else(|e| e.into_inner()));
        self.wake.1.notify_all();
    }

    fn resume_inner(&self) {
        let opened = self.stream.lock().unwrap_or_else(|e| e.into_inner()).is_some();
        let held = self.output_name.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let play_held = || {
            let guard = self.stream.lock().unwrap_or_else(|e| e.into_inner());
            // A resumed stream refills the device buffer like a fresh one.
            OUTPUT_PRIMED.store(false, Ordering::Relaxed);
            guard.as_ref().map(|s| s.play())
        };
        if resume_plan(opened, &held, &crate::audio_devices::resolved_output_name()) == Resume::Play {
            match play_held() {
                Some(Ok(())) => {
                    self.output_paused.store(false, Ordering::Release);
                    return;
                }
                // The held stream refuses (a disconnected AAudio stream must be reopened).
                Some(Err(e)) => eprintln!("[AudioEngine] Could not resume the output, reopening: {e}"),
                None => {}
            }
        }
        match self.rebuild_output() {
            Ok(true) => self.notify_device_change(),
            Ok(false) => {}
            Err(e) => {
                eprintln!("[AudioEngine] Could not open the output device: {e}");
                // A held stream on the old device beats silence.
                if opened && matches!(play_held(), Some(Ok(()))) {
                    self.output_paused.store(false, Ordering::Release);
                }
            }
        }
    }

    /// Something is about to play. Always signalled, even when the output looks live: a
    /// pause landing between this and the play would otherwise leave it asleep.
    fn want_output(&self) {
        let (lock, cv) = &self.wake;
        let _held = lock.lock().unwrap_or_else(|e| e.into_inner());
        self.resume_wanted.store(true, Ordering::Release);
        cv.notify_all();
    }

    /// Reopens the output on the current device and rebases every source's rate ratio on
    /// the new rate. `Ok(true)` when it moved from an earlier device or rate, which a call
    /// sized for the old one must hear about.
    fn rebuild_output(&self) -> Result<bool, String> {
        let result = Self::open_output(&self.shared).map(|(stream, rate, name)| {
            println!("[AudioEngine] Output on {name}");
            let old_rate = self.shared.device_sample_rate.load(Ordering::Acquire);
            let old_name = std::mem::replace(&mut *self.output_name.lock().unwrap_or_else(|e| e.into_inner()), name.clone());
            {
                let mut sources = self.shared.sources.lock().unwrap_or_else(|e| e.into_inner());
                for src in sources.values_mut() {
                    src.rate_ratio = src.source_sample_rate as f64 / rate as f64;
                }
                self.shared.device_sample_rate.store(rate, Ordering::Release);
            }
            drop(self.stream.lock().unwrap_or_else(|e| e.into_inner()).replace(stream));
            // A new stream starts playing; the silence count pauses it again if nothing does.
            self.output_paused.store(false, Ordering::Release);
            // Only desktop keeps a sample-rate cache to invalidate.
            #[cfg(desktop)]
            crate::audio::invalidate_device_sample_rate_cache();
            old_rate != 0 && (old_rate != rate || old_name != name)
        });
        *self.open_failed_at.lock().unwrap_or_else(|e| e.into_inner()) = result.is_err().then(std::time::Instant::now);
        // A caller in `ensure_output` waits on this for an attempt to land, either way.
        self.open_attempts.fetch_add(1, Ordering::Release);
        drop(self.wake.0.lock().unwrap_or_else(|e| e.into_inner()));
        self.wake.1.notify_all();
        result
    }

    /// Registers a callback for default device changes.
    pub fn on_device_change(&self, f: Box<dyn Fn() + Send + Sync>) {
        self.device_listeners.lock().unwrap_or_else(|e| e.into_inner()).push(f);
    }

    /// Sound a call through the mixer, beside any other.
    pub fn attach_live(&self, link: Arc<LiveLink>) {
        self.shared.live.write().unwrap_or_else(|e| e.into_inner()).push(link);
        self.want_output();
    }

    pub fn detach_live(&self, link: &Arc<LiveLink>) {
        self.shared.live.write().unwrap_or_else(|e| e.into_inner()).retain(|l| !Arc::ptr_eq(l, link));
    }

    /// Where the mixer copies what it plays, for the microphone's echo canceller.
    pub(crate) fn set_reference(&self, ring: Option<Arc<crate::calls::ring::SpscRing>>) {
        *self.shared.reference.write().unwrap_or_else(|e| e.into_inner()) = ring;
    }

    /// Load audio from file path. A short mono WAV (a voice note) uses instant decode; anything
    /// else stream-decodes in a background thread so playback can begin within milliseconds.
    pub fn load_from_file(&self, input: &AudioInput) -> Result<AudioLoadResult, String> {
        // Only such a WAV is read whole; every other decoder opens its own handle on the file.
        if !input.is_remote() && wav_header(input).is_some_and(|(ms, channels)| channels == 1 && ms < STREAM_MIN_SECS * 1000) {
            let file_bytes = input.read_all()?;
            if let Some((mono_samples, sample_rate)) = crate::audio::wav_fast_decode_for_engine(&file_bytes) {
                return self.load_from_samples(mono_samples, sample_rate);
            }
        }
        self.load_streaming(input)
    }

    /// Stream-decode a non-WAV audio file. Probes metadata synchronously (fast),
    /// creates an empty source, then spawns a background thread for packet-by-packet decode.
    fn load_streaming(&self, input: &AudioInput) -> Result<AudioLoadResult, String> {
        // Probe metadata from file (re-opens from disk, already in page cache — <1ms)
        let (sample_rate, channels, est_frames) = probe_audio_metadata(input)?;
        if sample_rate == 0 {
            return Err("Invalid sample rate".to_string());
        }

        let id = self.shared.next_id.fetch_add(1, Ordering::Relaxed);
        let duration_ms = if sample_rate > 0 { est_frames * 1000 / sample_rate as u64 } else { 0 };
        // Music keeps its stereo field; >2ch sources carry front L/R.
        let src_channels = channels.clamp(1, 2);

        self.evict_if_needed();

        // A remote file decoded whole would be downloaded whole, by every segment worker at once.
        if input.is_remote() || est_frames >= STREAM_MIN_SECS * sample_rate as u64 {
            return self.load_windowed(id, input, sample_rate, channels, src_channels, duration_ms);
        }

        let source = AudioSource {
            id,
            samples: Vec::with_capacity(est_frames as usize * src_channels),
            src_channels,
            source_sample_rate: sample_rate,
            rate_ratio: 1.0, // set by insert_source
            position: 0.0,
            playing: false,
            volume: 1.0,
            duration_ms,
            oneshot: false,
            crossfade: None,
            decode_complete: false,
            base_frame: 0,
            stream: None,
            window_gen: 0,
            pending_seek: None,
            idle_since: None,
        };

        self.insert_source(id, source)?;

        // Spawn background decode thread
        let shared = Arc::clone(&self.shared);
        let input = input.clone();
        std::thread::Builder::new()
            .name("audio-decode".into())
            .spawn(move || {
                stream_decode_worker(id, &input, sample_rate, est_frames, &shared);
            })
            .map_err(|e| format!("Failed to spawn decode thread: {}", e))?;

        Ok(AudioLoadResult {
            id,
            duration_ms,
            waveform_fps: WAVEFORM_FPS as u8,
            bins: WAVEFORM_BINS as u8,
        })
    }

    /// A long file plays from a window around the playhead: a decoder follows the playhead
    /// (and jumps with a seek), and a separate pass builds the waveform, keeping none of
    /// the audio it decodes.
    #[allow(clippy::too_many_arguments)]
    fn load_windowed(
        &self,
        id: u32,
        input: &AudioInput,
        sample_rate: u32,
        channels: usize,
        src_channels: usize,
        duration_ms: u64,
    ) -> Result<AudioLoadResult, String> {
        let ctl = Arc::new(StreamCtl {
            redirected: std::sync::atomic::AtomicBool::new(false),
            wake: (std::sync::Mutex::new(false), std::sync::Condvar::new()),
        });
        let source = AudioSource {
            id,
            samples: Vec::with_capacity(window_capacity(sample_rate, src_channels)),
            src_channels,
            source_sample_rate: sample_rate,
            rate_ratio: 1.0, // set by insert_source
            position: 0.0,
            playing: false,
            volume: 1.0,
            duration_ms,
            oneshot: false,
            crossfade: None,
            decode_complete: false,
            base_frame: 0,
            stream: Some(Arc::clone(&ctl)),
            window_gen: 0,
            pending_seek: None,
            idle_since: None,
        };
        self.insert_source(id, source)?;

        {
            let (input, shared) = (input.clone(), Arc::clone(&self.shared));
            std::thread::Builder::new()
                .name("audio-window".into())
                .spawn(move || window_decode_worker(id, &input, channels, sample_rate, ctl, &shared))
                .map_err(|e| format!("Failed to spawn window decoder: {}", e))?;
        }
        // A waveform reads the whole file: not worth downloading a streamed one for.
        if !input.is_remote() {
            let (input, shared) = (input.clone(), Arc::clone(&self.shared));
            let est_frames = duration_ms * sample_rate as u64 / 1000;
            std::thread::Builder::new()
                .name("audio-waveform".into())
                .spawn(move || waveform_pass(id, &input, sample_rate, est_frames, shared))
                .map_err(|e| format!("Failed to spawn waveform pass: {}", e))?;
        }
        Ok(AudioLoadResult { id, duration_ms, waveform_fps: WAVEFORM_FPS as u8, bins: WAVEFORM_BINS as u8 })
    }

    /// Load audio from pre-decoded f32 samples (already mono, at native sample rate).
    /// No resampling needed — mixer handles rate conversion on-the-fly.
    pub fn load_from_samples(&self, samples: Vec<f32>, sample_rate: u32) -> Result<AudioLoadResult, String> {
        self.load_from_samples_internal(samples, sample_rate)
    }

    /// Internal: create a fully-decoded source at the given sample rate.
    fn load_from_samples_internal(&self, samples: Vec<f32>, sample_rate: u32) -> Result<AudioLoadResult, String> {
        if samples.is_empty() {
            return Err("No audio data".to_string());
        }
        if sample_rate == 0 {
            return Err("Invalid sample rate".to_string());
        }

        let id = self.shared.next_id.fetch_add(1, Ordering::Relaxed);
        let duration_ms = (samples.len() as u64 * 1000) / sample_rate as u64;

        // Compute waveform in background — playback can start immediately
        let samples_for_fft = samples.clone();
        std::thread::Builder::new()
            .name("audio-fft".into())
            .spawn(move || {
                let waveform = precompute_fft_waveform(&samples_for_fft, sample_rate);
                if let Some(app) = TAURI_APP.get() {
                    let _ = app.emit("audio_waveform", AudioWaveformPayload::new(id, waveform));
                }
            })
            .ok();

        // Evict oldest paused sources if at capacity
        self.evict_if_needed();

        let source = AudioSource {
            id,
            samples,
            src_channels: 1,
            source_sample_rate: sample_rate,
            rate_ratio: 1.0, // set by insert_source
            position: 0.0,
            playing: false,
            volume: 1.0,
            duration_ms,
            oneshot: false,
            crossfade: None,
            decode_complete: true, // All samples already available
            base_frame: 0,
            stream: None,
            window_gen: 0,
            pending_seek: None,
            idle_since: None,
        };

        self.insert_source(id, source)?;

        Ok(AudioLoadResult {
            id,
            duration_ms,
            waveform_fps: WAVEFORM_FPS as u8,
            bins: WAVEFORM_BINS as u8,
        })
    }

    /// Start playback of a source. Returns current position_ms.
    pub fn play(&self, id: u32) -> Result<u64, String> {
        let mut sources = self.shared.sources.lock().map_err(|_| "Lock poisoned")?;
        let source = sources.get_mut(&id).ok_or("Source not found")?;
        // Auto-rewind if at end (so replay works without explicit seek)
        // Mixer stops when frame pos+1 isn't fully decoded, so position ends near the last frame
        let end_of_window = ((source.position - source.base_frame as f64).max(0.0) as usize + 2) * source.src_channels
            > source.samples.len();
        if source.decode_complete && end_of_window {
            source.position = 0.0;
            // A window that ends at the file's end holds no start to rewind to.
            if source.base_frame > 0 {
                redirect_window(source, 0);
            }
        }
        source.playing = true;
        source.idle_since = None;
        let pos_ms = (source.position / source.source_sample_rate as f64 * 1000.0) as u64;
        drop(sources);
        self.want_output();
        Ok(pos_ms)
    }

    /// Pause playback. Returns paused position_ms.
    pub fn pause(&self, id: u32) -> Result<u64, String> {
        let mut sources = self.shared.sources.lock().map_err(|_| "Lock poisoned")?;
        let source = sources.get_mut(&id).ok_or("Source not found")?;
        source.playing = false;
        let pos_ms = (source.position / source.source_sample_rate as f64 * 1000.0) as u64;
        Ok(pos_ms)
    }

    /// Seek to position in milliseconds.
    pub fn seek(&self, id: u32, position_ms: u64) -> Result<(), String> {
        let mut sources = self.shared.sources.lock().map_err(|_| "Lock poisoned")?;
        let source = sources.get_mut(&id).ok_or("Source not found")?;
        source.idle_since = None;
        // Never past the file: the mixer indexes from this position on the audio thread.
        let end_frame = (source.duration_ms.saturating_mul(source.source_sample_rate as u64) / 1000).max(1);
        let frame_pos = (position_ms as f64 * source.source_sample_rate as f64 / 1000.0).min((end_frame - 1) as f64);
        let old_position = source.position;
        if source.stream.is_some() {
            let frames_len = (source.samples.len() / source.src_channels) as u64;
            let target = frame_pos as u64;
            let in_window = target >= source.base_frame && target + 2 < source.base_frame + frames_len;
            if !in_window {
                source.position = target as f64;
                redirect_window(source, target);
                return Ok(());
            }
        }
        // During streaming decode, allow seeking beyond decoded data — the mixer
        // outputs silence until decode catches up. For fully-decoded sources,
        // clamp to file length to prevent seeking past the end.
        let base = source.base_frame as f64;
        let frames_end = base + (source.samples.len() / source.src_channels) as f64;
        source.position = if source.decode_complete {
            frame_pos.min(frames_end)
        } else {
            frame_pos
        };
        // Only crossfade if the new position has decoded audio to blend into.
        // Seeking beyond decoded data during streaming → no crossfade (just silence).
        if source.playing
            && source.position >= base
            && (((source.position - base) as usize) + 2) * source.src_channels <= source.samples.len()
        {
            source.crossfade = Some(Crossfade {
                old_position,
                remaining: CROSSFADE_SAMPLES,
            });
        } else {
            source.crossfade = None;
        }
        Ok(())
    }

    /// Stop and remove a source, freeing memory.
    pub fn stop(&self, id: u32) -> Result<(), String> {
        // Freed once the lock is let go: the audio thread waits on it.
        let gone = self.shared.sources.lock().map_err(|_| "Lock poisoned")?.remove(&id);
        drop(gone);
        Ok(())
    }

    /// Stop and remove all non-oneshot sources (e.g. when navigating away from a chat).
    pub fn stop_all(&self) -> Result<(), String> {
        let gone: Vec<_> = self.shared.sources.lock().map_err(|_| "Lock poisoned")?.extract_if(|_, s| !s.oneshot).collect();
        drop(gone);
        Ok(())
    }

    /// Set volume for a source (0.0–1.0).
    pub fn set_volume(&self, id: u32, volume: f32) -> Result<(), String> {
        let mut sources = self.shared.sources.lock().map_err(|_| "Lock poisoned")?;
        let source = sources.get_mut(&id).ok_or("Source not found")?;
        source.volume = volume.clamp(0.0, 1.0);
        Ok(())
    }

    /// Play a oneshot sound (notifications, call chimes) recorded at `sample_rate`, normally
    /// pre-resampled to the device's. Auto-removes when finished.
    pub fn play_oneshot(&self, samples: Vec<f32>, sample_rate: u32) -> Result<(), String> {
        self.ensure_output()?;
        if sample_rate == 0 {
            return Err("Invalid sample rate".to_string());
        }
        let id = self.shared.next_id.fetch_add(1, Ordering::Relaxed);
        let duration_ms = (samples.len() as u64 * 1000) / sample_rate as u64;

        let source = AudioSource {
            id,
            samples,
            src_channels: 1,
            source_sample_rate: sample_rate,
            rate_ratio: 1.0, // set by insert_source
            position: 0.0,
            playing: true, // start immediately
            volume: 1.0,
            duration_ms,
            oneshot: true,
            crossfade: None,
            decode_complete: true,
            base_frame: 0,
            stream: None,
            window_gen: 0,
            pending_seek: None,
            idle_since: None,
        };

        self.insert_source(id, source)?;
        self.want_output();

        Ok(())
    }

    /// Get current playback position in milliseconds.
    #[allow(dead_code)]
    pub fn get_position(&self, id: u32) -> Result<u64, String> {
        let sources = self.shared.sources.lock().map_err(|_| "Lock poisoned")?;
        let source = sources.get(&id).ok_or("Source not found")?;
        let pos_ms = (source.position / source.source_sample_rate as f64 * 1000.0) as u64;
        Ok(pos_ms)
    }

    /// A source's step per output frame. Unopened, 1.0 stands in: the first open rebases
    /// every source on the device's real rate, so loading never waits on a device.
    fn rate_ratio(&self, sample_rate: u32) -> f64 {
        match self.shared.device_sample_rate.load(Ordering::Acquire) {
            0 => 1.0,
            device => sample_rate as f64 / device as f64,
        }
    }

    /// Adds a source, its rate ratio set under the lock the open's rebase takes, so one
    /// loaded as the first open lands is never left at the stand-in.
    fn insert_source(&self, id: u32, mut source: AudioSource) -> Result<(), String> {
        let mut sources = self.shared.sources.lock().map_err(|_| "Lock poisoned")?;
        source.rate_ratio = self.rate_ratio(source.source_sample_rate);
        sources.insert(id, source);
        Ok(())
    }

    /// The output device's sample rate, opening the output if nothing has played yet.
    /// The device's rate without waiting on a paused output: right for a oneshot, which is
    /// rebased if the device moves under it.
    pub fn output_rate(&self) -> Result<u32, String> {
        self.ensure_output()
    }

    /// A paused output resumes first, so a call sizing its buffers by this sees the device
    /// it will actually play on, not the one that was held when the output went quiet.
    pub fn device_sample_rate(&self) -> Result<u32, String> {
        if self.output_paused.load(Ordering::Acquire) && self.watchdog.get() != Some(&std::thread::current().id()) {
            let (lock, cv) = &self.wake;
            let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
            let resumes = self.resumes.load(Ordering::Acquire);
            self.resume_wanted.store(true, Ordering::Release);
            cv.notify_all();
            let _ = cv
                .wait_timeout_while(guard, std::time::Duration::from_secs(8), |_| {
                    self.output_paused.load(Ordering::Acquire) && self.resumes.load(Ordering::Acquire) == resumes
                })
                .unwrap_or_else(|e| e.into_inner());
        }
        self.ensure_output()
    }

    /// Drop decoded sources that have sat stopped past `IDLE_SOURCE_TTL`.
    pub fn evict_idle(&self) -> usize {
        let now = std::time::Instant::now();
        let idle = |s: &mut AudioSource| {
            if s.playing || s.oneshot {
                s.idle_since = None;
                return false;
            }
            now.duration_since(*s.idle_since.get_or_insert(now)) >= IDLE_SOURCE_TTL
        };
        let Ok(mut sources) = self.shared.sources.lock() else { return 0 };
        let gone: Vec<_> = sources.extract_if(|_, s| idle(s)).collect();
        drop(sources);
        gone.len()
    }

    /// Evict oldest paused sources if we're at capacity
    fn evict_if_needed(&self) {
        let mut gone = Vec::new();
        if let Ok(mut sources) = self.shared.sources.lock() {
            while sources.len() >= MAX_LOADED_SOURCES {
                // Find oldest paused, non-oneshot source to evict
                let evict_id = sources
                    .iter()
                    .filter(|(_, s)| !s.playing && !s.oneshot)
                    .map(|(id, _)| *id)
                    .min(); // lowest ID = oldest

                if let Some(id) = evict_id {
                    gone.extend(sources.remove(&id));
                } else {
                    break; // all sources are playing or oneshot, can't evict
                }
            }
        }
    }
}

// ============================================================================
// Lightweight duration probe (no decode, no engine instance needed)
// ============================================================================

/// Probe an audio file for its duration without decoding.
/// WAV: parses RIFF header directly. Other formats: symphonia metadata probe.
pub fn probe_duration(input: &AudioInput) -> Result<u64, String> {
    // WAV fast path: parse RIFF header for data size + sample rate
    if let Some((duration_ms, _)) = wav_header(input) {
        return Ok(duration_ms);
    }

    if let Some(duration_ms) = opus_probe_duration(input) {
        return Ok(duration_ms);
    }

    // Symphonia probe for other formats
    let (sample_rate, _channels, est_frames) = probe_audio_metadata(input)?;
    if sample_rate > 0 {
        Ok(est_frames * 1000 / sample_rate as u64)
    } else {
        Ok(0)
    }
}

/// Ogg Opus length from its last page, which symphonia's demuxer leaves unsaid.
fn opus_probe_duration(input: &AudioInput) -> Option<u64> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = input.open().ok()?;
    let mut head = [0u8; 64];
    file.read_exact(&mut head).ok()?;
    if !head.starts_with(b"OggS") {
        return None;
    }
    let len = file.seek(SeekFrom::End(0)).ok()?;
    file.seek(SeekFrom::Start(len.saturating_sub(65_536))).ok()?;
    let mut tail = Vec::with_capacity(65_536);
    file.take(65_536).read_to_end(&mut tail).ok()?;
    crate::ogg_opus::duration_ms(&head, &tail)
}

/// A WAV's length in milliseconds and its channels, from its headers alone.
fn wav_header(input: &AudioInput) -> Option<(u64, u16)> {
    use std::io::{Read, Seek, SeekFrom};
    // Header chunks only: the data chunk's size gives the length without reading the audio.
    let mut file = std::io::BufReader::new(input.open().ok()?);
    let mut riff = [0u8; 12];
    file.read_exact(&mut riff).ok()?;
    if &riff[0..4] != b"RIFF" || &riff[8..12] != b"WAVE" {
        return None;
    }

    let mut sample_rate = 0u32;
    let mut channels = 0u16;
    let mut bits_per_sample = 0u16;
    let mut audio_format = 0u16;

    loop {
        let mut header = [0u8; 8];
        file.read_exact(&mut header).ok()?;
        let chunk_size = u32::from_le_bytes(header[4..8].try_into().ok()?) as u64;
        let mut skip = chunk_size + chunk_size % 2;

        if &header[0..4] == b"fmt " {
            if chunk_size < 16 { return None; }
            let mut d = [0u8; 16];
            file.read_exact(&mut d).ok()?;
            skip -= 16;
            audio_format = u16::from_le_bytes([d[0], d[1]]);
            channels = u16::from_le_bytes([d[2], d[3]]);
            sample_rate = u32::from_le_bytes([d[4], d[5], d[6], d[7]]);
            bits_per_sample = u16::from_le_bytes([d[14], d[15]]);
        } else if &header[0..4] == b"data" {
            if audio_format != 1 && audio_format != 3 { return None; }
            if channels == 0 || sample_rate == 0 || bits_per_sample == 0 { return None; }
            let bytes_per_frame = (bits_per_sample as u64 / 8) * channels as u64;
            if bytes_per_frame == 0 { return None; }
            return Some((chunk_size / bytes_per_frame * 1000 / sample_rate as u64, channels));
        }
        file.seek(SeekFrom::Current(skip as i64)).ok()?;
    }
}

/// Send a streamed file's decoder to `frame`: the old window's audio stops at once and the
/// new place is silent for the moments it takes to decode.
fn redirect_window(source: &mut AudioSource, frame: u64) {
    let Some(ctl) = source.stream.clone() else { return };
    // Emptied here, under the lock: a second seek before the decoder wakes must see no
    // window to land in, or it would land in the old one.
    source.samples.clear();
    source.base_frame = frame;
    source.crossfade = None;
    source.decode_complete = false;
    source.window_gen += 1;
    source.pending_seek = Some(frame);
    ctl.redirected.store(true, Ordering::Relaxed);
    ctl.nudge();
}

// ============================================================================
// Mixer callback (runs on cpal audio thread)
// ============================================================================

/// The sources, for the audio thread: others hold them for microseconds, so it spins rather than
/// play a buffer of silence, and gives up once `budget` is spent (a holder that lost its core).
fn sources_within(shared: &SharedState, budget: std::time::Duration) -> Option<std::sync::MutexGuard<'_, HashMap<u32, AudioSource>>> {
    let mut since = None;
    loop {
        match shared.sources.try_lock() {
            Ok(s) => return Some(s),
            Err(std::sync::TryLockError::Poisoned(_)) => return None,
            Err(std::sync::TryLockError::WouldBlock) => {}
        }
        if since.get_or_insert_with(std::time::Instant::now).elapsed() >= budget {
            return None;
        }
        for _ in 0..32 {
            std::hint::spin_loop();
        }
    }
}

/// The live calls, summed onto the device's channels, then the finished mix back to each
/// canceller. try_read: the callback never waits on the attach/detach writer.
fn mix_live(output: &mut [f32], shared: &SharedState, channels: usize) {
    let (Ok(links), Ok(reference)) = (shared.live.try_read(), shared.reference.try_read()) else { return };
    if links.is_empty() && reference.is_none() {
        return;
    }
    let mut mono = [0f32; 512];
    let mut source = [0f32; 1024];
    let mut sum = [0f32; 1024];
    let speaker = crate::calls::settings::speaker_gain();
    for block in output.chunks_mut(channels * mono.len()) {
        let frames = block.len() / channels;
        let sum = &mut sum[..frames * 2];
        sum.fill(0.0);
        for link in links.iter() {
            for (ring, gain) in [(&link.play, link.gain()), (&link.share_play, link.share_gain())] {
                let got = ring.pop(&mut source[..frames * 2]);
                debug_assert_eq!(got % 2, 0, "a play ring holds whole stereo frames");
                for (out, s) in sum.iter_mut().zip(&source[..got]) {
                    *out += s * gain * speaker;
                }
            }
        }
        // Two calls loud at once bend rather than clip.
        if links.len() > 1 {
            for s in sum.iter_mut() {
                *s = crate::calls::voice::soft_clip(*s);
            }
        }
        for (i, frame) in block.chunks_mut(channels).enumerate() {
            let (l, r) = (sum[i * 2], sum[i * 2 + 1]);
            if let [only] = frame {
                *only = (*only + (l + r) * 0.5).clamp(-1.0, 1.0);
            } else {
                for (c, out) in frame.iter_mut().enumerate() {
                    let side = match c {
                        0 => l,
                        1 => r,
                        _ => (l + r) * 0.5,
                    };
                    *out = (*out + side).clamp(-1.0, 1.0);
                }
            }
            mono[i] = frame.iter().sum::<f32>() / channels as f32;
        }
        if let Some(reference) = reference.as_ref() {
            reference.push(&mono[..frames]);
        }
        for link in links.iter() {
            link.share_tap.push(&mono[..frames]);
        }
    }
}

fn mixer_callback(output: &mut [f32], shared: &SharedState, channels: usize) {
    // Zero the output buffer
    output.fill(0.0);
    if OUTPUT_PRIMED.swap(true, Ordering::Relaxed) {
        OUTPUT_STRIDE.fetch_max((output.len() / channels.max(1)) as u32, Ordering::Relaxed);
    }

    let rate = shared.device_sample_rate.load(Ordering::Relaxed).max(8_000) as u64;
    let buffer = std::time::Duration::from_micros((output.len() / channels.max(1)) as u64 * 1_000_000 / rate);
    let Some(mut sources) = sources_within(shared, buffer / 4) else { return };

    // Stack-allocated array for finished source IDs — NO heap allocation on RT thread.
    // MAX_LOADED_SOURCES is 5, so this is always sufficient.
    let mut finished_buf = [(0u32, false); MAX_LOADED_SOURCES];
    let mut finished_count = 0usize;

    for (id, source) in sources.iter_mut() {
        if !source.playing {
            continue;
        }
        let src_ch = source.src_channels;
        // Positions are file frames; a window's samples begin at base_frame.
        let base = source.base_frame as f64;

        for frame in output.chunks_mut(channels) {
            // Before a window's start: its decoder is still filling the new place.
            if source.position < base {
                break;
            }
            let rel = source.position - base;
            let pos_floor = rel as usize;

            // Interpolation reads frames pos_floor and pos_floor+1 — both must
            // be fully decoded (frame-aligned in the interleaved buffer).
            if pos_floor.saturating_add(2).saturating_mul(src_ch) > source.samples.len() {
                if source.decode_complete {
                    // True end of file
                    source.playing = false;
                    if finished_count < finished_buf.len() {
                        finished_buf[finished_count] = (*id, source.oneshot);
                        finished_count += 1;
                    }
                }
                // Buffer underrun (decode in progress) or end of file — silence for rest
                break;
            }

            let frac = (rel - pos_floor as f64) as f32;
            let base0 = pos_floor * src_ch;
            let base1 = base0 + src_ch;

            // Crossfade bookkeeping advances once per FRAME; each channel then
            // blends against the same old position. Mode: 2 = interpolate,
            // 1 = flat tail sample, 0 = past the end (silence).
            let (xf_t, xf_base, xf_frac, xf_mode) = if let Some(ref mut xfade) = source.crossfade {
                let t = xfade.remaining as f32 / CROSSFADE_SAMPLES as f32;
                let old_rel = (xfade.old_position - base).max(0.0);
                let old_floor = old_rel as usize;
                let old_frac = (old_rel - old_floor as f64) as f32;
                let mode: u8 = if xfade.old_position < base {
                    0
                } else if (old_floor + 2) * src_ch <= source.samples.len() {
                    2
                } else if (old_floor + 1) * src_ch <= source.samples.len() {
                    1
                } else {
                    0
                };
                let base = old_floor * src_ch;
                xfade.old_position += source.rate_ratio;
                xfade.remaining -= 1;
                let active = xfade.remaining > 0;
                if !active {
                    source.crossfade = None;
                }
                (t, base, old_frac, Some(mode))
            } else {
                (0.0, 0, 0.0, None)
            };

            for (out_ch, out) in frame.iter_mut().enumerate() {
                // Mono duplicates everywhere; stereo maps L/R, extra device
                // channels ride the last source channel.
                let c = out_ch.min(src_ch - 1);
                let s0 = source.samples[base0 + c];
                let s1 = source.samples[base1 + c];
                let new_sample = s0 + (s1 - s0) * frac;

                let sample = match xf_mode {
                    Some(mode) => {
                        let old_sample = match mode {
                            2 => {
                                let os0 = source.samples[xf_base + c];
                                let os1 = source.samples[xf_base + src_ch + c];
                                os0 + (os1 - os0) * xf_frac
                            }
                            1 => source.samples[xf_base + c],
                            _ => 0.0,
                        };
                        (old_sample * xf_t + new_sample * (1.0 - xf_t)) * source.volume
                    }
                    None => new_sample * source.volume,
                };
                *out += sample;
            }
            source.position += source.rate_ratio;
        }
    }

    // Handle finished oneshot sources
    for &(id, is_oneshot) in &finished_buf[..finished_count] {
        if is_oneshot {
            sources.remove(&id);
        }
    }

    // Drop the lock — file sources are mixed
    drop(sources);

    mix_live(output, shared, channels);

    // Clamp output to [-1.0, 1.0] before any non-audio work
    for s in output.iter_mut() {
        *s = s.clamp(-1.0, 1.0);
    }

    // Defer audio_ended events to background thread (no allocations on RT thread)
    for &(id, is_oneshot) in &finished_buf[..finished_count] {
        if !is_oneshot {
            let _ = shared.ended_tx.send(id);
        }
    }
}

// ============================================================================
// Audio metadata probing (fast — header parsing only)
// ============================================================================

/// Probe audio file metadata without decoding. Returns (sample_rate, channels, estimated_frames).
fn probe_audio_metadata(input: &AudioInput) -> Result<(u32, usize, u64), String> {
    use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;

    let file = input.open().map_err(|e| format!("Failed to open audio file for probe: {}", e))?;
    let media_source = MediaSourceStream::new(file, Default::default());
    let hint = input.hint();

    let probed = symphonia::default::get_probe()
        .format(&hint, media_source, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| format!("Failed to probe audio format: {}", e))?;

    let track = probed.format.tracks().iter()
        .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
        .ok_or("No supported audio tracks found")?;

    let declared_rate = track.codec_params.sample_rate.ok_or("Unknown sample rate")?;
    let n_frames = track.codec_params.n_frames;
    let params = track.codec_params.clone();
    let track_id = track.id;

    // The header can lie: HE-AAC declares the 2x SBR extension rate, but
    // symphonia has no SBR support and decodes the AAC-LC core at half rate.
    // The decoder's own output spec is the truth, so decode one packet and
    // let it override the declared rate/channels.
    let mut sample_rate = declared_rate;
    let mut channels = params.channels.map(|c| c.count());
    if let Ok(mut decoder) = crate::audio_codecs::codecs().make(&params, &DecoderOptions::default()) {
        let mut format = probed.format;
        for _ in 0..16 {
            let packet = match format.next_packet() {
                Ok(p) => p,
                Err(_) => break,
            };
            if packet.track_id() != track_id {
                continue;
            }
            if let Ok(buf) = decoder.decode(&packet) {
                let spec = buf.spec();
                if spec.rate > 0 {
                    sample_rate = spec.rate;
                }
                if spec.channels.count() > 0 {
                    channels = Some(spec.channels.count());
                }
                break;
            }
        }
    }

    let channels = channels.unwrap_or(2);
    // n_frames counts in declared-rate units, so it rescales with the rate.
    // Without it, estimate ~5 minutes.
    let est_frames = match (n_frames, opus_probe_duration(input)) {
        (_, Some(ms)) => ms * sample_rate as u64 / 1000,
        (Some(n), None) => n.saturating_mul(sample_rate as u64) / declared_rate.max(1) as u64,
        (None, None) => sample_rate as u64 * 300,
    };

    Ok((sample_rate, channels, est_frames))
}

// ============================================================================
// Streaming decode worker (runs on background thread)
// ============================================================================

/// Background decode entry: long files split into parallel segments (each
/// core decodes its own slice, seam-primed by a warmup pre-roll); short files
/// take the simple sequential path.
fn stream_decode_worker(id: u32, input: &AudioInput, sample_rate: u32, est_frames: u64, shared: &SharedState) {
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let workers = cores.saturating_sub(2).min(MAX_DECODE_WORKERS);
    let est_secs = if sample_rate > 0 { est_frames / sample_rate as u64 } else { 0 };
    if workers >= 2 && est_secs >= PARALLEL_MIN_SECS {
        parallel_stream_decode(id, input, sample_rate, est_frames, workers, shared);
    } else {
        sequential_stream_decode(id, input, sample_rate, shared);
    }
}

/// One decoded segment: engine-layout samples plus the mono mix feeding the
/// FFT waveform (for mono sources the mix duplicates the samples).
struct SegmentOut {
    samples: Vec<f32>,
    mono: Vec<f32>,
}

/// Append `take` frames (after skipping `skip`) of an interleaved packet to
/// the engine-layout buffer + mono mix. >2ch sources keep front L/R.
fn append_packet_frames(
    samples: &[f32],
    channels: usize,
    skip_frames: usize,
    take_frames: usize,
    out: &mut Vec<f32>,
    mono: &mut Vec<f32>,
) {
    if channels <= 1 {
        let start = skip_frames.min(samples.len());
        let end = (start + take_frames).min(samples.len());
        out.extend_from_slice(&samples[start..end]);
        mono.extend_from_slice(&samples[start..end]);
        return;
    }
    let start = (skip_frames * channels).min(samples.len());
    let end = ((skip_frames + take_frames) * channels).min(samples.len());
    let slice = &samples[start..end];
    if channels == 2 {
        // Interleaved stereo IS the engine layout — one memcpy.
        out.extend_from_slice(slice);
        for pair in slice.chunks_exact(2) {
            mono.push((pair[0] + pair[1]) * 0.5);
        }
    } else {
        for chunk in slice.chunks_exact(channels) {
            out.push(chunk[0]);
            out.push(chunk[1]);
            let sum: f32 = chunk.iter().sum();
            mono.push(sum / channels as f32);
        }
    }
}

/// A demuxer and decoder over their own handle on the file, counting frames as they go.
struct PacketCursor {
    format: Box<dyn symphonia::core::formats::FormatReader>,
    decoder: Box<dyn symphonia::core::codecs::Decoder>,
    track_id: u32,
    time_base: Option<symphonia::core::units::TimeBase>,
    buf: Option<symphonia::core::audio::SampleBuffer<f32>>,
    /// The frame after the last packet handed out.
    frame: u64,
    /// Set by a seek, to the rate frames count in: the first packet that sounds says where it is.
    landed: Option<u32>,
}

fn frame_at(time_base: Option<symphonia::core::units::TimeBase>, ts: u64, sample_rate: u32) -> u64 {
    match time_base {
        Some(tb) => {
            let t = tb.calc_time(ts);
            ((t.seconds as f64 + t.frac) * sample_rate as f64).round() as u64
        }
        None => ts,
    }
}

impl PacketCursor {
    fn open(input: &AudioInput) -> Result<Self, String> {
        use symphonia::core::codecs::{CODEC_TYPE_NULL, DecoderOptions};
        use symphonia::core::formats::FormatOptions;
        use symphonia::core::io::MediaSourceStream;
        use symphonia::core::meta::MetadataOptions;

        let media_source = MediaSourceStream::new(input.open()?, Default::default());
        let hint = input.hint();
        let format = symphonia::default::get_probe()
            .format(&hint, media_source, &FormatOptions::default(), &MetadataOptions::default())
            .map_err(|e| format!("probe: {}", e))?
            .format;
        let track = format
            .tracks()
            .iter()
            .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            .ok_or("no audio track")?;
        let (track_id, time_base) = (track.id, track.codec_params.time_base);
        let decoder = crate::audio_codecs::codecs()
            .make(&track.codec_params, &DecoderOptions::default())
            .map_err(|e| format!("decoder: {}", e))?;
        Ok(Self { format, decoder, track_id, time_base, buf: None, frame: 0, landed: None })
    }

    /// Seek a warmup margin before `frame`, counting from wherever the seek lands. The
    /// discarded run-in re-primes the codec's inter-frame state (MP3 bit reservoir, IMDCT
    /// overlap-add) so what follows matches a straight-through decode.
    fn seek_before(&mut self, frame: u64, sample_rate: u32) -> Result<(), String> {
        use symphonia::core::formats::{SeekMode, SeekTo};
        use symphonia::core::units::Time;
        let warmup = (SEGMENT_WARMUP_SECS * sample_rate as f64) as u64;
        let target_secs = frame.saturating_sub(warmup) as f64 / sample_rate as f64;
        let seeked = self
            .format
            .seek(SeekMode::Accurate, SeekTo::Time { time: Time::from(target_secs), track_id: Some(self.track_id) })
            .map_err(|e| format!("seek: {}", e))?;
        self.decoder.reset();
        self.frame = frame_at(self.time_base, seeked.actual_ts, sample_rate);
        self.landed = Some(sample_rate);
        Ok(())
    }

    /// The next packet as (interleaved samples, channels, first frame); None once the
    /// stream ends or can't go on.
    fn next(&mut self) -> Option<(&[f32], usize, u64)> {
        use symphonia::core::audio::SampleBuffer;
        use symphonia::core::errors::Error as SymphoniaError;
        loop {
            let packet = match self.format.next_packet() {
                Ok(p) => p,
                Err(SymphoniaError::ResetRequired) => {
                    self.decoder.reset();
                    continue;
                }
                Err(_) => return None,
            };
            if packet.track_id() != self.track_id {
                continue;
            }
            match self.decoder.decode(&packet) {
                Ok(audio_buf) => {
                    let channels = audio_buf.spec().channels.count().max(1);
                    let buf = self
                        .buf
                        .get_or_insert_with(|| SampleBuffer::<f32>::new(audio_buf.capacity() as u64, *audio_buf.spec()));
                    buf.copy_interleaved_ref(audio_buf);
                    // A reset codec may turn its first packets into nothing (Vorbis only primes
                    // its overlap), so the count starts at the first one that sounds.
                    if !buf.samples().is_empty() {
                        if let Some(rate) = self.landed.take() {
                            self.frame = frame_at(self.time_base, packet.ts(), rate);
                        }
                    }
                    let start = self.frame;
                    self.frame += (buf.samples().len() / channels) as u64;
                    return Some((buf.samples(), channels, start));
                }
                Err(SymphoniaError::DecodeError(_)) => continue,
                Err(_) => return None,
            }
        }
    }
}

/// Receives (interleaved samples, channels, frames to skip, frames to take).
type FrameSink<'a> = dyn FnMut(&[f32], usize, usize, usize) -> bool + 'a;

/// Decode frames [start_frame, end_frame), handing each packet's kept frames to `sink`
/// as (interleaved samples, channels, frames to skip, frames to take). The sink returns
/// false to stop.
fn decode_range(
    input: &AudioInput,
    sample_rate: u32,
    start_frame: u64,
    end_frame: u64,
    cancel: &std::sync::atomic::AtomicBool,
    sink: &mut FrameSink<'_>,
) -> Result<(), String> {
    let mut cursor = PacketCursor::open(input)?;
    if start_frame > 0 {
        cursor.seek_before(start_frame, sample_rate)?;
    }
    while cursor.frame < end_frame && !cancel.load(Ordering::Relaxed) {
        let Some((samples, channels, start)) = cursor.next() else { break };
        let end = start + (samples.len() / channels) as u64;
        if end <= start_frame {
            continue; // still inside the warmup run-in
        }
        let skip = start_frame.saturating_sub(start) as usize;
        let take = (end.min(end_frame) - start) as usize - skip;
        if take > 0 && !sink(samples, channels, skip, take) {
            break;
        }
    }
    Ok(())
}

/// Decode frames [start_frame, end_frame) with a fresh decoder, kept exactly as a straight-through decode would produce them.
/// `progressive` flushes playback batches into the source as they land (the head
/// segment's instant-start path).
fn decode_segment(
    input: &AudioInput,
    sample_rate: u32,
    start_frame: u64,
    end_frame: u64,
    progressive: Option<(u32, &SharedState)>,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<SegmentOut, String> {
    let mut out = SegmentOut { samples: Vec::new(), mono: Vec::new() };
    let mut removed = false;
    decode_range(input, sample_rate, start_frame, end_frame, cancel, &mut |samples, ch, skip, take| {
        append_packet_frames(samples, ch, skip, take, &mut out.samples, &mut out.mono);
        if let Some((id, shared)) = progressive {
            if out.samples.len() >= DECODE_BATCH_SIZE && !flush_decode_batch(id, &mut out.samples, shared) {
                removed = true;
                return false;
            }
        }
        true
    })?;
    if removed {
        cancel.store(true, Ordering::Relaxed);
        return Err("source removed".to_string());
    }
    Ok(out)
}

// ============================================================================
// Windowed playback: long files decode around the playhead
// ============================================================================

/// Room for the window at its largest (ahead, the trim margin, a spare batch), reserved
/// once so an append under the audio lock never reallocates.
fn window_capacity(sample_rate: u32, src_channels: usize) -> usize {
    ((WINDOW_AHEAD_SECS + WINDOW_TRIM_SECS + 4) * sample_rate as u64) as usize * src_channels + DECODE_BATCH_SIZE * 4
}

/// Keeps a streamed source's window filled: up to WINDOW_AHEAD_SECS past the playhead,
/// letting played audio go past WINDOW_TRIM_SECS, and starting over wherever a seek outside
/// the window sends it. A mirror of the window lives here, so letting audio go is a fresh
/// buffer built outside the lock and swapped in: the audio thread never waits on a copy.
fn window_decode_worker(
    id: u32,
    input: &AudioInput,
    channels: usize,
    sample_rate: u32,
    ctl: Arc<StreamCtl>,
    shared: &SharedState,
) {
    let mut cursor = match PacketCursor::open(input) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("[AudioEngine] Window decoder failed to open source {}: {}", id, e);
            mark_decode_complete(id, shared);
            return;
        }
    };
    let src_ch = channels.clamp(1, 2);
    let rate = sample_rate as u64;
    let (ahead, behind, trim) = (WINDOW_AHEAD_SECS * rate, WINDOW_BEHIND_SECS * rate, WINDOW_TRIM_SECS * rate);
    let cap = window_capacity(sample_rate, src_ch);
    let mut mirror: Vec<f32> = Vec::with_capacity(cap);
    let mut base: u64 = 0;
    let mut skip_until: u64 = 0;
    let mut gen: u64 = 0;
    let mut eof = false;
    let mut batch: Vec<f32> = Vec::with_capacity(DECODE_BATCH_SIZE * 2);
    let mut mono_scratch: Vec<f32> = Vec::new();

    loop {
        // Where the playhead is, and any redirect with its generation, read together.
        let (pos, redirect) = match shared.sources.lock() {
            Ok(mut sources) => match sources.get_mut(&id) {
                Some(src) => {
                    let redirect = src.pending_seek.take();
                    if redirect.is_some() {
                        ctl.redirected.store(false, Ordering::Relaxed);
                        gen = src.window_gen;
                    } else if src.position + 2.0 < src.base_frame as f64 {
                        // Behind the window with nothing on its way: go to the playhead.
                        let at = src.position.max(0.0) as u64;
                        redirect_window(src, at);
                        continue;
                    }
                    (src.position.max(0.0) as u64, redirect)
                }
                None => return,
            },
            Err(_) => return,
        };

        // Redirected: start again from the new place (the source's window is already empty).
        if let Some(target) = redirect {
            batch.clear();
            mirror.clear();
            base = target;
            skip_until = target;
            match cursor.seek_before(target, sample_rate) {
                Ok(()) => eof = false,
                Err(e) => {
                    // A demuxer that can't seek still reads forward: from the start, letting
                    // go of everything before the target.
                    let fresh = (!input.is_remote()).then(|| PacketCursor::open(input).ok()).flatten();
                    if let Some(fresh) = fresh {
                        cursor = fresh;
                        eof = false;
                        continue;
                    }
                    // Nowhere to decode from: the window ends here rather than playing the
                    // old place as the new one.
                    eprintln!("[AudioEngine] Window seek failed for source {}: {}", id, e);
                    eof = true;
                    if let Ok(mut sources) = shared.sources.lock() {
                        if let Some(src) = sources.get_mut(&id) {
                            if src.window_gen == gen { src.decode_complete = true; }
                        }
                    }
                }
            }
            continue;
        }
        let end = base + (mirror.len() / src_ch) as u64;

        // Let go of what has played.
        if pos > base + trim && pos <= end {
            let keep_from = pos - behind;
            let cut = ((keep_from - base) as usize) * src_ch;
            let mut fresh = Vec::with_capacity(cap);
            fresh.extend_from_slice(&mirror[cut..]);
            let swapped = match shared.sources.lock() {
                Ok(mut sources) => match sources.get_mut(&id) {
                    // Not if the reader seeked back into what this would let go, or a seek still fades from it.
                    Some(src) if src.window_gen == gen && src.position >= keep_from as f64 && src.crossfade.is_none() => {
                        std::mem::swap(&mut src.samples, &mut fresh);
                        src.base_frame = keep_from;
                        true
                    }
                    Some(_) => false,
                    None => return,
                },
                Err(_) => return,
            };
            // `fresh` now holds the old window: freed here, off the lock.
            drop(fresh);
            if swapped {
                mirror.drain(..cut);
                base = keep_from;
            } else {
                ctl.wait(std::time::Duration::from_millis(40));
            }
            continue;
        }

        if eof || end >= pos + ahead {
            ctl.wait(std::time::Duration::from_millis(40));
            continue;
        }

        // Decode one batch, abandoning it if a redirect lands meanwhile.
        while batch.len() < DECODE_BATCH_SIZE && !eof {
            if ctl.redirected.load(Ordering::Relaxed) {
                break;
            }
            let Some((samples, channels, start)) = cursor.next() else {
                eof = true;
                break;
            };
            let frames = samples.len() / channels;
            if start + frames as u64 <= skip_until {
                continue;
            }
            let skip = skip_until.saturating_sub(start) as usize;
            append_packet_frames(samples, channels, skip, frames - skip, &mut batch, &mut mono_scratch);
            mono_scratch.clear();
        }
        if ctl.redirected.load(Ordering::Relaxed) {
            batch.clear();
            continue;
        }

        let added = match shared.sources.lock() {
            Ok(mut sources) => match sources.get_mut(&id) {
                Some(src) if src.window_gen == gen => {
                    src.samples.extend_from_slice(&batch);
                    if eof {
                        src.decode_complete = true;
                    }
                    true
                }
                Some(_) => false,
                None => return,
            },
            Err(_) => return,
        };
        if added {
            mirror.extend_from_slice(&batch);
        }
        batch.clear();
    }
}

/// A streamed file's waveform, from a pass that decodes it in parallel and keeps nothing
/// but the band levels: 64 bytes per frame at 30 fps, not the audio itself.
/// Segments this many packets apart check the source still exists, so a pass for a song the
/// listener moved on from stops rather than decoding the rest of the file.
const WAVEFORM_LIVENESS_PACKETS: u32 = 256;

type WaveformPart = (Vec<f32>, u64);

fn waveform_pass(id: u32, input: &AudioInput, sample_rate: u32, est_frames: u64, shared: Arc<SharedState>) {
    let t0 = std::time::Instant::now();
    let hop = WaveformComputer::new(sample_rate).hop_size as u64;
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let workers = cores.saturating_sub(2).clamp(1, MAX_DECODE_WORKERS);
    // Segments start on a hop so each one's frames line up with the whole file's.
    let per = ((est_frames / workers as u64) / hop).max(1) * hop;
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (tx, rx) = mpsc::channel::<(usize, Result<WaveformPart, String>)>();
    for w in 0..workers {
        let start = per * w as u64;
        let end = if w + 1 == workers { u64::MAX } else { per * (w as u64 + 1) };
        let (input, tx, stop, shared) = (input.clone(), tx.clone(), Arc::clone(&cancel), Arc::clone(&shared));
        let spawned = std::thread::Builder::new()
            .name(format!("audio-waveform-{}", w))
            .spawn(move || {
                let mut computer = WaveformComputer::new(sample_rate);
                let mut pending: Vec<f32> = Vec::new();
                let mut scratch: Vec<f32> = Vec::new();
                let mut frames = 0u64;
                let mut packets = 0u32;
                let r = decode_range(&input, sample_rate, start, end, &stop, &mut |samples, ch, skip, take| {
                    packets += 1;
                    if packets.is_multiple_of(WAVEFORM_LIVENESS_PACKETS)
                        && !shared.sources.lock().map(|s| s.contains_key(&id)).unwrap_or(false)
                    {
                        stop.store(true, Ordering::Relaxed);
                        return false;
                    }
                    append_packet_frames(samples, ch, skip, take, &mut scratch, &mut pending);
                    scratch.clear();
                    frames += take as u64;
                    if pending.len() >= DECODE_BATCH_SIZE {
                        computer.feed(&mut pending);
                    }
                    true
                });
                computer.feed(&mut pending);
                let _ = tx.send((w, r.map(|_| (computer.levels, frames))));
            });
        // A missing segment would shift every level after it: no waveform beats a wrong one.
        if spawned.is_err() {
            cancel.store(true, Ordering::Relaxed);
            return;
        }
    }
    drop(tx);

    let mut parts: Vec<Option<WaveformPart>> = (0..workers).map(|_| None).collect();
    for (w, r) in rx {
        parts[w] = Some(match r {
            Ok(part) => part,
            // A segment that can't start is past the real end: a size estimate that overshot.
            Err(e) if w > 0 => {
                eprintln!("[AudioEngine] Waveform segment {} empty for source {}: {}", w, id, e);
                (Vec::new(), 0)
            }
            Err(e) => {
                eprintln!("[AudioEngine] Waveform pass failed for source {}: {}", id, e);
                cancel.store(true, Ordering::Relaxed);
                return;
            }
        });
    }
    if cancel.load(Ordering::Relaxed) {
        return;
    }
    let mut levels: Vec<f32> = Vec::new();
    let mut frames = 0u64;
    for (part_levels, part_frames) in parts.into_iter().flatten() {
        levels.extend(part_levels);
        frames += part_frames;
    }
    let waveform = normalise_levels(&levels, BAND_MAX_LIFT_DB);
    let duration_ms = frames * 1000 / sample_rate.max(1) as u64;
    let alive = match shared.sources.lock() {
        Ok(mut sources) => match sources.get_mut(&id) {
            Some(src) => {
                src.duration_ms = duration_ms;
                true
            }
            None => false,
        },
        Err(_) => false,
    };
    if !alive {
        return;
    }
    println!("[AudioEngine] Waveform pass for streamed source {}: {}ms, {} workers, took {:?}", id, duration_ms, workers, t0.elapsed());
    if let Some(app) = TAURI_APP.get() {
        let _ = app.emit("audio_waveform", AudioWaveformPayload::new(id, waveform));
        let _ = app.emit("audio_duration", AudioDurationPayload { id, duration_ms });
    }
}

/// Parallel decode: the head span decodes on this thread with progressive
/// flushes (instant playback), while N workers decode equal tail segments
/// concurrently. Segments splice strictly in order; any failure falls back to
/// finishing sequentially from the splice point, so output is always
/// gap-free. Wall clock ≈ sequential / workers.
#[allow(clippy::too_many_arguments)]
fn parallel_stream_decode(
    id: u32,
    input: &AudioInput,
    sample_rate: u32,
    est_frames: u64,
    workers: usize,
    shared: &SharedState,
) {
    let t0 = std::time::Instant::now();
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let head_end = (PARALLEL_HEAD_SECS * sample_rate as u64).min(est_frames);
    let span = (est_frames.saturating_sub(head_end)) / workers as u64;

    let (tx, rx) = mpsc::channel::<(usize, Result<SegmentOut, String>)>();
    for w in 0..workers {
        let start = head_end + span * w as u64;
        // The last segment runs to EOF so an estimate that undershoots never
        // truncates the file; overshooting estimates just yield empty tails.
        let end = if w + 1 == workers { u64::MAX } else { head_end + span * (w as u64 + 1) };
        let input = input.clone();
        let tx = tx.clone();
        let cancel = Arc::clone(&cancel);
        std::thread::Builder::new()
            .name(format!("audio-decode-{}", w))
            .spawn(move || {
                let r = decode_segment(&input, sample_rate, start, end, None, &cancel);
                let _ = tx.send((w, r));
            })
            .ok();
    }
    drop(tx);

    // Head: [0, head_end) with progressive flushes, exactly like the
    // sequential path's instant start.
    let mut waveform_computer = WaveformComputer::new(sample_rate);
    let mut mono_acc: Vec<f32> = Vec::new();
    let mut head = match decode_segment(input, sample_rate, 0, head_end, Some((id, shared)), &cancel) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("[AudioEngine] Head decode failed for source {}: {}", id, e);
            cancel.store(true, Ordering::Relaxed);
            mark_decode_complete(id, shared);
            return;
        }
    };
    if !flush_decode_batch(id, &mut head.samples, shared) {
        cancel.store(true, Ordering::Relaxed);
        return;
    }
    mono_acc.append(&mut head.mono);
    waveform_computer.process(&mono_acc);

    // Splice tail segments strictly in order; early finishers park until their turn.
    let mut parked: HashMap<usize, Result<SegmentOut, String>> = HashMap::new();
    let mut next = 0usize;
    let mut failed = false;
    while next < workers {
        let entry = match parked.remove(&next) {
            Some(r) => r,
            None => match rx.recv() {
                Ok((w, r)) => {
                    if w != next {
                        parked.insert(w, r);
                        continue;
                    }
                    r
                }
                Err(_) => {
                    failed = true;
                    break;
                }
            },
        };
        match entry {
            Ok(mut seg) => {
                if !flush_decode_batch(id, &mut seg.samples, shared) {
                    cancel.store(true, Ordering::Relaxed);
                    return;
                }
                mono_acc.append(&mut seg.mono);
                waveform_computer.process(&mono_acc);
                next += 1;
            }
            Err(e) => {
                eprintln!("[AudioEngine] Segment {} failed for source {}: {} — finishing sequentially", next, id, e);
                failed = true;
                break;
            }
        }
    }

    if failed {
        // Cancel remaining workers and finish the rest in one sequential pass
        // from the exact splice point — output stays gap-free.
        cancel.store(true, Ordering::Relaxed);
        let resume = mono_acc.len() as u64;
        let fresh_cancel = std::sync::atomic::AtomicBool::new(false);
        match decode_segment(input, sample_rate, resume, u64::MAX, None, &fresh_cancel) {
            Ok(mut rest) => {
                if !flush_decode_batch(id, &mut rest.samples, shared) {
                    return;
                }
                mono_acc.append(&mut rest.mono);
                waveform_computer.process(&mono_acc);
            }
            Err(e) => eprintln!("[AudioEngine] Sequential fallback failed for source {}: {}", id, e),
        }
    }

    let waveform = waveform_computer.finish();
    let actual_duration_ms = if sample_rate > 0 {
        (mono_acc.len() as u64 * 1000) / sample_rate as u64
    } else {
        0
    };

    let source_exists = if let Ok(mut sources) = shared.sources.lock() {
        if let Some(source) = sources.get_mut(&id) {
            source.decode_complete = true;
            source.duration_ms = actual_duration_ms;
            println!(
                "[AudioEngine] Parallel decode complete for source {}: {} samples, {}ms, {} workers, took {:?}",
                id, source.samples.len(), actual_duration_ms, workers, t0.elapsed()
            );
            true
        } else {
            false
        }
    } else {
        false
    };

    if source_exists {
        if let Some(app) = TAURI_APP.get() {
            let _ = app.emit("audio_waveform", AudioWaveformPayload::new(id, waveform));
            let _ = app.emit("audio_duration", AudioDurationPayload {
                id,
                duration_ms: actual_duration_ms,
            });
        }
    }
}

/// Sequential decode worker: decodes audio packets progressively and appends
/// decoded samples to the source in batches. When complete, triggers FFT
/// waveform computation and emits actual duration.
fn sequential_stream_decode(id: u32, input: &AudioInput, sample_rate: u32, shared: &SharedState) {
    let t0 = std::time::Instant::now();
    let mut cursor = match PacketCursor::open(input) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[AudioEngine] Decoder failed to open source {}: {}", id, e);
            mark_decode_complete(id, shared);
            return;
        }
    };

    let mut batch = Vec::with_capacity(DECODE_BATCH_SIZE);
    // A mono mix of everything decoded: the waveform's input and the true duration.
    let mut all_decoded = Vec::new();
    let mut waveform_computer = WaveformComputer::new(sample_rate);

    while let Some((samples, channels, _)) = cursor.next() {
        append_packet_frames(samples, channels, 0, samples.len() / channels, &mut batch, &mut all_decoded);
        // Flush in batches to keep lock contention low.
        if batch.len() >= DECODE_BATCH_SIZE {
            if !flush_decode_batch(id, &mut batch, shared) {
                return; // Source was removed, stop decoding
            }
            waveform_computer.process(&all_decoded);
        }
    }

    // Flush remaining samples + process final FFT frames
    flush_decode_batch(id, &mut batch, shared);
    waveform_computer.process(&all_decoded);
    let waveform = waveform_computer.finish();

    // Mark decode complete and update actual duration (brief lock, no cloning)
    let actual_duration_ms = if sample_rate > 0 {
        (all_decoded.len() as u64 * 1000) / sample_rate as u64
    } else {
        0
    };

    let source_exists = if let Ok(mut sources) = shared.sources.lock() {
        if let Some(source) = sources.get_mut(&id) {
            source.decode_complete = true;
            source.duration_ms = actual_duration_ms;
            println!(
                "[AudioEngine] Streaming decode complete for source {}: {} samples, {}ms, took {:?}",
                id, source.samples.len(), actual_duration_ms, t0.elapsed()
            );
            true
        } else {
            false
        }
    } else {
        false
    };

    // Emit waveform + duration immediately — no separate FFT thread needed
    if source_exists {
        if let Some(app) = TAURI_APP.get() {
            let _ = app.emit("audio_waveform", AudioWaveformPayload::new(id, waveform));
            let _ = app.emit("audio_duration", AudioDurationPayload {
                id,
                duration_ms: actual_duration_ms,
            });
        }
    }
}

/// Flush a batch of decoded samples into the source. Returns false if source was removed.
fn flush_decode_batch(id: u32, batch: &mut Vec<f32>, shared: &SharedState) -> bool {
    if batch.is_empty() {
        return true;
    }
    if let Ok(mut sources) = shared.sources.lock() {
        if let Some(source) = sources.get_mut(&id) {
            source.samples.extend_from_slice(batch);
            batch.clear();
            true
        } else {
            false // Source was removed
        }
    } else {
        false // Lock poisoned
    }
}

/// Mark a source as decode-complete (used on error paths)
fn mark_decode_complete(id: u32, shared: &SharedState) {
    if let Ok(mut sources) = shared.sources.lock() {
        if let Some(source) = sources.get_mut(&id) {
            source.decode_complete = true;
        }
    }
}

// ============================================================================
// FFT waveform computation (incremental — processes samples as they arrive)
// ============================================================================

/// Incremental FFT waveform computer: fed as samples arrive, whole when they stop.
struct WaveformComputer {
    fft: std::sync::Arc<dyn rustfft::Fft<f32>>,
    bin_ranges: Vec<(usize, usize)>,
    hop_size: usize,
    prev_frame: Vec<f32>,
    fft_buffer: Vec<rustfft::num_complex::Complex<f32>>,
    /// Each frame's band levels in dB, normalised once the whole file is known.
    levels: Vec<f32>,
    cursor: usize, // next sample index in the full stream to process
}

/// How far above the loudest band's ceiling a quiet band may be lifted: enough to even out
/// a voice's tilt toward the bass, not so much that near-silent treble reads as activity.
const BAND_MAX_LIFT_DB: f32 = 32.0;
/// The narrowest range a band is stretched over, so a steady tone doesn't flicker.
const BAND_MIN_RANGE_DB: f32 = 20.0;
/// The widest, so a band's rare dropouts don't flatten everything else it does.
const BAND_MAX_RANGE_DB: f32 = 48.0;
/// No band's ceiling sits below this: a near-silent file (or stretch of one) stays flat
/// rather than having its noise floor stretched into movement.
const SILENCE_CEILING_DB: f32 = -45.0;

impl WaveformComputer {
    fn new(sample_rate: u32) -> Self {
        use rustfft::FftPlanner;

        let hop_size = if sample_rate >= WAVEFORM_FPS {
            (sample_rate / WAVEFORM_FPS) as usize
        } else {
            1
        };

        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_WINDOW_SIZE);

        // Precompute log-spaced frequency bin boundaries
        let nyquist = sample_rate as f32 / 2.0;
        let min_freq = 100.0_f32;
        let max_freq = 8000.0_f32.min(nyquist);
        let log_min = min_freq.log10();
        let log_max = max_freq.log10();
        let half_window = FFT_WINDOW_SIZE / 2;

        let bin_ranges: Vec<(usize, usize)> = (0..WAVEFORM_BINS)
            .map(|bin| {
                let log_freq_start = log_min + (log_max - log_min) * (bin as f32 / WAVEFORM_BINS as f32);
                let log_freq_end = log_min + (log_max - log_min) * ((bin + 1) as f32 / WAVEFORM_BINS as f32);
                let freq_start = 10.0f32.powf(log_freq_start);
                let freq_end = 10.0f32.powf(log_freq_end);
                let bin_start = ((freq_start / nyquist) * half_window as f32).floor() as usize;
                let bin_end = ((freq_end / nyquist) * half_window as f32).ceil() as usize;
                (bin_start.min(half_window), bin_end.min(half_window).max(bin_start.min(half_window) + 1))
            })
            .collect();

        WaveformComputer {
            fft,
            bin_ranges,
            hop_size,
            prev_frame: vec![0.0f32; WAVEFORM_BINS],
            fft_buffer: vec![rustfft::num_complex::Complex::new(0.0f32, 0.0f32); FFT_WINDOW_SIZE],
            levels: Vec::new(),
            cursor: 0,
        }
    }

    /// Process all available FFT frames from the sample buffer.
    /// `samples` is everything fed so far; the cursor remembers where the last call stopped.
    fn process(&mut self, samples: &[f32]) {
        let hann = get_hann_window();

        while self.cursor + FFT_WINDOW_SIZE <= samples.len() {
            // Apply Hann window and fill FFT buffer
            for i in 0..FFT_WINDOW_SIZE {
                self.fft_buffer[i] = rustfft::num_complex::Complex::new(
                    samples[self.cursor + i] * hann[i], 0.0,
                );
            }

            // Run FFT in-place
            self.fft.process(&mut self.fft_buffer);

            // Log-bin magnitudes to WAVEFORM_BINS bands
            for (bin, &(bin_start, bin_end)) in self.bin_ranges.iter().enumerate() {
                let mut sum = 0.0f32;
                let count = bin_end - bin_start;
                for j in bin_start..bin_end {
                    sum += self.fft_buffer[j].norm_sqr();
                }
                let magnitude_sq = if count > 0 { sum / count as f32 } else { 0.0 };

                let smoothed = SMOOTHING_FACTOR * self.prev_frame[bin]
                    + (1.0 - SMOOTHING_FACTOR) * magnitude_sq;
                self.prev_frame[bin] = smoothed;

                self.levels.push(10.0 * (smoothed.max(1e-20)).log10());
            }

            self.cursor += self.hop_size;
        }
    }

    /// Process what `pending` holds and let go of what no later frame needs, so a whole
    /// file can pass through without being kept.
    fn feed(&mut self, pending: &mut Vec<f32>) {
        self.process(pending);
        let used = self.cursor.min(pending.len());
        pending.drain(..used);
        self.cursor -= used;
    }

    /// Consume the computer and return the final waveform data.
    ///
    /// A fixed dB window makes every file lean the same way: voices and most music carry
    /// far more energy low down, so the bass bands stand tall and the treble never moves,
    /// and a loud master sits near the top of the window everywhere. Instead each band is
    /// stretched over its own quiet-to-loud range across the file, within limits (see the
    /// BAND_* constants), so every band moves with what it actually does.
    fn finish(self) -> Vec<u8> {
        normalise_levels(&self.levels, BAND_MAX_LIFT_DB)
    }
}

/// See [`WaveformComputer::finish`]: each band over its own range, `max_lift` dB at most
/// above the loudest band's ceiling.
fn normalise_levels(levels: &[f32], max_lift: f32) -> Vec<u8> {
    if levels.is_empty() {
        return vec![0u8; WAVEFORM_BINS]; // at least one frame of silence
    }
    let frames = levels.len() / WAVEFORM_BINS;
    // One reused column and a partial selection: an hour of levels is tens of MB, and only
    // two ranks per band are ever read.
    let mut column: Vec<f32> = Vec::with_capacity(frames);
    let mut percentile = |bin: usize, p: f32| -> f32 {
        column.clear();
        column.extend((0..frames).map(|f| levels[f * WAVEFORM_BINS + bin]));
        let rank = ((frames - 1) as f32 * p) as usize;
        *column.select_nth_unstable_by(rank, |a, b| a.total_cmp(b)).1
    };
    let peaks: Vec<f32> = (0..WAVEFORM_BINS).map(|bin| percentile(bin, 0.97)).collect();
    // The loudest band's own ceiling: a percentile over every band would sink toward the
    // quiet majority and let them be stretched to full scale.
    let loudest = peaks.iter().copied().fold(f32::MIN, f32::max);
    let bands: Vec<(f32, f32)> = peaks
        .iter()
        .enumerate()
        .map(|(bin, &peak)| {
            let ceiling = peak.max(loudest - max_lift).max(SILENCE_CEILING_DB);
            let floor = percentile(bin, 0.2)
                .min(ceiling - BAND_MIN_RANGE_DB)
                .max(ceiling - BAND_MAX_RANGE_DB);
            (floor, ceiling)
        })
        .collect();
    levels
        .iter()
        .enumerate()
        .map(|(i, db)| {
            let (floor, ceiling) = bands[i % WAVEFORM_BINS];
            (((db - floor) / (ceiling - floor)).clamp(0.0, 1.0) * 255.0) as u8
        })
        .collect()
}

/// Precompute FFT waveform for a complete sample buffer (batch mode).
/// Used by `load_from_samples_internal` for WAV files and voice recordings.
fn precompute_fft_waveform(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let mut computer = WaveformComputer::new(sample_rate);
    computer.process(samples);
    computer.finish()
}



#[cfg(test)]
mod waveform_normalise_tests {
    #[test]
    fn a_waveform_fed_in_pieces_matches_one_fed_whole() {
        let rate = 44_100;
        let samples: Vec<f32> = (0..rate * 3).map(|i| ((i as f32) * 0.031).sin() * ((i as f32) * 0.0007).cos()).collect();
        let mut whole = WaveformComputer::new(rate as u32);
        whole.process(&samples);
        let mut pieces = WaveformComputer::new(rate as u32);
        let mut pending = Vec::new();
        for chunk in samples.chunks(7_919) {
            pending.extend_from_slice(chunk);
            pieces.feed(&mut pending);
        }
        assert_eq!(whole.levels.len(), pieces.levels.len());
        assert!(whole.levels.iter().zip(&pieces.levels).all(|(a, b)| (a - b).abs() < 1e-4));
    }
    use super::*;

    /// Frames of band levels in dB: `level(frame, band)`.
    fn levels(frames: usize, level: impl Fn(usize, usize) -> f32) -> Vec<f32> {
        (0..frames).flat_map(|f| (0..WAVEFORM_BINS).map(move |b| (f, b))).map(|(f, b)| level(f, b)).collect()
    }

    fn band_mean(wave: &[u8], band: usize) -> f32 {
        let col: Vec<f32> = wave.chunks(WAVEFORM_BINS).map(|f| f[band] as f32).collect();
        col.iter().sum::<f32>() / col.len() as f32
    }

    #[test]
    fn a_spectrum_tilted_toward_the_bass_comes_out_level() {
        // 24 dB quieter at the top than the bottom, every band pulsing the same way.
        let tilted = levels(300, |f, b| -20.0 - b as f32 * 24.0 / WAVEFORM_BINS as f32 + if f % 10 < 5 { 0.0 } else { -20.0 });
        let wave = normalise_levels(&tilted, BAND_MAX_LIFT_DB);
        let (low, high) = (band_mean(&wave, 2), band_mean(&wave, WAVEFORM_BINS - 3));
        assert!((low - high).abs() < 8.0, "bass {low} vs treble {high}: the tilt should be gone");
        assert!(wave.iter().any(|&v| v > 240) && wave.iter().any(|&v| v < 15), "each band uses its whole range");
    }

    #[test]
    fn silence_stays_flat() {
        let quiet = levels(120, |f, b| -90.0 + ((f * 7 + b * 3) % 5) as f32);
        // Under the player's resting size, so it never reads as movement.
        assert!(normalise_levels(&quiet, BAND_MAX_LIFT_DB).iter().all(|&v| v < 30), "a noise floor must stay near the bottom");
    }

    #[test]
    fn a_band_that_barely_sounds_is_not_blown_up() {
        // One loud band, the rest 50 dB down: lifting them to full scale would fake activity.
        let sparse = levels(200, |f, b| if b == 10 { -10.0 + (f % 7) as f32 } else { -60.0 + (f % 3) as f32 });
        let wave = normalise_levels(&sparse, BAND_MAX_LIFT_DB);
        assert!(band_mean(&wave, 40) < 40.0, "a band far below the loudest stays low, not stretched to full scale");
    }
}


#[cfg(test)]
mod window_tests {
    use super::*;

    const RATE: u32 = 8_000;
    const SECS: u32 = 60;

    /// A mono 16-bit WAV whose every sample names its own frame (mod 30000), so any window
    /// can be checked against the place it claims to hold.
    fn stamped_wav() -> Vec<u8> {
        let frames = RATE * SECS;
        let data_len = frames * 2;
        let mut b = Vec::with_capacity(44 + data_len as usize);
        b.extend(b"RIFF");
        b.extend((36 + data_len).to_le_bytes());
        b.extend(b"WAVEfmt ");
        b.extend(16u32.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(RATE.to_le_bytes());
        b.extend((RATE * 2).to_le_bytes());
        b.extend(2u16.to_le_bytes());
        b.extend(16u16.to_le_bytes());
        b.extend(b"data");
        b.extend(data_len.to_le_bytes());
        for f in 0..frames {
            b.extend(((f % 30_000) as i16).to_le_bytes());
        }
        b
    }

    #[test]
    fn a_short_wav_is_unpacked_whole_and_a_long_one_plays_from_a_window() {
        let plain = stamped_wav();
        let mut long = plain.clone();
        long.extend_from_within(44..);
        let data_len = (long.len() - 44) as u32;
        long[4..8].copy_from_slice(&(36 + data_len).to_le_bytes());
        long[40..44].copy_from_slice(&data_len.to_le_bytes());
        for (tag, bytes, windowed) in [("short", plain, false), ("long", long, true)] {
            let path = std::env::temp_dir().join(format!("vector-wav-load-{}-{tag}.wav", std::process::id()));
            std::fs::write(&path, &bytes).unwrap();
            let engine = AudioEngine::create().unwrap();
            let r = engine.load_from_file(&AudioInput::File(path.clone())).unwrap();
            assert_eq!(r.duration_ms, (bytes.len() as u64 - 44) / 2 * 1000 / RATE as u64, "{tag}");
            assert_eq!(engine.shared.sources.lock().unwrap()[&r.id].stream.is_some(), windowed, "{tag}");
            engine.stop(r.id).unwrap();
            let _ = std::fs::remove_file(&path);
        }
    }

    #[test]
    fn a_wav_length_comes_from_its_headers_past_any_chunk_before_the_data() {
        let plain = stamped_wav();
        // An odd-sized LIST chunk between fmt and data, padded to even as RIFF requires.
        let mut listed = plain[..36].to_vec();
        listed.extend(b"LIST");
        listed.extend(5u32.to_le_bytes());
        listed.extend(b"INFO!\0");
        listed.extend(&plain[36..]);
        for (tag, bytes) in [("plain", plain), ("listed", listed)] {
            let path = std::env::temp_dir().join(format!("vector-wav-probe-{}-{tag}.wav", std::process::id()));
            std::fs::write(&path, bytes).unwrap();
            assert_eq!(wav_header(&AudioInput::File(path.clone())), Some((SECS as u64 * 1000, 1)), "{tag}");
            let _ = std::fs::remove_file(&path);
        }
    }

    fn frame_of(sample: f32) -> u32 {
        (sample * 32_768.0).round() as u32
    }

    fn shared_with(ctl: &Arc<StreamCtl>) -> Arc<SharedState> {
        let (tx, _rx) = mpsc::channel();
        let shared = Arc::new(SharedState {
            sources: std::sync::Mutex::new(HashMap::new()),
            live: std::sync::RwLock::new(Vec::new()),
            reference: std::sync::RwLock::new(None),
            device_sample_rate: AtomicU32::new(RATE),
            next_id: AtomicU32::new(2),
            ended_tx: tx,
        });
        shared.sources.lock().unwrap().insert(1, AudioSource {
            id: 1,
            samples: Vec::with_capacity(window_capacity(RATE, 1)),
            src_channels: 1,
            source_sample_rate: RATE,
            rate_ratio: 1.0,
            position: 0.0,
            playing: false,
            volume: 1.0,
            duration_ms: SECS as u64 * 1000,
            oneshot: false,
            crossfade: None,
            decode_complete: false,
            base_frame: 0,
            stream: Some(Arc::clone(ctl)),
            window_gen: 0,
            pending_seek: None,
            idle_since: None,
        });
        shared
    }

    /// Wait until the window starts at `base` and holds the playhead, then check that what it
    /// holds really is that stretch of the file.
    fn settles_at(shared: &SharedState, base: u64) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            {
                let sources = shared.sources.lock().unwrap();
                let src = sources.get(&1).unwrap();
                let len = src.samples.len() as u64;
                if src.base_frame == base && len > 0 && src.pending_seek.is_none() {
                    for (k, s) in src.samples.iter().enumerate().step_by(997) {
                        assert_eq!(frame_of(*s), ((base + k as u64) % 30_000) as u32, "sample {k} after base {base}");
                    }
                    if base + len > src.position as u64 {
                        return;
                    }
                }
            }
            assert!(std::time::Instant::now() < deadline, "window never settled at {base}");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn a_window_follows_seeks_trims_and_ends_with_its_source() {
        let ctl = Arc::new(StreamCtl {
            redirected: std::sync::atomic::AtomicBool::new(false),
            wake: (std::sync::Mutex::new(false), std::sync::Condvar::new()),
        });
        let shared = shared_with(&ctl);
        let wav = std::env::temp_dir().join(format!("vector-window-{}.wav", std::process::id()));
        std::fs::write(&wav, stamped_wav()).unwrap();
        let worker = {
            let (shared, ctl, input) = (Arc::clone(&shared), Arc::clone(&ctl), AudioInput::File(wav.clone()));
            std::thread::spawn(move || window_decode_worker(1, &input, 1, RATE, ctl, &shared))
        };
        settles_at(&shared, 0);

        // Two seeks before the decoder wakes: the second must win, never the first.
        {
            let mut sources = shared.sources.lock().unwrap();
            let src = sources.get_mut(&1).unwrap();
            for secs in [40u64, 10] {
                src.position = (secs * RATE as u64) as f64;
                redirect_window(src, secs * RATE as u64);
            }
        }
        settles_at(&shared, 10 * RATE as u64);

        // Playing on past the trim point lets the start of the window go, and nothing else.
        let played = (10 + WINDOW_TRIM_SECS + 2) * RATE as u64;
        shared.sources.lock().unwrap().get_mut(&1).unwrap().position = played as f64;
        ctl.nudge();
        settles_at(&shared, played - WINDOW_BEHIND_SECS * RATE as u64);

        shared.sources.lock().unwrap().remove(&1);
        ctl.nudge();
        worker.join().unwrap();
        let _ = std::fs::remove_file(&wav);
    }

    /// Every frame of the file, decoded straight through.
    fn whole(path: &std::path::Path) -> Vec<f32> {
        let mut cursor = PacketCursor::open(&AudioInput::File(path.into())).unwrap();
        let (mut out, mut mono) = (Vec::new(), Vec::new());
        while let Some((samples, channels, _)) = cursor.next() {
            append_packet_frames(samples, channels, 0, samples.len() / channels, &mut out, &mut mono);
        }
        out
    }

    /// Plays `path` from its window beside a whole decode of it, through the real mixer, and
    /// returns the largest difference between the two outputs, with where it was.
    /// `seeks`: at this output buffer, to this millisecond.
    fn windowed_against_whole(path: &std::path::Path, device_rate: u32, seeks: &[(usize, u64)]) -> (f32, f64) {
        const FRAMES: usize = 480;
        let engine = AudioEngine::create().unwrap();
        engine.shared.device_sample_rate.store(device_rate, Ordering::Release);
        let id = engine.load_streaming(&AudioInput::File(path.into())).unwrap().id;
        let full = AudioEngine::create().unwrap();
        {
            let sources = engine.shared.sources.lock().unwrap();
            let src = &sources[&id];
            assert!(src.stream.is_some(), "not windowed");
            full.shared.sources.lock().unwrap().insert(id, AudioSource {
                id,
                samples: whole(path),
                src_channels: src.src_channels,
                source_sample_rate: src.source_sample_rate,
                rate_ratio: src.rate_ratio,
                position: 0.0,
                playing: true,
                volume: 1.0,
                duration_ms: src.duration_ms,
                oneshot: false,
                crossfade: None,
                decode_complete: true,
                base_frame: 0,
                stream: None,
                window_gen: 0,
                pending_seek: None,
                idle_since: None,
            });
        }
        engine.play(id).unwrap();
        let (mut a, mut b) = ([0f32; FRAMES * 2], [0f32; FRAMES * 2]);
        let mut worst = (0f32, 0f64);
        for buffer in 0.. {
            if let Some((_, ms)) = seeks.iter().find(|(at, _)| *at == buffer) {
                engine.seek(id, *ms).unwrap();
                let (at, fade) = {
                    let sources = engine.shared.sources.lock().unwrap();
                    let src = &sources[&id];
                    (src.position, src.crossfade.as_ref().map(|c| Crossfade { old_position: c.old_position, remaining: c.remaining }))
                };
                let mut sources = full.shared.sources.lock().unwrap();
                let src = sources.get_mut(&id).unwrap();
                (src.position, src.crossfade) = (at, fade);
            }
            // The mixer outruns real time here: only a decoder that never gets there is a fault.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
            let position = loop {
                {
                    let sources = engine.shared.sources.lock().unwrap();
                    let src = &sources[&id];
                    let held = src.base_frame as f64 + (src.samples.len() / src.src_channels) as f64;
                    if src.pending_seek.is_none() && (src.decode_complete || held > src.position + FRAMES as f64 * src.rate_ratio + 3.0) {
                        break src.position;
                    }
                    src.stream.as_ref().unwrap().nudge();
                }
                assert!(std::time::Instant::now() < deadline, "the window never reached its playhead");
                std::thread::sleep(std::time::Duration::from_micros(200));
            };
            // A buffer lost to a busy test machine is another test's business.
            let moved = |e: &AudioEngine| {
                let sources = e.shared.sources.lock().unwrap();
                sources[&id].position != position || !sources[&id].playing
            };
            while { mixer_callback(&mut a, &engine.shared, 2); !moved(&engine) } {}
            mixer_callback(&mut b, &full.shared, 2);
            for (x, y) in a.iter().zip(&b) {
                if (x - y).abs() > worst.0 {
                    worst = ((x - y).abs(), position / engine.shared.sources.lock().unwrap()[&id].source_sample_rate as f64);
                }
            }
            let playing = |e: &AudioEngine| e.shared.sources.lock().unwrap()[&id].playing;
            if !playing(&full) || !playing(&engine) {
                assert_eq!(playing(&full), playing(&engine), "one ended first, at {position}");
                break;
            }
        }
        engine.stop(id).unwrap();
        worst
    }

    /// Seeks out of the window both ways, inside it both ways, twice at once, and near the end.
    const SEEKS: [(usize, u64); 9] =
        [(700, 97_013), (1500, 98_777), (2300, 97_500), (2900, 31_111), (4300, 60_000), (4301, 5), (6500, 120_001), (6900, 77_777), (8200, 141_357)];

    #[test]
    #[ignore = "needs AUDIO_FIXTURES, a folder of songs over 90 s (AAC without noise substitution: its noise is random)"]
    fn a_windowed_song_plays_sample_for_sample_as_a_whole_one() {
        let dir = std::env::var("AUDIO_FIXTURES").unwrap();
        let mut paths: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
        paths.sort();
        let runs: Vec<_> = paths
            .into_iter()
            .map(|path| {
                std::thread::spawn(move || {
                    let mut bad = Vec::new();
                    for (label, rate, seeks) in [("through", 44_100, &SEEKS[..0]), ("resampled", 48_000, &SEEKS[..0]), ("seeks", 48_000, &SEEKS[..]), ("half rate", 88_200, &SEEKS[..]), ("double rate", 22_050, &SEEKS[..4])] {
                        let run = std::panic::catch_unwind(|| windowed_against_whole(&path, rate, seeks));
                        let name = path.file_name().unwrap().to_string_lossy().into_owned();
                        match run {
                            Ok((worst, at)) => {
                                eprintln!("CMP {name} {label}: worst {worst:.7} at {at:.3} s");
                                if worst > 1e-4 {
                                    bad.push(format!("{name} {label}"));
                                }
                            }
                            Err(_) => bad.push(format!("{name} {label} failed")),
                        }
                    }
                    bad
                })
            })
            .collect();
        let bad: Vec<String> = runs.into_iter().flat_map(|t| t.join().unwrap()).collect();
        assert!(bad.is_empty(), "{bad:?}");
    }

    /// A file decoded in segments on several threads joins them without a seam.
    #[test]
    #[ignore = "needs AUDIO_FIXTURES, a folder of songs over 90 s"]
    fn a_song_decoded_in_segments_matches_one_decoded_whole() {
        let mut bad = Vec::new();
        for path in std::fs::read_dir(std::env::var("AUDIO_FIXTURES").unwrap()).unwrap().flatten().map(|e| e.path()) {
            let input = AudioInput::File(path.clone());
            let (rate, channels, _) = probe_audio_metadata(&input).unwrap();
            let full = whole(&path);
            let cancel = std::sync::atomic::AtomicBool::new(false);
            for start in [12u64, 41, 77].map(|s| s * rate as u64 + 123) {
                let part = decode_segment(&input, rate, start, start + rate as u64, None, &cancel).unwrap().samples;
                let at = start as usize * channels.min(2);
                let worst = part.iter().zip(&full[at..]).map(|(a, b)| (a - b).abs()).fold(0., f32::max);
                eprintln!("CMP segment {:?} {start}: {worst:.7}", path.file_name().unwrap());
                if worst > 1e-4 || part.len() != rate as usize * channels.min(2) {
                    bad.push((path.clone(), start));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }

    /// Buffers the mixer left silent because something else held the sources, over a song
    /// played at twenty times its speed: as many locks and callbacks as the real one.
    #[test]
    #[ignore = "needs AUDIO_FIXTURES, a folder of songs over 90 s"]
    fn a_song_is_never_silenced_by_its_own_decoder() {
        let path = std::path::Path::new(&std::env::var("AUDIO_FIXTURES").unwrap()).join("pcm.wav");
        let engine = AudioEngine::create().unwrap();
        engine.shared.device_sample_rate.store(44_100, Ordering::Release);
        let id = engine.load_streaming(&AudioInput::File(path)).unwrap().id;
        engine.play(id).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1500));
        let mut out = [0f32; 512];
        let (mut buffers, mut stalled) = (0, 0);
        let mut before = 0.0;
        loop {
            mixer_callback(&mut out, &engine.shared, 2);
            buffers += 1;
            {
                let sources = engine.shared.sources.lock().unwrap();
                let src = &sources[&id];
                if !src.playing {
                    break;
                }
                if src.position == before {
                    stalled += 1;
                }
                before = src.position;
            }
            std::thread::sleep(std::time::Duration::from_micros(230));
        }
        eprintln!("CMP stalled {stalled} of {buffers} buffers");
        assert_eq!(stalled, 0);
    }
}

#[cfg(test)]
mod live_mix_tests {
    use super::*;

    fn mix(channels: usize, frames: usize, lr: (f32, f32)) -> (Vec<f32>, Vec<f32>) {
        mix_calls(channels, frames, &[lr])
    }

    /// What the speaker and the echo reference get with each of `calls` sounding at once.
    fn mix_calls(channels: usize, frames: usize, calls: &[(f32, f32)]) -> (Vec<f32>, Vec<f32>) {
        let (tx, _rx) = mpsc::channel();
        let links: Vec<Arc<LiveLink>> = calls
            .iter()
            .map(|lr| {
                let link = Arc::new(LiveLink {
                    play: crate::calls::ring::SpscRing::new(4096),
                    gain: AtomicU32::new(1f32.to_bits()),
                    share_play: crate::calls::ring::SpscRing::new(4096),
                    share_tap: crate::calls::ring::SpscRing::new(4096),
                    share_gain: AtomicU32::new(1f32.to_bits()),
                });
                link.play.push(&(0..frames).flat_map(|_| [lr.0, lr.1]).collect::<Vec<f32>>());
                link
            })
            .collect();
        let reference = Arc::new(crate::calls::ring::SpscRing::new(4096));
        let shared = SharedState {
            sources: std::sync::Mutex::new(HashMap::new()),
            live: std::sync::RwLock::new(links),
            reference: std::sync::RwLock::new(Some(Arc::clone(&reference))),
            device_sample_rate: AtomicU32::new(48_000),
            next_id: AtomicU32::new(1),
            ended_tx: tx,
        };
        let mut out = vec![0f32; frames * channels];
        mixer_callback(&mut out, &shared, channels);
        let mut tap = vec![0f32; frames];
        let n = reference.pop(&mut tap);
        tap.truncate(n);
        (out, tap)
    }

    #[test]
    fn two_calls_sound_together_and_the_canceller_hears_both() {
        let close = |a: f32, b: f32| (a - b).abs() < 1e-6;
        let (out, tap) = mix_calls(2, 300, &[(0.2, 0.0), (0.0, -0.1)]);
        assert!(out.chunks_exact(2).all(|lr| close(lr[0], 0.2) && close(lr[1], -0.1)));
        assert!(tap.len() == 300 && tap.iter().all(|t| close(*t, 0.05)));
        // Two loud at once bend toward full scale instead of clipping flat.
        let (loud, _) = mix_calls(2, 4, &[(0.7, 0.7), (0.7, 0.7)]);
        assert!(loud.iter().all(|s| *s > 0.8 && *s <= 1.0));
    }

    #[test]
    fn a_calls_left_and_right_land_on_the_devices_channels() {
        let g = crate::calls::settings::speaker_gain();
        let (l, r) = (0.4 * g, -0.2 * g);
        let close = |a: f32, b: f32| (a - b).abs() < 1e-5;

        let (out, tap) = mix(2, 300, (0.4, -0.2));
        assert!(out.chunks_exact(2).all(|f| close(f[0], l) && close(f[1], r)), "stereo: each side its own");
        assert!(tap.len() == 300 && tap.iter().all(|t| close(*t, (l + r) / 2.0)), "the canceller hears the mono mix");

        let (out, tap) = mix(1, 300, (0.4, -0.2));
        assert!(out.iter().all(|s| close(*s, (l + r) / 2.0)), "a mono device plays both sides");
        assert!(tap.iter().all(|t| close(*t, (l + r) / 2.0)));

        let (out, _) = mix(6, 300, (0.4, -0.2));
        for f in out.chunks_exact(6) {
            assert!(close(f[0], l) && close(f[1], r), "front left and right");
            assert!(f[2..].iter().all(|s| close(*s, (l + r) / 2.0)), "the rest get both: {f:?}");
        }

        // More than one block of the callback, so the frame index carries across blocks.
        let (out, _) = mix(2, 1200, (0.4, -0.2));
        assert!(out.chunks_exact(2).all(|f| close(f[0], l) && close(f[1], r)));
    }
}

#[cfg(test)]
mod waveform_payload_tests {
    use super::*;

    #[test]
    fn a_long_waveform_pools_to_the_frame_cap_keeping_its_peaks() {
        let frames = MAX_WAVEFORM_FRAMES * 2 + 1;
        let mut levels = vec![10u8; frames * WAVEFORM_BINS];
        levels[(frames - 1) * WAVEFORM_BINS + 5] = 250;   // a lone peak in the last frame
        let p = AudioWaveformPayload::new(7, levels);
        let bytes = vector_core::simd::base64::STANDARD.decode_to_vec(&p.waveform).unwrap();
        assert!(bytes.len() / WAVEFORM_BINS <= MAX_WAVEFORM_FRAMES);
        assert_eq!(p.waveform_fps, WAVEFORM_FPS as f32 / 3.0);
        assert_eq!(bytes[bytes.len() - WAVEFORM_BINS + 5], 250);
    }

    #[test]
    fn a_short_waveform_travels_whole() {
        let p = AudioWaveformPayload::new(7, vec![1, 2, 3, 4].repeat(WAVEFORM_BINS));
        assert_eq!(vector_core::simd::base64::STANDARD.decode_to_vec(&p.waveform).unwrap().len(), 4 * WAVEFORM_BINS);
        assert_eq!(p.waveform_fps, WAVEFORM_FPS as f32);
    }
}

#[cfg(test)]
mod resume_tests {
    use super::{resume_plan, Resume};

    #[test]
    fn a_resume_reopens_only_when_nothing_is_held_or_the_device_moved() {
        assert_eq!(resume_plan(false, "", "Speakers"), Resume::Reopen, "the first sound opens the output");
        assert_eq!(resume_plan(true, "Speakers", "Speakers"), Resume::Play);
        assert_eq!(resume_plan(true, "Speakers", "Headphones"), Resume::Reopen, "moved while nothing polled");
        assert_eq!(resume_plan(true, "Speakers", ""), Resume::Play, "a failed lookup is not a move");
    }
}

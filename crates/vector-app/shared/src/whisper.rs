use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use futures_util::StreamExt;
use sha2::Digest as _;
use vector_whisper::{Params, Strategy, Transcript, Whisper, heads};
use tauri::{AppHandle, Runtime, Manager, Emitter};
use serde::Serialize;

/// Cancellation flag for in-progress model downloads
static DOWNLOAD_CANCELLED: AtomicBool = AtomicBool::new(false);

/// The loaded model, kept so its weights aren't read again for every transcription.
struct CachedWhisperCtx {
    model_path: String,
    model: Whisper,
    /// Desktop keeps the state as well, with its buffers. Not after a beam retry, which grows its
    /// cache sevenfold; and Android makes one per transcription, so an idle phone holds none.
    state: Option<vector_whisper::State>,
    gpu: bool,
}

/// Set by the client: whether the GPU has this many bytes free now. A game can leave it too
/// little, and running out mid-load is worse than running on the processor.
pub static GPU_ROOM: std::sync::OnceLock<fn(usize) -> bool> = std::sync::OnceLock::new();

static WHISPER_CTX_CACHE: Mutex<Option<CachedWhisperCtx>> = Mutex::new(None);

/// Set at quit: a running transcription stops at the engine's next check, within milliseconds,
/// and lets go of the model.
pub static WHISPER_ABORT: AtomicBool = AtomicBool::new(false);

/// The flag that stops the window being read now; set while the cache lock is held.
static ACTIVE_CANCEL: Mutex<Option<std::sync::Arc<AtomicBool>>> = Mutex::new(None);

struct ActiveCancel;
impl ActiveCancel {
    fn set(flag: Option<std::sync::Arc<AtomicBool>>) -> Self {
        *ACTIVE_CANCEL.lock().unwrap_or_else(|e| e.into_inner()) = flag;
        ActiveCancel
    }
}
impl Drop for ActiveCancel {
    fn drop(&mut self) {
        *ACTIVE_CANCEL.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

fn aborted() -> bool {
    WHISPER_ABORT.load(Ordering::Relaxed)
        || ACTIVE_CANCEL.try_lock().is_ok_and(|g| g.as_ref().is_some_and(|c| c.load(Ordering::Relaxed)))
}

/// Weights and GPU buffers stay resident only through a burst of use.
const WHISPER_CTX_TTL: std::time::Duration = std::time::Duration::from_secs(3 * 60);

/// Millis since `WHISPER_EPOCH` when a transcription last released the context.
static WHISPER_LAST_USED_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static WHISPER_EPOCH: std::sync::LazyLock<std::time::Instant> = std::sync::LazyLock::new(std::time::Instant::now);

/// Stamps the last use when dropped, which is while the cache lock is still held.
struct StampLastUse;
impl Drop for StampLastUse {
    fn drop(&mut self) {
        WHISPER_LAST_USED_MS.store(WHISPER_EPOCH.elapsed().as_millis() as u64, Ordering::Relaxed);
    }
}

/// Drop the cached context once it has sat idle past the TTL. Never waits on the
/// lock: a held lock means a transcription is running.
pub fn check_ctx_ttl() -> bool {
    check_ctx_idle(WHISPER_CTX_TTL)
}

/// [`check_ctx_ttl`] with the caller's own idle limit.
pub fn check_ctx_idle(ttl: std::time::Duration) -> bool {
    let Ok(mut cache) = WHISPER_CTX_CACHE.try_lock() else { return false };
    if cache.is_none() {
        return false;
    }
    let idle_ms = (WHISPER_EPOCH.elapsed().as_millis() as u64)
        .saturating_sub(WHISPER_LAST_USED_MS.load(Ordering::Relaxed));
    if idle_ms < ttl.as_millis() as u64 {
        return false;
    }
    *cache = None;
    println!("[Maintenance] Whisper context idle {}s - unloaded", idle_ms / 1000);
    true
}

#[derive(Serialize, Clone)]
pub struct TranscriptionSection {
    pub text: String,
    pub at: i64, // millisecond timestamp
    pub confidence: f32, // average token probability (0.0-1.0)
    /// The text's tokens as spoken, in order: a word or part of one each.
    pub tokens: Vec<TimedText>,
}

#[derive(Serialize, Clone)]
pub struct TimedText {
    /// With the space before it, as the segment's text has it.
    pub text: String,
    /// Milliseconds, where the cross-attention alignment (DTW) puts its start.
    pub at: i64,
}

/// The alignment heads that time each token (DTW); each model has its own.
fn alignment_heads(model: &str) -> Option<heads::Heads> {
    Some(match model {
        "small" => heads::SMALL,
        "large-v3" => heads::LARGE_V3,
        _ => return None,
    })
}

/// Large's alignment heads run about a tenth of a second ahead of the speech; in centiseconds.
fn alignment_lag(model: &str) -> i64 {
    if model == "large-v3" { 10 } else { 0 }
}

/// A segment's text tokens with their times; bytes of one character split across tokens stay
/// together.
fn timed_tokens(model: &Whisper, segment: &vector_whisper::Segment, dtw: Option<i64>) -> Vec<TimedText> {
    let mut out = Vec::new();
    let mut held: Vec<u8> = Vec::new();
    let mut held_at = 0i64;
    for token in &segment.tokens {
        if token.id >= model.end_of_text() {
            continue;
        }
        if held.is_empty() {
            let cs = dtw.filter(|_| token.t_dtw >= 0).map_or(token.t0, |lag| token.t_dtw + lag);
            held_at = cs * 10;
        }
        held.extend_from_slice(model.token_bytes(token.id));
        if let Ok(text) = std::str::from_utf8(&held) {
            out.push(TimedText { text: text.to_string(), at: held_at });
            held.clear();
        }
    }
    if !held.is_empty() {
        out.push(TimedText { text: String::from_utf8_lossy(&held).into_owned(), at: held_at });
    }
    out
}

#[derive(Serialize, Clone)]
pub struct TranscriptionResult {
    pub sections: Vec<TranscriptionSection>,
    /// A country for the flag: several languages share one, so it can't name the language.
    pub lang: String,
    /// The detected language itself (ISO 639-1, e.g. "ru"), which can be named.
    pub language: String,
    pub confidence: f32, // overall average confidence across all sections
}

/// The country whose flag stands for a language, by Whisper's id for it.
pub(crate) fn country(id: i32) -> &'static str {
    match id {
            0 => "GB",  1 => "CN",  2 => "DE",  3 => "ES",  4 => "RU",
            5 => "KR",  6 => "FR",  7 => "JP",  8 => "PT",  9 => "TR",
            10 => "PL", 11 => "ES", 12 => "NL", 13 => "SA", 14 => "SE",
            15 => "IT", 16 => "ID", 17 => "IN", 18 => "FI", 19 => "VN",
            20 => "IL", 21 => "UA", 22 => "GR", 23 => "MY", 24 => "CZ",
            25 => "RO", 26 => "DK", 27 => "HU", 28 => "IN", 29 => "NO",
            30 => "TH", 31 => "PK", 32 => "HR", 33 => "BG", 34 => "LT",
            35 => "VA", 36 => "NZ", 37 => "IN", 38 => "GB", 39 => "SK",
            40 => "IN", 41 => "IR", 42 => "LV", 43 => "BD", 44 => "RS",
            45 => "AZ", 46 => "SI", 47 => "IN", 48 => "EE", 49 => "MK",
            50 => "FR", 51 => "ES", 52 => "IS", 53 => "AM", 54 => "NP",
            55 => "MN", 56 => "BA", 57 => "KZ", 58 => "AL", 59 => "TZ",
            60 => "ES", 61 => "IN", 62 => "IN", 63 => "LK", 64 => "KH",
            65 => "ZW", 66 => "NG", 67 => "SO", 68 => "ZA", 69 => "FR",
            70 => "GE", 71 => "BY", 72 => "TJ", 73 => "PK", 74 => "IN",
            75 => "ET", 76 => "IL", 77 => "LA", 78 => "UZ", 79 => "FO",
            80 => "HT", 81 => "AF", 82 => "TM", 83 => "NO", 84 => "MT",
            85 => "IN", 86 => "LU", 87 => "MM", 88 => "CN", 89 => "PH",
            90 => "MG", 91 => "IN", 92 => "RU", 93 => "US", 94 => "CD",
            95 => "NG", 96 => "RU", 97 => "ID", 98 => "ID", 99 => "HK",
            _ => "auto",
    }
}

/// One published model file: nothing else is handed to the engine.
#[derive(Clone, Copy)]
pub struct Published {
    pub bytes: u64,
    pub sha256: &'static str,
}

const SMALL: Published = Published { bytes: 264_464_624, sha256: "15ef255465a6dc582ecf1ec651a4618c7ee2c18c05570bbe46493d248d465ac4" };
const SMALL_STOCK: Published = Published { bytes: 264_464_607, sha256: "49c8fb02b65e6049d5fa6c04f81f53b867b5ec9540406812c643f177317f779f" };
const LARGE: Published = Published { bytes: 1_081_140_203, sha256: "d75795ecff3f83b5faa89d1900604ad8c780abd5739fae406de19f23ecd98ad1" };

/// Whisper model information
#[derive(Serialize, Clone)]
pub struct WhisperModel {
    /// Model name (used in API requests and UI identification)
    pub name: &'static str,
    /// Display name (used in the UI as a simplified name)
    pub display_name: &'static str,
    /// Quantized GGML filename for this platform
    #[serde(skip)]
    pub filename: &'static str,
    /// Primary download URL for this model
    #[serde(skip)]
    pub url: &'static str,
    #[serde(skip)]
    pub published: Published,
    /// Whether this model supports ACFT (dynamic audio_ctx for faster short-audio inference)
    #[serde(skip)]
    pub acft: bool,
    /// Approximate file size in MB for this platform's quantized model
    pub size: usize,
    /// Minimum system RAM required in MB (model + inference buffers + whisper overhead)
    pub ram_required: usize,
    /// Whether this model produces reliable translations (tiny/base are too small)
    pub supports_translate: bool,
}

/// The Whisper models offered beside TinyASR: large for the best transcripts, small for the
/// languages TinyASR lacks. FUTO's ACFT weights for small cost a short note only its own length.
#[cfg(target_os = "android")]
pub const MODELS: [WhisperModel; 1] = [
    WhisperModel { name: "small", display_name: "Whisper Small", filename: "small_acft_q8_0.bin", url: "https://voiceinput.futo.org/VoiceInput/small_acft_q8_0.bin", published: SMALL, acft: true, size: 244, ram_required: 770, supports_translate: true },
];

#[cfg(not(target_os = "android"))]
pub const MODELS: [WhisperModel; 2] = [
    WhisperModel { name: "small", display_name: "Whisper Small", filename: "small_acft_q8_0.bin", url: "https://voiceinput.futo.org/VoiceInput/small_acft_q8_0.bin", published: SMALL, acft: true, size: 264, ram_required: 620, supports_translate: true },
    WhisperModel { name: "large-v3", display_name: "Whisper Large", filename: "ggml-large-v3-q5_0.bin", url: "https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-large-v3-q5_0.bin", published: LARGE, acft: false, size: 1080, ram_required: 2400, supports_translate: true },
];

/// The stock file desktop downloaded before its ACFT one, still used where it is all there is.
fn stock_filename(model: &WhisperModel) -> Option<&'static str> {
    match model.filename {
        _ if cfg!(target_os = "android") => None,
        "small_acft_q8_0.bin" => Some("ggml-small-q8_0.bin"),
        _ => None,
    }
}

/// Models TinyASR replaced, by every file name they were saved under.
const RETIRED_FILES: &[&str] = &["ggml-tiny-q8_0.bin", "base_acft_q8_0.bin", "ggml-base-q8_0.bin", "ggml-medium-q8_0.bin"];

/// Whether a replaced model is still on disk.
pub fn has_retired<R: Runtime>(handle: &AppHandle<R>) -> bool {
    models_dir(handle).is_ok_and(|dir| {
        RETIRED_FILES.iter().map(|f| dir.join(f)).any(|p| p.exists() || aligned::path_for(&p).exists())
    })
}

pub fn remove_retired<R: Runtime>(handle: &AppHandle<R>) {
    let Ok(dir) = models_dir(handle) else { return };
    for path in RETIRED_FILES.iter().map(|f| dir.join(f)) {
        for path in [aligned::path_for(&path), path.with_extension("part"), path] {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Where the model is, or is to be downloaded to.
fn model_file(dir: &std::path::Path, model: &WhisperModel) -> std::path::PathBuf {
    let present = |path: &std::path::Path| path.exists() || aligned::usable(path).is_some();
    let path = dir.join(model.filename);
    match stock_filename(model).map(|name| dir.join(name)) {
        Some(stock) if !present(&path) && present(&stock) => stock,
        _ => path,
    }
}

/// Whether the encoder's context may be cut to the audio's length: only ACFT weights take it.
fn is_acft(path: &str) -> bool {
    std::path::Path::new(path).file_name().and_then(|n| n.to_str()).is_some_and(|n| n.contains("_acft_"))
}

/// Threads for transcription. Phones skip their efficiency cluster: work is split evenly, so
/// every op waits on the slowest core.
pub(crate) fn whisper_threads() -> i32 {
    let all = std::thread::available_parallelism().map(|n| n.get() as i32).unwrap_or(4);
    #[cfg(target_os = "android")]
    {
        // cpu_capacity is the kernel's own performance rating; cpufreq where it is missing
        let read = |file: &str| -> Option<Vec<u64>> {
            (0..all)
                .map(|cpu| std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{cpu}/{file}")).ok()?.trim().parse().ok())
                .collect()
        };
        if let Some(n) = read("cpu_capacity").and_then(|c| performance_cores(&c, 0.6))
            .or_else(|| read("cpufreq/cpuinfo_max_freq").and_then(|f| performance_cores(&f, 0.8)))
        {
            return n as i32;
        }
    }
    all
}

/// The cores rated above the slowest, when the slowest are below `ratio` of the fastest; None
/// for a phone with no efficiency cores.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn performance_cores(ratings: &[u64], ratio: f64) -> Option<usize> {
    let fastest = *ratings.iter().max()?;
    let slowest = *ratings.iter().min()?;
    if (slowest as f64) >= fastest as f64 * ratio {
        return None;
    }
    Some(ratings.iter().filter(|&&r| r > slowest).count())
}

/// Detect repetition loops in transcription output.
/// Two-layer check:
///   1. Word-level: repeated 3-word trigrams (catches "het verbanden van het verbanden van...")
///   2. Char-level: repeated 4-char substrings (catches "waardwaardwaardwaard..." with no spaces)
fn has_repetition_loop(sections: &[TranscriptionSection]) -> bool {
    use std::collections::HashMap;
    let full_text: String = sections.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");

    // Check 1: word-level trigram repetition
    // Requires BOTH a minimum count AND that the repeated phrase dominates the text.
    // This avoids false positives on rhetorical repetition (anaphora) where a phrase
    // appears 4-5 times in otherwise varied text (e.g. political speeches).
    let words: Vec<&str> = full_text.split_whitespace().collect();
    if words.len() >= 12 {
        let mut counts: HashMap<(&str, &str, &str), u32> = HashMap::new();
        for w in words.windows(3) {
            *counts.entry((w[0], w[1], w[2])).or_insert(0) += 1;
        }
        let max_count = counts.values().max().copied().unwrap_or(0);
        // ratio = fraction of all words covered by the most-repeated trigram
        // > 0.4 means 40%+ of the text is one phrase on repeat = genuine loop
        // Rhetorical speech (5 reps in 55 words = 0.27) stays safely below
        let ratio = (max_count * 3) as f32 / words.len() as f32;
        if max_count >= 4 && ratio > 0.4 {
            return true;
        }
    }

    // Check 2: character-level substring repetition
    // Catches single-token loops like "waardwaardwaard" where whisper fuses
    // repeated subwords into one giant spaceless token.
    let chars: Vec<char> = full_text.chars().collect();
    if chars.len() >= 32 {
        let mut char_counts: HashMap<&[char], u32> = HashMap::new();
        for w in chars.windows(4) {
            *char_counts.entry(w).or_insert(0) += 1;
        }
        let max_count = *char_counts.values().max().unwrap_or(&0);
        // A 4-char window appears in (len - 3) positions; if any single pattern
        // accounts for >30% of all windows, it's a hallucination loop.
        let total_windows = chars.len().saturating_sub(3) as f32;
        if max_count >= 8 && (max_count as f32 / total_windows) > 0.3 {
            return true;
        }
    }

    false
}

/// Whisper writes a non-speech sound as `[Applause]`, `(banging)` or `*dog barks*`.
pub fn is_sound_tag(text: &str) -> bool {
    let t = text.trim().trim_end_matches(['.', '!']);
    let wrapped = |open: char, close: char| t.len() > 2 && t.starts_with(open) && t.ends_with(close) && !t[1..t.len() - 1].contains([open, close]);
    wrapped('[', ']') || wrapped('(', ')') || wrapped('*', '*') || t.starts_with('♪') || t.starts_with('♫')
}

/// How a window of a longer recording is read (live captions): the language already known, fewer
/// threads so playback keeps its cores, and a flag that stops the pass at its next check.
pub struct Window {
    pub language: Option<String>,
    pub threads: Option<i32>,
    pub cancel: Option<std::sync::Arc<AtomicBool>>,
    /// Keep what Whisper writes for non-speech sounds, such as `[Applause]`.
    pub sounds: bool,
}

pub async fn transcribe<R: Runtime>(handle: &AppHandle<R>, model_name: &str, translate: bool, audio: Vec<f32>) -> Result<TranscriptionResult, Box<dyn std::error::Error + Send + Sync>> {
    transcribe_in(handle, model_name, translate, audio, None, None).await
}

/// [`transcribe`] for one window of a longer recording: no retry passes (a window that loops is
/// dropped), and silence between sentences is left unwritten.
pub async fn transcribe_window<R: Runtime>(handle: &AppHandle<R>, model_name: &str, translate: bool, audio: Vec<f32>, window: Window) -> Result<TranscriptionResult, Box<dyn std::error::Error + Send + Sync>> {
    transcribe_in(handle, model_name, translate, audio, Some(window), None).await
}

/// [`transcribe`] for speech whose language is already known.
pub async fn transcribe_as<R: Runtime>(handle: &AppHandle<R>, model_name: &str, translate: bool, audio: Vec<f32>, language: &str) -> Result<TranscriptionResult, Box<dyn std::error::Error + Send + Sync>> {
    transcribe_in(handle, model_name, translate, audio, None, Some(language)).await
}

async fn transcribe_in<R: Runtime>(handle: &AppHandle<R>, model_name: &str, translate: bool, audio: Vec<f32>, window: Option<Window>, known: Option<&str>) -> Result<TranscriptionResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut on_gpu = false;
    let first = transcribe_on(handle, model_name, translate, &audio, window.as_ref(), known, false, &mut on_gpu).await;
    let cancelled = || WHISPER_ABORT.load(Ordering::Relaxed) || window.as_ref().and_then(|w| w.cancel.as_ref()).is_some_and(|c| c.load(Ordering::Relaxed));
    match first {
        // The GPU failing, most often out of memory, costs speed rather than the transcription.
        Err(e) if on_gpu && !cancelled() => {
            println!("[Whisper] GPU transcription failed ({e}), retrying on the CPU");
            *WHISPER_CTX_CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
            transcribe_on(handle, model_name, translate, &audio, window.as_ref(), known, true, &mut on_gpu).await
        }
        done => done,
    }
}

static LAST_INFERENCE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Time the last transcription spent inferring, without loading the model.
pub fn last_inference_ms() -> u64 {
    LAST_INFERENCE_MS.load(Ordering::Relaxed)
}

/// The model on the graphics card when asked and possible, else on the processor; `true` when on
/// the card.
#[cfg(any(target_os = "macos", all(any(windows, target_os = "linux"), target_arch = "x86_64")))]
fn open_model(path: &str, gpu: bool) -> Result<(Whisper, bool), vector_whisper::Error> {
    if gpu {
        // A driver drawing in software is slower than our processor kernels.
        let card = vector_whisper::Gpu::new().and_then(|card| {
            if card.is_software() {
                return Err(vector_whisper::Error::Gpu(format!("{} draws in software", card.name())));
            }
            Whisper::open_on(path, &card)
        });
        match card {
            Ok(model) => return Ok((model, true)),
            Err(e) => println!("[Whisper] GPU init failed ({e}), falling back to CPU"),
        }
    }
    Ok((Whisper::open(path)?, false))
}

#[cfg(not(any(target_os = "macos", all(any(windows, target_os = "linux"), target_arch = "x86_64"))))]
fn open_model(path: &str, _gpu: bool) -> Result<(Whisper, bool), vector_whisper::Error> {
    Ok((Whisper::open(path)?, false))
}

/// One transcription, on the GPU where it has room unless `cpu`; `on_gpu` reports which ran.
async fn transcribe_on<R: Runtime>(handle: &AppHandle<R>, model_name: &str, translate: bool, audio: &[f32], window: Option<&Window>, known: Option<&str>, cpu: bool, on_gpu: &mut bool) -> Result<TranscriptionResult, Box<dyn std::error::Error + Send + Sync>> {
    use std::time::Instant;
    let t_total = Instant::now();

    let model_def = MODELS.iter().find(|m| m.name == model_name);
    // Safety net: low-quality models (tiny/base) produce unreliable translations
    let translate = translate && model_def.is_some_and(|m| m.supports_translate);
    let audio_duration_ms = (audio.len() as f64 / 16.0) as u64; // 16kHz -> ms

    // --- Phase 1: Model path resolution (downloads if needed) ---
    let t0 = Instant::now();
    let model_path = published_model(handle, model_name).await?;
    let t_model_load = t0.elapsed();

    // --- Phase 2: Context acquisition (cached or fresh) ---
    // Lock the cache for the entire synchronous inference block.
    // This is safe: no await points while held, and concurrent transcriptions
    // would contend for GPU/CPU anyway.
    let mut cache_guard = WHISPER_CTX_CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let _stamp = StampLastUse;

    let t0 = Instant::now();
    let cache_hit = matches!(cache_guard.as_ref(), Some(cached) if cached.model_path == model_path);

    if !cache_hit {
        // Free the old model first: two resident at once can fail a GPU's allocation.
        *cache_guard = None;

        // Android: CPU-only (Vulkan GPU hangs freeze the entire device via compositor stall)
        // Desktop: try GPU first, fall back to CPU
        // `VECTOR_WHISPER_CPU=1`: the CPU path a failed GPU init falls back to, on purpose.
        let room = model_def.zip(GPU_ROOM.get()).is_none_or(|(m, has)| has((m.ram_required as usize + 256) << 20));
        if !room {
            println!("[Whisper] the GPU is too full for this model, using the CPU");
        }
        let use_gpu = !cpu && room && std::env::var_os("VECTOR_WHISPER_CPU").is_none_or(|v| v != "1");
        let (model, gpu) = open_model(&model_path, use_gpu)?;
        println!("[Whisper] {} context initialized", if gpu { "GPU" } else { "CPU" });
        *cache_guard = Some(CachedWhisperCtx { model_path: model_path.clone(), model, state: None, gpu });
    }
    let t_ctx_init = t0.elapsed();

    let cached = cache_guard.as_mut().unwrap();
    *on_gpu = cached.gpu;

    // --- Phase 3: Parameter setup ---
    let windowed = window.is_some();
    let language = window.and_then(|w| w.language.clone());
    // The cache lock is held to the end, so this window is the only one that can be cancelled.
    let cancel_guard = ActiveCancel::set(window.and_then(|w| w.cancel.clone()));
    let n_threads = window.and_then(|w| w.threads).unwrap_or_else(whisper_threads);
    let mut params = Params {
        threads: n_threads as usize,
        language: Some(language.as_deref().or(known).unwrap_or("auto")),
        token_timestamps: true,
        max_len: 30,
        split_on_word: true,
        translate,
        suppress_non_speech: !window.is_some_and(|w| w.sounds),
        // Skip segmentation for very short audio (under 5s), where there's only one meaningful
        // segment; longer clips need segments for the "active segment" highlight during playback.
        single_segment: audio.len() < 16000 * 5,
        align: alignment_heads(model_name),
        stop: Some(&aborted),
        ..Default::default()
    };

    // ACFT models support dynamic audio_ctx: encoder processes only actual audio
    // frames instead of the full 30s window, giving 3-5x speedup on short audio.
    // suppress_blank must be disabled for ACFT — truncated audio_ctx can produce
    // legitimate blanks, and suppressing them causes decoder hallucination loops.
    if is_acft(&model_path) {
        params.audio_ctx = std::cmp::min(1500, (audio.len() as f64 / 320.0).ceil() as usize + 32);
        params.suppress_blank = false;
    }

    // --- Phase 4: State (kept on desktop, else made from the cached model) ---
    let t0 = Instant::now();
    let mut state = cached.state.take().unwrap_or_else(|| cached.model.state());
    let t_state_create = t0.elapsed();

    // Minimum confidence threshold — below this, retry with different strategy
    const MIN_CONFIDENCE: f32 = 0.40;

    let model = &cached.model;
    let dtw = alignment_heads(model_name).map(|_| alignment_lag(model_name));
    // Helper: extract results from a finished transcript
    let extract_results = |heard: &Transcript| -> (Vec<TranscriptionSection>, f32, &'static str, &'static str) {
        let language = heard.language;
        let lang_str = vector_whisper::language_id(language).map_or("auto", |id| country(id as i32));

        let mut sections = Vec::new();
        for seg in &heard.segments {
            let segment = seg.text().into_owned();
            let avg_prob = if seg.tokens.is_empty() {
                0.0
            } else {
                seg.tokens.iter().map(|t| t.p).sum::<f32>() / seg.tokens.len() as f32
            };

            let trimmed = segment.trim();
            // Music and room noise between sentences: Whisper writes stock phrases over them.
            let tag = window.is_some_and(|w| w.sounds) && is_sound_tag(trimmed);
            let silent = windowed && !tag && seg.no_speech > 0.6 && avg_prob < 0.6;
            if !silent && !trimmed.is_empty() &&
               !trimmed.eq(",") &&
               !trimmed.eq(".") &&
               !trimmed.eq("[BLANK_AUDIO]") {
                sections.push(TranscriptionSection {
                    text: segment,
                    at: seg.start * 10,
                    confidence: avg_prob,
                    tokens: timed_tokens(model, seg, dtw),
                });
            }
        }

        let mut overall = if sections.is_empty() {
            0.0
        } else {
            sections.iter().map(|s| s.confidence).sum::<f32>() / sections.len() as f32
        };

        // Repetition loops can have HIGH token probabilities (the model is
        // "confidently" repeating itself). Override confidence to zero so
        // the retry logic kicks in with beam search.
        if has_repetition_loop(&sections) {
            println!("[Whisper]   repetition loop detected — overriding confidence to 0%");
            overall = 0.0;
            if windowed {
                sections.clear();
            }
        }

        (sections, overall, lang_str, language)
    };

    // --- Phase 5: Inference with confidence-gated retry ---
    let t0 = Instant::now();
    let heard = state.transcribe(&params, audio)?;
    let t_first_pass = t0.elapsed();

    let (mut sections, mut overall_confidence, mut lang_str, mut language) = extract_results(&heard);
    let mut t_inference = t_first_pass;
    let mut retries_used = 0;

    // Retry if confidence is too low (includes repetition-detected = 0%)
    if overall_confidence < MIN_CONFIDENCE && !sections.is_empty() && !windowed {
        // Retry 1: beam search (explores multiple hypotheses, breaks repetition loops)
        // Retry 2: beam search + elevated temperature (more sampling diversity)
        let retry_configs: [(usize, f32); 2] = [(5, 0.0), (5, 0.6)];

        for &(beam_size, temp) in &retry_configs {
            let strategy_name = if temp > 0.0 {
                format!("beam({})+temp={:.1}", beam_size, temp)
            } else {
                format!("beam({})", beam_size)
            };
            println!("[Whisper]   pass {} conf={:.1}% — retrying with {}",
                retries_used + 1, overall_confidence * 100.0, strategy_name);

            let retry_params = Params {
                strategy: Strategy::Beam { size: beam_size },
                language: Some(known.unwrap_or("auto")),
                suppress_non_speech: true,
                temperature: temp,
                temperature_inc: 0.0, // no further internal retries
                ..params.clone()
            };

            // The same state and samples: the spectrogram is kept (and, up to 30 s, the
            // encoding), so a retry mostly decodes again.
            let t_retry = Instant::now();
            let retry = state.transcribe(&retry_params, audio);
            let retry_elapsed = t_retry.elapsed();
            t_inference += retry_elapsed;
            retries_used += 1;
            let retry = match retry {
                Ok(retry) => retry,
                Err(e) => {
                    // a beam search can fail to grow its cache; what the earlier pass found still stands
                    println!("[Whisper]   {} failed ({}), keeping the earlier result", strategy_name, e);
                    break;
                }
            };

            let (new_sections, new_confidence, new_lang, new_language) = extract_results(&retry);

            // Keep the retry result if it improved confidence
            if new_confidence > overall_confidence {
                sections = new_sections;
                overall_confidence = new_confidence;
                lang_str = new_lang;
                language = new_language;
            }

            // Good enough — stop retrying
            if overall_confidence >= MIN_CONFIDENCE {
                break;
            }
        }
    }

    if !cfg!(target_os = "android") && retries_used == 0 {
        cached.state = Some(state);
    }

    // Release the cache lock — inference is done
    drop(cancel_guard);
    drop(cache_guard);

    LAST_INFERENCE_MS.store(t_inference.as_millis() as u64, Ordering::Relaxed);

    // --- Timing summary ---
    let total_time = t_total.elapsed();
    let rtf = if audio_duration_ms > 0 {
        total_time.as_millis() as f64 / audio_duration_ms as f64
    } else {
        0.0
    };

    println!("[Whisper] ---- {:.1}s audio | model={} | {} threads ----", audio_duration_ms as f64 / 1000.0, model_name, n_threads);
    println!("[Whisper]   model path:    {} ({})", model_name, if cache_hit { "cached" } else { "cold load" });
    println!("[Whisper]   model resolve: {:>10?}", t_model_load);
    println!("[Whisper]   ctx init:      {:>10?}  ({})", t_ctx_init, if cache_hit { "cache hit" } else { "new context" });
    println!("[Whisper]   state create:  {:>10?}", t_state_create);
    println!("[Whisper]   inference:     {:>10?}  ({} retries)", t_inference, retries_used);
    println!("[Whisper]   TOTAL:         {:>10?}  (RTF={:.2}x)", total_time, rtf);
    println!("[Whisper]   confidence: {:.1}% | lang: {}", overall_confidence * 100.0, lang_str);
    println!("[Whisper] ----------------------------------------");

    Ok(TranscriptionResult {
        sections,
        lang: lang_str.to_string(),
        language: language.to_string(),
        confidence: overall_confidence,
    })
}

/// Checks if a Whisper model is already downloaded
/// 
/// # Arguments
/// * `handle` - The Tauri app handle for accessing app paths
/// * `model_name` - The name of the model to check (e.g., "tiny", "base", "small", etc.)
/// 
/// # Returns
/// * `bool` - true if the model is already downloaded, false otherwise
/// Where models live: the app's local data `whisper` folder (`VECTOR_WHISPER_DIR` for test copies).
pub(crate) fn models_dir<R: Runtime>(handle: &AppHandle<R>) -> Result<std::path::PathBuf, String> {
    if let Some(dir) = std::env::var_os("VECTOR_WHISPER_DIR") {
        return Ok(dir.into());
    }
    handle.path().app_local_data_dir().map(|d| d.join("whisper")).map_err(|e| format!("Failed to resolve data directory: {e}"))
}

pub fn is_model_downloaded<R: Runtime>(handle: &AppHandle<R>, model_name: &str) -> bool {
    let model = match MODELS.iter().find(|m| m.name == model_name) {
        Some(m) => m,
        None => return false,
    };
    // Note: Whisper models use app_local_data_dir (AppData\Local on Windows)
    // while user data uses app_data_dir (AppData\Roaming). This is intentional
    // as large AI models are better suited to Local (cache-like) storage.
    let models_dir = match models_dir(handle) {
        Ok(dir) => dir,
        Err(_) => return false,
    };
    let path = model_file(&models_dir, model);
    path.exists() || aligned::usable(&path).is_some()
}

/// Information about a Whisper model and its download status
#[derive(Serialize, Clone)]
pub struct WhisperModelStatus {
    /// The name of the model
    pub model: WhisperModel,
    /// Whether the model is already downloaded
    pub downloaded: bool,
}

/// Deletes a Whisper model from local storage
/// 
/// # Arguments
/// * `handle` - The Tauri app handle for accessing app paths
/// * `model_name` - The name of the model to delete (e.g., "tiny", "base", "small", etc.)
/// 
/// # Returns
/// * `bool` - true if the model was successfully deleted, false if it doesn't exist
#[tauri::command]
pub async fn delete_whisper_model<R: Runtime>(handle: AppHandle<R>, model_name: String) -> bool {
    let model = match MODELS.iter().find(|m| m.name == model_name.as_str()) {
        Some(m) => m,
        None => return false,
    };
    let models_dir = match models_dir(&handle) {
        Ok(dir) => dir,
        Err(_) => return false,
    };
    let model_path = model_file(&models_dir, model);
    let aligned_path = aligned::path_for(&model_path);
    let _ = std::fs::remove_file(pinned::marker(&model_path));
    {
        let mut cache = WHISPER_CTX_CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if cache.as_ref().is_some_and(|c| c.model_path == aligned_path.to_string_lossy()) {
            *cache = None;
        }
    }
    let had_aligned = std::fs::remove_file(&aligned_path).is_ok();
    if !model_path.exists() {
        return had_aligned;
    }

    if model_path.exists() {
        // Evict cached context if it references this model (frees GPU/RAM before file delete)
        {
            let mut cache = WHISPER_CTX_CACHE.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(cached) = cache.as_ref() {
                if cached.model_path == model_path.to_string_lossy() {
                    *cache = None;
                    println!("Evicted cached Whisper context for: {}", model_name);
                }
            }
        }

        match std::fs::remove_file(&model_path) {
            Ok(_) => {
                println!("Successfully deleted model: {}", model_path.display());
                true
            },
            Err(e) => {
                eprintln!("Failed to delete model {}: {}", model_path.display(), e);
                false
            }
        }
    } else {
        println!("Model not found: {}", model_path.display());
        false
    }
}

/// Cancel an in-progress model download
#[tauri::command]
pub async fn cancel_whisper_download() {
    DOWNLOAD_CANCELLED.store(true, Ordering::SeqCst);
}

/// Lists all available Whisper models and their download status
/// 
/// # Returns
/// * `Vec<WhisperModelStatus>` - A vector of model status objects containing names and download status
#[tauri::command]
pub async fn list_models(app_handle: tauri::AppHandle) -> Vec<WhisperModelStatus> {
    // Check each model's download status and create a list
    MODELS
        .iter()
        .map(|model| {
            let is_downloaded = is_model_downloaded(&app_handle, model.name);
            WhisperModelStatus {
                model: model.clone(),
                downloaded: is_downloaded,
            }
        })
        .collect()
}

/// The file to load, downloading it where it isn't here. One that isn't the published model is
/// deleted unopened and fetched again.
async fn published_model<R: Runtime>(handle: &AppHandle<R>, model_name: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    // A bad aligned copy can leave a bad original behind it, then the fresh download.
    for _ in 0..3 {
        let source = download_whisper_model(handle, model_name).await?;
        let path = aligned::usable(std::path::Path::new(&source))
            .map_or_else(|| source.clone(), |p| p.to_string_lossy().to_string());
        let loaded = WHISPER_CTX_CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|c| c.model_path == path);
        let model = MODELS.iter().find(|m| m.name == model_name).ok_or("Unknown model")?;
        if loaded || pinned::check(std::path::Path::new(&path), &[model.published, stock_published(model)])? {
            return Ok(path);
        }
        println!("[Whisper] not the published model, deleting: {path}");
        pinned::remove(std::path::Path::new(&path))?;
    }
    Err("The speech model doesn't match its published file".into())
}

/// What else [`model_file`] may resolve to.
fn stock_published(model: &WhisperModel) -> Published {
    match stock_filename(model) {
        Some("ggml-small-q8_0.bin") => SMALL_STOCK,
        _ => model.published,
    }
}

/// One download at a time: two would write the same part file.
static DOWNLOADING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub async fn download_whisper_model<R: Runtime>(handle: &AppHandle<R>, model_name: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    download_for(handle, model_name, None).await
}

/// [`download_whisper_model`], its progress naming the language it is fetched to hear.
pub async fn download_for<R: Runtime>(handle: &AppHandle<R>, model_name: &str, language: Option<&str>) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let model_def = MODELS
        .iter()
        .find(|m| m.name == model_name)
        .ok_or_else(|| format!("Unknown model: {}", model_name))?;

    let models_dir = models_dir(handle)?;
    std::fs::create_dir_all(&models_dir)?;

    let here = model_file(&models_dir, model_def);
    // A model already here never waits behind another's download.
    if here.exists() || aligned::usable(&here).is_some() {
        return fetch_model(handle, model_def, &models_dir, language).await;
    }
    let _one = DOWNLOADING.lock().await;
    let got = fetch_model(handle, model_def, &models_dir, language).await;
    // Said whether it landed or not, so nothing keeps spinning.
    let _ = handle.emit("whisper_download_progress", serde_json::json!({ "fetch": model_name, "progress": 100, "done": true }));
    got
}

async fn fetch_model<R: Runtime>(handle: &AppHandle<R>, model_def: &WhisperModel, models_dir: &std::path::Path, language: Option<&str>) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let model_name = model_def.name;
    let model_path = model_file(models_dir, model_def);
    let model_filename = model_def.filename;

    if !model_path.exists() {
        if let Some(p) = aligned::usable(&model_path) {
            return Ok(p.to_string_lossy().to_string());
        }
    }
    if model_path.exists() {
        println!("Using cached model: {}", model_path.display());
        return Ok(model_path.to_string_lossy().to_string());
    }

    let model_size = model_def.size;
    println!("Downloading {} model ({}, ~{}MB), please wait...", model_name, model_filename, model_size);
    
    // Bounded by progress, not a deadline: a 1 GB model over an anonymity network takes hours,
    // and a network switch resumes it from the bytes on disk.
    let client = vector_core::net::build_http_client_with_options(None, Some(vector_core::net::transfer_stall()), true)
        .map_err(|e| anyhow::anyhow!("{}", e))?;
    
    // Use the model's configured URL (FUTO CDN for ACFT models, HuggingFace for stock models)
    let urls = [
        model_def.url.to_string(),
    ];
    
    // Try each URL until one works
    let mut response = None;
    let mut last_error = None;
    
    for url in &urls {
        println!("Trying to download from: {}", url);
        match vector_core::net::proxied_request(&client, reqwest::Method::GET, url).await.send().await {
            Ok(resp) => {
                if resp.status().is_success() {
                    println!("Successfully connected to {}", url);
                    println!("Got response status: {}", resp.status());
                    
                    // Check if we can get content length
                    let size = resp.content_length();
                    if let Some(length) = size {
                        println!("Content length: {} bytes ({:.2} MB)", 
                               length, (length as f64) / (1024.0 * 1024.0));
                    } else {
                        println!("Content length unknown");
                    }
                    
                    response = Some(resp);
                    break;
                } else {
                    println!("Failed with status: {}", resp.status());
                    last_error = Some(format!("HTTP error: {}", resp.status()));
                }
            },
            Err(e) => {
                println!("Error connecting to {}: {}", url, e);
                last_error = Some(format!("Connection error: {}", e));
            }
        }
    }
    
    // If no URL worked, return the last error
    let response = match response {
        Some(r) => r,
        None => {
            let error_msg = last_error.unwrap_or_else(|| 
                "Failed to download model from all sources".to_string());
            return Err(Box::new(std::io::Error::other(
                error_msg)));
        }
    };
    
    // Get content length
    let total_size = response.content_length().unwrap_or(0);
    let mut response = response;

    // Bytes land beside the model and take its name only once whole: an existing model file is
    // read as complete.
    let part_path = model_path.with_extension("part");
    let mut file = std::fs::File::create(&part_path)?;
    let mut downloaded: u64 = 0;
    let mut network_waits = 0u8;
    let mut hash = sha2::Sha256::new();

    // Reset cancellation flag before starting
    DOWNLOAD_CANCELLED.store(false, Ordering::SeqCst);

    // Progress tracking
    let start_time = std::time::Instant::now();
    let mut last_percent: u64 = 0;

    // Stream chunks and write to file
    println!("Starting to download chunks...");
    'resume: loop {
        let mut stream = response.bytes_stream();
        while let Some(chunk_result) = stream.next().await {
            // Check for cancellation
            if DOWNLOAD_CANCELLED.load(Ordering::SeqCst) {
                DOWNLOAD_CANCELLED.store(false, Ordering::SeqCst);
                drop(file);
                let _ = std::fs::remove_file(&part_path);
                return Err(Box::new(std::io::Error::new(
                    std::io::ErrorKind::Interrupted, "Download cancelled")));
            }

            match chunk_result {
                Ok(chunk) => {
                    downloaded += chunk.len() as u64;
                    if downloaded > model_def.published.bytes {
                        break 'resume;
                    }
                    hash.update(&chunk);
                    std::io::Write::write_all(&mut file, &chunk)?;

                    // Emit progress on every percentage change
                    if let Some(percent) = (downloaded * 100).checked_div(total_size) {
                        if percent != last_percent {
                            last_percent = percent;
                            let elapsed = start_time.elapsed().as_secs_f64();
                            let speed_bps = if elapsed > 0.0 { downloaded as f64 / elapsed } else { 0.0 };

                            let _ = handle.emit("whisper_download_progress", serde_json::json!({
                                "fetch": model_name,
                                "language": language,
                                "progress": percent,
                                "downloaded_bytes": downloaded,
                                "total_bytes": total_size,
                                "speed_bps": speed_bps as u64
                            }));

                            print!("\rDownloading: {}% ({:.1}/{:.1} MB)",
                                   percent,
                                   downloaded as f64 / (1024.0 * 1024.0),
                                   total_size as f64 / (1024.0 * 1024.0));
                            io::stdout().flush()?;
                        }
                    }
                },
                Err(e) => {
                    println!("\nError downloading chunk: {}", e);
                    // A network switch waits for the new network; a body cut off mid-stream (a CDN
                    // reset) backs off briefly. Either way, ask for the rest.
                    let may_resume = network_waits < 8
                        && if e.is_transient() {
                            vector_core::net::wait_after(&e).await.is_ok()
                        } else {
                            tokio::time::sleep(std::time::Duration::from_millis(500 << network_waits)).await;
                            true
                        };
                    if may_resume {
                        network_waits += 1;
                        let resumed = vector_core::net::proxied_request(&client, reqwest::Method::GET, &urls[0])
                            .await
                            .header(reqwest::header::RANGE, format!("bytes={downloaded}-"))
                            .send()
                            .await;
                        if let Ok(r) = resumed {
                            if r.status().as_u16() == 206 {
                                response = r;
                                continue 'resume;
                            }
                        }
                    }
                    drop(file);
                    let _ = std::fs::remove_file(&part_path);
                    return Err(Box::new(std::io::Error::other(format!("Failed to download chunk: {}", e))));
                }
            }
        }
        break;
    }
    drop(file);
    let got = pinned::hex(hash);
    if downloaded != model_def.published.bytes || got != model_def.published.sha256 {
        let _ = std::fs::remove_file(&part_path);
        return Err("The download didn't match the published model file".into());
    }
    std::fs::rename(&part_path, &model_path)?;
    pinned::remember(&model_path, &got);

    println!("\nModel downloaded to: {}", model_path.display());

    Ok(model_path.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::performance_cores;

    #[test]
    fn efficiency_clusters_are_left_out() {
        // capacity: Snapdragon 695, 2x A78 + 6x A55, whose clocks (2.2 / 1.7 GHz) are close
        assert_eq!(performance_cores(&[1024, 1024, 439, 439, 439, 439, 439, 439], 0.6), Some(2));
        // capacity: 1x X1 + 3x A78 + 4x A55
        assert_eq!(performance_cores(&[1024, 870, 870, 870, 325, 325, 325, 325], 0.6), Some(4));
        // frequency: 4x A76 at 2.4 GHz + 4x A55 at 1.8 GHz
        assert_eq!(performance_cores(&[2400000, 2400000, 2400000, 2400000, 1800000, 1800000, 1800000, 1800000], 0.8), Some(4));
    }

    #[test]
    fn all_big_or_uniform_keeps_every_core() {
        // capacity: Snapdragon 8 Elite, 2x 4.32 GHz + 6x 3.53 GHz Oryon
        assert_eq!(performance_cores(&[1024, 1024, 836, 836, 836, 836, 836, 836], 0.6), None);
        assert_eq!(performance_cores(&[1024; 8], 0.6), None);
        assert_eq!(performance_cores(&[], 0.6), None);
    }
}

/// Which files on disk are the published ones. Each is hashed once, then known by its size and
/// modification time, so loading a model again costs no read of it.
mod pinned {
    use super::{aligned, Published};
    use sha2::{Digest, Sha256};
    use std::path::{Path, PathBuf};

    /// `ggml-small-q8_0.bin` -> `ggml-small-q8_0.sha256`.
    pub fn marker(model: &Path) -> PathBuf {
        model.with_extension("sha256")
    }

    pub fn hex(hash: Sha256) -> String {
        hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
    }

    fn stamp(model: &Path, sha256: &str) -> std::io::Result<String> {
        let meta = std::fs::metadata(model)?;
        let mtime = meta.modified()?.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        Ok(format!("{} {mtime} {sha256}", meta.len()))
    }

    /// Best effort: without the note the file is only hashed again.
    pub fn remember(model: &Path, sha256: &str) {
        if let Ok(line) = stamp(model, sha256) {
            let _ = std::fs::write(marker(model), line);
        }
    }

    /// Whether `path` holds one of `published`. An aligned copy is judged by the digest of the
    /// original it was written from, which its header carries.
    pub fn check(path: &Path, published: &[Published]) -> std::io::Result<bool> {
        if path.extension().is_some_and(|e| e == "vwal") {
            let source = aligned::source_sha256(path)?;
            return Ok(published.iter().any(|p| p.sha256 == source));
        }
        let noted = std::fs::read_to_string(marker(path)).unwrap_or_default();
        for p in published {
            if stamp(path, p.sha256)? == noted {
                return Ok(true);
            }
        }
        if !published.iter().any(|p| std::fs::metadata(path).is_ok_and(|m| m.len() == p.bytes)) {
            return Ok(false);
        }
        let mut hash = Sha256::new();
        std::io::copy(&mut std::fs::File::open(path)?, &mut hash)?;
        let got = hex(hash);
        let ok = published.iter().any(|p| p.sha256 == got);
        if ok {
            remember(path, &got);
        }
        Ok(ok)
    }

    pub fn remove(path: &Path) -> std::io::Result<()> {
        let _ = std::fs::remove_file(marker(path));
        std::fs::remove_file(path)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn only_the_published_bytes_pass() {
            let dir = std::env::temp_dir().join(format!("pinned-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let model = dir.join("ggml-test.bin");
            let mut h = Sha256::new();
            h.update(b"weights");
            let published = [Published { bytes: 7, sha256: Box::leak(hex(h).into_boxed_str()) }];
            std::fs::write(&model, b"weights").unwrap();
            assert!(check(&model, &published).unwrap());
            assert!(marker(&model).exists());
            assert!(check(&model, &published).unwrap());
            // Same length, other bytes, written later: the note no longer covers it.
            std::thread::sleep(std::time::Duration::from_millis(20));
            std::fs::write(&model, b"crafted").unwrap();
            assert!(!check(&model, &published).unwrap());
            remove(&model).unwrap();
            assert!(!model.exists() && !marker(&model).exists());
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

/// Aligned copies of models, which earlier versions made on macOS, some in place of the original.
/// The engine reads them; none are made any more.
pub mod aligned {
    use std::fs::File;
    use std::io::Read;
    use std::path::{Path, PathBuf};

    const MAGIC: u32 = 0x4c41_5756; // "VWAL"
    const VERSION: u32 = 1;
    const ALIGN: u64 = 64;
    /// magic, version, alignment, source size, source mtime, source SHA-256.
    const HEADER: u64 = 4 + 4 + 4 + 8 + 8 + 32;

    /// `ggml-small-q8_0.bin` -> `ggml-small-q8_0.vwal`.
    pub fn path_for(model: &Path) -> PathBuf {
        model.with_extension("vwal")
    }

    /// The aligned copy of `model`, when it is all there is of it.
    pub fn usable(model: &Path) -> Option<PathBuf> {
        let is_copy = model.extension().is_some_and(|e| e == "vwal");
        if !is_copy && model.exists() {
            return None;
        }
        let path = if is_copy { model.to_path_buf() } else { path_for(model) };
        let mut header = [0u8; HEADER as usize];
        File::open(&path).ok()?.read_exact(&mut header).ok()?;
        let u32_at = |i: usize| u32::from_le_bytes(header[i..i + 4].try_into().unwrap());
        (u32_at(0) == MAGIC && u32_at(4) == VERSION && u32_at(8) as u64 == ALIGN).then_some(path)
    }

    /// The digest of the original an aligned copy was written from.
    pub fn source_sha256(copy: &Path) -> std::io::Result<String> {
        let mut header = [0u8; HEADER as usize];
        File::open(copy)?.read_exact(&mut header)?;
        Ok(header[HEADER as usize - 32..].iter().map(|b| format!("{b:02x}")).collect())
    }
}

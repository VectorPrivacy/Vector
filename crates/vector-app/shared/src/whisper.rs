use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use futures_util::StreamExt;
use sha2::Digest as _;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};
use tauri::{AppHandle, Runtime, Manager, Emitter};
use serde::Serialize;

/// Cancellation flag for in-progress model downloads
static DOWNLOAD_CANCELLED: AtomicBool = AtomicBool::new(false);

/// Cached WhisperContext — avoids reloading model weights + GPU init on every transcription.
/// WhisperContext internally uses Arc<WhisperInnerContext>, and both WhisperContext and
/// WhisperState implement Send + Sync, so this is safe.
struct CachedWhisperCtx {
    model_path: String,
    ctx: WhisperContext,
    /// Desktop keeps the state as well: building one reserves four GPU graphs (~20 ms on Metal).
    /// Not after a beam retry, which grows its KV cache sevenfold; and Android builds one per
    /// transcription, so an idle phone holds no compute buffers.
    state: Option<whisper_rs::WhisperState>,
    gpu: bool,
}

/// Set by the client: whether the GPU has this many bytes free now. A game can leave it too
/// little, and running out mid-load is worse than running on the processor.
pub static GPU_ROOM: std::sync::OnceLock<fn(usize) -> bool> = std::sync::OnceLock::new();

static WHISPER_CTX_CACHE: Mutex<Option<CachedWhisperCtx>> = Mutex::new(None);

/// Set at quit: a running transcription stops at whisper.cpp's next abort check, within
/// milliseconds, and lets go of the context.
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

/// Gives whisper.cpp's eight-bit matrices on the CPU to our kernels, where this processor has
/// one. Takes hold on models loaded from then on.
fn take_cpu_matrices() {
    unsafe extern "C" {
        /// Added by our whisper.cpp patches.
        fn ggml_vector_set_kernels(kernels: *const vector_ai::ggml::Kernels);
    }
    if let Some(kernels) = vector_ai::ggml::kernels() {
        // SAFETY: the table is static and laid out as the patch declares it.
        unsafe { ggml_vector_set_kernels(kernels) };
    }
}

/// whisper-rs hands a callback's state to the trampoline as the closure type itself, which only a
/// closure with no state survives: this reads its flags from statics.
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

/// The alignment heads that time each token (DTW); each model has its own. Flash attention
/// can't give them, so a model timed this way runs without it.
fn alignment_heads(model: &str) -> Option<whisper_rs::DtwModelPreset> {
    use whisper_rs::DtwModelPreset as P;
    Some(match model {
        "small" => P::Small,
        "large-v3" => P::LargeV3,
        _ => return None,
    })
}

/// Large's alignment heads run about a tenth of a second ahead of the speech; in centiseconds.
fn alignment_lag(model: &str) -> i64 {
    if model == "large-v3" { 10 } else { 0 }
}

/// A segment's text tokens with their times; bytes of one character split across tokens stay
/// together.
fn timed_tokens(seg: &whisper_rs::WhisperSegment, eot: whisper_rs::WhisperTokenId, dtw: Option<i64>) -> Vec<TimedText> {
    let mut out = Vec::new();
    let mut held: Vec<u8> = Vec::new();
    let mut held_at = 0i64;
    for t in 0..seg.n_tokens() {
        let Some(tok) = seg.get_token(t) else { continue };
        let data = tok.token_data();
        if data.id >= eot {
            continue;
        }
        let Ok(bytes) = tok.to_bytes() else { continue };
        if held.is_empty() {
            let cs = dtw.filter(|_| data.t_dtw >= 0).map_or(data.t0, |lag| data.t_dtw + lag);
            held_at = cs * 10;
        }
        held.extend_from_slice(bytes);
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

/// One published model file: nothing else is handed to whisper.cpp.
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

/// Threads for whisper.cpp. Phones skip their efficiency cluster: ggml splits most work evenly,
/// so every op waits on the slowest core.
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

/// ggml-cpu is built for x86-64-v3 (see whisper-rs-sys): a CPU without those instructions gets an
/// error here rather than an illegal-instruction crash.
fn whisper_cpu_supported() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    #[cfg(all(target_arch = "x86_64", not(target_os = "macos")))]
    {
        let ok = std::arch::is_x86_feature_detected!("avx2")
            && std::arch::is_x86_feature_detected!("fma")
            && std::arch::is_x86_feature_detected!("f16c")
            && std::arch::is_x86_feature_detected!("bmi2");
        if !ok {
            return Err("Voice transcription needs a processor with AVX2".into());
        }
    }
    Ok(())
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

/// One transcription, on the GPU where it has room unless `cpu`; `on_gpu` reports which ran.
async fn transcribe_on<R: Runtime>(handle: &AppHandle<R>, model_name: &str, translate: bool, audio: &[f32], window: Option<&Window>, known: Option<&str>, cpu: bool, on_gpu: &mut bool) -> Result<TranscriptionResult, Box<dyn std::error::Error + Send + Sync>> {
    use std::time::Instant;
    let t_total = Instant::now();

    whisper_cpu_supported()?;

    let model_def = MODELS.iter().find(|m| m.name == model_name);
    // Safety net: low-quality models (tiny/base) produce unreliable translations
    let translate = translate && model_def.is_some_and(|m| m.supports_translate);
    let audio_duration_ms = (audio.len() as f64 / 16.0) as u64; // 16kHz -> ms

    // --- Phase 1: Model path resolution (downloads if needed) ---
    let t0 = Instant::now();
    let (source_path, model_path) = published_model(handle, model_name).await?;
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
        take_cpu_matrices();
        // Free the old model first: two resident at once can fail a GPU's allocation.
        *cache_guard = None;

        // Different model or first run — create new context
        let mut ctx_params = WhisperContextParameters::default();
        let heads = alignment_heads(model_name);
        ctx_params.flash_attn(true);
        if let Some(model_preset) = heads.clone() {
            ctx_params.dtw_parameters(whisper_rs::DtwParameters {
                mode: whisper_rs::DtwMode::ModelPreset { model_preset },
                ..Default::default()
            });
        }

        // Android: CPU-only (Vulkan GPU hangs freeze the entire device via compositor stall)
        // Desktop: try GPU first, fall back to CPU
        // `VECTOR_WHISPER_CPU=1`: the CPU path a failed GPU init falls back to, on purpose.
        let room = model_def.zip(GPU_ROOM.get()).is_none_or(|(m, has)| has((m.ram_required as usize + 256) << 20));
        if !room {
            println!("[Whisper] the GPU is too full for this model, using the CPU");
        }
        let use_gpu = !cpu && room && !cfg!(target_os = "android") && std::env::var_os("VECTOR_WHISPER_CPU").is_none_or(|v| v != "1");
        ctx_params.use_gpu(use_gpu);
        let mut gpu = use_gpu;

        let ctx = if use_gpu {
            match WhisperContext::new_with_params(&model_path, ctx_params) {
                Ok(ctx) => {
                    println!("[Whisper] GPU context initialized");
                    ctx
                }
                Err(gpu_err) => {
                    println!("[Whisper] GPU init failed ({}), falling back to CPU", gpu_err);
                    let mut cpu_params = WhisperContextParameters::default();
                    cpu_params.flash_attn(true);
                    if let Some(model_preset) = heads.clone() {
                        cpu_params.dtw_parameters(whisper_rs::DtwParameters {
                            mode: whisper_rs::DtwMode::ModelPreset { model_preset },
                            ..Default::default()
                        });
                    }
                    cpu_params.use_gpu(false);
                    gpu = false;
                    WhisperContext::new_with_params(&model_path, cpu_params)?
                }
            }
        } else {
            println!("[Whisper] CPU context initialized");
            WhisperContext::new_with_params(&model_path, ctx_params)?
        };

        *cache_guard = Some(CachedWhisperCtx {
            model_path: model_path.clone(),
            ctx,
            state: None,
            gpu,
        });
    }
    let t_ctx_init = t0.elapsed();

    let cached = cache_guard.as_mut().unwrap();
    *on_gpu = cached.gpu;

    // --- Phase 3: Parameter setup ---
    let windowed = window.is_some();
    let language = window.and_then(|w| w.language.clone());
    // The cache lock is held to the end, so this window is the only one that can be cancelled.
    let cancel_guard = ActiveCancel::set(window.and_then(|w| w.cancel.clone()));
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_abort_callback_safe(aborted);
    params.set_print_realtime(false);
    params.set_print_progress(false);
    params.set_print_timestamps(true);
    params.set_language(Some(language.as_deref().or(known).unwrap_or("auto")));
    params.set_token_timestamps(true);
    params.set_max_len(30);
    params.set_split_on_word(true);
    params.set_translate(translate);
    params.set_suppress_nst(!window.is_some_and(|w| w.sounds));
    params.set_no_context(true);
    // Skip segmentation overhead for very short audio (under 5s) where
    // there's only one meaningful segment — longer clips need segments
    // for the frontend's "active segment" highlight during playback
    if audio.len() < 16000 * 5 {
        params.set_single_segment(true);
    }

    let n_threads = window.and_then(|w| w.threads).unwrap_or_else(whisper_threads);
    params.set_n_threads(n_threads);

    // ACFT models support dynamic audio_ctx: encoder processes only actual audio
    // frames instead of the full 30s window, giving 3-5x speedup on short audio.
    // suppress_blank must be disabled for ACFT — truncated audio_ctx can produce
    // legitimate blanks, and suppressing them causes decoder hallucination loops.
    if is_acft(&model_path) {
        let audio_ctx = std::cmp::min(1500, (audio.len() as f64 / 320.0).ceil() as i32 + 32);
        params.set_audio_ctx(audio_ctx);
        params.set_suppress_blank(false);
    }

    // --- Phase 4: State (kept on desktop, else built from the cached context) ---
    let t0 = Instant::now();
    let mut state = match cached.state.take() {
        Some(state) => state,
        None => cached.ctx.create_state()?,
    };
    let t_state_create = t0.elapsed();

    // Minimum confidence threshold — below this, retry with different strategy
    const MIN_CONFIDENCE: f32 = 0.40;

    let eot = cached.ctx.token_eot();
    let dtw = alignment_heads(model_name).map(|_| alignment_lag(model_name));
    // Helper: extract results from a completed whisper state
    let extract_results = |state: &whisper_rs::WhisperState| -> (Vec<TranscriptionSection>, f32, &'static str, &'static str) {
        let num_segments = state.full_n_segments();
        let detected_lang = state.full_lang_id_from_state();
        let language = whisper_rs::get_lang_str(detected_lang).unwrap_or("");
        let lang_str = country(detected_lang);

        let mut sections = Vec::new();
        for i in 0..num_segments {
            let seg = match state.get_segment(i) {
                Some(s) => s,
                None => continue,
            };
            let segment = seg.to_str_lossy().unwrap_or_default().to_string();
            let start_time = seg.start_timestamp();

            let n_tokens = seg.n_tokens();
            let avg_prob = if n_tokens > 0 {
                let sum: f32 = (0..n_tokens)
                    .filter_map(|t| seg.get_token(t))
                    .map(|tok| tok.token_probability())
                    .sum();
                sum / n_tokens as f32
            } else {
                0.0
            };

            let trimmed = segment.trim();
            // Music and room noise between sentences: Whisper writes stock phrases over them.
            let tag = window.is_some_and(|w| w.sounds) && is_sound_tag(trimmed);
            let silent = windowed && !tag && seg.no_speech_probability() > 0.6 && avg_prob < 0.6;
            if !silent && !trimmed.is_empty() &&
               !trimmed.eq(",") &&
               !trimmed.eq(".") &&
               !trimmed.eq("[BLANK_AUDIO]") {
                sections.push(TranscriptionSection {
                    text: segment,
                    at: start_time * 10,
                    confidence: avg_prob,
                    tokens: timed_tokens(&seg, eot, dtw),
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
    state.full(params, audio)?;
    let t_first_pass = t0.elapsed();

    let (mut sections, mut overall_confidence, mut lang_str, mut language) = extract_results(&state);
    let mut t_inference = t_first_pass;
    let mut retries_used = 0;

    // Retry if confidence is too low (includes repetition-detected = 0%)
    if overall_confidence < MIN_CONFIDENCE && !sections.is_empty() && !windowed {
        // Retry 1: beam search (explores multiple hypotheses, breaks repetition loops)
        // Retry 2: beam search + elevated temperature (more sampling diversity)
        let retry_configs: [(i32, f32); 2] = [(5, 0.0), (5, 0.6)];

        for &(beam_size, temp) in &retry_configs {
            let strategy_name = if temp > 0.0 {
                format!("beam({})+temp={:.1}", beam_size, temp)
            } else {
                format!("beam({})", beam_size)
            };
            println!("[Whisper]   pass {} conf={:.1}% — retrying with {}",
                retries_used + 1, overall_confidence * 100.0, strategy_name);

            let mut retry_params = FullParams::new(
                SamplingStrategy::BeamSearch { beam_size, patience: 1.0 }
            );
            retry_params.set_abort_callback_safe(aborted);
            retry_params.set_print_realtime(false);
            retry_params.set_print_progress(false);
            retry_params.set_print_timestamps(true);
            retry_params.set_language(Some(known.unwrap_or("auto")));
            retry_params.set_token_timestamps(true);
            retry_params.set_max_len(30);
            retry_params.set_split_on_word(true);
            retry_params.set_translate(translate);
            retry_params.set_suppress_nst(true);
            retry_params.set_no_context(true);
            retry_params.set_n_threads(n_threads);
            if temp > 0.0 {
                retry_params.set_temperature(temp);
            }
            retry_params.set_temperature_inc(0.0); // no further internal retries
            if audio.len() < 16000 * 5 {
                retry_params.set_single_segment(true);
            }
            if is_acft(&model_path) {
                let audio_ctx = std::cmp::min(1500, (audio.len() as f64 / 320.0).ceil() as i32 + 32);
                retry_params.set_audio_ctx(audio_ctx);
                retry_params.set_suppress_blank(false);
            }

            // The same state and samples: whisper.cpp keeps the spectrogram (and, up to 30 s, the
            // encoding), so a retry mostly decodes again.
            let t_retry = Instant::now();
            let retry = state.full(retry_params, audio);
            let retry_elapsed = t_retry.elapsed();
            t_inference += retry_elapsed;
            retries_used += 1;
            if let Err(e) = retry {
                // a beam search can fail to grow its cache; what the earlier pass found still stands
                println!("[Whisper]   {} failed ({}), keeping the earlier result", strategy_name, e);
                break;
            }

            let (new_sections, new_confidence, new_lang, new_language) = extract_results(&state);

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

    if model_path == source_path {
        aligned::convert_soon(source_path.into());
    }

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

/// The file to load, downloading it where it isn't here: as resolved, and what to open. One that
/// isn't the published model is deleted unopened and fetched again.
async fn published_model<R: Runtime>(handle: &AppHandle<R>, model_name: &str) -> Result<(String, String), Box<dyn std::error::Error + Send + Sync>> {
    // A bad aligned copy can leave a bad original behind it, then the fresh download.
    for _ in 0..3 {
        let source = download_whisper_model(handle, model_name).await?;
        let path = aligned::usable(std::path::Path::new(&source))
            .map_or_else(|| source.clone(), |p| p.to_string_lossy().to_string());
        let loaded = WHISPER_CTX_CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|c| c.model_path == path);
        let model = MODELS.iter().find(|m| m.name == model_name).ok_or("Unknown model")?;
        if loaded || pinned::check(std::path::Path::new(&path), &[model.published, stock_published(model)])? {
            return Ok((source, path));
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
    aligned::convert_soon(model_path.clone());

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

/// Models rewritten so their weights can be mapped rather than copied: whisper.cpp (patch 0014)
/// maps the whole file and Metal reads the weights where they lie, so a loaded model costs
/// clean file pages instead of ~1x its size in heap. The rewrite keeps every byte of the
/// original in order and only pads each tensor's data to a 64-byte offset, behind a header
/// naming the source it came from.
pub mod aligned {
    use sha2::{Digest, Sha256};
    use std::fs::File;
    use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};

    const MAGIC: u32 = 0x4c41_5756; // "VWAL"
    const VERSION: u32 = 1;
    const ALIGN: u64 = 64;
    const GGML_MAGIC: u32 = 0x6767_6d6c;
    /// magic, version, alignment, source size, source mtime, source SHA-256.
    const HEADER: u64 = 4 + 4 + 4 + 8 + 8 + 32;

    static ENABLED: AtomicBool = AtomicBool::new(false);
    static CONVERTING: AtomicBool = AtomicBool::new(false);
    /// The part file being written, for a quit to take away.
    static WRITING: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

    /// At quit: a copy still being written is dropped, its original untouched.
    pub fn abandon() {
        if let Some(part) = WRITING.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = std::fs::remove_file(part);
        }
    }

    /// A client that loads aligned models turns them on (`VECTOR_WHISPER_ALIGNED=0` keeps them
    /// off: no new copies, and an existing copy that replaced its original loads by copying).
    /// Only where mapping saves memory: Metal on macOS. Repacked CPU weights copy anyway.
    pub fn enable() {
        let off = std::env::var_os("VECTOR_WHISPER_ALIGNED").is_some_and(|v| v == "0");
        ENABLED.store(cfg!(target_os = "macos") && !off, Ordering::Relaxed);
    }

    pub fn enabled() -> bool {
        ENABLED.load(Ordering::Relaxed)
    }

    /// Whether the aligned copy replaces the original (the default) or sits beside it
    /// (`VECTOR_WHISPER_ALIGNED_LAYOUT=side`).
    fn replaces() -> bool {
        !std::env::var("VECTOR_WHISPER_ALIGNED_LAYOUT").is_ok_and(|v| v == "side")
    }

    /// `ggml-small-q8_0.bin` -> `ggml-small-q8_0.vwal`.
    pub fn path_for(model: &Path) -> PathBuf {
        model.with_extension("vwal")
    }

    fn mtime_ns(meta: &std::fs::Metadata) -> i64 {
        meta.modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos() as i64)
    }

    /// The aligned copy of `model` when it exists and still matches its source (by size and
    /// modification time; the content was checked when it was written).
    pub fn usable(model: &Path) -> Option<PathBuf> {
        let is_copy = model.extension().is_some_and(|e| e == "vwal");
        let original = if is_copy { None } else { std::fs::metadata(model).ok() };
        // With its original gone the copy is the model, whatever the switch says.
        if original.is_some() && !enabled() {
            return None;
        }
        let path = if is_copy { model.to_path_buf() } else { path_for(model) };
        let mut f = File::open(&path).ok()?;
        let mut h = [0u8; HEADER as usize];
        f.read_exact(&mut h).ok()?;
        let u32_at = |i: usize| u32::from_le_bytes(h[i..i + 4].try_into().unwrap());
        if u32_at(0) != MAGIC || u32_at(4) != VERSION || u32_at(8) as u64 != ALIGN {
            return None;
        }
        let src_len = u64::from_le_bytes(h[12..20].try_into().unwrap());
        let src_mtime = i64::from_le_bytes(h[20..28].try_into().unwrap());
        match original {
            Some(meta) => (meta.len() == src_len && mtime_ns(&meta) == src_mtime).then_some(path),
            None => Some(path),
        }
    }

    /// The digest of the original an aligned copy was written from.
    pub fn source_sha256(copy: &Path) -> std::io::Result<String> {
        let mut h = [0u8; HEADER as usize];
        File::open(copy)?.read_exact(&mut h)?;
        Ok(h[HEADER as usize - 32..].iter().map(|b| format!("{b:02x}")).collect())
    }

    /// Bytes free on the volume holding `dir`.
    #[cfg(target_os = "macos")]
    fn free_bytes(dir: &Path) -> Option<u64> {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
        let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
        // SAFETY: a valid C path and a zeroed out-struct for statvfs to fill.
        (unsafe { libc::statvfs(c.as_ptr(), &mut st) } == 0).then(|| st.f_bavail as u64 * st.f_frsize as u64)
    }

    #[cfg(not(target_os = "macos"))]
    fn free_bytes(_dir: &Path) -> Option<u64> {
        None
    }

    fn type_size(ttype: i32) -> Option<(u64, u64)> {
        // (block size in elements, bytes per block) of the ggml types Whisper models use.
        Some(match ttype {
            0 => (1, 4),
            1 => (1, 2),
            2 => (32, 18),
            3 => (32, 20),
            6 => (32, 22),
            7 => (32, 24),
            8 => (32, 34),
            9 => (32, 36),
            10 => (256, 84),
            11 => (256, 110),
            12 => (256, 144),
            13 => (256, 176),
            14 => (256, 210),
            15 => (256, 292),
            30 => (1, 2), // BF16
            _ => return None,
        })
    }

    /// Reads a model's stream from `pos`: every byte of the original goes to the digest and to
    /// `out` (flagged at each tensor's first data bytes). With `padded`, the stream is an aligned
    /// copy's and the padding before each tensor's data is skipped. Returns the tensor count.
    fn walk<R: Read>(
        src: &mut R,
        mut pos: u64,
        padded: bool,
        digest: &mut Sha256,
        out: &mut dyn FnMut(&[u8], bool) -> std::io::Result<()>,
    ) -> Result<usize, String> {
        fn take<R: Read>(
            src: &mut R,
            padded: bool,
            n: usize,
            data: bool,
            pos: &mut u64,
            digest: &mut Sha256,
            out: &mut dyn FnMut(&[u8], bool) -> std::io::Result<()>,
        ) -> Result<Vec<u8>, String> {
            if data && padded {
                let pad = ((ALIGN - *pos % ALIGN) % ALIGN) as usize;
                let mut skip = [0u8; ALIGN as usize];
                src.read_exact(&mut skip[..pad]).map_err(|e| e.to_string())?;
                *pos += pad as u64;
            }
            let mut b = vec![0u8; n];
            src.read_exact(&mut b).map_err(|e| e.to_string())?;
            *pos += n as u64;
            digest.update(&b);
            out(&b, data).map_err(|e| e.to_string())?;
            Ok(b)
        }
        let i32_of = |b: &[u8]| i32::from_le_bytes(b[..4].try_into().unwrap());
        if u32::from_le_bytes(take(src, padded, 4, false, &mut pos, digest, out)?[..4].try_into().unwrap()) != GGML_MAGIC {
            return Err("not a ggml model".into());
        }
        let _hparams = take(src, padded, 11 * 4, false, &mut pos, digest, out)?;
        let n_mel = i32_of(&take(src, padded, 4, false, &mut pos, digest, out)?) as usize;
        let n_fft = i32_of(&take(src, padded, 4, false, &mut pos, digest, out)?) as usize;
        let _filters = take(src, padded, n_mel * n_fft * 4, false, &mut pos, digest, out)?;
        let n_vocab = i32_of(&take(src, padded, 4, false, &mut pos, digest, out)?);
        for _ in 0..n_vocab.max(0) {
            let len = u32::from_le_bytes(take(src, padded, 4, false, &mut pos, digest, out)?[..4].try_into().unwrap()) as usize;
            if len > 0 {
                take(src, padded, len, false, &mut pos, digest, out)?;
            }
        }
        let mut tensors = 0;
        loop {
            let mut first = [0u8; 4];
            let got = src.read(&mut first).map_err(|e| e.to_string())?;
            if got == 0 {
                break;
            }
            if got < 4 {
                src.read_exact(&mut first[got..]).map_err(|e| e.to_string())?;
            }
            pos += 4;
            digest.update(first);
            out(&first, false).map_err(|e| e.to_string())?;
            let n_dims = i32_of(&first);
            let length = i32_of(&take(src, padded, 4, false, &mut pos, digest, out)?);
            let ttype = i32_of(&take(src, padded, 4, false, &mut pos, digest, out)?);
            if !(0..=4).contains(&n_dims) || !(1..=512).contains(&length) {
                return Err("bad tensor header".into());
            }
            let mut elements: u64 = 1;
            for _ in 0..n_dims {
                elements *= i32_of(&take(src, padded, 4, false, &mut pos, digest, out)?).max(0) as u64;
            }
            take(src, padded, length as usize, false, &mut pos, digest, out)?;
            let (blk, bytes) = type_size(ttype).ok_or_else(|| format!("unknown tensor type {ttype}"))?;
            let mut left = elements / blk * bytes;
            let mut first_chunk = true;
            while left > 0 {
                let n = left.min(1 << 20) as usize;
                take(src, padded, n, first_chunk, &mut pos, digest, out)?;
                first_chunk = false;
                left -= n as u64;
            }
            tensors += 1;
        }
        Ok(tensors)
    }

    /// Writes the aligned copy of `model` beside it: to a temporary file, synced, read back and
    /// checked against the source's digest, then renamed into place. Any failure leaves only
    /// the original. Returns the aligned path.
    pub fn convert(model: &Path) -> Result<PathBuf, String> {
        let meta = std::fs::metadata(model).map_err(|e| e.to_string())?;
        let path = path_for(model);
        // The part file needs the model's size, and a margin is left for everything else.
        let need = meta.len() + (512 << 20);
        if let Some(free) = path.parent().and_then(free_bytes) {
            if free < need {
                return Err(format!("{} MB free, {} MB needed", free >> 20, need >> 20));
            }
        }
        let tmp = path.with_extension("vwal.part");
        *WRITING.lock().unwrap_or_else(|e| e.into_inner()) = Some(tmp.clone());
        let result = (|| -> Result<(), String> {
            let mut src = BufReader::with_capacity(1 << 20, File::open(model).map_err(|e| e.to_string())?);
            let file = File::create(&tmp).map_err(|e| e.to_string())?;
            let mut w = BufWriter::with_capacity(1 << 20, file);
            let mut header = Vec::with_capacity(HEADER as usize);
            header.extend_from_slice(&MAGIC.to_le_bytes());
            header.extend_from_slice(&VERSION.to_le_bytes());
            header.extend_from_slice(&(ALIGN as u32).to_le_bytes());
            header.extend_from_slice(&meta.len().to_le_bytes());
            header.extend_from_slice(&mtime_ns(&meta).to_le_bytes());
            header.extend_from_slice(&[0u8; 32]);
            w.write_all(&header).map_err(|e| e.to_string())?;
            let mut at = HEADER;
            let mut digest = Sha256::new();
            walk(&mut src, 0, false, &mut digest, &mut |b, data| {
                if data {
                    let pad = (ALIGN - at % ALIGN) % ALIGN;
                    w.write_all(&[0u8; ALIGN as usize][..pad as usize])?;
                    at += pad;
                }
                w.write_all(b)?;
                at += b.len() as u64;
                Ok(())
            })?;
            let sha: [u8; 32] = digest.finalize().into();
            let mut file = w.into_inner().map_err(|e| e.to_string())?;
            file.seek(SeekFrom::Start(HEADER - 32)).map_err(|e| e.to_string())?;
            file.write_all(&sha).map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            drop(file);
            // Read back: the original's bytes, padding left out, must hash the same.
            let mut back = BufReader::with_capacity(1 << 20, File::open(&tmp).map_err(|e| e.to_string())?);
            let mut h = [0u8; HEADER as usize];
            back.read_exact(&mut h).map_err(|e| e.to_string())?;
            if h[HEADER as usize - 32..] != sha {
                return Err("header digest mismatch".into());
            }
            let mut check = Sha256::new();
            walk(&mut back, HEADER, true, &mut check, &mut |_, _| Ok(()))?;
            let back_sha: [u8; 32] = check.finalize().into();
            if back_sha != sha {
                return Err("read-back digest mismatch".into());
            }
            std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
            if let Some(dir) = path.parent().and_then(|d| File::open(d).ok()) {
                let _ = dir.sync_all();
            }
            Ok(())
        })();
        WRITING.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Err(e) = result {
            let _ = std::fs::remove_file(&tmp);
            return Err(e);
        }
        // Only once the copy is in place and verified: a crash before this leaves both.
        if replaces() {
            let _ = std::fs::remove_file(model);
        }
        Ok(path)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// A legacy model: header, a 2x3 mel bank, two tokens, an odd-length tensor name so the
        /// data starts unaligned, and two F32 tensors.
        fn legacy(dir: &Path) -> PathBuf {
            let mut b = Vec::new();
            b.extend_from_slice(&GGML_MAGIC.to_le_bytes());
            for v in [51865i32, 1500, 384, 6, 4, 448, 384, 6, 4, 80, 1] {
                b.extend_from_slice(&v.to_le_bytes());
            }
            b.extend_from_slice(&2i32.to_le_bytes());
            b.extend_from_slice(&3i32.to_le_bytes());
            for f in [0.5f32, 1.0, 1.5, 2.0, 2.5, 3.0] {
                b.extend_from_slice(&f.to_le_bytes());
            }
            b.extend_from_slice(&2i32.to_le_bytes());
            for tok in ["a", "bcd"] {
                b.extend_from_slice(&(tok.len() as u32).to_le_bytes());
                b.extend_from_slice(tok.as_bytes());
            }
            for (name, n) in [("encoder.conv1.bias", 5i32), ("decoder.odd.length.name", 3)] {
                b.extend_from_slice(&1i32.to_le_bytes());
                b.extend_from_slice(&(name.len() as i32).to_le_bytes());
                b.extend_from_slice(&0i32.to_le_bytes());
                b.extend_from_slice(&n.to_le_bytes());
                b.extend_from_slice(name.as_bytes());
                for i in 0..n {
                    b.extend_from_slice(&(i as f32 * 1.25).to_le_bytes());
                }
            }
            let p = dir.join("ggml-test.bin");
            std::fs::write(&p, b).unwrap();
            p
        }

        #[test]
        fn the_copy_pads_tensor_data_and_keeps_every_byte() {
            let dir = std::env::temp_dir().join(format!("vwal-{}-{:?}", std::process::id(), std::time::SystemTime::now()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let src = legacy(&dir);
            let original = std::fs::read(&src).unwrap();
            let out = convert(&src).unwrap();
            // Replaced: the verified copy is the only model left.
            assert!(!src.exists());
            let a = std::fs::read(&out).unwrap();
            // Each tensor's data begins on a 64-byte offset: find the floats 0.0, 1.25 after names.
            for name in ["encoder.conv1.bias", "decoder.odd.length.name"] {
                let at = a.windows(name.len()).position(|w| w == name.as_bytes()).unwrap() + name.len();
                let data = (at as u64 + ALIGN - 1) / ALIGN * ALIGN;
                assert!(a[at..data as usize].iter().all(|&z| z == 0));
                assert_eq!(&a[data as usize + 4..data as usize + 8], &1.25f32.to_le_bytes());
            }
            // The original's bytes, padding left out, hash as the source does.
            let mut d = Sha256::new();
            let mut f = BufReader::new(File::open(&out).unwrap());
            let mut h = [0u8; HEADER as usize];
            f.read_exact(&mut h).unwrap();
            assert_eq!(walk(&mut f, HEADER, true, &mut d, &mut |_, _| Ok(())).unwrap(), 2);
            let want: [u8; 32] = Sha256::digest(&original).into();
            let got: [u8; 32] = d.finalize().into();
            assert_eq!(got, want);
            assert_eq!(&h[HEADER as usize - 32..], &want);
            ENABLED.store(true, Ordering::Relaxed);
            assert_eq!(usable(&src), Some(out.clone()));
            // A source that comes back changed (a fresh download) no longer matches the copy.
            std::fs::write(&src, b"changed").unwrap();
            assert_eq!(usable(&src), None);
            let _ = std::fs::remove_dir_all(&dir);
        }

        #[test]
        fn a_truncated_source_leaves_no_copy() {
            let dir = std::env::temp_dir().join(format!("vwal-t-{}-{:?}", std::process::id(), std::time::SystemTime::now()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let src = legacy(&dir);
            let b = std::fs::read(&src).unwrap();
            std::fs::write(&src, &b[..b.len() - 3]).unwrap();
            assert!(convert(&src).is_err());
            assert!(src.exists());
            assert!(!path_for(&src).exists());
            assert!(!path_for(&src).with_extension("vwal.part").exists());
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    /// Converts `model` on a background thread unless an aligned copy is current or one is
    /// being written already. Never on a transcription's own path.
    pub fn convert_soon(model: PathBuf) {
        if !enabled() || model.extension().is_some_and(|e| e == "vwal") || CONVERTING.swap(true, Ordering::AcqRel) {
            return;
        }
        if usable(&model).is_some() {
            // A rewrite cut short (a quit mid-write) leaves its part file, and one cut short
            // between the rename and the delete leaves the original: neither is needed now.
            let _ = std::fs::remove_file(path_for(&model).with_extension("vwal.part"));
            if replaces() && model.exists() {
                let _ = std::fs::remove_file(&model);
            }
            CONVERTING.store(false, Ordering::Release);
            return;
        }
        if !model.exists() {
            CONVERTING.store(false, Ordering::Release);
            return;
        }
        // spawn-detached: rewrites one model file, no account state.
        let spawned = std::thread::Builder::new().name("whisper-align".into()).spawn(move || {
            // This thread alone in the background band: its IO and CPU yield to the app's.
            #[cfg(target_os = "macos")]
            {
                extern "C" {
                    fn setpriority(which: i32, who: u32, prio: i32) -> i32;
                }
                const PRIO_DARWIN_THREAD: i32 = 3;
                const PRIO_DARWIN_BG: i32 = 0x1000;
                // SAFETY: affects only the calling thread.
                unsafe { setpriority(PRIO_DARWIN_THREAD, 0, PRIO_DARWIN_BG) };
            }
            let t = std::time::Instant::now();
            match convert(&model) {
                Ok(p) => println!("[Whisper] aligned copy written in {:?}: {}", t.elapsed(), p.display()),
                Err(e) => println!("[Whisper] aligned copy not written: {e}"),
            }
            CONVERTING.store(false, Ordering::Release);
        });
        if spawned.is_err() {
            CONVERTING.store(false, Ordering::Release);
        }
    }
}

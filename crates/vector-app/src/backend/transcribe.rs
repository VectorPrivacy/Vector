//! Speech to text: the account's model choice, the download, and a transcription of an attachment
//! off the UI thread. Whisper, or TinyASR with Whisper for the languages it lacks; Vector Web
//! runs Whisper in the page's workers.

#[cfg(not(target_family = "wasm"))]
use std::sync::atomic::{AtomicBool, Ordering};

use vector_media::whisper;
#[cfg(not(target_family = "wasm"))]
use vector_media::tinyasr;

pub const AVAILABLE: bool = true;

/// The model fixtures and Vector Web start on.
const DEFAULT_MODEL: &str = if cfg!(target_family = "wasm") { "small" } else { "tinyasr" };
/// The Whisper model that hears the languages TinyASR lacks.
#[cfg(not(target_family = "wasm"))]
const HELPER: &str = "small";
/// Speech models earlier builds offered, which TinyASR now stands for.
#[cfg(not(target_family = "wasm"))]
const REPLACED: &[&str] = &["tiny", "base", "small", "medium"];
/// TinyASR is taking over from one of them: its files arrive on first use, so it counts as here.
#[cfg(not(target_family = "wasm"))]
static TAKING_OVER: AtomicBool = AtomicBool::new(false);

#[cfg(not(target_family = "wasm"))]
fn replaced(model: &str) -> bool {
    REPLACED.contains(&model)
}

#[cfg(target_family = "wasm")]
fn replaced(_: &str) -> bool {
    false
}

#[cfg(not(target_family = "wasm"))]
fn app() -> Result<tauri::AppHandle, String> {
    // Every model path here (list, download, delete, transcribe) knows aligned copies.
    whisper::aligned::enable();
    let _ = whisper::GPU_ROOM.set(vector_translate::hy::gpu_has);
    let app = vector_media::TAURI_APP.get().copied().ok_or_else(|| "Audio engine not started".to_string())?; // i18n-exempt: developer error
    static TAKE_OVER: std::sync::Once = std::sync::Once::new();
    TAKE_OVER.call_once(|| take_over(app));
    Ok(app)
}

/// Gives a device that had voice models TinyASR, then removes the ones no longer offered. A
/// fetch that fails keeps them, so the next launch tries again.
#[cfg(not(target_family = "wasm"))]
fn take_over(app: tauri::AppHandle) {
    if tinyasr::is_downloaded(&app) {
        whisper::remove_retired(&app);
        return;
    }
    if !whisper::has_retired(&app) && !whisper::is_model_downloaded(&app, HELPER) {
        return;
    }
    TAKING_OVER.store(true, Ordering::Relaxed);
    // spawn-detached: model files, no account state.
    tauri::async_runtime::spawn(async move {
        if tinyasr::download(&app).await.is_ok() {
            whisper::remove_retired(&app);
        }
    });
}

fn setting(key: &str) -> Option<String> {
    vector_core::db::settings::get_sql_setting(key.to_string()).ok().flatten().filter(|v| !v.is_empty())
}

/// The model of an account that never chose one: the largest if it is already here, else TinyASR.
fn default_model() -> &'static str {
    #[cfg(not(target_family = "wasm"))]
    if fixture().is_none() && is_downloaded(LARGE) {
        return LARGE;
    }
    DEFAULT_MODEL
}

/// The account's chosen model, and whether voice notes are read into the reader's language.
pub fn choice() -> (String, bool) {
    let model = setting("whisper_model_name").filter(|m| !replaced(m)).unwrap_or_else(|| default_model().to_string());
    #[cfg(feature = "devctl")]
    let model = std::env::var("VECTOR_WHISPER_MODEL").unwrap_or(model);
    let translate = setting("whisper_auto_translate").as_deref() == Some("true");
    (model, translate)
}

/// Whether the chosen engine names the language better for knowing what its speaker writes.
pub fn leans_on_sender() -> bool {
    cfg!(not(target_family = "wasm")) && choice().0 == "tinyasr"
}

pub fn auto_transcribe() -> bool {
    setting("whisper_auto_transcribe").as_deref() == Some("true")
}

#[cfg(not(target_family = "wasm"))]
fn is_downloaded(model: &str) -> bool {
    app().is_ok_and(|a| match model {
        tinyasr::NAME => tinyasr::is_downloaded(&a) || TAKING_OVER.load(Ordering::Relaxed),
        _ => whisper::is_model_downloaded(&a, model),
    })
}

/// The Whisper model that hears what TinyASR can't: the best one here.
#[cfg(not(target_family = "wasm"))]
fn fallback() -> Option<&'static str> {
    let memory = memory_mb();
    whisper::MODELS.iter().rev().find(|m| m.ram_required as u64 <= memory && is_downloaded(m.name)).map(|m| m.name)
}

#[cfg(target_family = "wasm")]
fn is_downloaded(model: &str) -> bool {
    whisper::is_model_downloaded(model)
}

pub fn downloaded(model: &str) -> bool {
    fixture().is_some() || is_downloaded(model)
}

/// A model as the Voice page lists it.
#[derive(Clone)]
pub struct Model {
    pub name: &'static str,
    pub display: &'static str,
    /// Megabytes on disk, and of memory it needs to run.
    pub size: usize,
    pub ram: usize,
    pub downloaded: bool,
}

pub fn models() -> Vec<Model> {
    let fixture = fixture().is_some();
    #[cfg(not(target_family = "wasm"))]
    let tiny = Some(Model {
        name: tinyasr::NAME,
        display: crate::kit::interned(&crate::t::settings_voice_fast()),
        size: tinyasr::SIZE_MB,
        ram: tinyasr::RAM_MB,
        downloaded: !fixture && is_downloaded(tinyasr::NAME),
    });
    #[cfg(target_family = "wasm")]
    let tiny: Option<Model> = None;
    tiny.into_iter()
        .chain(whisper::MODELS.iter().filter(|m| !replaced(m.name)).map(|m| Model {
            name: m.name,
            display: if m.name == LARGE { crate::kit::interned(&crate::t::settings_voice_accurate()) } else { m.display_name },
            size: m.size,
            ram: m.ram_required,
            downloaded: if fixture {
                m.name == DEFAULT_MODEL && std::env::var("VECTOR_TRANSCRIPT").is_ok_and(|v| v != "missing")
            } else {
                is_downloaded(m.name)
            },
        }))
        .collect()
}

/// A TinyASR language file on this device.
pub struct Language {
    pub file: &'static str,
    pub langs: &'static [&'static str],
    pub bytes: u64,
}

/// The languages TinyASR has downloaded.
pub fn languages() -> Vec<Language> {
    #[cfg(not(target_family = "wasm"))]
    if fixture().is_none() {
        return app().map_or_else(
            |_| Vec::new(),
            |a| tinyasr::installed(&a).into_iter().map(|i| Language { file: i.file, langs: i.langs, bytes: i.bytes }).collect(),
        );
    }
    Vec::new()
}

#[cfg(not(target_family = "wasm"))]
pub async fn delete_language(file: &'static str) -> bool {
    let Ok(app) = app() else { return false };
    // Waits out a transcription that is using the file.
    vector_core::rt::spawn_blocking(move || tinyasr::delete_pack(&app, file)).await.unwrap_or(false)
}

#[cfg(target_family = "wasm")]
pub async fn delete_language(_: &'static str) -> bool {
    false
}

/// The Whisper model for the languages TinyASR lacks.
#[derive(Clone)]
pub struct Helper {
    pub name: &'static str,
    /// Megabytes it downloads.
    pub size: usize,
    pub downloaded: bool,
}

/// `None` where this device can't run it, or has no TinyASR to help.
#[cfg(not(target_family = "wasm"))]
pub fn helper() -> Option<Helper> {
    let memory = memory_mb();
    let m = whisper::MODELS.iter().find(|m| m.name == HELPER && m.ram_required as u64 <= memory)?;
    Some(Helper { name: m.name, size: m.size, downloaded: fixture().is_none() && is_downloaded(m.name) })
}

#[cfg(target_family = "wasm")]
pub fn helper() -> Option<Helper> {
    None
}

/// This device's memory in megabytes, which bounds the models it can run.
pub fn memory_mb() -> u64 {
    if fixture().is_some() {
        return 2048;
    }
    // A 32-bit process runs out of address space long before a big phone runs out of memory.
    if cfg!(target_pointer_width = "32") && !cfg!(target_family = "wasm") { device_mb().min(2048) } else { device_mb() }
}

#[cfg(not(target_family = "wasm"))]
fn device_mb() -> u64 {
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    sys.total_memory() / (1024 * 1024)
}

/// A browser that won't say is trusted with every model.
#[cfg(target_family = "wasm")]
fn device_mb() -> u64 {
    match whisper::memory_mb() {
        0 => u64::MAX,
        mb => mb,
    }
}

pub fn set(key: &'static str, value: impl ToString) {
    #[cfg(not(target_family = "wasm"))]
    crate::captions::touch();
    let _ = vector_core::db::settings::set_sql_setting(key.to_string(), value.to_string());
}

#[cfg(not(target_family = "wasm"))]
pub async fn download(model: String) -> Result<(), String> {
    let app = app()?;
    if model == tinyasr::NAME {
        return tinyasr::download(&app).await;
    }
    whisper::download_whisper_model(&app, &model).await.map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(target_family = "wasm")]
pub async fn download(model: String) -> Result<(), String> {
    whisper::download(&model).await
}

#[cfg(not(target_family = "wasm"))]
pub async fn delete(model: String) -> bool {
    match app() {
        Ok(app) if model == tinyasr::NAME => {
            // With it goes everything that only served it, so nothing brings it back.
            TAKING_OVER.store(false, Ordering::Relaxed);
            whisper::delete_whisper_model(app, HELPER.to_string()).await;
            whisper::remove_retired(&app);
            tinyasr::delete(&app)
        }
        Ok(app) => whisper::delete_whisper_model(app, model).await,
        Err(_) => false,
    }
}

#[cfg(target_family = "wasm")]
pub async fn delete(model: String) -> bool {
    whisper::delete(&model).await
}

#[cfg(not(target_family = "wasm"))]
pub fn cancel_download() {
    tinyasr::cancel_download();
    tauri::async_runtime::spawn(whisper::cancel_whisper_download());
}

#[cfg(target_family = "wasm")]
pub fn cancel_download() {
    // spawn-detached: the page's download worker, no account state.
    wasm_bindgen_futures::spawn_local(whisper::cancel_download());
}

/// The audio Whisper reads: samples decoded here, or on the web the file the page decodes.
#[cfg(not(target_family = "wasm"))]
type Audio = Vec<f32>;
#[cfg(target_family = "wasm")]
type Audio = whisper::Audio;

#[cfg(not(target_family = "wasm"))]
async fn audio(input: vector_media::audio_engine::AudioInput) -> Result<Audio, String> {
    vector_core::rt::spawn_blocking(move || vector_media::audio::decode_for_whisper(&input))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(target_family = "wasm")]
async fn audio(input: vector_media::audio_engine::AudioInput) -> Result<Audio, String> {
    input.read_all().map(whisper::Audio::File)
}

/// What is known about a recording before it is heard.
#[derive(Clone, Default)]
pub struct Hint {
    /// The language it is in, where an earlier pass found it.
    pub language: Option<String>,
    /// The shares of the languages its speaker writes: the lean until they have been heard.
    pub writes: Vec<(String, f32)>,
    /// Who is speaking and for which account, so what they speak is remembered.
    pub speaker: Option<Speaker>,
}

#[derive(Clone)]
pub struct Speaker {
    pub contact: String,
    pub account: std::sync::Arc<vector_core::db::Session>,
}

#[cfg(not(target_family = "wasm"))]
impl Speaker {
    /// The languages they have been heard in.
    async fn spoken(&self) -> Vec<(String, f32)> {
        vector_core::db::with_session(self.account.clone(), async { vector_core::voice_languages::spoken(&self.contact) }).await
    }

    async fn heard(&self, language: &str, seconds: f32) {
        let done = vector_core::db::with_session(self.account.clone(), async {
            vector_core::voice_languages::heard(&self.contact, language, seconds)
        });
        if let Err(e) = done.await {
            vector_core::log_warn!("voice languages: {e}");
        }
    }
}

#[cfg(not(target_family = "wasm"))]
async fn run(model: &str, translate: bool, audio: Audio, hint: &Hint) -> Result<whisper::TranscriptionResult, String> {
    let app = app()?;
    let r = match model {
        tinyasr::NAME => match tiny(&app, audio, hint, None).await? {
            Tiny::Heard(r) => r,
            Tiny::Uncovered(language, audio, clear) => {
                let model = other_model(&app, &language, clear).await?;
                timed_whisper(&app, model, translate, audio, Some(&language)).await?
            }
        },
        _ => {
            // TinyASR's detector, where it is here, names the language better than Whisper's own.
            // Its failing costs the hint, never the transcription.
            let found = match &hint.language {
                None if tinyasr::is_downloaded(&app) => listen(&app, &audio, hint).await.ok().flatten(),
                _ => None,
            };
            let wins = found.as_ref().filter(|f| TINYASR_WINS.contains(&f.language.as_str()));
            let better = match wins {
                Some(f) => tinyasr::transcribe(&app, &audio, &f.language, f.sure, None).await.ok(),
                None => None,
            };
            match better {
                Some(r) => r,
                None => {
                    let language = hint.language.clone().or_else(|| wins.map(|f| f.language.clone())).or_else(|| found.and_then(|f| f.clear).map(|(l, _)| l));
                    timed_whisper(&app, model, translate, audio, language.as_deref()).await?
                }
            }
        }
    };
    linger();
    Ok(r)
}

/// The Whisper model for a language TinyASR lacks, fetched by a desktop where the language came
/// through clearly: a misheard clip mustn't cost a quarter of a gigabyte.
#[cfg(not(target_family = "wasm"))]
async fn other_model(app: &tauri::AppHandle, language: &str, clear: bool) -> Result<&'static str, String> {
    if let Some(m) = fallback() {
        return Ok(m);
    }
    // Phones wait for Get: this may be mobile data.
    if cfg!(target_os = "android") || !clear || helper().is_none() {
        return Err(uncovered(language));
    }
    whisper::download_for(app, HELPER, Some(language)).await.map_err(|e| e.to_string())?;
    Ok(HELPER)
}

#[cfg(not(target_family = "wasm"))]
fn uncovered(language: &str) -> String {
    crate::t::voice_uncovered(crate::backend::translate::name(language)).to_string()
}

/// Where TinyASR beats every Whisper model by far: Hindi, 10 words in 100 wrong against 44.
#[cfg(not(target_family = "wasm"))]
const TINYASR_WINS: &[&str] = &["hi"];

/// The model whose speed decides whether this device is recommended it.
const LARGE: &str = "large-v3";
/// This device's best time for a second of speech on [`LARGE`], in milliseconds.
const LARGE_PACE: &str = "whisper_large_pace";
/// A wait of a quarter of the clip's length counts as quick, or five seconds for a short one:
/// Whisper reads 30 seconds at a time, however little was said.
const QUICK_PACE: u64 = 250;
const SHORT_CLIP_SECS: u64 = 20;

#[cfg(not(target_family = "wasm"))]
async fn timed_whisper(app: &tauri::AppHandle, model: &str, translate: bool, audio: Vec<f32>, language: Option<&str>) -> Result<whisper::TranscriptionResult, String> {
    let seconds = audio.len() as u64 / 16_000;
    let r = match language {
        Some(l) => whisper::transcribe_as(app, model, translate, audio, l).await,
        None => whisper::transcribe(app, model, translate, audio).await,
    }
    .map_err(|e| e.to_string())?;
    if model == LARGE {
        let pace = whisper::last_inference_ms() / seconds.max(SHORT_CLIP_SECS);
        if large_pace().is_none_or(|best| pace < best) {
            super::device::set(LARGE_PACE, pace.to_string());
        }
    }
    Ok(r)
}

fn large_pace() -> Option<u64> {
    super::device::get(LARGE_PACE).and_then(|v| v.parse().ok())
}

/// Whether [`LARGE`] is the model to recommend here: as measured once it has run, else by
/// whether the graphics card can be expected to carry it. Asks the driver, so off the UI thread.
pub fn suits_large() -> bool {
    if cfg!(any(target_os = "android", target_family = "wasm")) || fixture().is_some() {
        return false;
    }
    match large_pace() {
        Some(pace) => pace <= QUICK_PACE,
        None => capable_gpu(),
    }
}

/// Apple silicon with 16 GB, which its GPU shares, or a card with 6 GB of its own.
#[cfg(not(target_family = "wasm"))]
fn capable_gpu() -> bool {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return memory_mb() >= 15 * 1024;
    }
    memory_mb() >= 7 * 1024 && vector_translate::hy::card_memory().is_some_and(|total| total >= 6 << 30)
}

#[cfg(target_family = "wasm")]
fn capable_gpu() -> bool {
    false
}

#[cfg(not(target_family = "wasm"))]
enum Tiny {
    Heard(whisper::TranscriptionResult),
    /// Speech in a language TinyASR has no model for, handed back with its audio and whether the
    /// language came through clearly.
    Uncovered(String, Vec<f32>, bool),
}

/// The language being spoken, leaning on what is known of the speaker, who is learnt from where
/// it comes through clearly. `None` where nobody is heard.
#[cfg(not(target_family = "wasm"))]
async fn listen(app: &tauri::AppHandle, pcm: &[f32], hint: &Hint) -> Result<Option<tinyasr::Spoken>, String> {
    // How they sound beats how they write, once they have been heard.
    let mut usual = match &hint.speaker {
        Some(s) => s.spoken().await,
        None => Vec::new(),
    };
    if usual.is_empty() {
        usual = hint.writes.clone();
    }
    let found = tinyasr::detect(app, pcm, &usual).await?;
    if let (Some(s), Some((language, seconds))) = (&hint.speaker, found.as_ref().and_then(|f| f.clear.as_ref())) {
        s.heard(language, *seconds).await;
    }
    Ok(found)
}

#[cfg(not(target_family = "wasm"))]
async fn tiny(
    app: &tauri::AppHandle,
    pcm: Vec<f32>,
    hint: &Hint,
    cancel: Option<&std::sync::atomic::AtomicBool>,
) -> Result<Tiny, String> {
    let silence = || Tiny::Heard(whisper::TranscriptionResult { sections: Vec::new(), lang: "auto".into(), language: String::new(), confidence: 0.0 });
    let (language, sure, clear) = match &hint.language {
        Some(l) => (l.clone(), 1.0, true),
        None => {
            let Some(found) = listen(app, &pcm, hint).await? else { return Ok(silence()) };
            let clear = found.clear.is_some_and(|(l, _)| l == found.language);
            (found.language, found.sure, clear)
        }
    };
    if !tinyasr::covers(&language) {
        return Ok(Tiny::Uncovered(language, pcm, clear));
    }
    tinyasr::transcribe(app, &pcm, &language, sure, cancel).await.map(Tiny::Heard)
}

#[cfg(target_family = "wasm")]
async fn run(model: &str, translate: bool, audio: Audio, _: &Hint) -> Result<whisper::TranscriptionResult, String> {
    whisper::transcribe(model, translate, audio).await
}

/// One window of a longer recording as captions read it: 16 kHz mono samples, the language once
/// known, Whisper's own English where asked, and a flag that stops the pass early. Half the cores, so the video keeps the rest.
#[cfg(not(target_family = "wasm"))]
pub async fn window(
    model: String,
    pcm: Vec<f32>,
    language: Option<String>,
    english: bool,
    sounds: bool,
    cancel: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> Result<whisper::TranscriptionResult, String> {
    let threads = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).max(2)) as i32;
    let w = whisper::Window { language, threads: Some(threads), cancel: Some(cancel), sounds };
    let app = app()?;
    let (model, pcm, w) = match model.as_str() {
        tinyasr::NAME => match tiny(&app, pcm, &Hint { language: w.language.clone(), ..Hint::default() }, w.cancel.as_deref()).await? {
            Tiny::Heard(r) => {
                linger();
                return Ok(r);
            }
            Tiny::Uncovered(language, pcm, clear) => {
                let model = other_model(&app, &language, clear).await?;
                (model.to_string(), pcm, whisper::Window { language: Some(language), ..w })
            }
        },
        _ => (model, pcm, w),
    };
    let r = whisper::transcribe_window(&app, &model, english, pcm, w).await.map_err(|e| e.to_string());
    linger();
    r
}

pub use whisper::is_sound_tag;

/// Transcribe a file, downloading the model first if it isn't here.
#[cfg(feature = "devctl")]
pub async fn transcribe(input: vector_media::audio_engine::AudioInput) -> Result<whisper::TranscriptionResult, String> {
    if let Some(r) = fixture() {
        return Ok(r);
    }
    let (model, _) = choice();
    transcribe_with(input, model).await
}

/// [`transcribe`] with a model named rather than chosen in settings.
#[cfg(feature = "devctl")]
pub async fn transcribe_with(input: vector_media::audio_engine::AudioInput, model: String) -> Result<whisper::TranscriptionResult, String> {
    if let Some(r) = fixture() {
        return Ok(r);
    }
    run(&model, false, audio(input).await?, &Hint::default()).await
}

/// The model (about 470 MB at small) stays loaded only through a burst of voice notes: it is let
/// go once none has used it for this long. `VECTOR_WHISPER_LINGER_SECS` sets it; 0 leaves only
/// the 3-minute maintenance unload.
#[cfg(not(target_family = "wasm"))]
fn linger() {
    static SECS: std::sync::LazyLock<u64> = std::sync::LazyLock::new(|| {
        std::env::var("VECTOR_WHISPER_LINGER_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(60)
    });
    let ttl = crate::tradeoffs::model_linger(std::time::Duration::from_secs(*SECS));
    if ttl.is_zero() {
        return;
    }
    // spawn-detached: a timer over the process-wide model cache, no account state.
    vector_core::rt::spawn(async move {
        vector_core::rt::time::sleep(ttl + std::time::Duration::from_millis(250)).await;
        let tiny = tinyasr::check_idle(ttl);
        if whisper::check_ctx_idle(ttl) || tiny {
            crate::trim::soon();
        }
    });
}

/// Where a native transcript loses to Whisper's own English on every model that translates:
/// the Indic scripts small transcribes worst, and two that language ID mistakes (be as ru, af).
const WHISPER_FIRST: &[&str] = &["af", "be", "bn", "gu", "hi", "kn", "ml", "mr", "te", "ur"];

/// A voice note's transcript in the reader's language.
pub struct Translated {
    /// A line per sentence, as [`crate::transcript::source`] gave them.
    pub text: String,
    /// The language read from, and into, as the translation models name them.
    pub from: String,
    pub to: String,
    /// The lines it was made from and when each was said, where they aren't the transcript's own
    /// sentences (Whisper's English).
    pub ats: Option<Vec<crate::transcript::Section>>,
}

pub struct Voice {
    /// What was said, in the language it was said in.
    pub native: whisper::TranscriptionResult,
    pub translated: Option<Translated>,
}

/// A transcript as sentences, read in `lang`.
pub fn sentences_in(r: &whisper::TranscriptionResult, lang: &str) -> Vec<crate::transcript::Section> {
    let pieces = r.sections.iter().map(|s| crate::transcript::Piece {
        text: &s.text,
        at: s.at.max(0) as u64,
        tokens: s.tokens.iter().map(|t| (t.text.as_str(), t.at.max(0) as u64)).collect(),
    });
    crate::transcript::sentences(pieces, lang)
}

pub fn sentences(r: &whisper::TranscriptionResult) -> Vec<crate::transcript::Section> {
    sentences_in(r, &r.language)
}

fn translates(model: &str) -> bool {
    whisper::MODELS.iter().any(|m| m.name == model && m.supports_translate)
}

/// Whether a voice note in Whisper's `lang` goes through Whisper's own translation first.
pub fn whisper_first(model: &str, lang: &str, to: &str) -> bool {
    let from = vector_translate::model_lang(lang, "");
    through_whisper(model, lang, super::translate::hy_translates(&from, to), super::translate::supported(&from, to))
}

/// Whisper's English beats Firefox on the transcripts in [`WHISPER_FIRST`], not Hy, so a chosen Hy
/// takes them; a language no engine here reads goes through Whisper's English either way.
fn through_whisper(model: &str, lang: &str, hy: bool, supported: bool) -> bool {
    if lang == "en" || !translates(model) || hy {
        return false;
    }
    WHISPER_FIRST.contains(&lang) || !supported
}

async fn translate(text: String, from: &str, to: &str) -> Option<String> {
    let rx = super::translate::translate(text, Default::default(), true, Some(from.to_string()), to.to_string());
    match rx.await.ok()? {
        super::translate::Outcome::Done { text, .. } => Some(text),
        _ => None,
    }
}

/// A voice note transcribed in its own language and, with Auto-Translate on, read into the
/// reader's: through the translation models where its transcript is good, else through
/// Whisper's English. Neither model ready leaves the transcript as it was said.
pub async fn voice(input: vector_media::audio_engine::AudioInput, hint: Hint) -> Result<Voice, String> {
    let (model, on) = choice();
    let (native, audio) = match fixture() {
        Some(r) => (r, None),
        None => {
            let audio = audio(input).await?;
            let keep = on.then(|| audio.clone());
            (run(&model, false, audio, &hint).await?, keep)
        }
    };
    if !on || native.sections.is_empty() {
        return Ok(Voice { native, translated: None });
    }
    let to = super::translate::target();
    let text = crate::transcript::source(&sentences(&native));
    let from = vector_translate::model_lang(&native.language, &text);
    if from == to || text.is_empty() {
        return Ok(Voice { native, translated: None });
    }
    // What TinyASR handed to Whisper is translated as Whisper's.
    #[cfg(not(target_family = "wasm"))]
    let model = match model.as_str() {
        tinyasr::NAME if !tinyasr::covers(&native.language) => fallback().map_or(model, String::from),
        _ => model,
    };
    if !whisper_first(&model, &native.language, &to)
        && let Some(t) = translate(text, &from, &to).await
    {
        return Ok(Voice { native, translated: Some(Translated { text: t, from, to, ats: None }) });
    }
    let english = match audio.filter(|_| translates(&model) && native.language != "en") {
        Some(audio) => {
            let said = Hint { language: Some(native.language.clone()), ..Hint::default() };
            let r = run(&model, true, audio, &said).await;
            r.ok()
                .map(|r| sentences_in(&r, "en"))
                .filter(|s| !s.is_empty())
        }
        None => None,
    };
    let Some(english) = english else { return Ok(Voice { native, translated: None }) };
    let en = crate::transcript::source(&english);
    let text = if to == "en" { Some(en) } else { translate(en, "en", &to).await };
    Ok(Voice { native, translated: text.map(|text| Translated { text, from, to, ats: Some(english) }) })
}

/// Dictation: the recording held for the preview, as one line of text.
pub async fn transcribe_recording() -> Result<String, String> {
    let r = match fixture() {
        Some(r) => r,
        None => {
            let (model, _) = choice();
            let pcm = vector_media::voice::AudioRecorder::global().pending_for_whisper()?;
            #[cfg(target_family = "wasm")]
            let pcm = whisper::Audio::Pcm(pcm);
            // Dictation is the reader speaking, most often their own language.
            let me = vector_core::my_public_key().and_then(|k| nostr_sdk::prelude::ToBech32::to_bech32(&k).ok());
            let hint = Hint {
                writes: vec![(super::translate::target(), 1.0)],
                speaker: me.map(|contact| Speaker { contact, account: vector_core::db::current_session() }),
                ..Hint::default()
            };
            run(&model, false, pcm, &hint).await?
        }
    };
    Ok(r.sections.iter().map(|s| s.text.trim()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" "))
}

/// `VECTOR_TRANSCRIPT`: a canned transcript for reference renders, which have no model.
fn fixture() -> Option<whisper::TranscriptionResult> {
    std::env::var_os("VECTOR_TRANSCRIPT")?;
    let section = |at: i64, text: &str| whisper::TranscriptionSection { text: text.into(), at, confidence: 0.9, tokens: Vec::new() };
    Some(whisper::TranscriptionResult {
        sections: vec![
            section(0, "Привет, это Ана."),
            section(1800, "Я буду дома около семи,"),
            section(4200, "купи, пожалуйста, хлеб по дороге."),
        ],
        lang: "ru".into(),
        language: "ru".into(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::{through_whisper, whisper_first};

    #[test]
    fn weak_transcripts_go_through_whisper_english_where_the_model_translates() {
        assert!(whisper_first("small", "hi", "en"));
        assert!(whisper_first("large-v3", "ml", "de"));
        assert!(!whisper_first("small", "de", "en"));
        assert!(!whisper_first("large-v3", "ja", "fr"));
        assert!(!whisper_first("small", "en", "de"));
        assert!(!whisper_first("tinyasr", "hi", "en"));
    }

    #[test]
    fn languages_without_a_model_go_through_whisper_english() {
        assert!(whisper_first("small", "sw", "en"));
        assert!(whisper_first("large-v3", "cy", "es"));
        assert!(!whisper_first("tinyasr", "sw", "en"));
    }

    #[test]
    fn a_chosen_hy_translates_transcripts_itself() {
        assert!(through_whisper("small", "hi", false, true), "Firefox: Whisper's English first");
        assert!(!through_whisper("small", "hi", true, true), "Hy chosen: Hy reads the Hindi");
        assert!(!through_whisper("small", "sw", true, false), "Hy reads what Firefox lacks");
    }
}

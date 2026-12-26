//! Whisper on the desktop client's module: the account's model choice, the download, and a
//! transcription of an attachment off the UI thread. Vector Web runs it in the page's workers.

use vector_media::whisper;

pub const DEFAULT_MODEL: &str = "small";

#[cfg(not(target_family = "wasm"))]
fn app() -> Result<tauri::AppHandle, String> {
    // Every model path here (list, download, delete, transcribe) knows aligned copies.
    whisper::aligned::enable();
    let _ = whisper::GPU_ROOM.set(vector_translate::hy::gpu_has);
    vector_media::TAURI_APP.get().copied().ok_or_else(|| "Audio engine not started".to_string()) // i18n-exempt: developer error
}

fn setting(key: &str) -> Option<String> {
    vector_core::db::settings::get_sql_setting(key.to_string()).ok().flatten().filter(|v| !v.is_empty())
}

/// The account's chosen model, and whether voice notes are read into the reader's language.
pub fn choice() -> (String, bool) {
    let model = setting("whisper_model_name").unwrap_or_else(|| DEFAULT_MODEL.to_string());
    #[cfg(feature = "devctl")]
    let model = std::env::var("VECTOR_WHISPER_MODEL").unwrap_or(model);
    let translate = setting("whisper_auto_translate").as_deref() == Some("true");
    (model, translate)
}

pub fn auto_transcribe() -> bool {
    setting("whisper_auto_transcribe").as_deref() == Some("true")
}

#[cfg(not(target_family = "wasm"))]
fn is_downloaded(model: &str) -> bool {
    app().is_ok_and(|a| whisper::is_model_downloaded(&a, model))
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
    whisper::MODELS
        .iter()
        .map(|m| Model {
            name: m.name,
            display: m.display_name,
            size: m.size,
            ram: m.ram_required,
            downloaded: if fixture {
                m.name == DEFAULT_MODEL && std::env::var("VECTOR_TRANSCRIPT").is_ok_and(|v| v != "missing")
            } else {
                is_downloaded(m.name)
            },
        })
        .collect()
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
    whisper::download_whisper_model(&app, &model).await.map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(target_family = "wasm")]
pub async fn download(model: String) -> Result<(), String> {
    whisper::download(&model).await
}

#[cfg(not(target_family = "wasm"))]
pub async fn delete(model: String) -> bool {
    match app() {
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

#[cfg(not(target_family = "wasm"))]
async fn run(model: &str, translate: bool, audio: Audio) -> Result<whisper::TranscriptionResult, String> {
    let app = app()?;
    let r = whisper::transcribe(&app, model, translate, audio).await.map_err(|e| e.to_string());
    linger();
    r
}

#[cfg(target_family = "wasm")]
async fn run(model: &str, translate: bool, audio: Audio) -> Result<whisper::TranscriptionResult, String> {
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
    run(&model, false, audio(input).await?).await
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
        if whisper::check_ctx_idle(ttl) {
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
pub async fn voice(input: vector_media::audio_engine::AudioInput) -> Result<Voice, String> {
    let (model, on) = choice();
    let (native, audio) = match fixture() {
        Some(r) => (r, None),
        None => {
            let audio = audio(input).await?;
            let keep = on.then(|| audio.clone());
            (run(&model, false, audio).await?, keep)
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
    if !whisper_first(&model, &native.language, &to)
        && let Some(t) = translate(text, &from, &to).await
    {
        return Ok(Voice { native, translated: Some(Translated { text: t, from, to, ats: None }) });
    }
    let english = match audio.filter(|_| translates(&model) && native.language != "en") {
        Some(audio) => {
            let r = run(&model, true, audio).await;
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
            run(&model, false, pcm).await?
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
        assert!(!whisper_first("medium", "ja", "fr"));
        assert!(!whisper_first("small", "en", "de"));
        assert!(!whisper_first("tiny", "hi", "en"));
    }

    #[test]
    fn languages_without_a_model_go_through_whisper_english() {
        assert!(whisper_first("small", "sw", "en"));
        assert!(whisper_first("medium", "cy", "es"));
        assert!(!whisper_first("tiny", "sw", "en"));
    }

    #[test]
    fn a_chosen_hy_translates_transcripts_itself() {
        assert!(through_whisper("small", "hi", false, true), "Firefox: Whisper's English first");
        assert!(!through_whisper("small", "hi", true, true), "Hy chosen: Hy reads the Hindi");
        assert!(!through_whisper("small", "sw", true, false), "Hy reads what Firefox lacks");
    }
}

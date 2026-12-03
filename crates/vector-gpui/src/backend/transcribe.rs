//! Whisper on the desktop client's module: the account's model choice, the download, and a
//! transcription of an attachment off the UI thread.

use vector_media::whisper;

pub const DEFAULT_MODEL: &str = "small";

fn app() -> Result<tauri::AppHandle, String> {
    // Every model path here (list, download, delete, transcribe) knows aligned copies.
    whisper::aligned::enable();
    vector_media::TAURI_APP.get().copied().ok_or_else(|| "Audio engine not started".to_string()) // i18n-exempt: developer error
}

fn setting(key: &str) -> Option<String> {
    vector_core::db::settings::get_sql_setting(key.to_string()).ok().flatten().filter(|v| !v.is_empty())
}

/// The account's chosen model and whether it translates to English.
pub fn choice() -> (String, bool) {
    let model = setting("whisper_model_name").unwrap_or_else(|| DEFAULT_MODEL.to_string());
    let translate = setting("whisper_auto_translate").as_deref() == Some("true");
    (model, translate)
}

pub fn auto_transcribe() -> bool {
    setting("whisper_auto_transcribe").as_deref() == Some("true")
}

pub fn downloaded(model: &str) -> bool {
    fixture().is_some() || app().is_ok_and(|a| whisper::is_model_downloaded(&a, model))
}

/// A model as the Voice page lists it.
#[derive(Clone)]
pub struct Model {
    pub name: &'static str,
    pub display: &'static str,
    /// Megabytes on disk, and of memory it needs to run.
    pub size: usize,
    pub ram: usize,
    pub translate: bool,
    pub downloaded: bool,
}

pub fn models() -> Vec<Model> {
    let fixture = fixture().is_some();
    let app = app().ok();
    whisper::MODELS
        .iter()
        .map(|m| Model {
            name: m.name,
            display: m.display_name,
            size: m.size,
            ram: m.ram_required,
            translate: m.supports_translate,
            downloaded: if fixture {
                m.name == DEFAULT_MODEL && std::env::var("VECTOR_TRANSCRIPT").is_ok_and(|v| v != "missing")
            } else {
                app.as_ref().is_some_and(|a| whisper::is_model_downloaded(a, m.name))
            },
        })
        .collect()
}

/// This device's memory in megabytes, which bounds the models it can run.
pub fn memory_mb() -> u64 {
    if fixture().is_some() {
        return 2048;
    }
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    sys.total_memory() / (1024 * 1024)
}

pub fn set(key: &'static str, value: impl ToString) {
    let _ = vector_core::db::settings::set_sql_setting(key.to_string(), value.to_string());
}

pub async fn download(model: String) -> Result<(), String> {
    let app = app()?;
    whisper::download_whisper_model(&app, &model).await.map(|_| ()).map_err(|e| e.to_string())
}

pub async fn delete(model: String) -> bool {
    match app() {
        Ok(app) => whisper::delete_whisper_model(app, model).await,
        Err(_) => false,
    }
}

pub fn cancel_download() {
    tauri::async_runtime::spawn(whisper::cancel_whisper_download());
}

/// Transcribe a file, downloading the model first if it isn't here.
pub async fn transcribe(input: vector_media::audio_engine::AudioInput) -> Result<whisper::TranscriptionResult, String> {
    if let Some(r) = fixture() {
        return Ok(r);
    }
    let (model, _) = choice();
    transcribe_with(input, model).await
}

/// [`transcribe`] with a model named rather than chosen in settings.
pub async fn transcribe_with(input: vector_media::audio_engine::AudioInput, model: String) -> Result<whisper::TranscriptionResult, String> {
    if let Some(r) = fixture() {
        return Ok(r);
    }
    let app = app()?;
    let (_, translate) = choice();
    let audio = tokio::task::spawn_blocking(move || vector_media::audio::decode_for_whisper(&input))
        .await
        .map_err(|e| e.to_string())??;
    let r = whisper::transcribe(&app, &model, translate, audio).await.map_err(|e| e.to_string());
    linger();
    r
}

/// The model (about 470 MB at small) stays loaded only through a burst of voice notes: it is let
/// go once none has used it for this long. `VECTOR_WHISPER_LINGER_SECS` sets it; 0 leaves only
/// the 3-minute maintenance unload.
fn linger() {
    static SECS: std::sync::LazyLock<u64> = std::sync::LazyLock::new(|| {
        std::env::var("VECTOR_WHISPER_LINGER_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(60)
    });
    let ttl = std::time::Duration::from_secs(*SECS);
    if ttl.is_zero() {
        return;
    }
    // spawn-detached: a timer over the process-wide model cache, no account state.
    tokio::spawn(async move {
        tokio::time::sleep(ttl + std::time::Duration::from_millis(250)).await;
        if whisper::check_ctx_idle(ttl) {
            crate::trim::soon();
        }
    });
}

/// Dictation: the recording held for the preview, as one line of text.
pub async fn transcribe_recording() -> Result<String, String> {
    let r = match fixture() {
        Some(r) => r,
        None => {
            let app = app()?;
            let (model, _) = choice();
            let audio = vector_media::voice::AudioRecorder::global().pending_for_whisper()?;
            let r = whisper::transcribe(&app, &model, false, audio).await.map_err(|e| e.to_string());
            linger();
            r?
        }
    };
    Ok(r.sections.iter().map(|s| s.text.trim()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" "))
}

/// `VECTOR_TRANSCRIPT`: a canned transcript for reference renders, which have no model.
fn fixture() -> Option<whisper::TranscriptionResult> {
    std::env::var_os("VECTOR_TRANSCRIPT")?;
    let section = |at: i64, text: &str| whisper::TranscriptionSection { text: text.into(), at, confidence: 0.9 };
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

//! Builds without the `whisper` feature transcribe nothing: nothing that would ask is drawn.
#![allow(dead_code)]

use vector_media::audio_engine::AudioInput;

pub const AVAILABLE: bool = false;

const UNAVAILABLE: &str = "This build has no speech to text"; // i18n-exempt: developer error

/// What a transcription would hand back.
pub struct Transcription {
    pub sections: Vec<Section>,
    pub lang: String,
    pub language: String,
    pub confidence: f32,
}

pub struct Section {
    pub text: String,
    pub at: i64,
    pub confidence: f32,
}

#[derive(Clone, Default)]
pub struct Hint {
    pub language: Option<String>,
    pub writes: Vec<(String, f32)>,
    pub speaker: Option<Speaker>,
}

#[derive(Clone)]
pub struct Speaker {
    pub contact: String,
    pub account: std::sync::Arc<vector_core::db::Session>,
}

#[derive(Clone)]
pub struct Model {
    pub name: &'static str,
    pub display: &'static str,
    pub size: usize,
    pub ram: usize,
    pub downloaded: bool,
}

pub struct Language {
    pub file: &'static str,
    pub langs: &'static [&'static str],
    pub bytes: u64,
}

#[derive(Clone)]
pub struct Helper {
    pub name: &'static str,
    pub size: usize,
    pub downloaded: bool,
}

pub struct Translated {
    pub text: String,
    pub from: String,
    pub to: String,
    pub ats: Option<Vec<crate::transcript::Section>>,
}

pub struct Voice {
    pub native: Transcription,
    pub translated: Option<Translated>,
}

pub fn choice() -> (String, bool) {
    (String::new(), false)
}

pub fn leans_on_sender() -> bool {
    false
}

pub fn auto_transcribe() -> bool {
    false
}

pub fn downloaded(_: &str) -> bool {
    false
}

pub fn models() -> Vec<Model> {
    Vec::new()
}

pub fn languages() -> Vec<Language> {
    Vec::new()
}

pub fn helper() -> Option<Helper> {
    None
}

pub fn memory_mb() -> u64 {
    0
}

pub fn suits_large() -> bool {
    false
}

pub fn set(_: &'static str, _: impl ToString) {}

pub async fn download(_: String) -> Result<(), String> {
    Err(UNAVAILABLE.into())
}

pub async fn delete(_: String) -> bool {
    false
}

pub async fn delete_language(_: &'static str) -> bool {
    false
}

pub fn cancel_download() {}

pub async fn window(
    _: String,
    _: Vec<f32>,
    _: Option<String>,
    _: bool,
    _: bool,
    _: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> Result<Transcription, String> {
    Err(UNAVAILABLE.into())
}

pub fn is_sound_tag(_: &str) -> bool {
    false
}

#[cfg(feature = "devctl")]
pub async fn transcribe(_: AudioInput) -> Result<Transcription, String> {
    Err(UNAVAILABLE.into())
}

#[cfg(feature = "devctl")]
pub async fn transcribe_with(_: AudioInput, _: String) -> Result<Transcription, String> {
    Err(UNAVAILABLE.into())
}

pub fn sentences_in(_: &Transcription, _: &str) -> Vec<crate::transcript::Section> {
    Vec::new()
}

pub fn sentences(_: &Transcription) -> Vec<crate::transcript::Section> {
    Vec::new()
}

pub fn whisper_first(_: &str, _: &str, _: &str) -> bool {
    false
}

pub async fn voice(_: AudioInput, _: Hint) -> Result<Voice, String> {
    Err(UNAVAILABLE.into())
}

pub async fn transcribe_recording() -> Result<String, String> {
    Err(UNAVAILABLE.into())
}

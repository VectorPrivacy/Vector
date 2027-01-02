//! The call commands, as the desktop shell's: each a thin door into core's session.

use crate::calls::session;

/// Ring `npub`; the rest arrives as `call_state` events. A refused microphone still places it, muted.
#[cfg(not(target_family = "wasm"))]
pub async fn start(npub: String) -> Result<(), String> {
    crate::mic_access::ask().await;
    vector_core::db::scoped(session::start(npub, false))
        .await
        .map(|_| ())
}

#[cfg(not(target_family = "wasm"))]
pub async fn accept() -> Result<(), String> {
    crate::mic_access::ask().await;
    vector_core::db::scoped(session::accept()).await
}

/// Ring `npub`. Called inside the tap: the browser starts audio only there, so the page's
/// microphone and speaker open before the call is placed.
#[cfg(target_family = "wasm")]
pub fn start(npub: String) -> impl std::future::Future<Output = Result<(), String>> {
    let audio = vector_media::calls::page::prepare();
    with_audio(audio, async move { vector_core::db::scoped(session::start(npub, false)).await.map(|_| ()) })
}

#[cfg(target_family = "wasm")]
pub fn accept() -> impl std::future::Future<Output = Result<(), String>> {
    let audio = vector_media::calls::page::prepare();
    with_audio(audio, async move { vector_core::db::scoped(session::accept()).await })
}

/// `go` once the page's audio is up; anything that fails takes the microphone back.
#[cfg(target_family = "wasm")]
async fn with_audio(audio: impl std::future::Future<Output = Result<(), String>>, go: impl std::future::Future<Output = Result<(), String>>) -> Result<(), String> {
    use vector_media::calls::page;
    if let Err(e) = audio.await {
        page::release();
        return Err(if e == crate::mic_access::DENIED { crate::t::call_mic_off().to_string() } else { e });
    }
    go.await.inspect_err(|_| page::release())
}

/// A call that ended before its audio ran still holds the microphone the tap opened.
#[cfg(target_family = "wasm")]
pub fn ended() {
    vector_media::calls::page::release();
}

pub async fn reject() -> Result<(), String> {
    vector_core::db::scoped(session::reject()).await
}

pub async fn hangup() -> Result<(), String> {
    vector_core::db::scoped(session::hangup()).await
}

pub async fn set_muted(on: bool) -> Result<(), String> {
    vector_core::db::scoped(session::set_muted(on)).await
}

pub async fn set_volume(volume: f32) -> Result<(), String> {
    vector_core::db::scoped(session::set_volume(volume)).await
}

pub async fn set_share_volume(volume: f32) -> Result<(), String> {
    vector_core::db::scoped(session::set_share_volume(volume)).await
}

/// The call the session holds, for a UI that missed its events.
pub fn status() -> Option<serde_json::Value> {
    session::snapshot().and_then(|s| serde_json::to_value(s).ok())
}

/// Off Clearnet, calls connect only once the account agrees: the network's name, or `Some(None)`
/// while the choice hasn't loaded.
pub fn off_clearnet_label() -> Option<Option<String>> {
    use vector_core::transport::Kind;
    match vector_core::transport::preference() {
        Some(Kind::Clearnet) => None,
        Some(k) => Some(Some(k.label().to_string())),
        None => Some(None),
    }
}

pub fn allow_realtime() {
    vector_core::transport::realtime::grant();
}

/// The engine's own microphone test: the call's capture chain, metered by `mic_level` events.
pub async fn mic_test_start() -> Result<(), String> {
    if session::snapshot().is_some() {
        return Err(crate::t::call_in_progress().into());
    }
    crate::mic_access::require().await?;
    vector_core::db::scoped(session::mic_test_start()).await
}

pub fn mic_test_stop() {
    session::mic_test_stop();
}

pub fn mic_test_level() -> Option<f32> {
    session::mic_test_level()
}

/// One of our pictures starts or stops; the codec is the first of ours the peer decodes.
pub async fn set_video(kind: vector_core::calls::wire::VideoKind, on: bool) -> Result<(), String> {
    vector_core::db::scoped(session::set_video(kind, on)).await
}

/// Why the peer couldn't see a picture of ours, if they couldn't.
pub fn can_send_video() -> Result<(), String> {
    session::can_send_video()
}

/// How much of our screen and camera to send, remembered and applied at once.
pub fn set_video_choice(choice: vector_core::calls::settings::VideoChoice) -> Result<(), String> {
    vector_core::calls::set_video_choice(choice)
}

pub fn video_choice() -> vector_core::calls::settings::VideoChoice {
    vector_core::calls::settings::video_choice()
}

/// The shared screen's sound, captured by this platform itself.
pub async fn set_share_audio(on: bool) -> Result<(), String> {
    vector_core::db::scoped(session::set_share_audio(on, true)).await
}

/// The sound of what was just picked: its source, and whether it goes out.
pub async fn share_sound(source: vector_core::calls::share::ShareSource, on: bool) -> Result<(), String> {
    session::set_share_source(source);
    set_share_audio(on).await
}

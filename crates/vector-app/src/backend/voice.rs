//! Voice Channel calls, through the core's session: join, leave, who is in each call, and a
//! moderator's directives.

use nostr_sdk::prelude::*;
use serde_json::Value;
use vector_core::calls::voice;
use vector_core::db;

/// Join a voice Channel's call, leaving any other. Called inside the tap: the browser starts
/// audio only there. A refused microphone still joins, hearing everyone.
#[cfg(target_family = "wasm")]
pub fn join(community_id: String, channel_id: String) -> impl std::future::Future<Output = Result<Value, String>> {
    let audio = vector_media::calls::page::prepare();
    async move {
        let _ = audio.await;
        let state = db::scoped(async move { voice::join(&community_id, &channel_id).await })
            .await
            .inspect_err(|_| vector_media::calls::page::release())?;
        serde_json::to_value(state).map_err(|e| e.to_string())
    }
}

/// Join a voice Channel's call, leaving any other.
#[cfg(not(target_family = "wasm"))]
pub async fn join(community_id: String, channel_id: String) -> Result<Value, String> {
    crate::mic_access::ask().await;
    let state = db::scoped(async move { voice::join(&community_id, &channel_id).await }).await?;
    serde_json::to_value(state).map_err(|e| e.to_string())
}

/// Every Channel's call and any party: for quitting.
pub async fn leave() {
    db::scoped(voice::leave()).await
}

pub async fn leave_channels() {
    db::scoped(voice::leave_channels()).await
}

pub fn state() -> Option<Value> {
    voice::channel_snapshot().and_then(|s| serde_json::to_value(s).ok())
}

pub fn party() -> Option<Value> {
    vector_core::calls::party::snapshot().and_then(|s| serde_json::to_value(s).ok())
}

pub async fn leave_party() {
    db::scoped(vector_core::calls::party::leave()).await
}

pub fn set_party_muted(on: bool) -> Result<(), String> {
    vector_core::calls::party::set_muted(on)
}

pub fn set_party_deafened(on: bool) -> Result<(), String> {
    vector_core::calls::party::set_deafened(on)
}

pub fn present(channel_id: &str) -> Value {
    serde_json::to_value(voice::in_call(channel_id)).unwrap_or_default()
}

pub fn set_muted(on: bool) -> Result<(), String> {
    voice::set_muted(on)
}

pub fn set_deafened(on: bool) -> Result<(), String> {
    voice::set_deafened(on)
}

pub fn set_volume(npub: &str, volume: f32) -> Result<(), String> {
    let pk = PublicKey::from_bech32(npub).map_err(|e| e.to_string())?;
    voice::set_peer_volume(&pk, volume)
}

/// What this account may do to `npub` here: (mute, deafen, move).
pub fn powers(community_id: &str, npub: &str) -> (bool, bool, bool) {
    let Ok(pk) = PublicKey::from_bech32(npub) else { return (false, false, false) };
    let p = voice::powers(community_id, &pk);
    (p.mute, p.deafen, p.move_)
}

pub async fn moderate(community_id: String, channel_id: String, npub: String, action: &'static str, to: Option<String>) -> Result<(), String> {
    let pk = PublicKey::from_bech32(&npub).map_err(|e| e.to_string())?;
    db::scoped(async move { voice::moderate(&community_id, &channel_id, &pk, action, to.as_deref()).await }).await
}

/// Our camera or screen to the voice call, or stopped.
pub async fn set_video(kind: vector_core::calls::wire::VideoKind, on: bool) -> Result<(), String> {
    vector_core::db::scoped(async move { vector_core::calls::voice::set_video(kind, on) }).await
}

/// Which of a member's pictures this device shows.
pub async fn watch(npub: String, screen: bool, camera: bool) -> Result<(), String> {
    let member = nostr_sdk::prelude::PublicKey::parse(&npub).map_err(|e| e.to_string())?;
    let want = vector_core::calls::wire::Tracks { camera, screen };
    vector_core::db::scoped(async move { vector_core::calls::voice::watch(&member, want) }).await
}

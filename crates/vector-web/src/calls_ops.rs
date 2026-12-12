//! The call commands: each a door into core's call session or a voice Channel's call.

use std::future::Future;
use std::pin::Pin;

use serde_json::{json, Value};
use vector_core::calls::session;
use vector_core::calls::settings::{self, AudioSettings};
use vector_core::calls::voice;
use vector_core::calls::wire::{Tracks, VideoKind};

use crate::calls::tell;
use crate::commands::{to_value, Args};

fn member(a: &Args) -> Result<nostr_sdk::prelude::PublicKey, String> {
    nostr_sdk::prelude::PublicKey::parse(&a.str("npub")?).map_err(|e| e.to_string())
}

pub fn dispatch<'a>(cmd: &'a str, a: &'a Args) -> Pin<Box<dyn Future<Output = Option<Result<Value, String>>> + 'a>> {
    Box::pin(async move {
        let result = match cmd {
            "call_start" => match a.str("npub") {
                Ok(npub) => session::start(npub, a.bool("video").unwrap_or(false)).await.and_then(to_value),
                Err(e) => Err(e),
            },
            "call_accept" => session::accept().await.and_then(to_value),
            "call_reject" => session::reject().await.and_then(to_value),
            "call_hangup" => session::hangup().await.and_then(to_value),
            "call_set_muted" => match a.bool("muted") {
                Some(on) => session::set_muted(on).await.and_then(to_value),
                None => Err("Missing muted".into()),
            },
            "call_set_away" => match a.bool("on") {
                Some(on) => session::set_away(on).await.and_then(to_value),
                None => Err("Missing on".into()),
            },
            "call_set_volume" => match a.de::<f32>("volume") {
                Ok(v) => session::set_volume(v).await.and_then(to_value),
                Err(e) => Err(e),
            },
            "call_set_share_volume" => match a.de::<f32>("volume") {
                Ok(v) => session::set_share_volume(v).await.and_then(to_value),
                Err(e) => Err(e),
            },
            "call_video_set" => match (a.de::<VideoKind>("kind"), a.bool("on")) {
                (Ok(kind), Some(on)) => session::set_video(kind, on).await.and_then(to_value),
                (Err(e), _) => Err(e),
                (_, None) => Err("Missing on".into()),
            },
            "call_video_pause" => match a.bool("on") {
                Some(on) => session::set_video_pause(on).await.and_then(to_value),
                None => Err("Missing on".into()),
            },
            "call_video_prefs" => match a.de::<VideoKind>("kind") {
                Ok(kind) => {
                    let rung = a.de::<Option<u32>>("rung").ok().flatten().map(|r| r as usize);
                    let fps = a.de::<Option<u32>>("fps").ok().flatten();
                    session::set_video_prefs(kind, rung, fps).and_then(to_value)
                }
                Err(e) => Err(e),
            },
            "call_video_caps" => match (a.de::<Vec<String>>("encode"), a.de::<Vec<String>>("decode")) {
                (Ok(encode), Ok(decode)) => {
                    session::set_video_caps(encode, decode);
                    Ok(Value::Null)
                }
                (Err(e), _) | (_, Err(e)) => Err(e),
            },
            "call_share_audio" => Err("Not available in the browser".into()),
            // A browser has no IP transport: every path already runs through a relay.
            "realtime_direct_get" => Ok(Value::Bool(false)),
            "realtime_direct_set" => Ok(Value::Null),
            "call_audio_settings_get" => vector_core::db::scoped_result(async { Ok(settings::load()) }).await.and_then(to_value),
            "call_audio_settings_set" => match a.de::<AudioSettings>("settings") {
                Ok(s) => vector_core::db::scoped_result(async move { settings::set(s) }).await.map(|_| {
                    tell("settings", json!({ "settings": settings::current() }));
                    Value::Null
                }),
                Err(e) => Err(e),
            },
            "call_status" => to_value(session::snapshot()),
            "voice_join" => match (a.str("communityId"), a.str("channelId")) {
                (Ok(c), Ok(ch)) => vector_core::db::scoped_result(async move { voice::join(&c, &ch).await }).await.and_then(to_value),
                (Err(e), _) | (_, Err(e)) => Err(e),
            },
            "voice_leave" => {
                vector_core::db::scoped(voice::leave()).await;
                Ok(Value::Null)
            }
            "voice_state" => to_value(vector_core::db::scoped(async { voice::snapshot() }).await),
            "voice_set_muted" => match a.bool("on") {
                Some(on) => vector_core::db::scoped_result(async move { voice::set_muted(on) }).await.map(|_| Value::Null),
                None => Err("Missing on".into()),
            },
            "voice_set_away" => match a.bool("on") {
                Some(on) => {
                    vector_core::db::scoped(async move { voice::set_away(on) }).await;
                    Ok(Value::Null)
                }
                None => Err("Missing on".into()),
            },
            "voice_set_deafened" => match a.bool("on") {
                Some(on) => vector_core::db::scoped_result(async move { voice::set_deafened(on) }).await.map(|_| Value::Null),
                None => Err("Missing on".into()),
            },
            "calls_mic_get" => to_value(vector_core::db::scoped(async { vector_core::calls::settings::mic_state() }).await),
            "calls_mic_set" => match (a.bool("muted"), a.bool("deafened")) {
                (Some(muted), Some(deafened)) => vector_core::db::scoped_result(vector_core::calls::set_mic(vector_core::calls::settings::MicState { muted, deafened }))
                    .await
                    .map(|_| Value::Null),
                _ => Err("Missing muted or deafened".into()),
            },
            "voice_video" => match (a.de::<VideoKind>("kind"), a.bool("on")) {
                (Ok(kind), Some(on)) => vector_core::db::scoped_result(async move { voice::set_video(kind, on) }).await.map(|_| Value::Null),
                (Err(e), _) => Err(e),
                (_, None) => Err("Missing on".into()),
            },
            "voice_watch" => match member(a) {
                Ok(pk) => {
                    let want = Tracks { camera: a.bool("camera").unwrap_or(false), screen: a.bool("screen").unwrap_or(false) };
                    vector_core::db::scoped_result(async move { voice::watch(&pk, want) }).await.map(|_| Value::Null)
                }
                Err(e) => Err(e),
            },
            "voice_set_volume" => match (member(a), a.de::<f32>("volume")) {
                (Ok(pk), Ok(volume)) => vector_core::db::scoped_result(async move { voice::set_peer_volume(&pk, volume) }).await.map(|_| Value::Null),
                (Err(e), _) | (_, Err(e)) => Err(e),
            },
            "voice_moderate" => match (a.str("communityId"), a.str("channelId"), member(a), a.str("action")) {
                (Ok(c), Ok(ch), Ok(pk), Ok(action)) => {
                    let to = a.opt_str("to");
                    vector_core::db::scoped_result(async move { voice::moderate(&c, &ch, &pk, &action, to.as_deref()).await }).await.map(|_| Value::Null)
                }
                (Err(e), ..) | (_, Err(e), ..) | (_, _, Err(e), _) | (.., Err(e)) => Err(e),
            },
            "voice_powers" => match (a.str("communityId"), member(a)) {
                (Ok(c), Ok(pk)) => to_value(vector_core::db::scoped(async move { voice::powers(&c, &pk) }).await),
                (Err(e), _) | (_, Err(e)) => Err(e),
            },
            "voice_present" => match a.str("channelId") {
                Ok(ch) => to_value(vector_core::db::scoped(async move { voice::in_call(&ch) }).await),
                Err(e) => Err(e),
            },
            _ => return None,
        };
        Some(result)
    })
}

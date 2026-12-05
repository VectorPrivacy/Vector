//! Vector Web: vector-core in a browser Web Worker.
//!
//! The page talks to this module the way the desktop frontend talks to Tauri:
//! `invoke(command, argsJson)` resolves to a JSON string, and backend events
//! arrive through the sink registered with `set_event_sink`. Commands mirror the
//! Tauri handlers' names and argument shapes so the frontend runs unmodified.

#![cfg(target_arch = "wasm32")]

mod account;
mod calls;
mod calls_ops;
mod chat_ops;
mod community_ops;
mod network_ops;
mod profile_ops;
mod push_ops;
mod selfsync;
mod signers;
mod storage;
mod attachments;
mod catchup;
mod clock;
mod commands;
mod community;
mod events;
mod files;
mod images;
mod emitter;
mod emoji_ops;
mod encryption;
mod messaging;
mod rail;
mod start;
mod miniapps;
mod sync;
mod transfer;

use std::path::PathBuf;
use std::pin::Pin;

/// A feature module's commands: `None` when the command isn't its own.
type Module = for<'a> fn(&'a str, &'a commands::Args) -> Pin<Box<dyn std::future::Future<Output = Option<Result<serde_json::Value, String>>> + 'a>>;

/// Consulted in order for commands the core dispatcher doesn't answer.
const MODULES: &[Module] = &[signers::dispatch, miniapps::dispatch, emoji_ops::dispatch, chat_ops::dispatch, profile_ops::dispatch, network_ops::dispatch, community_ops::dispatch, rail::dispatch, start::dispatch, calls_ops::dispatch, push_ops::dispatch, transfer::dispatch];

use wasm_bindgen::prelude::*;

/// Root of every account's files inside the OPFS pool.
const APP_DATA: &str = "/vector";

#[wasm_bindgen]
pub fn set_event_sink(sink: js_sys::Function) {
    emitter::set_sink(sink);
}

/// Mount storage and initialise core. Must run in a dedicated worker: the OPFS
/// pool needs synchronous access handles, which pages don't get.
#[wasm_bindgen]
pub async fn start(version: String, level: String) -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    storage::install(&level).await?;
    if page_hostname().is_some_and(|h| h.ends_with(".onion")) {
        let onion = "http://mag2izmzc7nlzx3iixzi7kdppr7hm2p7kcwnqg6j7kluhp2htcrfphqd.onion";
        vector_core::net::set_host_aliases(&[("magnitude.vectorapp.io", onion), ("magnitude.jskitty.com", onion)]);
    }

    signers::install();
    calls::install();
    vector_core::requests::enable_shield();
    vector_core::db::set_app_version(version);
    vector_core::db::set_download_dir(PathBuf::from("/downloads"));
    vector_core::VectorCore::init(vector_core::CoreConfig {
        data_dir: PathBuf::from(APP_DATA),
        event_emitter: Some(Box::new(emitter::WebEmitter)),
    })
    .map_err(|e| JsValue::from_str(&e.to_string()))?;

    // spawn-detached: the processor serves whichever account is live, as on desktop.
    // Bound here it would keep the pre-login session, whose queue nothing fills.
    vector_core::rt::spawn(vector_core::profile::sync::start_profile_sync_processor(
        std::sync::Arc::new(sync::WebProfileSyncHandler),
    ));

    // Pick up the account a previous visit left active.
    if let Ok(Some(npub)) = vector_core::db::read_active_account_file() {
        if vector_core::db::set_current_account(npub.clone()).is_ok() {
            if let Err(e) = vector_core::db::init_database(&npub) {
                vector_core::log_warn!("[Web] account init failed: {e}");
            }
        }
    }
    Ok(())
}

/// Run one IPC command. `args` is the JSON object the frontend passed to
/// `invoke`; the result is the command's return value as JSON.
#[wasm_bindgen]
pub async fn invoke(cmd: String, args: String) -> Result<String, JsValue> {
    let args: serde_json::Value = serde_json::from_str(&args).unwrap_or(serde_json::Value::Null);
    match commands::dispatch(&cmd, commands::Args(args)).await {
        Ok(v) => Ok(v.to_string()),
        Err(e) => Err(JsValue::from_str(&e)),
    }
}

/// The bytes and type of media this account holds, for the page to show as a blob; null when
/// it isn't held, or is an SVG (a blob is a document on this origin, with no sandbox).
#[wasm_bindgen]
pub async fn media_bytes(hash: String) -> JsValue {
    let Some(hash) = vector_core::simd::hex::hex_to_bytes_32_checked(&hash) else { return JsValue::NULL };
    match vector_core::media::held_bytes(&hash).await {
        Some((bytes, mime)) if !mime.starts_with("image/svg") => {
            let out = js_sys::Object::new();
            let _ = js_sys::Reflect::set(&out, &"bytes".into(), &js_sys::Uint8Array::from(&bytes[..]));
            let _ = js_sys::Reflect::set(&out, &"mime".into(), &mime.into());
            out.into()
        }
        _ => JsValue::NULL,
    }
}

/// A raw-body command: `invoke(cmd, bytes, { headers })` on desktop.
#[wasm_bindgen]
pub async fn invoke_bytes(cmd: String, bytes: Vec<u8>, headers: String) -> Result<String, JsValue> {
    let headers: serde_json::Value = serde_json::from_str(&headers).unwrap_or_default();
    let header = |k: &str| headers.get(k).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    match cmd.as_str() {
        "cache_file_bytes" => {
            let name = vector_core::simd::base64::STANDARD
                .decode_to_vec(header("file-name"))
                .ok()
                .and_then(|b| String::from_utf8(b).ok())
                .unwrap_or_default();
            Ok(files::cache_bytes(bytes, name, header("extension")).to_string())
        }
        "miniapp_rt_send" => match miniapps::rt_send(&header("label"), bytes).await {
            Ok(_) => Ok("null".into()),
            Err(e) => Err(JsValue::from_str(&e)),
        },
        _ => Err(JsValue::from_str(&format!("`{cmd}` does not take a raw body on Vector Web"))),
    }
}

/// The hostname this worker's page was served from.
fn page_hostname() -> Option<String> {
    let location = js_sys::Reflect::get(&js_sys::global(), &"location".into()).ok()?;
    js_sys::Reflect::get(&location, &"hostname".into()).ok()?.as_string()
}

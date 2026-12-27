//! Attachment downloads: fetched, opened and held in memory; one too large to hold, or any the
//! account keeps, goes to the media store sealed. Events match the Tauri client's.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use web_time::Instant;

use serde_json::json;
use vector_core::{DownloadError, DownloadStep, STATE, VectorCore, db};

/// What a finished fetch holds: the plaintext, or a file already kept in the media store.
enum Fetched {
    Bytes(Vec<u8>),
    #[cfg(not(target_family = "wasm"))]
    Kept(vector_core::resume::KeptDownload),
}

/// Running downloads by id, with whether each was asked to stop.
static ACTIVE: LazyLock<Mutex<HashMap<String, bool>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// One download per attachment id; its stop retires with it.
struct Active(String);

impl Active {
    fn claim(id: &str) -> Option<Self> {
        let id = id.to_ascii_lowercase();
        let mut active = ACTIVE.lock().unwrap_or_else(|e| e.into_inner());
        if active.contains_key(&id) {
            return None;
        }
        active.insert(id.clone(), false);
        Some(Active(id))
    }

    fn cancelled(&self) -> bool {
        ACTIVE
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&self.0)
            .copied()
            .unwrap_or(false)
    }
}

impl Drop for Active {
    fn drop(&mut self) {
        ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
    }
}

/// Whether any download runs: one that read the old setting could still keep a file.
pub fn any_running() -> bool {
    !ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

/// Stop every running download: the account they belong to is leaving.
pub fn cancel_all() {
    ACTIVE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .values_mut()
        .for_each(|stop| *stop = true);
}

/// Stop a download at its next chunk. True when one was running, so its outcome event is owed.
pub fn cancel(attachment_id: &str) -> bool {
    match ACTIVE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_mut(&attachment_id.to_ascii_lowercase())
    {
        Some(stop) => {
            *stop = true;
            true
        }
        None => false,
    }
}

fn emit(event: &str, payload: serde_json::Value) {
    vector_core::emit_event(event, &payload);
}

/// A file that came without a size, asked of its server; the row learns it as an edit would.
pub async fn probe_size(msg_id: String, attachment_id: String) {
    if VectorCore.probe_attachment_size(&msg_id, &attachment_id).await.is_none() {
        return;
    }
    if let Some((chat_id, message)) = VectorCore.get_message(&msg_id).await {
        emit("message_update", json!({ "old_id": message.id, "message": message, "chat_id": chat_id }));
    }
}

/// What a download reports once every server its message names holds no such file.
pub const GONE_EVERYWHERE: &str = "No longer on any media server"; // i18n-exempt: sentinel, matched and shown translated

/// Whether every source the message itself names answers that it holds no such file. A guessed
/// mirror can rescue a file, never keep it in doubt, so only the named ones are asked.
async fn gone_everywhere(att: &vector_core::Attachment) -> bool {
    let Ok(client) = vector_core::net::build_http_client_with_options(None, Some(vector_core::net::transfer_stall()), true) else {
        return false;
    };
    let mut named = att.all_urls().peekable();
    if named.peek().is_none() {
        return false;
    }
    for url in named {
        if vector_core::net::validate_url_not_private(url).is_err() {
            return false;
        }
        let asked = vector_core::net::proxied_request(&client, reqwest::Method::GET, url).await.send();
        let Ok(Ok(res)) = vector_core::rt::time::timeout(std::time::Duration::from_secs(15), asked).await else {
            return false;
        };
        if !not_on_server(res).await {
            return false;
        }
    }
    true
}

/// A 404 or 410, from the server itself or passed on by the privacy proxy from its source.
async fn not_on_server(res: vector_core::net::Resp) -> bool {
    let status = res.status().as_u16();
    if matches!(status, 404 | 410) {
        return true;
    }
    status == 502
        && res.content_length().is_some_and(|n| n <= 4096)
        && res
            .json::<serde_json::Value>()
            .await
            .is_ok_and(|b| matches!(b.get("source_status").and_then(serde_json::Value::as_u64), Some(404 | 410)))
}

fn fail(chat: &str, msg_id: &str, attachment_id: &str, reason: &str) -> bool {
    vector_core::log_net_fail!("attachment {attachment_id} of {msg_id}: {reason}");
    emit(
        "attachment_download_result",
        json!({ "profile_id": chat, "msg_id": msg_id, "id": attachment_id, "success": false, "result": reason, "partial": partial(attachment_id) }),
    );
    false
}

/// The bytes a stopped download left to resume from: (bytes, total).
#[cfg(target_family = "wasm")]
fn partial(_attachment_id: &str) -> Option<(u64, Option<u64>)> {
    None
}

#[cfg(not(target_family = "wasm"))]
fn partial(attachment_id: &str) -> Option<(u64, Option<u64>)> {
    let part = vector_core::resume::part_for(attachment_id).ok()?;
    vector_core::resume::read_checkpoint(&part).map(|c| (c.offset, c.total))
}

/// Every download of this account stopped part-way, by attachment id.
pub fn paused() -> HashMap<String, (u64, Option<u64>)> {
    #[cfg(target_family = "wasm")]
    return HashMap::new();
    #[cfg(not(target_family = "wasm"))]
    vector_core::resume::paused().into_iter().map(|(id, c)| (id, (c.offset, c.total))).collect()
}

/// An attachment's bytes brought here for a Copy or Save: its content hash once they are.
/// `playing` is its stream, whose held bytes aren't fetched again.
pub async fn fetch(chat: String, msg_id: String, attachment_id: String, playing: Playing) -> Option<String> {
    let (_, message) = VectorCore.get_message(&msg_id).await?;
    let at = message.attachments.iter().position(|a| a.id == attachment_id)?;
    // A kept stream finishes through a download of its own: wait for it rather than collide.
    let running = || ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).get(&attachment_id.to_ascii_lowercase()).copied();
    while let Some(stopped) = running() {
        // Stopped from its ring while waiting: don't start over.
        if stopped {
            return None;
        }
        vector_core::rt::time::sleep(std::time::Duration::from_millis(150)).await;
    }
    // By position: a finished download renames an attachment to its content hash.
    let now = async || VectorCore.get_message(&msg_id).await.and_then(|(_, m)| m.attachments.get(at).map(|a| a.id.clone()));
    let id = now().await?;
    if vector_core::simd::hex::hex_to_bytes_32_checked(&id).is_some_and(|h| vector_core::media::resident(&h)) {
        return Some(id);
    }
    if !download_with(chat, msg_id.clone(), id, false, playing).await {
        return None;
    }
    now().await
}

pub async fn download(chat: String, msg_id: String, attachment_id: String, auto: bool) -> bool {
    download_with(chat, msg_id, attachment_id, auto, None).await
}

pub type Playing = Option<std::sync::Arc<super::stream::Stream<super::stream::Web>>>;

async fn download_with(chat: String, msg_id: String, attachment_id: String, auto: bool, playing: Playing) -> bool {
    let Some((chat_id, message)) = VectorCore.get_message(&msg_id).await else {
        return fail(&chat, &msg_id, &attachment_id, "Message not found"); // i18n-exempt: developer error
    };
    let Some(idx) = message
        .attachments
        .iter()
        .position(|a| a.id == attachment_id)
    else {
        return fail(&chat, &msg_id, &attachment_id, "Attachment not found"); // i18n-exempt: developer error
    };
    let attachment = message.attachments[idx].clone();
    if let Some(held) = vector_core::simd::hex::hex_to_bytes_32_checked(&attachment.id)
        .filter(vector_core::media::resident)
    {
        emit(
            "attachment_download_result",
            json!({ "profile_id": chat, "msg_id": msg_id, "id": attachment_id, "success": true, "resident": true, "result": vector_core::media::MediaRef::held(&held) }),
        );
        // Another message's copy, or one fetched on receipt. Always told: `resident` is read live
        // here, so the ask means the row's own is out of date. Not `verified`: this blob never opened.
        let mut message = message;
        vector_core::traits::emit_message_update(&chat_id, &msg_id, &mut message).await;
        return true;
    }
    let author = if message.mine {
        None
    } else {
        message.npub.clone().or_else(|| Some(chat_id.clone()))
    };
    // Too large to hold: kept, so only once asked for, unless the account keeps files.
    if auto
        && !vector_core::media::ram::cache().admits(attachment.size)
        && !vector_core::media::keep_media()
    {
        emit(
            "attachment_download_result",
            json!({ "profile_id": chat, "msg_id": msg_id, "id": attachment_id, "success": false, "cancelled": true, "result": crate::t::file_too_large_to_hold().to_string() }),
        );
        return false;
    }
    let Some(active) = Active::claim(&attachment_id) else {
        return fail(
            &chat,
            &msg_id,
            &attachment_id,
            &crate::t::file_already_downloading(),
        );
    };

    emit(
        "attachment_download_progress",
        json!({ "id": attachment_id, "progress": -1, "bytesDownloaded": 0 }),
    );
    let stage = |stage: &str| {
        emit(
            "attachment_download_stage",
            json!({ "id": attachment_id, "stage": stage, "progress": null }),
        )
    };
    // On each whole percent, with the average rate so far. A source that declares no length is
    // measured against the size the message declared.
    let started = Instant::now();
    let declared = (attachment.size > 0).then_some(attachment.size);
    let mut last_pct: i64 = -1;
    let mut last_bytes = 0u64;
    let mut report = |step: DownloadStep| {
        match step {
            DownloadStep::Received { bytes, total } => {
                if bytes == 0 {
                    last_pct = -1;
                    last_bytes = 0;
                }
                let secs = started.elapsed().as_secs_f64();
                let rate = (secs > 0.0 && bytes > 0).then(|| bytes as f64 / secs);
                match total.or(declared).filter(|&t| t > 0) {
                    Some(t) => {
                        let pct = (bytes.saturating_mul(100) / t).min(100) as i64;
                        if pct > last_pct {
                            last_pct = pct;
                            emit(
                                "attachment_download_progress",
                                json!({ "id": attachment_id, "progress": pct, "bytesDownloaded": bytes, "bytesPerSec": rate }),
                            );
                        }
                    }
                    None if bytes - last_bytes >= 256 * 1024 => {
                        last_bytes = bytes;
                        emit(
                            "attachment_download_progress",
                            json!({ "id": attachment_id, "progress": -1, "bytesDownloaded": bytes, "bytesPerSec": rate }),
                        );
                    }
                    None => {}
                }
            }
            DownloadStep::Opening => stage(if attachment.key.is_empty() {
                "verifying"
            } else {
                "decrypting"
            }),
        }
        !active.cancelled()
    };
    // Files that go to disk anyway fetch through a checkpointed partial, so a stop resumes.
    // The browser's store has no partial files: a stopped download there starts over.
    let resumable = cfg!(not(target_family = "wasm"))
        && (!vector_core::media::ram::cache().admits(attachment.size) || vector_core::media::keep_media());
    // A file the RAM cache refuses goes disk to disk: never held, opened or sealed in memory.
    #[cfg(not(target_family = "wasm"))]
    let to_store = resumable && attachment.size > 0 && !vector_core::media::ram::cache().admits(attachment.size);
    #[cfg(target_family = "wasm")]
    let to_store = false;
    if let Some(s) = &playing {
        s.stop_keeping();
    }
    let fetch = async {
        // A kept file resumes from its part instead, and a large one goes disk to disk.
        if !resumable && let Some(s) = &playing {
            let got = s.complete(|bytes, total| report(DownloadStep::Received { bytes, total: Some(total) })).await;
            match got {
                Ok(b) => return Ok(Fetched::Bytes(b)),
                Err(_) if active.cancelled() => return Err(DownloadError::Cancelled),
                Err(e) => vector_core::log_net_fail!("attachment {attachment_id}: finishing the stream: {e}"),
            }
        }
        #[cfg(not(target_family = "wasm"))]
        if to_store {
            return VectorCore
                .download_attachment_to_store(&attachment, author.as_deref(), &mut report)
                .await
                .map(Fetched::Kept);
        }
        #[cfg(not(target_family = "wasm"))]
        if resumable {
            return VectorCore.download_attachment_resumable(&attachment, author.as_deref(), &mut report).await.map(Fetched::Bytes);
        }
        let _ = resumable;
        {
            VectorCore
                .download_attachment_reporting(&attachment, author.as_deref(), 1024 * 1024 * 1024, &mut report)
                .await
                .map(Fetched::Bytes)
        }
    };
    // A stalled link (Tor, I2P) may never report a chunk, so a stop can't wait for one.
    let stopped = async {
        while !active.cancelled() {
            vector_core::rt::time::sleep(std::time::Duration::from_millis(150)).await;
        }
    };
    let got = tokio::select! {
        got = fetch => got,
        () = stopped => Err(DownloadError::Cancelled),
    };
    let fetched = match got {
        Ok(f) => f,
        Err(DownloadError::Cancelled) => {
            emit(
                "attachment_download_result",
                json!({ "profile_id": chat, "msg_id": msg_id, "id": attachment_id, "success": false, "cancelled": true, "result": DownloadError::Cancelled.to_string(), "partial": partial(&attachment_id) }),
            );
            return false;
        }
        Err(e @ (DownloadError::Unusable(_) | DownloadError::Unreachable(_))) if gone_everywhere(&attachment).await => {
            vector_core::log_warn!("attachment {attachment_id} of {msg_id}: {e}, and every named server says it is gone");
            emit(
                "attachment_download_result",
                json!({ "profile_id": chat, "msg_id": msg_id, "id": attachment_id, "success": false, "gone": true, "result": GONE_EVERYWHERE, "partial": partial(&attachment_id) }),
            );
            return false;
        }
        Err(e) => return fail(&chat, &msg_id, &attachment_id, &e.to_string()),
    };
    stage("saving");
    let (bytes, hash32) = match fetched {
        Fetched::Bytes(b) => {
            let hash32 = vector_core::simd::hex::hex_to_bytes_32(&vector_core::crypto::sha256_hex(&b));
            (Some(b), hash32)
        }
        #[cfg(not(target_family = "wasm"))]
        Fetched::Kept(k) => (None, k.hash),
    };
    let hash = vector_core::simd::hex::bytes_to_hex_32(&hash32);
    let mime = vector_core::crypto::mime_from_extension(&attachment.extension.to_ascii_lowercase());
    let ram = vector_core::media::ram::cache();
    let in_memory = bytes.as_ref().is_some_and(|b| ram.admits(b.len() as u64));
    let keep = !in_memory || vector_core::media::keep_media();
    if let Some(bytes) = bytes {
        #[cfg(target_family = "wasm")]
        if keep && let Err(e) = vector_core::media::store::keep_sealed(&bytes, hash32, mime, vector_core::db::media_store::Origin::Sealed).await {
            return fail(&chat, &msg_id, &attachment_id, &e);
        }
        #[cfg(not(target_family = "wasm"))]
        let bytes = if keep {
            let kept = vector_core::db::blocking_bound(move || {
                let r = vector_core::media::store::keep_sealed(
                    &bytes,
                    hash32,
                    mime,
                    vector_core::db::media_store::Origin::Sealed,
                );
                (bytes, r)
            })
            .await;
            match kept {
                Ok((bytes, Ok(()))) => bytes,
                Ok((_, Err(e))) => return fail(&chat, &msg_id, &attachment_id, &e),
                Err(e) => return fail(&chat, &msg_id, &attachment_id, &e),
            }
        } else {
            bytes
        };
        if in_memory && ram.insert(hash32, bytes, mime).is_err() && !keep {
            return fail(&chat, &msg_id, &attachment_id, &crate::t::file_memory_full());
        }
    }

    let message = commit(
        &chat_id,
        &msg_id,
        &attachment_id,
        |att| {
            att.set_id(hash32);
            att.set_downloading(false);
            att.set_verified(true);
            if keep {
                att.set_downloaded(true);
                att.set_path(String::new());
            }
        },
        |att| {
            att.id = hash.clone();
            att.downloaded = keep;
            att.verified = true;
            att.resident = true;
            att.downloading = false;
            att.path = String::new();
        },
        true,
    )
    .await;

    emit(
        "attachment_download_result",
        json!({ "profile_id": chat, "msg_id": msg_id, "old_id": attachment_id, "id": hash, "success": true, "resident": true, "result": vector_core::media::MediaRef::held(&hash32) }),
    );
    if let Some(mut message) = message {
        if let Some(att) = message.attachments.iter_mut().find(|a| a.id == hash) {
            att.resident = true;
        }
        emit(
            "message_update",
            json!({ "old_id": message.id, "message": message, "chat_id": chat_id }),
        );
    }
    true
}

/// Serialises patch, re-read and save, so one attachment's finish never writes a sibling's
/// older state back over it.
static COMMIT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Applies one attachment's change to its message as it stands now, not as it stood when the
/// download began, and returns that message.
async fn commit(
    chat_id: &str,
    msg_id: &str,
    attachment_id: &str,
    compact: impl FnOnce(&mut vector_core::compact::CompactAttachment),
    full: impl FnOnce(&mut vector_core::Attachment),
    save: bool,
) -> Option<vector_core::Message> {
    let _turn = COMMIT.lock().await;
    let fresh = {
        let mut state = STATE.lock().await;
        state.update_attachment(chat_id, msg_id, attachment_id, compact);
        state.find_message(msg_id).map(|(_, m)| m)
    };
    let message = match fresh {
        Some(m) => m,
        None => {
            let (_, mut m) = db::events::get_message_by_id(msg_id).await.ok().flatten()?;
            let att = m.attachments.iter_mut().find(|a| a.id.eq_ignore_ascii_case(attachment_id))?;
            full(att);
            m
        }
    };
    if save {
        let _ = db::events::save_message(chat_id, &message).await;
    }
    Some(message)
}

/// The bytes behind a downloaded attachment: its held copy, else its file.
pub async fn bytes(hash: Option<[u8; 32]>, path: String) -> Option<Vec<u8>> {
    if let Some(h) = hash
        && let Some((b, _)) = vector_core::media::held_bytes(&h).await
    {
        return Some(b);
    }
    if path.is_empty() {
        return None;
    }
    #[cfg(target_family = "wasm")]
    return vector_core::webfiles::read(std::path::Path::new(&path)).await.ok();
    #[cfg(not(target_family = "wasm"))]
    tokio::fs::read(path).await.ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use vector_core::{Attachment, Message};

    fn hex(seed: u8) -> String {
        format!("{seed:02x}").repeat(32)
    }

    /// Each `message_update` heard: (message id, its first attachment held, and verified).
    static UPDATES: Mutex<Vec<(String, bool, bool)>> = Mutex::new(Vec::new());

    struct Heard;
    impl vector_core::EventEmitter for Heard {
        fn emit(&self, event: &str, payload: serde_json::Value) {
            if event == "message_update"
                && let Ok(m) = serde_json::from_value::<Message>(payload["message"].clone())
            {
                let a = &m.attachments[0];
                UPDATES.lock().unwrap().push((m.id.clone(), a.resident, a.verified));
            }
        }
    }

    #[tokio::test]
    async fn a_row_hears_that_another_message_already_fetched_its_file() {
        vector_core::set_event_emitter(Box::new(Heard));
        let peer = "npub1sharedfiletest";
        let bytes = b"one file, sent twice".to_vec();
        let file = vector_core::crypto::sha256_hex(&bytes);
        let older = hex(0xc1);
        {
            let mut state = STATE.lock().await;
            state.create_dm_chat(peer);
            for (at, id) in [(1_700_000_000_000, older.clone()), (1_700_000_001_000, hex(0xc2))] {
                let att = Attachment { id: file.clone(), downloaded: false, ..Default::default() };
                assert!(state.add_message_to_chat(peer, &Message { id, at, attachments: vec![att], ..Default::default() }));
            }
        }
        vector_core::media::ram::insert(vector_core::simd::hex::hex_to_bytes_32(&file), bytes, "image/png").expect("held");
        assert!(download(peer.into(), older.clone(), file, true).await);
        let heard: Vec<_> = UPDATES.lock().unwrap().iter().filter(|u| u.0 == older).cloned().collect();
        assert_eq!(heard, [(older, true, false)], "held, and its own blob not vouched for");
    }

    #[tokio::test]
    async fn finishing_one_attachment_keeps_a_sibling_that_finished_first() {
        let peer = "npub1commitsiblingtest";
        let msg_id = hex(0xa1);
        let (first, second) = (hex(0xa2), hex(0xa3));
        let (first_done, second_done) = (hex(0xb2), hex(0xb3));
        let pending = |id: &str| Attachment { id: id.into(), downloaded: false, ..Default::default() };
        {
            let mut state = STATE.lock().await;
            state.create_dm_chat(peer);
            let msg = Message {
                id: msg_id.clone(),
                at: 1_700_000_000_000,
                attachments: vec![pending(&first), pending(&second)],
                ..Default::default()
            };
            assert!(state.add_message_to_chat(peer, &msg));
        }
        let finish = |old: String, new: String| {
            let msg_id = msg_id.clone();
            async move {
                let hash = vector_core::simd::hex::hex_to_bytes_32(&new);
                commit(peer, &msg_id, &old, |a| {
                    a.set_id(hash);
                    a.set_downloaded(true);
                }, |a| {
                    a.id = new.clone();
                    a.downloaded = true;
                }, false)
                .await
                .expect("message is held")
            }
        };
        finish(first, first_done.clone()).await;
        let after = finish(second, second_done.clone()).await;
        let ids: Vec<_> = after.attachments.iter().map(|a| (a.id.clone(), a.downloaded)).collect();
        assert_eq!(ids, vec![(first_done, true), (second_done, true)]);
    }
}

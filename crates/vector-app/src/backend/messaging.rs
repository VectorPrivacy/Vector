//! Reading history, marking read and sending.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

use serde_json::json;
use vector_core::sending::{SendCallback, SendConfig};
use vector_core::{Message, STATE, db};

/// Cancel flags for uploads in flight, by pending id.
/// Cancelled uploads whose failure is still to persist: the row goes instead.
static CANCELLED: Mutex<Vec<String>> = Mutex::new(Vec::new());
static UPLOAD_CANCEL: LazyLock<Mutex<HashMap<String, Arc<AtomicBool>>>> =
    LazyLock::new(Default::default);
/// A failure's reason, from `on_failed_reason` to the `on_failed` that follows it.
static FAIL_REASONS: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);

/// Stop every running upload and forget the failures: the account they belong to is leaving.
pub fn cancel_all_uploads() {
    let mut uploads = UPLOAD_CANCEL.lock().unwrap_or_else(|e| e.into_inner());
    uploads
        .values()
        .for_each(|flag| flag.store(true, std::sync::atomic::Ordering::Release));
    uploads.clear();
    FAIL_REASONS.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// An upload of ours is still on its way.
pub fn uploading() -> bool {
    !UPLOAD_CANCEL.lock().unwrap_or_else(|e| e.into_inner()).is_empty()
}

pub fn cancel_upload(pending_id: &str) {
    if let Some(flag) = UPLOAD_CANCEL.lock().unwrap_or_else(|e| e.into_inner()).get(pending_id) {
        flag.store(true, Ordering::Relaxed);
    }
}

/// A cancelled upload's bubble leaves the chat, state and disk instead of turning red.
pub(super) fn drop_if_cancelled(chat_id: &str, id: &str) -> bool {
    let cancelled = {
        let mut c = CANCELLED.lock().unwrap_or_else(|e| e.into_inner());
        c.iter().position(|c| c == id).map(|at| c.swap_remove(at))
    };
    let Some(id) = cancelled else { return false };
    let chat_id = chat_id.to_string();
    db::spawn_bound(async move {
        STATE.lock().await.remove_message(&id);
        let _ = db::events::delete_event(&id).await;
        vector_core::emit_event("message_removed", &json!({ "id": id, "chat_id": chat_id, "reason": "cancelled" }));
    });
    true
}

/// The optimistic bubble, upload progress, then its sent or failed update: the desktop's.
#[derive(Clone, Copy)]
pub struct Callback;

impl SendCallback for Callback {
    fn keeps_pending(&self) -> bool {
        true
    }

    fn on_pending(&self, chat_id: &str, msg: &Message) {
        if !msg.attachments.is_empty() {
            UPLOAD_CANCEL
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(msg.id.clone(), Arc::new(AtomicBool::new(false)));
            UPLOAD_SIZE
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(msg.id.clone(), msg.attachments.iter().map(|a| a.size).sum());
            vector_core::activity::upload_began(chat_id, &msg.id, vector_core::activity::FileKind::of(&msg.attachments));
        }
        vector_core::traits::emit_message_new(chat_id, msg);
    }

    fn cancel_token(&self, pending_id: &str) -> Option<Arc<AtomicBool>> {
        UPLOAD_CANCEL.lock().unwrap_or_else(|e| e.into_inner()).get(pending_id).cloned()
    }

    fn on_upload_progress(
        &self,
        pending_id: &str,
        percentage: u8,
        bytes_sent: u64,
    ) -> Result<(), String> {
        if self
            .cancel_token(pending_id)
            .is_some_and(|f| f.load(Ordering::Relaxed))
        {
            return Err("Upload cancelled".into()); // i18n-exempt: sentinel, matched by the send path
        }
        vector_core::activity::upload_progress(pending_id, Some(percentage));
        let total = UPLOAD_SIZE.lock().unwrap_or_else(|e| e.into_inner()).get(pending_id).copied();
        vector_core::emit_event(
            "attachment_upload_progress",
            &json!({ "id": pending_id, "progress": percentage, "bytesSent": bytes_sent, "bytesTotal": total }),
        );
        Ok(())
    }

    fn on_upload_stage(&self, pending_id: &str, stage: &str, pct: Option<u8>) {
        vector_core::activity::upload_progress(pending_id, None);
        vector_core::emit_event(
            "attachment_upload_stage",
            &json!({ "id": pending_id, "stage": stage, "progress": pct }),
        );
    }

    fn on_upload_complete(&self, chat_id: &str, pending_id: &str, attachment_id: &str, url: &str) {
        vector_core::emit_event(
            "attachment_update",
            &json!({ "chat_id": chat_id, "message_id": pending_id, "attachment_id": attachment_id, "url": url }),
        );
    }

    fn on_sent(&self, chat_id: &str, old_id: &str, msg: &Message) {
        vector_core::activity::upload_ended(old_id, true);
        UPLOAD_CANCEL.lock().unwrap_or_else(|e| e.into_inner()).remove(old_id);
        if old_id.starts_with("pending-") && old_id != msg.id {
            let pending_id = old_id.to_string();
            db::spawn_bound(async move {
                let _ = db::events::delete_event(&pending_id).await;
            });
        }
        vector_core::traits::emit_message_replaced(chat_id, old_id, msg);
    }

    fn on_failed_reason(&self, _chat_id: &str, old_id: &str, reason: &str) {
        FAIL_REASONS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(old_id.to_string(), reason.to_string());
    }

    fn on_failed(&self, chat_id: &str, old_id: &str, msg: &Message) {
        vector_core::activity::upload_ended(old_id, false);
        let cancelled = UPLOAD_CANCEL
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(old_id)
            .is_some_and(|f| f.load(Ordering::Relaxed));
        if cancelled {
            FAIL_REASONS.lock().unwrap_or_else(|e| e.into_inner()).remove(old_id);
            CANCELLED.lock().unwrap_or_else(|e| e.into_inner()).push(old_id.to_string());
            return;
        }
        let reason = FAIL_REASONS.lock().unwrap_or_else(|e| e.into_inner()).remove(old_id);
        vector_core::emit_event(
            "message_update",
            &json!({ "old_id": old_id, "message": msg, "chat_id": chat_id, "reason": reason }),
        );
    }

    fn on_persist(&self, chat_id: &str, msg: &Message) {
        if drop_if_cancelled(chat_id, &msg.id) {
            return;
        }
        let (chat_id, msg) = (chat_id.to_string(), msg.clone());
        db::spawn_bound(async move {
            let _ = db::events::save_message(&chat_id, &msg).await;
        });
    }
}

/// Send `content` to a DM; `replied_to` quotes a message when not empty.
/// `bot` names the bot a `/` command is for; only a Community message carries the tag.
pub async fn send(receiver: String, content: String, replied_to: String, bot: Option<String>, thread: Option<super::community::Thread>) -> Result<(), String> {
    if !receiver.starts_with("npub1") {
        return super::community::send(receiver, content, replied_to, bot, thread).await;
    }
    let config = SendConfig {
        expiration: vector_core::self_destruct::resolve_send_expiry(&receiver),
        ..SendConfig::gui()
    };
    let reply = (!replied_to.is_empty()).then_some(replied_to.as_str());
    vector_core::sending::send_dm(&receiver, &content, reply, &config, Arc::new(Callback))
        .await
        .map(|_| ())
}

/// A page of a chat's messages, newest first, as the timeline renders them.
pub async fn message_views(
    chat_id: String,
    limit: usize,
    offset: usize,
) -> Result<Vec<Message>, String> {
    // A chat the database has never seen (a DM before its first message) has no history.
    let id = match db::id_cache::get_chat_id_by_identifier(&chat_id) {
        Ok(id) => id,
        Err(e) if e.starts_with("Chat not found") => return Ok(Vec::new()), // i18n-exempt: matches core's error
        Err(e) => return Err(e),
    };
    db::events::get_message_views(id, limit, offset).await
}

/// Messages newer than `id` and the chat's total, for the scrollbar.
pub fn message_position(chat_id: &str, id: &str) -> Option<(usize, usize)> {
    let chat = db::id_cache::get_chat_id_by_identifier(chat_id).ok()?;
    db::events::get_message_position(chat, id).ok().flatten().map(|p| (p.newer, p.total))
}

/// When the message `newer` places from the newest was sent (ms).
pub fn message_time_at(chat_id: &str, newer: usize) -> Option<u64> {
    let chat = db::id_cache::get_chat_id_by_identifier(chat_id).ok()?;
    db::events::get_message_time_at(chat, newer).ok().flatten()
}

pub fn message_count(chat_id: &str) -> usize {
    db::id_cache::get_chat_id_by_identifier(chat_id)
        .and_then(db::events::get_chat_message_count)
        .unwrap_or(0)
}

/// The chat the user has open: what arrives there is read on arrival.
pub fn set_active_chat(chat_id: Option<String>) {
    vector_core::state::set_active_chat(chat_id);
}

pub async fn mark_as_read(chat_id: String, message_id: Option<String>) -> bool {
    let slim = {
        let mut state = STATE.lock().await;
        let Some(idx) = state.chats.iter().position(|c| c.id == chat_id) else {
            return false;
        };
        let changed = match &message_id {
            Some(id) => {
                state.chats[idx].mark_read_at(vector_core::compact::encode_message_id(id));
                true
            }
            None => state.chats[idx].set_as_read(),
        };
        if !changed {
            return false;
        }
        state.unread_clear(&chat_id);
        let last_read = vector_core::compact::decode_message_id(&state.chats[idx].last_read);
        (db::chats::SlimChatDB::from_chat(&state.chats[idx], &state.interner), last_read)
    };
    let (slim, last_read) = slim;
    let _ = db::chats::save_slim_chat(&slim);
    super::notify::read(&chat_id);
    // The UI's copy of the marker follows, so a reopened chat draws no stale NEW line.
    vector_core::emit_event("chat_mark_read", &json!({ "chat_id": chat_id, "last_read": last_read }));
    vector_core::emit_event("unread_counts_stale", &json!({ "chats": [chat_id] }));
    super::read_sync::record_read(&chat_id, &last_read).await;
    true
}

/// An explicit read covers the whole history: the marker is the newest contact message in the
/// database, as a channel never opened holds none in memory.
pub async fn mark_caught_up(chat_id: String) -> bool {
    mark_threads_read(&chat_id);
    match db::events::newest_contact_message_id(&chat_id).await {
        Ok(Some(id)) => mark_as_read(chat_id, Some(id)).await,
        _ => mark_as_read(chat_id, None).await,
    }
}

/// Reads every unread thread in `chat_id` this account is in: an explicit Mark Read covers them,
/// though looking at the channel doesn't.
pub(super) fn mark_threads_read(chat_id: &str) {
    let unread = db::threads::unread_threads().unwrap_or_default();
    let mut any = false;
    for t in unread.iter().filter(|t| t.channel == chat_id) {
        vector_core::community::forum::mark_post_read(&t.root, t.last_at);
        any = true;
    }
    if any {
        vector_core::emit_event("post_marks_landed", &json!({}));
    }
}

/// The unread threads this account is in, by channel.
pub fn unread_threads() -> HashMap<String, HashSet<String>> {
    let mut out: HashMap<String, HashSet<String>> = HashMap::new();
    for t in db::threads::unread_threads().unwrap_or_default() {
        out.entry(t.channel).or_default().insert(t.root);
    }
    out
}

/// Unread counts per chat, from the database: boot holds only each chat's last message.
/// A Forum in `forums` counts its posts with unread activity, not its messages.
pub async fn unread_counts(forums: Vec<String>) -> HashMap<String, u32> {
    let mut counts = db::events::unread_counts().await.unwrap_or_default();
    for f in &forums {
        if counts.get(f).is_some_and(|n| *n > 0) {
            let posts = db::threads::forum_posts(f).unwrap_or_default();
            counts.insert(f.clone(), posts.iter().filter(|p| p.unread && p.follow != Some(false)).count() as u32);
        }
    }
    let state = STATE.lock().await;
    state
        .chats
        .iter()
        .filter_map(|c| {
            let n = counts.get(&c.id).copied().unwrap_or(0);
            (n > 0).then(|| (c.id.clone(), n as u32))
        })
        .collect()
}

/// A chat as state holds it, for one the UI hasn't seen yet.
pub async fn chat_snapshot(chat_id: String) -> Option<vector_core::SerializableChat> {
    let state = STATE.lock().await;
    state
        .get_chat(&chat_id)
        .map(|c| c.to_serializable(&state.interner))
}

/// A file DM's settings: the chat's self-destruct lifespan rides along and is stamped once
/// the upload is done, so the clock starts at publish.
pub(super) fn file_send_config(receiver: &str) -> SendConfig {
    SendConfig {
        self_destruct_secs: vector_core::self_destruct::chat_duration_secs(receiver),
        ..SendConfig::gui()
    }
}


/// Send a picked file to a DM. An image is compressed (reusing `precompressed`, the preview's
/// own run, when it fits the choice) or stripped of metadata; anything else streams from disk.
pub async fn send_file(
    receiver: String,
    replied_to: String,
    path: std::path::PathBuf,
    name_override: String,
    compress: bool,
    keep_metadata: bool,
    precompressed: Option<crate::message::types::CachedCompressedImage>,
    thread: Option<super::community::Thread>,
) -> Result<(), String> {
    let off_disk = super::pasted::is_private(&path);
    let send = send_picked_file(receiver, replied_to, path, name_override, compress, keep_metadata, precompressed, thread);
    if off_disk { vector_core::sending::off_disk(send).await } else { send.await }
}

#[allow(clippy::too_many_arguments)]
async fn send_picked_file(
    receiver: String,
    replied_to: String,
    path: std::path::PathBuf,
    name_override: String,
    compress: bool,
    keep_metadata: bool,
    precompressed: Option<crate::message::types::CachedCompressedImage>,
    thread: Option<super::community::Thread>,
) -> Result<(), String> {
    if !receiver.starts_with("npub1") {
        return super::community_files::send_file(
            receiver,
            String::new(),
            path,
            name_override,
            compress,
            keep_metadata,
            replied_to,
            precompressed,
            thread,
        )
        .await
        .map(|_| ());
    }
    let reply = (!replied_to.is_empty()).then_some(replied_to.as_str());
    let config = file_send_config(&receiver);
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let mut name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();
    if !name_override.is_empty() {
        let clean = vector_core::crypto::sanitize_filename(&name_override);
        if !clean.is_empty() {
            name = clean;
        }
    }
    if let Some(pc) = super::community_files::smaller_video(&extension, compress, precompressed.as_ref()) {
        let name = crate::message::video_compression::renamed(&name, &pc.extension);
        let preview = super::community_files::video_preview(&pc.extension, vector_core::sending::FileSource::Bytes(pc.bytes.clone())).await;
        return vector_core::sending::send_file_dm_with_meta(
            &receiver,
            pc.bytes.clone(),
            &name,
            &pc.extension,
            preview,
            None,
            reply,
            &config,
            Arc::new(Callback),
        )
        .await
        .map(|_| ());
    }
    let pasted = super::pasted::get_or_web_file(&path).await?;
    if !crate::formats::recompressible(&extension) {
        let source = match pasted {
            Some(b) if !b.is_empty() => vector_core::sending::FileSource::Bytes(b),
            Some(_) => return Err(crate::t::file_empty().into()),
            None => path_source(&path)?,
        };
        let probe = match &source {
            vector_core::sending::FileSource::Bytes(b) => vector_core::sending::FileSource::Bytes(b.clone()),
            _ => vector_core::sending::FileSource::Path(path.clone()),
        };
        let preview = super::community_files::video_preview(&extension, probe).await;
        return vector_core::sending::send_file_dm_from(
            &receiver,
            source,
            &name,
            &extension,
            preview,
            None,
            reply,
            &config,
            Arc::new(Callback),
        )
        .await
        .map(|_| ());
    }
    let (ext, file) = (extension.clone(), path.clone());
    let processed = vector_core::rt::spawn_blocking(move || {
        let out = match precompressed {
            // The preview's encode is what goes out; the original stays unread.
            Some(ready) if compress && !keep_metadata => Ok(ready),
            precompressed => {
                let bytes = match pasted {
                    Some(b) => b,
                    None => Arc::new(std::fs::read(&file).map_err(|e| crate::t::file_read_failed(e.to_string()).to_string())?),
                };
                crate::message::process_image_for_send(bytes, &ext, compress, keep_metadata, precompressed)
            }
        };
        crate::message::compression::forget_fitted();
        out
    })
    .await
    .map_err(|e| e.to_string())??;
    // A compressed file's name follows its new format, so the receiver opens it as one.
    if processed.extension != extension {
        name = crate::message::video_compression::renamed(&name, &processed.extension);
    }
    vector_core::sending::send_file_dm_with_meta(
        &receiver,
        processed.bytes,
        &name,
        &processed.extension,
        processed.img_meta,
        None,
        reply,
        &config,
        Arc::new(Callback),
    )
    .await
    .map(|_| ())
}

fn path_source(path: &std::path::Path) -> Result<vector_core::sending::FileSource, String> {
    match std::fs::metadata(path) {
        Ok(m) if m.len() > 0 => Ok(vector_core::sending::FileSource::Path(path.to_path_buf())),
        Ok(_) => Err(crate::t::file_empty().into()),
        Err(e) => Err(crate::t::file_metadata_failed(e.to_string()).to_string()),
    }
}

/// Media Vector holds (a Mini App kept from a chat), sent from its bytes under `name`.
pub async fn send_held(receiver: String, hash: [u8; 32], name: String, thread: Option<super::community::Thread>) -> Result<(), String> {
    let src = vector_core::media::open(&hash).ok_or_else(|| crate::t::file_not_on_device().to_string())?;
    let bytes = vector_core::rt::spawn_blocking(move || vector_core::media::read_all(&*src))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| crate::t::file_read_failed(e.to_string()).to_string())?;
    let name = vector_core::crypto::sanitize_filename(&name);
    if !receiver.starts_with("npub1") {
        return super::community_files::send_bytes(receiver, bytes, name, thread).await;
    }
    let extension = std::path::Path::new(&name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let config = file_send_config(&receiver);
    vector_core::sending::send_file_dm_with_meta(&receiver, Arc::new(bytes), &name, &extension, None, None, None, &config, Arc::new(Callback))
        .await
        .map(|_| ())
}

/// The preview's background compression of a picked image.
pub fn precompress(
    path: &std::path::Path,
) -> Result<crate::message::types::CachedCompressedImage, String> {
    crate::message::precompress(path)
}

/// Whether a picked image carries strip-worthy metadata (location, camera, date).
pub fn has_metadata(path: &std::path::Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if let Some(b) = super::pasted::get(path) {
        return crate::shared::image::image_bytes_have_metadata(&b, &ext);
    }
    if matches!(ext.as_str(), "jpg" | "jpeg" | "png") {
        return std::fs::File::open(path)
            .ok()
            .and_then(|mut f| crate::shared::image::header_has_metadata(&mut f, &ext))
            .unwrap_or(false);
    }
    std::fs::read(path).is_ok_and(|b| crate::shared::image::image_bytes_have_metadata(&b, &ext))
}

/// `before` messages up to and including `anchor`, then `after` past it, oldest first.
pub async fn messages_around(
    chat_id: String,
    anchor: String,
    before: usize,
    after: usize,
) -> Result<Vec<Message>, String> {
    let id = db::id_cache::get_chat_id_by_identifier(&chat_id)?;
    db::events::get_messages_around(id, &anchor, before, after).await
}

/// A message's attachments, whether or not any open chat holds it.
pub async fn attachments_of(message_id: &str) -> Vec<vector_core::types::Attachment> {
    db::events::get_message_by_id(message_id).await.ok().flatten().map(|(_, m)| m.attachments).unwrap_or_default()
}

/// The stopped recording, encoded once and sent as a nameless Ogg Opus file.
pub async fn send_voice(receiver: String, replied_to: String, thread: Option<super::community::Thread>) -> Result<(), String> {
    let pending = vector_media::voice::AudioRecorder::global()
        .take_pending()
        .ok_or("No pending recording")?; // i18n-exempt: developer error
    let _ = vector_media::audio_engine::AudioEngine::get().map(|e| e.stop(pending.source_id));
    #[cfg(not(target_family = "wasm"))]
    let (wav, ext) = vector_core::rt::spawn_blocking(move || pending.encode_opus())
        .await
        .map_err(|e| e.to_string())??;
    #[cfg(target_family = "wasm")]
    let (wav, ext) = pending.encode().await?;
    if !receiver.starts_with("npub1") {
        return super::community_files::send_voice(receiver, wav, ext, replied_to, thread).await;
    }
    let reply = (!replied_to.is_empty()).then_some(replied_to.as_str());
    let config = file_send_config(&receiver);
    vector_core::sending::send_file_dm_with_meta(
        &receiver,
        Arc::new(wav),
        "",
        ext,
        None,
        None,
        reply,
        &config,
        Arc::new(Callback),
    )
    .await
    .map(|_| ())
}

/// Open the media server's connection ahead of a likely upload.
pub async fn warm_upload(mime: &'static str, size: u64) {
    let servers = vector_core::state::get_blossom_servers();
    vector_core::db::spawn_bound(async move {
        vector_core::blossom::warm_upload_connection(servers, mime, true, size).await;
    });
}

/// The open chat's bot commands, as the `/` picker lists them.
pub async fn chat_commands(chat: String) -> crate::commands::Snapshot {
    let snap = vector_core::VectorCore.get_chat_commands(&chat).await;
    // A DM asks for no permissions.
    let held = (!chat.starts_with("npub1")).then(|| channel_permissions(&chat));
    let may = |asked: u64| held.is_none_or(|h| h & asked == asked);
    crate::commands::Snapshot {
        bots: snap.bots,
        commands: snap.commands.iter().flat_map(|b| crate::commands::bot_commands(&b.bot, &b.commands)).filter(|c| may(c.permissions)).collect(),
        menus: snap.commands.iter().flat_map(|b| crate::commands::bot_menus(&b.bot, &b.menus)).filter(|m| may(m.permissions)).collect(),
        fresh: snap.fresh,
    }
}

/// My permission bits in `channel`, none when its Community can't be read.
fn channel_permissions(channel: &str) -> u64 {
    let id = vector_core::simd::hex::hex_to_bytes_32(channel);
    db::community::community_id_for_channel(channel)
        .ok()
        .flatten()
        .and_then(|c| db::community::load_community_v2(&vector_core::community::CommunityId(vector_core::simd::hex::hex_to_bytes_32(&c))).ok().flatten())
        .and_then(|c| vector_core::VectorCore::my_channel_permissions(&c).get(&id).copied())
        .unwrap_or(0)
}

/// A DM's pins, oldest first, each with its message where this device holds it.
pub async fn dm_pins(chat_id: String) -> Vec<(vector_core::dm_pins::DmPin, Option<Message>)> {
    let now = vector_core::clock::now_secs();
    let mut out = Vec::new();
    for pin in vector_core::dm_pins::pinned(&chat_id) {
        let message = db::events::get_message_by_id(&pin.id).await.ok().flatten().map(|(_, m)| m);
        if !message.as_ref().is_some_and(|m| m.expiration.is_some_and(|e| e <= now)) {
            out.push((pin, message));
        }
    }
    out
}

/// A DM pin's first attachment, downloaded first when this device doesn't hold it.
pub async fn pin_picture(chat_id: String, message_id: String) -> Option<vector_core::types::Attachment> {
    let first = || async {
        let (_, message) = db::events::get_message_by_id(&message_id).await.ok()??;
        message.attachments.into_iter().next()
    };
    let att = first().await?;
    let held = vector_core::simd::hex::hex_to_bytes_32_checked(&att.id).is_some_and(|h| vector_core::media::resident(&h));
    if held || (att.downloaded && !att.resident && !att.path.is_empty()) {
        return Some(att);
    }
    super::attachments::download(chat_id, message_id.clone(), att.id, false).await;
    first().await
}

pub async fn set_dm_pinned(chat_id: String, message_id: String, on: bool) -> Result<(), String> {
    vector_core::dm_pins::set(&chat_id, &message_id, on).await
}

/// `get_system_events`: a chat's saved system lines, oldest first.
pub fn system_lines(chat_id: &str) -> Vec<crate::data::SysLine> {
    let tag = |e: &vector_core::StoredEvent, k: &str| e.tags.iter().find(|t| t.len() >= 2 && t[0] == k).map(|t| t[1].clone());
    vector_core::db::events::get_system_events_for_chat(chat_id)
        .unwrap_or_default()
        .into_iter()
        .map(|e| crate::data::SysLine {
            kind: tag(&e, "event-type").and_then(|t| t.parse().ok()).unwrap_or(255),
            npub: tag(&e, "member").unwrap_or_default(),
            via: tag(&e, "invited-label")
                .filter(|l| !l.is_empty())
                .zip(tag(&e, "invited-by").as_deref().and_then(vector_core::community::inviter_npub)),
            timer: tag(&e, "timer").and_then(|t| t.parse().ok()),
            at: e.created_at * 1000,
            id: e.id,
        })
        .collect()
}

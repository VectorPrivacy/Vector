//! Files and voice notes into a Community channel (`send_community_files`): every attachment
//! rides one message, each in its own imeta, sealed under a fresh key only members can open.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use nostr_sdk::prelude::ToBech32;
use vector_core::community::transport::LiveTransport;
use vector_core::community::CommunityId;
use vector_core::sending::{FileSource, Sealed, SendCallback};
use vector_core::Message;

use super::messaging::Callback;
use crate::message::types::CachedCompressedImage;


pub(super) struct Prepared {
    pub(super) attachment: vector_core::types::Attachment,
    pub(super) plain: FileSource,
    mime: String,
    /// A laid-out working copy, held until its upload ends.
    _work: Option<vector_core::sending::TempFile>,
}

fn id32(hex: &str) -> Result<[u8; 32], String> {
    if hex.len() != 64 {
        return Err(format!("expected 64 hex chars, got {}", hex.len())); // i18n-exempt: developer error
    }
    Ok(vector_core::simd::hex::hex_to_bytes_32(hex))
}

/// Send `path` (named `name_override` when not empty) to `channel` with an optional caption.
pub async fn send_file(
    channel: String,
    content: String,
    path: PathBuf,
    name_override: String,
    compress: bool,
    keep_metadata: bool,
    replied_to: String,
    precompressed: Option<CachedCompressedImage>,
    thread: Option<super::community::Thread>,
) -> Result<Option<String>, String> {
    let prepared = prepare(&path, &name_override, compress, keep_metadata, precompressed).await?;
    dispatch(channel, content, replied_to, vec![prepared], thread).await
}

/// Bytes in hand sent as they are, under `name`.
pub async fn send_bytes(channel: String, bytes: Vec<u8>, name: String, thread: Option<super::community::Thread>) -> Result<(), String> {
    let prepared = prepare_bytes(bytes, &name, false, false, None).await?;
    dispatch(channel, String::new(), String::new(), vec![prepared], thread).await.map(|_| ())
}

/// A voice note: a nameless audio file, which members draw as a waveform.
pub async fn send_voice(channel: String, audio: Vec<u8>, ext: &str, replied_to: String, thread: Option<super::community::Thread>) -> Result<(), String> {
    let mut prepared = prepare_bytes(audio, &format!("voice-message.{ext}"), false, false, None).await?;
    prepared.attachment.name = String::new();
    dispatch(channel, String::new(), replied_to, vec![prepared], thread).await.map(|_| ())
}

pub(super) async fn prepare(
    path: &Path,
    name_override: &str,
    compress: bool,
    keep_metadata: bool,
    precompressed: Option<CachedCompressedImage>,
) -> Result<Prepared, String> {
    let name = if name_override.is_empty() {
        path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string()
    } else {
        vector_core::crypto::sanitize_filename(name_override)
    };
    let extension = Path::new(&name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if let Some(pc) = smaller_video(&extension, compress, precompressed.as_ref()) {
        let name = crate::message::video_compression::renamed(&name, &pc.extension);
        let bytes = Arc::try_unwrap(pc.bytes.clone()).unwrap_or_else(|a| (*a).clone());
        return prepare_bytes(bytes, &name, false, false, None).await;
    }
    if let Some(b) = super::pasted::get_or_web_file(path).await? {
        let bytes = Arc::try_unwrap(b).unwrap_or_else(|a| (*a).clone());
        return prepare_bytes(bytes, &name, compress, keep_metadata, precompressed).await;
    }
    if !crate::formats::recompressible(&extension) {
        return prepare_path(path.to_path_buf(), name).await;
    }
    // The preview's encode is what goes out; the original stays unread.
    if let Some(ready) = precompressed.as_ref().filter(|p| compress && !keep_metadata && !p.bytes.is_empty()) {
        let bytes = (*ready.bytes).clone();
        return prepare_bytes(bytes, &name, compress, keep_metadata, precompressed).await;
    }
    let source = path.to_path_buf();
    let bytes = vector_core::rt::spawn_blocking(move || {
        vector_core::vcache::read(&source).map(|b| b.to_vec())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("read attachment: {e}"))?; // i18n-exempt: developer error
    prepare_bytes(bytes, &name, compress, keep_metadata, precompressed).await
}

/// The preview's encode of a video, when it came out smaller; otherwise the original streams.
pub(crate) fn smaller_video<'a>(
    extension: &str,
    compress: bool,
    precompressed: Option<&'a CachedCompressedImage>,
) -> Option<&'a CachedCompressedImage> {
    precompressed.filter(|pc| {
        compress
            && crate::message::video_compression::is_video_extension(extension)
            && !pc.is_original_on_disk()
            && pc.compressed_size < pc.original_size
    })
}

/// A file that needs no processing: hashed where it lies and sealed file to file.
async fn prepare_path(path: PathBuf, name: String) -> Result<Prepared, String> {
    let extension = Path::new(&name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("bin")
        .to_lowercase();
    let img_meta = video_preview(&extension, FileSource::Path(path.clone())).await;
    let laid = vector_core::sending::lay_out(FileSource::Path(path)).await;
    let FileSource::Path(source) = &laid.source else { unreachable!("a path lays out to a path") };
    let source = source.clone();
    let (hash, len) = vector_core::rt::spawn_blocking(move || vector_core::crypto::stream::hash_file(&source))
        .await
        .map_err(|e| e.to_string())??;
    if len == 0 {
        return Err(crate::t::community_empty_attachment().into());
    }
    Ok(stage(laid, len, hash, extension, name, img_meta))
}

/// The first-frame preview a video is sent with; None for anything else.
pub(super) async fn video_preview(extension: &str, source: FileSource) -> Option<vector_core::types::ImageMetadata> {
    if !crate::video::EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()) {
        return None;
    }
    vector_core::rt::spawn_blocking(move || match source {
        FileSource::Bytes(bytes) => crate::video::send_preview_of(bytes),
        FileSource::Path(path) | FileSource::Saved(path) => crate::video::send_preview(&path),
        FileSource::Sealed { .. } => None,
    })
    .await
    .ok()
    .flatten()
}

async fn prepare_bytes(
    bytes: Vec<u8>,
    file_name: &str,
    compress: bool,
    keep_metadata: bool,
    precompressed: Option<CachedCompressedImage>,
) -> Result<Prepared, String> {
    if bytes.is_empty() {
        return Err(crate::t::community_empty_attachment().into());
    }
    let sent_as = Path::new(file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("bin")
        .to_lowercase();
    let mut extension = sent_as.clone();
    let is_image = crate::formats::recompressible(&extension);
    let (bytes, img_meta, extension) = vector_core::rt::spawn_blocking(move || {
        let (bytes, img_meta) = if is_image {
            let processed = crate::message::process_image_for_send(
                Arc::new(bytes),
                &extension,
                compress,
                keep_metadata,
                precompressed,
            )?;
            crate::message::compression::forget_fitted();
            extension = processed.extension;
            (Arc::try_unwrap(processed.bytes).unwrap_or_else(|a| (*a).clone()), processed.img_meta)
        } else {
            (bytes, None)
        };
        Ok::<_, String>((bytes, img_meta, extension))
    })
    .await
    .map_err(|e| e.to_string())??;
    let bytes = Arc::new(bytes);
    let img_meta = match img_meta {
        Some(m) => Some(m),
        None => video_preview(&extension, FileSource::Bytes(bytes.clone())).await,
    };
    let laid = vector_core::sending::lay_out(FileSource::Bytes(bytes)).await;
    let FileSource::Bytes(laid_bytes) = &laid.source else { unreachable!("bytes lay out to bytes") };
    let laid_bytes = Arc::clone(laid_bytes);
    let len = laid_bytes.len() as u64;
    let hash = vector_core::rt::spawn_blocking(move || vector_core::crypto::sha256_hex(&laid_bytes))
        .await
        .map_err(|e| e.to_string())?;
    // A compressed picture's name follows its new format, so the receiver opens it as one.
    let name = if extension == sent_as {
        file_name.to_string()
    } else {
        crate::message::video_compression::renamed(file_name, &extension)
    };
    Ok(stage(laid, len, hash, extension, name, img_meta))
}

/// The optimistic attachment; nothing is sealed or uploaded until the bubble is up.
pub(super) fn stage(
    laid: vector_core::sending::LaidOut,
    plain_len: u64,
    hash_hex: String,
    extension: String,
    name: String,
    img_meta: Option<vector_core::types::ImageMetadata>,
) -> Prepared {
    let vector_core::sending::LaidOut { source: plain, stream, work, shown } = laid;
    let params = match &plain {
        FileSource::Sealed { key, nonce, .. } => vector_core::crypto::EncryptionParams {
            key: key.clone(),
            nonce: nonce.clone(),
        },
        _ => vector_core::crypto::generate_encryption_params(),
    };
    let mime = vector_core::crypto::mime_from_extension(&extension).to_string();
    let hash = vector_core::simd::hex::hex_to_bytes_32(&hash_hex);
    match &plain {
        FileSource::Bytes(bytes) => {
            let _ = vector_core::media::ram::insert(hash, bytes.to_vec(), &mime);
        }
        FileSource::Path(path) | FileSource::Saved(path) => {
            vector_core::media::pending::plain(hash, shown.unwrap_or_else(|| path.clone()), &mime)
        }
        FileSource::Sealed { path, key, nonce, .. } => {
            vector_core::media::pending::sealed(hash, path.clone(), key, nonce, &mime)
        }
    }
    // Minted at send so every member joins one realtime topic; it rides the imeta.
    let webxdc_topic = extension.eq_ignore_ascii_case("xdc").then(|| {
        let sender = vector_core::state::my_public_key()
            .map(|pk| pk.to_hex())
            .unwrap_or_default();
        vector_core::webxdc::mint_topic_id(&hash_hex, &sender)
    });
    let attachment = vector_core::types::Attachment {
        id: hash_hex.clone(),
        key: params.key,
        nonce: params.nonce,
        extension,
        name,
        url: String::new(),
        path: String::new(),
        // AES-GCM's 16-byte tag: the sealed size is known before sealing.
        size: plain_len + 16,
        img_meta,
        downloading: false,
        downloaded: false,
        verified: true,
        resident: vector_core::media::resident(&hash),
        webxdc_topic,
        group_id: None,
        original_hash: Some(hash_hex),
        fallback_urls: Vec::new(),
        stream,
    };
    Prepared { attachment, plain, mime, _work: work }
}

/// The same file twice goes under one key: the two copies on disk share a name.
pub(super) fn share_keys(prepared: &mut [Prepared]) {
    for i in 1..prepared.len() {
        let (done, rest) = prepared.split_at_mut(i);
        let next = &mut rest[0].attachment;
        if let Some(first) = done.iter().map(|p| &p.attachment).find(|a| a.id == next.id) {
            next.key.clone_from(&first.key);
            next.nonce.clone_from(&first.nonce);
        }
    }
}

pub(super) async fn mark_failed(channel: &str, pending_id: &str) {
    let failed = {
        let mut state = vector_core::state::STATE.lock().await;
        state.update_message(pending_id, |m| {
            m.set_failed(true);
            m.set_pending(false);
        })
    };
    if let Some((_, msg)) = failed {
        Callback.on_failed(channel, pending_id, &msg);
        if super::messaging::drop_if_cancelled(channel, pending_id) {
            vector_core::sending::forget_pending(channel, pending_id);
        } else {
            vector_core::sending::settle_pending(&Callback, channel, pending_id, Some(&msg)).await;
        }
    }
}

/// The bubble first, then each upload with progress and cancel, then one sealed message;
/// the echo replaces the bubble. Returns a sent Mini App's realtime topic.
pub(super) async fn dispatch(
    channel: String,
    content: String,
    replied_to: String,
    mut prepared: Vec<Prepared>,
    thread: Option<super::community::Thread>,
) -> Result<Option<String>, String> {
    share_keys(&mut prepared);
    vector_core::db::scoped(async move {
        let reply = (!replied_to.is_empty()).then_some(replied_to);
        let author = vector_core::my_public_key().ok_or("Public key not set")?; // i18n-exempt: developer error
        let my_npub = author.to_bech32().ok();
        let community_id = vector_core::db::community::community_id_for_channel(&channel)?
            .ok_or_else(|| crate::t::community_unknown_channel().to_string())?;
        let (content, _) = vector_core::community::mentions::resolve_in(&community_id, &content);
        let (content, text_spans) = vector_core::text_spans::extract_own(&content);
        let community = vector_core::db::community::load_community_v2(&CommunityId(id32(&community_id)?))?
            .ok_or_else(|| crate::t::community_not_found().to_string())?;
        let ch = vector_core::community::ChannelId(id32(&channel)?);
        if community.channel(&ch).is_none() {
            return Err(crate::t::community_channel_not_found().to_string());
        }

        let ms = vector_core::clock::now_ms();
        let pending_id = super::community::pending_id();
        let emoji_tags = vector_core::emoji_packs::resolve_outbound_emoji_tags(&content);
        let self_destruct = vector_core::self_destruct::channel_duration_secs(&community, &ch, &channel);
        let mut pending = Message {
            id: pending_id.clone(),
            content: content.clone(),
            at: ms,
            pending: true,
            mine: true,
            npub: my_npub,
            replied_to: reply.clone().unwrap_or_default(),
            emoji_tags: emoji_tags.clone(),
            text_spans: text_spans.clone(),
            attachments: prepared.iter().map(|p| p.attachment.clone()).collect(),
            expiration: None,
            ..Default::default()
        };
        if let Some(t) = &thread {
            t.dress(&mut pending);
        }
        let _ = vector_core::db::events::populate_reply_context(&mut pending).await;
        vector_core::state::STATE.lock().await.add_message_to_chat(&channel, &pending);
        Callback.on_pending(&channel, &pending);
        vector_core::sending::keep_pending(&Callback, &channel, &pending).await;
        let cancel = Callback.cancel_token(&pending_id);

        let (uploaded, _retry_copies) = upload_all(&channel, &pending_id, prepared, cancel).await?;

        let mut tags: Vec<_> = uploaded
            .iter()
            .map(vector_core::community::attachments::attachment_to_imeta)
            .collect();
        tags.extend(vector_core::text_spans::to_nostr_tags(&text_spans));
        let quote = match reply.as_deref() {
            Some(parent) => {
                let author = {
                    let st = vector_core::state::STATE.lock().await;
                    st.find_message(parent)
                        .and_then(|(_, m)| m.npub.as_deref().and_then(|n| nostr_sdk::prelude::PublicKey::parse(n).ok()))
                        .map(|pk| pk.to_hex())
                        .unwrap_or_default()
                };
                Some((parent.to_string(), author))
            }
            None => None,
        };
        let quote_ref = quote.as_ref().map(|(id, a)| (id.as_str(), a.as_str()));
        let emoji: Vec<(&str, &str)> = emoji_tags.iter().map(|t| (t.shortcode.as_str(), t.url.as_str())).collect();
        if let Some(exp) = self_destruct.and_then(vector_core::self_destruct::expiry_after) {
            tags.push(nostr_sdk::prelude::Tag::expiration(nostr_sdk::prelude::Timestamp::from_secs(exp)));
        }
        let signed_ms = vector_core::clock::now_ms();
        vector_core::sending::publishing_at(&Callback, &channel, &pending_id, signed_ms);
        let sent = match &thread {
            Some(t) => t.publish(&community, &ch, &content, reply.as_deref(), &emoji, tags, signed_ms).await,
            None => {
                let transport = LiveTransport::with_timeout(Duration::from_secs(12));
                vector_core::community::v2::service::try_send_chat_message_at(&transport, &community, &ch, &content, quote_ref, &emoji, tags, signed_ms).await
            }
        };
        match sent {
            Ok(real_id) => {
                let echoed = {
                    let mut state = vector_core::state::STATE.lock().await;
                    state.remove_message(&pending_id);
                    // Our own plaintexts are on hand: the echo must not fetch them back.
                    for local in &uploaded {
                        state.update_attachment(&channel, &real_id, &local.id, |a| {
                            a.set_verified(local.verified);
                            a.set_downloading(false);
                            if local.downloaded {
                                a.set_downloaded(true);
                                a.set_path(local.path.clone());
                            }
                        });
                    }
                    state.find_message(&real_id).map(|(_, m)| m.clone())
                };
                if let Some(msg) = echoed {
                    vector_core::sending::settle_pending(&Callback, &channel, &pending_id, Some(&msg)).await;
                    Callback.on_sent(&channel, &pending_id, &msg);
                    Callback.on_persist(&channel, &msg);
                } else {
                    vector_core::activity::upload_ended(&pending_id, true);
                    vector_core::sending::settle_pending(&Callback, &channel, &pending_id, None).await;
                }
                Ok(uploaded.iter().find_map(|a| a.webxdc_topic.clone()))
            }
            Err(unsent) => {
                // Signed and kept: the bubble becomes that message, so a retry sends it again
                // as itself and a delete takes it back, with the files it names left alone.
                if let Some(msg) = vector_core::community::v2::service::mark_unsent(&channel, &pending_id, &unsent).await {
                    vector_core::sending::settle_pending(&Callback, &channel, &pending_id, Some(&msg)).await;
                    Callback.on_failed(&channel, &pending_id, &msg);
                }
                Err(unsent.error)
            }
        }
    })
    .await
}

/// Every file sealed, then uploaded in turn under the bubble `pending_id`, which goes red on a
/// failure. A blob already live is referenced rather than sent again. The sealed copies handed
/// back are what a retry starts from, so hold them until the message is out.
pub(super) async fn upload_all(
    chat: &str,
    pending_id: &str,
    prepared: Vec<Prepared>,
    cancel: Option<Arc<std::sync::atomic::AtomicBool>>,
) -> Result<(Vec<vector_core::types::Attachment>, Vec<vector_core::sending::TempFile>), String> {
    let signer = match vector_core::signer::active_signer() {
        Ok(s) => s,
        Err(e) => {
            mark_failed(chat, pending_id).await;
            return Err(crate::t::community_signer_unavailable(e.to_string()).to_string());
        }
    };
    let servers = vector_core::state::get_blossom_servers();
    if servers.is_empty() {
        mark_failed(chat, pending_id).await;
        return Err(crate::t::community_no_media_servers().to_string());
    }
    let total = prepared.iter().map(|p| p.attachment.size).sum::<u64>().max(1);
    let mut done = 0u64;
    let mut uploaded = Vec::with_capacity(prepared.len());
    // All before the first upload, so a send cut off partway still has every file.
    let mut ready = Vec::with_capacity(prepared.len());
    for Prepared { attachment, plain, mime, _work } in prepared {
        // A reused blob uploads nothing, so the web seals its own copy from these.
        #[cfg(target_family = "wasm")]
        let held = match &plain {
            FileSource::Bytes(b) => Some(Arc::clone(b)),
            _ => None,
        };
        let sealed = match vector_core::sending::seal_or_reuse(
            plain,
            &attachment.id,
            &attachment.key,
            &attachment.nonce,
            pending_id,
            Arc::new(Callback),
            cancel.clone(),
        )
        .await
        {
            Ok(s) => s,
            Err(e) => {
                mark_failed(chat, pending_id).await;
                return Err(e);
            }
        };
        #[cfg(not(target_family = "wasm"))]
        let held = None::<Arc<Vec<u8>>>;
        ready.push((attachment, mime, _work, held, sealed));
    }
    let mut copies = Vec::with_capacity(ready.len());
    let mut ready = ready.into_iter().enumerate();
    #[cfg_attr(not(target_family = "wasm"), allow(unused_variables))]
    while let Some((at, (mut attachment, mime, _work, held, sealed))) = ready.next() {
        let size = attachment.size;
        let (encrypted, sealed_file) = match sealed {
            // A live blob already holds it: no upload, only a background mirror if it's someone else's.
            Sealed::Reused(r) => {
                let foreign = !r.mine;
                (attachment.key, attachment.nonce, attachment.url, attachment.size) =
                    (r.key, r.nonce, r.url, r.size);
                {
                    let adopted = vector_core::compact::CompactAttachment::from_attachment(&attachment);
                    let mut state = vector_core::state::STATE.lock().await;
                    state.update_message(pending_id, |m| {
                        // By place: the same file twice shares one id.
                        if let Some(a) = m.attachments.get_mut(at) {
                            *a = adopted.clone();
                        }
                    });
                }
                #[cfg(target_family = "wasm")]
                if let (Some(plain), Ok(hash)) = (held.as_deref(), id32(&attachment.id)) {
                    attachment.downloaded = vector_core::media::store::holds(&hash)
                        || vector_core::media::store::keep_sealed(plain, hash, &mime, vector_core::db::media_store::Origin::Sent)
                            .await
                            .is_ok();
                }
                Callback.on_upload_complete(chat, pending_id, &attachment.id, &attachment.url);
                if foreign {
                    let (signer, url) = (signer.clone(), attachment.url.clone());
                    vector_core::db::spawn_bound(async move {
                        let _ = vector_core::blossom::mirror_blob_to_servers(
                            signer,
                            &url,
                            vector_core::state::get_blossom_servers(),
                            1,
                            Duration::from_secs(8),
                            &[],
                        )
                        .await;
                    });
                }
                done += size;
                uploaded.push(attachment);
                continue;
            }
            Sealed::Body(body, guard) => (body, guard),
        };
        let pid = pending_id.to_string();
        // One bar for the whole message: this file's share on top of those already up.
        let (before, share) = (done, size.max(1));
        let progress: vector_core::blossom::ProgressCallback = Arc::new(move |pct, bytes| {
            let pct = pct.unwrap_or(0) as u64;
            let overall = ((before + share * pct / 100) * 100 / total).min(100) as u8;
            Callback.on_upload_progress(&pid, overall, before + bytes.unwrap_or(0))
        });
        let body = encrypted.clone();
        let accepted = match vector_core::blossom::upload_body_with_progress_and_failover(
            signer.clone(),
            servers.clone(),
            encrypted,
            Some(mime.as_str()),
            true,
            progress,
            Some(3),
            Some(Duration::from_secs(2)),
            cancel.clone(),
        )
        .await
        {
            Ok(a) => a,
            Err(e) => {
                #[cfg(not(target_family = "wasm"))]
                if !cancel.as_ref().is_some_and(|c| c.load(std::sync::atomic::Ordering::Relaxed)) {
                    use vector_core::sending::keep_for_retry;
                    keep_for_retry(sealed_file, &attachment.id, &attachment.key, &attachment.nonce, &mime);
                    copies.into_iter().for_each(|c: vector_core::sending::TempFile| drop(c.keep()));
                    for (_, (next, mime, _, _, sealed)) in ready {
                        if let Sealed::Body(_, held) = sealed {
                            keep_for_retry(held, &next.id, &next.key, &next.nonce, &mime);
                        }
                    }
                }
                mark_failed(chat, pending_id).await;
                return Err(crate::t::community_upload_failed(e.to_string()).to_string());
            }
        };
        #[cfg(not(target_family = "wasm"))]
        let kept = vector_core::media::keep_media()
            && vector_core::sending::keep_sent(&body, &attachment.id, &attachment.key, &attachment.nonce, attachment.size.saturating_sub(16), &mime);
        // The web always keeps it: the sender has no file of their own to show it from.
        #[cfg(target_family = "wasm")]
        let kept = vector_core::sending::keep_sent(&body, &attachment.id, &attachment.key, &attachment.nonce, attachment.size.saturating_sub(16), &mime).await;
        if kept {
            attachment.downloaded = true;
        }
        copies.extend(sealed_file);
        attachment.url = accepted.url.clone();
        {
            let mut state = vector_core::state::STATE.lock().await;
            let url = accepted.url.clone();
            state.update_message(pending_id, |m| {
                if let Some(a) = m.attachments.get_mut(at) {
                    a.url = url.clone().into_boxed_str();
                }
            });
        }
        Callback.on_upload_complete(chat, pending_id, &attachment.id, &accepted.url);
        // BUD-04 copies go up behind the send, named in the imeta as fallbacks.
        let mirrors = vector_core::blossom_mirrors::mirror_behind(
            signer.clone(),
            &accepted.url,
            &servers,
            2,
            std::slice::from_ref(&accepted.server),
        );
        if !mirrors.is_empty() {
            attachment.fallback_urls = mirrors.clone();
            let mut state = vector_core::state::STATE.lock().await;
            state.update_message(pending_id, |m| {
                if let Some(a) = m.attachments.get_mut(at) {
                    a.set_fallback_urls(mirrors.iter().map(|s| s.as_str().into()));
                }
            });
        }
        done += size;
        uploaded.push(attachment);
    }
    // Pressed after the last byte, during verification: nothing may go out.
    if cancel.as_ref().is_some_and(|c| c.load(std::sync::atomic::Ordering::Relaxed)) {
        mark_failed(chat, pending_id).await;
        return Err("Upload cancelled".to_string()); // i18n-exempt: matched by the UI
    }
    Ok((uploaded, copies))
}

// i18n-exempt: sentinel, matched and shown translated
pub const RETRY_FILE_MISSING: &str = "This file is no longer on this device. Attach it again to send it.";

/// The web keeps no file to retry from: the bytes sent are still in memory.
#[cfg(target_family = "wasm")]
pub(super) async fn held_source(hash: &str) -> Result<FileSource, String> {
    vector_core::media::held_bytes(&id32(hash)?)
        .await
        .map(|(b, _)| FileSource::Bytes(Arc::new(b)))
        .ok_or_else(|| RETRY_FILE_MISSING.to_string())
}

/// `retry_failed_community_message`: republish the retained wrap, else send the files again from
/// whatever this device still holds of them. False when there was nothing to go again from.
/// A failed send's file again: laid out as it was, so it keeps its hash and its index.
pub(super) async fn restage(att: &vector_core::types::Attachment, source: FileSource) -> Prepared {
    let laid = match att.stream {
        Some(_) => vector_core::sending::lay_out(source).await,
        None => vector_core::sending::LaidOut { source, stream: None, work: None, shown: None },
    };
    let plain_len = att.size.saturating_sub(16);
    stage(laid, plain_len, att.id.clone(), att.extension.clone(), att.name.clone(), att.img_meta.clone())
}

pub async fn retry(message_id: String) -> Result<bool, String> {
    vector_core::db::scoped(async move {
        let mut failed = {
            let state = vector_core::state::STATE.lock().await;
            state.find_message(&message_id).map(|(chat, m)| (chat.id().to_string(), m))
        };
        // A message from an earlier run may only be on disk, and confirming needs it in memory.
        if failed.is_none() {
            failed = vector_core::db::events::get_message_by_id(&message_id).await.ok().flatten();
            if let Some((channel, msg)) = &failed {
                vector_core::state::STATE.lock().await.add_message_to_chat(channel, msg);
            }
        }
        if !failed.as_ref().is_some_and(|(_, m)| m.failed) {
            return Err("Message is not failed or does not exist".into()); // i18n-exempt: developer error
        }
        if vector_core::community::v2::service::retry_unconfirmed(&message_id).await {
            return Ok(true);
        }
        let Some((channel, msg)) = failed.filter(|(_, m)| !m.attachments.is_empty()) else {
            return Ok(false);
        };
        let mut prepared = Vec::with_capacity(msg.attachments.len());
        for att in &msg.attachments {
            #[cfg(not(target_family = "wasm"))]
            let source = vector_core::sending::retry_source(att).ok_or(RETRY_FILE_MISSING)?;
            #[cfg(target_family = "wasm")]
            let source = held_source(&att.id).await?;
            prepared.push(restage(att, source).await);
        }
        super::actions::remove_failed(&message_id, false).await?;
        let thread = super::community::Thread::of(&msg);
        dispatch(channel, msg.content, msg.replied_to, prepared, thread).await?;
        Ok(true)
    })
    .await
}

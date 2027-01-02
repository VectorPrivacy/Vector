//! Per-DM wallpaper feature.
//!
//! Wallpapers are static images attached to a 1:1 DM conversation. Either
//! party may set one; latest-write-wins by rumor `created_at`.
//!
//! On the wire: a NIP-17 gift-wrapped rumor with kind 30078 and the d tag
//! `vector-wallpaper`. The wallpaper bytes themselves are AES-256-GCM
//! encrypted onto Blossom — same crypto path Vector uses for normal file
//! attachments. The decryption key + nonce live in the rumor's tags; that's
//! safe because the rumor is already sealed inside the NIP-17 envelope
//! addressed only to the two participants.
//!
//! Rumor shape:
//! ```text
//!   kind:       30078 (APPLICATION_SPECIFIC)
//!   created_at: now (latest-write-wins tiebreaker)
//!   tags:
//!     ["d",                "vector-wallpaper"]
//!     ["url",              <blossom URL>]
//!     ["decryption-key",   <hex>]
//!     ["decryption-nonce", <hex>]
//!     ["x",                <plaintext sha256>]
//!     ["m",                "image/png"]   (optional)
//!     ["size",             <encrypted size in bytes>]
//!   content: "" (unused; metadata lives in tags)
//! ```

use crate::event_ext::FinalizeUnsignedWithId;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use nostr_sdk::prelude::*;
use serde::{Deserialize, Serialize};

use crate::crypto;
use crate::stored_event::event_kind;

const WALLPAPER_DTAG_VALUE: &str = "vector-wallpaper";

/// Hard ceiling on a received (encrypted) wallpaper download. The send side
/// caps plaintext at 5 MB; 10 MB leaves headroom for encryption overhead
/// while still bounding memory against a malicious/oversized blob.
const MAX_WALLPAPER_DOWNLOAD_BYTES: u64 = 10 * 1024 * 1024;
/// Longest side a received SVG wallpaper is rendered at.
const WALLPAPER_SVG_DIM: u32 = 2560;

/// A received wallpaper, judged by its bytes: a raster image keeps its own format, an SVG becomes
/// the pixels it draws (its markup never reaches the webview), anything else is refused.
fn normalize_received(bytes: Vec<u8>) -> Result<(Vec<u8>, &'static str), String> {
    let ext = match crypto::mime_from_magic_bytes(&bytes) {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        _ if crate::svg::looks_like_svg(&bytes) => {
            return Ok((crate::svg::rasterize_png(&bytes, WALLPAPER_SVG_DIM)?, "png"));
        }
        _ => return Err("Wallpaper is not an image".into()),
    };
    Ok((bytes, ext))
}

/// Maximum allowed source-image size (pre-encryption). Matches the user-
/// facing cap; enforced both at preview prep and at the picker UI.
pub const MAX_WALLPAPER_BYTES: usize = 5 * 1024 * 1024;

/// Longest-side cap for the re-encoded wallpaper — ample for any display, and
/// keeps a huge source from bloating every gift-wrapped send.
const MAX_WALLPAPER_DIMENSION: u32 = 2560;

/// Per-account directory for cached wallpaper files. One active file per
/// chat + at most one preview-staging file per chat.
/// A chat's wallpaper files are named for it, so a sealed store names them as it names its rows.
fn file_stem(chat_npub: &str) -> Result<String, String> {
    crate::db::hide::hide_text(chat_npub)
}

/// Rename the wallpaper files an account made before its store was sealed, and the paths that
/// point at them. Run at unlock: cheap when there are none.
pub async fn seal_file_names() -> Result<(), String> {
    let dir = wallpapers_dir()?;
    for path in crate::files::list(&dir).await {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
        let Some((chat, rest)) = name.split_once('.').filter(|(chat, _)| chat.starts_with("npub1")) else { continue };
        let sealed = file_stem(chat)?;
        if sealed == chat {
            continue;
        }
        let renamed = format!("{sealed}.{rest}");
        // The row first: a kill between the two leaves a file the next unlock still finds.
        crate::db::get_write_connection_guard_static()?
            .execute("UPDATE chats SET wallpaper_path = replace(wallpaper_path, ?1, ?2) WHERE instr(wallpaper_path, ?1) > 0", [name, renamed.as_str()])
            .map_err(|e| format!("rename wallpaper: {e}"))?;
        crate::files::rename(&path, &dir.join(renamed)).await.map_err(|e| format!("rename wallpaper: {e}"))?;
    }
    Ok(())
}

fn wallpapers_dir() -> Result<PathBuf, String> {
    let npub = crate::db::get_current_account()?;
    Ok(crate::db::account_dir(&npub)?.join("wallpapers"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperPreview {
    /// Local cached path the frontend should render.
    pub path: String,
    /// True iff the picker had to extract a frame from an animated source.
    /// The UI uses this to surface a one-line "static-only" notice.
    pub was_animated: bool,
    /// Suggested initial brightness (0..=100) derived from the image's
    /// average luma — bright images get more dimming so text stays
    /// readable, dark images keep more of the original. User can still
    /// override with the slider before confirming.
    pub recommended_dim: u8,
}

/// Validate + prepare a picked image: enforce the 5 MB cap, image-only
/// mime, extract first frame for animated formats, write to the per-chat
/// preview slot. The returned path is what the chat background should
/// switch to while the Confirm/Cancel bar is showing.
pub async fn prepare_wallpaper_preview(
    chat_npub: &str,
    file_path: &str,
) -> Result<WallpaperPreview, String> {
    let bytes = crate::files::read(Path::new(file_path))
        .await
        .map_err(|e| format!("Failed to read image: {}", e))?;

    if bytes.len() > MAX_WALLPAPER_BYTES {
        return Err(format!(
            "Image is too large ({} MB). Wallpapers max out at {} MB.",
            bytes.len() / (1024 * 1024),
            MAX_WALLPAPER_BYTES / (1024 * 1024),
        ));
    }

    let mime = crypto::mime_from_magic_bytes(&bytes).to_string();
    let is_svg = crate::svg::looks_like_svg(&bytes);
    if !mime.starts_with("image/") && !is_svg {
        return Err("Wallpapers must be image files.".to_string());
    }

    // Single decode: normalize (strip + resize + re-encode) and the brightness
    // estimate share the same decoded pixels — no second decode. Off the runtime:
    // a full-size decode would stall every task queued behind it.
    let (final_bytes, final_extension, was_animated, recommended_dim) =
        crate::rt::spawn_blocking(move || normalize_picked(&bytes, &mime, is_svg))
            .await
            .map_err(|e| format!("Image processing task failed: {e}"))??;

    // Clear any prior preview for this chat (different format or stale).
    clean_chat_files(chat_npub, FileKind::Preview, None).await?;

    let preview = wallpapers_dir()?.join(format!("{}.preview.{}", file_stem(chat_npub)?, final_extension));
    crate::files::write_cache(&preview, &final_bytes)
        .await
        .map_err(|e| format!("Failed to stage preview file: {}", e))?;

    Ok(WallpaperPreview {
        path: preview.to_string_lossy().to_string(),
        was_animated,
        recommended_dim,
    })
}

/// Pick a starting brightness percent such that white chat text stays
/// readable against the image. Down-samples to 64×64 for speed, averages
/// the Rec. 709 luma, then maps `(avg_luma 0..=255)` to a brightness
/// percent — bright images get dimmer defaults, dark images stay bright.
/// Operates on the already-decoded wallpaper (no re-decode); falls back to
/// the 50% default for a degenerate (zero-size) image.
fn estimate_brightness_for_white_text(img: &::image::DynamicImage) -> u8 {
    use ::image::GenericImageView;

    let thumb = img.thumbnail(64, 64);
    let rgb = thumb.to_rgb8();
    let (w, h) = thumb.dimensions();
    if w == 0 || h == 0 {
        return 50;
    }
    let mut sum: u64 = 0;
    let mut count: u64 = 0;
    for pixel in rgb.pixels() {
        let r = pixel[0] as f32;
        let g = pixel[1] as f32;
        let b = pixel[2] as f32;
        let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        sum += y as u64;
        count += 1;
    }
    if count == 0 {
        return 50;
    }
    let avg = (sum / count) as f32; // 0..=255
    // Map luma → brightness with an aggressive curve, then halve to land
    // most photographs in the 15..30% range where white chat text is
    // clearly legible against the underlying image:
    //   white  (255) → ~12
    //   bright (200) → ~17
    //   mid    (128) → ~22
    //   dark   ( 60) → ~38
    //   black  (  0) → ~47
    let brightness = (95.0 - (avg / 255.0) * 70.0) / 2.0;
    brightness.clamp(10.0, 50.0) as u8
}

/// Delete the preview file (user cancelled before publishing).
pub async fn cancel_wallpaper_preview(chat_npub: &str) -> Result<(), String> {
    clean_chat_files(chat_npub, FileKind::Preview, None).await
}

/// Returns `(bytes, extension, was_animated, recommended_dim)`. Every wallpaper
/// is decoded ONCE (baking EXIF orientation into pixels) and re-encoded to a
/// still: this both flattens any animation (wallpapers never animate) AND drops
/// all metadata. The wallpaper is gift-wrapped to the other participant, so
/// their copy must not carry our EXIF/GPS. Opaque images become JPEG (small);
/// images with real transparency stay PNG. The brightness estimate reuses the
/// same decoded pixels rather than decoding again.
///
/// Downscaling uses Triangle (bilinear): a wallpaper is shown behind blur + dim,
/// so the extra sharpness of a wide-kernel filter is invisible and not worth the
/// cost on slow devices.
/// A picked SVG is published as its render, so no peer ever receives the markup.
fn normalize_picked(bytes: &[u8], mime: &str, is_svg: bool) -> Result<(Vec<u8>, String, bool, u8), String> {
    if !is_svg {
        return normalize_wallpaper_image(bytes, mime);
    }
    let png = crate::svg::rasterize_png(bytes, WALLPAPER_SVG_DIM)
        .map_err(|_| "That SVG is too complex to use as a wallpaper.".to_string())?;
    normalize_wallpaper_image(&png, "image/png")
}

fn normalize_wallpaper_image(
    src: &[u8],
    mime: &str,
) -> Result<(Vec<u8>, String, bool, u8), String> {
    let was_animated = mime == "image/gif" || mime == "image/webp";

    let mut img = crate::crypto::decode_image_bounded(src)?;
    if img.width() > MAX_WALLPAPER_DIMENSION || img.height() > MAX_WALLPAPER_DIMENSION {
        img = img.resize(
            MAX_WALLPAPER_DIMENSION,
            MAX_WALLPAPER_DIMENSION,
            ::image::imageops::FilterType::Triangle,
        );
    }

    let recommended_dim = estimate_brightness_for_white_text(&img);
    let (bytes, ext) = encode_wallpaper_still(&img)?;
    Ok((bytes, ext, was_animated, recommended_dim))
}

/// Re-encode a decoded wallpaper as a metadata-free still: PNG when real
/// transparency is present, otherwise JPEG (much smaller for photos).
fn encode_wallpaper_still(img: &::image::DynamicImage) -> Result<(Vec<u8>, String), String> {
    use ::image::{ExtendedColorType, ImageEncoder};
    use std::io::Cursor;

    let mut out = Vec::new();
    if img.color().has_alpha() {
        let rgba = img.to_rgba8();
        if rgba.pixels().any(|p| p.0[3] != 255) {
            ::image::codecs::png::PngEncoder::new(Cursor::new(&mut out))
                .write_image(rgba.as_raw(), rgba.width(), rgba.height(), ExtendedColorType::Rgba8)
                .map_err(|e| format!("Failed to encode wallpaper: {}", e))?;
            return Ok((out, "png".to_string()));
        }
    }
    let rgb = img.to_rgb8();
    ::image::codecs::jpeg::JpegEncoder::new_with_quality(Cursor::new(&mut out), 88)
        .write_image(rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8)
        .map_err(|e| format!("Failed to encode wallpaper: {}", e))?;
    Ok((out, "jpg".to_string()))
}

#[derive(Copy, Clone)]
enum FileKind {
    Preview,
    Active,
}

/// Remove every wallpaper artifact for `chat_npub` of the given kind. When
/// `extension_to_skip` is `Some`, files matching that extension are kept
/// (used to overwrite-in-place during same-format rewrites).
async fn clean_chat_files(
    chat_npub: &str,
    kind: FileKind,
    extension_to_skip: Option<&str>,
) -> Result<(), String> {
    let dir = wallpapers_dir()?;

    let stem = file_stem(chat_npub)?;
    let preview_prefix = format!("{stem}.preview.");
    let active_prefix = format!("{stem}.");

    for path in crate::files::list(&dir).await {
        let name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };
        let matches = match kind {
            FileKind::Preview => name.starts_with(&preview_prefix),
            // Active = chat-prefixed but NOT preview-prefixed.
            FileKind::Active => name.starts_with(&active_prefix) && !name.starts_with(&preview_prefix),
        };
        if !matches {
            continue;
        }
        if let Some(ext) = extension_to_skip {
            let suffix = format!(".{}", ext);
            if name.ends_with(&suffix) {
                continue;
            }
        }
        crate::files::remove(&path).await;
    }
    Ok(())
}

/// Publish the current preview file as the chat's wallpaper. Encrypts +
/// uploads to Blossom, builds the kind-30078 rumor, sends to the
/// counterparty (the gift-wrap helper fans out to self for cross-device
/// sync), promotes the preview file to the active slot, updates STATE +
/// DB, drops a `WallpaperChanged` system event, and emits
/// `wallpaper_updated` to the frontend.
///
/// `blur` and `dim` are the customisation knobs the user set on the
/// preview slider — clamped here to safe ranges and carried as optional
/// tags on the rumor so older clients without slider support still get a
/// usable wallpaper (falling back to their own defaults).
pub async fn publish_wallpaper(chat_npub: &str, blur: u8, dim: u8) -> Result<(), String> {
    // Capture session at entry — the upload + gift-wrap send below take
    // seconds, and a mid-publish account swap must not write this
    // wallpaper into the new account (re-checked before the STATE/DB write).

    let blur = blur.min(30);
    let dim = dim.min(100);
    // Find the preview file (we don't know its extension ahead of time).
    let dir = wallpapers_dir()?;
    let prefix = format!("{}.preview.", file_stem(chat_npub)?);
    let mut preview_path: Option<PathBuf> = None;
    for p in crate::files::list(&dir).await {
        let n = p
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if n.starts_with(&prefix) {
            preview_path = Some(p);
            break;
        }
    }
    let preview = preview_path
        .ok_or_else(|| "No wallpaper preview to publish. Pick an image first.".to_string())?;
    let bytes = crate::files::read_cache(&preview)
        .await
        .map_err(|e| format!("Failed to read preview file: {}", e))?;

    let extension = preview
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png")
        .to_string();
    let mime = crypto::mime_from_extension(&extension).to_string();
    let plaintext_hash = crypto::sha256_hex(&bytes);

    let params = crypto::generate_encryption_params();
    let encrypted = crypto::encrypt_data(&bytes, &params)?;

    let _client = crate::state::nostr_client().ok_or("Not logged in")?;
    let signer = crate::signer::active_signer()
        .map_err(|e| format!("Signer: {}", e))?;
    let my_pk = crate::state::my_public_key().ok_or("Public key not set")?;
    // The chat the wallpaper belongs to, tagged on the rumor below. Without it,
    // the self-send copy (for multi-device sync) has no recipient, so the
    // inbound handler attributes it to our self-chat (Notes) instead of this
    // chat — a wallpaper set in any chat would also reskin Notes.
    let recipient_pk = PublicKey::from_bech32(chat_npub)
        .map_err(|e| format!("Invalid chat npub: {}", e))?;

    let servers = crate::state::get_blossom_servers();

    // Bridge Blossom upload progress to the frontend so the Set Wallpaper
    // button can render a real ring instead of an opaque disabled state.
    let chat_npub_for_progress = chat_npub.to_string();
    let progress_cb: crate::blossom::ProgressCallback = Arc::new(move |percentage, bytes| {
        crate::traits::emit_event(
            "wallpaper_upload_progress",
            &serde_json::json!({
                "chat_id": chat_npub_for_progress,
                "progress": percentage.unwrap_or(0),
                "bytes": bytes.unwrap_or(0),
            }),
        );
        Ok(())
    });

    let upload_url = crate::blossom::upload_blob_with_progress_and_failover(
        signer.clone(),
        servers,
        Arc::new(encrypted.clone()),
        Some(&mime),
        /* is_encrypted */ true,
        progress_cb,
        None, // default retry count
        None, // default retry spacing
        None, // no cancel flag (the picker flow doesn't expose cancel mid-upload)
    )
    .await
    .map_err(|e| format!("Wallpaper upload failed: {}", e))?
    // This flow never mirrors, so only the descriptor matters.
    .url;

    let created_at = crate::clock::now_secs();
    let rumor = EventBuilder::new(Kind::Custom(event_kind::APPLICATION_SPECIFIC), "")
        .tag(Tag::identifier(WALLPAPER_DTAG_VALUE))
        // Recipient tag — identifies which chat this wallpaper is for. The
        // inbound handler reads it to attribute self-sent (multi-device) copies
        // to the correct chat rather than defaulting to our self-chat.
        .tag(Tag::public_key(recipient_pk))
        .tag(Tag::custom(
            "url",
            vec![upload_url.clone()],
        ))
        .tag(Tag::custom(
            "decryption-key",
            vec![params.key.clone()],
        ))
        .tag(Tag::custom(
            "decryption-nonce",
            vec![params.nonce.clone()],
        ))
        .tag(Tag::custom(
            "x",
            vec![plaintext_hash.clone()],
        ))
        .tag(Tag::custom(
            "m",
            vec![mime.clone()],
        ))
        .tag(Tag::custom(
            "size",
            vec![encrypted.len().to_string()],
        ))
        .tag(Tag::custom(
            "blur",
            vec![blur.to_string()],
        ))
        .tag(Tag::custom(
            "dim",
            vec![dim.to_string()],
        ))
        .custom_created_at(Timestamp::from(created_at))
        .finalize_unsigned_with_id(my_pk);

    // SEND FIRST, commit on success. Wallpaper is a sync feature — if the
    // recipient (and our other devices) can't see it, there's no value in
    // locally applying it.
    //
    // 3 attempts with 2s spacing (~6s max wait) keeps the dialog
    // responsive. self_send=true so other devices of ours pick it up via
    // their own NIP-17 inbox subscription.
    let pending_id = format!("pending-wallpaper-{}", created_at);
    let send_config = crate::sending::SendConfig {
        max_send_attempts: 3,
        retry_delay: std::time::Duration::from_secs(2),
        self_send: true,
        ..Default::default()
    };
    let send_callback: Arc<dyn crate::sending::SendCallback> =
        Arc::new(crate::sending::NoOpSendCallback);
    if let Err(e) = crate::sending::send_rumor_dm(
        chat_npub, &pending_id, rumor.clone(), &send_config, send_callback,
    ).await {
        log_warn!("[Wallpaper] send_rumor_dm to {} failed: {}", chat_npub, e);
        return Err(format!(
            "Couldn't send the wallpaper. Check that the relays you and your contact share are reachable, then try again. ({})",
            e
        ));
    }
    log_info!("[Wallpaper] rumor delivered to {}", chat_npub);

    // Account swapped during upload/send: the rumor already went to the
    // original recipient, but the local commit below (preview promotion,
    // STATE, DB) would land in the new account's storage. Skip it.

    // Send succeeded — promote the preview file to the active slot.
    let active = wallpapers_dir()?.join(format!("{}.{}", file_stem(chat_npub)?, extension));
    clean_chat_files(chat_npub, FileKind::Active, None).await?;
    crate::files::rename(&preview, &active)
        .await
        .map_err(|e| format!("Failed to promote preview: {}", e))?;
    let active_str = active.to_string_lossy().to_string();

    let me_npub = my_pk.to_bech32().unwrap_or_default();

    // Persist to STATE + DB. Capture the previous Blossom URL + uploader
    // under the same lock so we can clean it up only if we owned it.
    let (slim, prev_url, prev_uploader) = {
        let mut state = crate::state::STATE.lock().await;
        let prev = state.get_chat(chat_npub).map(|c| {
            (c.wallpaper_url.clone(), c.wallpaper_uploader.clone())
        });
        if let Some(chat) = state.get_chat_mut(chat_npub) {
            chat.wallpaper_path = active_str.clone();
            chat.wallpaper_ts = created_at;
            chat.wallpaper_blur = blur;
            chat.wallpaper_dim = dim;
            chat.wallpaper_url = upload_url.clone();
            chat.wallpaper_uploader = me_npub.clone();
        }
        let slim = state
            .get_chat(chat_npub)
            .map(|c| crate::db::chats::SlimChatDB::from_chat(c, &state.interner));
        let (pu, puploader) = prev.unwrap_or_default();
        (slim, pu, puploader)
    };
    if let Some(slim) = slim {
        if let Err(e) = crate::db::chats::save_slim_chat(&slim) {
            log_warn!("[Wallpaper] save_slim_chat failed for {}: {}", chat_npub, e);
        }
    }

    // Fire-and-forget DELETE of the previous blob, only if we uploaded
    // it (server's auth challenge would reject otherwise). Multi-device
    // case: this runs on the device that does the replace, which may not
    // be the device that uploaded the previous one — the uploader check
    // is on the npub, not the device, so it still fires correctly.
    if !prev_url.is_empty() && prev_uploader == me_npub {
        let signer_clone = signer.clone();
        let prev_url_clone = prev_url.clone();
        crate::db::spawn_bound(async move {
            if let Err(e) =
                crate::blossom::delete_blob_by_url(signer_clone, &prev_url_clone).await
            {
                log_warn!(
                    "[Wallpaper] DELETE prev blob {} failed: {}",
                    prev_url_clone, e
                );
            }
        });
    }

    let event_id = rumor.id.ok_or("Rumor missing id")?.to_hex();
    let inserted = match crate::db::events::save_system_event_by_id(
        &event_id,
        chat_npub,
        crate::stored_event::SystemEventType::WallpaperChanged,
        &me_npub,
        Some("You"),
    )
    .await
    {
        Ok(b) => b,
        Err(e) => {
            log_warn!("[Wallpaper] save_system_event_by_id failed for {}: {}", event_id, e);
            false
        }
    };
    if inserted {
        crate::traits::emit_event("system_event", &serde_json::json!({
            "conversation_id": chat_npub,
            "event_id": event_id,
            "event_type": crate::stored_event::SystemEventType::WallpaperChanged.as_u8(),
            "member_pubkey": me_npub,
            "member_name": "You",
        }));
    } else {
        log_warn!("[Wallpaper] system event {} was not inserted (already exists or save failed)", event_id);
    }

    crate::traits::emit_event(
        "wallpaper_updated",
        &serde_json::json!({
            "chat_id": chat_npub,
            "path": active_str,
            "ts": created_at,
            "blur": blur,
            "dim": dim,
            "by_npub": me_npub,
            "event_id": event_id,
        }),
    );

    Ok(())
}

/// A wallpaper rumor from someone whose DM request waits, kept unfetched until it's
/// answered or accepted.
#[derive(Serialize, Deserialize)]
struct HeldWallpaper {
    sender: String,
    created_at: u64,
    url: String,
    key: String,
    nonce: String,
    hash: Option<String>,
    mime: Option<String>,
    blur: Option<u8>,
    dim: Option<u8>,
    event_id: String,
}

/// Whether a wallpaper from `sender` in this chat must wait: they wrote to us first and
/// we've neither answered nor accepted. Ours, from any device, never waits.
async fn held_back(chat_npub: &str, sender_npub: &str) -> bool {
    if !crate::requests::shielded() {
        return false;
    }
    let me = crate::state::my_public_key().and_then(|pk| pk.to_bech32().ok()).unwrap_or_default();
    sender_npub != me && crate::state::STATE.lock().await.dm_unanswered(chat_npub)
}

/// The wallpaper a request held, applied now that it's answered or accepted.
pub async fn release_held(chat_npub: &str) {
    let Ok(Some(json)) = crate::db::chats::take_held_wallpaper(chat_npub) else { return };
    let Ok(h) = serde_json::from_str::<HeldWallpaper>(&json) else { return };
    if let Err(e) = apply_received_wallpaper(
        chat_npub, &h.sender, h.created_at, &h.url, &h.key, &h.nonce,
        h.hash.as_deref(), h.mime.as_deref(), h.blur, h.dim, &h.event_id,
    ).await {
        log_warn!("[Wallpaper] held wallpaper for {chat_npub} failed to apply: {e}");
    }
}

/// Apply a received wallpaper rumor. Drops the rumor if its timestamp is
/// not newer than the chat's current `wallpaper_ts` (latest-write-wins).
/// On a fresh rumor: downloads + decrypts the Blossom blob, caches it
/// locally, updates STATE + DB, saves a `WallpaperChanged` system event,
/// and emits `wallpaper_updated` to the frontend.
#[allow(clippy::too_many_arguments)]
pub async fn apply_received_wallpaper(
    chat_npub: &str,
    sender_npub: &str,
    created_at: u64,
    url: &str,
    decryption_key: &str,
    decryption_nonce: &str,
    plaintext_hash: Option<&str>,
    mime: Option<&str>,
    blur: Option<u8>,
    dim: Option<u8>,
    rumor_event_id: &str,
) -> Result<(), String> {
    // Capture session NOW — the download below can take seconds, and a
    // mid-fetch account swap must not let us write account A's wallpaper
    // into account B's STATE/DB (re-checked before every write below).

    let blur = blur.unwrap_or(0).min(30);
    let dim = dim.unwrap_or(50).min(100);
    // Latest-write-wins. Drop the rumor if we've already applied a newer
    // (or equal) one — typical during negentropy backfill.
    {
        let state = crate::state::STATE.lock().await;
        if let Some(chat) = state.get_chat(chat_npub) {
            if chat.wallpaper_ts >= created_at {
                return Ok(());
            }
        }
    }

    // Removal tombstone — sender cleared their wallpaper. No blob to fetch;
    // wipe the local active file + STATE/DB so the default theme returns.
    if url.is_empty() {
        // One held from before the removal is withdrawn with it.
        let _ = crate::db::chats::drop_held_wallpaper_before(chat_npub, created_at);
        clean_chat_files(chat_npub, FileKind::Active, None).await?;
        let (slim, prev_url, prev_uploader) = {
            let mut state = crate::state::STATE.lock().await;
            let prev = state.get_chat(chat_npub).map(|c| {
                (c.wallpaper_url.clone(), c.wallpaper_uploader.clone())
            });
            if let Some(chat) = state.get_chat_mut(chat_npub) {
                chat.wallpaper_path = String::new();
                chat.wallpaper_url = String::new();
                chat.wallpaper_uploader = String::new();
                chat.wallpaper_ts = created_at;
                chat.wallpaper_blur = blur;
                chat.wallpaper_dim = dim;
            }
            let slim = state
                .get_chat(chat_npub)
                .map(|c| crate::db::chats::SlimChatDB::from_chat(c, &state.interner));
            let (pu, puploader) = prev.unwrap_or_default();
            (slim, pu, puploader)
        };
        if let Some(slim) = slim {
            let _ = crate::db::chats::save_slim_chat(&slim);
        }
        delete_prior_blob_if_ours(&prev_url, &prev_uploader).await;
        emit_wallpaper_removed(chat_npub, sender_npub, created_at, rumor_event_id).await;
        return Ok(());
    }

    // Nothing a stranger points at is fetched before their request is accepted.
    if held_back(chat_npub, sender_npub).await {
        let held = HeldWallpaper {
            sender: sender_npub.to_string(), created_at, url: url.to_string(),
            key: decryption_key.to_string(), nonce: decryption_nonce.to_string(),
            hash: plaintext_hash.map(str::to_string), mime: mime.map(str::to_string),
            blur: Some(blur), dim: Some(dim), event_id: rumor_event_id.to_string(),
        };
        let json = serde_json::to_string(&held).map_err(|e| format!("hold wallpaper: {e}"))?;
        crate::db::chats::hold_wallpaper(chat_npub, created_at, &json)?;
        return Ok(());
    }

    let _ = mime; // The sender's word on the type is never used: the bytes decide.

    // SSRF guard: the URL is attacker-controlled (it arrives in a rumor),
    // and this fetch is zero-interaction. Block private/internal targets.
    crate::net::validate_url_not_private(url)?;

    let http = crate::net::build_http_client(Duration::from_secs(30))?;
    let resp = crate::net::proxied_request(&http, reqwest::Method::GET, url)
        .await
        .send()
        .await
        .map_err(|e| format!("Wallpaper download failed: {}", e))?;
    if !resp.status().is_success() {
        return Err(format!("Wallpaper HTTP {}", resp.status()));
    }
    // Reject by advertised length first (cheap), then enforce a hard cap
    // while streaming so a server that omits Content-Length can't OOM us.
    if let Some(len) = resp.content_length() {
        if len > MAX_WALLPAPER_DOWNLOAD_BYTES {
            return Err("Wallpaper too large".to_string());
        }
    }
    let mut bytes: Vec<u8> = Vec::new();
    let mut body = resp.bytes_stream();
    while let Some(chunk) = futures_util::StreamExt::next(&mut body)
        .await
        .transpose()
        .map_err(|e| format!("Read body: {}", e))?
    {
        bytes.extend_from_slice(&chunk);
        if bytes.len() as u64 > MAX_WALLPAPER_DOWNLOAD_BYTES {
            return Err("Wallpaper too large".to_string());
        }
    }

    let plaintext = crypto::decrypt_data_owned(bytes, decryption_key, decryption_nonce)?;

    if let Some(want_hash) = plaintext_hash {
        let got_hash = crypto::sha256_hex(&plaintext);
        if !got_hash.eq_ignore_ascii_case(want_hash) {
            return Err("Wallpaper integrity check failed".to_string());
        }
    }

    let (plaintext, extension) = normalize_received(plaintext)?;

    // Account swap during the download invalidates everything below — the
    // chat npub, the DB pool, and the per-account wallpapers dir all belong

    let active = wallpapers_dir()?.join(format!("{}.{}", file_stem(chat_npub)?, extension));
    clean_chat_files(chat_npub, FileKind::Active, None).await?;
    crate::files::write_cache(&active, &plaintext).await.map_err(|e| format!("Write wallpaper: {}", e))?;
    let active_str = active.to_string_lossy().to_string();

    // Capture previous URL + uploader under the same lock — only DELETE
    // the prior blob if WE were the uploader (covers multi-device sync
    // where a different device of ours uploaded the previous wallpaper).
    let (slim, prev_url, prev_uploader) = {
        let mut state = crate::state::STATE.lock().await;
        let prev = state.get_chat(chat_npub).map(|c| {
            (c.wallpaper_url.clone(), c.wallpaper_uploader.clone())
        });
        if let Some(chat) = state.get_chat_mut(chat_npub) {
            chat.wallpaper_path = active_str.clone();
            chat.wallpaper_ts = created_at;
            chat.wallpaper_blur = blur;
            chat.wallpaper_dim = dim;
            chat.wallpaper_url = url.to_string();
            chat.wallpaper_uploader = sender_npub.to_string();
        }
        let slim = state
            .get_chat(chat_npub)
            .map(|c| crate::db::chats::SlimChatDB::from_chat(c, &state.interner));
        let (pu, puploader) = prev.unwrap_or_default();
        (slim, pu, puploader)
    };
    if let Some(slim) = slim {
        let _ = crate::db::chats::save_slim_chat(&slim);
    }

    if !prev_url.is_empty() {
        let me_npub = crate::state::my_public_key()
            .and_then(|pk| pk.to_bech32().ok())
            .unwrap_or_default();
        if !me_npub.is_empty() && prev_uploader == me_npub {
            if let Some(_client) = crate::state::nostr_client() {
                if let Ok(signer) = crate::signer::active_signer() {
                    let prev_url_clone = prev_url.clone();
                    crate::db::spawn_bound(async move {
                        if let Err(e) =
                            crate::blossom::delete_blob_by_url(signer, &prev_url_clone).await
                        {
                            log_warn!(
                                "[Wallpaper] DELETE prev blob {} failed: {}",
                                prev_url_clone, e
                            );
                        }
                    });
                }
            }
        }
    }

    // Resolve a display name for the system event. Fall back to the npub
    // (truncated by the frontend's formatter) when we don't know the peer
    // yet — the row still tells the user what happened.
    let sender_display = {
        let state = crate::state::STATE.lock().await;
        state
            .get_profile(sender_npub)
            .and_then(|p| {
                if !p.nickname().is_empty() {
                    Some(p.nickname().to_string())
                } else if !p.name().is_empty() {
                    Some(p.name().to_string())
                } else {
                    None
                }
            })
            .unwrap_or_else(|| sender_npub.to_string())
    };
    let inserted = crate::db::events::save_system_event_by_id(
        rumor_event_id,
        chat_npub,
        crate::stored_event::SystemEventType::WallpaperChanged,
        sender_npub,
        Some(&sender_display),
    )
    .await
    .unwrap_or(false);
    if inserted {
        crate::traits::emit_event("system_event", &serde_json::json!({
            "conversation_id": chat_npub,
            "event_id": rumor_event_id,
            "event_type": crate::stored_event::SystemEventType::WallpaperChanged.as_u8(),
            "member_pubkey": sender_npub,
            "member_name": sender_display,
        }));
    }

    crate::traits::emit_event(
        "wallpaper_updated",
        &serde_json::json!({
            "chat_id": chat_npub,
            "path": active_str,
            "ts": created_at,
            "blur": blur,
            "dim": dim,
            "by_npub": sender_npub,
            "event_id": rumor_event_id,
        }),
    );

    Ok(())
}

/// Fire-and-forget DELETE of a prior Blossom blob, but only if WE uploaded
/// it (the server's auth challenge rejects deletes from anyone else). The
/// uploader check is on the npub, so multi-device replaces still fire.
async fn delete_prior_blob_if_ours(prev_url: &str, prev_uploader: &str) {
    if prev_url.is_empty() {
        return;
    }
    let me_npub = crate::state::my_public_key()
        .and_then(|pk| pk.to_bech32().ok())
        .unwrap_or_default();
    if me_npub.is_empty() || prev_uploader != me_npub {
        return;
    }
    if let Some(_client) = crate::state::nostr_client() {
        if let Ok(signer) = crate::signer::active_signer() {
            let prev_url = prev_url.to_string();
            crate::db::spawn_bound(async move {
                if let Err(e) = crate::blossom::delete_blob_by_url(signer, &prev_url).await {
                    log_warn!("[Wallpaper] DELETE prev blob {} failed: {}", prev_url, e);
                }
            });
        }
    }
}

/// Save the WallpaperChanged system event for a removal + emit the frontend
/// events that revert the chat to the default theme.
async fn emit_wallpaper_removed(
    chat_npub: &str,
    by_npub: &str,
    created_at: u64,
    event_id: &str,
) {
    let me_npub = crate::state::my_public_key()
        .and_then(|pk| pk.to_bech32().ok())
        .unwrap_or_default();
    let display = if by_npub == me_npub {
        "You".to_string()
    } else {
        let state = crate::state::STATE.lock().await;
        state
            .get_profile(by_npub)
            .and_then(|p| {
                if !p.nickname().is_empty() {
                    Some(p.nickname().to_string())
                } else if !p.name().is_empty() {
                    Some(p.name().to_string())
                } else {
                    None
                }
            })
            .unwrap_or_else(|| by_npub.to_string())
    };
    let inserted = crate::db::events::save_system_event_by_id(
        event_id,
        chat_npub,
        crate::stored_event::SystemEventType::WallpaperRemoved,
        by_npub,
        Some(&display),
    )
    .await
    .unwrap_or(false);
    if inserted {
        crate::traits::emit_event("system_event", &serde_json::json!({
            "conversation_id": chat_npub,
            "event_id": event_id,
            "event_type": crate::stored_event::SystemEventType::WallpaperRemoved.as_u8(),
            "member_pubkey": by_npub,
            "member_name": display,
        }));
    }
    crate::traits::emit_event(
        "wallpaper_updated",
        &serde_json::json!({
            "chat_id": chat_npub,
            "path": "",
            "ts": created_at,
            "blur": 0,
            "dim": 50,
            "by_npub": by_npub,
            "event_id": event_id,
        }),
    );
}

/// Remove the chat's wallpaper, reverting both sides to the default theme.
/// Publishes a kind-30078 `vector-wallpaper` tombstone (no `url` tag) so the
/// recipient and our other devices clear it too (latest-write-wins by
/// `created_at`), then DELETEs our blob and wipes local STATE/DB.
pub async fn remove_wallpaper(chat_npub: &str) -> Result<(), String> {

    let my_pk = crate::state::my_public_key().ok_or("Public key not set")?;
    let recipient_pk = PublicKey::from_bech32(chat_npub)
        .map_err(|e| format!("Invalid chat npub: {}", e))?;

    let created_at = crate::clock::now_secs();
    // Tombstone: same d-tag + recipient p-tag as a set, but no url/key/nonce.
    let rumor = EventBuilder::new(Kind::Custom(event_kind::APPLICATION_SPECIFIC), "")
        .tag(Tag::identifier(WALLPAPER_DTAG_VALUE))
        .tag(Tag::public_key(recipient_pk))
        .custom_created_at(Timestamp::from(created_at))
        .finalize_unsigned_with_id(my_pk);

    let pending_id = format!("pending-wallpaper-rm-{}", created_at);
    let send_config = crate::sending::SendConfig {
        max_send_attempts: 3,
        retry_delay: std::time::Duration::from_secs(2),
        self_send: true,
        ..Default::default()
    };
    let send_callback: Arc<dyn crate::sending::SendCallback> =
        Arc::new(crate::sending::NoOpSendCallback);
    if let Err(e) = crate::sending::send_rumor_dm(
        chat_npub, &pending_id, rumor.clone(), &send_config, send_callback,
    ).await {
        log_warn!("[Wallpaper] removal send to {} failed: {}", chat_npub, e);
        return Err(format!(
            "Couldn't remove the wallpaper. Check that the relays you and your contact share are reachable, then try again. ({})",
            e
        ));
    }

    // Account swapped mid-send — the tombstone already went out, but the
    // local commit below would land in the new account's storage. Skip it.

    clean_chat_files(chat_npub, FileKind::Active, None).await?;
    let me_npub = my_pk.to_bech32().unwrap_or_default();
    let (slim, prev_url, prev_uploader) = {
        let mut state = crate::state::STATE.lock().await;
        let prev = state.get_chat(chat_npub).map(|c| {
            (c.wallpaper_url.clone(), c.wallpaper_uploader.clone())
        });
        if let Some(chat) = state.get_chat_mut(chat_npub) {
            chat.wallpaper_path = String::new();
            chat.wallpaper_url = String::new();
            chat.wallpaper_uploader = String::new();
            chat.wallpaper_ts = created_at;
        }
        let slim = state
            .get_chat(chat_npub)
            .map(|c| crate::db::chats::SlimChatDB::from_chat(c, &state.interner));
        let (pu, puploader) = prev.unwrap_or_default();
        (slim, pu, puploader)
    };
    if let Some(slim) = slim {
        if let Err(e) = crate::db::chats::save_slim_chat(&slim) {
            log_warn!("[Wallpaper] save_slim_chat (removal) failed for {}: {}", chat_npub, e);
        }
    }

    delete_prior_blob_if_ours(&prev_url, &prev_uploader).await;

    let event_id = rumor.id.ok_or("Rumor missing id")?.to_hex();
    emit_wallpaper_removed(chat_npub, &me_npub, created_at, &event_id).await;

    Ok(())
}

#[cfg(test)]
mod wallpaper_strip_tests {
    #[test]
    fn a_received_wallpaper_is_judged_by_its_bytes() {
        let mut png = Vec::new();
        image::RgbaImage::from_pixel(2, 2, image::Rgba([1, 2, 3, 255]))
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        assert_eq!(super::normalize_received(png.clone()).unwrap(), (png, "png"));

        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><rect width="4" height="4"/></svg>"##.to_vec();
        let (out, ext) = super::normalize_received(svg).unwrap();
        assert_eq!(ext, "png");
        assert!(out.starts_with(b"\x89PNG"), "an SVG arrives as the pixels it draws");

        assert!(super::normalize_received(b"<html><script>x</script></html>".to_vec()).is_err());
    }

    #[test]
    fn a_picked_svg_is_published_as_pixels() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="#59fcb3"/></svg>"##;
        let (out, ext, was_animated, _) = super::normalize_picked(svg, "image/svg+xml", true).unwrap();
        assert_eq!((ext.as_str(), was_animated), ("jpg", false));
        let img = ::image::load_from_memory(&out).unwrap();
        assert_eq!(img.width(), super::WALLPAPER_SVG_DIM);

        let mut bomb = String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><defs><rect id="l0" width="1" height="1"/>"##);
        for i in 1..8 {
            bomb += &format!(r##"<g id="l{i}">{}</g>"##, format!(r##"<use href="#l{}"/>"##, i - 1).repeat(10));
        }
        bomb += r##"</defs><use href="#l7"/></svg>"##;
        assert!(super::normalize_picked(bomb.as_bytes(), "image/svg+xml", true).is_err());
    }

    use super::*;
    use ::image::{DynamicImage, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
    use std::io::Cursor;

    fn png_bytes(img: &DynamicImage) -> Vec<u8> {
        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png).unwrap();
        out
    }

    #[test]
    fn opaque_wallpaper_becomes_jpeg_and_is_capped() {
        let img = DynamicImage::ImageRgb8(RgbImage::from_fn(3000, 1000, |x, y| {
            Rgb([(x % 256) as u8, (y % 256) as u8, 128])
        }));
        let (bytes, ext, was_animated, dim) =
            normalize_wallpaper_image(&png_bytes(&img), "image/png").unwrap();
        assert_eq!(ext, "jpg");
        assert!(!was_animated);
        assert!((10..=50).contains(&dim), "brightness out of range: {dim}");
        let dec = ::image::load_from_memory(&bytes).unwrap();
        assert!(dec.width() <= MAX_WALLPAPER_DIMENSION && dec.height() <= MAX_WALLPAPER_DIMENSION);
    }

    #[test]
    fn transparent_wallpaper_stays_png() {
        let img = DynamicImage::ImageRgba8(RgbaImage::from_fn(64, 64, |x, _| {
            Rgba([10, 20, 30, if x < 32 { 0 } else { 255 }])
        }));
        let (bytes, ext, _, _) =
            normalize_wallpaper_image(&png_bytes(&img), "image/png").unwrap();
        assert_eq!(ext, "png");
        assert!(::image::load_from_memory(&bytes).unwrap().color().has_alpha());
    }

    #[test]
    fn animated_mime_flags_was_animated_but_flattens_to_a_still() {
        let img = DynamicImage::ImageRgb8(RgbImage::from_fn(10, 10, |_, _| Rgb([1, 2, 3])));
        let (_bytes, ext, was_animated, _dim) =
            normalize_wallpaper_image(&png_bytes(&img), "image/gif").unwrap();
        assert!(was_animated);
        assert_eq!(ext, "jpg");
    }
}

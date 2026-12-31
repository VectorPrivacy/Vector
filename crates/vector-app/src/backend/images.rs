//! Profile pictures kept on disk, so the UI only ever draws local files.

use std::path::PathBuf;
use std::sync::LazyLock;

use vector_core::{STATE, SlimProfile, db};

const MAX_BYTES: usize = 10 * 1024 * 1024;
static DOWNLOADS: LazyLock<tokio::sync::Semaphore> =
    LazyLock::new(|| tokio::sync::Semaphore::new(4));

#[derive(Clone, Copy)]
enum Kind {
    Avatar,
    Banner,
    Emoji,
    PackIcon,
    #[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
    AppIcon,
    /// A streaming service's album cover from someone's Listening activity.
    Cover,
    /// A Vector Hub listing's icon.
    HubIcon,
    /// A Steam game's icon or store art, from someone's Playing activity.
    GameArt,
}

impl Kind {
    #[cfg(not(target_family = "wasm"))]
    const ALL: [Kind; 8] = [Kind::Avatar, Kind::Banner, Kind::Emoji, Kind::PackIcon, Kind::AppIcon, Kind::Cover, Kind::HubIcon, Kind::GameArt];

    fn dir(self) -> &'static str {
        match self {
            Kind::Avatar => "avatars",
            Kind::Banner => "banners",
            Kind::Emoji => "emojis",
            Kind::PackIcon => "emoji_pack_icons",
            Kind::AppIcon => "miniapp_icons",
            Kind::Cover => "music_covers",
            Kind::HubIcon => "hub_icons",
            Kind::GameArt => "game_art",
        }
    }

    fn max_bytes(self) -> usize {
        match self {
            Kind::Emoji | Kind::PackIcon | Kind::AppIcon | Kind::Cover | Kind::HubIcon | Kind::GameArt => 1024 * 1024,
            _ => MAX_BYTES,
        }
    }

    fn svg_dim(self) -> u32 {
        match self {
            Kind::Avatar => 512,
            Kind::Banner => 2048,
            Kind::Emoji | Kind::PackIcon | Kind::AppIcon | Kind::Cover | Kind::HubIcon | Kind::GameArt => 256,
        }
    }
}

fn cache_dir(kind: Kind) -> Option<PathBuf> {
    let dir = db::get_app_data_dir().ok()?.join("cache").join(kind.dir());
    #[cfg(not(target_family = "wasm"))]
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

/// The browser's store answers asynchronously: what it holds under `cache/` is listed once at
/// sign-in and kept current here, so a sync "is it cached" stays a lookup.
#[cfg(target_family = "wasm")]
pub mod store {
    use std::collections::HashSet;
    use std::path::{Path, PathBuf};
    use std::sync::{LazyLock, Mutex};

    static HAVE: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Default::default);

    pub async fn index() {
        let Ok(root) = vector_core::db::get_app_data_dir().map(|d| d.join("cache")) else { return };
        let found = vector_core::webfiles::tree(&root, true).await;
        let mut have = HAVE.lock().unwrap_or_else(|e| e.into_inner());
        have.extend(found.into_iter().filter(|(_, n)| *n > 0).map(|(name, _)| root.join(name)));
    }

    pub fn forget_all() {
        HAVE.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    pub fn has(path: &Path) -> bool {
        HAVE.lock().unwrap_or_else(|e| e.into_inner()).contains(path)
    }

    pub async fn put(path: &Path, plain: &[u8]) -> Result<(), String> {
        let sealed = vector_core::vcache::seal(plain)?;
        vector_core::webfiles::write(path, &sealed).await?;
        HAVE.lock().unwrap_or_else(|e| e.into_inner()).insert(path.to_path_buf());
        Ok(())
    }
}

fn present(path: &std::path::Path) -> bool {
    #[cfg(target_family = "wasm")]
    return store::has(path);
    #[cfg(not(target_family = "wasm"))]
    vector_core::vcache::readable(path)
}

async fn put(path: &std::path::Path, plain: &[u8]) -> Result<(), String> {
    #[cfg(target_family = "wasm")]
    return store::put(path, plain).await;
    #[cfg(not(target_family = "wasm"))]
    vector_core::vcache::write(path, plain)
}

fn cache_key(url: &str) -> String {
    vector_core::crypto::sha256_hex(url.as_bytes())[..32].to_string()
}

fn sniff(bytes: &[u8]) -> Option<&'static str> {
    crate::formats::sniff(bytes)
}

/// An avatar already on disk, without fetching it.
/// A Community's icon or banner, when it is already on disk: never a download.
pub fn cached_community_image(image: &vector_core::community::CommunityImage, banner: bool) -> Option<String> {
    cached(&image.url, if banner { Kind::Banner } else { Kind::Avatar })
}

pub fn cached_avatar(url: &str) -> Option<String> {
    cached(url, Kind::Avatar)
}

fn cached(url: &str, kind: Kind) -> Option<String> {
    let dir = cache_dir(kind)?;
    let key = cache_key(url);
    // Every extension the desktop client writes a cache file with.
    crate::formats::SNIFFED
        .iter()
        .map(|ext| dir.join(format!("{key}.{ext}")))
        .find(|p| present(p))
        .map(|p| p.to_string_lossy().into_owned())
}

async fn fetch(url: &str, max: usize) -> Result<Vec<u8>, String> {
    let client = vector_core::net::shared_http_client();
    let resp = vector_core::net::proxied_request(&client, reqwest::Method::GET, url)
        .await
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status())); // i18n-exempt: stored and matched
    }
    // Sized once from the header: grown by doubling, a big picture churns twice its size.
    let declared = resp.content_length().map_or(0, |n| n as usize);
    if declared > max {
        return Err(TOO_LARGE.into());
    }
    let mut out = Vec::with_capacity(declared);
    let mut body = resp.bytes_stream();
    while let Some(chunk) = futures::StreamExt::next(&mut body).await {
        let chunk = chunk.map_err(|e| e.to_string())?;
        if out.len() + chunk.len() > max {
            return Err(TOO_LARGE.into());
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

/// A failure reason in the reader's language. The English is what's stored and matched.
pub fn shown_reason(reason: &str) -> String {
    use crate::t;
    match reason {
        TOO_LARGE => t::emoji_why_too_large().into(),
        INVALID => t::emoji_why_invalid().into(),
        NO_CACHE => t::emoji_why_no_cache().into(),
        BAD_URL => t::emoji_why_bad_url().into(),
        INTEGRITY => t::emoji_why_integrity().into(),
        other => other.to_string(),
    }
}

// i18n-exempt: stored and matched; shown through `shown_reason`
const TOO_LARGE: &str = "Image too large";
// i18n-exempt: stored and matched; shown through `shown_reason`
const INVALID: &str = "Invalid image";
// i18n-exempt: stored and matched; shown through `shown_reason`
const NO_CACHE: &str = "No cache directory";
// i18n-exempt: stored and matched; shown through `shown_reason`
const BAD_URL: &str = "Invalid emoji URL";
// i18n-exempt: stored and matched; shown through `shown_reason`
const INTEGRITY: &str = "community image failed integrity check";

/// How long a failure is believed (`unavailable_for`): a day for a file that is gone, too large
/// or not a picture; an hour for a server error; not at all for a fetch that got no answer.
/// Without it every launch downloads every broken avatar and banner again.
fn unavailable_for(reason: &str) -> Option<u64> {
    // i18n-exempt: stored reasons
    if reason.contains("too large") || reason.contains("HTTP 404") || reason.contains("HTTP 410") || reason.starts_with("Invalid") {
        Some(24 * 3600)
    } else if reason.starts_with("HTTP ") { // i18n-exempt: stored reasons
        Some(3600)
    } else {
        None
    }
}

/// The desktop client's marker: a folder beside the pictures, never among them.
#[cfg(not(target_family = "wasm"))]
fn unavailable_marker(url: &str, kind: Kind) -> Option<PathBuf> {
    let dir = cache_dir(kind)?.join("unavailable");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join(cache_key(url)))
}

#[cfg(target_family = "wasm")]
static MARKERS: LazyLock<std::sync::Mutex<std::collections::HashMap<PathBuf, String>>> = LazyLock::new(Default::default);

#[cfg(target_family = "wasm")]
fn unavailable(url: &str, kind: Kind) -> Option<String> {
    let path = cache_dir(kind)?.join("unavailable").join(cache_key(url));
    let mut markers = MARKERS.lock().unwrap_or_else(|e| e.into_inner());
    let v: serde_json::Value = serde_json::from_str(markers.get(&path)?).ok()?;
    let (at, for_secs) = (v.get("at")?.as_u64()?, v.get("for")?.as_u64()?);
    if vector_core::clock::now_secs().saturating_sub(at) >= for_secs {
        markers.remove(&path);
        return None;
    }
    Some(v.get("reason")?.as_str()?.to_string())
}

#[cfg(target_family = "wasm")]
fn remember_unavailable(url: &str, kind: Kind, reason: &str) {
    let (Some(for_secs), Some(dir)) = (unavailable_for(reason), cache_dir(kind)) else { return };
    let marker = serde_json::json!({ "reason": reason, "at": vector_core::clock::now_secs(), "for": for_secs });
    MARKERS.lock().unwrap_or_else(|e| e.into_inner()).insert(dir.join("unavailable").join(cache_key(url)), marker.to_string());
}

#[cfg(not(target_family = "wasm"))]
fn unavailable(url: &str, kind: Kind) -> Option<String> {
    let path = unavailable_marker(url, kind)?;
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
    let (at, for_secs) = (v.get("at")?.as_u64()?, v.get("for")?.as_u64()?);
    if vector_core::clock::now_secs().saturating_sub(at) >= for_secs {
        let _ = std::fs::remove_file(&path);
        return None;
    }
    Some(v.get("reason")?.as_str()?.to_string())
}

#[cfg(not(target_family = "wasm"))]
fn remember_unavailable(url: &str, kind: Kind, reason: &str) {
    let (Some(for_secs), Some(path)) = (unavailable_for(reason), unavailable_marker(url, kind)) else { return };
    let marker = serde_json::json!({ "reason": reason, "at": vector_core::clock::now_secs(), "for": for_secs });
    let _ = std::fs::write(path, marker.to_string());
}

/// Forget which pictures failed: the route they load by has changed.
pub fn forget_unavailable() {
    #[cfg(target_family = "wasm")]
    MARKERS.lock().unwrap_or_else(|e| e.into_inner()).clear();
    #[cfg(not(target_family = "wasm"))]
    for kind in Kind::ALL {
        if let Some(dir) = cache_dir(kind) {
            let _ = std::fs::remove_dir_all(dir.join("unavailable"));
        }
    }
}

async fn cache(url: &str, kind: Kind) -> Result<String, String> {
    if let Some(path) = cached(url, kind) {
        return Ok(path);
    }
    let _permit = DOWNLOADS.acquire().await.map_err(|e| e.to_string())?;
    vector_core::net::validate_url_not_private(url)?;
    if let Some(reason) = unavailable(url, kind) {
        return Err(reason);
    }
    let fetched = fetch(url, kind.max_bytes())
        .await
        .and_then(|b| sniff(&b).map(|ext| (b, ext)).ok_or_else(|| INVALID.to_string()));
    let (bytes, mut ext) = fetched.inspect_err(|reason| remember_unavailable(url, kind, reason))?;
    // An SVG is kept as the pixels it draws.
    let bytes = if ext == "svg" {
        ext = "png";
        let dim = kind.svg_dim();
        vector_core::rt::spawn_blocking(move || vector_core::svg::rasterize_png(&bytes, dim))
            .await
            .map_err(|e| e.to_string())??
    } else {
        bytes
    };
    let path = cache_dir(kind)
        .ok_or(NO_CACHE)?
        .join(format!("{}.{ext}", cache_key(url)));
    put(&path, &bytes).await?;
    Ok(path.to_string_lossy().into_owned())
}

/// A custom emoji (or a pack's icon) on disk, or why it can't be.
pub async fn emoji(url: String, icon: bool) -> Result<String, String> {
    if !url.starts_with("https://") {
        return Err(BAD_URL.into());
    }
    cache(&url, if icon { Kind::PackIcon } else { Kind::Emoji }).await
}

/// A Listening cover on disk, fetched once (through the media proxy when it's on) and sealed
/// like every cache. Only covers on a streaming service's own CDN are ever fetched.
pub async fn music_cover(url: &str) -> Result<String, String> {
    let url = vector_core::presence::music::art_ok(url).ok_or(BAD_URL)?;
    cache(&url, Kind::Cover).await
}

/// A Steam game's picture on disk, fetched once (through the media proxy when it's on). Only
/// Steam's own picture hosts are ever fetched.
pub async fn steam_art(url: &str) -> Result<String, String> {
    if !vector_core::presence::steam::art_ok(url) {
        return Err(BAD_URL.into());
    }
    cache(url, Kind::GameArt).await
}

/// A Hub listing's icon, fetched once and kept sealed.
pub async fn cache_hub_icon(url: &str) -> Option<String> {
    cache(url, Kind::HubIcon).await.ok()
}

pub fn cached_hub_icon(url: &str) -> Option<String> {
    cached(url, Kind::HubIcon)
}

/// Deletes every Hub icon but those of `keep` (their URLs): a changed picture gets a new URL.
pub fn prune_hub_icons(keep: &[String]) {
    #[cfg(not(target_family = "wasm"))]
    {
        let Some(dir) = cache_dir(Kind::HubIcon) else { return };
        let keys: std::collections::HashSet<String> = keep.iter().map(|u| cache_key(u)).collect();
        let Ok(entries) = std::fs::read_dir(&dir) else { return };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let stem = name.split('.').next().unwrap_or("");
            if !keys.contains(stem) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    #[cfg(target_family = "wasm")]
    let _ = keep;
}

/// A Mini App listing's icon, fetched once and kept like an avatar.
#[cfg(target_family = "wasm")]
pub async fn cache_app_icon(url: &str) -> Option<String> {
    cache(url, Kind::AppIcon).await.ok()
}

pub async fn cache_profile_images(npub: &str, avatar_url: &str, banner_url: &str) {
    let avatar = if avatar_url.is_empty() {
        None
    } else {
        cache(avatar_url, Kind::Avatar).await.inspect_err(|e| vector_core::log_debug!("[Images] avatar: {}", e)).ok()
    };
    let banner = if banner_url.is_empty() {
        None
    } else {
        cache(banner_url, Kind::Banner).await.ok()
    };
    if avatar.is_none() && banner.is_none() {
        return;
    }
    let slim: Option<SlimProfile> = {
        let mut state = STATE.lock().await;
        let Some(id) = state.interner.lookup(npub) else {
            return;
        };
        // Blocked while the download ran: nothing is kept.
        if state
            .get_profile_by_id(id)
            .is_some_and(|p| p.flags.is_blocked())
        {
            return;
        }
        let changed = state.get_profile_mut_by_id(id).is_some_and(|p| {
            let mut changed = false;
            if let Some(a) = &avatar {
                if *p.avatar_cached() != **a {
                    p.set_avatar_cached(a);
                    changed = true;
                }
            }
            if let Some(b) = &banner {
                if *p.banner_cached() != **b {
                    p.set_banner_cached(b);
                    changed = true;
                }
            }
            changed
        });
        if changed {
            state.serialize_profile(id)
        } else {
            None
        }
    };
    if let Some(slim) = slim {
        vector_core::emit_event("profile_update", &slim);
        let _ = db::profiles::set_profile(&slim);
    }
}

/// Forget the cached pictures this run can't open, so they show a placeholder and are fetched
/// again. Looked for only when the cache keys differ from the account's last run.
#[cfg(not(target_family = "wasm"))]
pub fn drop_unreadable(state: &mut vector_core::state::ChatState) {
    const ROW: &str = "vcache_readers";
    let Some(readers) = vector_core::vcache::readers() else { return };
    if db::get_sql_setting(ROW.to_string()).ok().flatten().as_ref() == Some(&readers) {
        return;
    }
    let lost = |p: &str| !p.is_empty() && !vector_core::vcache::readable(std::path::Path::new(p));
    let stale: Vec<(u16, bool, bool)> = state
        .profiles
        .iter()
        .map(|p| (p.id, lost(&p.avatar_cached()), lost(&p.banner_cached())))
        .filter(|(_, avatar, banner)| *avatar || *banner)
        .collect();
    let mut kept = true;
    for &(id, avatar, banner) in &stale {
        if let Some(p) = state.get_profile_mut_by_id(id) {
            if avatar {
                p.set_avatar_cached("");
            }
            if banner {
                p.set_banner_cached("");
            }
        }
        if let Some(slim) = state.serialize_profile(id) {
            kept &= db::profiles::set_profile(&slim).is_ok();
        }
    }
    if !stale.is_empty() {
        vector_core::log_net_info!("[Images] {} profiles' cached pictures no longer open", stale.len()); // i18n-exempt: log line
    }
    if kept {
        let _ = db::set_sql_setting(ROW.to_string(), readers);
    }
}

/// Fetch again what failed: the pictures' route has changed.
pub async fn retry_failed() {
    vector_core::db::scoped(async {
        forget_unavailable();
        cache_all_profile_images().await;
    })
    .await;
}

/// Every profile whose pictures have no local copy yet.
pub async fn cache_all_profile_images() {
    let pending: Vec<(String, String, String)> = {
        let state = STATE.lock().await;
        state
            .profiles
            .iter()
            .filter(|p| {
                (!p.avatar().is_empty() && !p.has_avatar_cached())
                    || (!p.banner().is_empty() && !p.has_banner_cached())
            })
            .filter_map(|p| {
                Some((
                    state.interner.resolve(p.id)?.to_string(),
                    p.avatar().to_string(),
                    p.banner().to_string(),
                ))
            })
            .collect()
    };
    // Downloads are capped by `DOWNLOADS`; this only keeps one slow host from holding up the rest.
    use futures::StreamExt;
    futures::stream::iter(pending)
        .for_each_concurrent(6, |(npub, avatar, banner)| async move { cache_profile_images(&npub, &avatar, &banner).await })
        .await;
}

/// Keep bytes we already hold (our own upload) under `url`, so it shows without a download.
pub fn precache(url: &str, bytes: &[u8], banner: bool) {
    precache_as(url, bytes, if banner { Kind::Banner } else { Kind::Avatar });
}

/// An emoji or pack logo we just uploaded.
pub fn precache_emoji(url: &str, bytes: &[u8], icon: bool) {
    precache_as(url, bytes, if icon { Kind::PackIcon } else { Kind::Emoji });
}

fn precache_as(url: &str, bytes: &[u8], kind: Kind) {
    if cached(url, kind).is_some() {
        return;
    }
    let (Some(ext), Some(dir)) = (sniff(bytes), cache_dir(kind)) else {
        return;
    };
    let rendered;
    let (bytes, ext) = if ext == "svg" {
        let Ok(png) = vector_core::svg::rasterize_png(bytes, kind.svg_dim()) else {
            return;
        };
        rendered = png;
        (&rendered[..], "png")
    } else {
        (bytes, ext)
    };
    let path = dir.join(format!("{}.{ext}", cache_key(url)));
    #[cfg(not(target_family = "wasm"))]
    let _ = vector_core::vcache::write(&path, bytes);
    #[cfg(target_family = "wasm")]
    {
        let bytes = bytes.to_vec();
        // spawn-detached: writes bytes in hand to the shared picture cache, keyed by URL.
        vector_core::rt::spawn(async move {
            let _ = store::put(&path, &bytes).await;
        });
    }
}

/// A community's logo or banner: downloaded, decrypted and checked against its committed hash.
pub async fn community_image(
    image: &vector_core::community::CommunityImage,
    banner: bool,
) -> Result<String, String> {
    let kind = if banner { Kind::Banner } else { Kind::Avatar };
    if let Some(path) = cached(&image.url, kind) {
        return Ok(path);
    }
    let _permit = DOWNLOADS.acquire().await.map_err(|e| e.to_string())?;
    vector_core::net::validate_url_not_private(&image.url)?;
    // Other clients upload banner crops uncompressed.
    let encrypted = fetch(
        &image.url,
        if banner { 16 * 1024 * 1024 } else { MAX_BYTES },
    )
    .await?;
    let plain = vector_core::crypto::decrypt_data_owned(encrypted, &image.key, &image.nonce)?;
    if !vector_core::crypto::sha256_hex(&plain).eq_ignore_ascii_case(&image.hash) {
        return Err(INTEGRITY.into());
    }
    if vector_core::svg::looks_like_svg(&plain) {
        return Err(vector_core::community::SVG_REFUSED.into());
    }
    let ext = sniff(&plain)
        .filter(|e| *e != "svg")
        .ok_or(INVALID)?;
    let path = cache_dir(kind)
        .ok_or(NO_CACHE)?
        .join(format!("{}.{ext}", cache_key(&image.url)));
    put(&path, &plain).await?;
    Ok(path.to_string_lossy().into_owned())
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::*;

    #[test]
    fn a_forgotten_failure_is_fetched_again() {
        crate::bakes::test_data_dir();
        let npub = format!("npub1{}", "p".repeat(58));
        db::set_current_account(npub.clone()).unwrap();
        db::init_database(&npub).unwrap();

        let url = "https://example.com/refused.png";
        remember_unavailable(url, Kind::Emoji, "HTTP 403 Forbidden");
        assert!(unavailable(url, Kind::Emoji).is_some());
        forget_unavailable();
        assert!(unavailable(url, Kind::Emoji).is_none());
    }

    #[test]
    fn a_picture_the_cache_key_cannot_open_is_forgotten_and_one_it_can_is_kept() {
        crate::bakes::test_data_dir();
        let npub = format!("npub1{}", "q".repeat(58));
        db::set_current_account(npub.clone()).unwrap();
        db::init_database(&npub).unwrap();

        let dir = cache_dir(Kind::Avatar).unwrap();
        let (kept, lost) = (dir.join("kept.png"), dir.join("lost.png"));
        vector_core::vcache::write(&kept, b"picture").unwrap();
        // Sealed under a key this install doesn't have.
        let mut foreign = vector_core::vcache::seal(b"picture").unwrap();
        foreign[4] ^= 0xff;
        std::fs::write(&lost, foreign).unwrap();

        let mut state = vector_core::state::ChatState::new();
        for (who, path) in [("a", &kept), ("b", &lost)] {
            let mut p = vector_core::Profile::new();
            p.set_avatar_cached(&path.to_string_lossy());
            state.insert_or_replace_profile(who, p);
        }
        drop_unreadable(&mut state);
        assert!(state.get_profile("a").unwrap().has_avatar_cached());
        assert!(!state.get_profile("b").unwrap().has_avatar_cached());
        assert_eq!(db::get_sql_setting("vcache_readers".to_string()).unwrap(), vector_core::vcache::readers());
    }
}

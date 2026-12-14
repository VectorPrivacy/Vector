//! Pictures linked in messages (`cache_url_image`): fetched through the privacy egress, held in
//! memory like an attachment unless the account keeps media, and then kept only sealed.

use std::path::PathBuf;
use std::sync::LazyLock;

use serde_json::json;

const MAX_BYTES: usize = 1024 * 1024 * 1024;
static DOWNLOADS: LazyLock<tokio::sync::Semaphore> =
    LazyLock::new(|| tokio::sync::Semaphore::new(4));

/// The format the bytes are, judged by them alone; "mp4" is a GIFverse clip (`clip`).
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    crate::formats::sniff(bytes).or_else(|| clip(bytes).then_some("mp4"))
}

pub(crate) const GIFVERSE: &str = "https://gifverse.net/media/";
/// GIFverse's own encodes of an `original.gif`, smallest first: at a GIF's size AV1 costs no
/// more CPU than H.264, even in software.
pub(crate) const CLIP_VARIANTS: [&str; 2] = ["video.av1", "video.mp4"];

/// ISO base media with a movie box: what the service's clips are.
pub fn clip(bytes: &[u8]) -> bool {
    use crate::heif::Boxes;
    let Some(([b'f', b't', b'y', b'p'], body)) = Boxes(bytes).next() else { return false };
    body.len() >= 4
        && [b"isom", b"iso2", b"mp41", b"mp42"].iter().any(|b| &body[..4] == &b[..])
        && Boxes(bytes).any(|(k, _)| &k == b"moov")
}

/// The id of a GIFverse `original.gif` link, which has smaller encodes of the same animation.
pub(crate) fn gifverse_id(url: &str) -> Option<&str> {
    let id = url.strip_prefix(GIFVERSE)?.strip_suffix("/original.gif")?;
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')).then_some(id)
}

fn cache_dir() -> Option<PathBuf> {
    let dir = vector_core::db::get_app_data_dir()
        .ok()?
        .join("cache")
        .join("inline_images");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

fn cache_stem(url: &str) -> String {
    vector_core::crypto::sha256_hex(url.as_bytes())[..32].to_string()
}

fn kept(url: &str) -> Option<PathBuf> {
    let (dir, stem) = (cache_dir()?, cache_stem(url));
    ["mp4"]
        .iter()
        .chain(crate::formats::SNIFFED)
        .map(|e| dir.join(format!("{stem}.{e}")))
        .find(|p| vector_core::vcache::readable(p))
}

fn progress(url: &str, pct: i64) {
    vector_core::emit_event(
        "inline_image_progress",
        &json!({ "url": url, "progress": pct }),
    );
}

async fn fetch(url: &str) -> Result<Vec<u8>, String> {
    fetch_for(url, url).await
}

/// `url`'s bytes, their progress reported against the link `shown` that asked.
async fn fetch_for(url: &str, shown: &str) -> Result<Vec<u8>, String> {
    let timeout = vector_core::net::tor_http_timeout(std::time::Duration::from_secs(10));
    let client = vector_core::net::build_http_client_with_options(
        Some(timeout),
        Some(vector_core::net::transfer_stall()),
        true,
    )?;
    let resp = vector_core::net::proxied_request(&client, reqwest::Method::GET, url)
        .await
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status())); // i18n-exempt: developer error
    }
    let total = resp.content_length().filter(|&n| n > 0);
    if total.is_some_and(|n| n as usize > MAX_BYTES) {
        return Err("too large".into()); // i18n-exempt: developer error
    }
    let mut body = Vec::with_capacity(total.unwrap_or(0).min(MAX_BYTES as u64) as usize);
    let mut last = -1;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = futures::StreamExt::next(&mut stream).await {
        let chunk = chunk.map_err(|e| e.to_string())?;
        if body.len() + chunk.len() > MAX_BYTES {
            return Err("too large".into()); // i18n-exempt: developer error
        }
        body.extend_from_slice(&chunk);
        if let Some(t) = total {
            let pct = (body.len() as u64 * 100 / t).min(100) as i64;
            if pct > last {
                last = pct;
                progress(shown, pct);
            }
        }
    }
    Ok(body)
}

/// [`image`] when this device already holds it: never a download.
pub async fn held_image(url: &str) -> Option<Vec<u8>> {
    if !url.to_ascii_lowercase().starts_with("https://") {
        return None;
    }
    let held = vector_core::media::url_key("inline-image", url);
    if vector_core::media::resident(&held)
        && let Some((bytes, _)) = vector_core::media::held_bytes(&held).await
    {
        return Some(bytes);
    }
    let path = kept(url)?;
    vector_core::rt::spawn_blocking(move || vector_core::vcache::read(&path).ok().map(|b| b.to_vec()))
        .await
        .ok()
        .flatten()
}

/// A GIFverse link's smaller encode that this build plays; `None` for any other link, or when
/// none is there to fetch or won't open, and the GIF itself is fetched.
#[cfg(feature = "video")]
async fn smaller(url: &str) -> Option<Vec<u8>> {
    let id = gifverse_id(url)?;
    for variant in CLIP_VARIANTS {
        let Ok(bytes) = fetch_for(&format!("{GIFVERSE}{id}/{variant}"), url).await else { continue };
        let bytes = std::sync::Arc::new(bytes);
        let held = bytes.clone();
        let opens = clip(&bytes)
            && vector_core::rt::spawn_blocking(move || crate::video::Sequence::open(held.to_vec()).is_some())
                .await
                .ok()?;
        if opens {
            return std::sync::Arc::try_unwrap(bytes).ok();
        }
    }
    None
}

#[cfg(not(feature = "video"))]
async fn smaller(_: &str) -> Option<Vec<u8>> {
    None
}

/// A GIFverse link's GIF itself, after its smaller encode failed to play: replaces that encode in the cache.
pub async fn original(url: String) -> Option<Vec<u8>> {
    gifverse_id(&url)?;
    let _permit = DOWNLOADS.acquire().await.ok()?;
    let bytes = fetch(&url).await.ok()?;
    (crate::formats::sniff(&bytes)? == "gif").then_some(())?;
    if cfg!(not(target_family = "wasm")) && vector_core::media::keep_media() {
        if let Some(dir) = cache_dir() {
            let stem = cache_stem(&url);
            let _ = std::fs::remove_file(dir.join(format!("{stem}.mp4")));
            let (path, keep) = (dir.join(format!("{stem}.gif")), bytes.clone());
            vector_core::rt::spawn_blocking(move || vector_core::vcache::write(&path, &keep)).await.ok();
        }
    } else {
        let _ = vector_core::media::ram::insert(vector_core::media::url_key("inline-image", &url), bytes.clone(), "image/gif");
    }
    Some(bytes)
}

/// The picture a message links to, as bytes ready to decode, or `None` when it isn't one.
pub async fn image(url: String) -> Option<Vec<u8>> {
    if !url.to_ascii_lowercase().starts_with("https://")
        || vector_core::net::validate_url_not_private(&url).is_err()
    {
        return None;
    }
    if let Some(bytes) = held_image(&url).await {
        return Some(bytes);
    }
    let held = vector_core::media::url_key("inline-image", &url);
    let _permit = DOWNLOADS.acquire().await.ok()?;
    let (bytes, mut ext) = match smaller(&url).await {
        Some(bytes) => (bytes, "mp4"),
        None => {
            let bytes = fetch(&url).await.ok()?;
            let ext = crate::formats::sniff(&bytes)?;
            (bytes, ext)
        }
    };
    // An SVG is kept as the pixels it draws.
    let bytes = if ext == "svg" {
        ext = "png";
        vector_core::rt::spawn_blocking(move || vector_core::svg::rasterize_png(&bytes, 2048))
            .await
            .ok()?
            .ok()?
    } else {
        bytes
    };
    // The browser's store is async OPFS, so its pictures stay in memory.
    if cfg!(not(target_family = "wasm")) && vector_core::media::keep_media() {
        let path = cache_dir()?.join(format!("{}.{ext}", cache_stem(&url)));
        vector_core::rt::spawn_blocking(move || {
            vector_core::vcache::write(&path, &bytes)
                .ok()
                .map(|_| bytes)
        })
        .await
        .ok()
        .flatten()
    } else {
        let mime = vector_core::crypto::mime_from_extension(ext);
        vector_core::media::ram::insert(held, bytes.clone(), mime).ok()?;
        Some(bytes)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn jpeg_xl_is_recognised_and_decoded() {
        let bytes = include_bytes!("../testdata/stripe.jxl");
        assert_eq!(super::sniff(bytes), Some("jxl"));
        assert_eq!(vector_core::crypto::mime_from_magic_bytes(bytes), "image/jxl");
        jxl_oxide::integration::register_image_decoding_hook();
        let (img, w, h) = crate::media::decode(bytes, "jxl", (1000, 1000)).expect("decodes");
        assert_eq!((w, h), (64, 48));
        let frame = img.as_bytes(0).expect("one frame");
        // BGRA: the stripe on row 10 is green, the rest red-pink.
        let px = |x: usize, y: usize| &frame[(y * 64 + x) * 4..][..4];
        assert_eq!(px(5, 10), [0, 255, 0, 255]);
        assert_eq!(px(5, 20), [90, 30, 200, 255]);
    }
}

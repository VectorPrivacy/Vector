//! The desktop client's outbound image processing, compiled from its own sources so a picture
//! leaves either client byte for byte alike.

#[path = "../shared/src/message/compression.rs"]
pub mod compression;

pub mod types {
    use std::sync::Arc;

    pub use vector_core::types::ImageMetadata;

    #[derive(Clone)]
    pub struct CachedCompressedImage {
        pub bytes: Arc<Vec<u8>>,
        pub extension: String,
        pub img_meta: Option<ImageMetadata>,
        pub original_size: u64,
        pub compressed_size: u64,
    }

    impl CachedCompressedImage {
        pub fn is_original_on_disk(&self) -> bool {
            self.bytes.is_empty() && self.original_size > 0
        }
    }

    /// The desktop's picker cache, read before a content URI: uri -> (bytes, extension, name,
    /// size, when cached). Pickers here hand over files, held here only while one compresses.
    #[cfg(target_os = "android")]
    #[allow(clippy::type_complexity)]
    pub static ANDROID_FILE_CACHE: std::sync::LazyLock<
        std::sync::Mutex<std::collections::HashMap<String, (Arc<Vec<u8>>, String, String, u64, web_time::Instant)>>,
    > = std::sync::LazyLock::new(Default::default);
}

#[cfg(target_os = "android")]
pub use vector_core::types::AttachmentFile;

#[cfg(target_os = "android")]
pub struct FileInfo {
    pub size: u64,
    pub name: String,
    pub extension: String,
}

#[path = "../shared/src/message/video_compression.rs"]
pub mod video_compression;

pub mod files {
    /// Encodes write here, inside the account's directory rather than the shared temp dir.
    pub(crate) fn private_temp_dir() -> std::path::PathBuf {
        let dir = vector_core::db::current_account_dir()
            .map(|d| d.join("outgoing").join("work"))
            .unwrap_or_else(|_| std::env::temp_dir());
        let _ = std::fs::create_dir_all(&dir);
        dir
    }
}

/// `video_quality`: `small`, `balanced` (the default), `high` or `original`.
pub fn video_quality() -> String {
    vector_core::db::settings::get_sql_setting(video_compression::QUALITY_SETTING.into())
        .ok()
        .flatten()
        .unwrap_or_else(|| "balanced".into())
}

/// `compressVideo`: an encoder, a preset that compresses, and a clip worth the wait.
pub fn offers_video_compression(ext: &str, size: u64) -> bool {
    video_compression::is_video_extension(ext)
        && size > 1024 * 1024
        && video_compression::available()
        && video_quality() != "original"
}

/// The share of `original` a compression saves, in whole percent.
pub fn savings_percent(c: &types::CachedCompressedImage) -> u32 {
    if c.original_size > 0 && c.compressed_size < c.original_size {
        ((c.original_size - c.compressed_size) * 100 / c.original_size) as u32
    } else {
        0
    }
}

/// A picked image compressed as a default send would: resized, stripped and re-encoded.
pub fn precompress(path: &std::path::Path) -> Result<types::CachedCompressedImage, String> {
    let _trim = crate::trim::OnDrop;
    let t = web_time::Instant::now();
    let _timed = Timed(t, "staged photo ready");
    if let Some(bytes) = crate::backend::pasted::get(path) {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        return compression::compress_bytes_internal(bytes, &ext, None).map(crate::jxl::outbound);
    }
    let key = path.to_string_lossy().into_owned();
    #[cfg(target_os = "android")]
    let _held = Held::new(&key)?;
    compression::compress_image_internal(&key).map(crate::jxl::outbound)
}

struct Timed(web_time::Instant, &'static str);

impl Drop for Timed {
    fn drop(&mut self) {
        vector_core::log_warn!("[send-time] {} {} ms", self.1, self.0.elapsed().as_millis());
    }
}

/// The desktop's Android path reads its picker cache before a content URI; a picked file here is
/// a path, so it sits in that cache while it compresses.
#[cfg(target_os = "android")]
struct Held(String);

#[cfg(target_os = "android")]
impl Held {
    fn new(key: &str) -> Result<Self, String> {
        // i18n-exempt: logged, never shown
        let bytes = std::fs::read(key).map_err(|e| format!("Failed to read file: {e}"))?;
        let path = std::path::Path::new(key);
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let size = bytes.len() as u64;
        types::ANDROID_FILE_CACHE
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(key.to_owned(), (std::sync::Arc::new(bytes), ext, name, size, web_time::Instant::now()));
        Ok(Self(key.to_owned()))
    }
}

#[cfg(target_os = "android")]
impl Drop for Held {
    fn drop(&mut self) {
        types::ANDROID_FILE_CACHE.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
    }
}

/// A stripped, compressed send's pixels: lossy JPEG XL for an opaque photo, else the desktop
/// client's choice (PNG for transparency and tiny pictures), which `jxl::outbound` packs after.
pub(crate) fn encode_photo(img: &::image::DynamicImage) -> Result<crate::shared::image::EncodedImage, String> {
    use crate::shared::image::{encode_decoded_auto, JPEG_QUALITY_STANDARD, SMALL_IMAGE_THRESHOLD};
    let (w, h) = (img.width(), img.height());
    if w >= SMALL_IMAGE_THRESHOLD || h >= SMALL_IMAGE_THRESHOLD {
        let opaque = match img {
            ::image::DynamicImage::ImageRgb8(_) => true,
            i if i.color().has_alpha() => !crate::util::has_alpha_transparency(i.to_rgba8().as_raw()),
            _ => true,
        };
        if opaque {
            let rgb = match img {
                ::image::DynamicImage::ImageRgb8(rgb) => std::borrow::Cow::Borrowed(rgb),
                i => std::borrow::Cow::Owned(i.to_rgb8()),
            };
            let t = web_time::Instant::now();
            let coded = crate::jxl::photo(rgb.as_raw(), w, h);
            vector_core::log_warn!("[send-time] encode {} ms, {w}x{h}, {} bytes", t.elapsed().as_millis(), coded.as_ref().map_or(0, Vec::len));
            if let Some(bytes) = coded {
                return Ok(crate::shared::image::EncodedImage { bytes, extension: "jxl" });
            }
        }
    }
    encode_decoded_auto(img, JPEG_QUALITY_STANDARD)
}

/// The desktop client's send processing, then this client's JPEG XL. Uncompressed, the picture
/// leaves in its own format: only compressing may change it.
pub fn process_image_for_send(
    bytes: std::sync::Arc<Vec<u8>>,
    extension: &str,
    compress: bool,
    keep_metadata: bool,
    precompressed: Option<types::CachedCompressedImage>,
) -> Result<types::CachedCompressedImage, String> {
    let _trim = crate::trim::OnDrop;
    let _timed = Timed(web_time::Instant::now(), "processing after Send");
    let out = compression::process_image_for_send(bytes, extension, compress, keep_metadata, precompressed)?;
    Ok(if compress { crate::jxl::outbound(out) } else { out })
}

#[cfg(test)]
mod send_format_tests {
    fn png() -> Vec<u8> {
        let img = image::RgbImage::from_fn(64, 48, |x, y| image::Rgb([(x * 4) as u8, (y * 5) as u8, 90]));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn an_uncompressed_picture_keeps_its_format() {
        let sent = super::process_image_for_send(std::sync::Arc::new(png()), "png", false, false, None).unwrap();
        assert_eq!(sent.extension, "png");
        assert_eq!(image::guess_format(&sent.bytes).unwrap(), image::ImageFormat::Png);
    }

    #[test]
    fn a_compressed_picture_leaves_as_jpeg_xl() {
        let sent = super::process_image_for_send(std::sync::Arc::new(png()), "png", true, false, None).unwrap();
        assert_eq!(sent.extension, "jxl");
    }
}

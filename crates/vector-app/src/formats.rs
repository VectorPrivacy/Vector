//! Which picture formats the client draws, which it re-encodes before sending, and what a file's
//! bytes say it is: the one list every screen asks.

/// Pictures the send pipeline decodes, shrinks and re-encodes (the image crate reads them).
pub const RECOMPRESSIBLE: &[&str] = &["png", "jpg", "jpeg", "gif", "webp", "jxl", "tiff", "tif", "ico", "bmp"];

/// Pictures drawn in place and sent as they are.
#[cfg(feature = "video")]
const SHOWN_ONLY: &[&str] = &["svg", "avif", "avifs", "heic", "heif", "heics", "heifs"];
#[cfg(not(feature = "video"))]
const SHOWN_ONLY: &[&str] = &["svg", "avif", "avifs"];

/// Every picture the client draws.
pub const PICTURES: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "jxl", "tiff", "tif", "ico", "bmp", "svg", "avif", "avifs", "heic", "heif", "heics",
    "heifs",
];

pub fn recompressible(ext: &str) -> bool {
    RECOMPRESSIBLE.contains(&ext)
}

/// A picture this build draws but sends untouched.
pub fn shown_only(ext: &str) -> bool {
    SHOWN_ONLY.contains(&ext)
}

/// A picture this build can draw.
pub fn drawn(ext: &str) -> bool {
    recompressible(ext) || shown_only(ext)
}

/// A picture any build draws (HEIC needs FFmpeg): what a message shows as a picture.
pub fn picture(ext: &str) -> bool {
    PICTURES.contains(&ext)
}

/// A picture that waits behind its blur rather than a file box.
pub fn blurred(ext: &str) -> bool {
    picture(ext) && !matches!(ext, "svg" | "bmp")
}

/// The picture format the bytes are, judged by them alone.
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    const SIGNATURES: &[(&[u8], &str)] = &[
        (&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A], "png"),
        (&[0xFF, 0xD8, 0xFF], "jpg"),
        (&[0xFF, 0x0A], "jxl"),
        (&[0x00, 0x00, 0x00, 0x0C, b'J', b'X', b'L', b' '], "jxl"),
        (b"GIF8", "gif"),
        (b"BM", "bmp"),
        (&[0x00, 0x00, 0x01, 0x00], "ico"),
        (b"II*\0", "tiff"), // i18n-exempt: magic bytes
        (b"MM\0*", "tiff"), // i18n-exempt: magic bytes
    ];
    if bytes.len() < 8 {
        return None;
    }
    if let Some((_, ext)) = SIGNATURES.iter().find(|(sig, _)| bytes.starts_with(sig)) {
        return Some(ext);
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("webp");
    }
    if crate::heif::sniff(bytes) {
        return Some(if crate::heif::is_avif(bytes) { "avif" } else { "heic" });
    }
    let head = &bytes[..bytes.len().min(512)];
    (head.windows(4).any(|w| w == b"<svg") || head.windows(5).any(|w| w == b"<?xml")).then_some("svg")
}

/// The extensions a cache file of a sniffed picture may carry.
pub const SNIFFED: &[&str] = &["png", "jpg", "jxl", "gif", "bmp", "ico", "tiff", "webp", "avif", "heic", "svg"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_list_agrees() {
        for e in RECOMPRESSIBLE.iter().chain(SHOWN_ONLY) {
            assert!(picture(e), "{e} is drawn but not a picture");
        }
        for e in PICTURES {
            assert_eq!(vector_core::crypto::mime_from_extension(e).split('/').next(), Some("image"), "{e}");
        }
        for e in SNIFFED {
            assert!(picture(e), "{e}");
        }
    }

    #[test]
    fn every_picture_is_drawn() {
        for e in PICTURES {
            let heif = matches!(*e, "heic" | "heif" | "heics" | "heifs");
            assert!(drawn(e) || (heif && cfg!(not(feature = "video"))), "{e} is a picture but never previewed");
        }
    }

    #[test]
    fn sniffs_the_fixtures() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/reference/media");
        for (file, ext) in [("photo.avif", "avif"), ("anim.avif", "avif"), ("photo.heic", "heic"), ("photo.png", "png")] {
            let bytes = std::fs::read(format!("{dir}/{file}")).unwrap();
            assert_eq!(sniff(&bytes), Some(ext), "{file}");
        }
    }
}

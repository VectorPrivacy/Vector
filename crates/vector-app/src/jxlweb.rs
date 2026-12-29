//! Vector Web does not encode JPEG XL yet: pictures leave as the desktop's compression made
//! them, which every client reads.

use crate::message::types::CachedCompressedImage;

pub fn lossless(_: &[u8], _: u32, _: u32, _: bool) -> Option<Vec<u8>> {
    None
}

pub fn photo(_: &[u8], _: u32, _: u32) -> Option<Vec<u8>> {
    None
}

pub fn with_exif(jxl: Vec<u8>, _: &[u8], _: &str) -> Vec<u8> {
    jxl
}

pub fn outbound(pc: CachedCompressedImage) -> CachedCompressedImage {
    pc
}

//! Vector Web has no JPEG XL encoder (libjxl is C, built only natively): pictures leave as the
//! desktop's compression made them, which every client reads.

use crate::message::types::CachedCompressedImage;

pub fn repack_jpeg(_: &[u8]) -> Option<Vec<u8>> {
    None
}

pub fn lossless(_: &[u8], _: u32, _: u32, _: bool) -> Option<Vec<u8>> {
    None
}

pub fn photo(_: &[u8], _: u32, _: u32) -> Option<Vec<u8>> {
    None
}

pub fn outbound(pc: CachedCompressedImage) -> CachedCompressedImage {
    pc
}

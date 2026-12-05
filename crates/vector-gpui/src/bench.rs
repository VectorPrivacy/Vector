//! Entry points for `benches/pictures.rs`.

/// A HEIF picture (HEIC or AVIF) no larger than `max`, as the client decodes it.
pub fn heif(bytes: &[u8], max: (u32, u32)) -> Option<(u32, u32)> {
    crate::heif::decode(bytes, max).map(|(img, _, _)| img.dimensions())
}

/// The primary item's coded AV1 unit, decoded alone with `threads` threads.
pub fn av1_primary(bytes: &[u8], threads: usize) -> Option<(usize, usize)> {
    let unit = crate::heif::primary_unit(bytes)?;
    let p = crate::av1::still(&unit, threads)?;
    Some((p.width(), p.height()))
}

/// Sends every picture the media engine can take to it (`Some(true)`), none, or lets each be weighed.
pub fn set_vt(force: Option<bool>) {
    crate::heif::VT_FORCE.set(force);
}

/// A picture fitted for a compressed send, as the send path holds it before encoding.
pub fn send_fit(bytes: &[u8]) -> Option<::image::DynamicImage> {
    crate::message::compression::fit_for_send(bytes).ok()
}

/// The fitted picture as a compressed send now leaves: `(bytes, extension)`.
pub fn send_encode(img: &::image::DynamicImage) -> Option<(usize, &'static str)> {
    crate::message::encode_photo(img).ok().map(|e| (e.bytes.len(), e.extension))
}

/// The fitted picture as JPEG q85, repacked losslessly as JPEG XL when smaller.
pub fn send_encode_jpeg_repack(img: &::image::DynamicImage) -> Option<(usize, &'static str)> {
    let e = crate::shared::image::encode_decoded_auto(img, crate::shared::image::JPEG_QUALITY_STANDARD).ok()?;
    if e.extension != "jpg" {
        return Some((e.bytes.len(), e.extension));
    }
    Some(match crate::jxl::repack_jpeg(&e.bytes).filter(|j| j.len() < e.bytes.len()) {
        Some(j) => (j.len(), "jxl"),
        None => (e.bytes.len(), "jpg"),
    })
}

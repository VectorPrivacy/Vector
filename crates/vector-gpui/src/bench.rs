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

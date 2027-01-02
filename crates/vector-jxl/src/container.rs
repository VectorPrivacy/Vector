//! The box file (ISO/IEC 18181-2) around a codestream, for the metadata it cannot hold.

/// The signature box and the file type box.
const HEAD: &[u8] = b"\0\0\0\x0cJXL \r\n\x87\n\0\0\0\x14ftypjxl \0\0\0\0jxl ";

fn boxed(out: &mut Vec<u8>, kind: &[u8; 4], parts: &[&[u8]]) {
    let size = 8 + parts.iter().map(|p| p.len()).sum::<usize>();
    // A size of one says the real one follows as 64 bits.
    match u32::try_from(size) {
        Ok(size) => {
            out.extend_from_slice(&size.to_be_bytes());
            out.extend_from_slice(kind);
        }
        Err(_) => {
            out.extend_from_slice(&1u32.to_be_bytes());
            out.extend_from_slice(kind);
            out.extend_from_slice(&(size as u64 + 8).to_be_bytes());
        }
    }
    for part in parts {
        out.extend_from_slice(part);
    }
}

/// `codestream` with `exif`, a TIFF-structured block, beside it. The picture's orientation is
/// the codestream's to say, not the block's.
pub fn with_exif(codestream: &[u8], exif: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEAD.len() + exif.len() + codestream.len() + 24);
    out.extend_from_slice(HEAD);
    // The block starts at the TIFF header: offset zero.
    boxed(&mut out, b"Exif", &[&[0; 4], exif]);
    boxed(&mut out, b"jxlc", &[codestream]);
    out
}

use std::io::{self, Read, Seek};

use crate::{be32, latin1, set, take, year, Id3Frames, Source, Tag, LIMIT};

pub(crate) struct Parsed {
    pub tag: Tag,
    pub frames: Id3Frames,
}

fn syncsafe(b: &[u8]) -> u32 {
    b.iter().take(4).fold(0, |n, &x| n << 7 | (x & 0x7F) as u32)
}

/// The ID3v2 tag at `pos` and where it ends.
pub(crate) fn read<R: Read + Seek>(src: &mut Source<R>, pos: u64) -> io::Result<Option<(Parsed, u64)>> {
    let h = src.at(pos, 10)?;
    if h.len() < 10 || &h[..3] != b"ID3" || !(2..=4).contains(&h[3]) || h[6..].iter().any(|b| b & 0x80 != 0) {
        return Ok(None);
    }
    let size = syncsafe(&h[6..10]) as u64;
    let footer = if h[3] == 4 && h[5] & 0x10 != 0 { 10 } else { 0 };
    let body = src.at(pos + 10, size)?;
    Ok(Some((parse(h[3], h[5], body), pos + 10 + size + footer)))
}

/// Undoes unsynchronisation: every `FF 00` was `FF`.
fn resync(data: &mut Vec<u8>) {
    let mut after_ff = false;
    data.retain(|&b| {
        let drop = after_ff && b == 0;
        after_ff = b == 0xFF;
        !drop
    });
}

/// A frame id, or the padding and damage that end a tag.
fn valid_id(id: &[u8]) -> bool {
    id.iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

fn parse(version: u8, flags: u8, mut body: Vec<u8>) -> Parsed {
    let mut out = Parsed { tag: Tag::default(), frames: Id3Frames { v24: version == 4, ..Default::default() } };
    // v2.4 unsynchronises frame by frame; earlier versions the whole tag.
    if flags & 0x80 != 0 && version < 4 {
        resync(&mut body);
    }
    let mut data = body.as_slice();
    if flags & 0x40 != 0 && version > 2 {
        let skip = data.get(..4).map_or(0, |b| if version == 4 { syncsafe(b) } else { be32(b).saturating_add(4) });
        data = data.get(skip as usize..).unwrap_or_default();
    }
    let head = if version == 2 { 6 } else { 10 };
    // Shared by every compressed frame, so many small bombs cost no more than one.
    let mut inflate = LIMIT;
    let mut date = None;
    let mut tyer = None;
    while data.len() >= head {
        let id: &[u8] = &data[..if version == 2 { 3 } else { 4 }];
        if !valid_id(id) {
            break;
        }
        let size = match version {
            2 => be32(&data[3..6]) as usize,
            3 => be32(&data[4..8]) as usize,
            _ => v24_size(data),
        };
        let format = if version == 2 { 0 } else { data[9] };
        data = &data[head..];
        let Some(raw) = take(&mut data, size) else { break };
        let Some(frame) = unpack(version, flags, format, raw, &mut inflate) else { continue };
        match id {
            b"TIT2" | b"TT2" => text_frame(&frame).into_iter().for_each(|v| set(&mut out.tag.title, v)),
            b"TPE1" | b"TP1" => text_frame(&frame).into_iter().for_each(|v| set(&mut out.tag.artist, v)),
            b"TALB" | b"TAL" => text_frame(&frame).into_iter().for_each(|v| set(&mut out.tag.album, v)),
            b"TDRC" => date = date.or_else(|| text_frame(&frame)),
            b"TYER" | b"TYE" => tyer = tyer.or_else(|| text_frame(&frame)),
            b"APIC" | b"PIC" if out.tag.cover.is_none() => out.tag.cover = picture(&frame, id == b"PIC"),
            b"USLT" | b"ULT" => out.tag.lyrics.extend(unsynced(&frame)),
            b"SYLT" | b"SLT" => out.frames.synced.extend(synced(&frame)),
            b"CHAP" => out.frames.chapters.push(frame.into_owned()),
            _ => {}
        }
    }
    out.tag.year = date.or(tyer).and_then(|d| year(&d));
    out
}

/// v2.4 sizes are syncsafe, but some taggers write them plain.
fn v24_size(data: &[u8]) -> usize {
    let raw = &data[4..8];
    let safe = syncsafe(raw) as usize;
    let plain = be32(raw) as usize;
    if raw.iter().any(|b| b & 0x80 != 0) {
        return plain;
    }
    let lands = |size: usize| match data.get(10 + size..) {
        Some(next) => next.len() < 10 || next[0] == 0 || valid_id(&next[..4]),
        None => false,
    };
    if safe != plain && !lands(safe) && lands(plain) {
        plain
    } else {
        safe
    }
}

/// A frame's payload with its per-frame coding undone. None for what cannot be read.
fn unpack<'a>(version: u8, tag_flags: u8, format: u8, mut raw: &'a [u8], inflate: &mut u64) -> Option<std::borrow::Cow<'a, [u8]>> {
    let (compressed, encrypted, grouped, unsynced, sized) = match version {
        3 => (format & 0x80 != 0, format & 0x40 != 0, format & 0x20 != 0, false, format & 0x80 != 0),
        4 => (
            format & 0x08 != 0,
            format & 0x04 != 0,
            format & 0x40 != 0,
            format & 0x02 != 0 || tag_flags & 0x80 != 0,
            format & 0x01 != 0,
        ),
        _ => (false, false, false, false, false),
    };
    if encrypted {
        return None;
    }
    // v2.3 puts the decompressed size before the group byte, v2.4 after it.
    if version == 3 && sized {
        take(&mut raw, 4)?;
    }
    if grouped {
        take(&mut raw, 1)?;
    }
    if version == 4 && sized {
        take(&mut raw, 4)?;
    }
    let mut out = std::borrow::Cow::Borrowed(raw);
    if unsynced {
        resync(out.to_mut());
    }
    if compressed {
        let mut plain = Vec::new();
        flate2::read::ZlibDecoder::new(&out[..]).take(*inflate).read_to_end(&mut plain).ok()?;
        *inflate -= plain.len() as u64;
        out = plain.into();
    }
    Some(out)
}

/// Splits one string off the front, at its terminator: two zero bytes in the UTF-16 codings.
fn string<'a>(enc: u8, data: &mut &'a [u8]) -> &'a [u8] {
    let wide = enc == 1 || enc == 2;
    let step = if wide { 2 } else { 1 };
    let end = data.chunks_exact(step).position(|c| c.iter().all(|&b| b == 0)).map(|i| i * step);
    match end {
        Some(end) => {
            let head = &data[..end];
            *data = &data[end + step..];
            head
        }
        None => std::mem::take(data),
    }
}

/// `big` carries the byte order on to later strings that have no mark of their own.
fn decode(enc: u8, b: &[u8], big: &mut bool) -> String {
    match enc {
        1 | 2 => {
            let b = match b {
                [0xFE, 0xFF, rest @ ..] => {
                    *big = true;
                    rest
                }
                [0xFF, 0xFE, rest @ ..] => {
                    *big = false;
                    rest
                }
                rest => rest,
            };
            let units = b.chunks_exact(2).map(|c| if *big { u16::from_be_bytes([c[0], c[1]]) } else { u16::from_le_bytes([c[0], c[1]]) });
            char::decode_utf16(units).map(|c| c.unwrap_or('\u{FFFD}')).collect()
        }
        3 => String::from_utf8_lossy(b).into_owned(),
        _ => latin1(b),
    }
}

/// A text frame's first value.
fn text_frame(frame: &[u8]) -> Option<String> {
    let (&enc, mut rest) = frame.split_first()?;
    let value = decode(enc, string(enc, &mut rest), &mut (enc == 2));
    (!value.is_empty()).then_some(value)
}

fn picture(frame: &[u8], v22: bool) -> Option<Vec<u8>> {
    let (&enc, mut rest) = frame.split_first()?;
    if v22 {
        take(&mut rest, 3)?;
    } else {
        string(0, &mut rest);
    }
    take(&mut rest, 1)?;
    string(enc, &mut rest);
    (!rest.is_empty()).then(|| rest.to_vec())
}

fn unsynced(frame: &[u8]) -> Option<String> {
    let (&enc, mut rest) = frame.split_first()?;
    take(&mut rest, 3)?;
    let mut big = enc == 2;
    decode(enc, string(enc, &mut rest), &mut big);
    let value = decode(enc, string(enc, &mut rest), &mut big);
    (!value.is_empty()).then_some(value)
}

/// SYLT's stamped strings, when the stamps are milliseconds.
fn synced(frame: &[u8]) -> Option<Vec<(u32, String)>> {
    let (&enc, mut rest) = frame.split_first()?;
    take(&mut rest, 3)?;
    let stamp = take(&mut rest, 2)?[0];
    if stamp != 2 {
        return None;
    }
    let mut big = enc == 2;
    decode(enc, string(enc, &mut rest), &mut big);
    let mut entries = Vec::new();
    while !rest.is_empty() {
        let value = decode(enc, string(enc, &mut rest), &mut big);
        let Some(at) = take(&mut rest, 4) else { break };
        entries.push((be32(at), value));
    }
    Some(entries)
}

/// The 128 bytes at the end.
pub(crate) fn read_v1<R: Read + Seek>(src: &mut Source<R>) -> io::Result<Option<Tag>> {
    if src.len < 128 {
        return Ok(None);
    }
    let t = src.at(src.len - 128, 128)?;
    if &t[..3] != b"TAG" {
        return Ok(None);
    }
    let field = |b: &[u8]| {
        let b = &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())];
        let s = latin1(b).trim_end().to_owned();
        (!s.is_empty()).then_some(s)
    };
    Ok(Some(Tag {
        title: field(&t[3..33]),
        artist: field(&t[33..63]),
        album: field(&t[63..93]),
        year: field(&t[93..97]).and_then(|y| year(&y)),
        ..Default::default()
    }))
}

use std::io::{self, Read, Seek};

use crate::{be32, set, take, year, Source, Tag};

/// The atom at the front of `data`: its name and payload.
fn atom<'a>(data: &mut &'a [u8]) -> Option<([u8; 4], &'a [u8])> {
    let head = take(data, 8)?;
    let name = head[4..8].try_into().ok()?;
    let size = match be32(head) {
        0 => data.len() as u64 + 8,
        1 => {
            let wide = take(data, 8)?;
            u64::from_be_bytes(wide.try_into().ok()?).checked_sub(8)?
        }
        n => n as u64,
    };
    let body = usize::try_from(size.checked_sub(8)?).ok()?;
    Some((name, take(data, body.min(data.len()))?))
}

fn child<'a>(mut data: &'a [u8], name: &[u8; 4]) -> Option<&'a [u8]> {
    while let Some((n, body)) = atom(&mut data) {
        if &n == name {
            return Some(body);
        }
    }
    None
}

/// `moov/udta/meta/ilst`. The media data is stepped over, never read.
pub(crate) fn read<R: Read + Seek>(src: &mut Source<R>, mut pos: u64) -> io::Result<Option<Tag>> {
    for _ in 0..crate::WALK {
        if pos >= src.len {
            break;
        }
        let head = src.at(pos, 16)?;
        if head.len() < 8 {
            break;
        }
        let (mut size, header) = match be32(&head) {
            0 => (src.len - pos, 8),
            1 => (head.get(8..16).map_or(0, |b| u64::from_be_bytes(b.try_into().unwrap_or_default())), 16),
            n => (n as u64, 8),
        };
        size = size.min(src.len - pos);
        if size < header {
            break;
        }
        if &head[4..8] == b"moov" {
            let moov = src.at(pos + header, size - header)?;
            return Ok(ilst(&moov).map(items));
        }
        pos += size;
    }
    Ok(None)
}

fn ilst(moov: &[u8]) -> Option<&[u8]> {
    let meta = child(moov, b"udta").and_then(|u| child(u, b"meta")).or_else(|| child(moov, b"meta"))?;
    // ISO `meta` opens with four bytes of version and flags; QuickTime's does not.
    let meta = if meta.get(4..8) == Some(b"hdlr") { meta } else { meta.get(4..)? };
    child(meta, b"ilst")
}

fn items(mut list: &[u8]) -> Tag {
    let mut tag = Tag::default();
    while let Some((name, mut body)) = atom(&mut list) {
        while let Some((kind, data)) = atom(&mut body) {
            if &kind != b"data" || data.len() < 8 {
                continue;
            }
            let (coding, value) = (be32(data) & 0xFF_FFFF, &data[8..]);
            if &name == b"covr" {
                if tag.cover.is_none() && !value.is_empty() {
                    tag.cover = Some(value.to_vec());
                }
                continue;
            }
            let value = match coding {
                2 => String::from_utf16_lossy(&value.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>()),
                0 | 1 => String::from_utf8_lossy(value).into_owned(),
                _ => continue,
            };
            match &name {
                b"\xa9nam" => set(&mut tag.title, value),
                b"\xa9ART" => set(&mut tag.artist, value),
                b"\xa9alb" => set(&mut tag.album, value),
                b"\xa9day" => tag.year = tag.year.or_else(|| year(&value)),
                b"\xa9lyr" => tag.lyrics.push(value),
                _ => {}
            }
        }
    }
    tag
}

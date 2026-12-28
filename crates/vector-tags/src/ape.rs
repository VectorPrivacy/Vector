use std::io::{self, Read, Seek};

use crate::{le32, set, take, text, year, Source, Tag, LIMIT};

/// An APE tag whose footer ends at `end`.
pub(crate) fn read<R: Read + Seek>(src: &mut Source<R>, end: u64) -> io::Result<Option<Tag>> {
    let Some(footer_at) = end.checked_sub(32) else { return Ok(None) };
    let footer = src.at(footer_at, 32)?;
    if footer.len() < 32 || &footer[..8] != b"APETAGEX" {
        return Ok(None);
    }
    // The size counts the items and this footer.
    let size = le32(&footer[12..16]) as u64;
    if !(32..=LIMIT).contains(&size) || size > end {
        return Ok(None);
    }
    let body = src.at(end - size, size - 32)?;
    let mut data = body.as_slice();
    let mut tag = Tag::default();
    for _ in 0..le32(&footer[16..20]) {
        let Some(head) = take(&mut data, 8) else { break };
        let Some(nul) = data.iter().position(|&b| b == 0) else { break };
        let key = &data[..nul];
        data = &data[nul + 1..];
        let Some(value) = take(&mut data, le32(&head[..4]) as usize) else { break };
        let is = |name: &str| key.eq_ignore_ascii_case(name.as_bytes());
        if is("Title") {
            set(&mut tag.title, text(value));
        } else if is("Artist") {
            set(&mut tag.artist, text(value));
        } else if is("Album") {
            set(&mut tag.album, text(value));
        } else if is("Year") {
            tag.year = tag.year.or_else(|| year(&text(value)));
        } else if is("Lyrics") || is("UnsyncedLyrics") {
            tag.lyrics.push(text(value));
        } else if tag.cover.is_none() && key.len() >= 9 && key[..9].eq_ignore_ascii_case(b"Cover Art") {
            // A file name, a NUL, the picture.
            tag.cover = value.iter().position(|&b| b == 0).map(|n| value[n + 1..].to_vec());
        }
    }
    Ok(Some(tag))
}

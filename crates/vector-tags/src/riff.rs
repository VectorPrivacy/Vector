use std::io::{self, Read, Seek};

use crate::{id3, le32, set, take, text, year, Source, Tag};

/// A WAVE file's ID3 chunk and INFO list.
pub(crate) fn read<R: Read + Seek>(src: &mut Source<R>, start: u64) -> io::Result<(Option<id3::Parsed>, Option<Tag>)> {
    let mut pos = start + 12;
    let mut tagged = None;
    let mut info = None;
    for _ in 0..crate::WALK {
        if pos + 8 > src.len {
            break;
        }
        let head = src.at(pos, 8)?;
        let size = le32(&head[4..8]) as u64;
        pos += 8;
        match &head[..4] {
            b"id3 " | b"ID3 " if tagged.is_none() => tagged = id3::read(src, pos)?.map(|(t, _)| t),
            b"LIST" if src.at(pos, 4)? == b"INFO" => info = Some(list(&src.at(pos + 4, size.saturating_sub(4))?)),
            _ => {}
        }
        // Chunks are padded to even lengths.
        pos += size + (size & 1);
    }
    Ok((tagged, info))
}

fn list(mut data: &[u8]) -> Tag {
    let mut tag = Tag::default();
    while let Some(head) = take(&mut data, 8) {
        let size = le32(&head[4..8]) as usize;
        let present = size.min(data.len());
        let Some(value) = take(&mut data, present) else { break };
        take(&mut data, size & 1);
        match &head[..4] {
            b"INAM" => set(&mut tag.title, text(value)),
            b"IART" => set(&mut tag.artist, text(value)),
            b"IPRD" => set(&mut tag.album, text(value)),
            b"ICRD" => tag.year = tag.year.or_else(|| year(&text(value))),
            _ => {}
        }
    }
    tag
}

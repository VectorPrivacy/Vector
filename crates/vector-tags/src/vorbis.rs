use base64::Engine;

use crate::{be32, le32, set, take, year, Tag, Tags};

/// A comment block: the vendor, then `KEY=value` entries. `pictures` are the container's own,
/// which win over any a comment carries.
pub(crate) fn read(mut data: &[u8], pictures: Option<Vec<u8>>, out: &mut Tags) {
    let mut tag = Tag { cover: pictures, ..Default::default() };
    let mut date = None;
    let mut bare_year = None;
    let mut coverart = None;
    let mut unsynced = Vec::new();
    let skip = take(&mut data, 4).map_or(0, le32) as usize;
    take(&mut data, skip);
    let count = take(&mut data, 4).map_or(0, le32);
    for _ in 0..count {
        let Some(len) = take(&mut data, 4).map(le32) else { break };
        let Some(entry) = take(&mut data, len as usize) else { break };
        let Some(eq) = entry.iter().position(|&b| b == b'=') else { continue };
        let (key, value) = (&entry[..eq], &entry[eq + 1..]);
        let is = |name: &str| key.eq_ignore_ascii_case(name.as_bytes());
        if is("METADATA_BLOCK_PICTURE") {
            if tag.cover.is_none() {
                tag.cover = decode(value).and_then(|b| picture(&b));
            }
            continue;
        }
        if is("COVERART") {
            coverart = coverart.or_else(|| decode(value));
            continue;
        }
        let value = String::from_utf8_lossy(value).into_owned();
        if value.contains("TRACK") && value.contains("INDEX") {
            out.cue_sheets.push(value.clone());
        }
        if is("TITLE") {
            set(&mut tag.title, value);
        } else if is("ARTIST") {
            set(&mut tag.artist, value);
        } else if is("ALBUM") {
            set(&mut tag.album, value);
        } else if is("DATE") {
            date = date.or_else(|| year(&value));
        } else if is("YEAR") {
            bare_year = bare_year.or_else(|| year(&value));
        } else if is("LYRICS") {
            tag.lyrics.push(value);
        } else if is("UNSYNCEDLYRICS") {
            unsynced.push(value);
        }
    }
    tag.lyrics.append(&mut unsynced);
    tag.year = date.or(bare_year);
    tag.cover = tag.cover.or(coverart);
    out.tags.push(tag);
}

fn decode(value: &[u8]) -> Option<Vec<u8>> {
    base64::engine::general_purpose::STANDARD.decode(value).ok()
}

/// The data of a FLAC PICTURE block.
pub(crate) fn picture(mut data: &[u8]) -> Option<Vec<u8>> {
    take(&mut data, 4)?;
    for _ in 0..2 {
        let len = be32(take(&mut data, 4)?);
        take(&mut data, len as usize)?;
    }
    take(&mut data, 16)?;
    let len = be32(take(&mut data, 4)?);
    take(&mut data, len as usize).filter(|d| !d.is_empty()).map(<[u8]>::to_vec)
}

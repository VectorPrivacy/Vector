//! Reads what a player shows of an audio file and nothing else. The files come from anyone:
//! every length is checked against what is there, and only tag bytes are ever read.

use std::io::{self, Read, Seek, SeekFrom};

mod ape;
mod flac;
mod id3;
mod mp4;
mod ogg;
mod riff;
mod vorbis;

/// The most one tag, comment block or picture may hold.
const LIMIT: u64 = 32 << 20;
/// The most chunks, atoms or blocks walked, so a file of empty ones ends quickly.
const WALK: usize = 10_000;

#[derive(Debug, Default, PartialEq, Clone)]
pub struct Tag {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub year: Option<u16>,
    pub cover: Option<Vec<u8>>,
    /// Lyrics as text, which may itself be LRC.
    pub lyrics: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Id3Frames {
    /// SYLT with millisecond stamps, one list per frame.
    pub synced: Vec<Vec<(u32, String)>>,
    /// CHAP frame bodies.
    pub chapters: Vec<Vec<u8>>,
    pub v24: bool,
}

#[derive(Debug, Default)]
pub struct Tags {
    /// Every tag the file carries, the format's own kind first.
    pub tags: Vec<Tag>,
    /// The ID3v2 tag's timed frames, when the file has one.
    pub id3: Option<Id3Frames>,
    /// Vorbis comment values that hold a text cue sheet.
    pub cue_sheets: Vec<String>,
    /// Track starts of FLAC's binary CUESHEET, in ms.
    pub cue_points: Vec<u32>,
}

/// Err for a file that is none of the formats here.
pub fn read<R: Read + Seek>(mut file: R) -> io::Result<Tags> {
    let len = file.seek(SeekFrom::End(0))?;
    let mut src = Source { file, len };
    let mut out = Tags::default();

    // Any format may be led by an ID3v2 tag.
    let mut start = 0;
    let mut leading = None;
    for _ in 0..4 {
        let Some((tag, end)) = id3::read(&mut src, start)? else { break };
        leading.get_or_insert(tag);
        start = end;
    }

    let head = src.at(start, 12)?;
    match head.get(..4) {
        Some(b"fLaC") => flac::read(&mut src, start + 4, &mut out)?,
        Some(b"OggS") => ogg::read(&mut src, start, &mut out)?,
        Some(b"RIFF") if head.get(8..12) == Some(b"WAVE") => {
            let (id3, info) = riff::read(&mut src, start)?;
            if let Some(id3) = id3 {
                leading = Some(id3);
            }
            if let Some(id3) = leading.take() {
                out.push_id3(id3);
            }
            out.tags.extend(info);
        }
        _ if head.get(4..8) == Some(b"ftyp") => out.tags.extend(mp4::read(&mut src, start)?),
        // An MPEG or ADTS frame sync, unless a leading tag already said what this is.
        _ if leading.is_some() || matches!(head.get(..2), Some([0xFF, b]) if b & 0xE0 == 0xE0) => {
            if let Some(id3) = leading.take() {
                out.push_id3(id3);
            }
            let mut end = len;
            let v1 = id3::read_v1(&mut src)?;
            if v1.is_some() {
                end -= 128;
            }
            let ape = ape::read(&mut src, end)?;
            out.tags.extend(v1);
            out.tags.extend(ape);
        }
        _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "not an audio file with tags")),
    }
    if let Some(id3) = leading {
        out.push_id3(id3);
    }
    Ok(out)
}

impl Tags {
    fn push_id3(&mut self, id3: id3::Parsed) {
        self.tags.push(id3.tag);
        self.id3.get_or_insert(id3.frames);
    }
}

struct Source<R> {
    file: R,
    len: u64,
}

impl<R: Read + Seek> Source<R> {
    /// Up to `n` bytes at `pos`: fewer where the file ends.
    fn at(&mut self, pos: u64, n: u64) -> io::Result<Vec<u8>> {
        let n = n.min(self.len.saturating_sub(pos)).min(LIMIT);
        let mut buf = vec![0; n as usize];
        if n > 0 {
            self.file.seek(SeekFrom::Start(pos))?;
            self.file.read_exact(&mut buf)?;
        }
        Ok(buf)
    }
}

/// Takes the next `n` bytes, or nothing.
fn take<'a>(data: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (head, tail) = data.split_at_checked(n)?;
    *data = tail;
    Some(head)
}

fn be32(b: &[u8]) -> u32 {
    b.iter().take(4).fold(0, |n, &x| n << 8 | x as u32)
}

fn le32(b: &[u8]) -> u32 {
    b.iter().take(4).rev().fold(0, |n, &x| n << 8 | x as u32)
}

fn latin1(b: &[u8]) -> String {
    b.iter().map(|&c| c as char).collect()
}

/// UTF-8 where it is, Latin-1 where an old tagger wrote that.
fn text(b: &[u8]) -> String {
    let b = &b[..b.len() - b.iter().rev().take_while(|&&c| c == 0).count()];
    std::str::from_utf8(b).map_or_else(|_| latin1(b), str::to_owned)
}

/// The year a date string opens with.
fn year(date: &str) -> Option<u16> {
    let digits: String = date.trim_start().chars().take_while(char::is_ascii_digit).take(4).collect();
    digits.parse().ok()
}

fn set(slot: &mut Option<String>, value: String) {
    if slot.is_none() {
        *slot = Some(value);
    }
}

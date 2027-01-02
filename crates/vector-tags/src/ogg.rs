use std::io::{self, Read, Seek};

use crate::{le32, vorbis, Source, Tags, LIMIT};

/// The comment header of the first Vorbis, Opus, Speex or FLAC stream: its second packet.
pub(crate) fn read<R: Read + Seek>(src: &mut Source<R>, mut pos: u64, out: &mut Tags) -> io::Result<()> {
    let mut stream = None;
    let mut packet = Vec::new();
    let mut seen = 0;
    // A stream's headers sit in its first pages; this bounds a file that never ends them.
    for _ in 0..70_000 {
        let head = src.at(pos, 27)?;
        if head.len() < 27 || &head[..4] != b"OggS" {
            break;
        }
        let serial = le32(&head[14..18]);
        let table = src.at(pos + 27, head[26] as u64)?;
        let body = pos + 27 + table.len() as u64;
        let size: u64 = table.iter().map(|&n| n as u64).sum();
        pos = body + size;
        if stream.is_none() && head[5] & 0x02 != 0 {
            let magic = src.at(body, 8)?;
            stream = Codec::of(&magic).map(|c| (serial, c));
            if stream.is_some() {
                seen = 0;
            }
        }
        let Some((wanted, codec)) = stream else { continue };
        if serial != wanted {
            continue;
        }
        let data = src.at(body, size)?;
        let mut at = 0;
        for &n in &table {
            let segment = data.get(at..at + n as usize).unwrap_or_default();
            at += n as usize;
            if seen == 1 {
                if packet.len() + segment.len() > LIMIT as usize {
                    return Ok(());
                }
                packet.extend_from_slice(segment);
            }
            if n < 255 {
                if seen == 1 {
                    if let Some(comments) = codec.comments(&packet) {
                        vorbis::read(comments, None, out);
                    }
                    return Ok(());
                }
                seen += 1;
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Codec {
    Vorbis,
    Opus,
    Speex,
    Flac,
}

impl Codec {
    fn of(magic: &[u8]) -> Option<Self> {
        match magic {
            [1, b'v', b'o', b'r', b'b', b'i', b's', ..] => Some(Self::Vorbis),
            b"OpusHead" => Some(Self::Opus),
            b"Speex   " => Some(Self::Speex),
            [0x7F, b'F', b'L', b'A', b'C', ..] => Some(Self::Flac),
            _ => None,
        }
    }

    fn comments(self, packet: &[u8]) -> Option<&[u8]> {
        match self {
            Self::Vorbis => packet.strip_prefix(b"\x03vorbis"),
            Self::Opus => packet.strip_prefix(b"OpusTags"),
            Self::Speex => Some(packet),
            // A FLAC metadata block, header and all.
            Self::Flac => packet.get(4..).filter(|_| packet[0] & 0x7F == 4),
        }
    }
}

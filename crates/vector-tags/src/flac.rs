use std::io::{self, Read, Seek};

use crate::{be32, take, vorbis, Source, Tags};

/// The metadata blocks that follow the `fLaC` marker.
pub(crate) fn read<R: Read + Seek>(src: &mut Source<R>, mut pos: u64, out: &mut Tags) -> io::Result<()> {
    let mut rate = 0u64;
    let mut comments = None;
    let mut cover = None;
    let mut cues = Vec::new();
    for _ in 0..crate::WALK {
        let head = src.at(pos, 4)?;
        if head.len() < 4 {
            break;
        }
        let len = be32(&head[1..4]) as u64;
        pos += 4;
        match head[0] & 0x7F {
            0 => {
                let b = src.at(pos, len.min(34))?;
                rate = b.get(10..13).map_or(0, |b| (be32(b) >> 4) as u64);
            }
            4 => comments = Some(src.at(pos, len)?),
            5 => cues = cue_offsets(&src.at(pos, len)?),
            6 if cover.is_none() => cover = vorbis::picture(&src.at(pos, len)?),
            _ => {}
        }
        pos += len;
        if head[0] & 0x80 != 0 {
            break;
        }
    }
    match comments {
        Some(c) => vorbis::read(&c, cover, out),
        None if cover.is_some() => out.tags.push(crate::Tag { cover, ..Default::default() }),
        None => {}
    }
    if rate > 0 {
        out.cue_points = cues.iter().filter_map(|&at| u32::try_from(at.checked_mul(1000)? / rate).ok()).collect();
    }
    Ok(())
}

/// Each CUESHEET track's offset in samples, the lead-out left off.
fn cue_offsets(mut data: &[u8]) -> Vec<u64> {
    let mut out = Vec::new();
    let Some(head) = take(&mut data, 396) else { return out };
    for _ in 0..head[395] {
        let Some(track) = take(&mut data, 36) else { break };
        // Tracks 170 (CD) and 255 are the lead-out: the end of the disc, not a song.
        if !matches!(track[8], 170 | 255) {
            out.push(u64::from_be_bytes(track[..8].try_into().unwrap_or_default()));
        }
        if take(&mut data, track[35] as usize * 12).is_none() {
            break;
        }
    }
    out
}

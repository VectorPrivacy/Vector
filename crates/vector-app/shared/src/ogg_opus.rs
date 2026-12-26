//! Ogg Opus (RFC 7845) files, written from Opus packets and measured without decoding.
//!
//! No libopus in here: the packets come from libopus natively and WebCodecs in the browser.

/// Opus counts every granule in 48 kHz samples, whatever rate went in.
pub const GRANULE_RATE: u64 = 48_000;

const SERIAL: u32 = 0x5645_4354; // "VECT"
/// A page closes after about this much audio, so a reader can seek within a second.
const PAGE_PACKETS: usize = 50;

fn crc_table() -> &'static [u32; 256] {
    static TABLE: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut t = [0u32; 256];
        for (i, slot) in t.iter_mut().enumerate() {
            let mut r = (i as u32) << 24;
            for _ in 0..8 {
                r = if r & 0x8000_0000 != 0 { (r << 1) ^ 0x04c1_1db7 } else { r << 1 };
            }
            *slot = r;
        }
        t
    })
}

fn page(out: &mut Vec<u8>, kind: u8, granule: u64, seq: u32, packets: &[&[u8]]) {
    let start = out.len();
    out.extend_from_slice(b"OggS");
    out.push(0);
    out.push(kind);
    out.extend_from_slice(&granule.to_le_bytes());
    out.extend_from_slice(&SERIAL.to_le_bytes());
    out.extend_from_slice(&seq.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    let table_at = out.len();
    out.push(0);
    let mut segments = 0u8;
    for p in packets {
        let mut left = p.len();
        loop {
            let n = left.min(255);
            out.push(n as u8);
            segments += 1;
            left -= n;
            if n < 255 {
                break;
            }
        }
    }
    out[table_at] = segments;
    for p in packets {
        out.extend_from_slice(p);
    }
    let table = crc_table();
    let crc = out[start..].iter().fold(0u32, |c, &b| (c << 8) ^ table[((c >> 24) as u8 ^ b) as usize]);
    out[start + 22..start + 26].copy_from_slice(&crc.to_le_bytes());
}

/// One mono stream of equal-length packets: `frame_samples` input samples each at `input_rate`,
/// the first `pre_skip` (48 kHz) of what they decode to being the encoder's lead-in, and
/// `samples` (input rate) the length actually recorded, so the padded last frame is trimmed.
pub fn mux(packets: &[Vec<u8>], input_rate: u32, frame_samples: usize, pre_skip: u16, samples: usize) -> Vec<u8> {
    let per_frame = frame_samples as u64 * GRANULE_RATE / input_rate as u64;
    let mut out = Vec::with_capacity(packets.iter().map(|p| p.len() + 2).sum::<usize>() + 128);

    let mut head = Vec::with_capacity(19);
    head.extend_from_slice(b"OpusHead");
    head.push(1);
    head.push(1);
    head.extend_from_slice(&pre_skip.to_le_bytes());
    head.extend_from_slice(&input_rate.to_le_bytes());
    head.extend_from_slice(&0i16.to_le_bytes());
    head.push(0);
    page(&mut out, 0x02, 0, 0, &[&head]);

    let mut tags = Vec::with_capacity(24);
    tags.extend_from_slice(b"OpusTags");
    tags.extend_from_slice(&6u32.to_le_bytes());
    tags.extend_from_slice(b"Vector");
    tags.extend_from_slice(&0u32.to_le_bytes());
    page(&mut out, 0, 0, 1, &[&tags]);

    let total = pre_skip as u64 + samples as u64 * GRANULE_RATE / input_rate as u64;
    let mut seq = 2;
    let mut done = 0u64;
    let mut chunks = packets.chunks(PAGE_PACKETS).peekable();
    while let Some(chunk) = chunks.next() {
        done += chunk.len() as u64 * per_frame;
        let last = chunks.peek().is_none();
        let granule = if last { total } else { done };
        let refs: Vec<&[u8]> = chunk.iter().map(Vec::as_slice).collect();
        page(&mut out, if last { 0x04 } else { 0 }, granule, seq, &refs);
        seq += 1;
    }
    out
}

/// The playing time of an Ogg Opus file's bytes: its last page's granule less the pre-skip.
/// `head` is the file's start, `tail` its end (the last 64 KiB or the whole file).
pub fn duration_ms(head: &[u8], tail: &[u8]) -> Option<u64> {
    let open = head.get(28..)?;
    if !open.starts_with(b"OpusHead") {
        return None;
    }
    let pre_skip = u16::from_le_bytes(open.get(10..12)?.try_into().ok()?) as u64;
    let at = tail.windows(4).rposition(|w| w == b"OggS")?;
    let granule = u64::from_le_bytes(tail.get(at + 6..at + 14)?.try_into().ok()?);
    (granule != u64::MAX).then(|| granule.saturating_sub(pre_skip) * 1000 / GRANULE_RATE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_the_ogg_vector() {
        // "OggS" pages checksum with CRC-32 (poly 0x04c11db7, no reflection, init 0).
        let table = crc_table();
        let crc = b"123456789".iter().fold(0u32, |c, &b| (c << 8) ^ table[((c >> 24) as u8 ^ b) as usize]);
        assert_eq!(crc, 0x89a1_897f);
    }

    #[test]
    fn the_length_reads_back_without_decoding() {
        let packets: Vec<Vec<u8>> = (0..120).map(|i| vec![i as u8; 40]).collect();
        // 120 frames of 20 ms at 24 kHz, 100 samples shy of full.
        let file = mux(&packets, 24_000, 480, 312, 120 * 480 - 100);
        let ms = duration_ms(&file[..64], &file[file.len().saturating_sub(65_536)..]).unwrap();
        assert_eq!(ms, (120 * 960 - 200) as u64 * 1000 / 48_000);
    }
}

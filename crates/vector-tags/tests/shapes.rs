//! The ID3 shapes lofty's writer never makes, and damage from a stranger.

use std::io::{Cursor, Write};

fn syncsafe(n: usize) -> [u8; 4] {
    [(n >> 21) as u8 & 0x7F, (n >> 14) as u8 & 0x7F, (n >> 7) as u8 & 0x7F, n as u8 & 0x7F]
}

fn tag(version: u8, flags: u8, body: &[u8]) -> Vec<u8> {
    let mut t = vec![b'I', b'D', b'3', version, 0, flags];
    t.extend(syncsafe(body.len()));
    t.extend_from_slice(body);
    t
}

fn frame(id: &str, size: [u8; 4], format: u8, body: &[u8]) -> Vec<u8> {
    let mut f = id.as_bytes().to_vec();
    f.extend(size);
    f.extend([0, format]);
    f.extend_from_slice(body);
    f
}

fn v24(id: &str, body: &[u8]) -> Vec<u8> {
    frame(id, syncsafe(body.len()), 0, body)
}

fn title(bytes: &[u8]) -> Option<String> {
    vector_tags::read(Cursor::new(bytes)).unwrap().tags.remove(0).title
}

#[test]
fn version_2_2_reads() {
    let mut body = b"TT2\0\0\x05\0Song".to_vec();
    body.extend(b"PIC\0\0\x0A\0PNG\x03\0abcd");
    body.extend(b"TYE\0\0\x05\x001987");
    let got = vector_tags::read(Cursor::new(tag(2, 0, &body))).unwrap().tags.remove(0);
    assert_eq!((got.title.as_deref(), got.year, got.cover.as_deref()), (Some("Song"), Some(1987), Some(&b"abcd"[..])));
}

#[test]
fn unsynchronised_tags_read_whole() {
    let body = frame("TIT2", [0, 0, 0, 3], 0, b"\0\xFF\xE0");
    let mut coded = Vec::new();
    for &b in &body {
        coded.push(b);
        if b == 0xFF {
            coded.push(0);
        }
    }
    assert_eq!(title(&tag(3, 0x80, &coded)).as_deref(), Some("ÿà"));
    let framed = frame("TIT2", syncsafe(4), 0x02, b"\0\xFF\0\xE0");
    assert_eq!(title(&tag(4, 0, &framed)).as_deref(), Some("ÿà"));
}

#[test]
fn extended_headers_are_stepped_over() {
    let mut v3 = vec![0, 0, 0, 6, 0, 0, 0, 0, 0, 0];
    v3.extend(frame("TIT2", [0, 0, 0, 2], 0, b"\0a"));
    assert_eq!(title(&tag(3, 0x40, &v3)).as_deref(), Some("a"));
    let mut v4 = vec![0, 0, 0, 6, 1, 0];
    v4.extend(v24("TIT2", b"\x03b"));
    assert_eq!(title(&tag(4, 0x40, &v4)).as_deref(), Some("b"));
}

#[test]
fn a_plain_size_in_a_2_4_tag_is_understood() {
    // 200 bytes: written plain, its low byte has the high bit set; 256, it has not.
    for long in [200usize, 256] {
        let mut value = b"\x03".to_vec();
        value.resize(long, b'x');
        let mut body = frame("TIT2", (long as u32).to_be_bytes(), 0, &value);
        body.extend(v24("TALB", b"\x03after"));
        let got = vector_tags::read(Cursor::new(tag(4, 0, &body))).unwrap().tags.remove(0);
        assert_eq!((got.title.map(|t| t.len()), got.album.as_deref()), (Some(long - 1), Some("after")));
    }
}

#[test]
fn compressed_frames_inflate() {
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(b"\0Packed").unwrap();
    let mut value = 7u32.to_be_bytes().to_vec();
    value.extend(z.finish().unwrap());
    let body = frame("TIT2", (value.len() as u32).to_be_bytes(), 0x80, &value);
    assert_eq!(title(&tag(3, 0, &body)).as_deref(), Some("Packed"));
}

#[test]
fn synced_lyrics_keep_their_stamps_in_utf16() {
    let wide = |s: &str| -> Vec<u8> { [0xFF, 0xFE].into_iter().chain(s.encode_utf16().flat_map(u16::to_le_bytes)).chain([0, 0]).collect() };
    let mut body = b"\x01eng\x02\x01".to_vec();
    body.extend(wide(""));
    for (at, word) in [(0u32, "héllo"), (900, "曲")] {
        body.extend(wide(word));
        body.extend(at.to_be_bytes());
    }
    let id3 = vector_tags::read(Cursor::new(tag(4, 0, &v24("SYLT", &body)))).unwrap().id3.unwrap();
    assert_eq!(id3.synced, [vec![(0, "héllo".to_string()), (900, "曲".to_string())]]);
}

#[test]
fn a_flac_cuesheet_gives_track_starts() {
    let mut f = b"fLaC\0\0\0\x22".to_vec();
    f.extend([0x10, 0, 0x10, 0, 0, 0, 0, 0, 0, 0, 0x0A, 0xC4, 0x42, 0xF0, 0, 0, 0, 0]);
    f.extend([0; 16]);
    let mut sheet = vec![0u8; 395];
    sheet.push(3);
    for (samples, number) in [(0u64, 1u8), (441_000, 2), (882_000, 170)] {
        sheet.extend(samples.to_be_bytes());
        sheet.push(number);
        sheet.extend([0; 26]);
        sheet.push(1);
        sheet.extend([0; 12]);
    }
    f.push(0x85);
    f.extend(&(sheet.len() as u32).to_be_bytes()[1..]);
    f.extend(sheet);
    assert_eq!(vector_tags::read(Cursor::new(f)).unwrap().cue_points, [0, 10_000]);
}

/// `TAGS_DIR` adds real files as seeds; `TAGS_FUZZ` sets the rounds.
#[test]
fn no_damaged_file_panics() {
    let mut seeds: Vec<Vec<u8>> = vec![
        tag(4, 0, &[v24("TIT2", b"\x03t"), v24("APIC", b"\0image/png\0\x03\0data"), v24("SYLT", b"\x01eng\x02\x01\xFF\xFEa\0\0\0\0\0\0\x01")].concat()),
        tag(3, 0xC0, &frame("TIT2", [0, 0, 0, 9], 0xE0, b"\0\0\0\x05\x01abcd")),
        b"RIFF\x40\0\0\0WAVELIST\x10\0\0\0INFOINAM\x04\0\0\0abc\0".to_vec(),
        b"fLaC\x84\0\0\x14\0\0\0\0\x01\0\0\0\x08\0\0\0TITLE=ab".to_vec(),
        b"\0\0\0\x08ftyp\0\0\0\x34moov\0\0\0\x2Cmeta\0\0\0\0\0\0\0\x20ilst\0\0\0\x18\xA9nam\0\0\0\x10data\0\0\0\x01\0\0\0\0".to_vec(),
        b"\xFF\xFB\x90\x64APETAGEX\xD0\x07\0\0\x2B\0\0\0\x01\0\0\0\0\0\0\0".to_vec(),
    ];
    if let Ok(dir) = std::env::var("TAGS_DIR") {
        seeds.extend(std::fs::read_dir(dir).unwrap().map(|e| std::fs::read(e.unwrap().path()).unwrap()));
    }
    let rounds: usize = std::env::var("TAGS_FUZZ").ok().and_then(|v| v.parse().ok()).unwrap_or(20_000);
    let mut seed = 0x5851_f42d_4c95_7f2du64;
    let mut next = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n.max(1) as u64) as usize
    };
    for i in 0..rounds {
        let mut b = seeds[i % seeds.len()].clone();
        for _ in 0..1 + next(6) {
            // Half the damage lands in the headers, which is where the lengths are.
            let at = if next(2) == 0 { next(b.len().min(200)) } else { next(b.len()) };
            match next(6) {
                0 => b[at] = next(256) as u8,
                1 => b[at] = 0xFF,
                2 => b[at] = 0,
                3 => b.truncate(at.max(12)),
                4 => b[at..].iter_mut().take(4).for_each(|x| *x = 0xFF),
                _ => b[at] ^= 1 << next(8),
            }
        }
        let _ = vector_tags::read(Cursor::new(&b));
    }
}

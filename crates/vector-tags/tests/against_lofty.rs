//! lofty as the oracle: what it reads of a file, this reader reads too. `TAGS_DIR` adds real
//! files; each is also retagged by lofty's writer and compared again.

use std::path::{Path, PathBuf};

use lofty::config::WriteOptions;
use lofty::file::TaggedFileExt;
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::tag::{Accessor, ItemKey, Tag, TagExt, TagType};

fn oracle(path: &Path) -> Option<vector_tags::Tag> {
    let file = lofty::read_from_path(path).ok()?;
    let tag = file.primary_tag().or_else(|| file.first_tag());
    let mut lyrics = Vec::new();
    for tag in file.tags() {
        for key in [ItemKey::Lyrics, ItemKey::UnsyncLyrics] {
            lyrics.extend(tag.get_string(key).map(str::to_owned));
        }
    }
    lyrics.dedup();
    Some(vector_tags::Tag {
        title: tag.and_then(|t| t.title()).map(|s| s.into_owned()),
        artist: tag.and_then(|t| t.artist()).map(|s| s.into_owned()),
        album: tag.and_then(|t| t.album()).map(|s| s.into_owned()),
        year: tag.and_then(|t| t.date()).map(|d| d.year),
        cover: tag.and_then(|t| t.pictures().first()).map(|p| p.data().to_vec()),
        lyrics,
    })
}

fn ours(path: &Path) -> vector_tags::Tag {
    let tags = vector_tags::read(std::fs::File::open(path).unwrap()).unwrap();
    let mut lyrics: Vec<String> = tags.tags.iter().flat_map(|t| t.lyrics.clone()).collect();
    lyrics.dedup();
    let mut first = tags.tags.into_iter().next().unwrap_or_default();
    first.lyrics = lyrics;
    first
}

fn check(path: &Path, failed: &mut Vec<String>) {
    let Some(want) = oracle(path) else { return };
    let got = ours(path);
    if got != want {
        let brief = |t: &vector_tags::Tag| format!("{:?} {:?} {:?} {:?} cover {:?} lyrics {:?}", t.title, t.artist, t.album, t.year, t.cover.as_ref().map(Vec::len), t.lyrics);
        failed.push(format!("{}\n  lofty {}\n  ours  {}", path.display(), brief(&want), brief(&got)));
    }
}

fn wav() -> Vec<u8> {
    let data = [0u8; 2000];
    let mut w = b"RIFF".to_vec();
    w.extend((36 + data.len() as u32).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    for n in [1u16, 1] {
        w.extend(n.to_le_bytes());
    }
    w.extend(8000u32.to_le_bytes());
    w.extend(16000u32.to_le_bytes());
    for n in [2u16, 16] {
        w.extend(n.to_le_bytes());
    }
    w.extend(b"data");
    w.extend((data.len() as u32).to_le_bytes());
    w.extend(data);
    w
}

fn mp3() -> Vec<u8> {
    let mut frame = vec![0xFF, 0xFB, 0x90, 0x64];
    frame.resize(417, 0);
    frame.repeat(8)
}

fn flac() -> Vec<u8> {
    let mut f = b"fLaC\x80\x00\x00\x22".to_vec();
    f.extend([0x10, 0x00, 0x10, 0x00, 0, 0, 0, 0, 0, 0, 0x0A, 0xC4, 0x42, 0xF0, 0, 0, 0, 0]);
    f.extend([0; 16]);
    f
}

fn rich(kind: TagType) -> Tag {
    let mut tag = Tag::new(kind);
    tag.set_title("Tïtle 曲 🎵".into());
    tag.set_artist("An Artist".into());
    tag.set_album("An Album".into());
    tag.insert_text(ItemKey::RecordingDate, "1999-04-05".into());
    let lyrics = "[00:01.00]one\n[00:02.00]two";
    if !tag.insert_text(ItemKey::UnsyncLyrics, lyrics.into()) {
        tag.insert_text(ItemKey::Lyrics, lyrics.into());
    }
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend([0, 0, 0, 2, 0, 0, 0, 2, 8, 2, 0, 0, 0]);
    // Past 64 KiB, so an Ogg comment spans pages and an ID3 size needs every byte.
    png.extend((0..90_000u32).map(|i| if i % 7 == 0 { 0xFF } else { (i % 251) as u8 }));
    tag.push_picture(Picture::unchecked(png).pic_type(PictureType::CoverFront).mime_type(MimeType::Png).build());
    tag
}

#[test]
fn reads_what_lofty_reads() {
    let dir = std::env::temp_dir().join(format!("vector-tags-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut files: Vec<PathBuf> = Vec::new();
    for (name, bytes) in [("a.wav", wav()), ("a.mp3", mp3()), ("a.flac", flac())] {
        std::fs::write(dir.join(name), bytes).unwrap();
        files.push(dir.join(name));
    }
    if let Ok(real) = std::env::var("TAGS_DIR") {
        files.extend(std::fs::read_dir(real).unwrap().map(|e| e.unwrap().path()));
    }
    let mut failed = Vec::new();
    let mut compared = 0;
    for path in &files {
        check(path, &mut failed);
        compared += 1;
        let Ok(file) = lofty::read_from_path(path) else { continue };
        let ext = path.extension().unwrap().to_str().unwrap();
        for (i, kind) in [TagType::Id3v2, TagType::Id3v1, TagType::Ape, TagType::VorbisComments, TagType::Mp4Ilst, TagType::RiffInfo].into_iter().enumerate() {
            if !file.file_type().tag_support(kind).is_writable() {
                continue;
            }
            for v23 in [false, true] {
                if v23 && kind != TagType::Id3v2 {
                    continue;
                }
                let copy = dir.join(format!("w{compared}-{i}-{}.{ext}", v23 as u8));
                std::fs::copy(path, &copy).unwrap();
                if rich(kind).save_to_path(&copy, WriteOptions::new().use_id3v23(v23)).is_err() {
                    continue;
                }
                check(&copy, &mut failed);
                compared += 1;
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failed.is_empty(), "{} of {compared} differ\n{}", failed.len(), failed.join("\n"));
    eprintln!("{compared} files read alike");
}

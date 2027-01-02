use std::io::{Cursor, Read, Write};

use super::*;

fn archive(files: &[(&str, &[u8], Options)]) -> Vec<u8> {
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, body, options) in files {
        z.start_file(*name, *options).unwrap();
        z.write_all(body).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn open(bytes: &[u8]) -> Result<ZipArchive<Cursor<&[u8]>>> {
    ZipArchive::new(Cursor::new(bytes))
}

/// Every entry, read both ways, or the first refusal.
fn read_all(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    let mut zip = open(bytes)?;
    (0..zip.len())
        .map(|i| {
            let whole = zip.read(i, 16 << 20)?;
            let mut streamed = Vec::new();
            zip.by_index(i)?.read_to_end(&mut streamed)?;
            assert_eq!(whole, streamed);
            Ok((zip.entry(i).unwrap().name().to_string(), whole))
        })
        .collect()
}

fn sample() -> Vec<u8> {
    let long = b"mini apps ".repeat(40_000);
    archive(&[
        ("index.html", b"<html>", Options::stored()),
        ("js/app.js", &long, Options::deflated()),
        ("empty", b"", Options::deflated()),
        ("fotó ☀.txt", b"sun", Options::deflated().level(2)),
        ("big.bin", &long, Options::stored().large(true)),
    ])
}

/// The offset of the `nth` record with this signature.
fn record(bytes: &[u8], sig: u32, nth: usize) -> usize {
    bytes.windows(4).enumerate().filter(|(_, w)| *w == sig.to_le_bytes()).nth(nth).unwrap().0
}

#[test]
fn what_is_written_reads_back() {
    let files = read_all(&sample()).unwrap();
    let names: Vec<_> = files.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(names, ["index.html", "js/app.js", "empty", "fotó ☀.txt", "big.bin"]);
    assert_eq!(files[0].1, b"<html>");
    assert_eq!(files[1].1.len(), 400_000);
    assert_eq!(files[1].1, files[4].1);
    assert!(files[2].1.is_empty());
}

#[test]
fn a_small_buffer_streams_the_same_bytes() {
    let bytes = sample();
    let mut zip = open(&bytes).unwrap();
    let mut entry = zip.by_name("js/app.js").unwrap();
    let (mut out, mut chunk) = (Vec::new(), [0u8; 7]);
    loop {
        match entry.read(&mut chunk).unwrap() {
            0 => break,
            n => out.extend_from_slice(&chunk[..n]),
        }
    }
    assert_eq!(out, b"mini apps ".repeat(40_000));
}

#[test]
fn directories_and_prepended_bytes_are_understood() {
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    z.add_directory("art").unwrap();
    z.start_file("art/a", Options::deflated()).unwrap();
    z.write_all(b"a").unwrap();
    let mut bytes = b"#!/bin/sh\nexit\n".to_vec();
    bytes.extend(z.finish().unwrap().into_inner());
    let files = read_all(&bytes).unwrap();
    assert_eq!(files, [("art/".to_string(), vec![]), ("art/a".to_string(), b"a".to_vec())]);
    assert!(open(&bytes).unwrap().entry(0).unwrap().is_dir());
}

#[test]
fn more_entries_than_the_old_end_record_holds() {
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    z.start_file("first", Options::stored()).unwrap();
    for i in 0..70_000 {
        z.add_directory(i.to_string()).unwrap();
    }
    let bytes = z.finish().unwrap().into_inner();
    assert_eq!(open(&bytes).unwrap().len(), 70_001);
}

#[test]
fn the_cap_and_the_declared_size_both_bound_a_read() {
    let bomb = vec![0u8; 8 << 20];
    let mut bytes = archive(&[("bomb", &bomb, Options::deflated())]);
    assert!(matches!(open(&bytes).unwrap().read(0, 1 << 20), Err(Error::TooLarge)));
    // Lie about the size: the bytes that inflate still have to match it.
    let central = record(&bytes, CENTRAL_SIG, 0);
    bytes[central + 24..central + 28].copy_from_slice(&1000u32.to_le_bytes());
    let mut zip = open(&bytes).unwrap();
    assert!(zip.read(0, 1 << 20).is_err());
    assert!(zip.by_index(0).unwrap().read_to_end(&mut Vec::new()).is_err());
}

#[test]
fn a_damaged_entry_fails_its_checksum() {
    let mut bytes = archive(&[("a", b"hello", Options::stored())]);
    let at = bytes.windows(5).position(|w| w == b"hello").unwrap();
    bytes[at] = b'j';
    assert!(read_all(&bytes).is_err());
}

#[test]
fn a_local_header_naming_another_file_is_refused() {
    let mut bytes = archive(&[("safe.js", b"x", Options::stored())]);
    let local = record(&bytes, LOCAL_SIG, 0);
    bytes[local + 30..local + 37].copy_from_slice(b"evil.js");
    assert!(open(&bytes).unwrap().read(0, 10).is_err());
}

#[test]
fn entries_sharing_data_are_refused() {
    let mut bytes = archive(&[("a", b"same", Options::stored()), ("b", b"same", Options::stored())]);
    let second = record(&bytes, CENTRAL_SIG, 1);
    bytes[second + 42..second + 46].copy_from_slice(&0u32.to_le_bytes());
    assert!(matches!(open(&bytes), Err(Error::Invalid("entries overlap"))));
}

#[test]
fn encryption_and_other_methods_are_refused() {
    for (field, value) in [(8, FLAG_ENCRYPTED), (10, 14)] {
        let mut bytes = archive(&[("a", b"x", Options::stored())]);
        let central = record(&bytes, CENTRAL_SIG, 0);
        bytes[central + field..central + field + 2].copy_from_slice(&value.to_le_bytes());
        assert!(matches!(open(&bytes).unwrap().read(0, 10), Err(Error::Unsupported(_))));
    }
}

#[test]
fn a_name_that_is_not_utf8_reads_as_the_old_code_page() {
    let mut bytes = archive(&[("cafe", b"x", Options::stored())]);
    for at in [record(&bytes, LOCAL_SIG, 0) + 30, record(&bytes, CENTRAL_SIG, 0) + 46] {
        bytes[at + 3] = 0x82;
    }
    assert_eq!(read_all(&bytes).unwrap()[0].0, "café");
}

#[test]
fn damaged_archives_never_panic() {
    let good = archive(&[
        ("index.html", b"<html>", Options::stored()),
        ("a.js", b"abcabcabcabc", Options::deflated()),
    ]);
    for end in 0..good.len() {
        let _ = read_all(&good[..end]);
    }
    for at in 0..good.len() {
        for value in [0, 1, 0x7f, 0xff] {
            let mut bad = good.clone();
            bad[at] = value;
            let _ = read_all(&bad);
        }
    }
}

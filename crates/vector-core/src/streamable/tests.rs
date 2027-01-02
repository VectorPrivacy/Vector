use super::*;
use std::io::Cursor;

fn bx(typ: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut v = ((body.len() + 8) as u32).to_be_bytes().to_vec();
    v.extend_from_slice(typ);
    v.extend_from_slice(body);
    v
}

fn pattern(n: usize, seed: u8) -> Vec<u8> {
    (0..n).map(|i| (i as u32).wrapping_mul(2654435761).rotate_left(seed as u32) as u8 ^ seed).collect()
}

/// ftyp, mdat, then the index at the end (as a camera writes it), `secs` long, with chunk
/// offsets at every 100 KB of the data.
fn camera_mp4(data_len: usize, secs: u32) -> (Vec<u8>, Vec<u64>) {
    let ftyp = bx(b"ftyp", b"isom\0\0\x02\0isomiso2mp41");
    let data = pattern(data_len, 7);
    let mdat_at = ftyp.len() as u64;
    let offsets: Vec<u64> = (0..data_len as u64).step_by(100_000).map(|o| mdat_at + 8 + o).collect();
    let mut stco = vec![0u8; 4];
    stco.extend_from_slice(&(offsets.len() as u32).to_be_bytes());
    offsets.iter().for_each(|o| stco.extend_from_slice(&(*o as u32).to_be_bytes()));
    let mut mvhd = vec![0u8; 12];
    mvhd.extend_from_slice(&1000u32.to_be_bytes());
    mvhd.extend_from_slice(&(secs * 1000).to_be_bytes());
    mvhd.extend_from_slice(&[0u8; 80]);
    let mut tkhd = vec![0u8; 76];
    tkhd.extend_from_slice(&(1280u32 << 16).to_be_bytes());
    tkhd.extend_from_slice(&(720u32 << 16).to_be_bytes());
    let stbl = bx(b"stbl", &bx(b"stco", &stco));
    let minf = bx(b"minf", &stbl);
    let mdia = bx(b"mdia", &minf);
    let trak = bx(b"trak", &[bx(b"tkhd", &tkhd), mdia].concat());
    let moov = bx(b"moov", &[bx(b"mvhd", &mvhd), trak].concat());
    let file = [ftyp, bx(b"mdat", &data), moov].concat();
    (file, offsets)
}

fn top(file: &[u8]) -> Vec<([u8; 4], usize, usize)> {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos < file.len() {
        let size = u32::from_be_bytes(file[pos..pos + 4].try_into().unwrap()) as usize;
        out.push((file[pos + 4..pos + 8].try_into().unwrap(), pos, size));
        pos += size;
    }
    out
}

fn find(hay: &[u8], needle: &[u8]) -> usize {
    hay.windows(needle.len()).position(|w| w == needle).expect("present")
}

fn stco_of(file: &[u8]) -> Vec<u64> {
    let at = find(file, b"stco") + 4;
    let n = u32::from_be_bytes(file[at + 4..at + 8].try_into().unwrap()) as usize;
    (0..n).map(|i| u32::from_be_bytes(file[at + 8 + i * 4..at + 12 + i * 4].try_into().unwrap()) as u64).collect()
}

fn laid_out(src: &[u8]) -> (Vec<u8>, write::Prepared) {
    let mut out = Cursor::new(Vec::new());
    let p = prepare(&mut Cursor::new(src), &mut out, b"").unwrap().expect("streamable");
    (out.into_inner(), p)
}

fn sealed(plain: &[u8]) -> (Vec<u8>, crate::crypto::EncryptionParams) {
    let params = crate::crypto::generate_encryption_params();
    (crate::crypto::encrypt_data(plain, &params).unwrap(), params)
}

fn head_of(blob: &[u8], params: &crate::crypto::EncryptionParams, len: usize) -> Vec<u8> {
    let mut head = blob[..len].to_vec();
    decrypt_at_hex(&params.key, &params.nonce, 0, &mut head).unwrap();
    head
}

#[test]
fn chunk_size_grows_only_past_eight_thousand_chunks() {
    assert_eq!(chunk_log2(0), 18);
    assert_eq!(chunk_log2(2 << 30), 18);
    assert_eq!(chunk_log2((2 << 30) + 1), 19);
    assert_eq!(chunk_log2(8 << 30), 20);
    assert_eq!(chunk_log2(64 << 30), 23);
}

#[test]
fn an_mp4_gets_its_index_up_front_and_every_offset_still_lands_on_its_bytes() {
    let (src, old) = camera_mp4(1_500_000, 400);
    let (out, p) = laid_out(&src);
    let order: Vec<[u8; 4]> = top(&out).iter().map(|b| b.0).collect();
    assert_eq!(order, [*b"ftyp", *b"uuid", *b"moov", *b"mdat"]);
    let new = stco_of(&out);
    assert_eq!(new.len(), old.len());
    for (o, n) in old.iter().zip(&new) {
        assert_eq!(src[*o as usize..*o as usize + 64], out[*n as usize..*n as usize + 64]);
    }
    assert_eq!(p.len, out.len() as u64);
    assert_eq!((p.duration_ms, p.width, p.height), (Some(400_000), 1280, 720));
    let moov = top(&out)[2];
    let idx = Index::decode(&out[p.stream.offset as usize..p.stream.end() as usize]).unwrap();
    assert_eq!(idx.head_len, (moov.1 + moov.2) as u64);
    assert_eq!(idx.pt_len, out.len() as u64);
}

#[test]
fn the_hashes_cover_the_final_file_with_the_hash_array_zeroed() {
    let (src, _) = camera_mp4(900_000, 400);
    let (out, p) = laid_out(&src);
    let idx = Index::decode(&out[p.stream.offset as usize..p.stream.end() as usize]).unwrap();
    let zs = (p.stream.offset + Index::hashes_at(0)) as usize;
    let want = write::hash_whole(&out, idx.chunk_log2, zs..p.stream.end() as usize);
    assert_eq!(idx.hashes, want);
    assert_eq!(crate::crypto::sha256::digest(&out[p.stream.offset as usize..p.stream.end() as usize]), p.stream.root);
}

#[test]
fn a_sealed_blob_opens_chunk_by_chunk_at_any_point() {
    let (src, _) = camera_mp4(1_200_000, 400);
    let (plain, p) = laid_out(&src);
    let (blob, params) = sealed(&plain);
    let v = Verifier::from_head(&p.stream, &head_of(&blob, &params, p.stream.end() as usize), &params.key, &params.nonce).unwrap();
    // Out of order, as a seek reads them.
    let mut order: Vec<u64> = (0..v.index().chunks()).collect();
    order.reverse();
    for i in order {
        let (lo, hi) = v.span(i);
        let mut buf = blob[lo as usize..hi as usize].to_vec();
        v.open(i, &mut buf).unwrap();
        assert_eq!(buf, plain[lo as usize..hi as usize]);
    }
}

#[test]
fn a_flipped_byte_anywhere_is_caught() {
    let (src, _) = camera_mp4(1_200_000, 400);
    let (plain, p) = laid_out(&src);
    let (blob, params) = sealed(&plain);
    let head_len = p.stream.end() as usize;
    // In the index itself.
    let mut bad = blob.clone();
    bad[p.stream.offset as usize + 9] ^= 1;
    assert!(Verifier::from_head(&p.stream, &head_of(&bad, &params, head_len), &params.key, &params.nonce).is_err());
    // In the hash array: its own bytes are zeroed for the chunk hash, but the root covers them.
    let mut bad = blob.clone();
    bad[head_len - 3] ^= 1;
    assert!(Verifier::from_head(&p.stream, &head_of(&bad, &params, head_len), &params.key, &params.nonce).is_err());
    let v = Verifier::from_head(&p.stream, &head_of(&blob, &params, head_len), &params.key, &params.nonce).unwrap();
    for i in 0..v.index().chunks() {
        let (lo, hi) = v.span(i);
        let mut buf = blob[lo as usize..hi as usize].to_vec();
        let at = (i as usize * 7919) % buf.len();
        buf[at] ^= 0x20;
        assert!(v.open(i, &mut buf).is_err(), "chunk {i}");
        assert!(buf.iter().all(|&b| b == 0), "nothing usable left behind");
    }
}

#[test]
fn chunks_cannot_be_swapped() {
    let (src, _) = camera_mp4(1_200_000, 400);
    let (plain, p) = laid_out(&src);
    let (blob, params) = sealed(&plain);
    let v = Verifier::from_head(&p.stream, &head_of(&blob, &params, p.stream.end() as usize), &params.key, &params.nonce).unwrap();
    let (lo1, hi1) = v.span(1);
    let (lo2, _) = v.span(2);
    // Chunk 2's plaintext offered as chunk 1.
    let mut buf = blob[lo2 as usize..lo2 as usize + (hi1 - lo1) as usize].to_vec();
    decrypt_at_hex(&params.key, &params.nonce, lo2, &mut buf).unwrap();
    assert!(!v.check(1, &buf));
}

#[test]
fn the_wrong_root_is_refused() {
    let (src, _) = camera_mp4(900_000, 400);
    let (plain, mut p) = laid_out(&src);
    let (blob, params) = sealed(&plain);
    p.stream.root[0] ^= 1;
    assert!(Verifier::from_head(&p.stream, &head_of(&blob, &params, p.stream.end() as usize), &params.key, &params.nonce).is_err());
}

#[test]
fn laying_out_twice_replaces_the_index_rather_than_stacking_it() {
    let (src, _) = camera_mp4(900_000, 400);
    let (once, p1) = laid_out(&src);
    let (twice, p2) = laid_out(&once);
    assert_eq!(once.len(), twice.len());
    assert_eq!(once, twice);
    assert_eq!(p1, p2);
}

#[test]
fn short_clips_stay_as_they_are() {
    let (src, _) = camera_mp4(300_000, 20);
    let mut out = Cursor::new(Vec::new());
    assert!(prepare(&mut Cursor::new(&src), &mut out, b"").unwrap().is_none());
}

#[test]
fn fragmented_mp4_is_left_alone() {
    let (src, _) = camera_mp4(300_000, 400);
    let frag = [src, bx(b"moof", &[0u8; 16]), bx(b"mdat", &[1u8; 32])].concat();
    let mut out = Cursor::new(Vec::new());
    assert!(prepare(&mut Cursor::new(&frag), &mut out, b"").unwrap().is_none());
}

#[test]
fn a_poster_rides_in_the_index() {
    let (src, _) = camera_mp4(600_000, 400);
    let poster = pattern(20_000, 3);
    let mut out = Cursor::new(Vec::new());
    let p = prepare(&mut Cursor::new(&src), &mut out, &poster).unwrap().unwrap();
    let out = out.into_inner();
    let (blob, params) = sealed(&out);
    let v = Verifier::from_head(&p.stream, &head_of(&blob, &params, p.stream.end() as usize), &params.key, &params.nonce).unwrap();
    assert_eq!(v.index().poster, poster);
}

#[test]
fn an_mp3_carries_the_index_in_a_private_id3_frame() {
    let audio = pattern(9 << 20, 11);
    let mut src = vec![0xFF, 0xFB];
    src.extend_from_slice(&audio);
    let (out, p) = laid_out(&src);
    assert_eq!(&out[..3], b"ID3");
    let tag_len = 10 + write_syncsafe_read(&out[6..10]);
    assert_eq!(out[tag_len..], src[..]);
    let (blob, params) = sealed(&out);
    Verifier::from_head(&p.stream, &head_of(&blob, &params, tag_len), &params.key, &params.nonce).unwrap();
    // Existing frames survive, and a second pass swaps our frame rather than adding one.
    let (again, _) = laid_out(&out);
    assert_eq!(again, out);
}

#[test]
fn an_mp3_keeps_its_own_tags() {
    let title = [b"TIT2".as_slice(), &[0, 0, 0, 6, 0, 0], b"\x03Song\0"].concat();
    let mut src = b"ID3\x04\0\0".to_vec();
    src.extend_from_slice(&[0, 0, 0, title.len() as u8]);
    src.extend_from_slice(&title);
    src.extend_from_slice(&[0xFF, 0xFB]);
    src.extend_from_slice(&pattern(9 << 20, 5));
    let (out, _) = laid_out(&src);
    assert_eq!(&out[10..10 + title.len()], &title[..]);
    let tag_len = 10 + write_syncsafe_read(&out[6..10]);
    assert_eq!(out[tag_len..], src[10 + title.len()..]);
}

/// MPEG-1 Layer III frames at 128 kb/s, 44.1 kHz, stereo.
fn mp3_frames(n: usize, xing: bool) -> Vec<u8> {
    let frame = 144 * 128_000 / 44_100;
    let mut out = Vec::with_capacity(frame * n);
    for i in 0..n {
        let mut f = vec![0u8; frame];
        f[..4].copy_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
        if xing && i == 0 {
            f[36..40].copy_from_slice(b"Xing");
            f[43] = 1;
            f[44..48].copy_from_slice(&((n as u32) * 3).to_be_bytes());
        }
        out.extend_from_slice(&f);
    }
    out
}

#[test]
fn a_long_quiet_mp3_streams_by_its_length_not_its_size() {
    // 6 minutes at 128 kb/s is about 13,800 frames; a third as many bytes fakes a low rate.
    let cbr = mp3_frames(13_800, false);
    let mut out = Cursor::new(Vec::new());
    let p = prepare(&mut Cursor::new(&cbr), &mut out, b"").unwrap().expect("six minutes streams");
    assert!((359_000..=361_000).contains(&p.duration_ms.unwrap()), "{:?}", p.duration_ms);
    let vbr = mp3_frames(4_600, true);
    let mut out = Cursor::new(Vec::new());
    let p = prepare(&mut Cursor::new(&vbr), &mut out, b"").unwrap().expect("its Xing count says six minutes");
    assert!((359_000..=361_000).contains(&p.duration_ms.unwrap()), "{:?}", p.duration_ms);
    let short = mp3_frames(4_600, false);
    assert!(prepare(&mut Cursor::new(&short), &mut Cursor::new(Vec::new()), b"").unwrap().is_none());
}

fn write_syncsafe_read(b: &[u8]) -> usize {
    b.iter().fold(0usize, |a, &x| (a << 7) | (x & 0x7F) as usize)
}

fn flac_file(samples: u64, rate: u32, audio: &[u8]) -> Vec<u8> {
    let mut si = vec![0u8; 34];
    si[10] = (rate >> 12) as u8;
    si[11] = (rate >> 4) as u8;
    si[12] = ((rate & 0xF) << 4) as u8;
    si[13] = ((samples >> 32) & 0xF) as u8;
    si[14..18].copy_from_slice(&(samples as u32).to_be_bytes());
    let mut f = b"fLaC".to_vec();
    f.extend_from_slice(&[0x00, 0, 0, 34]);
    f.extend_from_slice(&si);
    f.extend_from_slice(&[0x81, 0, 0, 16]);
    f.extend_from_slice(&[0u8; 16]);
    f.extend_from_slice(audio);
    f
}

#[test]
fn a_flac_carries_the_index_in_an_application_block() {
    let audio = pattern(700_000, 9);
    let src = flac_file(44_100 * 600, 44_100, &audio);
    let (out, p) = laid_out(&src);
    assert_eq!(p.duration_ms, Some(600_000));
    assert_eq!(&out[..4], b"fLaC");
    // STREAMINFO, ours, then the padding block keeps the last flag.
    assert_eq!(out[4] & 0x7F, 0);
    let app = 4 + 4 + 34;
    assert_eq!(out[app], 2);
    assert_eq!(&out[app + 4..app + 8], b"VcSI");
    assert!(out.ends_with(&audio));
    let (blob, params) = sealed(&out);
    let idx = Verifier::from_head(&p.stream, &head_of(&blob, &params, out.len()), &params.key, &params.nonce).unwrap().index().clone();
    assert_eq!(idx.head_len as usize, out.len() - audio.len());
    let last_hdr = idx.head_len as usize - 20;
    assert_eq!(out[last_hdr], 0x81);
}

#[test]
fn a_wav_carries_the_index_in_its_own_chunk_before_the_data() {
    let data = pattern(600_000, 4);
    let mut fmt = vec![1, 0, 1, 0];
    fmt.extend_from_slice(&1000u32.to_le_bytes());
    fmt.extend_from_slice(&2000u32.to_le_bytes());
    fmt.extend_from_slice(&[2, 0, 16, 0]);
    let mut body = b"WAVE".to_vec();
    body.extend_from_slice(b"fmt ");
    body.extend_from_slice(&(fmt.len() as u32).to_le_bytes());
    body.extend_from_slice(&fmt);
    body.extend_from_slice(b"data");
    body.extend_from_slice(&(data.len() as u32).to_le_bytes());
    body.extend_from_slice(&data);
    let mut src = b"RIFF".to_vec();
    src.extend_from_slice(&(body.len() as u32).to_le_bytes());
    src.extend_from_slice(&body);
    let (out, p) = laid_out(&src);
    assert_eq!(p.duration_ms, Some(300_000));
    assert_eq!(u32::from_le_bytes(out[4..8].try_into().unwrap()) as usize, out.len() - 8);
    let data_at = find(&out, b"data");
    assert!(find(&out, b"vsix") < data_at);
    assert_eq!(out[data_at + 8..], data[..]);
    let idx = Index::decode(&out[p.stream.offset as usize..p.stream.end() as usize]).unwrap();
    assert_eq!(idx.head_len as usize, data_at + 8);
}

#[test]
fn the_stream_tag_round_trips_and_refuses_nonsense() {
    let r = StreamRef { root: [7u8; 32], offset: 40, len: 3000 };
    assert_eq!(StreamRef::from_tag_values(&r.to_tag_values()), Some(r));
    assert_eq!(StreamRef::from_compact(&r.to_compact()), Some(r));
    let mut v = r.to_tag_values();
    v[0] = "2".into();
    assert_eq!(StreamRef::from_tag_values(&v), None);
    assert_eq!(StreamRef::from_tag_values(&["1", "zz", "1", "2"]), None);
    let huge = StreamRef { len: 1 << 30, ..r };
    assert_eq!(StreamRef::from_tag_values(&huge.to_tag_values()), None);
}

#[test]
fn a_file_on_disk_lays_out_file_to_file() {
    let dir = tempfile::tempdir().unwrap();
    let (src, _) = camera_mp4(900_000, 400);
    let (a, b) = (dir.path().join("a.mp4"), dir.path().join("b.mp4"));
    std::fs::write(&a, &src).unwrap();
    let p = prepare_file(&a, &b, b"").unwrap().unwrap();
    let (mem, pm) = laid_out(&src);
    assert_eq!(std::fs::read(&b).unwrap(), mem);
    assert_eq!(p, pm);
    let tiny = dir.path().join("tiny.txt");
    std::fs::write(&tiny, b"hello").unwrap();
    assert!(prepare_file(&tiny, &b, b"").unwrap().is_none());
    assert!(!b.exists());
}

/// `STREAM_SRC=in.mp4 STREAM_DST=out.mp4 cargo test -p vector-core --lib lay_out_a_real_file -- --ignored`
#[test]
#[ignore]
fn lay_out_a_real_file() {
    let (src, dst) = (std::env::var("STREAM_SRC").unwrap(), std::env::var("STREAM_DST").unwrap());
    let t = web_time::Instant::now();
    let p = prepare_file(src.as_ref(), dst.as_ref(), b"").unwrap();
    println!("{p:?} in {:?}", t.elapsed());
}

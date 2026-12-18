//! Laying a file out with its index: the container's own slot for it, the player's header
//! first, every byte of picture and sound copied untouched.

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use super::{chunk_log2, worth_streaming, Index, StreamRef, HASH_LEN};
use crate::crypto::sha256::Sha256;

/// Ours among the `uuid` boxes an MP4 may carry.
const MP4_UUID: [u8; 16] = [0xa6, 0xca, 0x1b, 0xc3, 0x7d, 0x39, 0x45, 0x29, 0x96, 0x9c, 0x98, 0xd7, 0x39, 0x43, 0x1d, 0x58];
const ID3_OWNER: &[u8] = b"io.vectorapp.stream\0";
const FLAC_APP: &[u8; 4] = b"VcSI";
const RIFF_ID: &[u8; 4] = b"vsix";
/// An index past this is no MP4 a chat sends.
const MAX_MOOV: u64 = 256 << 20;

/// The kinds of file an index fits in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    Mp4,
    Mp3,
    Flac,
    Wav,
}

impl Container {
    pub fn sniff(head: &[u8]) -> Option<Self> {
        if head.len() >= 8 && &head[4..8] == b"ftyp" {
            Some(Container::Mp4)
        } else if head.starts_with(b"fLaC") {
            Some(Container::Flac)
        } else if head.len() >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WAVE" {
            Some(Container::Wav)
        } else if head.starts_with(b"ID3") || (head.len() >= 2 && head[0] == 0xFF && head[1] & 0xE0 == 0xE0) {
            Some(Container::Mp3)
        } else {
            None
        }
    }
}

/// A laid-out file: what it is now and where its index sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prepared {
    pub stream: StreamRef,
    pub len: u64,
    pub duration_ms: Option<u64>,
    pub width: u32,
    pub height: u32,
}

enum Piece {
    Bytes(Vec<u8>),
    Copy { from: u64, len: u64 },
    Index,
}

struct Layout {
    pieces: Vec<Piece>,
    /// Where the index payload starts in the new file.
    index_at: u64,
    head_len: u64,
    duration_ms: Option<u64>,
    width: u32,
    height: u32,
}

impl Layout {
    fn len(&self, payload: u64) -> u64 {
        self.pieces
            .iter()
            .map(|p| match p {
                Piece::Bytes(b) => b.len() as u64,
                Piece::Copy { len, .. } => *len,
                Piece::Index => payload,
            })
            .sum()
    }
}

fn io(e: std::io::Error) -> String {
    e.to_string()
}

fn read_at<R: Read + Seek>(src: &mut R, at: u64, buf: &mut [u8]) -> Result<(), String> {
    src.seek(SeekFrom::Start(at)).map_err(io)?;
    src.read_exact(buf).map_err(io)
}

fn read_vec<R: Read + Seek>(src: &mut R, at: u64, len: u64) -> Result<Vec<u8>, String> {
    let mut v = vec![0u8; usize::try_from(len).map_err(|_| "too large")?];
    read_at(src, at, &mut v)?;
    Ok(v)
}

/// Lay `src` out with an index into `out` (which must start empty). Ok(None): the file isn't one
/// an index fits in, or is too short to be worth it; nothing useful was written.
pub fn prepare<R: Read + Seek, W: Write + Seek>(src: &mut R, out: &mut W, poster: &[u8]) -> Result<Option<Prepared>, String> {
    let src_len = src.seek(SeekFrom::End(0)).map_err(io)?;
    let mut head = [0u8; 12];
    let n = (src_len as usize).min(12);
    read_at(src, 0, &mut head[..n])?;
    let Some(kind) = Container::sniff(&head[..n]) else { return Ok(None) };
    // The layout depends on the index's size, which depends on the file's: settle both.
    let mut chunks = 1u64;
    let mut settled = None;
    for _ in 0..8 {
        let payload = Index::encoded_len(poster.len(), chunks);
        let Some(layout) = (match kind {
            Container::Mp4 => mp4(src, src_len, payload)?,
            Container::Mp3 => mp3(src, src_len, payload)?,
            Container::Flac => flac(src, src_len, payload)?,
            Container::Wav => wav(src, src_len, payload)?,
        }) else {
            return Ok(None);
        };
        let total = layout.len(payload);
        let log2 = chunk_log2(total);
        let need = total.div_ceil(1u64 << log2);
        if need == chunks {
            settled = Some((layout, payload, total, log2));
            break;
        }
        chunks = need;
    }
    let Some((layout, payload_len, total, log2)) = settled else { return Ok(None) };
    if !worth_streaming(total, layout.duration_ms) {
        return Ok(None);
    }
    let mut index = Index {
        chunk_log2: log2,
        pt_len: total,
        head_len: layout.head_len,
        duration_ms: layout.duration_ms.unwrap_or(0),
        width: layout.width,
        height: layout.height,
        rotation: 0,
        poster: poster.to_vec(),
        hashes: vec![[0u8; HASH_LEN]; chunks as usize],
    };
    let mut w = Hashing::new(out, 1u64 << log2);
    for piece in &layout.pieces {
        match piece {
            Piece::Bytes(b) => w.write_all(b).map_err(io)?,
            Piece::Copy { from, len } => {
                src.seek(SeekFrom::Start(*from)).map_err(io)?;
                let copied = std::io::copy(&mut (&mut *src).take(*len), &mut w).map_err(io)?;
                if copied != *len {
                    return Err("source ended early".into());
                }
            }
            Piece::Index => {
                let blank = index.encode();
                debug_assert_eq!(blank.len() as u64, payload_len);
                w.write_all(&blank).map_err(io)?;
            }
        }
    }
    let (out, hashes, written) = w.finish();
    if written != total {
        return Err("laid-out length mismatch".into());
    }
    index.hashes = hashes;
    let payload = index.encode();
    out.seek(SeekFrom::Start(layout.index_at)).map_err(io)?;
    out.write_all(&payload).map_err(io)?;
    out.flush().map_err(io)?;
    let stream = StreamRef { root: crate::crypto::sha256::digest(&payload), offset: layout.index_at, len: payload_len };
    Ok(Some(Prepared { stream, len: total, duration_ms: layout.duration_ms, width: layout.width, height: layout.height }))
}

/// [`prepare`] from one file into another; `dst` is removed unless it was laid out.
pub fn prepare_file(src: &Path, dst: &Path, poster: &[u8]) -> Result<Option<Prepared>, String> {
    let mut input = std::io::BufReader::with_capacity(1 << 20, std::fs::File::open(src).map_err(io)?);
    let file = std::fs::OpenOptions::new().write(true).create(true).truncate(true).open(dst).map_err(io)?;
    let mut output = std::io::BufWriter::with_capacity(1 << 20, file);
    let r = prepare(&mut input, &mut output, poster);
    let flushed = output.into_inner().map_err(|e| e.to_string()).and_then(|f| f.sync_all().map_err(io));
    match (r, flushed) {
        (Ok(Some(p)), Ok(())) => Ok(Some(p)),
        (r, f) => {
            let _ = std::fs::remove_file(dst);
            f?;
            r
        }
    }
}

/// Writes through, hashing each chunk as it completes. The index's hash array is still zeros
/// when it passes, as the hashes define it.
struct Hashing<'a, W> {
    inner: &'a mut W,
    chunk: u64,
    at: u64,
    cur: Sha256,
    filled: u64,
    hashes: Vec<[u8; HASH_LEN]>,
}

impl<'a, W: Write + Seek> Hashing<'a, W> {
    fn new(inner: &'a mut W, chunk: u64) -> Self {
        Hashing { inner, chunk, at: 0, cur: Self::start(0), filled: 0, hashes: Vec::new() }
    }

    fn start(i: u64) -> Sha256 {
        let mut h = Sha256::new();
        h.update(super::HASH_DOMAIN);
        h.update(i.to_le_bytes());
        h
    }

    fn close(&mut self) {
        let i = self.hashes.len() as u64;
        let h = std::mem::replace(&mut self.cur, Self::start(i + 1)).finalize();
        let mut out = [0u8; HASH_LEN];
        out.copy_from_slice(&h[..HASH_LEN]);
        self.hashes.push(out);
        self.filled = 0;
    }

    fn finish(mut self) -> (&'a mut W, Vec<[u8; HASH_LEN]>, u64) {
        if self.filled > 0 {
            self.close();
        }
        (self.inner, self.hashes, self.at)
    }
}

impl<W: Write + Seek> Write for Hashing<'_, W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let n = self.inner.write(buf)?;
        let mut rest = &buf[..n];
        while !rest.is_empty() {
            let take = ((self.chunk - self.filled) as usize).min(rest.len());
            self.cur.update(&rest[..take]);
            self.filled += take as u64;
            rest = &rest[take..];
            if self.filled == self.chunk {
                self.close();
            }
        }
        self.at += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(test)]
pub(super) fn hash_whole(file: &[u8], log2: u8, zeroed: std::ops::Range<usize>) -> Vec<[u8; HASH_LEN]> {
    let mut copy = file.to_vec();
    copy[zeroed].fill(0);
    copy.chunks(1 << log2).enumerate().map(|(i, c)| super::chunk_hash(i as u64, [c])).collect()
}

// ---------------------------------------------------------------- MP4

struct Bx {
    typ: [u8; 4],
    start: u64,
    size: u64,
}

fn top_boxes<R: Read + Seek>(src: &mut R, len: u64) -> Result<Option<Vec<Bx>>, String> {
    let mut out = Vec::new();
    let mut pos = 0u64;
    while pos < len {
        if len - pos < 8 {
            return Ok(None);
        }
        let mut h = [0u8; 16];
        read_at(src, pos, &mut h[..8])?;
        let size32 = u32::from_be_bytes([h[0], h[1], h[2], h[3]]) as u64;
        let typ = [h[4], h[5], h[6], h[7]];
        let size = match size32 {
            0 => len - pos,
            1 => {
                if len - pos < 16 {
                    return Ok(None);
                }
                read_at(src, pos + 8, &mut h[8..16])?;
                u64::from_be_bytes(h[8..16].try_into().unwrap_or_default())
            }
            s => s,
        };
        if size < 8 || size > len - pos {
            return Ok(None);
        }
        out.push(Bx { typ, start: pos, size });
        pos += size;
    }
    Ok(Some(out))
}

/// A box of the sample index: a container's children, or a leaf's body.
enum Node {
    Parent([u8; 4], Vec<Node>),
    Leaf([u8; 4], Vec<u8>),
}

const PARENTS: [&[u8; 4]; 6] = [b"moov", b"trak", b"mdia", b"minf", b"stbl", b"edts"];

fn parse_children(b: &[u8]) -> Option<Vec<Node>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < b.len() {
        if b.len() - pos < 8 {
            return None;
        }
        let size32 = u32::from_be_bytes(b[pos..pos + 4].try_into().ok()?) as usize;
        let typ: [u8; 4] = b[pos + 4..pos + 8].try_into().ok()?;
        let (hdr, size) = match size32 {
            0 => (8, b.len() - pos),
            1 => (16, usize::try_from(u64::from_be_bytes(b.get(pos + 8..pos + 16)?.try_into().ok()?)).ok()?),
            s => (8, s),
        };
        if size < hdr || size > b.len() - pos {
            return None;
        }
        let body = &b[pos + hdr..pos + size];
        out.push(if PARENTS.contains(&&typ) { Node::Parent(typ, parse_children(body)?) } else { Node::Leaf(typ, body.to_vec()) });
        pos += size;
    }
    Some(out)
}

impl Node {
    fn body_len(&self) -> u64 {
        match self {
            Node::Parent(_, kids) => kids.iter().map(Node::len).sum(),
            Node::Leaf(_, b) => b.len() as u64,
        }
    }

    fn len(&self) -> u64 {
        let body = self.body_len();
        body + if body + 8 > u32::MAX as u64 { 16 } else { 8 }
    }

    fn write(&self, out: &mut Vec<u8>) {
        let (typ, len) = match self {
            Node::Parent(t, _) | Node::Leaf(t, _) => (t, self.len()),
        };
        if len > u32::MAX as u64 {
            out.extend_from_slice(&1u32.to_be_bytes());
            out.extend_from_slice(typ);
            out.extend_from_slice(&len.to_be_bytes());
        } else {
            out.extend_from_slice(&(len as u32).to_be_bytes());
            out.extend_from_slice(typ);
        }
        match self {
            Node::Parent(_, kids) => kids.iter().for_each(|k| k.write(out)),
            Node::Leaf(_, b) => out.extend_from_slice(b),
        }
    }

    fn visit(&mut self, f: &mut impl FnMut(&[u8; 4], &mut Vec<u8>)) {
        match self {
            Node::Parent(_, kids) => kids.iter_mut().for_each(|k| k.visit(f)),
            Node::Leaf(t, b) => f(t, b),
        }
    }
}

fn be32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn be64(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_be_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

/// Chunk offsets of an `stco` (`wide` false) or `co64` body.
fn offsets(body: &[u8], wide: bool) -> Option<Vec<u64>> {
    let n = be32(body, 4)? as usize;
    let w = if wide { 8 } else { 4 };
    if body.len() != 8 + n * w {
        return None;
    }
    (0..n).map(|i| if wide { be64(body, 8 + i * 8) } else { be32(body, 8 + i * 4).map(u64::from) }).collect()
}

fn mp4<R: Read + Seek>(src: &mut R, src_len: u64, payload: u64) -> Result<Option<Layout>, String> {
    let Some(boxes) = top_boxes(src, src_len)? else { return Ok(None) };
    if boxes.first().map(|b| &b.typ) != Some(b"ftyp") {
        return Ok(None);
    }
    // Fragments address data by absolute offsets this layout doesn't rewrite.
    if boxes.iter().any(|b| matches!(&b.typ, b"moof" | b"mfra" | b"sidx" | b"ssix" | b"styp")) {
        return Ok(None);
    }
    let moovs: Vec<&Bx> = boxes.iter().filter(|b| &b.typ == b"moov").collect();
    let [moov] = moovs[..] else { return Ok(None) };
    if moov.size > MAX_MOOV {
        return Ok(None);
    }
    let mut ours = Vec::new();
    for b in &boxes {
        if &b.typ == b"uuid" && b.size >= 24 {
            let mut id = [0u8; 16];
            read_at(src, b.start + 8, &mut id)?;
            ours.push(id == MP4_UUID);
        } else {
            ours.push(false);
        }
    }
    let kept: Vec<&Bx> = boxes
        .iter()
        .zip(&ours)
        .skip(1)
        .filter(|(b, own)| !**own && !matches!(&b.typ, b"moov" | b"free" | b"skip"))
        .map(|(b, _)| b)
        .collect();
    let ftyp = &boxes[0];
    let raw = read_vec(src, moov.start, moov.size)?;
    let hdr = if be32(&raw, 0) == Some(1) { 16 } else { 8 };
    let Some(kids) = parse_children(&raw[hdr..]) else { return Ok(None) };
    let mut tree = Node::Parent(*b"moov", kids);

    let (mut duration_ms, mut width, mut height) = (None, 0u32, 0u32);
    tree.visit(&mut |t, b| match t {
        b"mvhd" => {
            let v1 = b.first() == Some(&1);
            let (scale, dur) = if v1 { (be32(b, 20), be64(b, 24)) } else { (be32(b, 12), be32(b, 16).map(u64::from)) };
            if let (Some(s), Some(d)) = (scale, dur) {
                if s > 0 && d != u64::MAX && d != u32::MAX as u64 {
                    duration_ms = Some(d.saturating_mul(1000) / s as u64);
                }
            }
        }
        b"tkhd" if width == 0 => {
            let n = b.len();
            if n >= 8 {
                width = be32(b, n - 8).unwrap_or(0) >> 16;
                height = be32(b, n - 4).unwrap_or(0) >> 16;
            }
        }
        _ => {}
    });

    let uuid_len = 8 + 16 + payload;
    // Offsets may outgrow 32 bits once shifted: those tables widen, which grows the index box.
    for _ in 0..3 {
        let moov_len = tree.len();
        let mut at = ftyp.size + uuid_len + moov_len;
        let moved: Vec<(u64, u64, u64)> = kept
            .iter()
            .map(|b| {
                let r = (b.start, b.size, at);
                at += b.size;
                r
            })
            .collect();
        let map = |old: u64| moved.iter().find(|(s, n, _)| old >= *s && old < s + n).map(|(s, _, new)| new + (old - s));
        let mut widen = false;
        let mut broken = false;
        tree.visit(&mut |t, b| {
            let wide = match t {
                b"stco" => false,
                b"co64" => true,
                _ => return,
            };
            let Some(old) = offsets(b, wide) else {
                broken = true;
                return;
            };
            let Some(new): Option<Vec<u64>> = old.iter().map(|&o| map(o)).collect() else {
                broken = true;
                return;
            };
            if !wide && new.iter().any(|&o| o > u32::MAX as u64) {
                widen = true;
            }
            let mut body = b[..8].to_vec();
            for o in &new {
                if wide {
                    body.extend_from_slice(&o.to_be_bytes());
                } else {
                    body.extend_from_slice(&(*o as u32).to_be_bytes());
                }
            }
            *b = body;
        });
        if broken {
            return Ok(None);
        }
        if widen {
            // Restore and widen every 32-bit table, then lay out again.
            let mut t2 = Node::Parent(*b"moov", parse_children(&raw[hdr..]).unwrap_or_default());
            widen_all(&mut t2);
            tree = t2;
            continue;
        }
        let mut moov_bytes = Vec::with_capacity(moov_len as usize);
        tree.write(&mut moov_bytes);
        let mut uuid = Vec::with_capacity(24);
        uuid.extend_from_slice(&(uuid_len as u32).to_be_bytes());
        uuid.extend_from_slice(b"uuid");
        uuid.extend_from_slice(&MP4_UUID);
        let index_at = ftyp.size + 24;
        let head_len = ftyp.size + uuid_len + moov_bytes.len() as u64;
        let mut pieces = vec![Piece::Copy { from: 0, len: ftyp.size }, Piece::Bytes(uuid), Piece::Index, Piece::Bytes(moov_bytes)];
        pieces.extend(kept.iter().map(|b| Piece::Copy { from: b.start, len: b.size }));
        return Ok(Some(Layout { pieces, index_at, head_len, duration_ms, width, height }));
    }
    Ok(None)
}

fn widen_all(tree: &mut Node) {
    if let Node::Parent(_, kids) = tree {
        for k in kids.iter_mut() {
            let wide = match k {
                Node::Leaf(t, b) if t == b"stco" => offsets(b, false).map(|old| {
                    let mut body = b[..8].to_vec();
                    old.iter().for_each(|o| body.extend_from_slice(&o.to_be_bytes()));
                    body
                }),
                _ => None,
            };
            match wide {
                Some(body) => *k = Node::Leaf(*b"co64", body),
                None => widen_all(k),
            }
        }
    }
}

// ---------------------------------------------------------------- MP3

fn syncsafe(b: &[u8]) -> u64 {
    b.iter().fold(0u64, |a, &x| (a << 7) | (x & 0x7F) as u64)
}

fn to_syncsafe(n: u64) -> Option<[u8; 4]> {
    (n < 1 << 28).then(|| [((n >> 21) & 0x7F) as u8, ((n >> 14) & 0x7F) as u8, ((n >> 7) & 0x7F) as u8, (n & 0x7F) as u8])
}

fn mp3<R: Read + Seek>(src: &mut R, src_len: u64, payload: u64) -> Result<Option<Layout>, String> {
    let mut h = [0u8; 10];
    let tagged = src_len >= 10 && {
        read_at(src, 0, &mut h)?;
        &h[..3] == b"ID3"
    };
    let (major, frames, tag_end) = if tagged {
        let (major, flags) = (h[3], h[5]);
        // Unsynchronised, extended-header or footed tags are rare enough to send as they are.
        if !(major == 3 || major == 4) || flags & 0xD0 != 0 {
            return Ok(None);
        }
        let size = syncsafe(&h[6..10]);
        if 10 + size > src_len {
            return Ok(None);
        }
        let body = read_vec(src, 10, size)?;
        let mut kept = Vec::with_capacity(body.len());
        let mut pos = 0usize;
        while pos + 10 <= body.len() && body[pos] != 0 {
            let len = if major == 4 { syncsafe(&body[pos + 4..pos + 8]) } else { be32(&body, pos + 4).unwrap_or(0) as u64 } as usize;
            let end = pos + 10 + len;
            if end > body.len() {
                return Ok(None);
            }
            let own = &body[pos..pos + 4] == b"PRIV" && body[pos + 10..end].starts_with(ID3_OWNER);
            if !own {
                kept.extend_from_slice(&body[pos..end]);
            }
            pos = end;
        }
        (major, kept, 10 + size)
    } else {
        (4u8, Vec::new(), 0)
    };
    let frame_len = ID3_OWNER.len() as u64 + payload;
    let size_field = if major == 4 {
        let Some(s) = to_syncsafe(frame_len) else { return Ok(None) };
        s
    } else {
        (frame_len as u32).to_be_bytes()
    };
    let body_len = frames.len() as u64 + 10 + frame_len;
    let Some(tag_size) = to_syncsafe(body_len) else { return Ok(None) };
    let mut head = Vec::with_capacity(10 + frames.len() + 10 + ID3_OWNER.len());
    head.extend_from_slice(b"ID3");
    head.extend_from_slice(&[major, 0, 0]);
    head.extend_from_slice(&tag_size);
    head.extend_from_slice(&frames);
    head.extend_from_slice(b"PRIV");
    head.extend_from_slice(&size_field);
    head.extend_from_slice(&[0, 0]);
    head.extend_from_slice(ID3_OWNER);
    let index_at = head.len() as u64;
    let head_len = 10 + body_len;
    let pieces = vec![Piece::Bytes(head), Piece::Index, Piece::Copy { from: tag_end, len: src_len - tag_end }];
    let duration_ms = mp3_duration(src, tag_end, src_len)?;
    Ok(Some(Layout { pieces, index_at, head_len, duration_ms, width: 0, height: 0 }))
}

/// From the first frame: a Xing/Info or VBRI frame count, else the bitrate over the audio's bytes.
fn mp3_duration<R: Read + Seek>(src: &mut R, from: u64, src_len: u64) -> Result<Option<u64>, String> {
    const KBPS: [[u32; 15]; 2] = [
        [0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320],
        [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160],
    ];
    const RATES: [u32; 3] = [44_100, 48_000, 32_000];
    let mut buf = vec![0u8; (src_len - from).min(8192) as usize];
    read_at(src, from, &mut buf)?;
    let Some(at) = (0..buf.len().saturating_sub(4)).find(|&i| {
        let h = &buf[i..i + 4];
        h[0] == 0xFF && h[1] & 0xE0 == 0xE0 && h[1] & 0x18 != 0x08 && h[1] & 0x06 == 0x02 && h[2] >> 4 != 0 && h[2] >> 4 != 15 && (h[2] >> 2) & 3 != 3
    }) else {
        return Ok(None);
    };
    let h = &buf[at..at + 4];
    let mpeg1 = h[1] & 0x18 == 0x18;
    let div = match h[1] & 0x18 {
        0x18 => 1,
        0x10 => 2,
        _ => 4,
    };
    let rate = RATES[((h[2] >> 2) & 3) as usize] / div;
    let kbps = KBPS[usize::from(!mpeg1)][(h[2] >> 4) as usize];
    let per_frame: u64 = if mpeg1 { 1152 } else { 576 };
    let mono = h[3] >> 6 == 3;
    let side = match (mpeg1, mono) {
        (true, false) => 32,
        (true, true) | (false, false) => 17,
        (false, true) => 9,
    };
    let frames = |off: usize, magic: &[&[u8]], count_at: usize| {
        let b = buf.get(at + off..)?;
        magic.iter().any(|m| b.starts_with(m)).then_some(())?;
        let n = be32(b, count_at)?;
        (n > 0).then_some(n as u64)
    };
    let xing = frames(4 + side, &[b"Xing", b"Info"], 8).filter(|_| buf.get(at + 4 + side + 7).is_some_and(|f| f & 1 == 1));
    let count = xing.or_else(|| frames(36, &[b"VBRI"], 14));
    Ok(match count {
        Some(n) => Some(n * per_frame * 1000 / rate as u64),
        None => (kbps > 0).then(|| (src_len - from - at as u64) * 8 / kbps as u64),
    })
}

// ---------------------------------------------------------------- FLAC

fn flac<R: Read + Seek>(src: &mut R, src_len: u64, payload: u64) -> Result<Option<Layout>, String> {
    let mut pos = 4u64;
    let mut blocks: Vec<(u8, u64, u64)> = Vec::new();
    loop {
        if pos + 4 > src_len {
            return Ok(None);
        }
        let mut h = [0u8; 4];
        read_at(src, pos, &mut h)?;
        let (last, typ) = (h[0] & 0x80 != 0, h[0] & 0x7F);
        let len = u32::from_be_bytes([0, h[1], h[2], h[3]]) as u64;
        if pos + 4 + len > src_len {
            return Ok(None);
        }
        let own = typ == 2 && len >= 4 && {
            let mut id = [0u8; 4];
            read_at(src, pos + 4, &mut id)?;
            &id == FLAC_APP
        };
        if !own {
            blocks.push((typ, pos + 4, len));
        }
        pos += 4 + len;
        if last {
            break;
        }
    }
    let audio_at = pos;
    if blocks.first().map(|b| b.0) != Some(0) || blocks[0].2 < 18 {
        return Ok(None);
    }
    let si = read_vec(src, blocks[0].1, 18)?;
    let rate = ((si[10] as u64) << 12) | ((si[11] as u64) << 4) | ((si[12] as u64) >> 4);
    let samples = (((si[13] & 0x0F) as u64) << 32) | be32(&si, 14).unwrap_or(0) as u64;
    let duration_ms = (rate > 0 && samples > 0).then(|| samples * 1000 / rate);
    let app_len = 4 + payload;
    if app_len >= 1 << 24 {
        return Ok(None);
    }
    let header = |typ: u8, last: bool, len: u64| {
        let l = (len as u32).to_be_bytes();
        vec![typ | if last { 0x80 } else { 0 }, l[1], l[2], l[3]]
    };
    let mut pieces = vec![Piece::Bytes(b"fLaC".to_vec())];
    let (si_typ, si_at, si_len) = blocks[0];
    pieces.push(Piece::Bytes(header(si_typ, false, si_len)));
    pieces.push(Piece::Copy { from: si_at, len: si_len });
    let rest = &blocks[1..];
    let mut app = header(2, rest.is_empty(), app_len);
    app.extend_from_slice(FLAC_APP);
    pieces.push(Piece::Bytes(app));
    let index_at = 4 + 4 + si_len + 4 + 4;
    pieces.push(Piece::Index);
    for (k, &(typ, at, len)) in rest.iter().enumerate() {
        pieces.push(Piece::Bytes(header(typ, k + 1 == rest.len(), len)));
        pieces.push(Piece::Copy { from: at, len });
    }
    let head_len = index_at + payload + rest.iter().map(|b| 4 + b.2).sum::<u64>();
    pieces.push(Piece::Copy { from: audio_at, len: src_len - audio_at });
    Ok(Some(Layout { pieces, index_at, head_len, duration_ms, width: 0, height: 0 }))
}

// ---------------------------------------------------------------- WAV

fn le32(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn wav<R: Read + Seek>(src: &mut R, src_len: u64, payload: u64) -> Result<Option<Layout>, String> {
    let mut h = [0u8; 12];
    read_at(src, 0, &mut h)?;
    if le32(&h, 4) == Some(u32::MAX) {
        return Ok(None);
    }
    let mut pos = 12u64;
    let mut before: Vec<(u64, u64)> = Vec::new();
    let mut byte_rate = 0u64;
    let mut data = None;
    while pos + 8 <= src_len {
        let mut c = [0u8; 8];
        read_at(src, pos, &mut c)?;
        let len = le32(&c, 4).unwrap_or(0) as u64;
        let whole = 8 + len + (len & 1);
        if &c[..4] == b"data" {
            data = Some((pos, len));
            break;
        }
        if pos + whole > src_len {
            return Ok(None);
        }
        if &c[..4] == b"fmt " && len >= 12 {
            let f = read_vec(src, pos + 8, 12)?;
            byte_rate = le32(&f, 8).unwrap_or(0) as u64;
        }
        if &c[..4] != RIFF_ID {
            before.push((pos, whole));
        }
        pos += whole;
    }
    let Some((data_at, data_len)) = data else { return Ok(None) };
    let duration_ms = (byte_rate > 0).then(|| data_len * 1000 / byte_rate);
    let own = 8 + payload + (payload & 1);
    let total = 12 + before.iter().map(|b| b.1).sum::<u64>() + own + (src_len - data_at);
    let Ok(riff) = u32::try_from(total - 8) else { return Ok(None) };
    let mut head = b"RIFF".to_vec();
    head.extend_from_slice(&riff.to_le_bytes());
    head.extend_from_slice(b"WAVE");
    let mut pieces = vec![Piece::Bytes(head)];
    let mut at = 12u64;
    for &(from, len) in &before {
        pieces.push(Piece::Copy { from, len });
        at += len;
    }
    let mut hdr = RIFF_ID.to_vec();
    hdr.extend_from_slice(&(payload as u32).to_le_bytes());
    pieces.push(Piece::Bytes(hdr));
    let index_at = at + 8;
    pieces.push(Piece::Index);
    if payload & 1 == 1 {
        pieces.push(Piece::Bytes(vec![0]));
    }
    let head_len = index_at + payload + (payload & 1) + 8;
    pieces.push(Piece::Copy { from: data_at, len: src_len - data_at });
    Ok(Some(Layout { pieces, index_at, head_len, duration_ms, width: 0, height: 0 }))
}

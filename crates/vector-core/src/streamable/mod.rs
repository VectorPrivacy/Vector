//! Streamable attachments: a seekable file that plays while it downloads, sealed as an
//! ordinary attachment blob.
//!
//! The blob stays one AES-256-GCM message, so every client opens it the old way. GCM is CTR
//! underneath, so any range decrypts on its own; what it can't do is check a range, as its tag
//! covers the whole file. The sender therefore hides an index in a slot of the file that
//! players skip (an MP4 `uuid` box, an ID3v2 `PRIV` frame, a FLAC `APPLICATION` block, a RIFF
//! chunk) holding a hash of every chunk, and names the index's own hash in the message. A
//! reader checks each chunk against it before a byte of it is used.
//!
//! The index payload, little-endian:
//!
//! ```text
//! 0  version u8 · 1 chunk_log2 u8 · 2 flags u16 · 4 pt_len u64 · 12 head_len u64
//! 20 duration_ms u64 · 28 width u32 · 32 height u32 · 36 rotation u16 · 38 reserved u16
//! 40 poster_len u32 · 44 poster · then n u32 · n × 16-byte chunk hashes
//! ```
//!
//! A chunk's hash is the first 16 bytes of `SHA-256("vector-chunk\0" || i u64 || chunk)`, over
//! the final plaintext with the hash array itself read as zeros.

mod write;

pub use write::{prepare, prepare_file, Container};

use crate::crypto::sha256::Sha256;

pub const VERSION: u8 = 1;
/// 256 KiB: the smallest chunk.
pub const MIN_CHUNK_LOG2: u8 = 18;
const MAX_CHUNK_LOG2: u8 = 36;
/// Chunks grow past 256 KiB only to keep the index at this many entries (128 KiB).
pub const MAX_CHUNKS: u64 = 8192;
pub const HASH_LEN: usize = 16;
/// Files below both thresholds download whole: one fetch takes about as long as the head.
pub const THRESHOLD_BYTES: u64 = 8 * 1024 * 1024;
pub const THRESHOLD_MS: u64 = 5 * 60 * 1000;
/// The tag that carries a [`StreamRef`] in a message.
pub const TAG: &str = "stream";

const HEADER_LEN: usize = 44;
const HASH_DOMAIN: &[u8] = b"vector-chunk\0";

/// The chunk size, as a power of two, for a file of `len` bytes.
pub fn chunk_log2(len: u64) -> u8 {
    let mut l = MIN_CHUNK_LOG2;
    while l < MAX_CHUNK_LOG2 && len.div_ceil(1u64 << l) > MAX_CHUNKS {
        l += 1;
    }
    l
}

/// Whether a file this long (or this many milliseconds) is worth streaming.
pub fn worth_streaming(len: u64, duration_ms: Option<u64>) -> bool {
    len >= THRESHOLD_BYTES || duration_ms.is_some_and(|d| d >= THRESHOLD_MS)
}

/// Hash of chunk `i`, read as `parts` in order.
pub fn chunk_hash<'a>(i: u64, parts: impl IntoIterator<Item = &'a [u8]>) -> [u8; HASH_LEN] {
    let mut h = Sha256::new();
    h.update(HASH_DOMAIN);
    h.update(i.to_le_bytes());
    for p in parts {
        h.update(p);
    }
    let full = h.finalize();
    let mut out = [0u8; HASH_LEN];
    out.copy_from_slice(&full[..HASH_LEN]);
    out
}

/// What the index describes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Index {
    pub chunk_log2: u8,
    pub pt_len: u64,
    /// Bytes from the start a player reads before the first sample: header, tags, sample index.
    pub head_len: u64,
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    pub rotation: u16,
    pub poster: Vec<u8>,
    pub hashes: Vec<[u8; HASH_LEN]>,
}

impl Index {
    pub fn chunk_size(&self) -> u64 {
        1u64 << self.chunk_log2
    }

    pub fn chunks(&self) -> u64 {
        self.pt_len.div_ceil(self.chunk_size())
    }

    /// The payload's length for a poster of `poster_len` bytes and `n` chunks.
    pub fn encoded_len(poster_len: usize, n: u64) -> u64 {
        (HEADER_LEN + poster_len + 4) as u64 + n * HASH_LEN as u64
    }

    /// Where the hash array starts inside the payload.
    pub fn hashes_at(poster_len: usize) -> u64 {
        (HEADER_LEN + poster_len + 4) as u64
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(Self::encoded_len(self.poster.len(), self.hashes.len() as u64) as usize);
        out.push(VERSION);
        out.push(self.chunk_log2);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&self.pt_len.to_le_bytes());
        out.extend_from_slice(&self.head_len.to_le_bytes());
        out.extend_from_slice(&self.duration_ms.to_le_bytes());
        out.extend_from_slice(&self.width.to_le_bytes());
        out.extend_from_slice(&self.height.to_le_bytes());
        out.extend_from_slice(&self.rotation.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(self.poster.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.poster);
        out.extend_from_slice(&(self.hashes.len() as u32).to_le_bytes());
        for h in &self.hashes {
            out.extend_from_slice(h);
        }
        out
    }

    pub fn decode(b: &[u8]) -> Result<Self, String> {
        let bad = || "stream index is malformed".to_string();
        if b.len() < HEADER_LEN + 4 || b[0] != VERSION {
            return Err(bad());
        }
        let u16_at = |o: usize| u16::from_le_bytes([b[o], b[o + 1]]);
        let u32_at = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap_or_default());
        let u64_at = |o: usize| u64::from_le_bytes(b[o..o + 8].try_into().unwrap_or_default());
        let chunk_log2 = b[1];
        if !(MIN_CHUNK_LOG2..=MAX_CHUNK_LOG2).contains(&chunk_log2) {
            return Err(bad());
        }
        let poster_len = u32_at(40) as usize;
        let n_at = HEADER_LEN.checked_add(poster_len).ok_or_else(bad)?;
        if b.len() < n_at + 4 {
            return Err(bad());
        }
        let n = u32_at(n_at) as u64;
        let mut idx = Index {
            chunk_log2,
            pt_len: u64_at(4),
            head_len: u64_at(12),
            duration_ms: u64_at(20),
            width: u32_at(28),
            height: u32_at(32),
            rotation: u16_at(36),
            poster: b[HEADER_LEN..n_at].to_vec(),
            hashes: Vec::new(),
        };
        if n != idx.chunks() || b.len() as u64 != Self::encoded_len(poster_len, n) {
            return Err(bad());
        }
        idx.hashes = b[n_at + 4..].chunks_exact(HASH_LEN).map(|c| c.try_into().unwrap_or_default()).collect();
        Ok(idx)
    }
}

/// Where the index sits in the plaintext and the hash it must have: what a message carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamRef {
    pub root: [u8; 32],
    pub offset: u64,
    pub len: u64,
}

impl StreamRef {
    /// The tag's values after its name: `["stream", "1", <root hex>, <offset>, <len>]`.
    pub fn to_tag_values(&self) -> [String; 4] {
        [VERSION.to_string(), crate::simd::hex::bytes_to_hex_32(&self.root), self.offset.to_string(), self.len.to_string()]
    }

    pub fn from_tag_values<S: AsRef<str>>(v: &[S]) -> Option<Self> {
        let [ver, root, offset, len] = v.get(..4)? else { return None };
        if ver.as_ref() != "1" {
            return None;
        }
        let root = crate::simd::hex::hex_to_bytes_32_checked(root.as_ref())?;
        let (offset, len): (u64, u64) = (offset.as_ref().parse().ok()?, len.as_ref().parse().ok()?);
        // The index fits its 8,192 hashes and a poster in a few MiB; anything more is hostile.
        (len >= (HEADER_LEN + 4) as u64 && len <= 16 << 20 && offset.checked_add(len).is_some()).then_some(Self { root, offset, len })
    }

    /// The compact form kept with an attachment: the tag's values, space-separated.
    pub fn to_compact(&self) -> String {
        self.to_tag_values().join(" ")
    }

    pub fn from_compact(s: &str) -> Option<Self> {
        Self::from_tag_values(&s.split_whitespace().collect::<Vec<_>>())
    }

    /// End of the index in the plaintext.
    pub fn end(&self) -> u64 {
        self.offset + self.len
    }
}

/// What `Attachment::stream` holds: the compact ref, then the duration in ms when known.
pub fn attachment_value(stream: &StreamRef, duration_ms: Option<u64>) -> String {
    let mut s = stream.to_compact();
    if let Some(ms) = duration_ms {
        s.push(' ');
        s.push_str(&ms.to_string());
    }
    s
}

/// `Attachment::stream` from a message's `stream` values and NIP-71 `duration` (seconds).
pub fn attachment_value_from_wire<S: AsRef<str>>(stream: &[S], duration: Option<&str>) -> Option<String> {
    let r = StreamRef::from_tag_values(stream)?;
    let ms = duration
        .and_then(|d| d.trim().parse::<f64>().ok())
        .filter(|d| d.is_finite() && *d >= 0.0 && *d < 1e9)
        .map(|d| (d * 1000.0).round() as u64);
    Some(attachment_value(&r, ms))
}

/// The wire form of `Attachment::stream`: `stream` values, then the duration in seconds.
pub fn attachment_value_to_wire(s: &str) -> Option<([String; 4], Option<String>)> {
    let (r, ms) = parse_attachment_value(s)?;
    Some((r.to_tag_values(), ms.map(|ms| format!("{}.{:03}", ms / 1000, ms % 1000))))
}

/// Reads `Attachment::stream`; `None` for anything this build does not understand.
pub fn parse_attachment_value(s: &str) -> Option<(StreamRef, Option<u64>)> {
    let v: Vec<&str> = s.split_whitespace().collect();
    let stream = StreamRef::from_tag_values(&v)?;
    Some((stream, v.get(4).and_then(|d| d.parse().ok())))
}

/// Chunks of one streamable blob, checked as they are opened.
pub struct Verifier {
    index: Index,
    /// The hash array's place in the plaintext, read as zeros when hashing.
    zeroed: std::ops::Range<u64>,
    key: zeroize::Zeroizing<[u8; 32]>,
    nonce: [u8; 16],
}

impl std::fmt::Debug for Verifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Verifier").field("chunks", &self.index.chunks()).finish_non_exhaustive()
    }
}

impl Verifier {
    /// Check the index in `head`, the blob's first bytes already decrypted (at least up to the
    /// index's end), against the message's `stream`. The chunks `head` holds whole are checked too.
    pub fn from_head(stream: &StreamRef, head: &[u8], key_hex: &str, nonce_hex: &str) -> Result<Self, String> {
        let (key, nonce) = crate::crypto::attachment_params(key_hex, nonce_hex, "Invalid key")?;
        let payload = head.get(stream.offset as usize..stream.end() as usize).ok_or("stream index lies past the head")?;
        if crate::crypto::sha256::digest(payload) != stream.root {
            return Err("stream index fails its hash".into());
        }
        let index = Index::decode(payload)?;
        let start = stream.offset + Index::hashes_at(index.poster.len());
        let zeroed = start..start + index.hashes.len() as u64 * HASH_LEN as u64;
        let v = Verifier { index, zeroed, key: zeroize::Zeroizing::new(key), nonce };
        let cs = v.index.chunk_size();
        for i in 0..v.index.chunks() {
            let (lo, hi) = v.span(i);
            if hi as usize > head.len() {
                break;
            }
            if !v.check(i, &head[lo as usize..hi as usize]) {
                return Err("stream chunk fails its hash".into());
            }
            debug_assert_eq!(lo, i * cs);
        }
        Ok(v)
    }

    pub fn index(&self) -> &Index {
        &self.index
    }

    pub fn len(&self) -> u64 {
        self.index.pt_len
    }

    pub fn is_empty(&self) -> bool {
        self.index.pt_len == 0
    }

    pub fn chunk_size(&self) -> u64 {
        self.index.chunk_size()
    }

    /// Plaintext bytes of chunk `i`.
    pub fn span(&self, i: u64) -> (u64, u64) {
        let cs = self.index.chunk_size();
        (i * cs, ((i + 1) * cs).min(self.index.pt_len))
    }

    /// Whether `plain` is chunk `i`, byte for byte.
    pub fn check(&self, i: u64, plain: &[u8]) -> bool {
        let (lo, hi) = self.span(i);
        if i >= self.index.chunks() || plain.len() as u64 != hi - lo {
            return false;
        }
        let z0 = self.zeroed.start.clamp(lo, hi) - lo;
        let z1 = self.zeroed.end.clamp(lo, hi) - lo;
        let zeros = vec![0u8; (z1 - z0) as usize];
        let got = chunk_hash(i, [&plain[..z0 as usize], &zeros[..], &plain[z1 as usize..]]);
        got == self.index.hashes[i as usize]
    }

    /// Seal plaintext from `offset` back into the blob's ciphertext.
    pub fn seal_at(&self, offset: u64, buf: &mut [u8]) -> Result<(), String> {
        decrypt_at(&self.key, &self.nonce, offset, buf)
    }

    /// Decrypt chunk `i` in place and check it. On Err the buffer holds nothing usable.
    pub fn open(&self, i: u64, buf: &mut [u8]) -> Result<(), String> {
        let (lo, _) = self.span(i);
        decrypt_at(&self.key, &self.nonce, lo, buf)?;
        if self.check(i, buf) {
            Ok(())
        } else {
            buf.fill(0);
            Err("stream chunk fails its hash".into())
        }
    }
}

/// Decrypt `buf`, the blob's bytes from `offset`, with no check: only for bytes about to be
/// checked against an index.
pub fn decrypt_at(key: &[u8; 32], nonce: &[u8; 16], offset: u64, buf: &mut [u8]) -> Result<(), String> {
    crate::crypto::gcm::Keystream::new(key, nonce)
        .apply_at(offset, buf)
        .map_err(|_| "past the end of the cipher".to_string())
}

/// [`decrypt_at`] under an attachment's hex key and nonce.
pub fn decrypt_at_hex(key_hex: &str, nonce_hex: &str, offset: u64, buf: &mut [u8]) -> Result<(), String> {
    let (mut key, nonce) = crate::crypto::attachment_params(key_hex, nonce_hex, "Invalid key")?;
    let r = decrypt_at(&key, &nonce, offset, buf);
    zeroize::Zeroize::zeroize(&mut key);
    r
}

#[cfg(test)]
mod tests;

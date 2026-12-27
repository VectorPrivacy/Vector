//! A web video played while it downloads, as a browser does: a connection per region a decoder
//! reads reads on from where it needs bytes, about ten seconds ahead (more on a slow or uneven
//! link), and pauses when that is in hand. The decoder's reads wait for the bytes they need; a
//! read elsewhere (a seek, the sound's own position) opens a connection there. A streamable
//! attachment (`vector_core::streamable`) arrives sealed: each chunk is opened and checked
//! against the message's index before a decoder sees a byte of it.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::Duration;
use web_time::Instant;

const CHUNK: u64 = 256 * 1024;
/// The first request: the header, and for most clips their first seconds.
const HEAD: u64 = 2 * CHUNK;
/// Before the clip's length (so its bitrate) is known.
const DEFAULT_WINDOW: u64 = 8 * 1024 * 1024;
const BASE_SECS: f64 = 10.;
const MAX_SECS: f64 = 30.;
/// Kept behind a read head for the decoder's short backward reads.
const KEEP_BEHIND: u64 = 2 * 1024 * 1024;
/// How long a head keeps the lowest offset its reader touched.
const HEAD_SPAN: Duration = Duration::from_secs(2);
/// A head its reader has read elsewhere for this long is gone.
const HEAD_LIFE: Duration = Duration::from_secs(3);
/// A reader that has read nothing at all for this long is gone, its heads with it.
const READER_LIFE: Duration = Duration::from_secs(30);
const READ_TIMEOUT: Duration = Duration::from_secs(45);
const ATTEMPTS: u32 = 4;
/// A connection that brings nothing for this long is dropped and opened again where it was.
const NO_PROGRESS: Duration = Duration::from_secs(6);
/// Connections kept open at once, each reading its own region.
const CONNS: usize = 3;
/// How far short of a gap a connection may be and still read on to it, in chunks.
const READ_THROUGH: u64 = 4;
/// Unread this long, a connection may have been closed by the host.
const PARKED: Duration = Duration::from_secs(5);
/// A read at least this far from a reader's heads starts a new one, however small the window.
const REGION: u64 = 8 * 1024 * 1024;

/// One answer to a range request.
pub struct Got {
    pub bytes: Vec<u8>,
    /// The whole file's size, when the host says.
    pub total: Option<u64>,
    /// A 206: the host honoured the range.
    pub ranged: bool,
}

/// The bytes of an open connection, as they come; `None` at the file's end.
pub trait Body: Send + 'static {
    fn next(&mut self) -> impl Future<Output = Result<Option<Vec<u8>>, String>> + Send;
}

/// Where byte ranges come from: the web, or memory in a test.
pub trait Ranges: Send + Sync + 'static {
    type Body: Body;
    fn get(&self, start: u64, end: u64) -> impl Future<Output = Result<Got, String>> + Send;
    /// The file from `start` on.
    fn from(&self, start: u64) -> impl Future<Output = Result<Self::Body, String>> + Send;
    /// The length in ms, when the source states it rather than the file.
    fn duration_ms(&self) -> Option<u64> {
        None
    }
    /// The source is a playlist's segments read as one file.
    fn segmented(&self) -> bool {
        false
    }
}

pub enum Open {
    /// The host serves only whole files: download it the old way.
    NoRanges,
    Failed(String),
}

/// Where one reader is reading in one region of the file. Each decoder reads on a thread of its
/// own, and one reader can need two distant regions at once: a file that stores its sound far
/// from its picture.
struct Head {
    reader: Option<std::thread::ThreadId>,
    /// The lowest offset it read this span: a demuxer hops between its tracks' samples, and
    /// the bytes at the low end are still wanted while it reads the high.
    at: u64,
    /// Where it read last: a seek forward lands here before the span's low end moves.
    last: u64,
    span: Instant,
    seen: Instant,
    waiting: bool,
}

struct State {
    chunks: BTreeMap<u64, Vec<u8>>,
    heads: Vec<Head>,
    error: Option<String>,
    duration_ms: Option<u64>,
    /// Smoothed throughput (bytes/s) and time to first byte (s).
    rate: Option<f64>,
    latency: Option<f64>,
    /// In-order hash of what arrived, while nothing was skipped.
    hashed: u64,
    hasher: Option<vector_core::crypto::sha256::Sha256>,
    /// The picture's decoder, when the player names it: the playhead whatever the others read.
    lead: Option<std::thread::ThreadId>,
    /// The connections open or opening: a task each, which ends once its slot is gone.
    conns: Vec<Slot>,
    next_conn: u64,
    /// Failed connections in a row, and when the next may open.
    failures: u32,
    retry_at: Option<Instant>,
    /// Sealed: the chunks opened and checked, the only ones a reader is given.
    plain: BTreeSet<u64>,
    /// Sealed, for an account that keeps media: the part a download carries on from.
    keep: Option<vector_core::resume::PartWriter>,
}

/// A sealed attachment's index, and how many of this reader's chunks make one of its chunks.
struct Seal {
    verifier: vector_core::streamable::Verifier,
    per: u64,
}

/// What a streamable attachment's message says of it.
pub struct Sealed {
    pub stream: vector_core::streamable::StreamRef,
    pub key: String,
    pub nonce: String,
    pub mime: Option<&'static str>,
}

/// One connection's place: the chunk it fills next, and when it last read.
struct Slot {
    id: u64,
    chunk: u64,
    used: Instant,
}

/// What a connection does next.
enum Want {
    Read,
    /// Past every window but still in a reader's way: unread, the host held back by TCP.
    Park,
    Close,
}

pub struct Stream<R: Ranges> {
    len: u64,
    mime: &'static str,
    expected: Option<String>,
    ranges: Arc<R>,
    state: Mutex<State>,
    arrived: Condvar,
    moved: Arc<tokio::sync::Notify>,
    seal: Option<Seal>,
    /// Every byte of the plaintext is in the part.
    whole: Arc<tokio::sync::Notify>,
    /// Bumped whenever the set of held chunks changes, so a painter recomputes only then.
    rev: std::sync::atomic::AtomicU64,
}

fn kind(head: &[u8]) -> Option<&'static str> {
    if head.len() >= 12 && &head[4..8] == b"ftyp" {
        Some(match &head[8..12] {
            b"qt  " => "video/quicktime", // i18n-exempt: MP4 brand
            [b'3', b'g', b'p', _] => "video/3gpp",
            [b'3', b'g', b'2', _] => "video/3gpp2",
            _ => "video/mp4",
        })
    } else if head.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        Some("video/webm")
    } else {
        None
    }
}

pub async fn open<R: Ranges>(ranges: R, expected: Option<String>) -> Result<Arc<Stream<R>>, Open> {
    let t0 = Instant::now();
    let first = ranges.get(0, HEAD).await.map_err(Open::Failed)?;
    let took = t0.elapsed().as_secs_f64().max(1e-3);
    let total = match first.total {
        Some(t) if first.ranged => t,
        _ => return Err(Open::NoRanges),
    };
    let mime = kind(&first.bytes).ok_or_else(|| Open::Failed(crate::t::embed_video_not_video().into()))?;
    let duration = ranges.duration_ms();
    let s = start(ranges, total, mime, expected.map(|e| e.to_ascii_lowercase()), None, first.bytes, took);
    if let Some(d) = duration {
        s.set_duration(d);
    }
    Ok(s)
}

/// A streamable attachment: its head and index first, so a bad index never plays a byte.
pub async fn open_sealed<R: Ranges>(ranges: R, sealed: Sealed) -> Result<Arc<Stream<R>>, Open> {
    let t0 = Instant::now();
    let head = sealed.stream.end().max(HEAD).div_ceil(CHUNK) * CHUNK;
    let first = ranges.get(0, head).await.map_err(Open::Failed)?;
    let took = t0.elapsed().as_secs_f64().max(1e-3);
    let total = match first.total {
        Some(t) if first.ranged => t,
        _ => return Err(Open::NoRanges),
    };
    let mut plain = first.bytes.clone();
    vector_core::streamable::decrypt_at_hex(&sealed.key, &sealed.nonce, 0, &mut plain).map_err(Open::Failed)?;
    let verifier = vector_core::streamable::Verifier::from_head(&sealed.stream, &plain, &sealed.key, &sealed.nonce).map_err(Open::Failed)?;
    // The blob is the plaintext and GCM's 16-byte tag: anything else is not this file.
    if verifier.len() + 16 != total {
        return Err(Open::Failed(crate::t::embed_video_fingerprint().into()));
    }
    let mime = sealed.mime.or_else(|| kind(&plain)).ok_or_else(|| Open::Failed(crate::t::embed_video_not_video().into()))?;
    drop(plain);
    let (len, duration) = (verifier.len(), verifier.index().duration_ms);
    let per = verifier.chunk_size() / CHUNK;
    let mut bytes = first.bytes;
    bytes.truncate(len as usize);
    let s = start(ranges, len, mime, None, Some(Seal { verifier, per }), bytes, took);
    if duration > 0 {
        s.set_duration(duration);
    }
    Ok(s)
}

fn start<R: Ranges>(ranges: R, total: u64, mime: &'static str, expected: Option<String>, seal: Option<Seal>, first: Vec<u8>, took: f64) -> Arc<Stream<R>> {
    let s = Arc::new(Stream {
        len: total,
        mime,
        expected,
        ranges: Arc::new(ranges),
        state: Mutex::new(State {
            chunks: BTreeMap::new(),
            heads: vec![Head { reader: None, at: 0, last: 0, span: Instant::now(), seen: Instant::now(), waiting: false }],
            error: None,
            duration_ms: None,
            rate: Some(first.len() as f64 / took),
            latency: Some(took * CHUNK as f64 / HEAD as f64),
            hashed: 0,
            hasher: None,
            lead: None,
            conns: Vec::new(),
            next_conn: 0,
            failures: 0,
            retry_at: None,
            plain: BTreeSet::new(),
            keep: None,
        }),
        arrived: Condvar::new(),
        moved: Arc::new(tokio::sync::Notify::new()),
        seal,
        whole: Arc::new(tokio::sync::Notify::new()),
        rev: std::sync::atomic::AtomicU64::new(0),
    });
    {
        let mut st = s.state.lock().unwrap_or_else(|e| e.into_inner());
        st.hasher = s.expected.as_ref().map(|_| vector_core::crypto::sha256::Sha256::new());
        s.store(&mut st, 0, first);
    }
    let weak = Arc::downgrade(&s);
    // spawn-detached: fills one web video's byte window; ends when the player lets it go.
    vector_core::rt::spawn(fetch_loop(weak));
    s
}

impl Stream<Web> {
    /// A playlist read as one file: only FFmpeg seeks in it without reading it through.
    pub fn segmented(&self) -> bool {
        Ranges::segmented(&*self.ranges)
    }

    /// A playlist's stated length, which the container's own index overstates by its start time.
    pub fn playlist_ms(&self) -> Option<u64> {
        self.ranges.duration_ms()
    }
}

impl<R: Ranges> Stream<R> {
    fn chunks(&self) -> u64 {
        self.len.div_ceil(CHUNK)
    }

    /// Chunk `i` is here and, sealed, opened.
    fn ready(&self, st: &State, i: u64) -> bool {
        st.chunks.contains_key(&i) && (self.seal.is_none() || st.plain.contains(&i))
    }

    /// Bytes to hold ahead of the read head: ten seconds of the clip, more while the link can't
    /// keep twice its bitrate or answers slowly.
    fn window(&self, st: &State) -> u64 {
        let Some(bitrate) = st.duration_ms.filter(|d| *d > 0).map(|d| self.len as f64 * 1000. / d as f64) else {
            return DEFAULT_WINDOW;
        };
        let mut secs = BASE_SECS;
        if let Some(rate) = st.rate {
            secs *= (2. * bitrate / rate.max(1.)).clamp(1., 3.);
        }
        if let Some(lat) = st.latency {
            secs += lat * 4.;
        }
        ((bitrate * secs.min(MAX_SECS)) as u64).max(2 * CHUNK)
    }

    /// The clip's length, which gives its bitrate and so the window's size in bytes.
    pub fn set_duration(&self, ms: u64) {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).duration_ms = Some(ms);
        self.moved.notify_one();
    }

    /// Bytes already here past `head`, up to the first gap.
    fn held_past(&self, st: &State, head: u64) -> u64 {
        let mut i = head / CHUNK;
        while self.ready(st, i) {
            i += 1;
        }
        (i * CHUNK).min(self.len).saturating_sub(head)
    }

    /// The reader furthest back: the picture at the playhead. The sound's decoder reads as far
    /// ahead as its window allows, so it waits at the download's edge even with plenty in hand.
    fn playhead(st: &State) -> Option<Option<std::thread::ThreadId>> {
        if let Some(lead) = st.lead
            && st.heads.iter().any(|h| h.reader == Some(lead))
        {
            return Some(Some(lead));
        }
        // Two readers can share a span's low end; the one whose last read is further back leads.
        st.heads.iter().min_by_key(|h| (h.at, h.last)).map(|h| h.reader)
    }

    /// The thread decoding the picture: in a file that keeps its sound apart, the sound's
    /// decoder can sit lower in one region while far ahead in time.
    pub fn lead(&self, reader: std::thread::ThreadId) {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).lead = Some(reader);
    }

    /// Only the playhead's reader waiting holds playback.
    fn playhead_waits(st: &State) -> bool {
        let p = Self::playhead(st);
        st.heads.iter().any(|h| Some(h.reader) == p && h.waiting)
    }

    /// Seconds of the clip already here past the playhead's reader, in its region nearest a gap.
    pub fn ahead_secs(&self) -> Option<f64> {
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let d = st.duration_ms.filter(|d| *d > 0)?;
        let p = Self::playhead(&st)?;
        let mine: Vec<&Head> = st.heads.iter().filter(|h| h.reader == p).collect();
        let held = |h: &&Head| self.held_past(&st, h.at).min(self.held_past(&st, h.last));
        // A region in hand to the file's end (the index a demuxer reads there) can't run dry.
        let open = |h: &&&Head| h.at + self.held_past(&st, h.at) < self.len;
        let held = mine.iter().filter(open).map(held).min().or_else(|| mine.iter().map(held).max())?;
        Some(held as f64 * d as f64 / 1000. / self.len as f64)
    }

    /// Changes whenever [`Stream::held`] could.
    pub fn rev(&self) -> u64 {
        self.rev.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Every stretch of the file in hand, as fractions of its length. A run under a megabyte
    /// that isn't the opening is an index or a stray read, not something that plays.
    pub fn held(&self) -> Vec<(f32, f32)> {
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let mut out: Vec<(f32, f32)> = Vec::new();
        let mut run: Option<(u64, u64)> = None;
        let mut flush = |run: &mut Option<(u64, u64)>| {
            if let Some((a, b)) = run.take()
                && (a == 0 || b - a >= 4)
            {
                let end = (b * CHUNK).min(self.len);
                out.push(((a * CHUNK) as f32 / self.len as f32, end as f32 / self.len as f32));
            }
        };
        for &i in st.chunks.keys().filter(|&&i| self.ready(&st, i)) {
            match &mut run {
                Some((_, b)) if *b == i => *b += 1,
                _ => {
                    flush(&mut run);
                    run = Some((i, i + 1));
                }
            }
        }
        flush(&mut run);
        out
    }

    /// Everything past every reader to the end is here.
    pub fn complete_ahead(&self) -> bool {
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        !st.heads.is_empty() && st.heads.iter().all(|h| (h.at / CHUNK..self.chunks()).all(|i| self.ready(&st, i)))
    }

    /// Back to the opening alone, fetching nothing until something reads again.
    pub fn rest(&self) {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.heads.clear();
        st.conns.clear();
        self.evict(&mut st);
    }

    /// The player moved: until the readers read again, nothing counts as buffered.
    pub fn sought(&self) {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.heads.retain(|h| h.waiting);
        self.moved.notify_one();
    }

    fn touch(&self, st: &mut State, offset: u64, waiting: bool) {
        let now = Instant::now();
        let me = std::thread::current().id();
        let near = self.window(st).max(REGION);
        let before = st.heads.len();
        // The opening's stand-in head goes once a real reader shows up. A head lapses once its
        // reader reads on elsewhere: one blocked, or holding still (a full frame queue, playback
        // not started), still needs every region it was reading.
        let blocked: Vec<_> = st.heads.iter().filter(|h| h.waiting).map(|h| h.reader).collect();
        let latest = |r: Option<std::thread::ThreadId>| {
            if r == Some(me) { now } else { st.heads.iter().filter(|h| h.reader == r).map(|h| h.seen).max().unwrap_or(now) }
        };
        let keep: Vec<bool> = st
            .heads
            .iter()
            .map(|h| {
                let last = latest(h.reader);
                h.reader.is_some()
                    && (blocked.contains(&h.reader) || now.duration_since(h.seen) < HEAD_LIFE || (last.duration_since(h.seen) < HEAD_LIFE && now.duration_since(last) < READER_LIFE))
            })
            .collect();
        let mut keep = keep.into_iter();
        st.heads.retain(|_| keep.next().unwrap_or(false));
        let pruned = st.heads.len() < before;
        let dist = |h: &Head| offset.abs_diff(h.at).min(offset.abs_diff(h.last));
        let mine = st.heads.iter().enumerate().filter(|(_, h)| h.reader == Some(me) && dist(h) <= near).min_by_key(|(_, h)| dist(h)).map(|(i, _)| i);
        // A thread blocks on one read at a time: its other regions aren't waiting.
        for h in st.heads.iter_mut().filter(|h| h.reader == Some(me)) {
            h.waiting = false;
        }
        match mine.map(|i| &mut st.heads[i]) {
            Some(h) => {
                if now.duration_since(h.span) > HEAD_SPAN {
                    (h.at, h.span) = (offset, now);
                } else {
                    h.at = h.at.min(offset);
                }
                (h.last, h.seen, h.waiting) = (offset, now, waiting);
            }
            None => st.heads.push(Head { reader: Some(me), at: offset, last: offset, span: now, seen: now, waiting }),
        }
        if pruned {
            self.evict(st);
        }
    }

    #[cfg(test)]
    pub fn ranges(&self) -> &R {
        &self.ranges
    }

    /// What a stuck read was waiting on: the heads, the connections and the gaps they chase.
    #[cfg(test)]
    fn dump(&self) -> String {
        let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let heads: Vec<String> = st.heads.iter().map(|h| format!("{:?}@{}..{}{}", h.reader, h.at / CHUNK, h.last / CHUNK, if h.waiting { " waiting" } else { "" })).collect(); // i18n-exempt: diagnostic log
        let conns: Vec<String> = st.conns.iter().map(|c| format!("#{}@{} read {:?} ago", c.id, c.chunk, c.used.elapsed())).collect(); // i18n-exempt: diagnostic log
        format!("heads {heads:?}, conns {conns:?}, gaps {:?}, failures {}, window {} chunks", self.gaps(&st), st.failures, self.window(&st) / CHUNK) // i18n-exempt: diagnostic log
    }

    /// A read is waiting on the network.
    pub fn starving(&self) -> bool {
        Self::playhead_waits(&self.state.lock().unwrap_or_else(|e| e.into_inner()))
    }

    pub fn error(&self) -> Option<String> {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).error.clone()
    }

    fn store(&self, st: &mut State, first: u64, bytes: Vec<u8>) {
        let n = bytes.len().div_ceil(CHUNK as usize) as u64;
        for (k, part) in bytes.chunks(CHUNK as usize).enumerate() {
            let i = first + k as u64;
            st.chunks.entry(i).or_insert_with(|| part.to_vec());
        }
        if n > 0 {
            self.open_sealed(st, first, first + n - 1);
            self.keep_along(st);
        }
        self.hash_along(st);
        self.evict(st);
        self.rev.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.arrived.notify_all();
    }

    /// Opens each of the index's chunks touching `first..=last` once all of it is here. One that
    /// fails its hash stops the clip: the host served something else.
    fn open_sealed(&self, st: &mut State, first: u64, last: u64) {
        let Some(seal) = &self.seal else { return };
        for g in first / seal.per..=last / seal.per {
            let (lo, hi) = (g * seal.per, ((g + 1) * seal.per).min(self.chunks()));
            if st.plain.contains(&lo) || !(lo..hi).all(|i| st.chunks.contains_key(&i)) {
                continue;
            }
            let mut buf = if hi - lo == 1 {
                st.chunks.remove(&lo).unwrap_or_default()
            } else {
                let mut b = Vec::with_capacity(seal.verifier.chunk_size() as usize);
                for i in lo..hi {
                    b.extend_from_slice(&st.chunks.remove(&i).unwrap_or_default());
                }
                b
            };
            if seal.verifier.open(g, &mut buf).is_err() {
                st.error = Some(crate::t::embed_video_fingerprint().into());
                return;
            }
            if hi - lo == 1 {
                st.chunks.insert(lo, buf);
                st.plain.insert(lo);
            } else {
                for (k, part) in buf.chunks(CHUNK as usize).enumerate() {
                    st.chunks.insert(lo + k as u64, part.to_vec());
                    st.plain.insert(lo + k as u64);
                }
            }
        }
    }

    /// The whole plaintext of a sealed file: what the player holds is used as it is, and only
    /// the rest is fetched. `step(done, total)` returning false stops it.
    pub async fn complete(&self, mut step: impl FnMut(u64, u64) -> bool) -> Result<Vec<u8>, String> {
        /// Most one request asks for, so progress moves and a stop is heard.
        const RUN: u64 = 4 * 1024 * 1024;
        let seal = self.seal.as_ref().ok_or("not sealed")?; // i18n-exempt: developer error
        let per = seal.per;
        let groups = self.chunks().div_ceil(per);
        let span = per * CHUNK;
        let mut out = Vec::with_capacity(self.len as usize);
        let held = |st: &State, g: u64| (g * per..((g + 1) * per).min(self.chunks())).all(|i| self.ready(st, i));
        let mut g = 0;
        while g < groups {
            if !step(out.len() as u64, self.len) {
                return Err("stopped".into()); // i18n-exempt: developer error
            }
            let end = {
                let st = self.state.lock().unwrap_or_else(|e| e.into_inner());
                if held(&st, g) {
                    for i in g * per..((g + 1) * per).min(self.chunks()) {
                        out.extend_from_slice(&st.chunks[&i]);
                    }
                    g += 1;
                    continue;
                }
                let mut end = g + 1;
                while end < groups && (end - g) * span < RUN && !held(&st, end) {
                    end += 1;
                }
                end
            };
            let (from, to) = (g * span, (end * span).min(self.len));
            let mut got = self.ranges.get(from, to).await?;
            if !got.ranged || got.bytes.len() < (to - from) as usize {
                return Err(crate::t::embed_video_short_range().into());
            }
            got.bytes.truncate((to - from) as usize);
            for (k, part) in got.bytes.chunks_mut(span as usize).enumerate() {
                let mut buf = part.to_vec();
                seal.verifier.open(g + k as u64, &mut buf).map_err(|_| crate::t::embed_video_fingerprint().to_string())?;
                out.extend_from_slice(&buf);
            }
            g = end;
        }
        step(out.len() as u64, self.len);
        Ok(out)
    }

    /// Hand the part over to a download: two writers would corrupt it.
    pub fn stop_keeping(&self) {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).keep = None;
    }

    /// Writes the opened chunks on from the part's end, sealed again: the blob's own bytes.
    fn keep_along(&self, st: &mut State) {
        let State { keep, chunks, plain, .. } = st;
        let (Some(seal), Some(w)) = (&self.seal, keep.as_mut()) else { return };
        while w.at() < self.len {
            let (i, off) = (w.at() / CHUNK, (w.at() % CHUNK) as usize);
            let Some(c) = chunks.get(&i).filter(|_| plain.contains(&i)) else { break };
            let mut b = c[off..].to_vec();
            if let Err(e) = seal.verifier.seal_at(w.at(), &mut b).and_then(|_| w.write(&b)) {
                log::warn!("[stream] keeping it: {e}");
                *keep = None;
                return;
            }
        }
        if w.at() >= self.len {
            *keep = None;
            self.whole.notify_one();
        }
    }

    /// Keep what plays in the attachment's part, so the download after only finishes it.
    pub fn keep_into(&self, w: vector_core::resume::PartWriter) {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.keep = Some(w);
        self.keep_along(&mut st);
    }

    /// Resolves once every byte has gone into the part.
    pub fn whole(&self) -> Arc<tokio::sync::Notify> {
        self.whole.clone()
    }

    /// Hashed only while every byte arrives in order; a mismatch stops the clip.
    fn hash_along(&self, st: &mut State) {
        let Some(want) = self.expected.as_ref() else { return };
        if st.hasher.is_none() {
            return;
        }
        while st.hashed < self.len
            && let Some(c) = st.chunks.get(&(st.hashed / CHUNK))
        {
            if let Some(h) = st.hasher.as_mut() {
                h.update(c);
            }
            st.hashed += c.len() as u64;
        }
        if st.hashed >= self.len
            && let Some(h) = st.hasher.take()
        {
            let got: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
            if &got != want {
                st.error = Some(crate::t::embed_video_fingerprint().into());
            }
        }
    }

    /// What no reader needs goes: far behind each, or past twice the window ahead. The opening
    /// stays, as players re-read the header on a seek.
    fn evict(&self, st: &mut State) {
        let behind = KEEP_BEHIND / CHUNK;
        let ahead = self.window(st).div_ceil(CHUNK) * 2 + 1;
        let unhashed = st.hasher.is_some().then(|| st.hashed / CHUNK);
        let heads: Vec<u64> = st.heads.iter().flat_map(|h| [h.at / CHUNK, h.last / CHUNK]).collect();
        let needed = |i: u64| i < HEAD / CHUNK || heads.iter().any(|&h| i + behind >= h && i <= h + ahead);
        let mut drop: Vec<u64> = st.chunks.keys().copied().filter(|&i| !needed(i)).collect();
        // Sealed, an index chunk is opened whole, so its pieces go together.
        if let Some(seal) = self.seal.as_ref().filter(|s| s.per > 1) {
            let groups: BTreeSet<u64> = drop.iter().map(|i| i / seal.per).collect();
            drop = groups.into_iter().flat_map(|g| g * seal.per..((g + 1) * seal.per).min(self.chunks())).collect();
        }
        if !drop.is_empty() {
            self.rev.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        for i in drop {
            st.chunks.remove(&i);
            st.plain.remove(&i);
            // A hole now precedes chunks not yet hashed: the in-order hash can't finish.
            if unhashed.is_some_and(|h| i >= h) {
                st.hasher = None;
            }
        }
    }

    /// The chunks to fetch next, a reader's first gap each: a waiting read (the playhead's
    /// first), then the playhead's regions, least in hand first, then the other readers'.
    fn gaps(&self, st: &State) -> Vec<u64> {
        let window = self.window(st);
        let gap = |from: u64| {
            let end = ((from + window).div_ceil(CHUNK)).min(self.chunks());
            (from / CHUNK..end).find(|i| !st.chunks.contains_key(i))
        };
        let p = Self::playhead(st);
        let mut heads: Vec<&Head> = st.heads.iter().collect();
        heads.sort_by_key(|h| (!h.waiting, Some(h.reader) != p, self.held_past(st, h.at)));
        let mut out: Vec<u64> = Vec::new();
        for g in heads.into_iter().filter_map(|h| if h.waiting { gap(h.last).or_else(|| gap(h.at)) } else { gap(h.at) }) {
            if !out.contains(&g) {
                out.push(g);
            }
        }
        out
    }

    /// Whether connection `id`, about to fill `chunk`, reads on, waits, or goes.
    fn want(&self, st: &State, id: u64, chunk: u64) -> Want {
        if chunk >= self.chunks() || !st.conns.iter().any(|c| c.id == id) {
            return Want::Close;
        }
        let have = |k: u64| st.chunks.contains_key(&k);
        // Another connection just ahead has everything between: from here it would read the same.
        if have(chunk) && st.conns.iter().any(|o| o.id != id && o.chunk > chunk && o.chunk <= chunk + READ_THROUGH + 1 && (chunk..o.chunk).all(have)) {
            return Want::Close;
        }
        let window = self.window(st).div_ceil(CHUNK);
        let (mut inside, mut beyond) = (false, false);
        for h in &st.heads {
            let lo = (h.at / CHUNK).saturating_sub(1);
            let hi = h.at.max(h.last) / CHUNK + window;
            inside |= chunk >= lo && chunk < hi;
            beyond |= chunk >= hi && chunk < hi + window;
        }
        let end = (chunk + READ_THROUGH + 1).min(self.chunks());
        if inside && (chunk..end).any(|k| !have(k)) {
            Want::Read
        } else if beyond && !have(chunk) {
            Want::Park
        } else {
            Want::Close
        }
    }

    /// A smoothed throughput (bytes/s) or time to first byte (s) sample.
    fn measured(&self, rate: Option<f64>, latency: Option<f64>) {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(r) = rate {
            st.rate = Some(st.rate.map_or(r, |old| old * 0.7 + r * 0.3));
        }
        if let Some(l) = latency {
            st.latency = Some(st.latency.map_or(l, |old| old * 0.7 + l * 0.3));
        }
    }

    fn fail(&self, e: String) {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).error = Some(e);
        self.arrived.notify_all();
    }
}

/// Opens a connection at each reader's gap no open one covers, without waiting on any: a slow
/// host answering one range must not hold up another the playhead needs.
async fn fetch_loop<R: Ranges>(weak: Weak<Stream<R>>) {
    loop {
        let Some(s) = weak.upgrade() else { return };
        let unread;
        {
            let mut st = s.state.lock().unwrap_or_else(|e| e.into_inner());
            if st.error.is_some() {
                return;
            }
            // Opened on sight, a sealed clip holds its head alone until something reads it.
            unread = s.seal.is_some() && st.heads.iter().all(|h| h.reader.is_none());
            if !unread && st.retry_at.is_none_or(|t| Instant::now() >= t) {
                let top: Vec<u64> = s.gaps(&st).into_iter().take(CONNS).collect();
                let covers = |c: &Slot, g: u64| c.chunk <= g && g - c.chunk <= READ_THROUGH;
                for &g in &top {
                    if st.conns.iter().any(|c| covers(c, g)) {
                        continue;
                    }
                    if st.conns.len() >= CONNS {
                        let spare = st.conns.iter().enumerate().filter(|(_, c)| !top.iter().any(|&t| covers(c, t))).min_by_key(|(_, c)| c.used).map(|(i, _)| i);
                        let Some(i) = spare else { break };
                        st.conns.swap_remove(i);
                    }
                    let id = st.next_conn;
                    st.next_conn += 1;
                    st.conns.push(Slot { id, chunk: g, used: Instant::now() });
                    // spawn-detached: one connection of a web video; it holds the stream only weakly and ends when the stream or its slot goes.
                    vector_core::rt::spawn(connection(weak.clone(), s.ranges.clone(), id, g));
                }
            }
        }
        let moved = s.moved.clone();
        drop(s);
        // Every read and the stream's drop wake it, so an unread clip costs no timer.
        if unread {
            moved.notified().await;
        } else {
            let _ = vector_core::rt::time::timeout(Duration::from_millis(100), moved.notified()).await;
        }
    }
}

/// One range read on while a reader needs it, storing each chunk as it fills.
async fn connection<R: Ranges>(weak: Weak<Stream<R>>, ranges: Arc<R>, id: u64, start: u64) {
    let opened = Instant::now();
    let opening = vector_core::rt::time::timeout(NO_PROGRESS, ranges.from(start * CHUNK)).await;
    drop(ranges);
    let mut body = match opening {
        Ok(Ok(body)) => body,
        Ok(Err(e)) => return failed(&weak, id, e),
        Err(_) => return failed(&weak, id, crate::t::embed_video_host_silent().into()),
    };
    let (mut chunk, mut buf, mut used, mut answered) = (start, Vec::new(), opened, false);
    // Bytes and time spent waiting on the body since the last rate sample.
    let mut tally = (0usize, Duration::ZERO);
    loop {
        let Some(s) = weak.upgrade() else { return };
        let want = s.want(&s.state.lock().unwrap_or_else(|e| e.into_inner()), id, chunk);
        match want {
            Want::Read => {}
            Want::Park => {
                drop(s);
                vector_core::rt::time::sleep(Duration::from_millis(100)).await;
                continue;
            }
            Want::Close => return s.state.lock().unwrap_or_else(|e| e.into_inner()).conns.retain(|c| c.id != id),
        }
        drop(s);
        // One left unread a while may have been closed by the host: that is no failure.
        let parked = used.elapsed() > PARKED;
        let t0 = Instant::now();
        let piece = vector_core::rt::time::timeout(NO_PROGRESS, body.next()).await;
        let waited = t0.elapsed();
        used = Instant::now();
        let Some(s) = weak.upgrade() else { return };
        let bytes = match piece {
            Ok(Ok(Some(bytes))) => bytes,
            Ok(Ok(None)) => return s.state.lock().unwrap_or_else(|e| e.into_inner()).conns.retain(|c| c.id != id),
            Ok(Err(_)) | Err(_) if parked => return s.state.lock().unwrap_or_else(|e| e.into_inner()).conns.retain(|c| c.id != id),
            Ok(Err(e)) => return failed(&weak, id, e),
            Err(_) => return failed(&weak, id, crate::t::embed_video_host_stalled().into()),
        };
        if !answered {
            answered = true;
            s.measured(None, Some(opened.elapsed().as_secs_f64()));
        } else if !parked {
            tally = (tally.0 + bytes.len(), tally.1 + waited);
        }
        if tally.0 as u64 >= CHUNK {
            s.measured(Some(tally.0 as f64 / tally.1.as_secs_f64().max(1e-3)), None);
            tally = (0, Duration::ZERO);
        }
        buf.extend_from_slice(&bytes);
        let mut st = s.state.lock().unwrap_or_else(|e| e.into_inner());
        // Its slot gone (a rest), what it holds would only refill what was let go.
        if !st.conns.iter().any(|c| c.id == id) {
            return;
        }
        st.failures = 0;
        loop {
            let need = (s.len - (chunk * CHUNK).min(s.len)).min(CHUNK) as usize;
            if need == 0 || buf.len() < need {
                break;
            }
            let rest = buf.split_off(need);
            let whole = std::mem::replace(&mut buf, rest);
            s.store(&mut st, chunk, whole);
            chunk += 1;
        }
        if let Some(c) = st.conns.iter_mut().find(|c| c.id == id) {
            (c.chunk, c.used) = (chunk, used);
        }
    }
}

impl<R: Ranges> Drop for Stream<R> {
    fn drop(&mut self) {
        self.state.get_mut().unwrap_or_else(|e| e.into_inner()).keep = None;
        self.whole.notify_one();
        self.moved.notify_one();
    }
}

/// A failed connection: the next waits a little, and a few in a row stop the clip.
fn failed<R: Ranges>(weak: &Weak<Stream<R>>, id: u64, e: String) {
    let Some(s) = weak.upgrade() else { return };
    let mut st = s.state.lock().unwrap_or_else(|e| e.into_inner());
    st.conns.retain(|c| c.id != id);
    st.failures += 1;
    if st.failures >= ATTEMPTS {
        drop(st);
        s.fail(e);
        return;
    }
    st.retry_at = Some(Instant::now() + Duration::from_millis(500 * st.failures as u64));
}

impl<R: Ranges> vector_core::media::MediaSource for Stream<R> {
    fn len(&self) -> u64 {
        self.len
    }

    fn mime(&self) -> &str {
        self.mime
    }

    fn remote(&self) -> bool {
        true
    }

    fn seek_afresh(&self) -> bool {
        self.ranges.segmented()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> std::io::Result<usize> {
        if offset >= self.len || buf.is_empty() {
            return Ok(0);
        }
        let want = buf.len().min((self.len - offset) as usize);
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        self.touch(&mut st, offset, false);
        self.moved.notify_one();
        let mut done = 0usize;
        // Measured, not counted: every arriving chunk wakes this wait.
        let mut began = None;
        while done < want {
            let at = offset + done as u64;
            let (i, off) = (at / CHUNK, (at % CHUNK) as usize);
            if let Some(c) = st.chunks.get(&i).filter(|_| self.seal.is_none() || st.plain.contains(&i)) {
                let n = (c.len() - off).min(want - done);
                buf[done..done + n].copy_from_slice(&c[off..off + n]);
                done += n;
                continue;
            }
            if let Some(e) = &st.error {
                return Err(std::io::Error::other(e.clone()));
            }
            if began.get_or_insert_with(Instant::now).elapsed() >= READ_TIMEOUT {
                return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, crate::t::embed_video_stopped_loading().to_string()));
            }
            self.touch(&mut st, at, true);
            self.moved.notify_one();
            let step = Duration::from_millis(250);
            st = self.arrived.wait_timeout(st, step).unwrap_or_else(|e| e.into_inner()).0;
        }
        if began.is_some() {
            self.touch(&mut st, offset + done as u64, false);
        }
        Ok(done)
    }
}

/// Ranges of a web video, through the account's transport like any other media.
pub struct Web {
    url: String,
    client: vector_core::net::HttpClient,
    /// Where a direct request was redirected: asked there from then on, as every connection
    /// would otherwise pay the redirect's round trip again.
    pinned: Mutex<Option<String>>,
    settled: std::sync::atomic::AtomicBool,
    /// An HLS playlist, read as one MP4 once its index is made.
    playlist: Option<tokio::sync::OnceCell<Arc<super::hls::Hls>>>,
}

impl Web {
    pub fn new(url: &str) -> Result<Self, String> {
        vector_core::net::validate_url_not_private(url).map_err(str::to_string)?;
        // Ranges left unread hold the host back by TCP; on a shared HTTP/2 connection they would
        // fill the window the range being read needs.
        let client = vector_core::net::build_http_client_with_options(None, Some(vector_core::net::transfer_stall()), true)?.http1_only();
        let playlist = super::hls::is_playlist(url).then(Default::default);
        Ok(Self { url: url.to_string(), client, pinned: Mutex::new(None), settled: Default::default(), playlist })
    }

    async fn hls(&self) -> Option<Result<Arc<super::hls::Hls>, String>> {
        let cell = self.playlist.as_ref()?;
        Some(cell.get_or_try_init(|| async { super::hls::Hls::open(&self.client, &self.url).await.map(Arc::new) }).await.cloned())
    }

    async fn ranged(&self, range: String) -> Result<vector_core::net::Resp, String> {
        let pinned = self.pinned.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let url = pinned.as_deref().unwrap_or(&self.url);
        let resp = vector_core::net::proxied_request(&self.client, reqwest::Method::GET, url)
            .await
            .header(reqwest::header::RANGE, range)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if resp.status() == reqwest::StatusCode::PARTIAL_CONTENT && !self.settled.swap(true, std::sync::atomic::Ordering::Relaxed) {
            let landed = resp.url().as_str();
            // Through a proxy the proxy follows it; only a direct hop is pinned.
            if landed != self.url
                && landed.starts_with("https://")
                && !vector_core::net::egress(&self.url).await.proxied()
                && vector_core::net::validate_url_not_private(landed).is_ok()
            {
                *self.pinned.lock().unwrap_or_else(|e| e.into_inner()) = Some(landed.to_string());
            }
        }
        Ok(resp)
    }
}

pub enum WebBody {
    File(vector_core::net::Resp),
    Playlist { hls: Arc<super::hls::Hls>, client: vector_core::net::HttpClient, at: u64, open: Option<(usize, u64, vector_core::net::Resp)> },
}

impl Body for WebBody {
    async fn next(&mut self) -> Result<Option<Vec<u8>>, String> {
        match self {
            WebBody::File(resp) => resp.chunk().await.map(|b| b.map(|b| b.to_vec())).map_err(|e| e.to_string()),
            WebBody::Playlist { hls, client, at, open } => {
                let piece = hls.next(client, *at, CHUNK, open).await?;
                *at += piece.len() as u64;
                Ok((!piece.is_empty()).then_some(piece))
            }
        }
    }
}

impl Ranges for Web {
    type Body = WebBody;

    fn duration_ms(&self) -> Option<u64> {
        self.playlist.as_ref()?.get().map(|h| h.duration_ms)
    }

    fn segmented(&self) -> bool {
        self.playlist.is_some()
    }

    async fn from(&self, start: u64) -> Result<WebBody, String> {
        if let Some(hls) = self.hls().await {
            return Ok(WebBody::Playlist { hls: hls?, client: self.client.clone(), at: start, open: None });
        }
        let resp = self.ranged(format!("bytes={start}-")).await?;
        match resp.status() {
            reqwest::StatusCode::PARTIAL_CONTENT => Ok(WebBody::File(resp)),
            s if s.is_success() => Err(crate::t::embed_video_no_ranges().into()),
            s => Err(crate::t::embed_video_host_status(s.to_string()).to_string()),
        }
    }

    async fn get(&self, start: u64, end: u64) -> Result<Got, String> {
        if let Some(hls) = self.hls().await {
            let hls = hls?;
            let bytes = hls.read(&self.client, start, end).await?;
            return Ok(Got { bytes, total: Some(hls.len()), ranged: true });
        }
        let resp = self.ranged(format!("bytes={start}-{}", end - 1)).await?;
        let status = resp.status();
        if status != reqwest::StatusCode::PARTIAL_CONTENT {
            // A whole file isn't read here: the caller falls back to downloading it.
            return if status.is_success() {
                Ok(Got { bytes: Vec::new(), total: resp.content_length(), ranged: false })
            } else {
                Err(crate::t::embed_video_host_status(status.to_string()).to_string())
            };
        }
        let total = resp
            .headers()
            .get(reqwest::header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit('/').next())
            .and_then(|t| t.parse().ok());
        let bytes = resp.bytes().await.map_err(|e| e.to_string())?;
        // A file shorter than the range asked for answers with all it has.
        let to_end = total.is_some_and(|t: u64| start + bytes.len() as u64 == t && t < end);
        if bytes.len() as u64 != end - start && !to_end {
            return Err(crate::t::embed_video_short_range().into());
        }
        Ok(Got { bytes: bytes.into(), total, ranged: true })
    }
}

/// A streamable attachment's stream, from its host or the first mirror that serves ranges. An
/// account that keeps media keeps what plays, and the download after fetches only the rest.
pub async fn open_attachment(chat: String, msg: String, att: vector_core::types::Attachment) -> Result<Arc<Stream<Web>>, String> {
    let s = open_any(&att).await?;
    if vector_core::media::keep_media() {
        match vector_core::resume::PartWriter::open(&att.id, s.len + 16) {
            Ok(w) => {
                let whole = s.whole();
                s.keep_into(w);
                let id = att.id.clone();
                let len = s.len;
                vector_core::db::spawn_bound(async move {
                    whole.notified().await;
                    // Woken by the player letting go too: only a whole part finishes.
                    let part = vector_core::resume::part_for(&id).ok();
                    if part.and_then(|p| vector_core::resume::read_checkpoint(&p)).is_some_and(|c| c.offset >= len) {
                        super::attachments::download(chat, msg, id, true).await;
                    }
                });
            }
            Err(e) => log::warn!("[stream] not kept: {e}"),
        }
    }
    Ok(s)
}

async fn open_any(att: &vector_core::types::Attachment) -> Result<Arc<Stream<Web>>, String> {
    let (stream, _) = att.stream.as_deref().and_then(vector_core::streamable::parse_attachment_value).ok_or("no stream index")?; // i18n-exempt: developer error
    let mime = Some(vector_core::crypto::mime_from_extension(&att.extension)).filter(|m| *m != "application/octet-stream");
    let mut why = String::from(crate::t::embed_video_no_ranges());
    for url in att.all_urls().filter(|u| u.starts_with("https://")) {
        let sealed = Sealed { stream, key: att.key.clone(), nonce: att.nonce.clone(), mime };
        match open_sealed(Web::new(url)?, sealed).await {
            Ok(s) => return Ok(s),
            Err(Open::NoRanges) => {}
            Err(Open::Failed(e)) => {
                log::warn!("[stream] {url}: {e}");
                why = e;
            }
        }
    }
    Err(why)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Seek, SeekFrom};
    use vector_core::media::MediaSource;

    /// A file in memory, served as ranges at `bps` bytes a second after `latency`.
    struct Mem {
        bytes: Arc<Vec<u8>>,
        ranged: bool,
        bps: Option<f64>,
        latency: Duration,
        served: Arc<std::sync::atomic::AtomicU64>,
        opened: std::sync::atomic::AtomicU32,
        /// The offset of every piece served, to find a byte fetched twice.
        pieces: Arc<Mutex<Vec<u64>>>,
        /// A range from this offset on takes this much longer to answer.
        slow_from: Option<(u64, Duration)>,
    }

    struct MemBody {
        bytes: Arc<Vec<u8>>,
        at: usize,
        bps: Option<f64>,
        served: Arc<std::sync::atomic::AtomicU64>,
        pieces: Arc<Mutex<Vec<u64>>>,
    }

    impl Body for MemBody {
        async fn next(&mut self) -> Result<Option<Vec<u8>>, String> {
            let end = (self.at + 64 * 1024).min(self.bytes.len());
            if self.at >= end {
                return Ok(None);
            }
            let part = self.bytes[self.at..end].to_vec();
            if let Some(bps) = self.bps {
                vector_core::rt::time::sleep(Duration::from_secs_f64(part.len() as f64 / bps)).await;
            }
            self.pieces.lock().unwrap_or_else(|e| e.into_inner()).push(self.at as u64);
            self.at = end;
            self.served.fetch_add(part.len() as u64, std::sync::atomic::Ordering::Relaxed);
            Ok(Some(part))
        }
    }

    impl Ranges for Mem {
        type Body = MemBody;

        async fn from(&self, start: u64) -> Result<MemBody, String> {
            self.opened.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            vector_core::rt::time::sleep(self.latency).await;
            if let Some((at, extra)) = self.slow_from
                && start >= at
            {
                vector_core::rt::time::sleep(extra).await;
            }
            Ok(MemBody { bytes: self.bytes.clone(), at: start as usize, bps: self.bps, served: self.served.clone(), pieces: self.pieces.clone() })
        }

        async fn get(&self, start: u64, end: u64) -> Result<Got, String> {
            vector_core::rt::time::sleep(self.latency).await;
            if !self.ranged {
                return Ok(Got { bytes: Vec::new(), total: Some(self.bytes.len() as u64), ranged: false });
            }
            let part = self.bytes[start as usize..(end as usize).min(self.bytes.len())].to_vec();
            if let Some(bps) = self.bps {
                vector_core::rt::time::sleep(Duration::from_secs_f64(part.len() as f64 / bps)).await;
            }
            self.served.fetch_add(part.len() as u64, std::sync::atomic::Ordering::Relaxed);
            Ok(Got { bytes: part, total: Some(self.bytes.len() as u64), ranged: true })
        }
    }

    fn video(len: usize) -> Vec<u8> {
        let mut v: Vec<u8> = (0..len).map(|i| (i * 31 % 251) as u8).collect();
        v[4..12].copy_from_slice(b"ftypisom");
        v
    }

    fn mem(bytes: Vec<u8>) -> Mem {
        Mem { bytes: Arc::new(bytes), ranged: true, bps: None, latency: Duration::ZERO, served: Default::default(), opened: Default::default(), pieces: Default::default(), slow_from: None }
    }

    fn sha(b: &[u8]) -> String {
        vector_core::crypto::sha256_hex(b)
    }

    fn rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap()
    }

    #[test]
    fn reads_the_whole_file_in_order_and_checks_its_hash() {
        let rt = rt();
        let v = video(5 * 1024 * 1024 + 123);
        let s = rt.block_on(open(mem(v.clone()), Some(sha(&v)))).ok().unwrap();
        s.set_duration(20_000);
        let src: Arc<dyn MediaSource> = s.clone();
        let mut r = vector_core::media::reader(src);
        let mut out = Vec::new();
        r.read_to_end(&mut out).unwrap();
        assert_eq!(out, v);
        assert!(s.error().is_none());
    }

    #[test]
    fn a_wrong_hash_stops_the_clip_once_every_byte_is_in() {
        let rt = rt();
        let v = video(1024 * 1024);
        let s = rt.block_on(open(mem(v.clone()), Some("00".repeat(32)))).ok().unwrap();
        let src: Arc<dyn MediaSource> = s.clone();
        let mut r = vector_core::media::reader(src);
        let mut out = Vec::new();
        assert!(r.read_to_end(&mut out).is_err() || s.error().is_some());
    }

    #[test]
    fn held_lists_every_stretch_in_hand_and_follows_what_is_dropped() {
        let rt = rt();
        let v = video(40 * 1024 * 1024);
        let s = rt.block_on(open(mem(v.clone()), None)).ok().unwrap();
        s.set_duration(80_000);
        let rev = s.rev();
        let first = s.held();
        assert!(first.first().is_some_and(|&(a, _)| a == 0.), "{first:?}");
        let src: Arc<dyn MediaSource> = s.clone();
        let mut r = vector_core::media::reader(src);
        r.seek(SeekFrom::Start(30 * 1024 * 1024)).unwrap();
        r.read_exact(&mut [0u8; 300_000]).unwrap();
        assert!(s.rev() != rev);
        let far = (30. * 1024. * 1024. / v.len() as f32) as f32;
        // The window fills behind the read; a short run isn't listed until it grows.
        let t0 = Instant::now();
        while !s.held().iter().any(|&(a, b)| a <= far && b > far) && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        let runs = s.held();
        assert!(runs.iter().any(|&(a, b)| a <= far && b > far), "{runs:?}");
        assert!(runs.iter().all(|&(a, b)| 0. <= a && a < b && b <= 1.));
        s.rest();
        assert!(s.held().iter().all(|&(_, b)| b < 0.05), "{:?}", s.held());
    }

    #[test]
    fn seeks_read_the_right_bytes_and_keep_memory_bounded() {
        let rt = rt();
        let v = video(40 * 1024 * 1024);
        let s = rt.block_on(open(mem(v.clone()), None)).ok().unwrap();
        s.set_duration(80_000);
        let src: Arc<dyn MediaSource> = s.clone();
        let mut r = vector_core::media::reader(src);
        for at in [30 * 1024 * 1024u64, 1024, 20 * 1024 * 1024, 39 * 1024 * 1024, 5_000_000] {
            r.seek(SeekFrom::Start(at)).unwrap();
            let mut b = vec![0u8; 300_000];
            r.read_exact(&mut b).unwrap();
            assert_eq!(&b[..], &v[at as usize..at as usize + 300_000]);
        }
        // Past a head's life, a read leaves only its own window held.
        std::thread::sleep(HEAD_LIFE + Duration::from_millis(200));
        r.seek(SeekFrom::Start(5_000_000)).unwrap();
        r.read_exact(&mut [0u8; 1024]).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        let held: u64 = s.state.lock().unwrap_or_else(|e| e.into_inner()).chunks.values().map(|c| c.len() as u64).sum();
        // Window (10 s of a 4 Mbit/s clip ≈ 5 MB) twice, plus what sits behind and the opening.
        assert!(held < 16 * 1024 * 1024, "held {held}");
    }

    #[test]
    fn a_seek_moves_its_readers_head_and_waiting_there_starves() {
        let rt = rt();
        let v = video(40 * 1024 * 1024);
        let mut m = mem(v.clone());
        m.bps = Some(1024. * 1024.);
        let s = rt.block_on(open(m, None)).ok().unwrap();
        s.set_duration(80_000);
        let src: Arc<dyn MediaSource> = s.clone();
        let far = 30 * 1024 * 1024usize;
        let (went, gone) = std::sync::mpsc::channel();
        let reader = crate::thread::spawn(move || {
            let mut r = vector_core::media::reader(src);
            r.read_exact(&mut [0u8; 1024]).unwrap();
            went.send(()).unwrap();
            r.seek(SeekFrom::Start(far as u64)).unwrap();
            let mut b = vec![0u8; 4096];
            r.read_exact(&mut b).unwrap();
            b
        });
        gone.recv().unwrap();
        let t0 = Instant::now();
        while !s.starving() && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(s.starving(), "a read blocked at the new spot holds playback");
        assert_eq!(s.state.lock().unwrap_or_else(|e| e.into_inner()).heads.iter().filter(|h| h.waiting).count(), 1, "only the read at the new spot waits");
        assert_eq!(&reader.join().unwrap()[..], &v[far..far + 4096]);
        assert!(!s.starving());
        s.sought();
        assert_eq!(s.ahead_secs(), None);
        assert!(!s.complete_ahead());
    }

    #[test]
    fn a_host_slow_to_answer_pays_its_delay_once() {
        let rt = rt();
        let mut m = mem(video(40 * 1024 * 1024));
        m.latency = Duration::from_secs(1);
        let s = rt.block_on(open(m, None)).ok().unwrap();
        s.set_duration(80_000);
        std::thread::sleep(Duration::from_millis(2500));
        // One connection reads on: the window is in hand after a single round trip.
        let held: u64 = s.state.lock().unwrap_or_else(|e| e.into_inner()).chunks.values().map(|c| c.len() as u64).sum();
        assert!(held >= 5 * 1024 * 1024, "held {held}");
        assert_eq!(s.ranges().opened.load(std::sync::atomic::Ordering::Relaxed), 1);
    }

    #[test]
    fn a_reader_in_two_distant_regions_fetches_each_byte_once() {
        let rt = rt();
        let gap = 90 * 1024 * 1024u64;
        let v = video(120 * 1024 * 1024);
        let mut m = mem(v.clone());
        m.bps = Some(4. * 1024. * 1024.);
        m.latency = Duration::from_millis(200);
        let pieces = m.pieces.clone();
        let s = rt.block_on(open(m, None)).ok().unwrap();
        s.set_duration(120_000);
        let src: Arc<dyn MediaSource> = s.clone();
        // The sound for each moment sits 90 MB before its picture; the demuxer reads them in turn.
        let read = |a: u64, len: u64| {
            let mut r = vector_core::media::reader(src.clone());
            let mut b = vec![0u8; 256 * 1024];
            let mut off = 0;
            while off < len {
                for at in [a + off, a + gap + off] {
                    r.seek(SeekFrom::Start(at)).unwrap();
                    r.read_exact(&mut b).unwrap_or_else(|e| panic!("{e} at {at}: {}", s.dump()));
                    assert_eq!(&b[..], &v[at as usize..at as usize + b.len()]);
                }
                off += b.len() as u64;
            }
        };
        let t0 = Instant::now();
        read(1024 * 1024, 6 * 1024 * 1024);
        s.sought();
        read(20 * 1024 * 1024, 6 * 1024 * 1024);
        assert!(t0.elapsed() < Duration::from_secs(20), "took {:?}", t0.elapsed());
        let mut seen = pieces.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let all = seen.len();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), all, "a piece was fetched twice");
        assert!(s.ranges().opened.load(std::sync::atomic::Ordering::Relaxed) <= 6);
    }

    #[test]
    fn the_playheads_range_never_waits_behind_a_slow_answer_elsewhere() {
        let rt = rt();
        let v = video(60 * 1024 * 1024);
        let mut m = mem(v.clone());
        m.slow_from = Some((40 * 1024 * 1024, Duration::from_secs(3)));
        let s = rt.block_on(open(m, None)).ok().unwrap();
        s.set_duration(120_000);
        let src: Arc<dyn MediaSource> = s.clone();
        // Another reader asks far ahead, where the host takes seconds to answer.
        let far = src.clone();
        let other = crate::thread::spawn(move || {
            let mut r = vector_core::media::reader(far);
            r.seek(SeekFrom::Start(50 * 1024 * 1024)).unwrap();
            r.read_exact(&mut [0u8; 4096]).unwrap();
        });
        std::thread::sleep(Duration::from_millis(200));
        let t0 = Instant::now();
        let at = 10 * 1024 * 1024usize;
        let mut r = vector_core::media::reader(src);
        r.seek(SeekFrom::Start(at as u64)).unwrap();
        let mut b = vec![0u8; 4096];
        r.read_exact(&mut b).unwrap();
        assert_eq!(&b[..], &v[at..at + 4096]);
        assert!(t0.elapsed() < Duration::from_secs(1), "waited {:?}", t0.elapsed());
        other.join().unwrap();
    }

    #[test]
    fn a_reader_ahead_of_the_playhead_waiting_doesnt_hold_playback() {
        let rt = rt();
        let mut m = mem(video(60 * 1024 * 1024));
        m.bps = Some(1024. * 1024.);
        let s = rt.block_on(open(m, None)).ok().unwrap();
        s.set_duration(120_000);
        let src: Arc<dyn MediaSource> = s.clone();
        let (went, gone) = std::sync::mpsc::channel();
        // The sound's decoder: it starts where the picture does, then reads to the download's edge.
        let ahead = src.clone();
        let sound = crate::thread::spawn(move || {
            let mut r = vector_core::media::reader(ahead);
            r.read_exact(&mut [0u8; 1024]).unwrap();
            went.send(()).unwrap();
            r.seek(SeekFrom::Start(6 * 1024 * 1024)).unwrap();
            r.read_exact(&mut [0u8; 1024]).unwrap();
        });
        gone.recv().unwrap();
        let mut r = vector_core::media::reader(src);
        r.read_exact(&mut [0u8; 1024]).unwrap();
        let t0 = Instant::now();
        while !s.state.lock().unwrap_or_else(|e| e.into_inner()).heads.iter().any(|h| h.waiting) && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(s.state.lock().unwrap_or_else(|e| e.into_inner()).heads.iter().any(|h| h.waiting), "the sound waits at the edge");
        assert!(!s.starving(), "the picture has its bytes: playback goes on");
        sound.join().unwrap();
    }

    #[test]
    fn a_reader_holding_still_keeps_its_bytes() {
        let rt = rt();
        let v = video(40 * 1024 * 1024);
        let s = rt.block_on(open(mem(v), None)).ok().unwrap();
        s.set_duration(80_000);
        let src: Arc<dyn MediaSource> = s.clone();
        // The picture's decoder reads, then holds still while its frame queue is full.
        let at = 1024 * 1024u64;
        let mut r = vector_core::media::reader(src.clone());
        r.seek(SeekFrom::Start(at)).unwrap();
        r.read_exact(&mut [0u8; 1024]).unwrap();
        // The sound's decoder reads on far away meanwhile.
        let sound = crate::thread::spawn(move || {
            let mut r = vector_core::media::reader(src);
            let t0 = Instant::now();
            let mut off = 20 * 1024 * 1024u64;
            while t0.elapsed() < HEAD_LIFE + Duration::from_secs(1) {
                r.seek(SeekFrom::Start(off)).unwrap();
                r.read_exact(&mut [0u8; 1024]).unwrap();
                off += 16 * 1024;
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        sound.join().unwrap();
        assert!(s.state.lock().unwrap_or_else(|e| e.into_inner()).chunks.contains_key(&(at / CHUNK)), "the bytes it reads next were dropped");
    }

    #[test]
    fn the_named_picture_reader_is_the_playhead() {
        let rt = rt();
        let mut m = mem(video(60 * 1024 * 1024));
        m.bps = Some(1024. * 1024.);
        let s = rt.block_on(open(m, None)).ok().unwrap();
        s.set_duration(120_000);
        let src: Arc<dyn MediaSource> = s.clone();
        s.lead(std::thread::current().id());
        let mut r = vector_core::media::reader(src.clone());
        r.seek(SeekFrom::Start(2 * 1024 * 1024)).unwrap();
        r.read_exact(&mut [0u8; 1024]).unwrap();
        // The sound's decoder reads lower in the file, then waits at the download's edge.
        let sound = crate::thread::spawn(move || {
            let mut r = vector_core::media::reader(src);
            r.read_exact(&mut [0u8; 1024]).unwrap();
            r.seek(SeekFrom::Start(7 * 1024 * 1024)).unwrap();
            r.read_exact(&mut [0u8; 1024]).unwrap();
        });
        let t0 = Instant::now();
        while !s.state.lock().unwrap_or_else(|e| e.into_inner()).heads.iter().any(|h| h.waiting) && t0.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(s.state.lock().unwrap_or_else(|e| e.into_inner()).heads.iter().any(|h| h.waiting), "the sound waits at the edge");
        assert!(!s.starving(), "the picture has its bytes: playback goes on");
        sound.join().unwrap();
    }

    #[test]
    fn an_index_at_the_files_end_doesnt_hold_back_playback() {
        let rt = rt();
        let v = video(40 * 1024 * 1024);
        let s = rt.block_on(open(mem(v.clone()), None)).ok().unwrap();
        s.set_duration(80_000);
        let src: Arc<dyn MediaSource> = s.clone();
        let mut r = vector_core::media::reader(src);
        r.read_exact(&mut [0u8; 1024]).unwrap();
        r.seek(SeekFrom::Start(v.len() as u64 - 4096)).unwrap();
        r.read_exact(&mut [0u8; 4096]).unwrap();
        r.seek(SeekFrom::Start(2048)).unwrap();
        r.read_exact(&mut [0u8; 1024]).unwrap();
        std::thread::sleep(Duration::from_millis(500));
        let ahead = s.ahead_secs().unwrap();
        assert!(ahead > 5., "ahead {ahead:.2}s");
    }

    #[test]
    fn a_host_without_ranges_falls_back() {
        let rt = rt();
        let mut m = mem(video(1024 * 1024));
        m.ranged = false;
        assert!(matches!(rt.block_on(open(m, None)), Err(Open::NoRanges)));
    }

    #[test]
    fn a_slow_link_grows_the_window() {
        let rt = rt();
        let v = video(20 * 1024 * 1024);
        // 20 MB over 40 s is 512 KB/s; served at 400 KB/s with 300 ms latency.
        let mut m = mem(v.clone());
        m.bps = Some(400. * 1024.);
        m.latency = Duration::from_millis(300);
        let s = rt.block_on(open(m, None)).ok().unwrap();
        s.set_duration(40_000);
        std::thread::sleep(Duration::from_secs(6));
        let st = s.state.lock().unwrap_or_else(|e| e.into_inner());
        let bitrate = 20. * 1024. * 1024. / 40.;
        let w = s.window(&st) as f64 / bitrate;
        assert!(w > BASE_SECS * 1.5, "window {w:.1}s, rate {:?}", st.rate);
    }

    #[test]
    fn stops_fetching_when_the_player_lets_go() {
        let rt = rt();
        let v = video(30 * 1024 * 1024);
        let mut m = mem(v);
        m.bps = Some(2. * 1024. * 1024.);
        let s = rt.block_on(open(m, None)).ok().unwrap();
        s.set_duration(60_000);
        std::thread::sleep(Duration::from_millis(500));
        let weak = Arc::downgrade(&s);
        drop(s);
        std::thread::sleep(Duration::from_millis(2500));
        assert!(weak.upgrade().is_none());
    }

    fn bx(typ: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut v = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend_from_slice(typ);
        v.extend_from_slice(body);
        v
    }

    /// A camera's MP4 (index at the end), laid out to stream and sealed as a send seals it.
    fn sealed_clip(data_len: usize) -> (Vec<u8>, Vec<u8>, Sealed) {
        let ftyp = bx(b"ftyp", b"isom\0\0\x02\0isomiso2mp41");
        let data: Vec<u8> = (0..data_len).map(|i| (i as u32).wrapping_mul(2654435761).rotate_left(7) as u8).collect();
        let mut stco = vec![0u8; 4];
        stco.extend_from_slice(&1u32.to_be_bytes());
        stco.extend_from_slice(&(ftyp.len() as u32 + 8).to_be_bytes());
        let mut mvhd = vec![0u8; 12];
        mvhd.extend_from_slice(&1000u32.to_be_bytes());
        mvhd.extend_from_slice(&60_000u32.to_be_bytes());
        mvhd.extend_from_slice(&[0u8; 80]);
        let trak = bx(b"trak", &bx(b"mdia", &bx(b"minf", &bx(b"stbl", &bx(b"stco", &stco)))));
        let moov = bx(b"moov", &[bx(b"mvhd", &mvhd), trak].concat());
        let file = [ftyp, bx(b"mdat", &data), moov].concat();
        let mut out = std::io::Cursor::new(Vec::new());
        let p = vector_core::streamable::prepare(&mut std::io::Cursor::new(&file[..]), &mut out, b"").unwrap().expect("streamable");
        let plain = out.into_inner();
        let params = vector_core::crypto::generate_encryption_params();
        let blob = vector_core::crypto::encrypt_data(&plain, &params).unwrap();
        (plain, blob, Sealed { stream: p.stream, key: params.key, nonce: params.nonce, mime: None })
    }

    #[test]
    fn a_sealed_clip_reads_as_its_plaintext_anywhere() {
        let rt = rt();
        let (plain, blob, sealed) = sealed_clip(9 * 1024 * 1024);
        let s = rt.block_on(open_sealed(mem(blob), sealed)).ok().unwrap();
        assert_eq!(s.len(), plain.len() as u64);
        assert_eq!(s.mime(), "video/mp4");
        let src: Arc<dyn MediaSource> = s.clone();
        let mut r = vector_core::media::reader(src);
        for at in [7 * 1024 * 1024u64, 100, 3 * 1024 * 1024 + 7, plain.len() as u64 - 5000] {
            r.seek(SeekFrom::Start(at)).unwrap();
            let mut b = vec![0u8; 5000];
            r.read_exact(&mut b).unwrap();
            assert_eq!(&b[..], &plain[at as usize..at as usize + 5000]);
        }
        r.seek(SeekFrom::Start(0)).unwrap();
        let mut all = Vec::new();
        r.read_to_end(&mut all).unwrap();
        assert!(all == plain, "the whole clip reads back");
        assert!(s.error().is_none());
    }

    #[test]
    fn a_rested_clip_keeps_its_opening_alone_and_reads_on() {
        let rt = rt();
        let (plain, blob, sealed) = sealed_clip(9 * 1024 * 1024);
        let s = rt.block_on(open_sealed(mem(blob), sealed)).ok().unwrap();
        let src: Arc<dyn MediaSource> = s.clone();
        let mut r = vector_core::media::reader(src);
        r.seek(SeekFrom::Start(3 * 1024 * 1024)).unwrap();
        r.read_exact(&mut vec![0u8; 5000]).unwrap();
        s.rest();
        std::thread::sleep(Duration::from_millis(400));
        {
            let st = s.state.lock().unwrap_or_else(|e| e.into_inner());
            assert!(st.chunks.keys().all(|&i| i < HEAD / CHUNK), "only the opening stays");
            assert!(st.conns.is_empty(), "nothing fetches while it rests");
        }
        let at = 5 * 1024 * 1024u64;
        r.seek(SeekFrom::Start(at)).unwrap();
        let mut b = vec![0u8; 5000];
        r.read_exact(&mut b).unwrap();
        assert_eq!(&b[..], &plain[at as usize..at as usize + 5000]);
    }

    #[test]
    fn a_tampered_chunk_never_reaches_the_reader() {
        let rt = rt();
        let (plain, mut blob, sealed) = sealed_clip(9 * 1024 * 1024);
        let bad = 6 * 1024 * 1024 + 1000;
        blob[bad] ^= 1;
        let s = rt.block_on(open_sealed(mem(blob), sealed)).ok().unwrap();
        let src: Arc<dyn MediaSource> = s.clone();
        let mut r = vector_core::media::reader(src);
        let mut b = vec![0u8; 4096];
        r.read_exact(&mut b).unwrap();
        assert_eq!(&b[..], &plain[..4096]);
        r.seek(SeekFrom::Start(bad as u64 - 10)).unwrap();
        assert!(r.read_exact(&mut vec![0u8; 100]).is_err());
        assert!(s.error().is_some());
    }

    #[test]
    fn completing_a_clip_fetches_only_what_the_player_lacks() {
        let rt = rt();
        let (plain, blob, sealed) = sealed_clip(20 * 1024 * 1024);
        let size = blob.len() as u64;
        let s = rt.block_on(open_sealed(mem(blob), sealed)).ok().unwrap();
        s.rest();
        std::thread::sleep(Duration::from_millis(400));
        let served = || s.ranges().served.load(std::sync::atomic::Ordering::Relaxed);
        let (before, held) = (served(), s.state.lock().unwrap_or_else(|e| e.into_inner()).plain.len() as u64 * CHUNK);
        assert!(held > 0, "the opening is held");
        let mut last = 0;
        let got = rt.block_on(s.complete(|done, total| {
            assert!(done >= last && total == plain.len() as u64);
            last = done;
            true
        })).unwrap();
        assert!(got == plain, "the whole clip, byte for byte");
        assert!(served() - before <= size - held, "what was held isn't asked for again");
        assert!(rt.block_on(s.complete(|_, _| false)).is_err(), "a stop is heard");
    }

    #[test]
    fn completing_a_tampered_clip_fails() {
        let rt = rt();
        let (_, mut blob, sealed) = sealed_clip(9 * 1024 * 1024);
        blob[6 * 1024 * 1024 + 1000] ^= 1;
        let s = rt.block_on(open_sealed(mem(blob), sealed)).ok().unwrap();
        assert!(rt.block_on(s.complete(|_, _| true)).is_err());
    }

    #[test]
    fn a_sealed_clip_under_another_index_doesnt_open() {
        let rt = rt();
        let (_, blob, mut sealed) = sealed_clip(9 * 1024 * 1024);
        sealed.stream.root[0] ^= 1;
        assert!(matches!(rt.block_on(open_sealed(mem(blob.clone()), sealed)), Err(Open::Failed(_))));
        let (_, _, other) = sealed_clip(9 * 1024 * 1024);
        assert!(rt.block_on(open_sealed(mem(blob), other)).is_err(), "another key opens nothing");
    }

    #[test]
    fn a_sealed_clip_from_a_host_without_ranges_downloads() {
        let rt = rt();
        let (_, blob, sealed) = sealed_clip(9 * 1024 * 1024);
        let mut m = mem(blob);
        m.ranged = false;
        assert!(matches!(rt.block_on(open_sealed(m, sealed)), Err(Open::NoRanges)));
    }

    /// Before and after for one real clip over a simulated host (`STREAM_TTFB_MS`, `STREAM_MBPS`):
    /// `STREAM_SRC=clip.mp4 cargo test --release --lib bench_sealed_stream -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn bench_sealed_stream() {
        let env = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let (ttfb, mbps) = (env("STREAM_TTFB_MS", 590.), env("STREAM_MBPS", 50.));
        let src = std::env::var("STREAM_SRC").unwrap();
        let file = std::fs::read(&src).unwrap();
        let ext = std::path::Path::new(&src).extension().and_then(|e| e.to_str()).unwrap_or("");
        let mime = Some(vector_core::crypto::mime_from_extension(ext)).filter(|m| *m != "application/octet-stream");
        let t = Instant::now();
        let mut out = std::io::Cursor::new(Vec::new());
        let p = vector_core::streamable::prepare(&mut std::io::Cursor::new(&file[..]), &mut out, b"").unwrap().expect("streamable");
        let laid = t.elapsed();
        let plain = out.into_inner();
        let params = vector_core::crypto::generate_encryption_params();
        let blob = vector_core::crypto::encrypt_data(&plain, &params).unwrap();
        let host = || {
            let mut m = mem(blob.clone());
            (m.latency, m.bps) = (Duration::from_millis(ttfb as u64), Some(mbps * 1e6 / 8.));
            m
        };
        let rt = rt();
        // Before: the whole blob, then its tag checked, then the player starts.
        let t = Instant::now();
        let got = rt.block_on(host().get(0, blob.len() as u64)).unwrap();
        let opened = vector_core::crypto::decrypt_data(&got.bytes, &params.key, &params.nonce).unwrap();
        let before = t.elapsed();
        assert_eq!(opened.len(), plain.len());
        // After: the head and index, then the first two seconds a player reads.
        let sealed = || Sealed { stream: p.stream, key: params.key.clone(), nonce: params.nonce.clone(), mime };
        let t = Instant::now();
        let s = rt.block_on(open_sealed(host(), sealed())).ok().unwrap();
        let head = t.elapsed();
        // An MP3 index carries no duration: read as a 128 kbit/s clip.
        let bitrate = p.duration_ms.filter(|d| *d > 0).map_or(16_000., |d| plain.len() as f64 * 1000. / d as f64);
        let src: Arc<dyn MediaSource> = s.clone();
        let mut r = vector_core::media::reader(src);
        let mut first = vec![0u8; (2. * bitrate) as usize];
        r.seek(SeekFrom::Start(p.stream.end())).unwrap();
        r.read_exact(&mut first).unwrap();
        let play = t.elapsed();
        let mut seeks = Vec::new();
        for f in [0.5, 0.9, 0.2] {
            let at = (plain.len() as f64 * f) as u64;
            let t = Instant::now();
            s.sought();
            r.seek(SeekFrom::Start(at)).unwrap();
            let mut b = vec![0u8; bitrate as usize];
            r.read_exact(&mut b).unwrap();
            assert_eq!(&b[..], &plain[at as usize..at as usize + b.len()]);
            seeks.push(format!("{:.0}% {:.2} s", f * 100., t.elapsed().as_secs_f64()));
        }
        println!(
            "{:.1} MB, {:.0} s, host {ttfb} ms + {mbps} Mbit/s: laid out in {:.2} s; index {} B; \
             before: plays after {:.2} s; after: head in {:.2} s, plays after {:.2} s; seeks {}",
            plain.len() as f64 / 1e6,
            p.duration_ms.unwrap_or(0) as f64 / 1000.,
            laid.as_secs_f64(),
            p.stream.len,
            before.as_secs_f64(),
            head.as_secs_f64(),
            play.as_secs_f64(),
            seeks.join(", "),
        );
    }
}

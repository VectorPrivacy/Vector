//! Instant replay: the game's last seconds held encoded in memory, written to an MP4 only when
//! asked. Pictures arrive as BGRA from whichever host draws the game; an encoder thread turns
//! them into H.264 and the ring keeps whole keyframe groups, so a clip always starts clean.
//! Self-contained (std and vector-core only): the Linux Mini App helper compiles it by path.

use std::collections::VecDeque;
use std::io::Write;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use vector_core::calls::h264::Encoder;
use vector_core::calls::i420;
use vector_core::calls::wire::VideoKind;

#[cfg(target_os = "macos")]
#[path = "vt_enc.rs"]
pub(crate) mod vt_enc;

#[cfg(windows)]
#[path = "mf_enc.rs"]
pub mod mf_enc;

#[cfg(all(target_os = "linux", feature = "video"))]
#[path = "ff_enc.rs"]
pub(crate) mod ff_enc;

#[cfg(target_os = "macos")]
#[path = "aac_mac.rs"]
mod aac;

#[cfg(windows)]
#[path = "aac_win.rs"]
mod aac;

/// The rate game audio is kept and written at.
pub const AUDIO_RATE: u32 = 48_000;

/// A keyframe this often: a clip can start at most this far before the asked length.
pub const GOP_SECS: f32 = 2.;

/// What the ring is told to keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub secs: u32,
    /// Largest picture kept: pictures are scaled down to fit, never up.
    pub max: (u32, u32),
    pub fps: u32,
    pub kbps: u32,
}

pub struct Frame {
    /// Annex-B access unit, shared with a clip being written.
    pub data: Arc<[u8]>,
    pub at_us: u64,
    pub key: bool,
}

#[derive(Default)]
struct Ring {
    frames: VecDeque<Frame>,
    bytes: usize,
    size: (usize, usize),
    keep_us: u64,
}

impl Ring {
    fn push(&mut self, f: Frame) {
        self.bytes += f.data.len();
        self.frames.push_back(f);
        // Whole groups only: drop the oldest while the next keyframe still leaves `keep_us`.
        let newest = self.frames.back().map_or(0, |f| f.at_us);
        loop {
            let Some(next_key) = self.frames.iter().skip(1).position(|f| f.key).map(|i| i + 1) else { break };
            if newest.saturating_sub(self.frames[next_key].at_us) < self.keep_us {
                break;
            }
            for f in self.frames.drain(..next_key) {
                self.bytes -= f.data.len();
            }
        }
    }

    fn clear(&mut self) {
        self.frames = VecDeque::new();
        self.bytes = 0;
    }
}

/// How far a chunk's arrival may stray from where its source left off and still follow straight on.
const SLACK: u64 = AUDIO_RATE as u64 * 70 / 1000;

/// A moment on the replay's clock as a sample count.
fn sample_at(us: u64) -> u64 {
    us * u64::from(AUDIO_RATE) / 1_000_000
}

/// The game's own audio beside its pictures: 48 kHz stereo chunks, each at the sample it starts on.
#[derive(Default)]
struct Sound {
    chunks: VecDeque<(u64, Vec<i16>)>,
    /// Where each source's next chunk starts.
    next: Vec<(u32, u64)>,
    keep_us: u64,
}

impl Sound {
    /// Arrival jitters by milliseconds, so a source's chunks are laid end to end; `end_us` places
    /// only its first one, and the one after a real break.
    fn push(&mut self, source: u32, end_us: u64, pcm: Vec<i16>) {
        let n = (pcm.len() / 2) as u64;
        let stamped = sample_at(end_us).saturating_sub(n);
        let at = self.next.iter().position(|s| s.0 == source);
        let start = at.map(|i| self.next[i].1).filter(|s| s.abs_diff(stamped) <= SLACK).unwrap_or(stamped);
        match at {
            Some(i) => self.next[i].1 = start + n,
            None => self.next.push((source, start + n)),
        }
        self.chunks.push_back((start, pcm));
        // A ring may reach a keyframe group further back than its length.
        let oldest = sample_at(end_us.saturating_sub(self.keep_us + (GOP_SECS * 2e6) as u64));
        while self.chunks.front().is_some_and(|c| c.0 + (c.1.len() / 2) as u64 <= oldest) {
            self.chunks.pop_front();
        }
        self.next.retain(|s| s.1 > oldest);
    }

    /// Samples covering `from_us..to_us` on the replay clock, silence where nothing played.
    fn window(&self, from_us: u64, to_us: u64) -> Option<Vec<i16>> {
        let (from, to) = (sample_at(from_us), sample_at(to_us));
        let frames = to.saturating_sub(from) as usize;
        let mut mix = vec![0i32; frames * 2];
        let mut any = false;
        for (start, pcm) in &self.chunks {
            if start + (pcm.len() / 2) as u64 <= from || *start >= to {
                continue;
            }
            let at = *start as i64 - from as i64;
            for (i, s) in pcm.chunks_exact(2).enumerate() {
                let f = at + i as i64;
                if f < 0 || f as usize >= frames {
                    continue;
                }
                let f = f as usize * 2;
                mix[f] += i32::from(s[0]);
                mix[f + 1] += i32::from(s[1]);
                any |= s[0] != 0 || s[1] != 0;
            }
        }
        any.then(|| mix.into_iter().map(|v| v.clamp(-32768, 32767) as i16).collect())
    }
}

/// Interleaved stereo at `rate` to [`AUDIO_RATE`], linearly: game audio is 44.1 or 48 kHz.
pub fn resample(pcm: &[i16], rate: u32) -> Vec<i16> {
    if rate == AUDIO_RATE || rate == 0 {
        return pcm.to_vec();
    }
    let n = pcm.len() / 2;
    let out_n = (n as u64 * u64::from(AUDIO_RATE) / u64::from(rate)) as usize;
    let step = f64::from(rate) / f64::from(AUDIO_RATE);
    let mut out = Vec::with_capacity(out_n * 2);
    for i in 0..out_n {
        let p = i as f64 * step;
        let a = (p as usize).min(n.saturating_sub(1));
        let b = (a + 1).min(n.saturating_sub(1));
        let t = p - a as f64;
        for c in 0..2 {
            let (x, y) = (f64::from(pcm[a * 2 + c]), f64::from(pcm[b * 2 + c]));
            out.push((x + (y - x) * t) as i16);
        }
    }
    out
}

/// Encoded audio for a clip: AAC-LC frames of 1024 samples, and the encoder's priming samples
/// at their start.
pub struct Aac {
    pub frames: Vec<Vec<u8>>,
    pub priming: u32,
}

/// Time that passes only while the game is being captured, so a spell away from it takes no
/// room in a clip.
struct Clock {
    started: Instant,
    away: Duration,
    away_since: Option<Instant>,
}

impl Clock {
    fn us(&self, now: Instant) -> u64 {
        (self.away_since.unwrap_or(now).saturating_duration_since(self.started).saturating_sub(self.away)).as_micros() as u64
    }

    #[cfg_attr(not(windows), allow(dead_code))]
    fn set_live(&mut self, live: bool, now: Instant) {
        if !live {
            self.away_since.get_or_insert(now);
        } else if let Some(since) = self.away_since.take() {
            self.away += now.saturating_duration_since(since);
        }
    }
}

/// Cuts a clip to `keep_us` before its last picture. Pictures older than the one on screen at
/// that moment are only needed to decode it, so they are squeezed into an instant.
fn cut<T>(frames: &mut [(T, u64, bool)], keep_us: u64) {
    // Just over one tick of the MP4's 90 kHz clock.
    const INSTANT_US: u64 = 12;
    let from = frames.last().map_or(0, |f| f.1).saturating_sub(keep_us);
    let Some(lead) = frames.iter().rposition(|f| f.1 <= from) else { return };
    for (i, f) in frames[..=lead].iter_mut().enumerate() {
        f.1 = from.saturating_sub((lead - i) as u64 * INSTANT_US);
    }
}

enum Msg {
    Picture { bgra: Vec<u8>, w: usize, h: usize, stride: usize, at_us: u64 },
    Spec(Spec),
}

/// One game's replay: feed it pictures, ask it for clips.
pub struct Replay {
    tx: SyncSender<Msg>,
    ring: Arc<Mutex<Ring>>,
    sound: Mutex<Sound>,
    /// Picture buffers the encoder is done with, for the next pictures to be read into.
    spare: Arc<Mutex<Vec<Vec<u8>>>>,
    clock: Mutex<Clock>,
    spec: Mutex<Spec>,
    last_us: Mutex<u64>,
}

impl Replay {
    pub fn new(spec: Spec) -> Arc<Replay> {
        // Two pictures in flight at most: a slow encoder drops frames, never stalls the game.
        let (tx, rx) = mpsc::sync_channel(2);
        let ring = Arc::new(Mutex::new(Ring { keep_us: u64::from(spec.secs) * 1_000_000, ..Ring::default() }));
        let spare = Arc::new(Mutex::new(Vec::new()));
        let (r, s) = (ring.clone(), spare.clone());
        std::thread::Builder::new()
            .name("vector-replay".into())
            .spawn(move || encode_loop(rx, r, s, spec))
            .ok();
        let sound = Mutex::new(Sound { keep_us: u64::from(spec.secs) * 1_000_000, ..Sound::default() });
        Arc::new(Replay { tx, ring, sound, spare, clock: Mutex::new(Clock { started: Instant::now(), away: Duration::ZERO, away_since: None }), spec: Mutex::new(spec), last_us: Mutex::new(0) })
    }

    fn now_us(&self) -> u64 {
        self.clock.lock().map_or(0, |c| c.us(Instant::now()))
    }

    fn away(&self) -> bool {
        self.clock.lock().is_ok_and(|c| c.away_since.is_some())
    }

    /// False while the game can't be captured: the replay's time stands still and its sound is
    /// not kept, so clips join what came before to what came after.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn set_live(&self, live: bool) {
        if let Ok(mut c) = self.clock.lock() {
            c.set_live(live, Instant::now());
        }
    }

    /// Whether a picture taken now would be kept: pictures beyond the frame rate are skipped
    /// before any copy is made.
    #[cfg_attr(windows, allow(dead_code))]
    pub fn wants(&self) -> bool {
        if self.away() {
            return false;
        }
        let fps = self.spec.lock().map_or(30, |s| s.fps).max(1);
        let now = self.now_us();
        let last = self.last_us.lock().map_or(0, |l| *l);
        now >= last + 1_000_000 / u64::from(fps) - 2_000 || last == 0
    }

    /// A buffer of `len` bytes to read a picture into, reused where the encoder has one spare.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn buffer(&self, len: usize) -> Vec<u8> {
        let mut v = self.spare.lock().ok().and_then(|mut s| s.pop()).unwrap_or_default();
        v.resize(len, 0);
        v
    }

    /// The time on this replay's clock, marked as a picture taken: for captures that encode
    /// their own pictures.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn stamp(&self) -> u64 {
        let at_us = self.now_us();
        if let Ok(mut l) = self.last_us.lock() {
            *l = at_us.max(1);
        }
        at_us
    }

    /// Access units a capture encoded itself, `size` pictures. A new size, or a `fresh` encoder,
    /// starts the ring over: one clip never mixes two encoders' streams.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn push_encoded(&self, size: (usize, usize), fresh: bool, frames: &mut Vec<Frame>) {
        let Ok(mut r) = self.ring.lock() else {
            frames.clear();
            return;
        };
        if fresh || r.size != size {
            r.clear();
            r.size = size;
        }
        for f in frames.drain(..) {
            if r.frames.is_empty() && !f.key {
                continue;
            }
            r.push(f);
        }
    }

    /// A BGRA picture of the game now. Dropped when the encoder is behind.
    pub fn push_bgra(&self, bgra: Vec<u8>, w: usize, h: usize, stride: usize) {
        let at_us = self.now_us();
        if let Ok(mut l) = self.last_us.lock() {
            *l = at_us.max(1);
        }
        if let Err(TrySendError::Full(Msg::Picture { bgra, .. })) = self.tx.try_send(Msg::Picture { bgra, w, h, stride, at_us })
            && let Ok(mut s) = self.spare.lock()
            && s.len() < 2
        {
            s.push(bgra);
        }
    }

    pub fn spec(&self) -> Spec {
        self.spec.lock().map_or(Spec { secs: 30, max: (1920, 1080), fps: 30, kbps: 8000 }, |s| *s)
    }

    /// Game audio that just played: interleaved stereo at `rate`. `source` names one unbroken
    /// stream of it; streams under different names are mixed.
    pub fn push_audio(&self, source: u32, rate: u32, pcm: &[i16]) {
        if self.away() {
            return;
        }
        let at_us = self.now_us();
        let pcm = resample(pcm, rate);
        if let Ok(mut s) = self.sound.lock() {
            s.push(source, at_us, pcm);
        }
    }

    pub fn set_spec(&self, spec: Spec) {
        if let Ok(mut s) = self.spec.lock() {
            *s = spec;
        }
        if let Ok(mut s) = self.sound.lock() {
            s.keep_us = u64::from(spec.secs) * 1_000_000;
        }
        let _ = self.tx.send(Msg::Spec(spec));
    }

    /// Bytes held now.
    #[cfg(test)]
    pub fn held(&self) -> usize {
        self.ring.lock().map_or(0, |r| r.bytes)
    }

    /// The ring as an MP4 at `path`; its length in seconds. Err when nothing is held yet.
    pub fn save(&self, path: &Path) -> Result<u32, String> {
        let (mut frames, size, keep_us): (Vec<(Arc<[u8]>, u64, bool)>, (usize, usize), u64) = {
            let r = self.ring.lock().map_err(|_| "replay ring poisoned".to_string())?;
            (r.frames.iter().map(|f| (f.data.clone(), f.at_us, f.key)).collect(), r.size, r.keep_us)
        };
        if frames.len() < 2 {
            return Err("nothing recorded yet".into());
        }
        cut(&mut frames, keep_us);
        let (from, to) = (frames[0].1, frames[frames.len() - 1].1);
        let pcm = self.sound.lock().ok().and_then(|s| s.window(from, to));
        let audio = pcm.and_then(|p| encode_audio(&p));
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let mut f = std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(path).map_err(|e| e.to_string())?);
        if let Err(e) = mux(&frames, size, audio.as_ref(), &mut f).and_then(|()| f.flush().map_err(|e| e.to_string())) {
            drop(f);
            let _ = std::fs::remove_file(path);
            return Err(e);
        }
        let secs = (frames.last().map_or(0, |f| f.1) - frames[0].1) as f32 / 1e6;
        Ok(secs.round() as u32)
    }
}

impl Drop for Replay {
    fn drop(&mut self) {
        // The channel closing ends the encoder thread, which drops the ring's last owner.
        if let Ok(mut r) = self.ring.lock() {
            r.clear();
        }
        if let Ok(mut s) = self.spare.lock() {
            s.clear();
        }
        if let Ok(mut s) = self.sound.lock() {
            s.chunks = VecDeque::new();
        }
    }
}

/// The clip's audio as AAC, where this platform has an encoder.
fn encode_audio(pcm: &[i16]) -> Option<Aac> {
    #[cfg(any(target_os = "macos", windows))]
    return aac::encode(pcm, AUDIO_RATE, 128_000);
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = pcm;
        None
    }
}

/// The size a picture is kept at: fit inside `max`, aspect kept, even.
pub fn fit(w: usize, h: usize, max: (u32, u32)) -> (usize, usize) {
    let (mw, mh) = (max.0 as f32, max.1 as f32);
    let k = (mw / w as f32).min(mh / h as f32).min(1.);
    (((w as f32 * k) as usize) & !1, ((h as f32 * k) as usize) & !1)
}

/// The encoder a ring is fed by: the platform's hardware one where there is one, else OpenH264.
enum Enc {
    Soft { e: Box<Encoder>, conv: Conv },
    #[cfg(target_os = "macos")]
    Vt(vt_enc::Encoder),
    #[cfg(windows)]
    Mf { e: mf_enc::Encoder, conv: Conv },
    #[cfg(all(target_os = "linux", feature = "video"))]
    Ff { e: ff_enc::Encoder, conv: Conv, failed: bool },
}

/// BGRA to I420 at the encoder's size, in buffers kept between pictures.
#[derive(Default)]
struct Conv {
    full: Vec<u8>,
    scaled: Vec<u8>,
    scaler: i420::Scaler,
}

impl Conv {
    fn i420(&mut self, bgra: &[u8], (w, h, stride): (usize, usize, usize), to: (usize, usize)) -> Option<&[u8]> {
        self.full.resize(i420::len(w, h), 0);
        if !i420::from_rgb(bgra, w, h, stride, 4, true, &mut self.full) {
            return None;
        }
        if to == (w, h) {
            return Some(&self.full);
        }
        self.scaled.resize(i420::len(to.0, to.1), 0);
        self.scaler.scale(&self.full, (w, h), &mut self.scaled, to);
        Some(&self.scaled)
    }
}

impl Enc {
    fn open(to: (usize, usize), spec: &Spec, hard: bool) -> Option<Enc> {
        let hard = hard && std::env::var_os("VECTOR_REPLAY_SOFT").is_none();
        #[cfg(target_os = "macos")]
        if hard && let Some(e) = vt_enc::Encoder::new(to, spec.kbps, spec.fps, GOP_SECS) {
            return Some(Enc::Vt(e));
        }
        #[cfg(windows)]
        if hard && let Some(e) = mf_enc::Encoder::new(to, spec.kbps, spec.fps, GOP_SECS) {
            return Some(Enc::Mf { e, conv: Conv::default() });
        }
        #[cfg(all(target_os = "linux", feature = "video"))]
        if hard && let Some(e) = ff_enc::Encoder::new(to, spec.kbps, spec.fps, Some(GOP_SECS)) {
            return Some(Enc::Ff { e, conv: Conv::default(), failed: false });
        }
        let _ = hard;
        let e = Encoder::new(VideoKind::Screen, to, spec.kbps, spec.fps).ok()?;
        Some(Enc::Soft { e: Box::new(e), conv: Conv::default() })
    }

    fn size(&self) -> (usize, usize) {
        match self {
            Enc::Soft { e, .. } => e.size(),
            #[cfg(target_os = "macos")]
            Enc::Vt(e) => e.size(),
            #[cfg(windows)]
            Enc::Mf { e, .. } => e.size(),
            #[cfg(all(target_os = "linux", feature = "video"))]
            Enc::Ff { e, .. } => e.size(),
        }
    }

    /// Whether the hardware gave up: OpenH264 has to take over.
    fn failed(&self) -> bool {
        match self {
            #[cfg(all(target_os = "linux", feature = "video"))]
            Enc::Ff { failed, .. } => *failed,
            _ => false,
        }
    }

    /// One picture in; the access units that came out of it, or of earlier ones, into `out`.
    /// The picture's buffer comes back when the encoder didn't keep it.
    fn encode(&mut self, bgra: Vec<u8>, dims: (usize, usize, usize), at_us: u64, key: bool, out: &mut Vec<Frame>) -> Option<Vec<u8>> {
        match self {
            Enc::Soft { e, conv } => {
                let Some(pic) = conv.i420(&bgra, dims, e.size()) else { return Some(bgra) };
                if key {
                    e.force_key();
                }
                let mut au = Vec::new();
                if let Ok(Some(key)) = e.encode(pic, at_us, &mut au) {
                    out.push(Frame { data: au.into(), at_us, key });
                }
                Some(bgra)
            }
            #[cfg(target_os = "macos")]
            Enc::Vt(e) => {
                let mut au = Vec::new();
                let (w, h, stride) = dims;
                if let Some(key) = e.encode(bgra, w, h, stride, at_us, key, &mut au) {
                    out.push(Frame { data: au.into(), at_us, key });
                }
                None
            }
            #[cfg(windows)]
            Enc::Mf { e, conv } => {
                let Some(pic) = conv.i420(&bgra, dims, e.size()) else { return Some(bgra) };
                e.encode(pic, at_us, key, out);
                Some(bgra)
            }
            #[cfg(all(target_os = "linux", feature = "video"))]
            Enc::Ff { e, conv, failed } => {
                let Some(pic) = conv.i420(&bgra, dims, e.size()) else { return Some(bgra) };
                *failed = e.push(pic, at_us, key).is_none();
                while !*failed {
                    match e.pull() {
                        Some(Some(f)) => out.push(Frame { data: f.au.into(), at_us: f.ts_us, key: f.key }),
                        Some(None) => break,
                        None => *failed = true,
                    }
                }
                Some(bgra)
            }
        }
    }
}

fn encode_loop(rx: Receiver<Msg>, ring: Arc<Mutex<Ring>>, spare: Arc<Mutex<Vec<Vec<u8>>>>, mut spec: Spec) {
    let mut enc: Option<Enc> = None;
    let mut hard = true;
    let mut next_key = 0u64;
    let mut out: Vec<Frame> = Vec::new();
    while let Ok(msg) = rx.recv() {
        let (bgra, w, h, stride, at_us) = match msg {
            Msg::Spec(s) => {
                if s.max != spec.max || s.kbps != spec.kbps {
                    enc = None;
                    if let Ok(mut r) = ring.lock() {
                        r.clear();
                    }
                }
                spec = s;
                if let Ok(mut r) = ring.lock() {
                    r.keep_us = u64::from(s.secs) * 1_000_000;
                }
                continue;
            }
            Msg::Picture { bgra, w, h, stride, at_us } => (bgra, w, h, stride, at_us),
        };
        let (w2, h2) = (w & !1, h & !1);
        if w2 < 16 || h2 < 16 {
            continue;
        }
        let to = fit(w2, h2, spec.max);
        if enc.as_ref().is_none_or(|e| e.size() != to) {
            let Some(e) = Enc::open(to, &spec, hard) else { continue };
            enc = Some(e);
            if let Ok(mut r) = ring.lock() {
                r.clear();
                r.size = to;
            }
            next_key = 0;
        }
        let Some(e) = enc.as_mut() else { continue };
        let key = at_us >= next_key;
        if key {
            next_key = at_us + (GOP_SECS * 1e6) as u64;
        }
        let back = e.encode(bgra, (w2, h2, stride), at_us, key, &mut out);
        if let Some(b) = back
            && let Ok(mut s) = spare.lock()
            && s.len() < 2
        {
            s.push(b);
        }
        // Another encoder's pictures can't share a clip with these: the next one starts the ring over.
        if e.failed() {
            log::warn!("[replay] the hardware encoder failed; recording in software"); // i18n-exempt: developer log
            (enc, hard) = (None, false);
            out.clear();
            continue;
        }
        if out.is_empty() {
            continue;
        }
        let Ok(mut r) = ring.lock() else {
            out.clear();
            continue;
        };
        for f in out.drain(..) {
            // A ring must open on a keyframe.
            if r.frames.is_empty() && !f.key {
                continue;
            }
            r.push(f);
        }
    }
}

/// Annex-B NAL units of one access unit.
fn nals(au: &[u8]) -> Vec<&[u8]> {
    crate::headers::annexb(au).collect()
}

fn bx(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(body.len() + 8);
    b.extend_from_slice(&((body.len() + 8) as u32).to_be_bytes());
    b.extend_from_slice(kind);
    b.extend_from_slice(body);
    b
}

fn full_box(kind: &[u8; 4], version: u8, flags: u32, body: &[u8]) -> Vec<u8> {
    let mut b = Vec::with_capacity(body.len() + 4);
    b.push(version);
    b.extend_from_slice(&flags.to_be_bytes()[1..]);
    b.extend_from_slice(body);
    bx(kind, &b)
}

const MATRIX: [u32; 9] = [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000];

/// MPEG-4 descriptor: tag, a one-byte length (every one here is short), body.
fn desc(tag: u8, body: &[u8]) -> Vec<u8> {
    [&[tag, body.len() as u8][..], body].concat()
}

/// The audio track's `trak`: AAC-LC stereo at [`AUDIO_RATE`], one chunk at `offset`, its
/// priming samples edited out so it starts with the pictures.
fn audio_trak(a: &Aac, offset: u32, movie_scale: u64) -> Vec<u8> {
    let rate = AUDIO_RATE;
    let n = a.frames.len() as u32;
    let media_dur = u64::from(n) * 1024;
    let shown = media_dur.saturating_sub(u64::from(a.priming));
    let movie_dur = (shown * movie_scale / u64::from(rate)) as u32;
    // AudioSpecificConfig: AAC-LC, 48 kHz, two channels.
    let asc = [0x11u8, 0x90];
    let max_bits = a.frames.iter().map(|f| f.len()).max().unwrap_or(0) as u32 * 8 * rate / 1024;
    let mut dcd = vec![0x40, 0x15, 0, 0x18, 0];
    dcd.extend_from_slice(&max_bits.to_be_bytes());
    dcd.extend_from_slice(&128_000u32.to_be_bytes());
    dcd.extend(desc(0x05, &asc));
    let es = [&[0u8, 2, 0][..], &desc(0x04, &dcd), &desc(0x06, &[0x02])].concat();
    let esds = full_box(b"esds", 0, 0, &desc(0x03, &es));
    let mut mp4a = vec![0u8; 6];
    mp4a.extend_from_slice(&1u16.to_be_bytes());
    mp4a.extend_from_slice(&[0u8; 8]);
    mp4a.extend_from_slice(&2u16.to_be_bytes());
    mp4a.extend_from_slice(&16u16.to_be_bytes());
    mp4a.extend_from_slice(&[0u8; 4]);
    mp4a.extend_from_slice(&(rate << 16).to_be_bytes());
    mp4a.extend(esds);
    let stsd = full_box(b"stsd", 0, 0, &[1u32.to_be_bytes().to_vec(), bx(b"mp4a", &mp4a)].concat());
    let stts = [1u32, n, 1024].iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<u8>>();
    let stsc = [1u32, 1, n, 1].iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<u8>>();
    let mut stsz = 0u32.to_be_bytes().to_vec();
    stsz.extend_from_slice(&n.to_be_bytes());
    for f in &a.frames {
        stsz.extend_from_slice(&(f.len() as u32).to_be_bytes());
    }
    let stbl = bx(
        b"stbl",
        &[
            stsd,
            full_box(b"stts", 0, 0, &stts),
            full_box(b"stsc", 0, 0, &stsc),
            full_box(b"stsz", 0, 0, &stsz),
            full_box(b"stco", 0, 0, &[1u32.to_be_bytes(), offset.to_be_bytes()].concat()),
        ]
        .concat(),
    );
    let dinf = bx(b"dinf", &full_box(b"dref", 0, 0, &[1u32.to_be_bytes().to_vec(), full_box(b"url ", 0, 1, &[])].concat()));
    let minf = bx(b"minf", &[full_box(b"smhd", 0, 0, &[0u8; 4]), dinf, stbl].concat());
    let hdlr = full_box(b"hdlr", 0, 0, &[[0u8; 4].as_slice(), b"soun", &[0u8; 12], b"Vector Clip\0"].concat());
    let mut mdhd = vec![0u8; 8];
    mdhd.extend_from_slice(&rate.to_be_bytes());
    mdhd.extend_from_slice(&(media_dur as u32).to_be_bytes());
    mdhd.extend_from_slice(&0x55c4u16.to_be_bytes());
    mdhd.extend_from_slice(&0u16.to_be_bytes());
    let mdia = bx(b"mdia", &[full_box(b"mdhd", 0, 0, &mdhd), hdlr, minf].concat());
    let mut elst = 1u32.to_be_bytes().to_vec();
    elst.extend_from_slice(&movie_dur.to_be_bytes());
    elst.extend_from_slice(&a.priming.to_be_bytes());
    elst.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    let edts = bx(b"edts", &full_box(b"elst", 0, 0, &elst));
    let mut tkhd = vec![0u8; 8];
    tkhd.extend_from_slice(&2u32.to_be_bytes());
    tkhd.extend_from_slice(&0u32.to_be_bytes());
    tkhd.extend_from_slice(&movie_dur.to_be_bytes());
    tkhd.extend_from_slice(&[0u8; 8]);
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    tkhd.extend_from_slice(&1u16.to_be_bytes());
    tkhd.extend_from_slice(&0x0100u16.to_be_bytes());
    tkhd.extend_from_slice(&0u16.to_be_bytes());
    for m in MATRIX {
        tkhd.extend_from_slice(&m.to_be_bytes());
    }
    tkhd.extend_from_slice(&[0u8; 8]);
    bx(b"trak", &[full_box(b"tkhd", 0, 3, &tkhd), edts, mdia].concat())
}

/// The frames as a progressive MP4: an H.264 track at 90 kHz and, given one, an AAC track,
/// each in one chunk. Written straight from the frames: a long clip is never held twice.
pub fn mux<D: AsRef<[u8]>>(
    frames: &[(D, u64, bool)],
    size: (usize, usize),
    audio: Option<&Aac>,
    out: &mut impl Write,
) -> Result<(), String> {
    const SCALE: u64 = 90_000;
    let (mut sps, mut pps) = (None, None);
    // Each sample's slice NAL units, borrowed, and its size with their length prefixes.
    let mut samples: Vec<(Vec<&[u8]>, u32)> = Vec::with_capacity(frames.len());
    for (au, _, _) in frames {
        let mut units = nals(au.as_ref());
        units.retain(|n| match n.first().map(|b| b & 0x1f) {
            Some(7) => {
                if sps.is_none() {
                    sps = Some(n.to_vec());
                }
                false
            }
            Some(8) => {
                if pps.is_none() {
                    pps = Some(n.to_vec());
                }
                false
            }
            Some(9) | None => false,
            _ => true,
        });
        let len = units.iter().map(|n| n.len() as u32 + 4).sum();
        samples.push((units, len));
    }
    let (Some(sps), Some(pps)) = (sps, pps) else { return Err("no parameter sets in the stream".into()) };
    if sps.len() < 4 {
        return Err("short SPS".into());
    }
    let t0 = frames[0].1;
    let ticks: Vec<u64> = frames.iter().map(|f| (f.1 - t0) * SCALE / 1_000_000).collect();
    let mut deltas: Vec<u32> = ticks.windows(2).map(|w| (w[1] - w[0]).max(1) as u32).collect();
    deltas.push(deltas.last().copied().unwrap_or(3000));
    let duration: u64 = deltas.iter().map(|&d| u64::from(d)).sum();
    let (w, h) = (size.0 as u32, size.1 as u32);

    let ftyp = bx(b"ftyp", &[b"isom".as_slice(), &512u32.to_be_bytes(), b"isomiso2avc1mp41"].concat());
    let video_len = samples.iter().map(|s| s.1 as usize).sum::<usize>();
    let audio = audio.filter(|a| !a.frames.is_empty());
    let audio_len = audio.map_or(0, |a| a.frames.iter().map(|f| f.len()).sum::<usize>());
    let mdat_len = video_len + audio_len + 8;

    let mut stts = Vec::new();
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for &d in &deltas {
        match runs.last_mut() {
            Some((n, v)) if *v == d => *n += 1,
            _ => runs.push((1, d)),
        }
    }
    stts.extend_from_slice(&(runs.len() as u32).to_be_bytes());
    for (n, d) in runs {
        stts.extend_from_slice(&n.to_be_bytes());
        stts.extend_from_slice(&d.to_be_bytes());
    }
    let keys: Vec<u32> = frames.iter().enumerate().filter(|(_, f)| f.2).map(|(i, _)| i as u32 + 1).collect();
    let mut stss = (keys.len() as u32).to_be_bytes().to_vec();
    for k in keys {
        stss.extend_from_slice(&k.to_be_bytes());
    }
    let mut stsz = 0u32.to_be_bytes().to_vec();
    stsz.extend_from_slice(&(samples.len() as u32).to_be_bytes());
    for s in &samples {
        stsz.extend_from_slice(&s.1.to_be_bytes());
    }
    let stsc = [1u32, 1, samples.len() as u32, 1].iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<u8>>();

    let mut avcc = vec![1, sps[1], sps[2], sps[3], 0xff, 0xe1];
    avcc.extend_from_slice(&(sps.len() as u16).to_be_bytes());
    avcc.extend_from_slice(&sps);
    avcc.push(1);
    avcc.extend_from_slice(&(pps.len() as u16).to_be_bytes());
    avcc.extend_from_slice(&pps);
    let mut avc1 = vec![0u8; 6];
    avc1.extend_from_slice(&1u16.to_be_bytes());
    avc1.extend_from_slice(&[0u8; 16]);
    avc1.extend_from_slice(&(w as u16).to_be_bytes());
    avc1.extend_from_slice(&(h as u16).to_be_bytes());
    avc1.extend_from_slice(&0x0048_0000u32.to_be_bytes());
    avc1.extend_from_slice(&0x0048_0000u32.to_be_bytes());
    avc1.extend_from_slice(&0u32.to_be_bytes());
    avc1.extend_from_slice(&1u16.to_be_bytes());
    avc1.extend_from_slice(&[0u8; 32]);
    avc1.extend_from_slice(&0x0018u16.to_be_bytes());
    avc1.extend_from_slice(&(-1i16).to_be_bytes());
    avc1.extend(bx(b"avcC", &avcc));
    let stsd = full_box(b"stsd", 0, 0, &[1u32.to_be_bytes().to_vec(), bx(b"avc1", &avc1)].concat());

    // The chunk offset depends on moov's own size: build with a placeholder, then patch it.
    let build = |stco_at: u32| -> Vec<u8> {
        let stbl = bx(
            b"stbl",
            &[
                stsd.clone(),
                full_box(b"stts", 0, 0, &stts),
                full_box(b"stss", 0, 0, &stss),
                full_box(b"stsc", 0, 0, &stsc),
                full_box(b"stsz", 0, 0, &stsz),
                full_box(b"stco", 0, 0, &[1u32.to_be_bytes(), stco_at.to_be_bytes()].concat()),
            ]
            .concat(),
        );
        let dinf = bx(b"dinf", &full_box(b"dref", 0, 0, &[1u32.to_be_bytes().to_vec(), full_box(b"url ", 0, 1, &[])].concat()));
        let minf = bx(b"minf", &[full_box(b"vmhd", 0, 1, &[0u8; 8]), dinf, stbl].concat());
        let hdlr = full_box(b"hdlr", 0, 0, &[[0u8; 4].as_slice(), b"vide", &[0u8; 12], b"Vector Clip\0"].concat());
        let mut mdhd = Vec::new();
        mdhd.extend_from_slice(&[0u8; 8]);
        mdhd.extend_from_slice(&(SCALE as u32).to_be_bytes());
        mdhd.extend_from_slice(&(duration as u32).to_be_bytes());
        mdhd.extend_from_slice(&0x55c4u16.to_be_bytes());
        mdhd.extend_from_slice(&0u16.to_be_bytes());
        let mdia = bx(b"mdia", &[full_box(b"mdhd", 0, 0, &mdhd), hdlr, minf].concat());
        let mut tkhd = Vec::new();
        tkhd.extend_from_slice(&[0u8; 8]);
        tkhd.extend_from_slice(&1u32.to_be_bytes());
        tkhd.extend_from_slice(&0u32.to_be_bytes());
        tkhd.extend_from_slice(&(duration as u32).to_be_bytes());
        tkhd.extend_from_slice(&[0u8; 8]);
        tkhd.extend_from_slice(&[0u8; 4]);
        tkhd.extend_from_slice(&[0u8; 4]);
        for m in MATRIX {
            tkhd.extend_from_slice(&m.to_be_bytes());
        }
        tkhd.extend_from_slice(&(w << 16).to_be_bytes());
        tkhd.extend_from_slice(&(h << 16).to_be_bytes());
        let trak = bx(b"trak", &[full_box(b"tkhd", 0, 3, &tkhd), mdia].concat());
        let mut mvhd = Vec::new();
        mvhd.extend_from_slice(&[0u8; 8]);
        mvhd.extend_from_slice(&(SCALE as u32).to_be_bytes());
        mvhd.extend_from_slice(&(duration as u32).to_be_bytes());
        mvhd.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        mvhd.extend_from_slice(&0x0100u16.to_be_bytes());
        mvhd.extend_from_slice(&[0u8; 10]);
        for m in MATRIX {
            mvhd.extend_from_slice(&m.to_be_bytes());
        }
        mvhd.extend_from_slice(&[0u8; 24]);
        mvhd.extend_from_slice(&(if audio.is_some() { 3u32 } else { 2 }).to_be_bytes());
        let sound = audio.map(|a| audio_trak(a, stco_at + video_len as u32, SCALE)).unwrap_or_default();
        bx(b"moov", &[full_box(b"mvhd", 0, 0, &mvhd), trak, sound].concat())
    };
    let moov_len = build(0).len();
    let offset = (ftyp.len() + moov_len + 8) as u32;
    let moov = build(offset);
    let mut put = |b: &[u8]| out.write_all(b).map_err(|e| e.to_string());
    put(&ftyp)?;
    put(&moov)?;
    put(&(mdat_len as u32).to_be_bytes())?;
    put(b"mdat")?;
    for (units, _) in &samples {
        for n in units {
            put(&(n.len() as u32).to_be_bytes())?;
            put(n)?;
        }
    }
    for f in audio.iter().flat_map(|a| &a.frames) {
        put(f)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(w: usize, h: usize, t: usize) -> Vec<u8> {
        let mut v = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 4;
                v[i] = ((x + t * 4) % 256) as u8;
                v[i + 1] = ((y + t * 2) % 256) as u8;
                v[i + 2] = ((x ^ y) % 256) as u8;
                v[i + 3] = 255;
            }
        }
        v
    }

    #[test]
    fn ring_keeps_whole_groups_within_its_length() {
        let mut r = Ring { keep_us: 3_000_000, ..Ring::default() };
        for i in 0..300u64 {
            r.push(Frame { data: vec![0; 10].into(), at_us: i * 33_333, key: i % 60 == 0 });
        }
        assert!(r.frames.front().unwrap().key, "a ring opens on a keyframe");
        let span = r.frames.back().unwrap().at_us - r.frames.front().unwrap().at_us;
        assert!(span >= 3_000_000 && span < 3_000_000 + 2_100_000, "span {span}");
        assert_eq!(r.bytes, r.frames.len() * 10);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_mac_encodes_in_videotoolbox_with_parameter_sets_on_keys() {
        let spec = Spec { secs: 5, max: (320, 240), fps: 30, kbps: 600 };
        let mut e = Enc::open((320, 240), &spec, true).expect("an encoder");
        assert!(matches!(e, Enc::Vt(_)));
        let mut out = Vec::new();
        e.encode(picture(320, 240, 0), (320, 240, 320 * 4), 0, true, &mut out);
        assert!(out.len() == 1 && out[0].key);
        let kinds: Vec<u8> = nals(&out[0].data).iter().map(|n| n[0] & 0x1f).collect();
        assert!(kinds.starts_with(&[7, 8]) && kinds.contains(&5), "SPS, PPS, then the IDR: {kinds:?}");
        out.clear();
        e.encode(picture(320, 240, 1), (320, 240, 320 * 4), 33_333, false, &mut out);
        assert!(out.len() == 1 && !out[0].key);
    }

    #[cfg(windows)]
    #[test]
    fn a_pc_with_a_hardware_encoder_uses_it_with_parameter_sets_on_keys() {
        let Some(mut e) = mf_enc::Encoder::new((320, 240), 600, 30, GOP_SECS) else {
            eprintln!("no hardware H.264 encoder here");
            return;
        };
        let mut conv = Conv::default();
        let mut out = Vec::new();
        for t in 0..20 {
            let pic = picture(320, 240, t);
            let i420 = conv.i420(&pic, (320, 240, 320 * 4), (320, 240)).unwrap().to_vec();
            e.encode(&i420, t as u64 * 33_333, t == 0, &mut out);
        }
        assert!(!out.is_empty(), "the encoder gave access units back");
        assert!(out[0].key, "the stream opens on a keyframe");
        let kinds: Vec<u8> = nals(&out[0].data).iter().map(|n| n[0] & 0x1f).collect();
        assert!(kinds.contains(&7) && kinds.contains(&8) && kinds.contains(&5), "SPS, PPS and the IDR: {kinds:?}");
        assert!(out.windows(2).all(|w| w[0].at_us < w[1].at_us), "times climb");
    }

    #[cfg(windows)]
    #[test]
    fn nv12_interleaves_the_chroma_planes() {
        let i420: Vec<u8> = (0..12).collect();
        let mut nv12 = Vec::new();
        mf_enc::to_nv12(&i420, 4, 2, &mut nv12);
        assert_eq!(nv12, [0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 9, 11]);
    }

    fn pictures(times: &[u64]) -> Vec<(Vec<u8>, u64, bool)> {
        times.iter().map(|&t| (Vec::new(), t, false)).collect()
    }

    #[test]
    fn a_clip_is_no_longer_than_asked_however_far_back_its_keyframe_is() {
        // A still spell: nothing arrived between the second picture and the third.
        let mut f = pictures(&[0, 33_000, 90_000_000, 100_000_000]);
        cut(&mut f, 30_000_000);
        assert_eq!(f.iter().map(|f| f.1).collect::<Vec<_>>(), [69_999_988, 70_000_000, 90_000_000, 100_000_000]);

        let mut short = pictures(&[5_000_000, 6_000_000]);
        cut(&mut short, 30_000_000);
        assert_eq!(short.iter().map(|f| f.1).collect::<Vec<_>>(), [5_000_000, 6_000_000]);
    }

    #[test]
    fn time_away_from_the_game_does_not_pass() {
        let t0 = Instant::now();
        let at = |s| t0 + Duration::from_secs(s);
        let mut c = Clock { started: t0, away: Duration::ZERO, away_since: None };
        assert_eq!(c.us(at(10)), 10_000_000);
        c.set_live(false, at(10));
        c.set_live(false, at(20));
        assert_eq!(c.us(at(50)), 10_000_000);
        c.set_live(true, at(70));
        c.set_live(true, at(71));
        assert_eq!(c.us(at(75)), 15_000_000);
    }

    #[test]
    fn a_clip_is_a_playable_mp4() {
        let rep = Replay::new(Spec { secs: 5, max: (320, 240), fps: 30, kbps: 600 });
        // A loaded machine can take seconds to open an encoder, so feed it until a clip is held.
        let held_us = || {
            let r = rep.ring.lock().unwrap();
            r.frames.back().map_or(0, |b| b.at_us - r.frames[0].at_us)
        };
        let began = Instant::now();
        let mut t = 0;
        while held_us() < 1_200_000 && began.elapsed() < Duration::from_secs(60) {
            rep.push_bgra(picture(320, 240, t), 320, 240, 320 * 4);
            std::thread::sleep(Duration::from_millis(34));
            t += 1;
        }
        assert!(rep.held() > 0, "frames were encoded");
        let dir = std::env::temp_dir().join(format!("vector-replay-{}", std::process::id()));
        let path = dir.join("clip.mp4");
        let secs = rep.save(&path).expect("saved");
        assert!(secs >= 1);
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[4..8], b"ftyp");
        let moov = bytes.windows(4).position(|w| w == b"moov").expect("moov");
        let mdat = bytes.windows(4).position(|w| w == b"mdat").expect("mdat");
        assert!(moov < mdat, "progressive: the index comes first");
        // The chunk offset points just past mdat's header.
        let stco = bytes.windows(4).position(|w| w == b"stco").unwrap();
        let off = u32::from_be_bytes(bytes[stco + 12..stco + 16].try_into().unwrap()) as usize;
        assert_eq!(off, mdat + 4);
        assert!(!bytes.windows(4).any(|w| w == b"mp4a"), "no sound heard, no sound track");
        let _ = std::fs::remove_dir_all(dir);
    }

    fn tone(frames: usize, rate: u32) -> Vec<i16> {
        (0..frames).flat_map(|i| {
            let v = ((i as f32 * 440. * std::f32::consts::TAU / rate as f32).sin() * 8000.) as i16;
            [v, v]
        }).collect()
    }

    #[test]
    fn sound_lands_where_it_played_and_silence_elsewhere() {
        let mut s = Sound { keep_us: 10_000_000, ..Sound::default() };
        // A tenth of a second that finished playing at 1.1 s.
        s.push(0, 1_100_000, vec![1000; 4800 * 2]);
        let w = s.window(1_000_000, 1_200_000).expect("heard");
        assert_eq!(w.len(), 9600 * 2);
        assert!(w[..4800 * 2].iter().all(|&v| v == 1000));
        assert!(w[4800 * 2..].iter().all(|&v| v == 0));
        assert!(s.window(2_000_000, 3_000_000).is_none(), "nothing played then");
    }

    #[test]
    fn sound_mixes_overlapping_pages_without_wrapping() {
        let mut s = Sound { keep_us: 10_000_000, ..Sound::default() };
        s.push(1, 100_000, vec![30_000; 4800 * 2]);
        s.push(2, 100_000, vec![30_000; 4800 * 2]);
        let w = s.window(0, 100_000).unwrap();
        assert!(w.iter().all(|&v| v == 32_767));
    }

    #[test]
    fn sound_arriving_unevenly_plays_unbroken() {
        let mut s = Sound { keep_us: 10_000_000, ..Sound::default() };
        // Ten-millisecond packets of one ramp, each handed over a little early or late.
        let ramp: Vec<i16> = (1..=4800).flat_map(|v| [v, v]).collect();
        for (i, (packet, jitter)) in ramp.chunks(960).zip([0i64, 3_100, -2_200, 9_000, 40, -900, 15_000, 1, -5_000, 700].iter().cycle()).enumerate() {
            s.push(0, (1_000_000 + (i as i64 + 1) * 10_000 + jitter) as u64, packet.to_vec());
        }
        assert_eq!(s.window(1_000_000, 1_100_000).unwrap(), ramp);
    }

    #[test]
    fn sound_resumes_where_it_played_after_a_break() {
        let mut s = Sound { keep_us: 10_000_000, ..Sound::default() };
        s.push(0, 100_000, vec![1; 4800 * 2]);
        s.push(0, 600_000, vec![2; 4800 * 2]);
        let w = s.window(0, 600_000).unwrap();
        assert!(w[4800 * 2..24_000 * 2].iter().all(|&v| v == 0));
        assert!(w[24_000 * 2..].iter().all(|&v| v == 2));
    }

    #[test]
    fn sound_keeps_only_the_ring_length() {
        let mut s = Sound { keep_us: 1_000_000, ..Sound::default() };
        for i in 1..=100u64 {
            s.push(0, i * 100_000, vec![0; 4800 * 2]);
        }
        let oldest = s.chunks.front().unwrap().0;
        assert!(sample_at(10_000_000) - oldest <= sample_at(1_100_000 + (GOP_SECS * 2e6) as u64));
    }

    #[test]
    fn audio_at_44k1_comes_out_at_48k() {
        let out = resample(&tone(44_100, 44_100), 44_100);
        assert_eq!(out.len(), 48_000 * 2);
    }

    #[test]
    fn a_clip_with_sound_has_an_aac_track_after_the_pictures() {
        let frames: Vec<(Vec<u8>, u64, bool)> = {
            let sps = [0u8, 0, 0, 1, 0x67, 0x42, 0x00, 0x1f, 0xaa];
            let pps = [0u8, 0, 0, 1, 0x68, 0xce, 0x38, 0x80];
            let idr = [0u8, 0, 0, 1, 0x65, 0x88, 0x84, 0x00];
            let p = [0u8, 0, 0, 1, 0x41, 0x9a, 0x00];
            (0..30u64).map(|i| (if i == 0 { [&sps[..], &pps, &idr].concat() } else { p.to_vec() }, i * 33_333, i == 0)).collect()
        };
        let audio = Aac { frames: vec![vec![0x21, 0x10, 0x05]; 47], priming: 2112 };
        let video_len: usize = frames.iter().map(|f| nals(&f.0).iter().filter(|n| !matches!(n[0] & 0x1f, 7 | 8 | 9)).map(|n| n.len() + 4).sum::<usize>()).sum();
        let mut bytes = Vec::new();
        mux(&frames, (320, 240), Some(&audio), &mut bytes).unwrap();
        assert_eq!(bytes.windows(4).filter(|w| *w == b"trak").count(), 2);
        assert!(bytes.windows(4).any(|w| w == b"mp4a"));
        assert!(bytes.windows(4).any(|w| w == b"esds"));
        let mdat = bytes.windows(4).position(|w| w == b"mdat").unwrap();
        let stcos: Vec<usize> = bytes.windows(4).enumerate().filter(|(_, w)| *w == b"stco").map(|(i, _)| i).collect();
        assert_eq!(stcos.len(), 2);
        let off = |at: usize| u32::from_be_bytes(bytes[at + 12..at + 16].try_into().unwrap()) as usize;
        assert_eq!(off(stcos[0]), mdat + 4);
        assert_eq!(off(stcos[1]), mdat + 4 + video_len, "audio follows the pictures in mdat");
        assert_eq!(&bytes[off(stcos[1])..off(stcos[1]) + 3], &[0x21, 0x10, 0x05]);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_mac_encodes_game_audio_as_aac() {
        let pcm = tone(48_000, 48_000);
        let a = aac::encode(&pcm, AUDIO_RATE, 128_000).expect("AudioToolbox encodes AAC");
        // A second is 46.9 frames, plus the encoder's priming and flush.
        assert!((47..=52).contains(&a.frames.len()), "{} frames", a.frames.len());
        assert!(a.priming > 0 && a.priming < 4096);
        let bytes: usize = a.frames.iter().map(|f| f.len()).sum();
        assert!(bytes > 4_000 && bytes < 40_000, "about 128 kbps: {bytes} bytes");
    }

    #[test]
    fn pictures_fit_the_quality_without_growing() {
        assert_eq!(fit(2560, 1440, (1920, 1080)), (1920, 1080));
        assert_eq!(fit(800, 600, (1920, 1080)), (800, 600));
        assert_eq!(fit(1001, 777, (640, 480)), (618, 480));
    }
}

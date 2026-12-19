//! Instant replay: the game's last seconds held encoded in memory, written to an MP4 only when
//! asked. Pictures arrive as BGRA from whichever host draws the game; an encoder thread turns
//! them into H.264 and the ring keeps whole keyframe groups, so a clip always starts clean.
//! Self-contained (std and vector-core only): the Linux Mini App helper compiles it by path.

use std::collections::VecDeque;
use std::io::Write;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use vector_core::calls::h264::Encoder;
use vector_core::calls::i420;
use vector_core::calls::wire::VideoKind;

#[cfg(target_os = "macos")]
#[path = "vt_enc.rs"]
mod vt_enc;

/// A keyframe this often: a clip can start at most this far before the asked length.
const GOP_SECS: f32 = 2.;

/// What the ring is told to keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub secs: u32,
    /// Largest picture kept: pictures are scaled down to fit, never up.
    pub max: (u32, u32),
    pub fps: u32,
    pub kbps: u32,
}

struct Frame {
    /// Annex-B access unit.
    data: Vec<u8>,
    at_us: u64,
    key: bool,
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

enum Msg {
    Picture { bgra: Vec<u8>, w: usize, h: usize, stride: usize, at_us: u64 },
    Spec(Spec),
}

/// One game's replay: feed it pictures, ask it for clips.
pub struct Replay {
    tx: SyncSender<Msg>,
    ring: Arc<Mutex<Ring>>,
    started: Instant,
    spec: Mutex<Spec>,
    last_us: Mutex<u64>,
}

impl Replay {
    pub fn new(spec: Spec) -> Arc<Replay> {
        // Two pictures in flight at most: a slow encoder drops frames, never stalls the game.
        let (tx, rx) = mpsc::sync_channel(2);
        let ring = Arc::new(Mutex::new(Ring { keep_us: u64::from(spec.secs) * 1_000_000, ..Ring::default() }));
        let r = ring.clone();
        std::thread::Builder::new()
            .name("vector-replay".into())
            .spawn(move || encode_loop(rx, r, spec))
            .ok();
        Arc::new(Replay { tx, ring, started: Instant::now(), spec: Mutex::new(spec), last_us: Mutex::new(0) })
    }

    /// Whether a picture taken now would be kept: pictures beyond the frame rate are skipped
    /// before any copy is made.
    pub fn wants(&self) -> bool {
        let fps = self.spec.lock().map_or(30, |s| s.fps).max(1);
        let now = self.started.elapsed().as_micros() as u64;
        let last = self.last_us.lock().map_or(0, |l| *l);
        now >= last + 1_000_000 / u64::from(fps) - 2_000 || last == 0
    }

    /// A BGRA picture of the game now. Dropped when the encoder is behind.
    pub fn push_bgra(&self, bgra: Vec<u8>, w: usize, h: usize, stride: usize) {
        let at_us = self.started.elapsed().as_micros() as u64;
        if let Ok(mut l) = self.last_us.lock() {
            *l = at_us.max(1);
        }
        match self.tx.try_send(Msg::Picture { bgra, w, h, stride, at_us }) {
            Ok(()) | Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {}
        }
    }

    pub fn spec(&self) -> Spec {
        self.spec.lock().map_or(Spec { secs: 30, max: (1920, 1080), fps: 30, kbps: 8000 }, |s| *s)
    }

    pub fn set_spec(&self, spec: Spec) {
        if let Ok(mut s) = self.spec.lock() {
            *s = spec;
        }
        let _ = self.tx.send(Msg::Spec(spec));
    }

    /// Bytes held now.
    pub fn held(&self) -> usize {
        self.ring.lock().map_or(0, |r| r.bytes)
    }

    /// Seconds held now.
    pub fn held_secs(&self) -> f32 {
        self.ring.lock().map_or(0., |r| match (r.frames.front(), r.frames.back()) {
            (Some(a), Some(b)) => (b.at_us - a.at_us) as f32 / 1e6,
            _ => 0.,
        })
    }

    /// The ring as an MP4 at `path`; its length in seconds. Err when nothing is held yet.
    pub fn save(&self, path: &Path) -> Result<u32, String> {
        let (frames, size): (Vec<(Vec<u8>, u64, bool)>, (usize, usize)) = {
            let r = self.ring.lock().map_err(|_| "replay ring poisoned".to_string())?;
            (r.frames.iter().map(|f| (f.data.clone(), f.at_us, f.key)).collect(), r.size)
        };
        if frames.len() < 2 {
            return Err("nothing recorded yet".into());
        }
        let bytes = mux(&frames, size)?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let mut f = std::fs::File::create(path).map_err(|e| e.to_string())?;
        f.write_all(&bytes).map_err(|e| e.to_string())?;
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
    }
}

/// The size a picture is kept at: fit inside `max`, aspect kept, even.
fn fit(w: usize, h: usize, max: (u32, u32)) -> (usize, usize) {
    let (mw, mh) = (max.0 as f32, max.1 as f32);
    let k = (mw / w as f32).min(mh / h as f32).min(1.);
    (((w as f32 * k) as usize) & !1, ((h as f32 * k) as usize) & !1)
}

/// The encoder a ring is fed by: the platform's hardware one where there is one, else OpenH264.
enum Enc {
    Soft { e: Encoder, full: Vec<u8>, scaled: Vec<u8>, scaler: i420::Scaler },
    #[cfg(target_os = "macos")]
    Hard(vt_enc::Encoder),
}

impl Enc {
    fn open(to: (usize, usize), spec: &Spec) -> Option<Enc> {
        #[cfg(target_os = "macos")]
        if let Some(e) = vt_enc::Encoder::new(to, spec.kbps, spec.fps, GOP_SECS) {
            return Some(Enc::Hard(e));
        }
        let e = Encoder::new(VideoKind::Screen, to, spec.kbps, spec.fps).ok()?;
        Some(Enc::Soft { e, full: Vec::new(), scaled: Vec::new(), scaler: i420::Scaler::default() })
    }

    fn size(&self) -> (usize, usize) {
        match self {
            Enc::Soft { e, .. } => e.size(),
            #[cfg(target_os = "macos")]
            Enc::Hard(e) => e.size(),
        }
    }

    /// One picture's access unit into `out`; whether it is a keyframe, None when nothing came out.
    fn encode(&mut self, bgra: Vec<u8>, (w, h, stride): (usize, usize, usize), at_us: u64, key: bool, out: &mut Vec<u8>) -> Option<bool> {
        match self {
            Enc::Soft { e, full, scaled, scaler } => {
                full.resize(i420::len(w, h), 0);
                if !i420::from_rgb(&bgra, w, h, stride, 4, true, full) {
                    return None;
                }
                drop(bgra);
                let to = e.size();
                let pic: &[u8] = if to == (w, h) {
                    full
                } else {
                    scaled.resize(i420::len(to.0, to.1), 0);
                    scaler.scale(full, (w, h), scaled, to);
                    scaled
                };
                if key {
                    e.force_key();
                }
                e.encode(pic, at_us, out).ok().flatten()
            }
            #[cfg(target_os = "macos")]
            Enc::Hard(e) => e.encode(bgra, w, h, stride, at_us, key, out),
        }
    }
}

fn encode_loop(rx: Receiver<Msg>, ring: Arc<Mutex<Ring>>, mut spec: Spec) {
    let mut enc: Option<Enc> = None;
    let mut next_key = 0u64;
    let mut out = Vec::new();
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
            let Some(e) = Enc::open(to, &spec) else { continue };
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
        out.clear();
        if let Some(key) = e.encode(bgra, (w2, h2, stride), at_us, key, &mut out)
            && let Ok(mut r) = ring.lock()
        {
            // A ring must open on a keyframe.
            if r.frames.is_empty() && !key {
                continue;
            }
            r.push(Frame { data: out.clone(), at_us, key });
        }
    }
}

/// Annex-B NAL units of one access unit.
fn nals(au: &[u8]) -> Vec<&[u8]> {
    let mut out = Vec::new();
    let mut i = 0;
    let mut start = None;
    while i + 3 <= au.len() {
        let three = au[i] == 0 && au[i + 1] == 0 && au[i + 2] == 1;
        let four = i + 4 <= au.len() && au[i] == 0 && au[i + 1] == 0 && au[i + 2] == 0 && au[i + 3] == 1;
        if three || four {
            if let Some(s) = start {
                let mut end = i;
                while end > s && au[end - 1] == 0 {
                    end -= 1;
                }
                out.push(&au[s..end]);
            }
            i += if four { 4 } else { 3 };
            start = Some(i);
        } else {
            i += 1;
        }
    }
    if let Some(s) = start
        && s < au.len()
    {
        out.push(&au[s..]);
    }
    out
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

/// The frames as a progressive MP4: one H.264 track, timescale 90 kHz, one chunk.
pub fn mux(frames: &[(Vec<u8>, u64, bool)], size: (usize, usize)) -> Result<Vec<u8>, String> {
    const SCALE: u64 = 90_000;
    let (mut sps, mut pps) = (None, None);
    let mut samples: Vec<Vec<u8>> = Vec::with_capacity(frames.len());
    for (au, _, _) in frames {
        let mut s = Vec::with_capacity(au.len() + 16);
        for n in nals(au) {
            match n.first().map(|b| b & 0x1f) {
                Some(7) => sps = sps.or(Some(n.to_vec())),
                Some(8) => pps = pps.or(Some(n.to_vec())),
                Some(9) | None => {}
                _ => {
                    s.extend_from_slice(&(n.len() as u32).to_be_bytes());
                    s.extend_from_slice(n);
                }
            }
        }
        samples.push(s);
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
    let mdat_body: Vec<u8> = samples.concat();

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
        stsz.extend_from_slice(&(s.len() as u32).to_be_bytes());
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
        mvhd.extend_from_slice(&2u32.to_be_bytes());
        bx(b"moov", &[full_box(b"mvhd", 0, 0, &mvhd), trak].concat())
    };
    let moov_len = build(0).len();
    let offset = (ftyp.len() + moov_len + 8) as u32;
    let moov = build(offset);
    let mut out = Vec::with_capacity(ftyp.len() + moov.len() + mdat_body.len() + 8);
    out.extend(ftyp);
    out.extend(moov);
    out.extend(bx(b"mdat", &mdat_body));
    Ok(out)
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
            r.push(Frame { data: vec![0; 10], at_us: i * 33_333, key: i % 60 == 0 });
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
        let mut e = Enc::open((320, 240), &spec).expect("an encoder");
        assert!(matches!(e, Enc::Hard(_)));
        let mut out = Vec::new();
        let key = e.encode(picture(320, 240, 0), (320, 240, 320 * 4), 0, true, &mut out);
        assert_eq!(key, Some(true));
        let kinds: Vec<u8> = nals(&out).iter().map(|n| n[0] & 0x1f).collect();
        assert!(kinds.starts_with(&[7, 8]) && kinds.contains(&5), "SPS, PPS, then the IDR: {kinds:?}");
        out.clear();
        assert_eq!(e.encode(picture(320, 240, 1), (320, 240, 320 * 4), 33_333, false, &mut out), Some(false));
    }

    #[test]
    fn a_clip_is_a_playable_mp4() {
        let rep = Replay::new(Spec { secs: 5, max: (320, 240), fps: 30, kbps: 600 });
        for t in 0..45 {
            rep.push_bgra(picture(320, 240, t), 320, 240, 320 * 4);
            std::thread::sleep(std::time::Duration::from_millis(34));
        }
        // The encoder drains its queue.
        std::thread::sleep(std::time::Duration::from_millis(300));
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
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn pictures_fit_the_quality_without_growing() {
        assert_eq!(fit(2560, 1440, (1920, 1080)), (1920, 1080));
        assert_eq!(fit(800, 600, (1920, 1080)), (800, 600));
        assert_eq!(fit(1001, 777, (640, 480)), (618, 480));
    }
}

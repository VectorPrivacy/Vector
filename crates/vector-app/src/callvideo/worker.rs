//! One video link's life, on its own thread: our captures encoded and sent, the peer's frames
//! decoded into pictures for the UI, a stats line a second. Each track (camera, screen) has
//! its own encoder and decoder; a voice call's members each have theirs.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

use bytes::Bytes;
use openh264::decoder::Decoder;
use openh264::formats::YUVSource;
use tokio::sync::mpsc;
use vector_core::calls::h264::{Gate, Rate, Sender};
use vector_core::calls::link::{FromLink, KIND_CONTROL, KIND_FRAME, KIND_PEER_FRAME, ToLink};
use vector_core::calls::wire::{VIDEO_HEADER_LEN, VIDEO_KEY, VIDEO_SCREEN, VideoCodec, VideoHeader, VideoKind};

use super::yuv::{self, I420};
use super::{In, Pic, Pictures, Wake, clock_us, hw};

const PEER_TAG_LEN: usize = 32;
pub(super) const MAX_DECODE_PX: usize = 4096 * 2304;
/// Our own thumbnail is a corner tile: a 320-wide picture at 15 fps is all it shows.
const PREVIEW_W: usize = 320;
const PREVIEW_GAP: Duration = Duration::from_millis(66);

/// How soon to ask hardware again for what it is still working on.
const CHIP_POLL: Duration = Duration::from_millis(3);

const KINDS: [VideoKind; 2] = [VideoKind::Camera, VideoKind::Screen];

/// A peer's picture decoder, for the codec its frames name.
enum Dec {
    H264(Decoder),
    Chip(hw::Chip),
    Vp8(super::vp8::Vp8),
}

impl Dec {
    fn codec(&self) -> VideoCodec {
        match self {
            Dec::H264(_) | Dec::Chip(_) => VideoCodec::H264,
            Dec::Vp8(_) => VideoCodec::Vp8,
        }
    }
}

#[derive(Default)]
struct Incoming {
    dec: Option<Dec>,
    need_key: bool,
    frames: u32,
    /// Hardware let this picture down once: OpenH264 decodes it from then on.
    software: bool,
}

impl Incoming {
    fn reset(&mut self) {
        self.dec = None;
        self.need_key = true;
    }
}

pub struct Worker {
    rx: Receiver<In>,
    to_core: mpsc::Sender<Bytes>,
    pics: Arc<Mutex<Pictures>>,
    wake: Wake,
    codec: Option<VideoCodec>,
    paused: bool,
    held: bool,
    out: [Sender; 2],
    preview_at: [Option<Instant>; 2],
    inn: [Incoming; 2],
    members: HashMap<(String, usize), Incoming>,
    dec_errors: u32,
}

impl Worker {
    pub fn new(rx: Receiver<In>, to_core: mpsc::Sender<Bytes>, pics: Arc<Mutex<Pictures>>, wake: Wake) -> Self {
        super::hw::register();
        Self {
            rx,
            to_core,
            pics,
            wake,
            codec: None,
            paused: false,
            held: false,
            out: [Sender::new(VideoKind::Camera), Sender::new(VideoKind::Screen)],
            preview_at: [None, None],
            inn: [Incoming { need_key: true, ..Default::default() }, Incoming { need_key: true, ..Default::default() }],
            members: HashMap::new(),
            dec_errors: 0,
        }
    }

    fn send(&self, b: Vec<u8>) -> bool {
        self.to_core.try_send(Bytes::from(b)).is_ok()
    }

    fn control(&self, msg: &FromLink) {
        let mut out = vec![KIND_CONTROL];
        if serde_json::to_writer(&mut out, msg).is_ok() {
            let _ = self.to_core.blocking_send(Bytes::from(out));
        }
    }

    pub fn run(mut self) {
        self.control(&FromLink::Caps { encode: vec!["h264".into()], decode: super::vp8::decode_caps() });
        self.pics().open = true;
        self.wake.ping();
        let mut next_stats = Instant::now() + Duration::from_secs(1);
        'outer: loop {
            let mut wait = next_stats.saturating_duration_since(Instant::now());
            if self.on_chip() {
                wait = wait.min(CHIP_POLL);
            }
            // A timed wait on Windows ends on its 15 ms tick; a sleep keeps to the time asked.
            if cfg!(windows) && wait <= CHIP_POLL {
                std::thread::sleep(wait);
                wait = Duration::ZERO;
            }
            let first = match self.rx.recv_timeout(wait) {
                Ok(m) => Some(m),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => break,
            };
            // Of the captures queued meanwhile only the newest of each track is encoded: a
            // backlog means the machine is behind, and old frames would never send in time.
            let mut frames: [Option<(Arc<I420>, u64)>; 2] = [None, None];
            let mut msgs = first.into_iter().collect::<Vec<_>>();
            while let Ok(m) = self.rx.try_recv() {
                msgs.push(m);
            }
            for m in msgs {
                match m {
                    In::Frame { kind, pic, ts_us } => frames[kind.index()] = Some((pic, ts_us)),
                    In::Link(b) => self.on_link(&b),
                    In::LinkClosed | In::Close => break 'outer,
                    In::Capture { kind, fps, kbps } => self.start_capture(kind, fps, kbps),
                    In::Stop(kind) => {
                        self.out[kind.index()].stop();
                        let mut p = self.pics();
                        let old = p.mine[kind.index()].take();
                        p.retire(old);
                        drop(p);
                        self.wake.ping();
                    }
                    In::SourceLost(kind) => {
                        self.pics().lost.push(kind);
                        self.wake.ping();
                    }
                    In::Want(peer) => {
                        self.members.insert(peer.clone(), Incoming { need_key: true, ..Default::default() });
                        self.control(&FromLink::LostFrom { peer: peer.0, kind: KINDS[peer.1] });
                    }
                    In::Unwant(key) => {
                        self.members.remove(&key);
                    }
                }
            }
            for (i, f) in frames.into_iter().enumerate() {
                if let Some((pic, ts)) = f {
                    self.on_captured(i, &pic, ts);
                }
            }
            self.collect();
            if Instant::now() >= next_stats {
                next_stats = Instant::now() + Duration::from_secs(1);
                self.stats();
            }
        }
        let mut p = self.pics();
        p.open = false;
        p.retire_all();
        drop(p);
        self.wake.ping();
    }

    fn pics(&self) -> std::sync::MutexGuard<'_, Pictures> {
        self.pics.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn start_capture(&mut self, kind: VideoKind, fps: u32, kbps: u32) {
        self.out[kind.index()].start(fps, kbps);
        if kind == VideoKind::Screen
            && let Some(r) = self.out[kind.index()].asked()
        {
            super::screen::FPS.store(r.fps, std::sync::atomic::Ordering::Relaxed);
        }
    }

    fn set_rate(&mut self, kind: VideoKind, r: Rate) {
        let o = &mut self.out[kind.index()];
        o.set_rate(r);
        if kind == VideoKind::Screen && o.is_on() {
            super::screen::FPS.store(r.fps, std::sync::atomic::Ordering::Relaxed);
        }
    }

    fn on_link(&mut self, msg: &[u8]) {
        match msg.first() {
            Some(&KIND_FRAME) => {
                let frame = &msg[1..];
                if frame.len() < VIDEO_HEADER_LEN {
                    return;
                }
                let i = if frame[12] & VIDEO_SCREEN != 0 { 1 } else { 0 };
                self.decode(None, i, frame);
            }
            Some(&KIND_PEER_FRAME) => {
                let body = &msg[1..];
                if body.len() < PEER_TAG_LEN + VIDEO_HEADER_LEN {
                    return;
                }
                let i = if body[PEER_TAG_LEN + 12] & VIDEO_SCREEN != 0 { 1 } else { 0 };
                let Ok(tag) = <&[u8; 32]>::try_from(&body[..PEER_TAG_LEN]) else { return };
                let hex = vector_core::simd::hex::bytes_to_hex_32(tag);
                // Nobody looks at this picture: decoding it would be wasted.
                if !self.members.contains_key(&(hex.clone(), i)) {
                    return;
                }
                self.decode(Some(hex), i, &body[PEER_TAG_LEN..]);
            }
            Some(&KIND_CONTROL) => {
                let Ok(c) = serde_json::from_slice::<ToLink>(&msg[1..]) else { return };
                match c {
                    ToLink::Rate { kind, kbps, width, height, fps } => self.set_rate(kind, Rate { kbps, width, height, fps }),
                    ToLink::Skip { kind } => self.out[kind.index()].skip_next(),
                    ToLink::Hold { on } => self.held = on,
                    ToLink::Keyframe { kind } => self.out[kind.index()].want_key(),
                    ToLink::Peer { tracks } => {
                        let mut p = self.pics.lock().unwrap_or_else(|e| e.into_inner());
                        for k in KINDS {
                            if !tracks.has(k) {
                                self.inn[k.index()].reset();
                                let old = p.peer[k.index()].take();
                                p.retire(old);
                            }
                        }
                        drop(p);
                        self.wake.ping();
                    }
                    ToLink::Pause { on } => self.paused = on,
                    ToLink::Codec { codec } => {
                        if self.codec != Some(codec) {
                            self.codec = Some(codec);
                            for o in &mut self.out {
                                o.want_key();
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn on_captured(&mut self, i: usize, pic: &I420, ts_us: u64) {
        if !self.out[i].is_on() {
            return;
        }
        // Our own thumbnail shows even while the peer looks away.
        if self.preview_at[i].is_none_or(|t| t.elapsed() >= PREVIEW_GAP) {
            self.preview_at[i] = Some(Instant::now());
            let pw = PREVIEW_W.min(pic.w);
            let ph = ((pic.h * pw) / pic.w.max(1)) & !1;
            let small = pic.scale(pw, ph.max(2));
            let (y, u, v) = small.planes();
            let bgra = yuv::to_bgra(y, u, v, (small.w, small.w / 2), small.w, small.h);
            if let Some(p) = Pic::new(small.w as u32, small.h as u32, bgra) {
                let mut g = self.pics.lock().unwrap_or_else(|e| e.into_inner());
                let old = g.mine[i].replace(p);
                g.retire(old);
                drop(g);
                self.wake.ping();
            }
        }
        let gate = Gate { codec: self.codec, paused: self.paused, held: self.held };
        if let Some(buf) = self.out[i].frame(&pic.data, pic.w, pic.h, ts_us, gate) {
            self.send_frame(i, buf);
        }
    }

    fn send_frame(&mut self, i: usize, buf: Vec<u8>) {
        if !self.send(buf) {
            // A frame the peer never gets breaks its chain: start the next one afresh.
            self.out[i].want_key();
        }
    }

    /// Whether hardware is still at a picture of ours or of theirs.
    fn on_chip(&self) -> bool {
        let busy = |s: &Incoming| matches!(&s.dec, Some(Dec::Chip(c)) if c.waiting());
        self.out.iter().any(Sender::waiting) || self.inn.iter().any(busy) || self.members.values().any(busy)
    }

    /// Sends and shows whatever hardware has finished since.
    fn collect(&mut self) {
        for i in 0..self.out.len() {
            while let Some(buf) = self.out[i].poll() {
                self.send_frame(i, buf);
            }
        }
        for i in 0..self.inn.len() {
            self.collect_from(None, i);
        }
        let busy: Vec<_> = self.members.iter().filter(|(_, s)| matches!(&s.dec, Some(Dec::Chip(c)) if c.waiting())).map(|(k, _)| k.clone()).collect();
        for (peer, i) in busy {
            self.collect_from(Some(peer), i);
        }
    }

    fn slot(&mut self, member: &Option<String>, i: usize) -> Option<&mut Incoming> {
        match member {
            Some(m) => self.members.get_mut(&(m.clone(), i)),
            None => self.inn.get_mut(i),
        }
    }

    fn collect_from(&mut self, member: Option<String>, i: usize) {
        let Some(slot) = self.slot(&member, i) else { return };
        let Some(Dec::Chip(chip)) = slot.dec.as_mut() else { return };
        match chip.newest(clock_us()) {
            Ok(Some(p)) => {
                if let Some(pic) = Pic::new(p.w as u32, p.h as u32, p.bgra) {
                    self.show(&member, i, pic);
                }
            }
            Ok(None) => {}
            Err(e) => self.leave_chip(&member, i, &e),
        }
    }

    /// Hardware failed on this picture: OpenH264 takes it from the next keyframe.
    fn leave_chip(&mut self, member: &Option<String>, i: usize, why: &str) {
        log::warn!("[video] hardware decoder: {why}; decoding in software"); // i18n-exempt: developer log
        if let Some(slot) = self.slot(member, i) {
            slot.software = true;
            slot.reset();
        }
        self.lost(member, i);
    }

    fn show(&mut self, member: &Option<String>, i: usize, pic: Pic) {
        if let Some(slot) = self.slot(member, i) {
            slot.frames += 1;
        }
        let mut p = self.pics.lock().unwrap_or_else(|e| e.into_inner());
        let old = match member {
            Some(m) => p.members.insert((m.clone(), i), pic),
            None => p.peer[i].replace(pic),
        };
        p.retire(old);
        drop(p);
        self.wake.ping();
    }

    fn lost(&self, member: &Option<String>, i: usize) {
        match member {
            Some(peer) => self.control(&FromLink::LostFrom { peer: peer.clone(), kind: KINDS[i] }),
            None => self.control(&FromLink::Lost { kind: KINDS[i] }),
        }
    }

    fn decode(&mut self, member: Option<String>, i: usize, frame: &[u8]) {
        let Some(h) = VideoHeader::parse(frame) else { return };
        let key = h.flags & VIDEO_KEY != 0;
        let takes = match h.codec {
            VideoCodec::H264 => true,
            VideoCodec::Vp8 => super::vp8::available(),
        };
        if !takes {
            // Only what our caps name; a peer that sends another anyway is told so once.
            if key {
                self.control(&FromLink::Unsupported { codec: h.codec, peer: member.clone() });
            }
            return;
        }
        let slot = match &member {
            Some(m) => match self.members.get_mut(&(m.clone(), i)) {
                Some(s) => s,
                None => return,
            },
            None => &mut self.inn[i],
        };
        let resized = |d: &Dec| matches!(d, Dec::Chip(c) if key && c.outgrown(&frame[VIDEO_HEADER_LEN..]));
        if slot.dec.as_ref().is_some_and(|d| d.codec() != h.codec || resized(d)) {
            slot.reset();
        }
        if slot.dec.is_none() {
            if !key {
                slot.need_key = true;
                return;
            }
            let chip = (h.codec == VideoCodec::H264 && !slot.software).then(|| hw::Chip::open(&frame[VIDEO_HEADER_LEN..])).flatten();
            let made = match (h.codec, chip) {
                (VideoCodec::Vp8, _) => super::vp8::Vp8::new().map(Dec::Vp8),
                (_, Some(chip)) => Ok(Dec::Chip(chip)),
                _ => Decoder::new().map(Dec::H264).map_err(|e| e.to_string()),
            };
            match made {
                Ok(d) => slot.dec = Some(d),
                Err(e) => {
                    log::warn!("video decoder: {e}");
                    return;
                }
            }
        }
        if slot.need_key && !key {
            // Waiting on a keyframe nobody asked for is waiting on luck; the core
            // rate-limits the request.
            self.lost(&member, i);
            return;
        }
        slot.need_key = false;
        let picture = match slot.dec.as_mut().expect("decoder just made") {
            Dec::H264(dec) => match dec.decode(&frame[VIDEO_HEADER_LEN..]) {
                Ok(Some(yuv)) => {
                    let (w, h) = yuv.dimensions();
                    if w * h > MAX_DECODE_PX || w == 0 || h == 0 {
                        None
                    } else {
                        let (ys, us, _) = yuv.strides();
                        Some(Ok(Pic::new(w as u32, h as u32, yuv::to_bgra(yuv.y(), yuv.u(), yuv.v(), (ys, us), w, h))))
                    }
                }
                Ok(None) => return,
                Err(e) => Some(Err(e.to_string())),
            },
            Dec::Chip(chip) => {
                match chip.push(&frame[VIDEO_HEADER_LEN..], h.ts_us, key, clock_us()) {
                    Ok(()) => self.collect_from(member, i),
                    Err(e) => self.leave_chip(&member, i, &e),
                }
                return;
            }
            Dec::Vp8(dec) => match dec.decode(&frame[VIDEO_HEADER_LEN..], MAX_DECODE_PX) {
                Ok(Some((w, h, bgra))) => Some(Ok(Pic::new(w, h, bgra))),
                Ok(None) => return,
                Err(e) => Some(Err(e)),
            },
        };
        match picture {
            Some(Ok(Some(pic))) => self.show(&member, i, pic),
            Some(Err(e)) => {
                slot.reset();
                self.dec_errors += 1;
                if self.dec_errors >= 8 {
                    log::warn!("video decode: {e}");
                    self.control(&FromLink::Unsupported { codec: h.codec, peer: member.clone() });
                    self.dec_errors = 0;
                } else {
                    self.lost(&member, i);
                }
            }
            _ => {
                slot.reset();
                self.lost(&member, i);
            }
        }
    }

    fn stats(&mut self) {
        let mut fps = [0; 2];
        for (i, o) in self.out.iter_mut().enumerate() {
            let (frames, bytes) = o.take_stats();
            if o.is_on() {
                let (w, h) = o.size();
                let msg = FromLink::Stats { kind: KINDS[i], fps: frames, kbps: (bytes * 8 / 1000) as u32, width: w as u32, height: h as u32 };
                let mut out = vec![KIND_CONTROL];
                if serde_json::to_writer(&mut out, &msg).is_ok() {
                    let _ = self.to_core.try_send(Bytes::from(out));
                }
            }
            fps[i] = std::mem::take(&mut self.inn[i].frames);
        }
        let mut p = self.pics();
        if p.dec_fps != fps {
            p.dec_fps = fps;
            drop(p);
            self.wake.ping();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient(w: usize, h: usize, t: usize) -> I420 {
        let rgb: Vec<u8> = (0..w * h).flat_map(|i| [((i % w + t) % 256) as u8, ((i / w) % 256) as u8, 90]).collect();
        I420::from_rgb(&rgb, w, h, w * 3, 3, false).unwrap()
    }

    // Only a window that draws collects what it was shown: one that never does must not leave
    // every frame of a shared screen waiting for it.
    #[test]
    fn pictures_a_hidden_window_never_saw_are_not_kept_for_it() {
        let (to_core, mut core_rx) = mpsc::channel::<Bytes>(64);
        let (_tx, rx) = std::sync::mpsc::channel();
        let (wtx, _wrx) = futures::channel::mpsc::unbounded();
        let pics = Arc::new(Mutex::new(Pictures::default()));
        let mut w = Worker::new(rx, to_core, Arc::clone(&pics), Wake { tx: wtx, pending: Arc::default() });
        w.codec = Some(VideoCodec::H264);
        w.start_capture(VideoKind::Screen, 30, 800);
        w.set_rate(VideoKind::Screen, Rate { kbps: 800, width: 640, height: 360, fps: 30 });
        let mut turn = |t: usize| {
            w.preview_at = [None, None];
            w.on_captured(1, &gradient(640, 360, t * 4), t as u64 * 40_000);
            while let Ok(b) = core_rx.try_recv() {
                w.on_link(&b);
            }
        };
        (0..20).for_each(&mut turn);
        {
            let mut p = pics.lock().unwrap();
            assert!(p.peer[1].is_some() && p.mine[1].is_some());
            assert_eq!(p.retired.len(), 0);
            p.peer[1].as_mut().unwrap().show();
            p.mine[1].as_mut().unwrap().show();
        }
        (20..40).for_each(&mut turn);
        assert_eq!(pics.lock().unwrap().retired.len(), 2, "only the two it drew");
    }

    #[test]
    fn our_frames_decode_back_through_the_link() {
        let (to_core, mut core_rx) = mpsc::channel::<Bytes>(64);
        let (_tx, rx) = std::sync::mpsc::channel();
        let (wtx, _wrx) = futures::channel::mpsc::unbounded();
        let pics = Arc::new(Mutex::new(Pictures::default()));
        let mut w = Worker::new(rx, to_core, Arc::clone(&pics), Wake { tx: wtx, pending: Arc::default() });
        w.codec = Some(VideoCodec::H264);
        w.start_capture(VideoKind::Camera, 30, 800);
        w.set_rate(VideoKind::Camera, Rate { kbps: 800, width: 640, height: 360, fps: 30 });
        for t in 0..10 {
            w.on_captured(0, &gradient(1280, 720, t * 4), t as u64 * 40_000);
        }
        let mut sent = Vec::new();
        while let Ok(b) = core_rx.try_recv() {
            sent.push(b);
        }
        assert!(sent.len() >= 8, "{} frames", sent.len());
        let first = VideoHeader::parse(&sent[0][1..]).unwrap();
        assert!(first.flags & VIDEO_KEY != 0, "the first frame is a keyframe");
        assert_eq!(&sent[0][1 + VIDEO_HEADER_LEN..1 + VIDEO_HEADER_LEN + 4], &[0, 0, 0, 1], "Annex B");
        for b in &sent {
            w.on_link(b);
        }
        let p = pics.lock().unwrap_or_else(|e| e.into_inner());
        let pic = p.peer[0].as_ref().expect("decoded");
        assert_eq!((pic.w, pic.h), (640, 360));
        drop(p);
        // A bitrate step on the same rung size carries on from the running encoder: only hardware
        // taking over from OpenH264 meanwhile starts afresh.
        let hard = w.out[0].on_hardware();
        w.set_rate(VideoKind::Camera, Rate { kbps: 500, width: 640, height: 360, fps: 24 });
        for t in 10..20 {
            w.on_captured(0, &gradient(1280, 720, t * 4), t as u64 * 45_000);
        }
        let (mut after, mut keys) = (0, 0);
        while let Ok(b) = core_rx.try_recv() {
            keys += usize::from(VideoHeader::parse(&b[1..]).unwrap().flags & VIDEO_KEY != 0);
            after += 1;
        }
        assert!(keys <= usize::from(w.out[0].on_hardware() && !hard), "no keyframe for a rate step");
        assert!(after >= 8, "{after} frames");
    }
}

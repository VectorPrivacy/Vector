//! The H.264 sender behind a camera or a shared screen, for every native client: the app and
//! headless bots hand it I420 pictures and get back the video link's frames. It follows what the
//! call asks over the link (size, frame rate and bitrate, keyframes, skips, the codec in use), and
//! changes bitrate and frame rate on the running encoder, so a rate step costs no keyframe. Only a
//! new picture size rebuilds it.
//!
//! OpenH264 is compiled from Cisco's source here. Cisco's patent licence covers only the binaries
//! Cisco distributes, so a build from source carries no H.264 patent licence from it; whoever ships
//! such a build answers for that, as for any H.264 encoder.

use std::os::raw::{c_int, c_void};

use openh264::encoder::{BitRate, Encoder as Inner, EncoderConfig, FrameRate, FrameType, RateControlMode, UsageType, VuiConfig};
use openh264::formats::YUVSlices;
use openh264::{OpenH264API, Timestamp};

use super::i420::{self, Scaler};
use super::link::KIND_FRAME;
use super::wire::{VideoCodec, VideoHeader, VideoKind, MAX_VIDEO_FRAME, VIDEO_HEADER_LEN, VIDEO_KEY, VIDEO_SCREEN};

/// What the call asks of a picture, as `ToLink::Rate` carries it. A zero width or height is no limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rate {
    pub kbps: u32,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

/// What the link says about every picture: the codec the call sends in, and whether to hold.
#[derive(Debug, Clone, Copy, Default)]
pub struct Gate {
    pub codec: Option<VideoCodec>,
    pub paused: bool,
}

// codec_app_def.h: SetOption ids and the SBitrateInfo layout, which the crate does not re-export.
const OPTION_FRAME_RATE: c_int = 4;
const OPTION_BITRATE: c_int = 5;
const OPTION_MAX_BITRATE: c_int = 6;
const SPATIAL_LAYER_0: c_int = 0;
const SPATIAL_LAYER_ALL: c_int = 4;

#[repr(C)]
struct BitrateInfo {
    layer: c_int,
    bitrate: c_int,
}

/// One OpenH264 encoder at one picture size.
pub struct Encoder {
    inner: Inner,
    size: (usize, usize),
    bps: u32,
    fps: u32,
}

impl Encoder {
    pub fn new(kind: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Result<Self, String> {
        let bps = kbps.max(50) * 1000;
        let fps = fps.max(1);
        let cfg = EncoderConfig::new()
            .bitrate(BitRate::from_bps(bps))
            .max_frame_rate(FrameRate::from_hz(fps as f32))
            .rate_control_mode(RateControlMode::Bitrate)
            .usage_type(if kind == VideoKind::Screen { UsageType::ScreenContentRealTime } else { UsageType::CameraVideoRealTime })
            .vui(VuiConfig::bt601())
            .num_threads(if size.0 * size.1 > 1280 * 720 { 4 } else { 2 });
        let inner = Inner::with_api_config(OpenH264API::from_source(), cfg).map_err(|e| e.to_string())?;
        Ok(Self { inner, size, bps, fps })
    }

    pub fn size(&self) -> (usize, usize) {
        self.size
    }

    /// Bitrate and frame rate on the running encoder: its rate control takes them from the next
    /// frame, with no new stream and so no keyframe.
    pub fn set_rate(&mut self, kbps: u32, fps: u32) -> Result<(), String> {
        let bps = kbps.max(50) * 1000;
        let fps = fps.max(1);
        if bps != self.bps {
            // The layer's ceiling may never sit below its target: raise it first, lower it last.
            let order = if bps > self.bps { [(OPTION_MAX_BITRATE, SPATIAL_LAYER_0), (OPTION_BITRATE, SPATIAL_LAYER_ALL)] } else { [(OPTION_BITRATE, SPATIAL_LAYER_ALL), (OPTION_MAX_BITRATE, SPATIAL_LAYER_0)] };
            for (option, layer) in order {
                let mut info = BitrateInfo { layer, bitrate: bps as c_int };
                self.option(option, (&raw mut info).cast())?;
            }
            self.bps = bps;
        }
        if fps != self.fps {
            let mut hz = fps as f32;
            self.option(OPTION_FRAME_RATE, (&raw mut hz).cast())?;
            self.fps = fps;
        }
        Ok(())
    }

    fn option(&mut self, id: c_int, value: *mut c_void) -> Result<(), String> {
        // SAFETY: the encoder was initialised by its first frame (callers set rates only after
        // one), and `value` points at the type OpenH264 reads for `id`, alive for the call.
        let rc = unsafe { self.inner.raw_api().set_option(id as _, value) };
        if rc == 0 {
            Ok(())
        } else {
            Err(format!("OpenH264 refused option {id}: {rc}"))
        }
    }

    /// The bitrate and frame rate OpenH264 itself holds now.
    #[cfg(test)]
    fn held(&mut self) -> (c_int, f32) {
        let mut info = BitrateInfo { layer: SPATIAL_LAYER_ALL, bitrate: 0 };
        let mut hz = 0f32;
        // SAFETY: as in `option`, reading into the types OpenH264 writes for these ids.
        unsafe {
            self.inner.raw_api().get_option(OPTION_BITRATE as _, (&raw mut info).cast());
            self.inner.raw_api().get_option(OPTION_FRAME_RATE as _, (&raw mut hz).cast());
        }
        (info.bitrate, hz)
    }

    pub fn force_key(&mut self) {
        self.inner.force_intra_frame();
    }

    /// One picture at this encoder's size, appended to `out` as Annex-B. Some(keyframe) when it
    /// made a frame, None when its rate control skipped this one.
    pub fn encode(&mut self, pic: &[u8], ts_us: u64, out: &mut Vec<u8>) -> Result<Option<bool>, String> {
        let (w, h) = self.size;
        let (y, u, v) = i420::planes(pic, w, h);
        let src = YUVSlices::new((y, u, v), (w, h), (w, w / 2, w / 2));
        let bits = self.inner.encode_at(&src, Timestamp::from_millis(ts_us / 1000)).map_err(|e| e.to_string())?;
        if matches!(bits.frame_type(), FrameType::Skip | FrameType::Invalid) {
            return Ok(None);
        }
        let key = matches!(bits.frame_type(), FrameType::IDR);
        bits.write_vec(out);
        Ok(Some(key))
    }
}

/// One outgoing picture (a camera or a screen): its encoder, what the call asks of it, its counters.
pub struct Sender {
    kind: VideoKind,
    /// Frame rate and bitrate to send at, and the size limit; None while not capturing.
    spec: Option<Rate>,
    /// What the call last asked, kept across a stop so the next start begins there.
    asked: Option<Rate>,
    enc: Option<Encoder>,
    seq: u32,
    skip_next: bool,
    force_key: bool,
    last_sent: Option<u64>,
    frames: u32,
    bytes: u64,
    scaler: Scaler,
    scaled: Vec<u8>,
    last_len: usize,
    failed: bool,
}

impl Sender {
    pub fn new(kind: VideoKind) -> Self {
        Self { kind, spec: None, asked: None, enc: None, seq: 0, skip_next: false, force_key: true, last_sent: None, frames: 0, bytes: 0, scaler: Scaler::default(), scaled: Vec::new(), last_len: 0, failed: false }
    }

    pub fn kind(&self) -> VideoKind {
        self.kind
    }

    pub fn is_on(&self) -> bool {
        self.spec.is_some()
    }

    /// Begin sending at `fps` and `kbps`, or at what the call last asked; the first frame is a keyframe.
    pub fn start(&mut self, fps: u32, kbps: u32) {
        self.spec = Some(Rate { kbps, width: 0, height: 0, fps });
        self.force_key = true;
        self.seq = 0;
        self.last_sent = None;
        self.enc = None;
        if let Some(r) = self.asked {
            self.set_rate(r);
        }
    }

    pub fn stop(&mut self) {
        self.spec = None;
        self.enc = None;
        self.asked = None;
        self.scaled = Vec::new();
    }

    /// The call's new rung: bitrate and frame rate change on the running encoder; a new size
    /// takes effect, with a keyframe, at the next picture.
    pub fn set_rate(&mut self, r: Rate) {
        self.asked = Some(r);
        let Some(spec) = self.spec.as_mut() else { return };
        *spec = r;
        if let Some(enc) = self.enc.as_mut() {
            if let Err(e) = enc.set_rate(r.kbps, r.fps) {
                crate::log_warn!("[video] {e}; rebuilding the encoder");
                self.enc = None;
            }
        }
    }

    /// What the call last asked of this picture.
    pub fn asked(&self) -> Option<Rate> {
        self.asked
    }

    pub fn skip_next(&mut self) {
        self.skip_next = true;
    }

    /// The next frame sent is a keyframe.
    pub fn want_key(&mut self) {
        self.force_key = true;
    }

    /// The size frames go out at.
    pub fn size(&self) -> (usize, usize) {
        self.enc.as_ref().map_or((0, 0), Encoder::size)
    }

    /// Frames and bytes sent since the last call.
    pub fn take_stats(&mut self) -> (u32, u64) {
        (std::mem::take(&mut self.frames), std::mem::take(&mut self.bytes))
    }

    /// The size to send a `cw` x `ch` picture at: a camera fits the rung's box (turned for one
    /// held upright), a screen keeps to the rung's height. Even, never upscaled.
    pub fn target(&self, cw: usize, ch: usize) -> (usize, usize) {
        let Some(r) = self.spec else { return (0, 0) };
        let (mut w, mut h) = (cw, ch);
        if self.kind == VideoKind::Screen || r.width == 0 || r.height == 0 {
            let fit = |w: &mut usize, h: &mut usize, lim_w: u32, lim_h: u32| {
                let mut s: f32 = 1.0;
                if lim_h > 0 && ch > lim_h as usize {
                    s = s.min(lim_h as f32 / ch as f32);
                }
                if lim_w > 0 && cw > lim_w as usize {
                    s = s.min(lim_w as f32 / cw as f32);
                }
                if s < 1.0 {
                    *w = (cw as f32 * s).round() as usize;
                    *h = (ch as f32 * s).round() as usize;
                }
            };
            let lim_w = if self.kind == VideoKind::Screen { 0 } else { r.width };
            fit(&mut w, &mut h, lim_w, r.height);
        } else {
            let (tw, th) = if (ch > cw) == (r.height > r.width) { (r.width, r.height) } else { (r.height, r.width) };
            let (tw, th) = (tw as usize, th as usize);
            if cw > tw || ch > th {
                let s = (tw as f32 / cw as f32).min(th as f32 / ch as f32);
                w = (cw as f32 * s).round() as usize;
                h = (ch as f32 * s).round() as usize;
            }
        }
        (w & !1, h & !1)
    }

    /// One captured picture (packed I420, `w` x `h`, even) taken at `ts_us`: the link frame to
    /// send, or None when this one isn't sent (paused, skipped, early for the frame rate, another
    /// codec in use, or the encoder dropped it).
    pub fn frame(&mut self, pic: &[u8], w: usize, h: usize, ts_us: u64, gate: Gate) -> Option<Vec<u8>> {
        let spec = self.spec?;
        if gate.paused || self.skip_next || gate.codec != Some(VideoCodec::H264) {
            self.skip_next = false;
            return None;
        }
        let min_gap = (1e6 / spec.fps.max(1) as f64 * 0.9) as u64;
        if self.last_sent.is_some_and(|l| ts_us.saturating_sub(l) < min_gap) {
            return None;
        }
        self.last_sent = Some(ts_us);
        let (tw, th) = self.target(w, h);
        if tw < 2 || th < 2 || pic.len() < i420::len(w, h) {
            return None;
        }
        if self.enc.as_ref().is_none_or(|e| e.size() != (tw, th)) {
            self.enc = None;
            match Encoder::new(self.kind, (tw, th), spec.kbps, spec.fps) {
                Ok(e) => {
                    self.enc = Some(e);
                    self.force_key = true;
                    self.failed = false;
                }
                Err(e) => {
                    if !std::mem::replace(&mut self.failed, true) {
                        crate::log_warn!("[video] no H.264 encoder: {e}");
                    }
                    return None;
                }
            }
        }
        let pic = if (tw, th) == (w, h) {
            &pic[..i420::len(w, h)]
        } else {
            self.scaled.resize(i420::len(tw, th), 0);
            self.scaler.scale(pic, (w, h), &mut self.scaled, (tw, th));
            &self.scaled[..]
        };
        let enc = self.enc.as_mut()?;
        if std::mem::take(&mut self.force_key) {
            enc.force_key();
        }
        let mut buf = Vec::with_capacity(1 + VIDEO_HEADER_LEN + self.last_len + self.last_len / 4 + 64);
        buf.resize(1 + VIDEO_HEADER_LEN, 0);
        buf[0] = KIND_FRAME;
        let key = match enc.encode(pic, ts_us, &mut buf) {
            Ok(Some(key)) => key,
            Ok(None) => return None,
            Err(_) => {
                self.force_key = true;
                return None;
            }
        };
        let len = buf.len() - 1 - VIDEO_HEADER_LEN;
        if len == 0 || buf.len() > MAX_VIDEO_FRAME {
            self.force_key |= key;
            return None;
        }
        self.last_len = len;
        let flags = if key { VIDEO_KEY } else { 0 } | if self.kind == VideoKind::Screen { VIDEO_SCREEN } else { 0 };
        VideoHeader { seq: self.seq, ts_us, flags, codec: VideoCodec::H264 }.write(&mut buf[1..1 + VIDEO_HEADER_LEN]);
        self.seq = self.seq.wrapping_add(1);
        self.frames += 1;
        self.bytes += len as u64;
        Some(buf)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const H264: Gate = Gate { codec: Some(VideoCodec::H264), paused: false };

    /// A smooth gradient sliding along: easy enough that rate control never drops a frame.
    fn moving(w: usize, h: usize, t: usize) -> Vec<u8> {
        let mut pic = vec![128u8; i420::len(w, h)];
        for y in 0..h {
            for x in 0..w {
                pic[y * w + x] = (((x + t * 4) % 256 + (y % 256)) / 2) as u8;
            }
        }
        pic
    }

    /// Detail that keeps changing: what it costs depends on the bitrate it is given.
    fn busy(w: usize, h: usize, t: usize) -> Vec<u8> {
        let mut pic = vec![128u8; i420::len(w, h)];
        for y in 0..h {
            for x in 0..w {
                pic[y * w + x] = ((x * 7 + y * 3 + t * 11) ^ (x * y / 64 + t)) as u8;
            }
        }
        pic
    }

    fn header(msg: &[u8]) -> VideoHeader {
        assert_eq!(msg[0], KIND_FRAME);
        VideoHeader::parse(&msg[1..]).unwrap()
    }

    #[test]
    fn the_first_frame_is_an_annexb_keyframe_and_the_rest_are_not() {
        let mut s = Sender::new(VideoKind::Camera);
        s.start(30, 800);
        let mut sent = Vec::new();
        for t in 0..10 {
            sent.extend(s.frame(&moving(640, 360, t), 640, 360, t as u64 * 34_000, H264));
        }
        assert!(sent.len() >= 8, "{}", sent.len());
        assert!(header(&sent[0]).is_key());
        assert_eq!(&sent[0][1 + VIDEO_HEADER_LEN..1 + VIDEO_HEADER_LEN + 4], &[0, 0, 0, 1]);
        assert!(sent[1..].iter().all(|m| !header(m).is_key()));
        assert_eq!(s.size(), (640, 360));
    }

    #[test]
    fn a_rate_step_keeps_the_stream_going_without_a_keyframe() {
        let (w, h) = (640, 360);
        let mut s = Sender::new(VideoKind::Camera);
        s.start(30, 150);
        s.set_rate(Rate { kbps: 150, width: 640, height: 360, fps: 30 });
        let mut t = 0usize;
        let mut run = |s: &mut Sender, n: usize| {
            let mut out = Vec::new();
            for _ in 0..n {
                out.extend(s.frame(&busy(w, h, t), w, h, t as u64 * 34_000, H264));
                t += 1;
            }
            out
        };
        let low = run(&mut s, 30);
        s.set_rate(Rate { kbps: 2500, width: 640, height: 360, fps: 30 });
        let high = run(&mut s, 30);
        s.set_rate(Rate { kbps: 300, width: 640, height: 360, fps: 15 });
        let back = run(&mut s, 30);
        assert!(high.iter().chain(&back).all(|m| !header(m).is_key()), "a rate step forced a keyframe");
        let bytes = |v: &[Vec<u8>]| v[v.len() / 2..].iter().map(Vec::len).sum::<usize>();
        assert!(bytes(&high) > bytes(&low) * 2, "low {} high {}", bytes(&low), bytes(&high));
        assert!(!back.is_empty());
        assert_eq!(s.enc.as_mut().unwrap().held(), (300_000, 15.0), "the running encoder took the step");
        let seqs: Vec<u32> = low.iter().chain(&high).chain(&back).map(|m| header(m).seq).collect();
        assert!(seqs.windows(2).all(|p| p[1] == p[0] + 1));
    }

    #[test]
    fn a_new_size_restarts_from_a_keyframe() {
        let mut s = Sender::new(VideoKind::Camera);
        s.start(30, 800);
        s.set_rate(Rate { kbps: 800, width: 640, height: 360, fps: 30 });
        let a = s.frame(&moving(1280, 720, 0), 1280, 720, 0, H264).unwrap();
        let b = s.frame(&moving(1280, 720, 1), 1280, 720, 40_000, H264).unwrap();
        assert!(header(&a).is_key() && !header(&b).is_key());
        assert_eq!(s.size(), (640, 360));
        s.set_rate(Rate { kbps: 300, width: 480, height: 270, fps: 30 });
        let c = s.frame(&moving(1280, 720, 2), 1280, 720, 80_000, H264).unwrap();
        assert!(header(&c).is_key());
        assert_eq!(s.size(), (480, 270));
    }

    #[test]
    fn another_codec_or_a_pause_sends_nothing() {
        let mut s = Sender::new(VideoKind::Screen);
        s.start(30, 800);
        let pic = moving(320, 240, 0);
        assert!(s.frame(&pic, 320, 240, 0, Gate { codec: Some(VideoCodec::Vp8), paused: false }).is_none());
        assert!(s.frame(&pic, 320, 240, 100_000, Gate { codec: None, paused: false }).is_none());
        assert!(s.frame(&pic, 320, 240, 200_000, Gate { codec: Some(VideoCodec::H264), paused: true }).is_none());
        let m = s.frame(&pic, 320, 240, 300_000, H264).unwrap();
        assert!(header(&m).is_key() && header(&m).flags & VIDEO_SCREEN != 0);
    }

    #[test]
    fn sizes_follow_the_rung() {
        let mut cam = Sender::new(VideoKind::Camera);
        cam.start(30, 800);
        assert_eq!(cam.target(1920, 1080), (1920, 1080));
        cam.set_rate(Rate { kbps: 800, width: 640, height: 360, fps: 30 });
        assert_eq!(cam.target(1920, 1080), (640, 360));
        assert_eq!(cam.target(1080, 1920), (360, 640));
        assert_eq!(cam.target(320, 240), (320, 240));
        let mut screen = Sender::new(VideoKind::Screen);
        screen.start(5, 300);
        screen.set_rate(Rate { kbps: 300, width: 0, height: 720, fps: 5 });
        assert_eq!(screen.target(2560, 1440), (1280, 720));
        assert_eq!(screen.target(1280, 720), (1280, 720));
        screen.set_rate(Rate { kbps: 2500, width: 0, height: 0, fps: 30 });
        assert_eq!(screen.target(2560, 1440), (2560, 1440));
    }
}

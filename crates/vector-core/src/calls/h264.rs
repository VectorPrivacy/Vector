//! The H.264 sender behind a camera or a shared screen, for every native client: the app and
//! headless bots hand it I420 pictures and get back the video link's frames. It follows what the
//! call asks over the link (size, frame rate and bitrate, keyframes, skips, the codec in use), and
//! changes bitrate and frame rate on the running encoder, so a rate step costs no keyframe. Only a
//! new picture size rebuilds it.
//!
//! OpenH264 overruns its bitrate many times over on a busy picture, so the sender holds it to one:
//! a quality floor bounds what a frame costs, and captures wait until the bytes sent are paid for.
//!
//! OpenH264 is compiled from Cisco's source here. Cisco's patent licence covers only the binaries
//! Cisco distributes, so a build from source carries no H.264 patent licence from it; whoever ships
//! such a build answers for that, as for any H.264 encoder.

use std::os::raw::{c_int, c_void};

use openh264::encoder::{BitRate, Encoder as Inner, EncoderConfig, FrameRate, FrameType, QpRange, RateControlMode, UsageType, VuiConfig};
use openh264::formats::YUVSlices;
use openh264::{OpenH264API, Timestamp};
use openh264_sys2::{SEncParamExt, ENCODER_OPTION_SVC_ENCODE_PARAM_EXT};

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
    /// The wire is full: what is captured now would only queue.
    pub held: bool,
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

/// A keyframe is held to this much of a second at the sending rate, a delta to half a second:
/// bigger ones arrive too late to show, and everything behind them (voice too) waits.
const KEY_BUDGET_MS: usize = 750;
const DELTA_BUDGET_MS: usize = 500;
/// No tighter than this however low the rate: a legible screen costs that much.
const KEY_BUDGET_MIN: usize = 48 * 1024;
const DELTA_BUDGET_MIN: usize = 24 * 1024;
/// QP floors an oversized keyframe is encoded again at. Below the first, a floor changes nothing
/// OpenH264 would have chosen itself.
const QP_FLOORS: [u8; 4] = [38, 44, 48, QP_MAX];
const QP_FREE: u8 = 30;
const QP_MAX: u8 = 51;

/// A screen still over budget this many frames running, at a floor this coarse, is sent smaller:
/// fewer pixels at a finer step read better than every pixel smeared.
const SHRINK_FLOOR: u8 = 46;
const SHRINK_AFTER: u8 = 3;
/// Quarters of the height that may come off, and how long frames must stay cheap to give one back.
const SHRINK_MAX: u32 = 2;
const GROW_AFTER_US: u64 = 10_000_000;

/// A still screen is sent once more, sharp: OpenH264 never refines what does not change, so a
/// coarse picture would stay coarse. Frames this small for this long read as still.
const STILL_BYTES: usize = 1500;
const STILL_AFTER_US: u64 = 1_000_000;
/// What that one keyframe may cost, in milliseconds of the sending rate, and at most.
const SHARP_BUDGET_MS: usize = 2500;
const SHARP_BUDGET_MAX: usize = 512 * 1024;

/// The most bytes one frame may take at `kbps`.
fn budget(kbps: u32, key: bool) -> usize {
    let (ms, min) = if key { (KEY_BUDGET_MS, KEY_BUDGET_MIN) } else { (DELTA_BUDGET_MS, DELTA_BUDGET_MIN) };
    (kbps as usize * ms / 8).clamp(min, MAX_VIDEO_FRAME - VIDEO_HEADER_LEN - 1)
}

/// The floor for the next delta, from what this one cost against its budget: up fast, a step of
/// six halving the size, and down gently once there is room.
fn next_floor(floor: u8, len: usize, budget: usize) -> u8 {
    if len > budget {
        let step = (6.0 * (len as f32 / budget as f32).log2()).ceil().max(2.0) as u8;
        floor.max(QP_FREE).saturating_add(step).min(QP_MAX)
    } else if len < budget / 4 && floor > 0 {
        let lower = floor.saturating_sub(2);
        if lower > QP_FREE { lower } else { 0 }
    } else {
        floor
    }
}

/// A platform's hardware H.264 encoder at one picture size, in the same Annex-B, BT.601 limited
/// range. It takes a new rate on the running stream, and asked for a keyframe leads it with its
/// parameter sets.
pub trait Hardware: Send {
    /// False when it won't take the rate as it runs.
    fn set_rate(&mut self, kbps: u32, fps: u32) -> bool;
    /// One packed I420 picture appended to `out`: Ok(Some(keyframe)), Ok(None) when it gave no
    /// frame, Err when it is of no more use and software takes over.
    fn encode(&mut self, pic: &[u8], ts_us: u64, key: bool, out: &mut Vec<u8>) -> Result<Option<bool>, ()>;
}

/// Opens a hardware encoder for a size, rate and frame rate; None where the machine has none.
pub type HardwareOpen = fn(VideoKind, (usize, usize), u32, u32) -> Option<Box<dyn Hardware>>;

static HARDWARE: std::sync::OnceLock<HardwareOpen> = std::sync::OnceLock::new();

/// The app's hardware encoders, preferred by every sender from here on. Bots register none.
pub fn use_hardware(open: HardwareOpen) {
    let _ = HARDWARE.set(open);
}

enum Backend {
    Software(Inner),
    Hardware { enc: Box<dyn Hardware>, key: bool },
}

/// One H.264 encoder at one picture size: the hardware's, or OpenH264.
pub struct Encoder {
    inner: Backend,
    size: (usize, usize),
    bps: u32,
    fps: u32,
    floor: u8,
}

impl Encoder {
    pub fn new(kind: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Result<Self, String> {
        Self::with_floor(kind, size, kbps, fps, 0)
    }

    /// The hardware's where there is one, else OpenH264.
    fn best(kind: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Result<Self, String> {
        let (kbps, fps) = (kbps.max(50), fps.max(1));
        match HARDWARE.get().and_then(|open| open(kind, size, kbps, fps)) {
            Some(enc) => Ok(Self { inner: Backend::Hardware { enc, key: false }, size, bps: kbps * 1000, fps, floor: 0 }),
            None => Self::new(kind, size, kbps, fps),
        }
    }

    fn hardware(&self) -> bool {
        matches!(self.inner, Backend::Hardware { .. })
    }

    /// An encoder that never quantises finer than `floor` (0 leaves it free).
    fn with_floor(kind: VideoKind, size: (usize, usize), kbps: u32, fps: u32, floor: u8) -> Result<Self, String> {
        let bps = kbps.max(50) * 1000;
        let fps = fps.max(1);
        let cfg = EncoderConfig::new()
            .bitrate(BitRate::from_bps(bps))
            .max_frame_rate(FrameRate::from_hz(fps as f32))
            .rate_control_mode(RateControlMode::Bitrate)
            .qp(QpRange::new(floor, QP_MAX))
            // The sender paces by the clock. OpenH264 paying off the same bytes a frame at a
            // time would hold the picture twice over.
            .skip_frames(false)
            .usage_type(if kind == VideoKind::Screen { UsageType::ScreenContentRealTime } else { UsageType::CameraVideoRealTime })
            .vui(VuiConfig::bt601())
            .num_threads(if size.0 * size.1 > 1280 * 720 { 4 } else { 2 });
        let inner = Inner::with_api_config(OpenH264API::from_source(), cfg).map_err(|e| e.to_string())?;
        Ok(Self { inner: Backend::Software(inner), size, bps, fps, floor })
    }

    pub fn size(&self) -> (usize, usize) {
        self.size
    }

    /// Bitrate and frame rate on the running encoder: its rate control takes them from the next
    /// frame, with no new stream and so no keyframe.
    pub fn set_rate(&mut self, kbps: u32, fps: u32) -> Result<(), String> {
        let bps = kbps.max(50) * 1000;
        let fps = fps.max(1);
        if let Backend::Hardware { enc, .. } = &mut self.inner {
            if (bps, fps) != (self.bps, self.fps) && !enc.set_rate(bps / 1000, fps) {
                return Err("the hardware encoder refused a new rate".into());
            }
            (self.bps, self.fps) = (bps, fps);
            return Ok(());
        }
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

    /// Moves the quality floor on the running encoder, with no new stream and so no keyframe.
    fn set_floor(&mut self, floor: u8) -> Result<(), String> {
        let Backend::Software(inner) = &mut self.inner else { return Ok(()) };
        if floor == self.floor {
            return Ok(());
        }
        // SAFETY: the encoder has made a frame (callers move the floor only after one), and
        // OpenH264 fills the whole struct before any of it is read.
        unsafe {
            let mut params: SEncParamExt = std::mem::zeroed();
            let rc = inner.raw_api().get_option(ENCODER_OPTION_SVC_ENCODE_PARAM_EXT, (&raw mut params).cast());
            if rc != 0 {
                return Err(format!("OpenH264 would not give its settings: {rc}"));
            }
            params.iMinQp = floor.into();
            params.iMaxQp = QP_MAX.into();
            self.option(ENCODER_OPTION_SVC_ENCODE_PARAM_EXT as c_int, (&raw mut params).cast())?;
        }
        self.floor = floor;
        Ok(())
    }

    fn floor_after(&mut self, len: usize, budget: usize) {
        if let Err(e) = self.set_floor(next_floor(self.floor, len, budget)) {
            crate::log_warn!("[video] {e}");
        }
    }

    fn option(&mut self, id: c_int, value: *mut c_void) -> Result<(), String> {
        // SAFETY: the encoder was initialised by its first frame (callers set rates only after
        // one), and `value` points at the type OpenH264 reads for `id`, alive for the call.
        let Backend::Software(inner) = &mut self.inner else { return Ok(()) };
        // SAFETY: as above.
        let rc = unsafe { inner.raw_api().set_option(id as _, value) };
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
        let Backend::Software(inner) = &mut self.inner else { unreachable!("tests hold OpenH264") };
        unsafe {
            inner.raw_api().get_option(OPTION_BITRATE as _, (&raw mut info).cast());
            inner.raw_api().get_option(OPTION_FRAME_RATE as _, (&raw mut hz).cast());
        }
        (info.bitrate, hz)
    }

    pub fn force_key(&mut self) {
        match &mut self.inner {
            Backend::Software(inner) => inner.force_intra_frame(),
            Backend::Hardware { key, .. } => *key = true,
        }
    }

    /// One picture at this encoder's size, appended to `out` as Annex-B. Some(keyframe) when it
    /// made a frame, None when its rate control skipped this one.
    pub fn encode(&mut self, pic: &[u8], ts_us: u64, out: &mut Vec<u8>) -> Result<Option<bool>, String> {
        let (w, h) = self.size;
        let inner = match &mut self.inner {
            Backend::Software(inner) => inner,
            Backend::Hardware { enc, key } => {
                let made = enc.encode(pic, ts_us, std::mem::take(key), out);
                return made.map_err(|()| "the hardware encoder stopped".into());
            }
        };
        let (y, u, v) = i420::planes(pic, w, h);
        let src = YUVSlices::new((y, u, v), (w, h), (w, w / 2, w / 2));
        let bits = inner.encode_at(&src, Timestamp::from_millis(ts_us / 1000)).map_err(|e| e.to_string())?;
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
    /// The hardware let this picture down: OpenH264 carries it until it stops.
    software: bool,
    /// Bytes sent that the rate has not paid for yet, as of `paid_at`.
    owed: usize,
    paid_at: u64,
    /// Quarters of its height a busy screen is giving up.
    shrunk: u32,
    strain: u8,
    calm_from: Option<u64>,
    /// Something on the peer's screen was sent coarser or smaller than captured.
    blurred: bool,
    still_from: Option<u64>,
    /// The sharp picture for this stillness has gone: a peer it did not reach asks for an
    /// ordinary keyframe, and is not sent another big one.
    sharpened: bool,
}

impl Sender {
    pub fn new(kind: VideoKind) -> Self {
        Self { kind, spec: None, asked: None, enc: None, seq: 0, skip_next: false, force_key: true, last_sent: None, frames: 0, bytes: 0, scaler: Scaler::default(), scaled: Vec::new(), last_len: 0, failed: false, software: false, owed: 0, paid_at: 0, shrunk: 0, strain: 0, calm_from: None, blurred: false, still_from: None, sharpened: false }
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
        self.owed = 0;
        self.shrunk = 0;
        self.strain = 0;
        self.calm_from = None;
        self.blurred = false;
        self.still_from = None;
        self.sharpened = false;
        self.enc = None;
        self.software = false;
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
            let mut lim_h = r.height;
            if self.shrunk > 0 {
                let full = if lim_h > 0 { ch.min(lim_h as usize) } else { ch };
                lim_h = (full as u32 * (4 - self.shrunk) / 4).max(2);
            }
            fit(&mut w, &mut h, lim_w, lim_h);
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

    /// The picture at `to`, left in `scaled` when that differs from what was captured.
    fn scale_to(&mut self, pic: &[u8], from: (usize, usize), to: (usize, usize)) {
        if from != to {
            self.scaled.resize(i420::len(to.0, to.1), 0);
            self.scaler.scale(pic, from, &mut self.scaled, to);
        }
    }

    /// Nothing of an oversized keyframe has been sent, so it can be made again: coarser, and for
    /// a screen then smaller, until it fits. Leaves the last attempt in `buf`.
    fn fit_keyframe(&mut self, pic: &[u8], from: (usize, usize), ts_us: u64, spec: Rate, most: usize, buf: &mut Vec<u8>) -> Option<bool> {
        let mut key = true;
        // Hardware holds its own rate, and takes no quality floor to make a picture again with.
        while key && buf.len() - 1 - VIDEO_HEADER_LEN > most && !self.enc.as_ref()?.hardware() {
            let now = self.enc.as_ref()?.floor;
            let floor = match QP_FLOORS.into_iter().find(|&f| f > now) {
                Some(f) => f,
                None if self.kind == VideoKind::Screen && self.shrunk < SHRINK_MAX => {
                    self.shrunk += 1;
                    SHRINK_FLOOR
                }
                None => break,
            };
            let size = self.target(from.0, from.1);
            let mut coarser = Encoder::with_floor(self.kind, size, spec.kbps, spec.fps, floor).ok()?;
            self.scale_to(pic, from, size);
            let sized = if size == from { &pic[..i420::len(from.0, from.1)] } else { &self.scaled[..] };
            buf.truncate(1 + VIDEO_HEADER_LEN);
            match coarser.encode(sized, ts_us, buf) {
                Ok(Some(k)) => key = k,
                _ => {
                    self.force_key = true;
                    return None;
                }
            }
            self.enc = Some(coarser);
        }
        Some(key)
    }

    /// Takes a screen down a size when it stays over budget, and back up once it has been cheap.
    fn resize_after(&mut self, over: usize, cheap: bool, ts_us: u64) {
        if self.kind != VideoKind::Screen {
            return;
        }
        // Twice over is past arguing about.
        self.strain = match over {
            0 => 0,
            1 => self.strain + 1,
            _ => SHRINK_AFTER,
        };
        if self.strain >= SHRINK_AFTER && self.shrunk < SHRINK_MAX {
            self.shrunk += 1;
            self.strain = 0;
        }
        if !cheap {
            self.calm_from = None;
        } else if ts_us.saturating_sub(*self.calm_from.get_or_insert(ts_us)) >= GROW_AFTER_US && self.shrunk > 0 {
            self.shrunk -= 1;
            self.calm_from = None;
        }
    }

    /// One captured picture (packed I420, `w` x `h`, even) taken at `ts_us`: the link frame to
    /// send, or None when this one isn't sent (paused, skipped, early for the frame rate, another
    /// codec in use, the wire full or the rate still paying for the last ones, or the encoder
    /// dropped it).
    pub fn frame(&mut self, pic: &[u8], w: usize, h: usize, ts_us: u64, gate: Gate) -> Option<Vec<u8>> {
        let spec = self.spec?;
        if gate.paused || gate.held || self.skip_next || gate.codec != Some(VideoCodec::H264) {
            self.skip_next = false;
            return None;
        }
        let min_gap = (1e6 / spec.fps.max(1) as f64 * 0.9) as u64;
        if self.last_sent.is_some_and(|l| ts_us.saturating_sub(l) < min_gap) {
            return None;
        }
        self.last_sent = Some(ts_us);
        let paid = ts_us.saturating_sub(self.paid_at).saturating_mul(spec.kbps as u64) / 8000;
        self.owed = self.owed.saturating_sub(paid as usize);
        self.paid_at = ts_us;
        if self.owed > budget(spec.kbps, false) {
            return None;
        }
        let sharpen = self.kind == VideoKind::Screen
            && self.blurred
            && !self.sharpened
            && self.owed == 0
            && self.still_from.is_some_and(|t| ts_us.saturating_sub(t) >= STILL_AFTER_US);
        if sharpen {
            (self.shrunk, self.strain, self.enc) = (0, 0, None);
        }
        let allowed_key = if sharpen {
            (spec.kbps as usize * SHARP_BUDGET_MS / 8).clamp(budget(spec.kbps, true), SHARP_BUDGET_MAX)
        } else {
            budget(spec.kbps, true)
        };
        let (tw, th) = self.target(w, h);
        if tw < 2 || th < 2 || pic.len() < i420::len(w, h) {
            return None;
        }
        if self.enc.as_ref().is_none_or(|e| e.size() != (tw, th)) {
            self.enc = None;
            let open = if self.software { Encoder::new } else { Encoder::best };
            match open(self.kind, (tw, th), spec.kbps, spec.fps) {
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
        self.scale_to(pic, (w, h), (tw, th));
        let enc = self.enc.as_mut()?;
        if std::mem::take(&mut self.force_key) {
            enc.force_key();
        }
        let mut buf = Vec::with_capacity(1 + VIDEO_HEADER_LEN + self.last_len + self.last_len / 4 + 64);
        buf.resize(1 + VIDEO_HEADER_LEN, 0);
        buf[0] = KIND_FRAME;
        let sized = if (tw, th) == (w, h) { &pic[..i420::len(w, h)] } else { &self.scaled[..] };
        let mut key = match enc.encode(sized, ts_us, &mut buf) {
            Ok(Some(key)) => key,
            Ok(None) => {
                self.still_from.get_or_insert(ts_us);
                return None;
            }
            Err(e) => {
                // Hardware that stops mid-call is not asked again before the next one.
                if enc.hardware() {
                    crate::log_warn!("[video] {e}; encoding in software");
                    (self.software, self.enc) = (true, None);
                }
                self.force_key = true;
                return None;
            }
        };
        if key {
            key = self.fit_keyframe(pic, (w, h), ts_us, spec, allowed_key, &mut buf)?;
        }
        let enc = self.enc.as_mut()?;
        let len = buf.len() - 1 - VIDEO_HEADER_LEN;
        if len == 0 || buf.len() > MAX_VIDEO_FRAME {
            // The encoder counts this frame as sent: only a keyframe can follow it.
            self.force_key = true;
            enc.floor_after(len, budget(spec.kbps, key));
            return None;
        }
        self.blurred = enc.floor > 0 || self.shrunk > 0 || (self.blurred && !key);
        if sharpen {
            (self.sharpened, self.still_from) = (true, None);
        } else if len < STILL_BYTES {
            self.still_from.get_or_insert(ts_us);
        } else {
            self.still_from = None;
            // The screen changed: its next stillness is owed a sharp picture of its own.
            self.sharpened &= key || len < budget(spec.kbps, false) / 8;
        }
        // A keyframe's floor stands unless it left room to spare.
        let allowed = if key { allowed_key } else { budget(spec.kbps, false) };
        let over = if enc.floor >= SHRINK_FLOOR { (len.saturating_sub(1) / allowed).min(2) } else { 0 };
        let cheap = enc.floor == 0 && len < allowed / 4;
        enc.floor_after(len, allowed);
        // A sharp picture is paid for like any keyframe: what moves next is not made to wait for it.
        self.owed += len.min(budget(spec.kbps, true));
        self.resize_after(over, cheap, ts_us);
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

    const H264: Gate = Gate { codec: Some(VideoCodec::H264), paused: false, held: false };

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
        let mut ts = 0;
        let mut run = |s: &mut Sender, n: usize, gap: u64| {
            let mut out = Vec::new();
            for _ in 0..n {
                out.extend(s.frame(&busy(w, h, t), w, h, ts, H264));
                t += 1;
                ts += gap;
            }
            out
        };
        // Spaced out, so the lowest rate has time to pay off its opening keyframe.
        let low = run(&mut s, 30, 170_000);
        s.set_rate(Rate { kbps: 2500, width: 640, height: 360, fps: 30 });
        let high = run(&mut s, 30, 34_000);
        s.set_rate(Rate { kbps: 300, width: 640, height: 360, fps: 15 });
        let back = run(&mut s, 30, 34_000);
        assert!([&high, &back].iter().all(|v| !header(&v[0]).is_key()), "a rate step forced a keyframe");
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
        assert!(s.frame(&pic, 320, 240, 0, Gate { codec: Some(VideoCodec::Vp8), ..H264 }).is_none());
        assert!(s.frame(&pic, 320, 240, 100_000, Gate { codec: None, ..H264 }).is_none());
        assert!(s.frame(&pic, 320, 240, 200_000, Gate { paused: true, ..H264 }).is_none());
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

    /// Static noise in every plane: nothing predicts it, so it costs all an encoder will spend.
    fn noise(w: usize, h: usize, t: usize) -> Vec<u8> {
        let mut s = 0x9E37_79B9_7F4A_7C15u64 ^ t as u64;
        (0..i420::len(w, h))
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s as u8
            })
            .collect()
    }

    #[test]
    fn a_keyframe_of_the_busiest_screen_still_fits_its_budget() {
        let mut s = Sender::new(VideoKind::Screen);
        s.start(15, 1500);
        let first = s.frame(&noise(1920, 1080, 0), 1920, 1080, 0, H264).expect("a picture");
        assert!(header(&first).is_key());
        let len = first.len() - 1 - VIDEO_HEADER_LEN;
        assert!(len <= budget(1500, true), "{len} bytes");
    }

    #[test]
    fn a_busy_screen_is_held_to_its_rate_and_sent_smaller() {
        let mut s = Sender::new(VideoKind::Screen);
        s.start(15, 600);
        let (mut bytes, secs) = (0, 20);
        for t in 0..secs * 15 {
            let pic = noise(1920, 1080, t % 4);
            bytes += s.frame(&pic, 1920, 1080, t as u64 * 66_667, H264).map_or(0, |f| f.len());
        }
        assert!(bytes / secs < 600 * 125 * 3 / 2, "{} bytes a second at 600 kbit", bytes / secs);
        assert!(s.size().1 < 1080, "{:?}", s.size());
        // A new start is a new screen: it begins at full size.
        s.start(15, 600);
        assert_eq!(s.target(1920, 1080), (1920, 1080));
    }

    /// Rows of small marks, as dense text: one still picture.
    fn page(w: usize, h: usize) -> Vec<u8> {
        let mut pic = vec![128u8; i420::len(w, h)];
        for y in 0..h {
            for x in 0..w {
                pic[y * w + x] = if ((x / 9) ^ (y / 17)) & 1 == 0 && (x * 7 + y * 13) % 11 < 5 { 20 } else { 230 };
            }
        }
        pic
    }

    #[test]
    fn a_still_screen_sent_coarse_is_sent_once_more_sharp() {
        let mut s = Sender::new(VideoKind::Screen);
        s.start(15, 1500);
        let pic = page(1280, 720);
        let mut keys = Vec::new();
        for t in 0..150 {
            let sent = s.frame(&pic, 1280, 720, t as u64 * 66_667, H264);
            keys.extend(sent.filter(|f| header(f).is_key()).map(|f| f.len() - 1 - VIDEO_HEADER_LEN));
        }
        assert_eq!(keys.len(), 2, "{keys:?}");
        assert!(keys[0] <= budget(1500, true) && keys[1] > keys[0] * 2, "{keys:?}");
    }

    #[test]
    fn a_full_wire_holds_captures_and_keeps_the_keyframe_asked_for() {
        let mut s = Sender::new(VideoKind::Camera);
        s.start(30, 800);
        assert!(s.frame(&moving(640, 360, 0), 640, 360, 0, H264).is_some());
        s.want_key();
        assert!(s.frame(&moving(640, 360, 1), 640, 360, 100_000, Gate { held: true, ..H264 }).is_none());
        let next = s.frame(&moving(640, 360, 2), 640, 360, 200_000, H264).expect("released");
        assert!(header(&next).is_key());
    }

    #[test]
    fn the_quality_floor_rises_fast_and_falls_gently() {
        assert_eq!(next_floor(0, 100, 1000), 0);
        assert_eq!(next_floor(0, 2000, 1000), QP_FREE + 6);
        assert_eq!(next_floor(48, 8000, 1000), QP_MAX);
        assert_eq!(next_floor(40, 100, 1000), 38);
        assert_eq!(next_floor(32, 100, 1000), 0);
        assert_eq!(next_floor(40, 600, 1000), 40);
    }
}

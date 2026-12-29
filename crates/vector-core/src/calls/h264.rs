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

use std::collections::VecDeque;
use std::os::raw::{c_int, c_void};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TryRecvError};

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

/// An access unit a hardware encoder finished: the picture it is of, and whether it is a keyframe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coded {
    pub ts_us: u64,
    pub key: bool,
}

/// A platform's hardware H.264 encoder at one picture size, in the same Annex-B, BT.601 limited
/// range, never reordering. It takes a new rate on the running stream, and asked for a keyframe
/// leads it with its parameter sets. An Err from it means it is of no more use.
pub trait Hardware: Send {
    /// False when it won't take the rate as it runs.
    fn set_rate(&mut self, kbps: u32, fps: u32) -> bool;
    /// Takes in one packed I420 picture. False when it had no room and the picture is dropped.
    fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()>;
    /// The next finished access unit, appended to `out`, without waiting for one.
    fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()>;
}

/// The app's hardware encoders.
#[derive(Clone, Copy)]
pub struct HardwareEncoders {
    /// Opens one for a size, rate and frame rate, on a thread that ends once it has: another
    /// drives and drops it. None where the machine has none.
    pub open: fn(VideoKind, (usize, usize), u32, u32) -> Option<Box<dyn Hardware>>,
    /// Widths and heights must be multiples of this.
    pub align: usize,
}

static HARDWARE: std::sync::OnceLock<HardwareEncoders> = std::sync::OnceLock::new();

/// Every sender prefers these from here on. Bots register none.
pub fn use_hardware(encoders: HardwareEncoders) {
    let _ = HARDWARE.set(encoders);
}

/// `size` cut to multiples of `align`, giving up a little of one side where that keeps its shape
/// closer than cutting each on its own.
fn aligned((w, h): (usize, usize), align: usize) -> (usize, usize) {
    if align <= 2 || (w % align == 0 && h % align == 0) || w < align * 4 || h < align * 4 {
        return (w, h);
    }
    let cut = |n: usize| n / align * align;
    let off = |(a, b): (usize, usize)| (a * h).abs_diff(b * w) as f64 / (b * h) as f64;
    let (cw, ch) = (cut(w), cut(h));
    [(cw, ch), (cut(ch * w / h), ch), (cw, cut(cw * h / w))].into_iter().min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or((cw, ch))
}

/// Whether two sizes are one picture at two scales, give or take the cut to an even or aligned size.
fn same_shape(a: (usize, usize), b: (usize, usize)) -> bool {
    (a.0 * b.1).abs_diff(b.0 * a.1) * 20 <= b.0 * a.1
}

/// Pictures a hardware encoder may hold before captures are dropped rather than queued.
const HARDWARE_DEPTH: usize = 2;
/// How often a wasteful picture of one may be withheld.
const WITHHOLD_EVERY_US: u64 = 1_000_000;
/// Phones' encoders can spend a third more than they are asked. One whose pictures leave a debt is
/// asked for less, a step at a time and never below the least percentage.
const TRIM_EVERY_US: u64 = 300_000;
const TRIM_STEP: u32 = 10;
const TRIM_LEAST: u32 = 60;
/// The longest a picture may stay in one: its first waits for the hardware to wake.
const HARDWARE_STALL_US: u64 = 1_000_000;

/// A hardware encoder being opened, away from the pictures: a driver can take a second over it.
struct Opening {
    size: (usize, usize),
    rate: (u32, u32),
    done: Receiver<Option<Box<dyn Hardware>>>,
}

impl Opening {
    fn new(hw: HardwareEncoders, kind: VideoKind, size: (usize, usize), spec: Rate) -> Self {
        let rate = (spec.kbps.max(50), spec.fps.max(1));
        let (tx, done) = sync_channel(1);
        let open = move || {
            let _ = tx.send((hw.open)(kind, size, rate.0, rate.1));
        };
        // One that can't start drops its end, which reads as no hardware.
        let _ = std::thread::Builder::new().name("video-encoder".into()).spawn(open);
        Self { size, rate, done }
    }
}

/// A hardware encoder, and the pictures it is holding.
struct Chip {
    enc: Box<dyn Hardware>,
    key: bool,
    held: VecDeque<u64>,
    proof: Option<Proof>,
}

/// Reads a new encoder's pictures back until enough of them, one with some detail in it, match
/// what went in: phones ship encoders that open and then give green or sheared pictures, and a
/// camera's first ones are black, which proves nothing. Those up to the detail are held for the
/// answer; the rest go out while a thread of its own reads them, which takes a phone too long.
struct Proof {
    want: VecDeque<(u64, Means)>,
    seen: u32,
    stage: Stage,
}

enum Stage {
    First(Reader),
    Rest { to: SyncSender<(Vec<u8>, Means)>, answer: Receiver<bool> },
}

struct Reader(openh264::decoder::Decoder);

impl Reader {
    fn matches(&mut self, au: &[u8], want: &Means) -> bool {
        decode_means(&mut self.0, au).is_some_and(|got| alike(&got, want))
    }
}

impl Proof {
    /// More than the 16 references a stream may keep, which is when OpenH264 runs out of room for
    /// one it can't follow.
    const ENOUGH: u32 = 20;
    /// Where it stops waiting for detail.
    const PICTURES: u32 = 90;

    fn new() -> Option<Self> {
        let dec = openh264::decoder::Decoder::new().ok()?;
        Some(Self { want: VecDeque::new(), seen: 0, stage: Stage::First(Reader(dec)) })
    }

    /// None while there is more to see; then whether the encoder can be trusted.
    fn check(&mut self, ts_us: u64, au: &[u8]) -> Option<bool> {
        let Some((_, want)) = self.want.pop_front().filter(|(ts, _)| *ts == ts_us) else { return Some(false) };
        self.seen += 1;
        match &mut self.stage {
            Stage::First(reader) => {
                if !reader.matches(au, &want) {
                    return Some(false);
                }
                if self.seen >= Self::PICTURES {
                    return Some(true);
                }
                if detailed(&want) {
                    let (to, from) = sync_channel::<(Vec<u8>, Means)>(Self::ENOUGH as usize);
                    let (tell, answer) = sync_channel(1);
                    let Stage::First(mut reader) = std::mem::replace(&mut self.stage, Stage::Rest { to, answer }) else { return Some(false) };
                    self.seen = 0;
                    let read = move || {
                        let good = from.iter().take(Self::ENOUGH as usize).all(|(au, want)| reader.matches(&au, &want));
                        let _ = tell.send(good);
                    };
                    if std::thread::Builder::new().name("video-proof".into()).spawn(read).is_err() {
                        return Some(true);
                    }
                }
                None
            }
            Stage::Rest { to, .. } => {
                if self.seen <= Self::ENOUGH {
                    let _ = to.try_send((au.to_vec(), want));
                }
                self.answer()
            }
        }
    }

    /// What the thread has found, if it is done.
    fn answer(&self) -> Option<bool> {
        match &self.stage {
            Stage::First(_) => None,
            Stage::Rest { answer, .. } => answer.try_recv().ok(),
        }
    }
}

impl Chip {
    fn push(&mut self, pic: &[u8], size: (usize, usize), ts_us: u64) -> Result<(), &'static str> {
        if self.held.front().is_some_and(|&t| ts_us.saturating_sub(t) > HARDWARE_STALL_US) {
            return Err("the hardware encoder stalled");
        }
        if self.held.len() >= HARDWARE_DEPTH {
            return Ok(());
        }
        if !self.enc.push(pic, ts_us, self.key).map_err(|()| "the hardware encoder refused a picture")? {
            return Ok(());
        }
        if let Some(proof) = &mut self.proof {
            proof.want.push_back((ts_us, means(i420::planes(pic, size.0, size.1), (size.0, size.0 / 2), size)));
        }
        self.key = false;
        self.held.push_back(ts_us);
        Ok(())
    }

    fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, &'static str> {
        let from = out.len();
        let Some(coded) = self.enc.pull(out).map_err(|()| "the hardware encoder stopped")? else { return Ok(None) };
        while self.held.front().is_some_and(|&t| t <= coded.ts_us) {
            self.held.pop_front();
        }
        match self.proof.as_mut().and_then(|p| p.check(coded.ts_us, &out[from..])) {
            Some(true) => self.proof = None,
            Some(false) => return Err("the hardware encoder's picture is wrong"),
            None => {}
        }
        Ok(Some(coded))
    }
}

/// Average luma and chroma over a grid of blocks: what survives any bitrate, and nothing else.
pub type Means = Vec<u8>;
const GRID: (usize, usize) = (8, 8);

pub fn means((y, u, v): (&[u8], &[u8], &[u8]), (ys, cs): (usize, usize), (w, h): (usize, usize)) -> Means {
    let mut out = Vec::with_capacity(GRID.0 * GRID.1 * 3);
    for (plane, stride, w, h) in [(y, ys, w, h), (u, cs, w / 2, h / 2), (v, cs, w / 2, h / 2)] {
        for gy in 0..GRID.1 {
            for gx in 0..GRID.0 {
                let (xs, rows) = (gx * w / GRID.0..(gx + 1) * w / GRID.0, gy * h / GRID.1..(gy + 1) * h / GRID.1);
                let n = (xs.len() * rows.len()).max(1) as u64;
                let sum: u64 = rows.map(|r| plane[r * stride..][xs.clone()].iter().map(|&p| u64::from(p)).sum::<u64>()).sum();
                out.push((sum / n) as u8);
            }
        }
    }
    out
}

/// Whether two pictures' averages are of one picture, plane by plane. A sheared or miscoloured one is tens away.
pub fn alike(a: &[u8], b: &[u8]) -> bool {
    const APART: usize = 10;
    let plane = (GRID.0 * GRID.1).max(1);
    a.len() == b.len()
        && a.chunks(plane).zip(b.chunks(plane)).all(|(a, b)| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as usize).sum::<usize>() <= APART * a.len())
}

/// Whether a picture's averages differ enough across it to tell a sheared one.
pub fn detailed(m: &[u8]) -> bool {
    let luma = &m[..m.len() / 3];
    luma.iter().max().zip(luma.iter().min()).is_some_and(|(hi, lo)| hi - lo > 40)
}

/// What an access unit decodes to in software, as `means` weighs it.
pub fn decode_means(dec: &mut openh264::decoder::Decoder, au: &[u8]) -> Option<Means> {
    use openh264::formats::YUVSource;
    let pic = dec.decode(au).ok()??;
    let (ys, us, _) = pic.strides();
    Some(means((pic.y(), pic.u(), pic.v()), (ys, us), pic.dimensions()))
}

enum Backend {
    Software(Inner),
    Hardware(Chip),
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

    fn on_chip(enc: Box<dyn Hardware>, size: (usize, usize), kbps: u32, fps: u32) -> Self {
        let chip = Chip { enc, key: true, held: VecDeque::new(), proof: Proof::new() };
        Self { inner: Backend::Hardware(chip), size, bps: kbps * 1000, fps, floor: 0 }
    }

    fn hardware(&self) -> bool {
        matches!(self.inner, Backend::Hardware(_))
    }

    fn holding(&self) -> bool {
        matches!(&self.inner, Backend::Hardware(c) if !c.held.is_empty())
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
        if let Backend::Hardware(chip) = &mut self.inner {
            if (bps, fps) != (self.bps, self.fps) && !chip.enc.set_rate(bps / 1000, fps) {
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
            Backend::Hardware(chip) => chip.key = true,
        }
    }

    /// One picture at this encoder's size, appended to `out` as Annex-B. Some(keyframe) when it
    /// made a frame, None when its rate control skipped this one or hardware is still at it.
    pub fn encode(&mut self, pic: &[u8], ts_us: u64, out: &mut Vec<u8>) -> Result<Option<bool>, String> {
        let (w, h) = self.size;
        let inner = match &mut self.inner {
            Backend::Software(inner) => inner,
            Backend::Hardware(chip) => {
                chip.push(pic, self.size, ts_us)?;
                return Ok(chip.pull(out)?.map(|c| c.key));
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

/// Room for the link's kind byte and header, then a picture about as big as the last.
fn new_frame(last_len: usize) -> Vec<u8> {
    let mut buf = Vec::with_capacity(1 + VIDEO_HEADER_LEN + last_len + last_len / 4 + 64);
    buf.resize(1 + VIDEO_HEADER_LEN, 0);
    buf[0] = KIND_FRAME;
    buf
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
    /// What the last keyframe came to.
    key_len: usize,
    /// A hardware picture was withheld: those that build on it go nowhere until a keyframe.
    broken: bool,
    withheld_at: Option<u64>,
    /// The percentage of the rate hardware is asked for, and when that last moved.
    trim: u32,
    trimmed_at: u64,
    failed: bool,
    /// The machine's hardware encoders, and the one on its way. OpenH264 carries the picture until
    /// that is ready.
    hw: Option<HardwareEncoders>,
    opening: Option<Opening>,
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
    /// The next keyframe is that sharp picture.
    sharpening: bool,
}

impl Sender {
    pub fn new(kind: VideoKind) -> Self {
        Self { kind, spec: None, asked: None, enc: None, seq: 0, skip_next: false, force_key: true, last_sent: None, frames: 0, bytes: 0, scaler: Scaler::default(), scaled: Vec::new(), last_len: 0, key_len: 0, broken: false, withheld_at: None, trim: 100, trimmed_at: 0, failed: false, hw: None, opening: None, software: false, owed: 0, paid_at: 0, shrunk: 0, strain: 0, calm_from: None, blurred: false, still_from: None, sharpened: false, sharpening: false }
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
        self.sharpening = false;
        (self.key_len, self.broken, self.withheld_at) = (0, false, None);
        (self.trim, self.trimmed_at) = (100, 0);
        self.enc = None;
        self.hw = HARDWARE.get().copied();
        self.opening = None;
        self.software = false;
        if let Some(r) = self.asked {
            self.set_rate(r);
        }
    }

    pub fn stop(&mut self) {
        self.spec = None;
        self.enc = None;
        self.opening = None;
        self.asked = None;
        self.scaled = Vec::new();
    }

    /// The call's new rung: bitrate and frame rate change on the running encoder; a new size
    /// takes effect, with a keyframe, at the next picture.
    pub fn set_rate(&mut self, r: Rate) {
        self.asked = Some(r);
        let Some(spec) = self.spec.as_mut() else { return };
        if r.kbps < spec.kbps {
            // Owed as time, not bytes: at a lower rate the same bytes would stop the picture for longer.
            self.owed = (self.owed as u64 * r.kbps as u64 / spec.kbps as u64) as usize;
        }
        *spec = r;
        if let Some(enc) = self.enc.as_mut() {
            let kbps = if enc.hardware() { r.kbps * self.trim / 100 } else { r.kbps };
            if let Err(e) = enc.set_rate(kbps, r.fps) {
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

    /// Whether the machine's own encoder is making this picture.
    pub fn on_hardware(&self) -> bool {
        self.enc.as_ref().is_some_and(Encoder::hardware)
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

    /// `target`, cut to what the hardware takes: OpenH264 keeps to it too while hardware may follow.
    fn fitted(&self, cw: usize, ch: usize) -> (usize, usize) {
        let size = self.target(cw, ch);
        self.hw.filter(|_| !self.software).map_or(size, |hw| aligned(size, hw.align))
    }

    /// Has a hardware encoder of `size` opened, and takes it up once it is ready. A still screen
    /// sent sharp is left alone: only a coarser picture could follow.
    fn seek_hardware(&mut self, size: (usize, usize), spec: Rate) {
        let Some(hw) = self.hw.filter(|_| !self.software && !self.sharpening && !self.sharpened) else { return };
        if size.0 < 2 || size.1 < 2 {
            return;
        }
        if self.enc.as_ref().is_some_and(|e| e.hardware() && e.size() == size) {
            self.opening = None;
            return;
        }
        if self.opening.as_ref().is_none_or(|o| o.size != size) {
            self.opening = Some(Opening::new(hw, self.kind, size, spec));
        }
        let Some(Opening { rate, done, .. }) = &self.opening else { return };
        let (rate, opened) = (*rate, done.try_recv());
        match opened {
            Err(TryRecvError::Empty) => return,
            Ok(Some(enc)) => {
                let mut enc = Encoder::on_chip(enc, size, rate.0, rate.1);
                match enc.set_rate(spec.kbps, spec.fps) {
                    Ok(()) => (self.enc, self.force_key, self.failed, self.trim) = (Some(enc), true, false, 100),
                    Err(e) => self.leave_hardware(&e),
                }
            }
            Ok(None) | Err(TryRecvError::Disconnected) => self.software = true,
        }
        self.opening = None;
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
        while key && buf.len() - 1 - VIDEO_HEADER_LEN > most {
            let now = self.enc.as_ref()?.floor;
            let floor = match QP_FLOORS.into_iter().find(|&f| f > now) {
                Some(f) => f,
                None if self.kind == VideoKind::Screen && self.shrunk < SHRINK_MAX => {
                    self.shrunk += 1;
                    SHRINK_FLOOR
                }
                None => break,
            };
            let size = self.fitted(from.0, from.1);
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
        // The size already asked for is still on its way.
        if self.kind != VideoKind::Screen || (self.on_hardware() && self.opening.is_some()) {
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
            (self.shrunk, self.strain, self.enc, self.sharpening) = (0, 0, None, true);
        }
        let size = self.fitted(w, h);
        self.seek_hardware(size, spec);
        let (tw, th) = match &self.enc {
            // One already running stays until the next is ready, unless the picture has turned.
            Some(e) if e.hardware() && self.opening.is_some() && e.size().0 <= w && e.size().1 <= h && same_shape(e.size(), size) => e.size(),
            _ => self.fitted(w, h),
        };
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
        self.scale_to(pic, (w, h), (tw, th));
        let enc = self.enc.as_mut()?;
        if std::mem::take(&mut self.force_key) {
            enc.force_key();
        }
        let sized = if (tw, th) == (w, h) { &pic[..i420::len(w, h)] } else { &self.scaled[..] };
        let mut buf = new_frame(self.last_len);
        let coded = match &mut enc.inner {
            Backend::Hardware(chip) => {
                if let Err(e) = chip.push(sized, (tw, th), ts_us) {
                    self.leave_hardware(e);
                    return None;
                }
                return self.poll();
            }
            Backend::Software(_) => enc.encode(sized, ts_us, &mut buf),
        };
        let mut key = match coded {
            Ok(Some(key)) => key,
            Ok(None) => {
                self.still_from.get_or_insert(ts_us);
                return None;
            }
            Err(_) => {
                self.force_key = true;
                return None;
            }
        };
        if key {
            key = self.fit_keyframe(pic, (w, h), ts_us, spec, self.key_budget(spec), &mut buf)?;
        }
        self.finish(buf, Coded { ts_us, key }, spec)
    }

    /// A picture hardware has finished since, as `frame` returns one. Worth asking again soon
    /// while `waiting`.
    pub fn poll(&mut self) -> Option<Vec<u8>> {
        let spec = self.spec?;
        let Backend::Hardware(chip) = &mut self.enc.as_mut()?.inner else { return None };
        let mut buf = new_frame(self.last_len);
        match chip.pull(&mut buf) {
            Ok(coded) => self.finish(buf, coded?, spec),
            Err(e) => {
                self.leave_hardware(e);
                None
            }
        }
    }

    /// Whether hardware is still at a picture `poll` will have.
    pub fn waiting(&self) -> bool {
        self.enc.as_ref().is_some_and(Encoder::holding)
    }

    /// Asks hardware for less while its pictures leave a debt, and for its full rate back once they don't.
    fn trim_after(&mut self, ts_us: u64, spec: Rate) {
        if ts_us.saturating_sub(self.trimmed_at) < TRIM_EVERY_US {
            return;
        }
        let most = budget(spec.kbps, false);
        let trim = if self.owed > most / 2 {
            self.trim.saturating_sub(TRIM_STEP).max(TRIM_LEAST)
        } else if self.owed < most / 8 {
            (self.trim + TRIM_STEP / 2).min(100)
        } else {
            self.trim
        };
        if trim == self.trim {
            return;
        }
        let Some(enc) = self.enc.as_mut().filter(|e| e.hardware()) else { return };
        self.trimmed_at = ts_us;
        if enc.set_rate(spec.kbps * trim / 100, spec.fps).is_ok() {
            self.trim = trim;
        }
    }

    /// Hardware that fails mid-call is not asked again before the next start.
    fn leave_hardware(&mut self, why: &str) {
        crate::log_warn!("[video] {why}; encoding in software");
        (self.software, self.enc, self.opening, self.force_key) = (true, None, None, true);
    }

    /// What the next keyframe may cost.
    fn key_budget(&self, spec: Rate) -> usize {
        let usual = budget(spec.kbps, true);
        if self.sharpening { (spec.kbps as usize * SHARP_BUDGET_MS / 8).clamp(usual, SHARP_BUDGET_MAX) } else { usual }
    }

    /// Whether hardware's picture is one a keyframe would replace for much less. Phones' rate control
    /// opens with such a picture, a second or more of the rate, and everything behind it waits.
    fn wasteful(&self, len: usize, allowed: usize, ts_us: u64) -> bool {
        len > allowed && self.key_len > 0 && len > self.key_len * 2 && self.withheld_at.is_none_or(|t| ts_us.saturating_sub(t) > WITHHOLD_EVERY_US)
    }

    /// Accounts for an encoded picture and heads it for the link.
    fn finish(&mut self, mut buf: Vec<u8>, Coded { ts_us, key }: Coded, spec: Rate) -> Option<Vec<u8>> {
        let allowed = if key { self.key_budget(spec) } else { budget(spec.kbps, false) };
        let sharp = key && std::mem::take(&mut self.sharpening);
        let wasteful = self.wasteful(buf.len() - 1 - VIDEO_HEADER_LEN, allowed, ts_us);
        let enc = self.enc.as_mut()?;
        let hardware = enc.hardware();
        let len = buf.len() - 1 - VIDEO_HEADER_LEN;
        if hardware && !key {
            if !self.broken && wasteful {
                self.withheld_at = Some(ts_us);
                self.broken = true;
                self.force_key = true;
            }
            if self.broken {
                return None;
            }
        }
        self.broken = false;
        if len == 0 || buf.len() > MAX_VIDEO_FRAME {
            self.broken = hardware;
            // The encoder counts this frame as sent: only a keyframe can follow it.
            self.force_key = true;
            enc.floor_after(len, budget(spec.kbps, key));
            if hardware && len > 0 {
                self.resize_after(2, false, ts_us);
            }
            return None;
        }
        self.blurred = enc.floor > 0 || self.shrunk > 0 || (self.blurred && !key);
        if sharp {
            (self.sharpened, self.still_from) = (true, None);
        } else if len < STILL_BYTES {
            self.still_from.get_or_insert(ts_us);
        } else {
            self.still_from = None;
            // The screen changed: its next stillness is owed a sharp picture of its own.
            self.sharpened &= key || len < budget(spec.kbps, false) / 8;
        }
        // A keyframe's floor stands unless it left room to spare.
        // Hardware has no floor to tell a sudden change on screen, which costs one big picture, from
        // a screen it can't afford: only several running count.
        let over = if hardware { usize::from(len > allowed) } else if enc.floor >= SHRINK_FLOOR { (len.saturating_sub(1) / allowed).min(2) } else { 0 };
        let cheap = enc.floor == 0 && len < allowed / 4;
        enc.floor_after(len, allowed);
        // A sharp picture is paid for like any keyframe: what moves next is not made to wait for it.
        self.owed += len.min(budget(spec.kbps, true));
        if hardware {
            self.trim_after(ts_us, spec);
        }
        self.resize_after(over, cheap, ts_us);
        self.last_len = len;
        if key {
            self.key_len = len;
        }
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

    /// An encoder as hardware behaves: each picture comes out one call after it went in.
    struct Fake {
        inner: Encoder,
        queue: VecDeque<(Vec<u8>, Coded)>,
        fault: Fault,
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Fault {
        None,
        Green,
        Stops,
        Swallows,
        /// Five good pictures, then green ones.
        Sours,
    }

    impl Hardware for Fake {
        fn set_rate(&mut self, kbps: u32, fps: u32) -> bool {
            self.inner.set_rate(kbps, fps).is_ok()
        }

        fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()> {
            if key {
                self.inner.force_key();
            }
            let mut pic = pic.to_vec();
            if self.fault == Fault::Green || (self.fault == Fault::Sours && ts_us > 150_000) {
                let luma = self.inner.size.0 * self.inner.size.1;
                pic[luma..].fill(0);
            }
            let mut au = Vec::new();
            let key = self.inner.encode(&pic, ts_us, &mut au).unwrap().unwrap();
            self.queue.push_back((au, Coded { ts_us, key }));
            Ok(true)
        }

        fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()> {
            match self.fault {
                Fault::Stops if self.queue.front().is_some_and(|(_, c)| c.ts_us > 200_000) => return Err(()),
                Fault::Swallows => return Ok(None),
                _ => {}
            }
            if self.queue.len() < 2 {
                return Ok(None);
            }
            let (au, coded) = self.queue.pop_front().unwrap();
            out.extend(au);
            Ok(Some(coded))
        }
    }

    fn on_fake(fault: Fault) -> (Sender, Vec<(VideoHeader, Vec<u8>)>) {
        let mut s = Sender::new(VideoKind::Camera);
        s.start(30, 800);
        let inner = Encoder::new(VideoKind::Camera, (640, 352), 800, 30).unwrap();
        s.enc = Some(Encoder::on_chip(Box::new(Fake { inner, queue: VecDeque::new(), fault }), (640, 352), 800, 30));
        let mut sent = Vec::new();
        for t in 0..60 {
            sent.extend(s.frame(&moving(640, 352, t), 640, 352, t as u64 * 34_000, H264).map(|f| (header(&f), f)));
        }
        (s, sent)
    }

    #[test]
    fn hardware_pictures_go_out_under_their_own_times() {
        let (s, sent) = on_fake(Fault::None);
        assert!(s.waiting() && !s.software);
        assert_eq!(sent.len(), 59);
        for (i, (h, _)) in sent.iter().enumerate() {
            assert_eq!((h.seq, h.ts_us, h.is_key()), (i as u32, i as u64 * 34_000, i == 0));
        }
    }

    /// Hardware that takes 150 ms to open, as `use_hardware` would register it.
    fn slow(_: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Option<Box<dyn Hardware>> {
        std::thread::sleep(std::time::Duration::from_millis(150));
        let inner = Encoder::new(VideoKind::Camera, size, kbps, fps).ok()?;
        Some(Box::new(Fake { inner, queue: VecDeque::new(), fault: Fault::None }))
    }

    /// Sends pictures from the `from`th until `done`: how many that took, and what went out.
    fn until(s: &mut Sender, from: usize, done: impl Fn(&Sender) -> bool) -> (usize, Vec<Vec<u8>>) {
        let mut sent = Vec::new();
        for t in from..from + 400 {
            sent.extend(s.frame(&moving(640, 360, t), 640, 360, t as u64 * 34_000, H264));
            if done(s) {
                return (t + 1, sent);
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("never got there");
    }

    #[test]
    fn software_carries_the_picture_while_hardware_opens() {
        let mut s = Sender::new(VideoKind::Camera);
        s.start(30, 800);
        s.hw = Some(HardwareEncoders { open: slow, align: 16 });
        let (t, sent) = until(&mut s, 0, Sender::on_hardware);
        assert!(sent.len() > 3 && sent.len() + 1 >= t, "{} of {t}", sent.len());
        assert_eq!(sent.iter().filter(|f| header(f).is_key()).count(), 1);
        assert_eq!(s.size(), (624, 352));

        // A new size: the one running goes on until the next is ready.
        s.set_rate(Rate { kbps: 400, width: 320, height: 180, fps: 30 });
        let (t, sent) = until(&mut s, t, |s| s.size().0 < 624);
        assert!(s.on_hardware());
        let keys: Vec<_> = sent.iter().enumerate().filter(|(_, f)| header(f).is_key()).map(|(i, _)| i).collect();
        assert_eq!(keys, [0], "only the first hardware picture");
        assert!(sent.len() > 3);
        let (_, sent) = until(&mut s, t, |s| s.frames > 0 && !s.waiting() || s.seq > 40);
        assert!(!sent.is_empty());
    }

    /// Hardware that gives each picture as many bytes as its first one says.
    struct Priced {
        inner: Fake,
    }

    impl Hardware for Priced {
        fn set_rate(&mut self, _: u32, _: u32) -> bool {
            true
        }

        fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()> {
            let big = pic[0] == 255;
            let pushed = self.inner.push(pic, ts_us, key);
            if big {
                // Filler: a decoder passes over it.
                let (au, _) = self.inner.queue.back_mut().unwrap();
                au.extend_from_slice(&[0, 0, 0, 1, 12]);
                au.resize(au.len() + 90_000, 0xFF);
                au.push(0x80);
            }
            pushed
        }

        fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()> {
            self.inner.pull(out)
        }
    }

    /// A 600 kbps screen whose pictures are big where `big` says: the furthest it shrank.
    fn shrunk_by(big: impl Fn(usize) -> bool) -> u32 {
        let mut s = Sender::new(VideoKind::Screen);
        s.start(8, 600);
        let inner = Encoder::new(VideoKind::Screen, (640, 352), 600, 8).unwrap();
        let fake = Fake { inner, queue: VecDeque::new(), fault: Fault::None };
        s.enc = Some(Encoder::on_chip(Box::new(Priced { inner: fake }), (640, 352), 600, 8));
        let mut most = 0;
        for t in 0..24 {
            let mut pic = moving(640, 352, t);
            pic[0] = if big(t) { 255 } else { 0 };
            // Far enough apart for one big picture to be paid for.
            s.frame(&pic, 640, 352, t as u64 * 900_000, H264);
            most = most.max(s.shrunk);
        }
        most
    }

    #[test]
    fn a_picture_dearer_than_a_keyframe_is_replaced_by_one() {
        let mut s = Sender::new(VideoKind::Camera);
        s.start(30, 800);
        let inner = Encoder::new(VideoKind::Camera, (640, 352), 800, 30).unwrap();
        let fake = Fake { inner, queue: VecDeque::new(), fault: Fault::None };
        s.enc = Some(Encoder::on_chip(Box::new(Priced { inner: fake }), (640, 352), 800, 30));
        let mut sent = Vec::new();
        for t in 0..40 {
            let mut pic = moving(640, 352, t);
            pic[0] = if t == 6 { 255 } else { 0 };
            sent.extend(s.frame(&pic, 640, 352, t as u64 * 34_000, H264));
        }
        assert!(sent.len() >= 36 && sent.iter().all(|f| f.len() < 80_000), "{} sent", sent.len());
        let keys: Vec<_> = sent.iter().map(|f| header(f)).filter(|h| h.is_key()).map(|h| h.ts_us / 34_000).collect();
        assert!(keys.len() == 2 && (7..10).contains(&keys[1]), "{keys:?}");
        let mut dec = openh264::decoder::Decoder::new().unwrap();
        for (i, f) in sent.iter().enumerate() {
            assert_eq!(header(f).seq, i as u32);
            assert!(decode_means(&mut dec, &f[1 + VIDEO_HEADER_LEN..]).is_some(), "frame {i}");
        }
    }

    /// Hardware that spends a third more than it is asked for, whatever the picture.
    struct Spender {
        inner: Fake,
        each: usize,
    }

    impl Hardware for Spender {
        fn set_rate(&mut self, kbps: u32, fps: u32) -> bool {
            self.each = (kbps * 1000 / 8 / fps) as usize * 4 / 3;
            true
        }

        fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()> {
            let pushed = self.inner.push(pic, ts_us, key);
            let (au, _) = self.inner.queue.back_mut().unwrap();
            if au.len() + 6 < self.each {
                au.extend_from_slice(&[0, 0, 0, 1, 12]);
                au.resize(self.each - 1, 0xFF);
                au.push(0x80);
            }
            pushed
        }

        fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()> {
            self.inner.pull(out)
        }
    }

    #[test]
    fn hardware_that_overspends_keeps_its_pictures_through_a_rate_cut() {
        let mut s = Sender::new(VideoKind::Camera);
        s.start(30, 800);
        let inner = Encoder::new(VideoKind::Camera, (640, 352), 200, 30).unwrap();
        let fake = Fake { inner, queue: VecDeque::new(), fault: Fault::None };
        s.enc = Some(Encoder::on_chip(Box::new(Spender { inner: fake, each: 4444 }), (640, 352), 800, 30));
        let mut sent = Vec::new();
        for t in 0..240u64 {
            if t == 60 {
                s.set_rate(Rate { kbps: 400, width: 640, height: 352, fps: 30 });
            }
            sent.extend(s.frame(&moving(640, 352, t as usize), 640, 352, t * 33_333, H264));
        }
        let times: Vec<_> = sent.iter().map(|f| header(f).ts_us / 33_333).collect();
        let gap = times.windows(2).map(|w| w[1] - w[0]).max().unwrap();
        assert!(times.len() >= 230 && gap <= 2, "{} sent, {gap} apart at most", times.len());
        let late: usize = sent.iter().filter(|f| header(f).ts_us > 4_000_000).map(Vec::len).sum();
        assert!((160_000..=215_000).contains(&late), "{late} bytes in 4 s at 400 kbps");
    }

    #[test]
    fn a_rate_cut_does_not_pause_what_was_owed_at_the_old_rate() {
        let mut s = Sender::new(VideoKind::Camera);
        s.start(30, 800);
        let mut at = |s: &mut Sender, t: u64| s.frame(&moving(640, 360, t as usize), 640, 360, t * 33_333, H264).is_some();
        assert!((0..10).all(|t| at(&mut s, t)));
        s.owed = budget(800, false);
        s.set_rate(Rate { kbps: 400, width: 640, height: 360, fps: 30 });
        assert!((10..20).all(|t| at(&mut s, t)));
    }

    #[test]
    fn a_window_opening_does_not_shrink_a_screen_hardware_sends() {
        assert_eq!(shrunk_by(|t| t % 8 == 5), 0);
        assert!(shrunk_by(|t| t > 5) > 0, "a screen it can't afford does");
    }

    #[test]
    fn no_hardware_leaves_the_picture_with_software() {
        let mut s = Sender::new(VideoKind::Camera);
        s.start(30, 800);
        s.hw = Some(HardwareEncoders { open: |_, _, _, _| None, align: 2 });
        let (t, _) = until(&mut s, 0, |s| s.software);
        let (_, sent) = until(&mut s, t, |s| s.seq > 20);
        assert!(!s.on_hardware() && sent.iter().all(|f| !header(f).is_key()));
    }

    #[test]
    fn hardware_that_gives_wrong_pictures_stops_or_stalls_hands_over_to_software() {
        for (fault, before) in [(Fault::Green, 0), (Fault::Sours, 1), (Fault::Stops, 1), (Fault::Swallows, 0)] {
            let (s, sent) = on_fake(fault);
            assert!(s.software, "{before}");
            let keys = sent.iter().filter(|(h, _)| h.is_key()).count();
            assert_eq!(keys, before + 1, "software opens with a keyframe");
            let mut dec = openh264::decoder::Decoder::new().unwrap();
            for (i, (h, f)) in sent.iter().enumerate() {
                assert_eq!(h.seq, i as u32);
                assert!(decode_means(&mut dec, &f[1 + VIDEO_HEADER_LEN..]).is_some(), "frame {i}");
            }
        }
    }

    #[test]
    fn a_picture_is_told_from_a_sheared_or_green_one() {
        let (w, h) = (640, 352);
        let pic = moving(w, h, 0);
        let of = |p: &[u8]| means(i420::planes(p, w, h), (w, w / 2), (w, h));
        assert!(detailed(&of(&pic)) && !detailed(&of(&vec![16; i420::len(w, h)])));
        let mut sheared = pic.clone();
        for y in 0..h {
            sheared[y * w..(y + 1) * w].rotate_left(y * 16 % w);
        }
        let mut green = pic.clone();
        green[w * h..].fill(0);
        assert!(alike(&of(&pic), &of(&pic)) && !alike(&of(&pic), &of(&green)) && !alike(&of(&pic), &of(&sheared)));
    }

    #[test]
    fn aligned_sizes_keep_their_shape() {
        for (size, align, want) in [((640, 360), 16, (624, 352)), ((360, 640), 16, (352, 624)), ((1280, 720), 16, (1280, 720)), ((1920, 1080), 16, (1904, 1072)), ((640, 360), 2, (640, 360)), ((40, 30), 16, (40, 30))] {
            assert_eq!(aligned(size, align), want, "{size:?}");
        }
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

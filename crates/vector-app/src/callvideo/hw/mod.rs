//! The machine's own H.264 encoder and decoder behind call video, ahead of OpenH264.
//! `VECTOR_HW_VIDEO=0` leaves it all to OpenH264.
//!
//! Hardware is taken at its word only once a picture of it has been compared with what OpenH264
//! makes of the same bytes, and is left for good (on that track) the first time it fails.

use std::collections::VecDeque;

use vector_core::calls::h264::{self, Means};

use super::yuv;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
use android as platform;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac as platform;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use self::windows as platform;

#[cfg(all(target_os = "linux", feature = "video"))]
mod linux;
#[cfg(all(target_os = "linux", feature = "video"))]
use linux as platform;

#[cfg(not(any(target_os = "android", target_os = "macos", windows, all(target_os = "linux", feature = "video"))))]
mod platform {
    pub const ENCODERS: Option<vector_core::calls::h264::HardwareEncoders> = None;

    pub fn decoder(_: (usize, usize)) -> Option<Box<dyn super::Decoder>> {
        None
    }
}

/// A decoded picture, straight BGRA, by the time its access unit was pushed with.
pub struct Shown {
    pub ts_us: u64,
    pub w: usize,
    pub h: usize,
    pub bgra: Vec<u8>,
}

/// A platform's hardware H.264 decoder for one stream of one size: Annex-B access units in, their
/// pictures out in order. An Err means it is of no more use.
pub trait Decoder: Send {
    fn push(&mut self, au: &[u8], ts_us: u64, key: bool) -> Result<(), String>;
    /// The next finished picture, without waiting for one.
    fn pull(&mut self) -> Result<Option<Shown>, String>;
}

/// The bitrate to name to an encoder that shares it out by the frame rate it `opened` at, for its
/// pictures to come to `kbps` at `fps`.
#[cfg(any(test, windows, all(target_os = "linux", feature = "video")))]
fn shared_out(kbps: u32, opened: u32, fps: u32) -> u32 {
    (u64::from(kbps) * u64::from(opened) / u64::from(fps.max(1))).clamp(50, 100_000) as u32
}

fn wanted() -> bool {
    std::env::var_os("VECTOR_HW_VIDEO").is_none_or(|v| v != "0")
}

/// Offers the machine's encoders to every sender from here on.
pub fn register() {
    if let Some(encoders) = platform::ENCODERS.filter(|_| wanted()) {
        #[cfg(feature = "devctl")]
        let encoders = h264::HardwareEncoders { open: fault::open, ..encoders };
        h264::use_hardware(encoders);
    }
}

/// Dev builds only: hardware that breaks when told to, for watching a call fall back.
#[cfg(feature = "devctl")]
pub mod fault {
    use std::sync::atomic::{AtomicBool, Ordering};

    use vector_core::calls::h264::{Coded, Hardware};
    use vector_core::calls::wire::VideoKind;

    pub static ENCODER: AtomicBool = AtomicBool::new(false);
    pub static DECODER: AtomicBool = AtomicBool::new(false);

    struct Breakable(Box<dyn Hardware>);

    pub(super) fn open(kind: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Option<Box<dyn Hardware>> {
        let inner = (super::platform::ENCODERS?.open)(kind, size, kbps, fps)?;
        Some(Box::new(Breakable(inner)))
    }

    impl Hardware for Breakable {
        fn set_rate(&mut self, kbps: u32, fps: u32) -> bool {
            self.0.set_rate(kbps, fps)
        }

        fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()> {
            if ENCODER.load(Ordering::Relaxed) { Err(()) } else { self.0.push(pic, ts_us, key) }
        }

        fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()> {
            self.0.pull(out)
        }
    }
}

/// Below this OpenH264 is as cheap as a round trip to the hardware, and quicker to a picture.
const SMALLEST: usize = 480 * 270;
/// Pictures a decoder may be behind by, and how long it has to catch up when more arrive at once
/// or came while it woke: one that keeps them shows a call late.
const DEPTH: usize = 6;
const CATCH_UP_US: u64 = 400_000;
/// However they arrive.
const MOST: usize = 45;
/// How long the first picture may take, and any other.
const WAKE_US: u64 = 1_500_000;
const STALL_US: u64 = 400_000;

/// A hardware decoder, and what it still owes.
pub struct Chip {
    dec: Box<dyn Decoder>,
    size: (usize, usize),
    held: VecDeque<(u64, u64)>,
    begun: bool,
    /// Since when it has been too many pictures behind.
    behind: Option<u64>,
    proof: Option<Proof>,
}

/// OpenH264 alongside, until a picture with some detail in it has come out the same of both.
struct Proof {
    dec: openh264::decoder::Decoder,
    want: VecDeque<(u64, Means)>,
    left: u32,
}

impl Chip {
    /// A decoder for the stream this keyframe opens, where the machine has one worth using.
    pub fn open(key: &[u8]) -> Option<Chip> {
        let size = crate::headers::h264_size(key)?;
        if !wanted() || size.0 * size.1 < SMALLEST || size.0 * size.1 > super::worker::MAX_DECODE_PX {
            return None;
        }
        let dec = platform::decoder(size)?;
        log::info!("[video] {}x{} decodes in hardware", size.0, size.1);
        Some(Chip::new(dec, size))
    }

    fn new(dec: Box<dyn Decoder>, size: (usize, usize)) -> Chip {
        let proof = openh264::decoder::Decoder::new().ok().map(|dec| Proof { dec, want: VecDeque::new(), left: 90 });
        Chip { dec, size, held: VecDeque::new(), begun: false, behind: None, proof }
    }

    /// Whether this keyframe opens a stream of another size, which wants a decoder of its own.
    pub fn outgrown(&self, key: &[u8]) -> bool {
        crate::headers::h264_size(key).is_some_and(|s| s != self.size)
    }

    pub fn push(&mut self, au: &[u8], ts_us: u64, key: bool, now_us: u64) -> Result<(), String> {
        self.behind = (self.begun && self.held.len() >= DEPTH).then(|| self.behind.unwrap_or(now_us));
        if self.held.len() >= MOST || self.behind.is_some_and(|from| now_us.saturating_sub(from) > CATCH_UP_US) {
            return Err("it keeps too many pictures".into()); // i18n-exempt: developer error
        }
        #[cfg(feature = "devctl")]
        if fault::DECODER.load(std::sync::atomic::Ordering::Relaxed) {
            return Err("told to fail".into()); // i18n-exempt: developer error
        }
        self.dec.push(au, ts_us, key)?;
        self.held.push_back((ts_us, now_us));
        if let Some(p) = &mut self.proof {
            // A stream OpenH264 can't read says nothing about the hardware.
            match h264::decode_means(&mut p.dec, au) {
                Some(m) => p.want.push_back((ts_us, m)),
                None => self.proof = None,
            }
        }
        Ok(())
    }

    /// The newest picture finished, those before it dropped.
    pub fn newest(&mut self, now_us: u64) -> Result<Option<Shown>, String> {
        let mut newest = None;
        while let Some(pic) = self.dec.pull()? {
            while self.held.front().is_some_and(|&(ts, _)| ts != pic.ts_us) {
                self.held.pop_front();
            }
            if self.held.pop_front().is_none() {
                return Err("it gave a picture nobody sent".into()); // i18n-exempt: developer error
            }
            self.begun = true;
            if !self.proven(&pic) {
                return Err("its picture is wrong".into()); // i18n-exempt: developer error
            }
            newest = Some(pic);
        }
        let patience = if self.begun { STALL_US } else { WAKE_US };
        if self.held.front().is_some_and(|&(_, at)| now_us.saturating_sub(at) > patience) {
            return Err("it stalled".into()); // i18n-exempt: developer error
        }
        Ok(newest)
    }

    pub fn waiting(&self) -> bool {
        !self.held.is_empty()
    }

    fn proven(&mut self, pic: &Shown) -> bool {
        let Some(p) = &mut self.proof else { return true };
        while p.want.front().is_some_and(|(ts, _)| *ts != pic.ts_us) {
            p.want.pop_front();
        }
        let Some((_, want)) = p.want.pop_front() else { return true };
        let Some(got) = yuv::I420::from_rgb(&pic.bgra, pic.w, pic.h, pic.w * 4, 4, true) else { return false };
        if !h264::alike(&h264::means(got.planes(), (got.w, got.w / 2), (got.w, got.h)), &want) {
            return false;
        }
        p.left -= 1;
        if h264::detailed(&want) || p.left == 0 {
            self.proof = None;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openh264::formats::YUVSource;

    fn picture(w: usize, h: usize, t: usize) -> yuv::I420 {
        let rgb: Vec<u8> = (0..w * h).flat_map(|i| [((i % w + t * 4) % 256) as u8, ((i / w) % 256) as u8, 90]).collect();
        yuv::I420::from_rgb(&rgb, w, h, w * 3, 3, false).unwrap()
    }

    fn stream(w: usize, h: usize, n: usize) -> Vec<Vec<u8>> {
        let mut enc = h264::Encoder::new(super::super::VideoKind::Camera, (w, h), 1500, 30).unwrap();
        (0..n)
            .map(|t| {
                let mut au = Vec::new();
                enc.encode(&picture(w, h, t).data, t as u64 * 33_000, &mut au).unwrap().unwrap();
                au
            })
            .collect()
    }

    #[derive(Clone, Copy)]
    enum Fault {
        None,
        Green,
        Stops,
        Swallows,
        /// Ever further behind: a picture out for every two in.
        Slow,
    }

    /// A decoder as hardware behaves: each picture comes out one call after it went in.
    struct Fake {
        dec: openh264::decoder::Decoder,
        done: VecDeque<Shown>,
        fault: Fault,
        seen: usize,
    }

    impl Decoder for Fake {
        fn push(&mut self, au: &[u8], ts_us: u64, _: bool) -> Result<(), String> {
            self.seen += 1;
            if matches!(self.fault, Fault::Stops) && self.seen > 5 {
                return Err("stopped".into());
            }
            let pic = self.dec.decode(au).unwrap().unwrap();
            let (w, h) = pic.dimensions();
            let (ys, cs, _) = pic.strides();
            let flat = vec![0u8; cs * h / 2];
            let (u, v) = if matches!(self.fault, Fault::Green) { (&flat[..], &flat[..]) } else { (pic.u(), pic.v()) };
            self.done.push_back(Shown { ts_us, w, h, bgra: yuv::to_bgra(pic.y(), u, v, (ys, cs), w, h) });
            Ok(())
        }

        fn pull(&mut self) -> Result<Option<Shown>, String> {
            let late = self.done.len() < 2 || matches!(self.fault, Fault::Swallows) || (matches!(self.fault, Fault::Slow) && self.done.len() * 2 < self.seen);
            Ok(if late { None } else { self.done.pop_front() })
        }
    }

    fn on_fake(fault: Fault, frames: &[Vec<u8>]) -> (Chip, Result<usize, String>) {
        let dec = openh264::decoder::Decoder::new().unwrap();
        let mut chip = Chip::new(Box::new(Fake { dec, done: VecDeque::new(), fault, seen: 0 }), (640, 360));
        let mut shown = 0;
        for (i, au) in frames.iter().enumerate() {
            let at = i as u64 * 33_000;
            if let Err(e) = chip.push(au, at, i == 0, at) {
                return (chip, Err(e));
            }
            match chip.newest(at) {
                Ok(p) => shown += usize::from(p.is_some()),
                Err(e) => return (chip, Err(e)),
            }
        }
        (chip, Ok(shown))
    }

    #[test]
    fn a_late_decoder_shows_every_picture_and_is_believed_after_one() {
        let (chip, shown) = on_fake(Fault::None, &stream(640, 360, 20));
        assert_eq!(shown, Ok(19));
        assert!(chip.waiting() && chip.proof.is_none());
    }

    #[test]
    fn a_burst_after_a_gap_is_no_fault() {
        let frames = stream(640, 360, 24);
        let dec = openh264::decoder::Decoder::new().unwrap();
        let mut chip = Chip::new(Box::new(Fake { dec, done: VecDeque::new(), fault: Fault::None, seen: 0 }), (640, 360));
        for (i, au) in frames.iter().enumerate() {
            chip.push(au, i as u64 * 33_000, i == 0, 500_000).unwrap();
        }
        assert_eq!(chip.newest(510_000).unwrap().map(|p| p.ts_us), Some(22 * 33_000));
    }

    #[test]
    fn a_decoder_that_lies_stops_or_keeps_everything_is_left() {
        let frames = stream(640, 360, 60);
        for fault in [Fault::Green, Fault::Stops, Fault::Swallows, Fault::Slow] {
            assert!(on_fake(fault, &frames).1.is_err());
        }
    }

    #[test]
    fn a_bitrate_follows_the_frame_rate() {
        assert_eq!([(600, 15, 8), (2500, 15, 30), (800, 30, 30)].map(|(k, o, f)| shared_out(k, o, f)), [1125, 1250, 800]);
        assert_eq!(shared_out(150, 5, 60), 50);
    }

    #[test]
    fn a_keyframe_names_its_size() {
        for (w, h) in [(640, 360), (1280, 720), (1920, 1080), (360, 640), (854, 480)] {
            assert_eq!(crate::headers::h264_size(&stream(w, h, 1)[0]), Some((w, h)));
        }
        let key = &stream(640, 360, 2);
        assert_eq!(crate::headers::h264_size(&key[1]), None, "only keyframes carry it");
        for n in 0..key[0].len().min(64) {
            let _ = crate::headers::h264_size(&key[0][..n]);
        }
        let nals: Vec<u8> = crate::headers::annexb(&key[0]).map(|n| n[0] & 0x1F).collect();
        assert!(nals.starts_with(&[7, 8]) && nals.contains(&5), "{nals:?}");
    }
}

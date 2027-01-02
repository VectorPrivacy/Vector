//! VideoToolbox behind call video.

use std::collections::VecDeque;

use vector_core::calls::h264::{Coded, Hardware, HardwareEncoders};
use vector_core::calls::wire::VideoKind;

use super::{yuv, Decoder, Shown};
use crate::capture::replay::vt_enc::Encoder;
use crate::headers::annexb;
use crate::vt::{Codec, Locked, Session};

pub const ENCODERS: Option<HardwareEncoders> = Some(HardwareEncoders { open, align: 2 });

fn open(_: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Option<Box<dyn Hardware>> {
    let enc = Encoder::for_call(size, kbps, fps)?;
    log::info!("[video] {}x{} encodes in hardware", size.0, size.1); // i18n-exempt: developer log
    Some(Box::new(Sync { enc, done: None }))
}

pub fn decoder(size: (usize, usize)) -> Option<Box<dyn Decoder>> {
    Codec::H264.hardware().then(|| Box::new(Stream { size, session: None, shown: VecDeque::new() }) as Box<dyn Decoder>)
}

/// One stream's VideoToolbox session, opened by its first keyframe's parameter sets.
struct Stream {
    size: (usize, usize),
    /// With the `avcC` it was opened for.
    session: Option<(Vec<u8>, Session)>,
    shown: VecDeque<Shown>,
}

/// The `avcC` box payload a keyframe's parameter sets make; None without both.
fn avcc(au: &[u8]) -> Option<Vec<u8>> {
    let kind = |k: u8| annexb(au).filter(move |n| n[0] & 0x1F == k);
    let sps = kind(7).next().filter(|s| s.len() >= 4)?;
    let pps = u8::try_from(kind(8).count()).ok().filter(|&n| n > 0)?;
    // Version 1, the SPS's profile and level, four-byte lengths, one SPS.
    let mut out = vec![1, sps[1], sps[2], sps[3], 0xFF, 0xE1];
    let set = |out: &mut Vec<u8>, nal: &[u8]| {
        out.extend_from_slice(&u16::try_from(nal.len()).ok()?.to_be_bytes());
        out.extend_from_slice(nal);
        Some(())
    };
    set(&mut out, sps)?;
    out.push(pps);
    for nal in kind(8) {
        set(&mut out, nal)?;
    }
    Some(out)
}

impl Decoder for Stream {
    fn push(&mut self, au: &[u8], ts_us: u64, key: bool) -> Result<(), String> {
        if key && let Some(config) = avcc(au) && self.session.as_ref().is_none_or(|(c, _)| *c != config) {
            self.session = None;
            let made = Session::new(Codec::H264, &config, self.size.0 as u32, self.size.1 as u32);
            self.session = Some((config, made.ok_or("VideoToolbox won't take this stream")?)); // i18n-exempt: developer error
        }
        let (_, session) = self.session.as_mut().ok_or("no parameter sets yet")?; // i18n-exempt: developer error
        // Length-prefixed, the parameter sets being in the session's description already.
        let mut sample = Vec::with_capacity(au.len() + 16);
        for nal in annexb(au).filter(|n| !matches!(n[0] & 0x1F, 7 | 8)) {
            sample.extend_from_slice(&(nal.len() as u32).to_be_bytes());
            sample.extend_from_slice(nal);
        }
        let pic = session.decode(&sample).and_then(Locked::new).ok_or("VideoToolbox gave no picture")?; // i18n-exempt: developer error
        let (w, h) = (pic.width, pic.height);
        if pic.depth != 8 || (w, h) != self.size {
            return Err("VideoToolbox gave another shape of picture".into()); // i18n-exempt: developer error
        }
        let (y, uv) = (pic.plane(0), pic.plane(1));
        let strides = (y.len() / h, uv.len() / h.div_ceil(2));
        if strides.0 < w || strides.1 < w.div_ceil(2) * 2 {
            return Err("VideoToolbox gave short planes".into()); // i18n-exempt: developer error
        }
        self.shown.push_back(Shown { ts_us, w, h, bgra: yuv::nv12_to_bgra(y, uv, strides, w, h) });
        Ok(())
    }

    fn pull(&mut self) -> Result<Option<Shown>, String> {
        Ok(self.shown.pop_front())
    }
}

/// VideoToolbox is done with each picture as it goes in: `push` has the result, which its rate
/// control may make nothing.
struct Sync {
    enc: Encoder,
    done: Option<(Vec<u8>, Coded)>,
}

impl Hardware for Sync {
    fn set_rate(&mut self, kbps: u32, fps: u32) -> bool {
        self.enc.set_rate(kbps, fps)
    }

    fn push(&mut self, pic: &[u8], ts_us: u64, key: bool) -> Result<bool, ()> {
        if self.done.is_some() {
            return Ok(false);
        }
        let mut au = Vec::new();
        let Some(key) = self.enc.encode_i420(pic, ts_us, key, &mut au).ok_or(())? else { return Ok(false) };
        self.done = Some((au, Coded { ts_us, key }));
        Ok(true)
    }

    fn pull(&mut self, out: &mut Vec<u8>) -> Result<Option<Coded>, ()> {
        Ok(self.done.take().map(|(au, coded)| {
            out.extend_from_slice(&au);
            coded
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openh264::decoder::Decoder;
    use openh264::formats::YUVSource;

    /// A moving luma ramp over flat colour.
    fn picture(w: usize, h: usize, t: usize) -> Vec<u8> {
        let mut p: Vec<u8> = (0..w * h).map(|i| (16 + (i % w / 4 + i / w / 4 + t * 3) % 200) as u8).collect();
        p.extend(std::iter::repeat_n(90u8, w / 2 * (h / 2)));
        p.extend(std::iter::repeat_n(170u8, w / 2 * (h / 2)));
        p
    }

    fn chip_key(au: &[u8]) -> bool {
        annexb(au).any(|n| n[0] & 0x1F == 5)
    }

    fn mean_error(a: impl Iterator<Item = u8>, b: impl Iterator<Item = u8>) -> f64 {
        let (sum, n) = a.zip(b).fold((0u64, 0u64), |(s, n), (a, b)| (s + u64::from(a.abs_diff(b)), n + 1));
        sum as f64 / n.max(1) as f64
    }

    // Both ways the far side's stream can come: ours from VideoToolbox, and OpenH264's.
    #[test]
    fn videotoolbox_reads_both_encoders_as_each_picture_arrives() {
        use super::super::Chip;
        // A virtual Mac has no video hardware to lend: its calls keep to OpenH264.
        if !Codec::H264.hardware() {
            let (mut enc, mut au) = (vector_core::calls::h264::Encoder::new(VideoKind::Camera, (640, 360), 800, 30).unwrap(), Vec::new());
            enc.encode(&picture(640, 360, 0), 0, &mut au).unwrap().unwrap();
            return assert!(Chip::open(&au).is_none());
        }
        for (w, h) in [(640, 360), (360, 640), (1280, 720), (1920, 1080), (854, 480)] {
            for hard in [true, false] {
                let mut soft = vector_core::calls::h264::Encoder::new(VideoKind::Camera, (w, h), 1500, 30).unwrap();
                let mut chip_enc = open(VideoKind::Camera, (w, h), 1500, 30).filter(|_| hard);
                if hard && chip_enc.is_none() {
                    continue;
                }
                let (mut chip, mut dropped) = (None, 0);
                for t in 0..30 {
                    let (pic, ts) = (picture(w, h, t), t as u64 * 33_333);
                    let mut au = Vec::new();
                    match &mut chip_enc {
                        Some(e) => {
                            if !e.push(&pic, ts, false).unwrap() {
                                dropped += 1;
                                continue;
                            }
                            e.pull(&mut au).unwrap().unwrap();
                        }
                        None => {
                            soft.encode(&pic, ts, &mut au).unwrap().unwrap();
                        }
                    }
                    let c = chip.get_or_insert_with(|| Chip::open(&au).expect("a hardware decoder"));
                    c.push(&au, ts, chip_key(&au), ts).unwrap_or_else(|e| panic!("{w}x{h} hard={hard} frame {t}: {e}"));
                    let got = c.newest(ts).unwrap_or_else(|e| panic!("{w}x{h} hard={hard} frame {t}: {e}"));
                    let got = got.unwrap_or_else(|| panic!("{w}x{h} hard={hard} frame {t} held back"));
                    assert_eq!((got.w, got.h, got.ts_us), (w, h, ts));
                }
                assert!(dropped < 5, "{dropped} dropped at {w}x{h}");
            }
        }
    }

    // What the far side runs: each access unit must give its picture at once, in the colours sent,
    // and a rate change must cost no keyframe.
    #[test]
    fn openh264_reads_every_hardware_frame_as_it_arrives() {
        for (w, h) in [(640, 360), (360, 640), (1280, 720), (1920, 1080), (854, 480)] {
            let Some(mut enc) = open(VideoKind::Camera, (w, h), 1200, 30) else {
                eprintln!("no hardware encoder at {w}x{h}");
                continue;
            };
            let mut dec = Decoder::new().unwrap();
            let (mut bytes, mut error, mut dropped, mut want_key) = (0, 0.0, 0, false);
            let started = std::time::Instant::now();
            for t in 0..60 {
                if t == 30 {
                    assert!(enc.set_rate(500, 24));
                }
                let pic = picture(w, h, t);
                let mut au = Vec::new();
                want_key |= t == 45;
                if !enc.push(&pic, t as u64 * 33_333, want_key).unwrap() {
                    dropped += 1;
                    continue;
                }
                let key = enc.pull(&mut au).unwrap().unwrap().key;
                assert_eq!(key, t == 0 || std::mem::take(&mut want_key), "frame {t} at {w}x{h}");
                if key {
                    assert_eq!(&au[..4], &[0, 0, 0, 1]);
                    assert_eq!(au[4] & 0x1f, 7, "a keyframe leads with its SPS");
                }
                bytes += au.len();
                let got = dec.decode(&au).unwrap().unwrap_or_else(|| panic!("frame {t} at {w}x{h} held back"));
                assert_eq!(got.dimensions(), (w, h));
                let (ys, us, vs) = got.strides();
                let luma = got.y().chunks(ys).take(h).flat_map(|r| r[..w].iter().copied());
                error += mean_error(luma, pic[..w * h].iter().copied());
                for (plane, stride, want) in [(got.u(), us, 90), (got.v(), vs, 170)] {
                    let seen = plane.chunks(stride).take(h / 2).flat_map(|r| r[..w / 2].iter().copied());
                    // Within a quantiser step or two: another matrix or range would be far off.
                    assert!(mean_error(seen, std::iter::repeat(want)) < 4.0, "colour at {w}x{h} frame {t}");
                }
            }
            let made = f64::from(60 - dropped);
            eprintln!("{w}x{h}: {:.2} ms a frame, {bytes} bytes, {dropped} dropped, luma error {:.2}", started.elapsed().as_secs_f64() * 1000.0 / 60.0, error / made);
            assert!(dropped < 10 && error / made < 6.0, "{w}x{h}");
        }
    }

    fn cpu_ms() -> f64 {
        // SAFETY: `getrusage` fills the whole struct.
        let u = unsafe {
            let mut u: libc::rusage = std::mem::zeroed();
            libc::getrusage(libc::RUSAGE_SELF, &mut u);
            u
        };
        let ms = |t: libc::timeval| t.tv_sec as f64 * 1e3 + t.tv_usec as f64 / 1e3;
        ms(u.ru_utime) + ms(u.ru_stime)
    }

    const FRAMES: usize = 300;

    /// Runs `step` 300 times at 30 a second, as a call does: median and p95 ms, and CPU ms a frame.
    fn paced(mut step: impl FnMut(usize)) -> (f64, f64, f64) {
        let (began, cpu) = (std::time::Instant::now(), cpu_ms());
        let mut took = Vec::with_capacity(FRAMES);
        for t in 0..FRAMES {
            std::thread::sleep((std::time::Duration::from_micros(t as u64 * 33_333)).saturating_sub(began.elapsed()));
            let at = std::time::Instant::now();
            step(t);
            took.push(at.elapsed().as_secs_f64() * 1e3);
        }
        let used = (cpu_ms() - cpu) / FRAMES as f64;
        took.sort_by(f64::total_cmp);
        (took[FRAMES / 2], took[FRAMES * 95 / 100], used)
    }

    fn psnr(a: &[u8], b: &[u8]) -> f64 {
        let s: u64 = a.iter().zip(b).map(|(&a, &b)| u64::from(a.abs_diff(b)).pow(2)).sum();
        10.0 * (255.0f64 * 255.0 / (s as f64 / a.len() as f64).max(1e-9)).log10()
    }

    fn median(mut v: Vec<f64>) -> f64 {
        v.sort_by(f64::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
    }

    // Run alone: cargo test --profile fastrel --no-default-features --lib hardware_against_openh264 -- --ignored --nocapture
    #[test]
    #[ignore = "a timing run"]
    fn hardware_against_openh264() {
        use crate::callvideo::hw::Chip;
        use crate::callvideo::yuv;
        use vector_core::calls::h264::{Gate, Rate, Sender};
        use vector_core::calls::wire::{VIDEO_HEADER_LEN, VideoCodec, VideoHeader};

        const SIZES: [(usize, usize, u32); 3] = [(640, 360, 800), (1280, 720, 2000), (1920, 1080, 4000)];
        // A drifting textured scene, made ahead so only the codecs are timed.
        let scenes: Vec<Vec<Vec<u8>>> = SIZES
            .iter()
            .map(|&(w, h, _)| {
                (0..60)
                    .map(|t| {
                        let mut p: Vec<u8> = (0..w * h)
                            .map(|i| {
                                let (x, y) = (i % w + t * 4, i / w + t);
                                let grain = ((x * 7) ^ (y * 5)) & 15;
                                (40 + (x / 5 + y / 3) % 160 + grain) as u8
                            })
                            .collect();
                        for plane in 0..2 {
                            p.extend((0..w / 2 * (h / 2)).map(|i| (70 + plane * 40 + ((i % (w / 2) + t * 2) / 4 + i / (w / 2) / 4) % 60) as u8));
                        }
                        p
                    })
                    .collect()
            })
            .collect();
        // Software first: once registered, hardware is preferred for good.
        for hard in [false, true] {
            if hard {
                crate::callvideo::hw::register();
            }
            for (&(w, h, kbps), scene) in SIZES.iter().zip(&scenes) {
                let name = if hard { "VideoToolbox" } else { "OpenH264" };
                if hard {
                    assert!(open(VideoKind::Camera, (w, h), kbps, 30).is_some(), "no hardware encoder at {w}x{h}");
                }
                // The app's own sender, so its rate keeping and self-check are in the figures.
                let mut sender = Sender::new(VideoKind::Camera);
                sender.set_rate(Rate { kbps, width: w as u32, height: h as u32, fps: 30 });
                sender.start(30, kbps);
                let gate = Gate { codec: Some(VideoCodec::H264), paused: false, held: false };
                let mut sent: Vec<Vec<u8>> = Vec::new();
                let (p50, p95, cpu) = paced(|t| {
                    if let Some(f) = sender.frame(&scene[t % 60], w, h, t as u64 * 33_333, gate) {
                        sent.push(f);
                    }
                    while let Some(f) = sender.poll() {
                        sent.push(f);
                    }
                });
                let mut dec = Decoder::new().unwrap();
                let (mut q, mut keys, mut bytes) = (Vec::new(), 0, 0);
                let mut aus = Vec::new();
                for f in &sent {
                    let head = VideoHeader::parse(&f[1..]).unwrap();
                    let au = f[1 + VIDEO_HEADER_LEN..].to_vec();
                    bytes += au.len();
                    keys += usize::from(head.is_key());
                    let pic = dec.decode(&au).unwrap().expect("a picture");
                    let (ys, _, _) = pic.strides();
                    let luma: Vec<u8> = pic.y().chunks(ys).take(h).flat_map(|r| r[..w].iter().copied()).collect();
                    let t = (head.ts_us as usize + 10) / 33_333;
                    q.push(psnr(&luma, &scene[t % 60][..w * h]));
                    aus.push((head.ts_us, head.is_key(), au));
                }
                eprintln!(
                    "{w}x{h} ENC {name}: CPU {cpu:.2} ms a frame, late med {p50:.2} p95 {p95:.2} ms, PSNR-Y {:.1} dB, {:.0} kbit/s of {kbps}, sent {}/{FRAMES}, keys {keys}",
                    median(q),
                    bytes as f64 * 8.0 / (FRAMES as f64 / 30.0) / 1000.0,
                    sent.len()
                );
                // Both decoders on the stream just made, out to BGRA.
                for hard_dec in [false, true] {
                    let dec_name = if hard_dec { "VideoToolbox" } else { "OpenH264" };
                    let mut chip = hard_dec.then(|| Chip::open(&aus[0].2).expect("a hardware decoder"));
                    let mut soft = Decoder::new().unwrap();
                    let mut shown: Vec<(u64, Vec<u8>)> = Vec::new();
                    let (p50, p95, cpu) = paced(|t| {
                        let Some((ts, key, au)) = aus.get(t) else { return };
                        let bgra = match &mut chip {
                            Some(c) => {
                                c.push(au, *ts, *key, *ts).unwrap_or_else(|e| panic!("hardware decoder left: {e}"));
                                c.newest(*ts).unwrap_or_else(|e| panic!("hardware decoder left: {e}")).expect("a picture").bgra
                            }
                            None => {
                                let pic = soft.decode(au).unwrap().unwrap();
                                let (ys, cs, _) = pic.strides();
                                yuv::to_bgra(pic.y(), pic.u(), pic.v(), (ys, cs), w, h)
                            }
                        };
                        if t % 60 == 30 {
                            shown.push((*ts, bgra));
                        } else {
                            std::hint::black_box(bgra);
                        }
                    });
                    let mut reference = Decoder::new().unwrap();
                    let mut q = Vec::new();
                    for (ts, _, au) in &aus {
                        let pic = reference.decode(au).unwrap().unwrap();
                        if let Some((_, got)) = shown.iter().find(|(s, _)| s == ts) {
                            let (ys, cs, _) = pic.strides();
                            q.push(psnr(&yuv::to_bgra(pic.y(), pic.u(), pic.v(), (ys, cs), w, h), got));
                        }
                    }
                    eprintln!("{w}x{h} DEC {dec_name} ({name}'s stream): CPU {cpu:.2} ms a frame, late med {p50:.2} p95 {p95:.2} ms, vs OpenH264 {:.1} dB over {}", median(q.clone()), q.len());
                }
            }
        }
    }
}

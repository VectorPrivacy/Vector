//! VideoToolbox behind call video.

use vector_core::calls::h264::{Coded, Hardware, HardwareEncoders};
use vector_core::calls::wire::VideoKind;

use super::Decoder;
use crate::capture::replay::vt_enc::Encoder;

pub const ENCODERS: Option<HardwareEncoders> = Some(HardwareEncoders { open, align: 2 });

fn open(_: VideoKind, size: (usize, usize), kbps: u32, fps: u32) -> Option<Box<dyn Hardware>> {
    let enc = Encoder::for_call(size, kbps, fps)?;
    log::info!("[video] {}x{} encodes in hardware", size.0, size.1); // i18n-exempt: developer log
    Some(Box::new(Sync { enc, done: None }))
}

pub fn decoder(_: (usize, usize)) -> Option<Box<dyn Decoder>> {
    None
}

/// VideoToolbox gives one out for each in, or it has stopped working: `push` has the result.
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
        let key = self.enc.encode_i420(pic, ts_us, key, &mut au).ok_or(())?;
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

    fn mean_error(a: impl Iterator<Item = u8>, b: impl Iterator<Item = u8>) -> f64 {
        let (sum, n) = a.zip(b).fold((0u64, 0u64), |(s, n), (a, b)| (s + u64::from(a.abs_diff(b)), n + 1));
        sum as f64 / n.max(1) as f64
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
            let (mut bytes, mut error) = (0, 0.0);
            let started = std::time::Instant::now();
            for t in 0..60 {
                if t == 30 {
                    assert!(enc.set_rate(500, 24));
                }
                let pic = picture(w, h, t);
                let mut au = Vec::new();
                assert_eq!(enc.push(&pic, t as u64 * 33_333, t == 45), Ok(true));
                let key = enc.pull(&mut au).unwrap().unwrap().key;
                assert_eq!(key, t == 0 || t == 45, "frame {t} at {w}x{h}");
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
                    assert!(mean_error(seen, std::iter::repeat(want)) < 3.0, "colour at {w}x{h} frame {t}");
                }
            }
            eprintln!("{w}x{h}: {:.2} ms a frame, {} bytes, luma error {:.2}", started.elapsed().as_secs_f64() * 1000.0 / 60.0, bytes, error / 60.0);
            assert!(error / 60.0 < 6.0, "luma at {w}x{h}");
        }
    }
}

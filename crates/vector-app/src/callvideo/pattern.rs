//! Dev builds only: a moving test picture in place of a camera or screen. Each frame carries its
//! number, so the far end can draw the same frame again and measure what the call did to it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use super::yuv::{self, I420};
use super::{Capture, In, VideoKind, clock_us};

const BITS: usize = 16;

fn size(kind: VideoKind) -> (usize, usize) {
    if kind == VideoKind::Screen { (1920, 1080) } else { (1280, 720) }
}

/// Frame `n`: fine texture drifting over slow gradients, under a strip of blocks spelling `n`.
fn frame(kind: VideoKind, n: u16) -> I420 {
    let (w, h) = size(kind);
    let t = n as usize;
    let mut data = Vec::with_capacity(w * h * 3 / 2);
    for y in 0..h {
        if y < h / 12 {
            data.extend((0..w).map(|x| if n >> (x * BITS / w) & 1 == 1 { 220 } else { 30 }));
            continue;
        }
        let cy = y + t;
        data.extend((0..w).map(|x| {
            let cx = x + t * 4;
            (40 + (cx / 5 + cy / 3) % 160 + (((cx * 7) ^ (cy * 5)) & 15)) as u8
        }));
    }
    for plane in 0..2 {
        for y in 0..h / 2 {
            data.extend((0..w / 2).map(|x| (70 + plane * 40 + ((x + t * 2) / 4 + y / 4) % 60) as u8));
        }
    }
    I420 { w, h, data }
}

pub fn open(kind: VideoKind, to: Sender<In>) -> Result<Capture, String> {
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    crate::thread::Builder::new()
        .name("test-picture".into())
        .spawn(move || {
            let (mut due, mut n) = (Instant::now(), 0u32);
            while !flag.load(Ordering::Relaxed) {
                let pic = Arc::new(frame(kind, n as u16));
                if to.send(In::Frame { kind, pic, ts_us: clock_us() }).is_err() {
                    break;
                }
                n += 1;
                let fps = if kind == VideoKind::Screen { super::screen::FPS.load(Ordering::Relaxed).clamp(1, 60) } else { 30 };
                due = (due + Duration::from_secs(1) / fps).max(Instant::now());
                std::thread::sleep(due.saturating_duration_since(Instant::now()));
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(Capture { stop, release: None })
}

/// The frame number a received picture carries, and its PSNR against that frame at this size.
pub fn score(kind: VideoKind, bgra: &[u8], w: usize, h: usize) -> (u16, f64) {
    let row = h / 24 * w;
    let n = (0..BITS).fold(0, |n, b| {
        let at = (row + (2 * b + 1) * w / (2 * BITS)) * 4;
        n | u16::from(bgra.get(at + 1).is_some_and(|g| *g > 125)) << b
    });
    let want = frame(kind, n).scale(w, h);
    let (y, u, v) = want.planes();
    let want = yuv::to_bgra(y, u, v, (want.w, want.w / 2), want.w, want.h);
    let (sum, count) = want
        .chunks_exact(4)
        .zip(bgra.chunks_exact(4))
        .flat_map(|(a, b)| a[..3].iter().zip(&b[..3]))
        .fold((0u64, 0u64), |(s, c), (a, b)| (s + u64::from(a.abs_diff(*b)).pow(2), c + 1));
    let mse = sum as f64 / count.max(1) as f64;
    (n, 10. * (255. * 255. / mse.max(1e-9)).log10())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_received_frame_names_itself_and_scores_against_its_own_picture() {
        for (kind, n) in [(VideoKind::Camera, 0), (VideoKind::Camera, 41_237), (VideoKind::Screen, 65_535)] {
            for (w, h) in [(320, 180), (640, 360), (1280, 720)] {
                let got = frame(kind, n).scale(w, h);
                let (y, u, v) = got.planes();
                let bgra = yuv::to_bgra(y, u, v, (w, w / 2), w, h);
                let (seen, db) = score(kind, &bgra, w, h);
                assert_eq!(seen, n, "{w}x{h}");
                assert!(db > 90., "{db}");
            }
        }
    }
}

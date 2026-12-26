//! How much memory decoding a picture takes, and whose turn it is: large ones wait for each other
//! rather than stand in memory together, and one the device can't afford is refused unread.

use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

/// What the pictures decoding at one moment may take together. A larger one decodes alone.
const TOGETHER: u64 = 256 << 20;
/// Decoded without asking: avatars, emoji and most previews.
const SMALL: u64 = 8 << 20;
/// The most any one picture may take. A 32-bit process seldom has a free stretch of addresses long
/// enough for more, however much memory the device has.
const MOST: u64 = if cfg!(all(target_pointer_width = "32", not(target_family = "wasm"))) { 384 << 20 } else { 1 << 30 };
/// A picture goes ahead after this long whatever else is decoding.
const PATIENCE: Duration = Duration::from_secs(5);

static HELD: Mutex<u64> = Mutex::new(0);
static FREED: Condvar = Condvar::new();

fn held() -> MutexGuard<'static, u64> {
    HELD.lock().unwrap_or_else(|e| e.into_inner())
}

/// A decode's share, given back on drop.
pub struct Turn(u64);

impl Drop for Turn {
    fn drop(&mut self) {
        if self.0 > 0 {
            *held() -= self.0;
            FREED.notify_all();
        }
    }
}

/// A turn at decoding `bytes` within `max`, waited for when others fill the budget. None when the
/// picture would take more than this device can spare. One whose size can't be read is let
/// through: its decoder can't read it either.
pub fn turn(bytes: &[u8], max: (u32, u32)) -> Option<Turn> {
    let need = need(bytes, max).unwrap_or(0);
    if need <= SMALL {
        return Some(Turn(0));
    }
    (need <= most()).then(|| wait(need))
}

fn wait(need: u64) -> Turn {
    let guard = held();
    // The page's main thread may not block.
    #[cfg(not(target_family = "wasm"))]
    let (mut guard, _) = FREED
        .wait_timeout_while(guard, PATIENCE, |held| *held > 0 && *held + need > TOGETHER)
        .unwrap_or_else(|e| e.into_inner());
    #[cfg(target_family = "wasm")]
    let mut guard = guard;
    *guard += need;
    Turn(need)
}

fn most() -> u64 {
    static MOST_HERE: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *MOST_HERE.get_or_init(|| vector_core::media::ram::device_memory().map_or(MOST, |total| MOST.min(total / 6)))
}

/// The bytes decoding takes at its peak, the finished picture included.
fn need(bytes: &[u8], max: (u32, u32)) -> Option<u64> {
    use image::ImageFormat as F;
    // Working bytes for each of the file's pixels, as measured on 12 to 170 megapixel files.
    let (size, each) = if crate::heif::sniff(bytes) {
        (crate::heif::Heif::parse(bytes).and_then(|h| h.shown(h.primary))?, 4)
    } else if crate::jxldec::sniff(bytes) {
        let p = crate::jxldec::Picture::open(bytes).ok()?;
        ((p.width, p.height), 4)
    } else {
        let reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
        let each = match reader.format()? {
            // Each frame is drawn onto a whole canvas, with a second kept to go back to.
            F::Png if animated_png(bytes) => 12,
            // Read a row at a time, unless the rows come interlaced.
            F::Png if bytes.get(28) == Some(&0) => 0,
            F::Jpeg => 1,
            F::WebP => 5,
            F::Tiff => 7,
            F::Gif => 11,
            _ => 4,
        };
        (reader.into_dimensions().ok()?, each)
    };
    let pixels = |(w, h): (u32, u32)| u64::from(w) * u64::from(h);
    let shrunk = f64::min(1., f64::min(f64::from(max.0) / f64::from(size.0.max(1)), f64::from(max.1) / f64::from(size.1.max(1))));
    let made = (pixels(size) as f64 * shrunk * shrunk) as u64;
    Some(pixels(size).saturating_mul(each).saturating_add(made * 4))
}

/// Whether an `acTL` chunk comes before the picture's data, as it must in an animation.
fn animated_png(bytes: &[u8]) -> bool {
    let mut rest = bytes.get(8..).unwrap_or_default();
    while let [a, b, c, d, kind @ ..] = rest
        && kind.len() >= 4
    {
        match &kind[..4] {
            b"acTL" => return true,
            b"IDAT" => return false,
            _ => rest = kind.get((u32::from_be_bytes([*a, *b, *c, *d]) as usize).saturating_add(8)..).unwrap_or_default(),
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_luma8(w, h).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    fn bmp_claiming(w: u32, h: u32) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(1, 1).write_to(&mut out, image::ImageFormat::Bmp).unwrap();
        let mut out = out.into_inner();
        out[18..22].copy_from_slice(&w.to_le_bytes());
        out[22..26].copy_from_slice(&h.to_le_bytes());
        out
    }

    #[test]
    fn a_row_at_a_time_costs_only_the_result() {
        assert_eq!(need(&png(3000, 2000), (300, 300)), Some(300 * 200 * 4));
        assert_eq!(need(&png(300, 200), (1000, 1000)), Some(300 * 200 * 4));
    }

    #[test]
    fn an_animated_png_costs_its_canvases() {
        let mut moving = png(3000, 2000);
        // After the signature and IHDR; the chunk's checksum isn't read here.
        moving.splice(33..33, *b"\0\0\0\x08acTL\0\0\0\x02\0\0\0\0\0\0\0\0");
        assert_eq!(need(&moving, (300, 300)), Some(3000 * 2000 * 12 + 300 * 200 * 4));
        assert!(!animated_png(b"\x89PNG\r\n\x1a\n\xff\xff\xff\xffabcd"), "a length past the end");
    }

    #[test]
    fn a_huge_claim_is_refused_and_a_photo_is_not() {
        assert!(turn(&bmp_claiming(60_000, 60_000), (1200, 1200)).is_none());
        assert!(turn(&bmp_claiming(4000, 3000), (1200, 1200)).is_some());
        assert!(turn(b"nothing we know", (1200, 1200)).is_some());
    }

    #[test]
    fn large_pictures_take_turns() {
        let first = wait(TOGETHER * 2);
        let (tx, rx) = std::sync::mpsc::channel();
        let second = std::thread::spawn(move || {
            let turn = wait(TOGETHER / 2);
            tx.send(()).unwrap();
            drop(turn);
        });
        assert!(rx.recv_timeout(Duration::from_millis(100)).is_err(), "waits while the budget is full");
        drop(first);
        rx.recv_timeout(Duration::from_secs(4)).expect("goes once it is free");
        second.join().unwrap();
    }
}

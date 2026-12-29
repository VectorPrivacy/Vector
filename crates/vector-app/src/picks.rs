//! What happens to a picture picked on the keyboard.

use std::hash::{Hash as _, Hasher as _};
use web_time::{Duration, Instant};

/// A second pick of one picture this soon is a double tap.
const AGAIN: Duration = Duration::from_secs(1);
/// Past any sticker's side, and short of any screen's.
const STICKER_SIDE: u32 = 1024;

/// A keyboard also offers recent screenshots and copied photos, which wait in the composer:
/// GIFs, and pictures no bigger than a sticker, go out at once.
pub fn sends_at_once(bytes: &[u8], ext: &str) -> bool {
    ext == "gif" || crate::shared::image::header_dimensions_oriented(bytes).is_some_and(|(w, h)| w.max(h) <= STICKER_SIDE)
}

#[derive(Default)]
pub struct Picks(Option<(u64, Instant)>);

impl Picks {
    /// Whether this is the last pick again, tapped twice.
    pub fn repeats(&mut self, chat: &str, bytes: &[u8], now: Instant) -> bool {
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        (chat, bytes).hash(&mut hash);
        let pick = hash.finish();
        let repeat = self.0.is_some_and(|(last, at)| last == pick && now.duration_since(at) < AGAIN);
        self.0 = Some((pick, now));
        repeat
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::RgbaImage::new(w, h).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    }

    #[test]
    fn gifs_and_stickers_go_at_once_and_screenshots_wait() {
        assert!(sends_at_once(b"GIF89a", "gif"));
        assert!(sends_at_once(&png(512, 512), "png"));
        assert!(!sends_at_once(&png(720, 1600), "png"));
        assert!(!sends_at_once(b"not a picture", "png"));
    }

    #[test]
    fn a_double_tap_is_one_pick() {
        let (mut picks, now) = (Picks::default(), Instant::now());
        assert!(!picks.repeats("a", b"cat", now));
        assert!(picks.repeats("a", b"cat", now + Duration::from_millis(200)));
        assert!(!picks.repeats("b", b"cat", now + Duration::from_millis(300)));
        assert!(!picks.repeats("b", b"dog", now + Duration::from_millis(400)));
        assert!(!picks.repeats("b", b"dog", now + Duration::from_secs(3)));
    }
}

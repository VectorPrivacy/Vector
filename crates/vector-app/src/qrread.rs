//! Reading a QR code off camera frames. Each frame is read as it comes; one that gives nothing
//! is read once more after a repair for a bad picture, a different repair each time, so a clean
//! code costs a single read and a poor one is met within a few frames.

/// The square handed to the decoder, at most this many pixels a side: a 720p frame whole.
const SIDE: usize = 720;

use std::time::Duration;

use web_time::Instant;

use crate::qrlock;

const SHARPEN: f32 = 0.7;

/// Stops of exposure compensation tried in turn while nothing reads. It starts darker, as screens
/// burn out; brighter is for flicker and paper, and darkest only for a burnt-out picture.
const SWEEP: [f32; 3] = [-1.0, 0.0, -2.0];
/// Frames that must go unread before the exposure moves: a camera takes a few to follow.
const PATIENCE: u8 = 3;

/// A search for a damaged code costing more than this earns a rest.
const BUDGET: Duration = Duration::from_millis(30);

#[derive(Default)]
pub struct Reader {
    turn: u8,
    stack: qrlock::Stack,
    /// No searching for a damaged code before this: on a slow phone it must not run back to back.
    rest: Option<Instant>,
    unread: u8,
    step: usize,
}

impl Reader {
    /// The exposure compensation the camera should be at, in stops: below zero while a code may
    /// be burnt out, as a bright screen in a dark room is.
    pub fn exposure(&self) -> f32 {
        SWEEP[self.step]
    }

    /// Starts a sweep towards darker while nothing reads and much is pure white beside fine
    /// detail, and goes back to normal after the darkest step.
    fn meter(&mut self, grey: &[u8], n: usize) {
        self.unread += 1;
        // Longest at the start, so the preview is not forever changing brightness.
        if self.unread < if self.step == 0 { PATIENCE * 2 } else { PATIENCE } {
            return;
        }
        self.unread = 0;
        // A plain wall is left alone, or the preview would pulse at nothing.
        let detail = || {
            let edges: usize = grey.chunks_exact(n).map(|row| row.windows(4).step_by(4).filter(|w| w[0].abs_diff(w[3]) > 20).count()).sum();
            edges * 200 > grey.len()
        };
        let burnt = || grey.iter().filter(|&&p| p >= 250).count() * 25 > grey.len();
        if self.step != 0 || detail() {
            let steps = if burnt() { SWEEP.len() } else { 2 };
            self.step = (self.step + 1) % steps;
        }
    }

    /// The text of a code in the centre square of a `w` by `h` luma plane: what a viewfinder frames.
    pub fn read(&mut self, luma: &[u8], w: usize, h: usize) -> Option<String> {
        let (grey, n) = centre_square(luma, w, h)?;
        let found = self.read_square(&grey, n);
        match found {
            Some(_) => self.unread = 0,
            None => self.meter(&grey, n),
        }
        found
    }

    fn read_square(&mut self, grey: &[u8], n: usize) -> Option<String> {
        if let Some(text) = decode(grey.to_vec(), n) {
            self.stack.clear();
            return Some(text);
        }
        self.turn = (self.turn + 1) % 3;
        let mended = match self.turn {
            // Dim, noisy, washed out, dead pixels.
            0 => stretch(median(grey, n)),
            // Dark bands from a flickering backlight.
            1 => deband(grey, n),
            // Grain and the grid of a screen's own pixels.
            _ => stretch(median(&smooth(&median(grey, n), n), n)),
        };
        if let Some(text) = decode(mended.clone(), n) {
            self.stack.clear();
            return Some(text);
        }
        if self.rest.is_some_and(|until| Instant::now() < until) {
            return None;
        }
        let start = Instant::now();
        let found = self.locked(grey, mended, n);
        let spent = start.elapsed();
        self.rest = (found.is_none() && spent > BUDGET).then(|| Instant::now() + spent * 3);
        found
    }

    /// The symbol is there but no single picture of it reads: weigh each square, then stack.
    fn locked(&mut self, grey: &[u8], mended: Vec<u8>, n: usize) -> Option<String> {
        let level = deband(grey, n);
        let Some((place, fit)) = qrlock::place(&level, &mended, n, self.stack.last.as_ref()) else {
            self.stack.miss();
            return None;
        };
        let soft = qrlock::sample(&level, n, &place, 0.0);
        // As seen, then with the blur between squares taken out.
        let mut sharp = Vec::new();
        let read = place.decode(&soft).or_else(|| {
            sharp = qrlock::sample(&level, n, &place, SHARPEN);
            place.decode(&sharp)
        });
        if let Some(text) = read {
            self.stack.clear();
            return Some(text);
        }
        if fit < qrlock::STACK_FIT {
            self.stack.miss();
            return None;
        }
        self.stack.add(&place, &sharp);
        let text = self.stack.read()?;
        self.stack.clear();
        Some(text)
    }
}

/// Only what passes the code's own error correction comes back.
fn decode(grey: Vec<u8>, n: usize) -> Option<String> {
    let mut hints = rxing::DecodeHints { TryHarder: Some(true), ..Default::default() };
    let format = Some(rxing::BarcodeFormat::QR_CODE);
    let found = rxing::helpers::detect_in_luma_with_hints(grey, n as u32, n as u32, format, &mut hints);
    found.ok().map(|r| r.getText().to_string())
}

/// Area-averaged when shrinking: skipping pixels would beat against a screen's grid.
fn centre_square(luma: &[u8], w: usize, h: usize) -> Option<(Vec<u8>, usize)> {
    let side = w.min(h);
    if side == 0 || luma.len() < w * h {
        return None;
    }
    let (x0, y0) = ((w - side) / 2, (h - side) / 2);
    let n = side.min(SIDE);
    let mut out = Vec::with_capacity(n * n);
    if n == side {
        for y in 0..n {
            out.extend_from_slice(&luma[(y0 + y) * w + x0..][..n]);
        }
    } else {
        let edge = |i: usize| i * side / n;
        for y in 0..n {
            for x in 0..n {
                let (xa, xb) = (edge(x), edge(x + 1));
                let (ya, yb) = (edge(y), edge(y + 1));
                let mut sum = 0u32;
                for sy in ya..yb {
                    for &p in &luma[(y0 + sy) * w + x0 + xa..(y0 + sy) * w + x0 + xb] {
                        sum += p as u32;
                    }
                }
                out.push((sum / ((xb - xa) * (yb - ya)) as u32) as u8);
            }
        }
    }
    Some((out, n))
}

/// Spreads the middle 96% of the levels over the whole range.
fn stretch(mut grey: Vec<u8>) -> Vec<u8> {
    let mut hist = [0usize; 256];
    for &p in &grey {
        hist[p as usize] += 1;
    }
    let level = |percent: usize| {
        let mut seen = 0;
        hist.iter().position(|&c| {
            seen += c;
            seen > grey.len() * percent / 100
        })
    };
    let lo = level(2).unwrap_or(0) as i32;
    let span = (level(98).unwrap_or(255) as i32 - lo).max(8);
    let map: [u8; 256] = std::array::from_fn(|v| ((v as i32 - lo) * 255 / span).clamp(0, 255) as u8);
    for p in &mut grey {
        *p = map[*p as usize];
    }
    grey
}

#[inline(always)]
fn sort3(a: u8, b: u8, c: u8) -> (u8, u8, u8) {
    let (lo, hi) = (a.min(b), a.max(b));
    (lo.min(c), lo.max(hi.min(c)), hi.max(c))
}

/// 3x3 median: drops noise and dead pixels and keeps edges. Columns are sorted once and shared.
fn median(grey: &[u8], n: usize) -> Vec<u8> {
    let mut out = grey.to_vec();
    if n < 3 {
        return out;
    }
    let (mut lo, mut mid, mut hi) = (vec![0u8; n], vec![0u8; n], vec![0u8; n]);
    for y in 1..n - 1 {
        let (above, rest) = grey[(y - 1) * n..(y + 2) * n].split_at(n);
        let (here, below) = rest.split_at(n);
        for x in 0..n {
            (lo[x], mid[x], hi[x]) = sort3(above[x], here[x], below[x]);
        }
        let row = &mut out[y * n + 1..(y + 1) * n - 1];
        for (x, p) in row.iter_mut().enumerate() {
            let low = lo[x].max(lo[x + 1]).max(lo[x + 2]);
            let middle = sort3(mid[x], mid[x + 1], mid[x + 2]).1;
            let high = hi[x].min(hi[x + 1]).min(hi[x + 2]);
            *p = sort3(low, middle, high).1;
        }
    }
    out
}

/// 3x3 binomial blur.
fn smooth(grey: &[u8], n: usize) -> Vec<u8> {
    let mut out = grey.to_vec();
    if n < 3 {
        return out;
    }
    let mut column = vec![0u16; n];
    for y in 1..n - 1 {
        for (x, c) in column.iter_mut().enumerate() {
            *c = grey[(y - 1) * n + x] as u16 + 2 * grey[y * n + x] as u16 + grey[(y + 1) * n + x] as u16;
        }
        let row = &mut out[y * n + 1..(y + 1) * n - 1];
        for (x, p) in row.iter_mut().enumerate() {
            *p = ((column[x] + 2 * column[x + 1] + column[x + 2]) / 16) as u8;
        }
    }
    out
}

/// Brings every sensor row's bright level to the same place. A rolling shutter turns a flickering
/// backlight into darker rows, which scales them without hiding what is on them.
fn deband(grey: &[u8], n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(grey.len());
    for row in grey.chunks_exact(n) {
        let mut hist = [0u32; 256];
        for &p in row {
            hist[p as usize] += 1;
        }
        // The level a tenth of the row is at least as bright as.
        let mut left = (n / 10) as u32;
        let mut level = 255;
        while level > 0 && hist[level] < left {
            left -= hist[level];
            level -= 1;
        }
        let gain = (220 << 8) / (level as u32).max(20);
        out.extend(row.iter().map(|&p| ((p as u32 * gain) >> 8).min(255) as u8));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: &str = "Vector transfer code: 7-orbit-lemon-stage";
    const PROFILE: &str = "https://vectorapp.io/profile/npub1qqqqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0sqqqqqq";

    /// The code as Vector draws it, white tile and all, in the middle of a 720p frame.
    fn frame(text: &str) -> (Vec<u8>, usize, usize) {
        let (w, h, side) = (1280usize, 720usize, 560usize);
        let tile = crate::qr::tile(text, side as u32, 0.06).unwrap();
        let px = tile.as_bytes(0).unwrap();
        let mut luma = vec![40u8; w * h];
        let (x0, y0) = ((w - side) / 2, (h - side) / 2);
        for y in 0..side {
            for x in 0..side {
                luma[(y0 + y) * w + x0 + x] = px[(y * side + x) * 4];
            }
        }
        (luma, w, h)
    }

    /// A few frames, as a held camera gives: every repair gets its turn.
    fn scan(luma: &[u8], w: usize, h: usize) -> Option<String> {
        let mut reader = Reader::default();
        (0..3).find_map(|_| reader.read(luma, w, h))
    }

    #[test]
    fn reads_the_codes_vector_draws() {
        for text in [CODE, PROFILE] {
            let (luma, w, h) = frame(text);
            assert_eq!(Reader::default().read(&luma, w, h).as_deref(), Some(text));
        }
    }

    #[test]
    fn reads_through_flicker_bands() {
        let (mut luma, w, h) = frame(CODE);
        for (y, row) in luma.chunks_exact_mut(w).enumerate() {
            if (y / 58) % 2 == 1 {
                row.iter_mut().for_each(|p| *p /= 9);
            }
        }
        assert_eq!(scan(&luma, w, h).as_deref(), Some(CODE));
    }

    #[test]
    fn reads_a_dim_noisy_screen() {
        let (mut luma, w, h) = frame(CODE);
        let mut seed = 0x2545_f491u32;
        for p in &mut luma {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            *p = (*p as u32 / 11 + seed % 9) as u8;
        }
        assert_eq!(scan(&luma, w, h).as_deref(), Some(CODE));
    }

    #[test]
    fn reads_across_a_crack_through_a_corner() {
        let (mut luma, w, h) = frame(CODE);
        // A bright scratch through the top left eye and across the symbol.
        for t in 0..560usize {
            let (x, y) = (360 + t, 80 + t * 2 / 3);
            for k in 0..7 {
                luma[(y + k) * w + x] = 235;
            }
        }
        assert_eq!(scan(&luma, w, h).as_deref(), Some(CODE));
    }

    #[test]
    fn a_frame_with_no_code_reads_nothing() {
        let mut seed = 7u32;
        let noise: Vec<u8> = (0..640 * 480)
            .map(|_| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (seed >> 16) as u8
            })
            .collect();
        for luma in [noise, vec![0; 640 * 480], vec![255; 640 * 480]] {
            assert_eq!(scan(&luma, 640, 480), None);
        }
        assert_eq!(scan(&[], 0, 0), None);
        assert_eq!(scan(&[9; 4], 2, 2), None);
    }

    #[test]
    fn a_large_frame_is_averaged_down() {
        let (out, n) = centre_square(&vec![100u8; 1920 * 1080], 1920, 1080).unwrap();
        assert_eq!((n, out.len()), (SIDE, SIDE * SIDE));
        assert!(out.iter().all(|&p| p == 100));
    }
}

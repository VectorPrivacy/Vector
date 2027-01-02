//! An upload's speed and time left, for the ones slow enough to be worth saying.

use std::collections::VecDeque;
use std::time::Duration;
use web_time::Instant;

/// The first bytes are taken into buffers far faster than the network carries them.
const WARM_UP: Duration = Duration::from_secs(1);
/// Sampled for this long before anything is said.
const SETTLE: Duration = Duration::from_secs(6);
/// What the speed is averaged over.
const WINDOW: Duration = Duration::from_secs(12);
/// No byte for this long, and there is no speed to speak of.
const STALL: Duration = Duration::from_secs(5);
/// Only an upload expected to take longer than this in all says anything.
const SLOW: f64 = 30.;

#[derive(Clone, Default)]
pub struct UploadRate {
    began: Option<Instant>,
    /// When the last new byte left.
    moved: Option<Instant>,
    samples: VecDeque<(Instant, u64)>,
    sent: u64,
    total: u64,
    /// Once said, it stays said.
    shown: bool,
}

#[derive(Debug, PartialEq)]
pub struct Stats {
    /// Bytes a second, and seconds to go: neither while stalled.
    pub bps: Option<f64>,
    pub left: Option<f64>,
    pub sent: u64,
    pub total: u64,
}

impl UploadRate {
    pub fn sample(&mut self, now: Instant, sent: u64, total: u64) {
        if sent == 0 || total == 0 {
            return;
        }
        // Fewer than before: another server, or the same one again from the start.
        if sent < self.sent {
            *self = Self::default();
        }
        let began = *self.began.get_or_insert(now);
        if sent > self.sent {
            self.moved = Some(now);
        }
        self.sent = sent;
        self.total = total.max(sent);
        if now.duration_since(began) < WARM_UP {
            return;
        }
        self.samples.push_back((now, sent));
        while self.samples.len() > 2 && now.duration_since(self.samples[1].0) >= WINDOW {
            self.samples.pop_front();
        }
        if !self.shown && now.duration_since(began) >= SETTLE {
            let elapsed = now.duration_since(began).as_secs_f64();
            self.shown = match self.speed(now) {
                Some(bps) => elapsed + (self.total - sent) as f64 / bps > SLOW,
                None => elapsed > SLOW,
            };
        }
    }

    fn speed(&self, now: Instant) -> Option<f64> {
        if self.moved.is_none_or(|m| now.duration_since(m) >= STALL) {
            return None;
        }
        let (&(from, first), &(to, last)) = (self.samples.front()?, self.samples.back()?);
        let secs = to.duration_since(from).as_secs_f64();
        (secs > 0. && last > first).then(|| (last - first) as f64 / secs)
    }

    pub fn stats(&self, now: Instant) -> Option<Stats> {
        if !self.shown {
            return None;
        }
        let bps = self.speed(now);
        let left = bps.map(|b| (self.total - self.sent) as f64 / b);
        Some(Stats { bps, left, sent: self.sent, total: self.total })
    }
}

/// A time left as it is worth saying: to 5 seconds under a minute, then to the minute, rounded up.
#[derive(Debug, PartialEq)]
enum Left {
    Moments,
    Seconds(u64),
    Minutes(u64),
    Hours(u64, u64),
}

fn rounded(secs: f64) -> Left {
    let s = secs.ceil() as u64;
    match s {
        0..10 => Left::Moments,
        10..=55 => Left::Seconds(s.div_ceil(5) * 5),
        _ => match s.div_ceil(60) {
            m @ 0..60 => Left::Minutes(m),
            m => Left::Hours(m / 60, m % 60),
        },
    }
}

impl Stats {
    pub fn time_left(&self) -> String {
        use crate::t;
        match self.left.map(rounded) {
            None => t::file_upload_stalled().into(),
            Some(Left::Moments) => t::file_upload_left_moments().into(),
            Some(Left::Seconds(s)) => t::file_upload_left_seconds(s).into(),
            Some(Left::Minutes(m)) => t::file_upload_left_minutes(m).into(),
            Some(Left::Hours(h, m)) => t::file_upload_left_hours(h, m).into(),
        }
    }

    pub fn speed(&self) -> Option<String> {
        let bps = self.bps?;
        let decimals = if bps >= 1048576. { 1 } else { 0 };
        Some(format!("{}/s", crate::media::format_bytes_with(bps, decimals, true))) // i18n-exempt: unit
    }

    pub fn amount(&self) -> String {
        let size = |n: u64| {
            let decimals = if n >= 1 << 30 { 2 } else { 0 };
            crate::media::format_bytes_with(n as f64, decimals, true)
        };
        crate::t::file_upload_amount(&*size(self.sent), &*size(self.total)).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1_000_000;

    /// `bps` for `secs`, reported twice a second.
    fn run(r: &mut UploadRate, start: Instant, from: u64, secs: u64, bps: u64, total: u64) -> (Instant, u64) {
        let (mut at, mut sent) = (start, from);
        for _ in 0..secs * 2 {
            at += Duration::from_millis(500);
            sent += bps / 2;
            r.sample(at, sent, total);
        }
        (at, sent)
    }

    #[test]
    fn a_big_slow_upload_speaks_after_sampling() {
        let (mut r, start) = (UploadRate::default(), Instant::now());
        let (at, sent) = run(&mut r, start, 0, 5, 5 * MB, 3000 * MB);
        assert_eq!(r.stats(at), None);
        let (at, _) = run(&mut r, at, sent, 3, 5 * MB, 3000 * MB);
        let s = r.stats(at).expect("shown");
        assert!((s.bps.unwrap() - 5e6).abs() < 1.);
        assert!((s.left.unwrap() - 592.).abs() < 1.);
    }

    #[test]
    fn a_quick_upload_says_nothing() {
        let (mut r, start) = (UploadRate::default(), Instant::now());
        let (at, _) = run(&mut r, start, 0, 20, 5 * MB, 120 * MB);
        assert_eq!(r.stats(at), None);
    }

    #[test]
    fn the_buffered_first_second_is_not_counted() {
        let (mut r, start) = (UploadRate::default(), Instant::now());
        r.sample(start, 64 * MB, 3000 * MB);
        let (at, _) = run(&mut r, start, 64 * MB, 8, 2 * MB, 3000 * MB);
        assert!((r.stats(at).unwrap().bps.unwrap() - 2e6).abs() < 1.);
    }

    #[test]
    fn a_stall_drops_the_speed_and_a_restart_starts_over() {
        let (mut r, start) = (UploadRate::default(), Instant::now());
        let (at, sent) = run(&mut r, start, 0, 10, 5 * MB, 3000 * MB);
        let (at, _) = run(&mut r, at, sent, 6, 0, 3000 * MB);
        let s = r.stats(at).expect("still shown");
        assert_eq!((s.bps, s.left), (None, None));
        r.sample(at + Duration::from_millis(500), MB, 3000 * MB);
        assert_eq!(r.stats(at + Duration::from_millis(500)), None);
    }

    #[test]
    fn time_left_is_rounded_for_reading() {
        assert_eq!(rounded(3.), Left::Moments);
        assert_eq!(rounded(41.), Left::Seconds(45));
        assert_eq!(rounded(56.), Left::Minutes(1));
        assert_eq!(rounded(181.), Left::Minutes(4));
        assert_eq!(rounded(3599.), Left::Hours(1, 0));
        assert_eq!(rounded(3900.), Left::Hours(1, 5));
    }
}

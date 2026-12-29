//! Steady pace, off unless asked for: while motion can't hold the display's rate, draw and show
//! a frame on every second vsync instead, evenly spaced, and go back once frames fit again.
//! No dependencies, so it tests on the host: `rustc --test src/pace.rs`.

use std::time::Duration;

/// Frames of motion looked at before halving, and how many of them may be late.
const DOWN_OF: u32 = 30;
const DOWN_LATE: u32 = 8;
/// Frames of motion that must fit before going back, and how many may not.
const UP_OF: u32 = 60;
const UP_LATE: u32 = 3;
/// A return that fails this soon doubles what the next one asks for.
const FAILED: Duration = Duration::from_secs(5);
const MOST_BACKOFF: u32 = 8;
/// Shares of the period a frame must be made in: to stay at a rate, and to come back to it.
const STAY: f32 = 0.95;
const COME_BACK: f32 = 0.8;

/// How often frames of motion fit the display's fastest rate, for the performance report.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RateFit {
    /// The fastest rate judged against.
    pub fastest: f32,
    pub frames: u64,
    /// Frames quick enough to stay at that rate, and to go back to it.
    pub stay: u64,
    pub come_back: u64,
    /// Frames after which that rate was asked for, not the slower one.
    pub asked: u64,
}

impl RateFit {
    pub const fn new() -> Self {
        Self { fastest: 0., frames: 0, stay: 0, come_back: 0, asked: 0 }
    }

    pub(crate) fn note(&mut self, took: Duration, fastest: f32, asked_fastest: bool) {
        let period = Duration::from_secs_f32(1. / fastest);
        self.fastest = fastest;
        self.frames += 1;
        self.stay += (took <= period.mul_f32(STAY)) as u64;
        self.come_back += (took <= period.mul_f32(COME_BACK)) as u64;
        self.asked += asked_fastest as u64;
    }

    /// The frames counted after `earlier`.
    pub fn since(&self, earlier: &Self) -> Self {
        Self {
            fastest: self.fastest,
            frames: self.frames - earlier.frames,
            stay: self.stay - earlier.stay,
            come_back: self.come_back - earlier.come_back,
            asked: self.asked - earlier.asked,
        }
    }

    /// The report's line; none before a frame of motion on a fast display.
    pub fn line(&self) -> Option<String> {
        if self.frames == 0 {
            return None;
        }
        let share = |n: u64| 100. * n as f64 / self.frames as f64;
        let ms = |of: f32| 1000. * of / self.fastest;
        Some(format!(
            "{:.0} Hz fit, {} moving frames: {:.0}% under {:.1} ms, {:.0}% under {:.1} ms; asked for it on {:.0}%",
            self.fastest,
            self.frames,
            share(self.stay),
            ms(STAY),
            share(self.come_back),
            ms(COME_BACK),
            share(self.asked)
        ))
    }
}

/// The display rate to ask for when the fastest doesn't fit: half of it, but never under 60,
/// since half of a 90 Hz screen is 45.
pub(crate) fn slower(fastest: f32) -> f32 {
    (fastest / 2.).max(60.)
}

pub(crate) struct Pace {
    half: bool,
    seen: u32,
    late: u32,
    backoff: u32,
    /// Motion drawn at full rate since the last return to it.
    at_full: Duration,
    returned: bool,
}

impl Pace {
    pub(crate) const fn new() -> Self {
        Self { half: false, seen: 0, late: 0, backoff: 1, at_full: Duration::ZERO, returned: false }
    }

    pub(crate) fn half(&self) -> bool {
        self.half
    }

    /// A frame of continuous motion that took `took` to make; `vsync` is the display's period.
    /// True when the pace changed.
    pub(crate) fn note(&mut self, took: Duration, vsync: Duration) -> bool {
        // To come back a frame needs room to spare, not merely to fit.
        let budget = vsync.mul_f32(if self.half { COME_BACK } else { STAY });
        self.seen += 1;
        self.late += (took > budget) as u32;
        if self.half {
            let (of, spare) = (UP_OF * self.backoff, UP_LATE * self.backoff);
            if self.late > spare {
                (self.seen, self.late) = (0, 0);
            } else if self.seen >= of {
                *self = Self { half: false, returned: true, backoff: self.backoff, ..Self::new() };
                return true;
            }
            return false;
        }
        self.at_full += took.max(vsync);
        if self.late >= DOWN_LATE {
            let failed = self.returned && self.at_full < FAILED;
            let backoff = if failed { (self.backoff * 2).min(MOST_BACKOFF) } else { 1 };
            *self = Self { half: true, backoff, ..Self::new() };
            return true;
        }
        if self.seen >= DOWN_OF {
            (self.seen, self.late) = (0, 0);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const V: Duration = Duration::from_micros(16_667);
    const FAST: Duration = Duration::from_millis(8);
    const SLOW: Duration = Duration::from_millis(24);

    fn run(p: &mut Pace, took: Duration, n: u32) -> u32 {
        (0..n).filter(|_| p.note(took, V)).count() as u32
    }

    #[test]
    fn the_slower_display_rate_never_drops_under_60() {
        for (fastest, slow) in [(90., 60.), (120., 60.), (144., 72.), (165., 82.5)] {
            assert_eq!(slower(fastest), slow);
        }
    }

    #[test]
    fn the_fit_counts_frames_against_both_budgets() {
        let mut fit = RateFit::new();
        assert_eq!(fit.line(), None);
        fit.note(Duration::from_millis(6), 120., true);
        let before = fit;
        fit.note(Duration::from_micros(7_500), 120., false);
        fit.note(Duration::from_millis(9), 120., false);
        assert_eq!((fit.frames, fit.stay, fit.come_back, fit.asked), (3, 2, 1, 1));
        assert_eq!(fit.since(&before).line().unwrap(), "120 Hz fit, 2 moving frames: 50% under 7.9 ms, 0% under 6.7 ms; asked for it on 0%");
    }

    #[test]
    fn halves_when_late_and_returns_when_frames_fit() {
        let mut p = Pace::new();
        assert_eq!(run(&mut p, FAST, 500), 0);
        run(&mut p, SLOW, DOWN_LATE);
        assert!(p.half());
        run(&mut p, FAST, UP_OF - 1);
        assert!(p.half());
        run(&mut p, FAST, 1);
        assert!(!p.half());
    }

    #[test]
    fn a_few_late_frames_change_nothing() {
        let mut p = Pace::new();
        for _ in 0..20 {
            run(&mut p, SLOW, DOWN_LATE - 1);
            run(&mut p, FAST, DOWN_OF - DOWN_LATE + 1);
        }
        assert!(!p.half());
    }

    #[test]
    fn frames_that_barely_fit_stay_at_half() {
        let mut p = Pace::new();
        run(&mut p, SLOW, DOWN_LATE);
        run(&mut p, Duration::from_millis(15), 1000);
        assert!(p.half());
    }

    #[test]
    fn a_failed_return_waits_longer() {
        let mut p = Pace::new();
        run(&mut p, SLOW, DOWN_LATE);
        run(&mut p, FAST, UP_OF);
        run(&mut p, SLOW, DOWN_LATE);
        run(&mut p, FAST, UP_OF);
        assert!(p.half());
        run(&mut p, FAST, UP_OF);
        assert!(!p.half());
    }
}

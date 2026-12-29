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
/// Shares of the period a frame must be made in: to stay at a pace, and to come back to it.
const STAY: f32 = 0.95;
const COME_BACK: f32 = 0.8;

/// Frames of motion the display rate is judged over, about two seconds at 120 Hz; how many late
/// ones give the fastest rate up (1 in 10), and how many it may have and be taken back (1 in 20).
const RATE_OF: u32 = 240;
const RATE_DOWN_LATE: u32 = 24;
const RATE_UP_LATE: u32 = 12;
/// A choice that has waited this long for motion to end is made in the middle of it.
const RATE_WAIT: u32 = 480;
/// Frames after a return within which giving the rate up again counts as a failed return.
const RATE_FAILED: u32 = 1200;

/// Which display rate to ask for. A few late frames at the fastest look better than changing gear,
/// so it takes a lasting shortfall to leave it, and the change waits for motion to end.
pub(crate) struct Rate {
    slow: bool,
    /// What `slow` becomes between motions.
    next: bool,
    seen: u32,
    late: u32,
    waited: u32,
    backoff: u32,
    /// Frames at the fastest rate since it was last taken back.
    since_return: Option<u32>,
}

impl Rate {
    pub(crate) const fn new() -> Self {
        Self { slow: false, next: false, seen: 0, late: 0, waited: 0, backoff: 1, since_return: None }
    }

    pub(crate) fn slow(&self) -> bool {
        self.slow
    }

    /// No motion is on screen: a waiting choice takes effect unseen.
    pub(crate) fn settle(&mut self) {
        if self.slow != self.next {
            self.slow = self.next;
            (self.seen, self.late, self.waited) = (0, 0, 0);
        }
    }

    /// A frame of motion that took `took` to make; `period` is the fastest rate's.
    pub(crate) fn note(&mut self, took: Duration, period: Duration) {
        if self.slow != self.next {
            self.waited += 1;
            if self.waited >= RATE_WAIT {
                self.settle();
            }
            return;
        }
        self.seen += 1;
        self.late += (took > period.mul_f32(STAY)) as u32;
        if self.slow {
            if self.late > RATE_UP_LATE * self.backoff {
                (self.seen, self.late) = (0, 0);
            } else if self.seen >= RATE_OF * self.backoff {
                self.next = false;
                self.since_return = Some(0);
            }
            return;
        }
        if let Some(frames) = &mut self.since_return {
            *frames = frames.saturating_add(1);
        }
        if self.late >= RATE_DOWN_LATE {
            let failed = self.since_return.is_some_and(|frames| frames < RATE_FAILED);
            self.backoff = if failed { (self.backoff * 2).min(MOST_BACKOFF) } else { 1 };
            self.next = true;
        } else if self.seen >= RATE_OF {
            (self.seen, self.late) = (0, 0);
        }
    }
}

/// How often frames of motion fit the display's fastest rate, for the performance report.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RateFit {
    /// The fastest rate judged against.
    pub fastest: f32,
    pub frames: u64,
    /// Frames quick enough for that rate.
    pub fit: u64,
    /// Frames after which that rate was asked for, not the slower one.
    pub asked: u64,
}

impl RateFit {
    pub const fn new() -> Self {
        Self { fastest: 0., frames: 0, fit: 0, asked: 0 }
    }

    pub(crate) fn note(&mut self, took: Duration, fastest: f32, asked_fastest: bool) {
        let period = Duration::from_secs_f32(1. / fastest);
        self.fastest = fastest;
        self.frames += 1;
        self.fit += (took <= period.mul_f32(STAY)) as u64;
        self.asked += asked_fastest as u64;
    }

    /// The frames counted after `earlier`.
    pub fn since(&self, earlier: &Self) -> Self {
        Self {
            fastest: self.fastest,
            frames: self.frames - earlier.frames,
            fit: self.fit - earlier.fit,
            asked: self.asked - earlier.asked,
        }
    }

    /// The report's line; none before a frame of motion on a fast display.
    pub fn line(&self) -> Option<String> {
        if self.frames == 0 {
            return None;
        }
        let share = |n: u64| 100. * n as f64 / self.frames as f64;
        Some(format!(
            "{:.0} Hz fit, {} moving frames: {:.0}% under {:.1} ms; asked for it on {:.0}%",
            self.fastest,
            self.frames,
            share(self.fit),
            1000. * STAY / self.fastest,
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
    fn the_fit_counts_frames_within_the_budget() {
        let mut fit = RateFit::new();
        assert_eq!(fit.line(), None);
        fit.note(Duration::from_millis(6), 120., true);
        let before = fit;
        fit.note(Duration::from_micros(7_500), 120., false);
        fit.note(Duration::from_millis(9), 120., false);
        assert_eq!((fit.frames, fit.fit, fit.asked), (3, 2, 1));
        assert_eq!(fit.since(&before).line().unwrap(), "120 Hz fit, 2 moving frames: 50% under 7.9 ms; asked for it on 0%");
    }

    const P: Duration = Duration::from_micros(8_333);

    fn feed(r: &mut Rate, took: Duration, n: u32) {
        (0..n).for_each(|_| r.note(took, P));
    }

    #[test]
    fn a_short_rough_patch_keeps_the_fastest_rate() {
        let mut r = Rate::new();
        for _ in 0..20 {
            feed(&mut r, SLOW, RATE_DOWN_LATE - 1);
            feed(&mut r, Duration::from_millis(5), RATE_OF - RATE_DOWN_LATE + 1);
            r.settle();
        }
        assert!(!r.slow());
    }

    #[test]
    fn the_rate_changes_between_motions() {
        let mut r = Rate::new();
        feed(&mut r, SLOW, RATE_DOWN_LATE);
        assert!(!r.slow());
        r.settle();
        assert!(r.slow());
        feed(&mut r, Duration::from_millis(7), RATE_OF);
        assert!(r.slow());
        r.settle();
        assert!(!r.slow());
    }

    #[test]
    fn endless_motion_still_gets_its_change() {
        let mut r = Rate::new();
        feed(&mut r, SLOW, RATE_DOWN_LATE + RATE_WAIT);
        assert!(r.slow());
    }

    #[test]
    fn a_rate_given_up_again_soon_is_taken_back_more_slowly() {
        let mut r = Rate::new();
        feed(&mut r, SLOW, RATE_DOWN_LATE);
        r.settle();
        feed(&mut r, Duration::from_millis(5), RATE_OF);
        r.settle();
        feed(&mut r, SLOW, RATE_DOWN_LATE);
        r.settle();
        feed(&mut r, Duration::from_millis(5), RATE_OF);
        r.settle();
        assert!(r.slow());
        feed(&mut r, Duration::from_millis(5), RATE_OF);
        r.settle();
        assert!(!r.slow());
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

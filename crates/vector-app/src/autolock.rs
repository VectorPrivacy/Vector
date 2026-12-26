//! Idle auto-lock: an encrypted account returns to its PIN screen after a spell without input, or
//! soon after the window goes out of sight. Locking is the boot lock's teardown, so the keys
//! leave memory and unlocking is the same unlock.

use std::time::Duration;

/// The account setting holding the timeout in minutes; absent or 0 is Off.
pub const MINUTES_KEY: &str = "auto_lock_minutes";
/// The account setting: also lock once the window is out of sight.
pub const HIDDEN_KEY: &str = "auto_lock_hidden";

/// Out of sight this long before a hidden lock: rides out a desktop switch or a fullscreen flip.
pub const HIDDEN_GRACE: Duration = Duration::from_secs(5);
/// How often a held lock looks again.
const HELD_RECHECK: Duration = Duration::from_secs(15);
/// Nothing to count towards: a settings change pokes the loop awake anyway.
const IDLE_RECHECK: Duration = Duration::from_secs(3600);

/// The timeouts offered, in minutes, Off first.
pub const MINUTES: [u32; 6] = [0, 1, 5, 15, 30, 60];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Config {
    pub after: Option<Duration>,
    pub hidden: bool,
}

impl Config {
    pub fn from_settings(minutes: Option<&str>, hidden: bool) -> Self {
        let mins = minutes.and_then(|m| m.trim().parse::<u32>().ok()).unwrap_or(0);
        Self {
            after: (mins > 0).then(|| Duration::from_secs(u64::from(mins) * 60)),
            hidden,
        }
    }

    pub fn minutes(&self) -> u32 {
        self.after.map_or(0, |d| (d.as_secs() / 60) as u32)
    }
}

/// What the clock says now.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    Lock,
    /// Look again in this long.
    Wait(Duration),
}

/// `idle`: since the last input. `hidden`: how long the window has been out of sight, if it is.
/// `held`: something that must not be cut off is running (a call, a file prompt, an upload).
pub fn verdict(cfg: Config, idle: Duration, hidden: Option<Duration>, held: bool) -> Verdict {
    let hidden_due = cfg.hidden.then_some(hidden).flatten().map(|h| HIDDEN_GRACE.saturating_sub(h));
    let idle_due = cfg.after.map(|a| a.saturating_sub(idle));
    let due = match (hidden_due, idle_due) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    match due {
        None => Verdict::Wait(IDLE_RECHECK),
        Some(d) if d.is_zero() && held => Verdict::Wait(HELD_RECHECK),
        Some(d) if d.is_zero() => Verdict::Lock,
        // Input during the wait moves the deadline; the next look reads it afresh.
        Some(d) => Verdict::Wait(d.max(Duration::from_millis(250))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Duration = Duration::from_secs(60);

    fn cfg(mins: u32, hidden: bool) -> Config {
        Config::from_settings(Some(&mins.to_string()), hidden)
    }

    #[test]
    fn off_never_locks() {
        let off = cfg(0, false);
        assert_eq!(verdict(off, 10 * 3600 * MIN, Some(MIN), false), Verdict::Wait(IDLE_RECHECK));
    }

    #[test]
    fn locks_once_idle_reaches_the_timeout() {
        let five = cfg(5, false);
        assert_eq!(verdict(five, 4 * MIN, None, false), Verdict::Wait(MIN));
        assert_eq!(verdict(five, 5 * MIN, None, false), Verdict::Lock);
        assert_eq!(verdict(five, 50 * MIN, None, false), Verdict::Lock);
    }

    #[test]
    fn a_hold_defers_the_lock_without_forgetting_it() {
        let one = cfg(1, true);
        assert_eq!(verdict(one, 2 * MIN, None, true), Verdict::Wait(HELD_RECHECK));
        assert_eq!(verdict(one, 2 * MIN, Some(MIN), true), Verdict::Wait(HELD_RECHECK));
        assert_eq!(verdict(one, 2 * MIN, None, false), Verdict::Lock);
    }

    #[test]
    fn hidden_locks_after_its_grace_only_when_chosen() {
        let hidden = cfg(0, true);
        assert_eq!(verdict(hidden, Duration::ZERO, None, false), Verdict::Wait(IDLE_RECHECK));
        assert_eq!(verdict(hidden, Duration::ZERO, Some(Duration::from_secs(2)), false), Verdict::Wait(Duration::from_secs(3)));
        assert_eq!(verdict(hidden, Duration::ZERO, Some(HIDDEN_GRACE), false), Verdict::Lock);
        let not = cfg(15, false);
        assert_eq!(verdict(not, Duration::ZERO, Some(MIN), false), Verdict::Wait(15 * MIN));
    }

    #[test]
    fn the_nearer_deadline_wins() {
        let both = cfg(1, true);
        assert_eq!(verdict(both, Duration::from_secs(58), Some(Duration::ZERO), false), Verdict::Wait(Duration::from_secs(2)));
        assert_eq!(verdict(both, Duration::ZERO, Some(Duration::from_secs(1)), false), Verdict::Wait(Duration::from_secs(4)));
    }

    #[test]
    fn settings_parse_forgivingly() {
        assert_eq!(Config::from_settings(None, false).after, None);
        assert_eq!(Config::from_settings(Some("junk"), false).after, None);
        assert_eq!(Config::from_settings(Some("15"), false).minutes(), 15);
        assert_eq!(Config::from_settings(Some("60"), true), Config { after: Some(60 * MIN), hidden: true });
    }
}

//! Tells a tap from a hold, so one button both takes a screenshot and saves a clip.

use std::time::Duration;

use web_time::Instant;

use super::{Binds, PadAction};

pub const HOLD: Duration = Duration::from_secs(1);

#[derive(Default)]
pub struct Shutter {
    buttons: u32,
    /// The capture buttons held, and since when.
    down: Option<(u32, Instant)>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Press {
    /// Held from now: ask [`Shutter::held`] after [`HOLD`].
    Began,
    Tapped,
}

impl Shutter {
    pub fn change(&mut self, buttons: u32, binds: &Binds, now: Instant) -> Option<Press> {
        let before = std::mem::replace(&mut self.buttons, buttons);
        let whole = |mask: u32| mask != 0 && buttons & mask == mask;
        let [shot, clip] = [PadAction::Shot, PadAction::Clip].map(|a| binds.get(a));
        // Part of a longer combination, such as the Overlay's, means that one.
        let part = |mask: u32| binds.pairs().any(|(_, pair)| pair != mask && pair & mask == mask && whole(pair));
        if let Some((mask, since)) = self.down {
            if whole(mask) && !part(mask) {
                return None;
            }
            self.down = None;
            let tap = !whole(mask) && mask == shot && (shot != clip || now - since < HOLD);
            return tap.then_some(Press::Tapped);
        }
        let mask = [shot, clip].into_iter().find(|&m| whole(m) && before & m != m && !part(m))?;
        self.down = Some((mask, now));
        Some(Press::Began)
    }

    /// Whether what is held has now been held for a clip. True once.
    pub fn held(&mut self, binds: &Binds, now: Instant) -> bool {
        self.down.take_if(|(mask, since)| *mask == binds.get(PadAction::Clip) && now - *since >= HOLD).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Kind, L3, Pad, RB, SHARE, START, VIEW};
    use super::*;

    const TAP: Duration = Duration::from_millis(120);

    fn on(kind: Kind, share: bool) -> Binds {
        let mut binds = Binds::default();
        binds.fit(&Pad { kind, share, ..Pad::default() });
        binds
    }

    #[test]
    fn a_tap_is_a_screenshot_and_a_hold_is_only_a_clip() {
        let (binds, mut s, t) = (on(Kind::Xbox, true), Shutter::default(), Instant::now());
        assert_eq!(s.change(SHARE, &binds, t), Some(Press::Began));
        // Playing on meanwhile changes nothing.
        assert_eq!(s.change(SHARE | RB, &binds, t), None);
        assert_eq!(s.change(RB, &binds, t + TAP), Some(Press::Tapped));
        assert!(!s.held(&binds, t + HOLD));

        s.change(SHARE, &binds, t);
        assert!(!s.held(&binds, t + TAP) && s.held(&binds, t + HOLD) && !s.held(&binds, t + HOLD));
        assert_eq!(s.change(0, &binds, t + HOLD), None);
    }

    #[test]
    fn a_press_let_go_and_made_again_is_timed_afresh() {
        let (binds, mut s, t) = (on(Kind::Xbox, true), Shutter::default(), Instant::now());
        s.change(SHARE, &binds, t);
        s.change(0, &binds, t + TAP);
        s.change(SHARE, &binds, t + TAP * 2);
        assert!(!s.held(&binds, t + HOLD));
        assert!(s.held(&binds, t + TAP * 2 + HOLD));
    }

    #[test]
    fn create_opening_the_overlay_takes_no_picture() {
        let (binds, mut s, t) = (on(Kind::PlayStation, false), Shutter::default(), Instant::now());
        assert_eq!(s.change(VIEW, &binds, t), Some(Press::Began));
        assert_eq!(s.change(VIEW | START, &binds, t + TAP), None);
        assert_eq!(s.change(VIEW, &binds, t + TAP), None);
        assert_eq!(s.change(0, &binds, t + TAP), None);
        assert_eq!(s.change(START, &binds, t), None);
        assert_eq!(s.change(VIEW | START, &binds, t), None);
    }

    #[test]
    fn two_buttons_together_work_as_one_and_apart_captures_need_no_clock() {
        let (mut binds, mut s, t) = (on(Kind::Xbox, false), Shutter::default(), Instant::now());
        assert_eq!(s.change(VIEW, &binds, t), None);
        assert_eq!(s.change(VIEW | RB, &binds, t), Some(Press::Began));
        assert_eq!(s.change(VIEW, &binds, t + TAP), Some(Press::Tapped));
        assert_eq!(s.change(0, &binds, t + TAP), None);

        binds.set(PadAction::Clip, L3);
        s.change(VIEW | RB, &binds, t);
        assert!(!s.held(&binds, t + HOLD));
        assert_eq!(s.change(0, &binds, t + HOLD * 2), Some(Press::Tapped));
        s.change(L3, &binds, t);
        assert_eq!(s.change(0, &binds, t + TAP), None);
    }
}

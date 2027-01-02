//! Controller state to input, apart from any window so it can be tested.

use std::time::Duration;

use web_time::Instant;

use super::*;

/// Pointer and scroll speeds at full tilt, in window points per second.
const MOVE: f32 = 1100.;
const SCROLL: f32 = 1700.;
const FAST: f32 = 2.2;
const SLOW: f32 = 0.3;
const REPEAT_AFTER: Duration = Duration::from_millis(400);
const REPEAT_EVERY: Duration = Duration::from_millis(90);
const DOUBLE: Duration = Duration::from_millis(350);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Out {
    Move,
    Press { right: bool, clicks: usize },
    Release { right: bool, clicks: usize },
    Scroll { dx: f32, dy: f32, phase: Phase },
    Key(&'static str),
    Shortcut(Shortcut),
    Keyboard,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Started,
    Moved,
    Ended,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shortcut {
    Switcher,
    Previous,
    Next,
}

#[derive(Default)]
pub struct Mapper {
    pad: Pad,
    pub at: [f32; 2],
    pub binds: Binds,
    scrolling: bool,
    clicked: Option<(Instant, [f32; 2])>,
    clicks: usize,
    repeat: Option<(u32, Instant)>,
    /// Halves of a pair that was pressed: their own actions stay quiet until let go.
    spent: u32,
    /// The button holding the right click down.
    right_held: Option<u32>,
}

/// Squared, so a slight tilt is precise.
fn curve(s: [f32; 2]) -> [f32; 2] {
    let len = s[0].hypot(s[1]);
    [s[0] * len, s[1] * len]
}

fn act(action: PadAction) -> Option<Out> {
    Some(match action {
        PadAction::Overlay | PadAction::Shot | PadAction::Clip => return None,
        PadAction::Menu => Out::Press { right: true, clicks: 1 },
        PadAction::Back => Out::Key("escape"),
        PadAction::Keyboard => Out::Keyboard,
        PadAction::Previous => Out::Shortcut(Shortcut::Previous),
        PadAction::Next => Out::Shortcut(Shortcut::Next),
        PadAction::Switcher => Out::Shortcut(Shortcut::Switcher),
        PadAction::Enter => Out::Key("enter"),
    })
}

const ARROWS: [(u32, &str); 4] = [(UP, "up"), (DOWN, "down"), (LEFT, "left"), (RIGHT, "right")];

impl Mapper {
    /// Whether time alone still changes things, so another frame is wanted.
    pub fn moving(&self) -> bool {
        self.pad.left != [0.; 2] || self.pad.right != [0.; 2] || self.scrolling || self.repeat.is_some()
    }

    /// Takes on a state without acting on it: what was held as the window lost or gained focus.
    pub fn adopt(&mut self, pad: Pad) -> Vec<Out> {
        let mut out = Vec::new();
        if self.pad.buttons & A != 0 && pad.buttons & A == 0 {
            out.push(Out::Release { right: false, clicks: 1 });
        }
        if self.right_held.take().is_some() {
            out.push(Out::Release { right: true, clicks: 1 });
        }
        if std::mem::take(&mut self.scrolling) {
            out.push(Out::Scroll { dx: 0., dy: 0., phase: Phase::Ended });
        }
        self.repeat = None;
        // What is already held must not act as it is let go.
        self.spent = pad.buttons;
        self.pad = pad;
        out
    }

    /// New state from the controller: the button edges.
    pub fn change(&mut self, pad: Pad, now: Instant) -> Vec<Out> {
        let mut out = Vec::new();
        let down = pad.buttons & !self.pad.buttons;
        let up = self.pad.buttons & !pad.buttons;
        let before = self.pad.buttons;
        self.pad = pad;
        if down & A != 0 {
            let again = self
                .clicked
                .is_some_and(|(t, p)| now - t < DOUBLE && (p[0] - self.at[0]).hypot(p[1] - self.at[1]) < 4.);
            self.clicks = if again { self.clicks + 1 } else { 1 };
            self.clicked = Some((now, self.at));
            out.push(Out::Press { right: false, clicks: self.clicks });
        }
        if up & A != 0 {
            out.push(Out::Release { right: false, clicks: self.clicks.max(1) });
        }
        for (action, mask) in self.binds.clone().pairs() {
            if pad.buttons & mask == mask && before & mask != mask {
                self.spent |= mask;
                self.repeat = None;
                // The overlay and captures are the driver's: they work with the window unfocused.
                if action != PadAction::Overlay && !action.captures() {
                    out.extend(act(action));
                    if action == PadAction::Menu {
                        out.push(Out::Release { right: true, clicks: 1 });
                    }
                }
            }
        }
        let chorded = self.binds.chorded();
        for bit in (1..17).map(|i| 1u32 << i) {
            let action = self.binds.single(bit);
            let arrow = ARROWS.iter().find(|a| a.0 == bit).map(|a| a.1);
            let waits = chorded & bit != 0;
            if down & bit != 0 && !waits && self.spent & bit == 0 {
                match (action, arrow) {
                    (Some(a), _) => {
                        out.extend(act(a));
                        if a == PadAction::Menu {
                            self.right_held = Some(bit);
                        }
                    }
                    (None, Some(key)) => {
                        out.push(Out::Key(key));
                        self.repeat = Some((bit, now + REPEAT_AFTER));
                    }
                    (None, None) => {}
                }
            }
            if up & bit != 0 {
                if waits && self.spent & bit == 0 {
                    match (action, arrow) {
                        (Some(a), _) => {
                            out.extend(act(a));
                            if a == PadAction::Menu {
                                out.push(Out::Release { right: true, clicks: 1 });
                            }
                        }
                        (None, Some(key)) => out.push(Out::Key(key)),
                        (None, None) => {}
                    }
                }
                if self.right_held == Some(bit) {
                    self.right_held = None;
                    out.push(Out::Release { right: true, clicks: 1 });
                }
                if self.repeat.is_some_and(|(held, _)| held == bit) {
                    self.repeat = None;
                }
                self.spent &= !bit;
            }
        }
        out
    }

    /// One frame of held sticks and arrows, in a window of `size`.
    pub fn frame(&mut self, dt: Duration, now: Instant, size: [f32; 2]) -> Vec<Out> {
        let mut out = Vec::new();
        // A stalled frame must not fling the pointer across the window.
        let dt = dt.as_secs_f32().min(0.05);
        let pace = (1. + self.pad.rt * (FAST - 1.)) * (1. - self.pad.lt * (1. - SLOW));
        if self.pad.left != [0.; 2] {
            let [x, y] = curve(self.pad.left);
            let was = self.at;
            self.at = [
                (self.at[0] + x * MOVE * pace * dt).clamp(0., (size[0] - 1.).max(0.)),
                (self.at[1] + y * MOVE * pace * dt).clamp(0., (size[1] - 1.).max(0.)),
            ];
            if self.at != was {
                out.push(Out::Move);
            }
        }
        if self.pad.right != [0.; 2] {
            let [x, y] = curve(self.pad.right);
            let phase = if self.scrolling { Phase::Moved } else { Phase::Started };
            self.scrolling = true;
            out.push(Out::Scroll { dx: -x * SCROLL * pace * dt, dy: -y * SCROLL * pace * dt, phase });
        } else if std::mem::take(&mut self.scrolling) {
            out.push(Out::Scroll { dx: 0., dy: 0., phase: Phase::Ended });
        }
        if let Some((bit, due)) = self.repeat
            && now >= due
        {
            self.repeat = Some((bit, now + REPEAT_EVERY));
            out.extend(ARROWS.iter().find(|a| a.0 == bit).map(|a| Out::Key(a.1)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(buttons: u32) -> Pad {
        Pad { buttons, ..Pad::default() }
    }

    #[test]
    fn a_click_is_a_press_and_a_release_and_a_quick_second_one_counts_two() {
        let mut m = Mapper::default();
        let t = Instant::now();
        assert_eq!(m.change(pad(A), t), vec![Out::Press { right: false, clicks: 1 }]);
        assert_eq!(m.change(pad(0), t), vec![Out::Release { right: false, clicks: 1 }]);
        assert_eq!(m.change(pad(A), t + Duration::from_millis(100)), vec![Out::Press { right: false, clicks: 2 }]);
    }

    #[test]
    fn the_left_stick_moves_the_pointer_and_stays_in_the_window() {
        let mut m = Mapper { at: [50., 50.], ..Mapper::default() };
        let t = Instant::now();
        m.change(Pad { left: [1., 0.], ..Pad::default() }, t);
        assert!(m.moving());
        assert_eq!(m.frame(Duration::from_millis(16), t, [100., 100.]), vec![Out::Move]);
        assert!(m.at[0] > 60. && m.at[1] == 50.);
        for _ in 0..20 {
            m.frame(Duration::from_millis(16), t, [100., 100.]);
        }
        assert_eq!(m.at, [99., 50.]);
    }

    #[test]
    fn the_right_stick_scrolls_as_one_gesture() {
        let mut m = Mapper::default();
        let t = Instant::now();
        let dt = Duration::from_millis(10);
        m.change(Pad { right: [0., 1.], ..Pad::default() }, t);
        let Out::Scroll { dy, phase, .. } = m.frame(dt, t, [100., 100.])[0] else { panic!() };
        // Stick down brings up what is below.
        assert!(dy < 0. && phase == Phase::Started);
        assert!(matches!(m.frame(dt, t, [100., 100.])[0], Out::Scroll { phase: Phase::Moved, .. }));
        m.change(Pad::default(), t);
        assert_eq!(m.frame(dt, t, [100., 100.]), vec![Out::Scroll { dx: 0., dy: 0., phase: Phase::Ended }]);
        assert!(!m.moving());
    }

    #[test]
    fn a_held_arrow_repeats() {
        let mut m = Mapper::default();
        let t = Instant::now();
        assert_eq!(m.change(pad(DOWN), t), vec![Out::Key("down")]);
        assert_eq!(m.frame(Duration::ZERO, t + Duration::from_millis(200), [1., 1.]), vec![]);
        assert_eq!(m.frame(Duration::ZERO, t + REPEAT_AFTER, [1., 1.]), vec![Out::Key("down")]);
        m.change(pad(0), t);
        assert!(!m.moving());
    }

    #[test]
    fn what_is_held_as_focus_changes_does_not_click() {
        let mut m = Mapper::default();
        let t = Instant::now();
        m.change(pad(A), t);
        assert_eq!(m.adopt(pad(0)), vec![Out::Release { right: false, clicks: 1 }]);
        assert_eq!(m.adopt(pad(A | B)), vec![]);
        assert_eq!(m.change(pad(A | B), t), vec![]);
    }

    #[test]
    fn a_pair_keeps_its_halves_quiet_and_a_half_alone_acts_on_release() {
        let mut m = Mapper::default();
        let t = Instant::now();
        assert_eq!(m.change(pad(VIEW), t), vec![]);
        assert_eq!(m.change(pad(VIEW | START), t), vec![]);
        assert_eq!(m.change(pad(START), t), vec![]);
        assert_eq!(m.change(pad(0), t), vec![]);
        assert_eq!(m.change(pad(START), t), vec![]);
        assert_eq!(m.change(pad(0), t), vec![Out::Shortcut(Shortcut::Switcher)]);
    }

    #[test]
    fn a_capture_pair_leaves_its_bumper_quick_and_spends_both() {
        let mut m = Mapper::default();
        m.binds.fit(&Pad { kind: Kind::Xbox, ..Pad::default() });
        let t = Instant::now();
        assert_eq!(m.change(pad(RB), t), vec![Out::Shortcut(Shortcut::Next)]);
        assert_eq!(m.change(pad(0), t), vec![]);
        assert_eq!(m.change(pad(VIEW), t), vec![]);
        assert_eq!(m.change(pad(VIEW | RB), t), vec![]);
        assert_eq!(m.change(pad(0), t), vec![]);
    }

    #[test]
    fn the_menu_button_holds_the_right_click_and_a_rebound_one_moves_it() {
        let mut m = Mapper::default();
        let t = Instant::now();
        assert_eq!(m.change(pad(X), t), vec![Out::Press { right: true, clicks: 1 }]);
        assert_eq!(m.change(pad(0), t), vec![Out::Release { right: true, clicks: 1 }]);
        m.binds.set(PadAction::Menu, R3);
        assert_eq!(m.change(pad(X), t), vec![]);
        assert_eq!(m.change(pad(X | R3), t), vec![Out::Press { right: true, clicks: 1 }]);
    }

    #[test]
    fn a_resting_stick_reads_as_still() {
        assert_eq!(stick(0.1, -0.1), [0., 0.]);
        assert_eq!(stick(1., 0.), [1., 0.]);
        assert_eq!(trigger(0.05), 0.);
    }
}

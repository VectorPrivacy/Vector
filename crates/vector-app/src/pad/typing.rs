//! The controller while the on-screen keyboard is open: a thumb aims in each half and its
//! trigger presses. The pointer rests until the keyboard closes.

use std::time::Duration;

use gpui::{App, Window};
use web_time::Instant;

use super::*;
use crate::keyboard::{self, Dir, Src};

const REPEAT_AFTER: Duration = Duration::from_millis(320);
const REPEAT_EVERY: Duration = Duration::from_millis(85);

#[derive(Default, Clone, Copy)]
pub struct Typing {
    pad: Pad,
    /// Triggers held far enough to count.
    pulled: [bool; 2],
    /// Triggers touched at all.
    squeezed: [bool; 2],
    repeat: Option<(u32, Instant)>,
    /// Held as the keyboard opened: nothing until let go.
    stale: u32,
    /// View went down alone. By itself it is Enter once let go: until then it may be half of a pair.
    view: bool,
    /// A stick is choosing from a held key, on the clock.
    steering: bool,
}

const BUTTONS: [(u32, Src); 7] = [
    (LB, Src::Back),
    (X, Src::Back),
    (RB, Src::Space),
    (Y, Src::Space),
    (L3, Src::Shift),
    (R3, Src::Symbols),
    (B, Src::Hide),
];
const DIRS: [(u32, Dir); 4] = [(UP, Dir::Up), (DOWN, Dir::Down), (LEFT, Dir::Left), (RIGHT, Dir::Right)];

/// The tilt before its dead zone was taken out: a direction is a place here, not a speed.
fn whole(s: [f32; 2]) -> [f32; 2] {
    let len = s[0].hypot(s[1]);
    if len == 0. {
        return s;
    }
    let k = (DEAD + (1. - DEAD) * len) / len;
    [s[0] * k, s[1] * k]
}

/// The D-pad moves over an open emoji panel, else over the keys.
fn step(dir: Dir, window: &mut Window, cx: &mut App) {
    match crate::picker::open_panel(window, cx).filter(|_| !keyboard::steered(cx)) {
        Some(panel) => {
            keyboard::rest(window, cx);
            panel.update(cx, |p, cx| p.ring_step(dir, cx));
        }
        None => keyboard::step(dir, window, cx),
    }
}

impl Typing {
    pub fn begin(pad: Pad) -> Self {
        Typing { pad: Pad { left: [0.; 2], right: [0.; 2], ..pad }, pulled: [pad.lt > 0.25, pad.rt > 0.25], squeezed: [pad.lt > 0.08, pad.rt > 0.08], stale: pad.buttons, ..Default::default() }
    }

    /// Whether time alone changes something.
    pub fn moving(&self) -> bool {
        self.steering || self.repeat.is_some()
    }

    pub fn change(&mut self, pad: Pad, window: &mut Window, cx: &mut App) {
        let was = std::mem::replace(&mut self.pad, pad);
        for (hand, (from, to)) in [(was.left, pad.left), (was.right, pad.right)].into_iter().enumerate() {
            if from != to {
                self.stick(hand, to, window, cx);
            }
        }
        for (hand, v) in [pad.lt, pad.rt].into_iter().enumerate() {
            let touched = v > if self.squeezed[hand] { 0.05 } else { 0.08 };
            if std::mem::replace(&mut self.squeezed[hand], touched) != touched {
                keyboard::squeeze(hand, touched, window, cx);
            }
            let now = v > if self.pulled[hand] { 0.25 } else { 0.4 };
            if std::mem::replace(&mut self.pulled[hand], now) != now {
                if now {
                    keyboard::press_aimed(hand, window, cx);
                } else {
                    keyboard::release(if hand == 0 { Src::Left } else { Src::Right }, window, cx);
                }
            }
        }
        let down = pad.buttons & !was.buttons;
        let up = was.buttons & !pad.buttons;
        let paired = pad.buttons & VIEW != 0;
        let panel = crate::picker::open_panel(window, cx);
        if down != 0 {
            self.view = pad.buttons == VIEW;
        }
        if up & VIEW & !self.stale != 0 && std::mem::take(&mut self.view) {
            keyboard::press_button(Src::Enter, window, cx);
            keyboard::release(Src::Enter, window, cx);
        }
        for (bit, src) in BUTTONS {
            if down & bit != 0 && !paired {
                match &panel {
                    Some(panel) if src == Src::Hide => panel.update(cx, |p, cx| p.ring_back(cx)),
                    _ => keyboard::press_button(src, window, cx),
                }
            }
            if up & bit & !self.stale != 0 {
                keyboard::release(src, window, cx);
            }
        }
        if down & A != 0 && !paired {
            match &panel {
                Some(panel) => panel.update(cx, |p, cx| p.ring_press(cx)),
                None => keyboard::press_ring(window, cx),
            }
        }
        if up & A & !self.stale != 0 {
            keyboard::release_ring(window, cx);
        }
        for (bit, dir) in DIRS {
            if down & bit != 0 {
                step(dir, window, cx);
                self.repeat = Some((bit, Instant::now() + REPEAT_AFTER));
            }
            if up & bit != 0 && self.repeat.is_some_and(|r| r.0 == bit) {
                self.repeat = None;
            }
        }
        self.stale &= pad.buttons;
        self.steering = keyboard::steered(cx) && [pad.left, pad.right] != [[0.; 2]; 2];
    }

    fn stick(&mut self, hand: usize, to: [f32; 2], window: &mut Window, cx: &mut App) {
        let [x, y] = whole(to);
        keyboard::stick(hand, x, y, window, cx);
    }

    /// One frame of a held D-pad, or of a stick choosing.
    pub fn frame(&mut self, window: &mut Window, cx: &mut App) {
        if keyboard::steered(cx) {
            self.stick(0, self.pad.left, window, cx);
            self.stick(1, self.pad.right, window, cx);
        }
        self.steering = keyboard::steered(cx) && [self.pad.left, self.pad.right] != [[0.; 2]; 2];
        let now = Instant::now();
        if let Some((bit, at)) = self.repeat.filter(|r| r.1 <= now) {
            if let Some((_, dir)) = DIRS.into_iter().find(|d| d.0 == bit) {
                step(dir, window, cx);
            }
            self.repeat = Some((bit, (at + REPEAT_EVERY).max(now)));
        }
    }
}

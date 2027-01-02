//! A game controller drives Vector: the left stick moves a pointer, the right one scrolls
//! whatever is under it, and the buttons click. Controllers are only read, never grabbed, and
//! their input is ignored unless the window is focused, so games keep them.

mod binds;
#[cfg(any(target_os = "linux", windows, target_os = "macos"))]
mod figure;
mod panel;
mod pointer;
#[cfg(any(target_os = "linux", windows, target_os = "macos"))]
mod sculpt;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod source;
#[cfg(windows)]
#[path = "windows.rs"]
mod source;
#[cfg(target_os = "macos")]
#[path = "mac.rs"]
mod source;
#[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
#[path = "none.rs"]
mod source;

mod mapper;
mod shutter;
mod typing;

#[cfg(feature = "devctl")]
pub use pointer::inject;
pub use binds::{Binds, PadAction, button_ink, button_name, kept_buttons, matching, trigger_name};
pub use panel::{badge, capture_cap, name, named, panel, sheet};
pub use pointer::{connected, cursor, in_use, overlays_changed, press_shortcut, start, summon_hint, warp};

/// Whether this platform's controllers can be read.
pub const SUPPORTED: bool = cfg!(any(target_os = "linux", windows, target_os = "macos"));

pub const A: u32 = 1 << 0;
pub const B: u32 = 1 << 1;
pub const X: u32 = 1 << 2;
pub const Y: u32 = 1 << 3;
pub const LB: u32 = 1 << 4;
pub const RB: u32 = 1 << 5;
pub const VIEW: u32 = 1 << 6;
pub const START: u32 = 1 << 7;
pub const UP: u32 = 1 << 8;
pub const DOWN: u32 = 1 << 9;
pub const LEFT: u32 = 1 << 10;
pub const RIGHT: u32 = 1 << 11;
pub const L3: u32 = 1 << 12;
pub const R3: u32 = 1 << 13;
/// The button made for captures: Xbox's Share, Nintendo's Capture. 14 and 15 are the drawing's.
pub const SHARE: u32 = 1 << 16;

/// Whose names the buttons go by; `None` while no controller is connected.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
#[cfg_attr(windows, allow(dead_code))]
pub enum Kind {
    #[default]
    None,
    Xbox,
    PlayStation,
    Nintendo,
    Deck,
}

/// What every connected controller holds, merged: Steam shows one pad as two devices.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Pad {
    pub buttons: u32,
    /// Sticks past their dead zone, -1..1, right and down positive.
    pub left: [f32; 2],
    pub right: [f32; 2],
    /// Triggers, 0..1.
    pub lt: f32,
    pub rt: f32,
    pub kind: Kind,
    /// Whether there is a [`SHARE`] button to read.
    pub share: bool,
}

const DEAD: f32 = 0.18;

impl Pad {
    /// Whether anything is held or tilted.
    pub fn active(&self) -> bool {
        Pad { kind: Kind::None, share: false, ..*self } != Pad::default()
    }

    /// Whether a button, stick or trigger moved: plugging one in isn't input.
    pub fn used_since(&self, was: &Pad) -> bool {
        (self.buttons, self.left, self.right, self.lt, self.rt) != (was.buttons, was.left, was.right, was.lt, was.rt)
    }

    pub fn merge(&mut self, other: &Pad) {
        if self.kind == Kind::None {
            self.kind = other.kind;
        }
        self.buttons |= other.buttons;
        self.share |= other.share;
        for (a, b) in [(&mut self.left, other.left), (&mut self.right, other.right)] {
            if b[0].hypot(b[1]) > a[0].hypot(a[1]) {
                *a = b;
            }
        }
        self.lt = self.lt.max(other.lt);
        self.rt = self.rt.max(other.rt);
    }
}

/// A round dead zone, rescaled so travel starts from zero at its edge. Quantised, so a resting
/// stick's noise reports no change.
pub fn stick(x: f32, y: f32) -> [f32; 2] {
    let len = x.hypot(y);
    if len <= DEAD {
        return [0., 0.];
    }
    let k = ((len - DEAD) / (1. - DEAD)).min(1.) / len;
    [(x * k * 64.).round() / 64., (y * k * 64.).round() / 64.]
}

pub fn trigger(v: f32) -> f32 {
    if v <= 0.1 { 0. } else { (v.min(1.) * 16.).round() / 16. }
}

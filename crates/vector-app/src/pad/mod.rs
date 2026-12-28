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

#[cfg(feature = "devctl")]
pub use pointer::drive as inject;
pub use binds::{Binds, PadAction, matching, summon_buttons};
pub use panel::{badge, name, named, panel, sheet};
pub use pointer::{cursor, in_use, overlays_changed, start, summon_hint};

/// Whether this platform's controllers can be read.
pub const SUPPORTED: bool = cfg!(any(target_os = "linux", windows, target_os = "macos"));

pub const A: u16 = 1 << 0;
pub const B: u16 = 1 << 1;
pub const X: u16 = 1 << 2;
pub const Y: u16 = 1 << 3;
pub const LB: u16 = 1 << 4;
pub const RB: u16 = 1 << 5;
pub const VIEW: u16 = 1 << 6;
pub const START: u16 = 1 << 7;
pub const UP: u16 = 1 << 8;
pub const DOWN: u16 = 1 << 9;
pub const LEFT: u16 = 1 << 10;
pub const RIGHT: u16 = 1 << 11;
pub const L3: u16 = 1 << 12;
pub const R3: u16 = 1 << 13;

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
    pub buttons: u16,
    /// Sticks past their dead zone, -1..1, right and down positive.
    pub left: [f32; 2],
    pub right: [f32; 2],
    /// Triggers, 0..1.
    pub lt: f32,
    pub rt: f32,
    pub kind: Kind,
}

const DEAD: f32 = 0.18;

impl Pad {
    /// Whether anything is held or tilted.
    pub fn active(&self) -> bool {
        Pad { kind: Kind::None, ..*self } != Pad::default()
    }

    pub fn merge(&mut self, other: &Pad) {
        if self.kind == Kind::None {
            self.kind = other.kind;
        }
        self.buttons |= other.buttons;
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

//! Controllers over XInput, which reports no events: polled quickly while one is in use, slowly
//! while none is moving or plugged in.

use std::time::Duration;

use tokio::sync::mpsc::UnboundedSender;
use windows::Win32::UI::Input::XboxController::{XINPUT_GAMEPAD, XINPUT_STATE, XInputGetState};

use super::*;

const BUTTONS: [(u16, u32); 14] = [
    (0x1000, A),
    (0x2000, B),
    (0x4000, X),
    (0x8000, Y),
    (0x0100, LB),
    (0x0200, RB),
    (0x0020, VIEW),
    (0x0010, START),
    (0x0001, UP),
    (0x0002, DOWN),
    (0x0004, LEFT),
    (0x0008, RIGHT),
    (0x0040, L3),
    (0x0080, R3),
];

fn read(g: &XINPUT_GAMEPAD) -> Pad {
    let axis = |v: i16| (f32::from(v) / 32767.).max(-1.);
    let held = g.wButtons.0;
    Pad {
        buttons: BUTTONS.iter().filter(|b| held & b.0 != 0).fold(0, |all, b| all | b.1),
        // XInput's sticks are positive upwards.
        left: stick(axis(g.sThumbLX), -axis(g.sThumbLY)),
        right: stick(axis(g.sThumbRX), -axis(g.sThumbRY)),
        lt: trigger(f32::from(g.bLeftTrigger) / 255.),
        rt: trigger(f32::from(g.bRightTrigger) / 255.),
        kind: Kind::Xbox,
        // XInput doesn't tell of the Share button.
        share: false,
    }
}

/// XInput has no way to keep a controller from a game.
pub fn grab(_: bool) {}

pub fn share(_: bool) {}

pub fn start(tx: UnboundedSender<Pad>) {
    std::thread::Builder::new().name("gamepads".into()).spawn(move || run(tx)).ok();
}

fn run(tx: UnboundedSender<Pad>) {
    let mut last = Pad::default();
    let mut plugged = [false; 4];
    let mut idle = 0u32;
    let mut round = 0u32;
    loop {
        let mut pad = Pad::default();
        for (slot, plugged) in plugged.iter_mut().enumerate() {
            // Asking after an empty slot is slow, so those are only looked at now and then.
            if !*plugged && round != 0 {
                continue;
            }
            let mut state = XINPUT_STATE::default();
            // SAFETY: `state` outlives the call.
            *plugged = unsafe { XInputGetState(slot as u32, &mut state) } == 0;
            if *plugged {
                pad.merge(&read(&state.Gamepad));
            }
        }
        if pad != last {
            last = pad;
            idle = 0;
            if tx.send(pad).is_err() {
                return;
            }
        }
        idle = idle.saturating_add(1);
        let wait = if !plugged.contains(&true) {
            round = 0;
            Duration::from_secs(2)
        } else {
            // Ten seconds still: a slower beat is soon enough to notice a press.
            let quick = idle < 1250 || pad.active();
            round = (round + 1) % if quick { 250 } else { 60 };
            Duration::from_millis(if quick { 8 } else { 33 })
        };
        std::thread::sleep(wait);
    }
}

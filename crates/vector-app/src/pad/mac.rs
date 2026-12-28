//! Controllers through GameController.framework, asked to report while a game is in front too.
//! Polled: quickly while one is in use, slowly while none is moving or connected.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2::msg_send;
use tokio::sync::mpsc::UnboundedSender;

use super::*;

#[link(name = "GameController", kind = "framework")]
unsafe extern "C" {}

/// An object property that may be nil.
fn get(of: &AnyObject, sel: objc2::runtime::Sel) -> Option<Retained<AnyObject>> {
    // SAFETY: every selector passed here is a documented property returning an object.
    unsafe {
        let responds: Bool = msg_send![of, respondsToSelector: sel];
        if !responds.as_bool() {
            return None;
        }
        msg_send![of, performSelector: sel]
    }
}

fn value(input: &AnyObject) -> f32 {
    // SAFETY: called on button and axis inputs, which report a float `value`.
    unsafe { msg_send![input, value] }
}

/// Whether captures want the Share button, which macOS keeps for its own until told otherwise.
static SHARED: AtomicBool = AtomicBool::new(true);

pub fn share(on: bool) {
    SHARED.store(on, Ordering::Relaxed);
}

/// The Share button: an Xbox controller names its own, others list theirs by name.
fn share_button(controller: &AnyObject, gamepad: &AnyObject) -> Option<Retained<AnyObject>> {
    if let Some(button) = get(gamepad, objc2::sel!(buttonShare)) {
        return Some(button);
    }
    let buttons = get(&*get(controller, objc2::sel!(physicalInputProfile))?, objc2::sel!(buttons))?;
    // SAFETY: a dictionary of buttons keyed by name, and `stringWithUTF8String:` copies the literal.
    unsafe {
        let name: Option<Retained<AnyObject>> = msg_send![objc2::class!(NSString), stringWithUTF8String: c"Button Share".as_ptr()]; // i18n-exempt: Apple's name for it
        msg_send![&*buttons, objectForKey: &*name?]
    }
}

/// Takes the capture button from macOS, or hands it back.
fn claim(controller: &AnyObject, on: bool) {
    let Some(gamepad) = get(controller, objc2::sel!(extendedGamepad)) else { return };
    let create = (kind_of(controller) == Kind::PlayStation).then(|| get(&gamepad, objc2::sel!(buttonOptions))).flatten();
    for button in share_button(controller, &gamepad).into_iter().chain(create) {
        // GCSystemGestureStateDisabled, or Enabled as it comes.
        let state: isize = if on { 2 } else { 0 };
        // SAFETY: a documented property of every controller element since macOS 11.
        unsafe { msg_send![&*button, setPreferredSystemGestureState: state] }
    }
}

fn read(controller: &AnyObject, gamepad: &AnyObject) -> Pad {
    let kind = kind_of(controller);
    let share = share_button(controller, gamepad);
    let of = |sel| get(gamepad, sel).map_or(0., |i| value(&i));
    let axes = |sel| {
        get(gamepad, sel).map_or([0.; 2], |s| {
            let at = |sel| get(&s, sel).map_or(0., |i| value(&i));
            // Positive upwards here.
            stick(at(objc2::sel!(xAxis)), -at(objc2::sel!(yAxis)))
        })
    };
    let mut buttons = 0;
    let mut add = |on: bool, bit: u32| {
        if on {
            buttons |= bit;
        }
    };
    let down = |v: f32| v > 0.5;
    add(down(of(objc2::sel!(buttonA))), A);
    add(down(of(objc2::sel!(buttonB))), B);
    add(down(of(objc2::sel!(buttonX))), X);
    add(down(of(objc2::sel!(buttonY))), Y);
    add(down(of(objc2::sel!(leftShoulder))), LB);
    add(down(of(objc2::sel!(rightShoulder))), RB);
    add(down(of(objc2::sel!(buttonOptions))), VIEW);
    add(down(of(objc2::sel!(buttonMenu))), START);
    add(down(of(objc2::sel!(leftThumbstickButton))), L3);
    add(down(of(objc2::sel!(rightThumbstickButton))), R3);
    add(share.as_ref().is_some_and(|b| down(value(b))), SHARE);
    if let Some(d) = get(gamepad, objc2::sel!(dpad)) {
        for (sel, bit) in [(objc2::sel!(up), UP), (objc2::sel!(down), DOWN), (objc2::sel!(left), LEFT), (objc2::sel!(right), RIGHT)] {
            add(get(&d, sel).is_some_and(|i| down(value(&i))), bit);
        }
    }
    Pad {
        buttons,
        left: axes(objc2::sel!(leftThumbstick)),
        right: axes(objc2::sel!(rightThumbstick)),
        lt: trigger(of(objc2::sel!(leftTrigger))),
        rt: trigger(of(objc2::sel!(rightTrigger))),
        kind,
        share: share.is_some(),
    }
}

fn kind_of(controller: &AnyObject) -> Kind {
    let Some(name) = get(controller, objc2::sel!(productCategory)) else { return Kind::Xbox };
    // SAFETY: an NSString's UTF-8 lives as long as it does.
    let name = unsafe {
        let s: *const std::ffi::c_char = msg_send![&*name, UTF8String];
        if s.is_null() { return Kind::Xbox }
        std::ffi::CStr::from_ptr(s).to_string_lossy()
    };
    // i18n-exempt: product names
    if name.contains("Dual") { Kind::PlayStation } else if name.contains("Switch") { Kind::Nintendo } else { Kind::Xbox }
}

/// Every connected controller merged, and whether there is one.
fn poll(class: &AnyClass, claimed: &mut Vec<(usize, bool)>) -> (Pad, bool) {
    autoreleasepool(|_| {
        let mut pad = Pad::default();
        // SAFETY: `+[GCController controllers]` returns an array.
        let all: Option<Retained<AnyObject>> = unsafe { msg_send![class, controllers] };
        let Some(all) = all else { return (pad, false) };
        // SAFETY: NSArray's own methods, indexed within its count.
        let count: usize = unsafe { msg_send![&*all, count] };
        let shared = SHARED.load(Ordering::Relaxed);
        let mut now = Vec::with_capacity(count);
        for i in 0..count {
            let one: Retained<AnyObject> = unsafe { msg_send![&*all, objectAtIndex: i] };
            let is = (Retained::as_ptr(&one) as usize, shared);
            if !claimed.contains(&is) {
                claim(&one, shared);
            }
            now.push(is);
            if let Some(gamepad) = get(&one, objc2::sel!(extendedGamepad)) {
                pad.merge(&read(&one, &gamepad));
            }
        }
        *claimed = now;
        (pad, count > 0)
    })
}

/// GameController has no way to keep a controller from a game.
pub fn grab(_: bool) {}

pub fn start(tx: UnboundedSender<Pad>) {
    let Some(class) = AnyClass::get(c"GCController") else { return }; // i18n-exempt: a class name
    // The Overlay's buttons are pressed while a game is in front. Off by default since 11.3.
    // SAFETY: a documented class property.
    unsafe { let _: () = msg_send![class, setShouldMonitorBackgroundEvents: true]; }
    std::thread::Builder::new()
        .name("gamepads".into())
        .spawn(move || {
            let mut last = Pad::default();
            let mut idle = 0u32;
            let mut claimed = Vec::new();
            loop {
                let (pad, connected) = poll(class, &mut claimed);
                if pad != last {
                    last = pad;
                    idle = 0;
                    if tx.send(pad).is_err() {
                        return;
                    }
                }
                idle = idle.saturating_add(1);
                std::thread::sleep(if !connected {
                    Duration::from_secs(2)
                } else if idle < 1250 || pad.active() {
                    Duration::from_millis(8)
                } else {
                    Duration::from_millis(33)
                });
            }
        })
        .ok();
}

//! What this device plays with: touch, a keyboard and mouse, a controller.

use crate::nexus::Device;

/// `pad` is whether the app's own controller source has one.
pub fn device(pad: bool) -> Device {
    let found = platform();
    Device { pad: pad || found.pad, ..found }
}

/// A handheld's controls are built in, however its system presents them to Vector.
#[cfg(any(target_os = "linux", windows))]
fn handheld() -> bool {
    static HANDHELD: std::sync::LazyLock<bool> = std::sync::LazyLock::new(crate::handheld::this_device);
    *HANDHELD
}

#[cfg(target_os = "linux")]
fn platform() -> Device {
    static TOUCH: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        std::fs::read_dir("/sys/class/input").is_ok_and(|all| {
            all.flatten().any(|e| {
                let read = |name: &str| std::fs::read_to_string(e.path().join(name)).unwrap_or_default();
                is_touchscreen(&read("properties"), &read("capabilities/abs"))
            })
        })
    });
    Device { touch: *TOUCH, keys: true, pad: handheld() }
}

/// sysfs bitmaps are hex words of a `long` each, highest first. A screen is a direct device with
/// multitouch positions; a touchpad is not direct.
#[cfg(any(target_os = "linux", test))]
fn is_touchscreen(properties: &str, abs: &str) -> bool {
    const INPUT_PROP_DIRECT: u32 = 1;
    const ABS_MT_POSITION_X: u32 = 0x35;
    let bit = |map: &str, n: u32| {
        map.split_whitespace()
            .rev()
            .nth((n / usize::BITS) as usize)
            .and_then(|w| usize::from_str_radix(w, 16).ok())
            .is_some_and(|w| w >> (n % usize::BITS) & 1 != 0)
    };
    bit(properties, INPUT_PROP_DIRECT) && bit(abs, ABS_MT_POSITION_X)
}

#[cfg(windows)]
fn platform() -> Device {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_MAXIMUMTOUCHES};
    // SAFETY: a plain query.
    let touch = unsafe { GetSystemMetrics(SM_MAXIMUMTOUCHES) } > 0;
    Device { touch, keys: true, pad: handheld() }
}

/// Asked again only after a moment: every redraw of the App Store comes here.
#[cfg(target_os = "android")]
fn platform() -> Device {
    use std::cell::Cell;
    use std::time::{Duration, Instant};
    thread_local!(static LAST: Cell<Option<(Instant, Device)>> = const { Cell::new(None) });
    if let Some((at, device)) = LAST.get()
        && at.elapsed() < Duration::from_secs(2)
    {
        return device;
    }
    let (keys, pad) = crate::android::input_devices();
    let device = Device { touch: true, keys, pad };
    LAST.set(Some((Instant::now(), device)));
    device
}

/// A browser shows a controller only once one of its buttons has been pressed on the page.
#[cfg(target_family = "wasm")]
fn platform() -> Device {
    let Some(window) = web_sys::window() else { return Device { touch: false, keys: true, pad: false } };
    let matches = |query: &str| window.match_media(query).ok().flatten().is_some_and(|m| m.matches());
    let navigator = window.navigator();
    Device {
        touch: matches("(any-pointer: coarse)") || navigator.max_touch_points() > 0, // i18n-exempt: a CSS media query
        keys: matches("(any-pointer: fine)"), // i18n-exempt: a CSS media query
        pad: navigator.get_gamepads().is_ok_and(|pads| pads.iter().any(|p| !p.is_null())),
    }
}

#[cfg(not(any(target_os = "linux", windows, target_os = "android", target_family = "wasm")))]
fn platform() -> Device {
    Device { touch: false, keys: true, pad: false }
}

#[cfg(test)]
mod tests {
    use super::is_touchscreen;

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn a_touchscreen_is_told_from_a_touchpad_and_a_controller() {
        // A touchscreen, a touchpad and a controller.
        assert!(is_touchscreen("2\n", "273800000000003\n"));
        assert!(!is_touchscreen("5\n", "2e0800000000003\n"));
        assert!(!is_touchscreen("0\n", "3003f\n"));
        assert!(!is_touchscreen("", ""));
    }
}

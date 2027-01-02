//! Android test builds: how frames reach the screen, switchable from Settings › Performance
//! without `setprop`. The swap chain (wgpu's GL blits every frame into the window) is the
//! default; hardware buffers hand frames to SurfaceFlinger directly and redraw only what
//! changed. A first switch holds for one launch only, so a driver that shows nothing is undone
//! by reopening the app; Keep makes it stick.

use std::sync::atomic::{AtomicU8, Ordering};

use gpui::SharedString;

use crate::t;

const SWAP: u8 = 0;
const TRIAL: u8 = 1;
const KEPT: u8 = 2;

/// This launch's way.
static NOW: AtomicU8 = AtomicU8::new(SWAP);
/// What the next launch will do, as last written.
static NEXT: AtomicU8 = AtomicU8::new(SWAP);

fn path() -> std::path::PathBuf {
    crate::backend::default_data_dir().join("gpu-handoff")
}

fn write(next: u8) {
    let r = match next {
        TRIAL => std::fs::write(path(), "trial"),
        KEPT => std::fs::write(path(), "keep"),
        _ => std::fs::remove_file(path()).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) }),
    };
    if let Err(e) = r {
        log::warn!("gpu hand-off choice not saved: {e}");
    }
    NEXT.store(next, Ordering::Relaxed);
}

/// Before the first window: this launch's way, a trial used up as it starts.
pub(crate) fn apply_at_launch() {
    if !cfg!(all(target_os = "android", feature = "test-build")) {
        return;
    }
    let now = match std::fs::read_to_string(path()).as_deref().map(str::trim) {
        Ok("trial") => {
            write(SWAP);
            TRIAL
        }
        Ok("keep") => {
            NEXT.store(KEPT, Ordering::Relaxed);
            KEPT
        }
        _ => SWAP,
    };
    NOW.store(now, Ordering::Relaxed);
    let steady = steady_path().exists();
    // For measuring: `setprop debug.vector.steady 1` or `0` decides over the switch.
    #[cfg(target_os = "android")]
    let steady = match crate::android::prop(c"debug.vector.steady").as_str() {
        "1" => true,
        "0" => false,
        _ => steady,
    };
    set_steady(steady);
    #[cfg(target_os = "android")]
    if now != SWAP {
        gpui_wgpu::set_android_property_default("debug.vector.ahb", "1");
        gpui_wgpu::set_android_property_default("debug.vector.damage", "1");
    }
    log::info!("gpu hand-off: {}", describe());
}

/// For the report's header.
pub(crate) fn describe() -> &'static str {
    #[cfg(target_os = "android")]
    if NOW.load(Ordering::Relaxed) != SWAP && !gpui_wgpu::hardware_buffers::enabled() {
        return "swap chain (hardware buffers asked for, but this GPU's EGL can't draw into them)"; // i18n-exempt: diagnostic report
    }
    match NOW.load(Ordering::Relaxed) {
        TRIAL => "hardware buffers, partial redraw (trial launch)", // i18n-exempt: diagnostic report
        KEPT => "hardware buffers, partial redraw",                 // i18n-exempt: diagnostic report
        _ => swap_or_default(),
    }
}

/// Unasked, some GPUs still get hardware buffers (`hardware_buffers::check_gl`).
fn swap_or_default() -> &'static str {
    #[cfg(target_os = "android")]
    if gpui_wgpu::hardware_buffers::enabled() {
        return match gpui_wgpu::hardware_buffers::android_property(c"debug.vector.damage").as_str() {
            "1" => "hardware buffers, partial redraw (this GPU's default)", // i18n-exempt: diagnostic report
            _ => "hardware buffers (this GPU's default)",                   // i18n-exempt: diagnostic report
        };
    }
    "swap chain" // i18n-exempt: diagnostic report
}

/// The Performance row's button.
pub(crate) fn label() -> SharedString {
    match (NOW.load(Ordering::Relaxed), NEXT.load(Ordering::Relaxed)) {
        (_, KEPT) => t::settings_perf_handoff_drop(),
        (TRIAL, _) => t::settings_perf_handoff_keep(),
        (_, TRIAL) => t::settings_perf_handoff_cancel(),
        _ => t::settings_perf_handoff_try(),
    }
}

/// The button pressed: the next launch's way changes; the toast says what happens.
pub(crate) fn step() -> SharedString {
    match (NOW.load(Ordering::Relaxed), NEXT.load(Ordering::Relaxed)) {
        (_, KEPT) => {
            write(SWAP);
            t::settings_perf_handoff_restart()
        }
        (TRIAL, _) => {
            write(KEPT);
            t::settings_perf_handoff_kept()
        }
        (_, TRIAL) => {
            write(SWAP);
            t::settings_perf_handoff_cancelled()
        }
        _ => {
            write(TRIAL);
            t::settings_perf_handoff_trial()
        }
    }
}

/// Test builds: an even 30 frames a second while motion can't hold 60 (`gpui_android::pace`).
static STEADY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn steady_path() -> std::path::PathBuf {
    crate::backend::default_data_dir().join("steady-pace")
}

fn set_steady(on: bool) {
    STEADY.store(on, Ordering::Relaxed);
    #[cfg(target_os = "android")]
    gpui_platform::set_steady_pace(on);
}

pub(crate) fn steady_label() -> SharedString {
    if STEADY.load(Ordering::Relaxed) {
        "Steady Pace: On".into() // i18n-exempt: test-build switch
    } else {
        "Steady Pace: Off".into() // i18n-exempt: test-build switch
    }
}

pub(crate) fn step_steady() {
    let on = !STEADY.load(Ordering::Relaxed);
    let r = if on { std::fs::write(steady_path(), "") } else { std::fs::remove_file(steady_path()) };
    if let Err(e) = r {
        log::warn!("steady pace not saved: {e}");
    }
    set_steady(on);
}

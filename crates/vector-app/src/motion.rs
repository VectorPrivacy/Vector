//! Reduced motion, and which animated pictures play by themselves. Device settings: a phone and
//! a desktop rarely want the same.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};

use gpui::App;

use crate::backend::device;

pub const REDUCE_KEY: &str = "reduce_motion";
pub const GIFS_KEY: &str = "autoplay_gifs";
pub const EMOJI_KEY: &str = "autoplay_emoji";

/// How the Reduce Motion choice is stored: follow the system, or forced either way.
const SYSTEM: u8 = 0;
const ON: u8 = 1;
const OFF: u8 = 2;

static CHOICE: AtomicU8 = AtomicU8::new(SYSTEM);
static SYSTEM_WANTS: AtomicBool = AtomicBool::new(false);
static GIFS: AtomicBool = AtomicBool::new(true);
static EMOJI: AtomicBool = AtomicBool::new(true);

pub fn choice_value() -> &'static str {
    match CHOICE.load(Relaxed) {
        ON => "on",
        OFF => "off",
        _ => "system",
    }
}

pub fn reduced() -> bool {
    match CHOICE.load(Relaxed) {
        ON => true,
        OFF => false,
        _ => SYSTEM_WANTS.load(Relaxed),
    }
}

/// Pictures and clips animate on their own: switched on, and motion not reduced.
pub fn gifs() -> bool {
    GIFS.load(Relaxed) && !reduced()
}

pub fn emoji() -> bool {
    EMOJI.load(Relaxed) && !reduced()
}

/// What `gifs()` and `emoji()` answered, to tell a change that needs pictures decoded again.
pub fn plays() -> (bool, bool) {
    (gifs(), emoji())
}

fn flag(key: &str) -> bool {
    device::get(key).is_none_or(|v| v == "true")
}

/// Reads the stored choices and the system's preference, and tells GPUI.
pub fn init(cx: &mut App) {
    CHOICE.store(parse(device::get(REDUCE_KEY).as_deref()), Relaxed);
    GIFS.store(flag(GIFS_KEY), Relaxed);
    EMOJI.store(flag(EMOJI_KEY), Relaxed);
    SYSTEM_WANTS.store(system_reduces(), Relaxed);
    apply(cx);
}

fn parse(v: Option<&str>) -> u8 {
    match v {
        Some("on") => ON,
        Some("off") => OFF,
        _ => SYSTEM,
    }
}

pub fn set_choice(value: &str, cx: &mut App) {
    device::set(REDUCE_KEY, value);
    CHOICE.store(parse(Some(value)), Relaxed);
    apply(cx);
}

/// A switch on the Accessibility page; false for a key that isn't one of ours.
pub fn set_flag(key: &str, on: bool) -> bool {
    let cell = match key {
        GIFS_KEY => &GIFS,
        EMOJI_KEY => &EMOJI,
        _ => return false,
    };
    cell.store(on, Relaxed);
    true
}

/// The system's preference read again (it changes under a running app, and reading it can
/// spawn a process, so at most every half minute): whether what pictures do moved.
pub fn recheck(cx: &mut App) -> bool {
    static LAST: std::sync::Mutex<Option<web_time::Instant>> = std::sync::Mutex::new(None);
    if CHOICE.load(Relaxed) != SYSTEM {
        return false;
    }
    {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        let now = web_time::Instant::now();
        if last.is_some_and(|t| now.saturating_duration_since(t).as_secs() < 30) {
            return false;
        }
        *last = Some(now);
    }
    let before = plays();
    SYSTEM_WANTS.store(system_reduces(), Relaxed);
    apply(cx);
    before != plays()
}

fn apply(cx: &mut App) {
    cx.set_reduce_motion(reduced());
    gpui::set_hover_ease(std::time::Duration::from_millis(if reduced() { 0 } else { 150 }));
}

/// The universalaccess defaults key is absent until the switch is first touched, and sandboxed
/// reads of it can fail; AppKit's answer is always there.
#[cfg(target_os = "macos")]
fn system_reduces() -> bool {
    use objc2::runtime::{AnyObject, Bool};
    use objc2::{class, msg_send};
    // SAFETY: class methods and a BOOL property of NSWorkspace, which exists in every AppKit.
    unsafe {
        let ws: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        if ws.is_null() {
            return false;
        }
        let on: Bool = msg_send![ws, accessibilityDisplayShouldReduceMotion];
        on.as_bool()
    }
}

#[cfg(windows)]
fn system_reduces() -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, pv: *mut core::ffi::c_void, win_ini: u32) -> i32;
    }
    const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
    let mut on: i32 = 1;
    // SAFETY: the action writes one BOOL through `pv`.
    let ok = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    ok != 0 && on == 0
}

#[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
fn system_reduces() -> bool {
    std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "false")
}

#[cfg(target_os = "android")]
fn system_reduces() -> bool {
    // "Remove animations" sets the animator duration scale to zero.
    animator_scale().is_some_and(|s| s == 0.0)
}

#[cfg(target_os = "android")]
fn animator_scale() -> Option<f32> {
    use jni::objects::JValue;
    crate::android::utils::with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let resolver = env
            .call_method(ctx, "getContentResolver", "()Landroid/content/ContentResolver;", &[])
            .and_then(|v| v.l())
            .map_err(err)?;
        let key = env.new_string("animator_duration_scale").map_err(err)?;
        let out = env.call_static_method(
            "android/provider/Settings$Global",
            "getFloat",
            "(Landroid/content/ContentResolver;Ljava/lang/String;F)F",
            &[JValue::Object(&resolver), JValue::Object(&key), JValue::Float(1.0)],
        );
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.and_then(|v| v.f()).map_err(err)
    })
    .ok()
}

#[cfg(target_family = "wasm")]
fn system_reduces() -> bool {
    // i18n-exempt: CSS media query
    let query = "(prefers-reduced-motion: reduce)";
    web_sys::window()
        .and_then(|w| w.match_media(query).ok().flatten())
        .is_some_and(|m| m.matches())
}

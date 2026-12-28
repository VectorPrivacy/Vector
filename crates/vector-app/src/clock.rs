//! Whether the system's clock runs to 12 hours or 24, where it says. Each platform's own
//! switch, not the region the language implies.

/// Some(true) for 12 hours. None leaves it to the locale.
#[cfg(target_os = "macos")]
pub fn hour12() -> Option<bool> {
    use objc2_foundation::{NSDateFormatter, NSLocale, NSString};
    // "j" is the locale's preferred hour, with the 24-hour switch applied: "h a" or "HH".
    let f = NSDateFormatter::dateFormatFromTemplate_options_locale(&NSString::from_str("j"), 0, Some(&NSLocale::currentLocale()))?;
    Some(!f.to_string().contains(['H', 'k']))
}

#[cfg(windows)]
pub fn hour12() -> Option<bool> {
    // The short time is the taskbar's, and set apart from the long one.
    use windows::Win32::Globalization::{GetLocaleInfoEx, LOCALE_SSHORTTIME};
    let mut buf = [0u16; 80];
    // SAFETY: a null name is the user's default locale; the buffer's length is passed with it.
    let n = unsafe { GetLocaleInfoEx(windows::core::PCWSTR::null(), LOCALE_SSHORTTIME, Some(&mut buf)) };
    let format = String::from_utf16_lossy(buf.get(..(n as usize).saturating_sub(1))?);
    (n > 0).then(|| !format.contains('H'))
}

/// The "Use 24-hour format" switch, or the locale's clock while it is left alone.
#[cfg(target_os = "android")]
pub fn hour12() -> Option<bool> {
    use jni::objects::JValue;
    crate::android::utils::with_android_context(|env, ctx| {
        // i18n-exempt: JNI names
        let out = env.call_static_method("android/text/format/DateFormat", "is24HourFormat", "(Landroid/content/Context;)Z", &[JValue::Object(ctx)]);
        if out.is_err() {
            let _ = env.exception_clear();
        }
        out.and_then(|v| v.z()).map_err(|e| format!("{e:?}"))
    })
    .ok()
    .map(|is24| !is24)
}

/// The desktop's own clock setting, where it keeps one, else `LC_TIME`'s.
#[cfg(target_os = "linux")]
pub fn hour12() -> Option<bool> {
    desktop().or_else(lc_time)
}

/// A desktop slow to answer is left to the next look, rather than holding the window back.
#[cfg(target_os = "linux")]
fn desktop() -> Option<bool> {
    let names = std::env::var("XDG_CURRENT_DESKTOP").ok()?.to_ascii_lowercase();
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let _ = tx.send(read_desktop(&names));
    });
    rx.recv_timeout(std::time::Duration::from_millis(200)).ok().flatten()
}

/// `names` is `XDG_CURRENT_DESKTOP`, lower case. GNOME's key is only asked of desktops that
/// draw their clock from it: elsewhere it holds a default nobody chose.
#[cfg(target_os = "linux")]
fn read_desktop(names: &str) -> Option<bool> {
    let is = |want: &str| names.split(':').any(|n| n == want);
    let config = || dirs::config_dir();
    if is("kde") {
        let file = config()?.join("plasma-org.kde.plasma.desktop-appletsrc");
        plasma(&std::fs::read_to_string(file).ok()?)
    } else if is("cosmic") {
        let file = config()?.join("cosmic/com.system76.CosmicAppletTime/v1/military_time");
        match std::fs::read_to_string(file).ok()?.trim() {
            "true" => Some(false),
            "false" => Some(true),
            _ => None,
        }
    } else if is("x-cinnamon") || is("cinnamon") {
        let out = std::process::Command::new("gsettings").args(["get", "org.cinnamon.desktop.interface", "clock-use-24h"]).output().ok()?;
        match std::str::from_utf8(&out.stdout).ok()?.trim() {
            "true" => Some(false),
            "false" => Some(true),
            _ => None,
        }
    } else if ["gnome", "unity", "budgie", "pantheon"].into_iter().any(is) {
        gnome()
    } else {
        None
    }
}

/// Through the settings portal, which a sandboxed copy can reach too.
#[cfg(target_os = "linux")]
fn gnome() -> Option<bool> {
    use zbus::zvariant::{OwnedValue, Value};
    let conn = zbus::blocking::Connection::session().ok()?;
    let reply = conn
        .call_method(
            Some("org.freedesktop.portal.Desktop"), // i18n-exempt: bus name
            "/org/freedesktop/portal/desktop",      // i18n-exempt: object path
            Some("org.freedesktop.portal.Settings"), // i18n-exempt: interface
            "Read",
            &("org.gnome.desktop.interface", "clock-format"), // i18n-exempt: setting
        )
        .ok()?;
    let owned: OwnedValue = reply.body().deserialize().ok()?;
    let mut value: &Value = &owned;
    // `Read` wraps its answer in a second variant.
    while let Value::Value(inner) = value {
        value = inner;
    }
    match value.downcast_ref::<&str>().ok()? {
        "12h" => Some(true),
        "24h" => Some(false),
        _ => None,
    }
}

/// The panel clock's own switch: 0 is 12 hours, 2 is 24, 1 (never written) the region's.
#[cfg(target_os = "linux")]
fn plasma(appletsrc: &str) -> Option<bool> {
    appletsrc.lines().find_map(|line| match line.strip_prefix("use24hFormat=")?.trim() {
        "0" => Some(true),
        "2" => Some(false),
        _ => None,
    })
}

/// `LC_TIME`'s time format. Read through its own locale object: the process's stays as it is.
#[cfg(target_os = "linux")]
fn lc_time() -> Option<bool> {
    // SAFETY: an empty name is the environment's; the handle is freed once its string is copied.
    let format = unsafe {
        let locale = libc::newlocale(libc::LC_TIME_MASK, c"".as_ptr(), std::ptr::null_mut());
        if locale.is_null() {
            return None;
        }
        let format = std::ffi::CStr::from_ptr(libc::nl_langinfo_l(libc::T_FMT, locale)).to_string_lossy().into_owned();
        libc::freelocale(locale);
        format
    };
    strftime_hour12(&format)
}

#[cfg(target_os = "linux")]
fn strftime_hour12(format: &str) -> Option<bool> {
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            continue;
        }
        match chars.find(|c| !matches!(c, '-' | '_' | '0' | '^' | '#' | 'E' | 'O'))? {
            'H' | 'k' | 'T' | 'R' => return Some(false),
            'I' | 'l' | 'r' => return Some(true),
            _ => {}
        }
    }
    None
}

/// The browser's own locale, and the clock it formats with.
#[cfg(target_family = "wasm")]
pub fn browser() -> (String, Option<bool>) {
    use js_sys::{Array, Intl, Object, Reflect};
    let options = Object::new();
    let _ = Reflect::set(&options, &"hour".into(), &"numeric".into());
    let resolved = Intl::DateTimeFormat::new(&Array::new(), &options).resolved_options();
    let get = |key: &str| Reflect::get(&resolved, &key.into()).ok().and_then(|v| v.as_string());
    let hour12 = get("hourCycle").map(|cycle| matches!(cycle.as_str(), "h11" | "h12"));
    (get("locale").unwrap_or_default(), hour12)
}

#[cfg(target_family = "wasm")]
pub fn hour12() -> Option<bool> {
    browser().1
}

#[cfg(not(any(target_os = "macos", windows, target_os = "android", target_os = "linux", target_family = "wasm")))]
pub fn hour12() -> Option<bool> {
    None
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn a_time_format_names_its_clock() {
        for twelve in ["%r", "%I:%M:%S %p", "%l:%M %p", "%-I:%M", "%p %OI:%M"] {
            assert_eq!(strftime_hour12(twelve), Some(true), "{twelve}");
        }
        for twenty_four in ["%T", "%H:%M:%S", "%k:%M", "%R", "%OH:%OM", "%%I %H"] {
            assert_eq!(strftime_hour12(twenty_four), Some(false), "{twenty_four}");
        }
        assert_eq!(strftime_hour12(""), None);
        assert_eq!(strftime_hour12("%"), None);
    }

    #[test]
    fn plasma_says_only_when_its_switch_is_set() {
        let rc = |line: &str| format!("[Containments][2][Applets][5][Configuration][Appearance]\n{line}\n");
        assert_eq!(plasma(&rc("use24hFormat=0")), Some(true));
        assert_eq!(plasma(&rc("use24hFormat=2")), Some(false));
        assert_eq!(plasma(&rc("use24hFormat=1")), None);
        assert_eq!(plasma(&rc("showDate=false")), None);
    }
}

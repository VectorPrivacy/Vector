//! Open Vector when the computer starts, kept by the operating system's own login-item list:
//! the per-user Run key on Windows (the one the installer writes), a LaunchAgent on macOS, an
//! XDG autostart entry on Linux. The platform is the source of truth, so the toggle reads it
//! back and an entry added or removed outside Vector shows as it is.

pub const SUPPORTED: bool = cfg!(any(target_os = "macos", windows, target_os = "linux"));
pub const KEY: &str = "open_at_startup";

/// Whether this desktop can be asked at all: a sandboxed copy needs the Background portal,
/// which not every desktop has.
pub fn supported() -> bool {
    #[cfg(target_os = "linux")]
    if crate::flatpak::sandboxed() {
        return imp::has_portal();
    }
    SUPPORTED
}

pub fn enabled() -> bool {
    SUPPORTED && imp::enabled()
}

pub fn set(on: bool) -> Result<(), String> {
    if !SUPPORTED {
        return Ok(());
    }
    imp::set(on)
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn no_folder() -> String {
    crate::t::settings_open_at_startup_no_folder().to_string()
}

#[cfg(windows)]
mod imp {
    use windows::Win32::System::Registry::{
        HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
    };
    use windows::core::w;

    const RUN: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    const APPROVED: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
    // i18n-exempt: registry value name, not shown
    const NAME: windows::core::PCWSTR = w!("Vector");

    pub fn enabled() -> bool {
        // SAFETY: an existence probe; no buffer is passed.
        let present = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NAME, RRF_RT_REG_SZ, None, None, None) }.is_ok();
        present && !switched_off()
    }

    /// Task Manager's Startup tab keeps its own on/off byte beside the Run entry: odd means off.
    fn switched_off() -> bool {
        let mut data = [0u8; 12];
        let mut size = data.len() as u32;
        // SAFETY: a binary read into a buffer of the size passed.
        let read = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, APPROVED, NAME, RRF_RT_REG_BINARY, None, Some(data.as_mut_ptr().cast()), Some(&mut size))
        };
        read.is_ok() && size > 0 && data[0] & 1 == 1
    }

    pub fn set(on: bool) -> Result<(), String> {
        if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let cmd = format!("\"{}\"", exe.display());
            let wide: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();
            // SAFETY: a NUL-terminated UTF-16 string and its byte length.
            let err = unsafe {
                RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ.0, Some(wide.as_ptr().cast()), (wide.len() * 2) as u32)
            };
            if err.is_err() {
                return Err(format!("{err:?}"));
            }
            // SAFETY: deleting a value that may not exist.
            let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, APPROVED, NAME) };
        } else {
            // SAFETY: deleting a value that may not exist.
            let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME) };
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::no_folder;
    use std::path::PathBuf;

    const LABEL: &str = "io.vectorapp.autostart";

    fn plist_path() -> Option<PathBuf> {
        dirs::home_dir().map(|h| h.join("Library/LaunchAgents").join(format!("{LABEL}.plist")))
    }

    pub fn enabled() -> bool {
        plist_path().is_some_and(|p| p.is_file())
    }

    /// The `.app` the running binary sits in, so login starts it as Finder would.
    fn bundle() -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?;
        exe.ancestors().find(|a| a.extension().is_some_and(|e| e == "app")).map(|a| a.to_path_buf())
    }

    fn escape(s: &str) -> String {
        s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    }

    pub fn set(on: bool) -> Result<(), String> {
        let path = plist_path().ok_or_else(no_folder)?;
        if !on {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            };
        }
        let args = match bundle() {
            Some(app) => format!("<string>/usr/bin/open</string><string>-a</string><string>{}</string>", escape(&app.display().to_string())),
            None => format!("<string>{}</string>", escape(&std::env::current_exe().map_err(|e| e.to_string())?.display().to_string())),
        };
        let plist = format!(
            // i18n-exempt: LaunchAgent plist
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>{LABEL}</string><key>ProgramArguments</key><array>{args}</array><key>RunAtLoad</key><true/></dict></plist>\n"
        );
        std::fs::create_dir_all(path.parent().ok_or_else(no_folder)?).map_err(|e| e.to_string())?;
        std::fs::write(&path, plist).map_err(|e| e.to_string())
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::no_folder;
    use std::path::PathBuf;

    fn entry_path() -> Option<PathBuf> {
        dirs::config_dir().map(|c| c.join("autostart/vector.desktop"))
    }

    /// The portal keeps the real entry outside the sandbox and can't be asked about it.
    fn marker() -> Option<PathBuf> {
        dirs::config_dir().map(|c| c.join("autostart-requested"))
    }

    const PORTAL: &str = "org.freedesktop.portal.Desktop"; // i18n-exempt: bus name
    const PATH: &str = "/org/freedesktop/portal/desktop"; // i18n-exempt: object path
    const BACKGROUND: &str = "org.freedesktop.portal.Background"; // i18n-exempt: interface

    pub fn has_portal() -> bool {
        static HAS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *HAS.get_or_init(|| {
            zbus::blocking::Connection::session().is_ok_and(|c| {
                c.call_method(Some(PORTAL), PATH, Some("org.freedesktop.DBus.Properties"), "Get", &(BACKGROUND, "version")).is_ok() // i18n-exempt: D-Bus
            })
        })
    }

    fn mark(on: bool) -> Result<(), String> {
        let path = marker().ok_or_else(no_folder)?;
        if on {
            std::fs::create_dir_all(path.parent().ok_or_else(no_folder)?).map_err(|e| e.to_string())?;
            std::fs::write(path, b"").map_err(|e| e.to_string())
        } else {
            let _ = std::fs::remove_file(path);
            Ok(())
        }
    }

    fn portal(on: bool) -> Result<(), String> {
        use std::collections::HashMap;
        use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};
        let conn = zbus::blocking::Connection::session().map_err(|e| e.to_string())?;
        // Listening before asking: the answer can arrive ahead of the reply.
        let rule = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .interface("org.freedesktop.portal.Request") // i18n-exempt: interface
            .and_then(|r| r.member("Response")) // i18n-exempt: signal
            .map_err(|e| e.to_string())?
            .build();
        let answers = zbus::blocking::MessageIterator::for_match_rule(rule, &conn, Some(4)).map_err(|e| e.to_string())?;
        let options: HashMap<&str, Value> = HashMap::from([
            ("autostart", Value::from(on)),
            ("commandline", Value::from(vec!["Vector"])), // i18n-exempt: program name
        ]);
        let request: OwnedObjectPath = conn
            .call_method(Some(PORTAL), PATH, Some(BACKGROUND), "RequestBackground", &("", options)) // i18n-exempt: method
            .and_then(|reply| reply.body().deserialize())
            .map_err(|e| e.to_string())?;
        mark(on)?;
        // The desktop may ask the user first, so the answer is awaited off this thread.
        crate::thread::spawn(move || {
            let _conn = conn;
            let Some(answer) = answers.filter_map(Result::ok).find(|m| m.header().path().is_some_and(|p| p.as_str() == request.as_str())) else { return };
            let Ok((code, results)) = answer.body().deserialize::<(u32, HashMap<String, OwnedValue>)>() else { return };
            let granted = results.get("autostart").is_some_and(|v| bool::try_from(v).unwrap_or(false));
            if on && (code != 0 || !granted) {
                let _ = mark(false);
            }
        });
        Ok(())
    }

    pub fn enabled() -> bool {
        if crate::flatpak::sandboxed() {
            return marker().is_some_and(|p| p.is_file());
        }
        // i18n-exempt: desktop entry key
        entry_path().and_then(|p| std::fs::read_to_string(p).ok()).is_some_and(|s| !s.lines().any(|l| l.trim() == "Hidden=true"))
    }

    /// An AppImage's mount is gone after quit, so it starts from the image itself.
    fn exec() -> Result<String, String> {
        let path = match std::env::var_os("APPIMAGE") {
            Some(p) => PathBuf::from(p),
            None => std::env::current_exe().map_err(|e| e.to_string())?,
        };
        let s = path.display().to_string();
        Ok(format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$").replace('`', "\\`")))
    }

    pub fn set(on: bool) -> Result<(), String> {
        if crate::flatpak::sandboxed() {
            return portal(on);
        }
        let path = entry_path().ok_or_else(no_folder)?;
        if !on {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
                _ => Ok(()),
            };
        }
        // i18n-exempt: XDG desktop entry
        let body = format!("[Desktop Entry]\nType=Application\nName=Vector\nExec={}\nIcon=vector\nTerminal=false\nX-GNOME-Autostart-enabled=true\n", exec()?);
        std::fs::create_dir_all(path.parent().ok_or_else(no_folder)?).map_err(|e| e.to_string())?;
        std::fs::write(&path, body).map_err(|e| e.to_string())
    }
}

#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
mod imp {
    pub fn enabled() -> bool {
        false
    }
    pub fn set(_: bool) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    #[test]
    fn the_entry_round_trips_through_the_config_folder() {
        let dir = std::env::temp_dir().join(format!("vector-autostart-{}", std::process::id()));
        // SAFETY: the only test touching the environment in this module.
        unsafe { std::env::set_var("XDG_CONFIG_HOME", &dir) };
        assert!(!super::enabled());
        super::set(true).unwrap();
        assert!(super::enabled());
        let body = std::fs::read_to_string(dir.join("autostart/vector.desktop")).unwrap();
        assert!(body.contains("Exec=\"") && body.contains("[Desktop Entry]"));
        super::set(false).unwrap();
        assert!(!super::enabled());
        super::set(false).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}

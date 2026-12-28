//! A Flatpak's own update, through the Flatpak portal: the sandbox can't replace its files, but it
//! can ask the system to update its app and start the newest copy.

use std::collections::HashMap;

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{Fd, OwnedObjectPath, OwnedValue, Value};

const PORTAL: &str = "org.freedesktop.portal.Flatpak";
const PATH: &str = "/org/freedesktop/portal/Flatpak";
const MONITOR: &str = "org.freedesktop.portal.Flatpak.UpdateMonitor";
/// Spawn the newest deployed copy rather than the one running.
const LATEST_VERSION: u32 = 2;

/// Whether a newer copy than the running one is already deployed: Flatpak marks the old one.
fn superseded() -> bool {
    std::path::Path::new("/app/.updated").exists()
}

/// Bring the installed app up to date, reporting percent. `Ok` means a restart runs the newer
/// copy. Blocks while the system asks the user's permission and downloads.
pub fn update(progress: impl Fn(u64)) -> Result<(), String> {
    let bus = |e: zbus::Error| crate::t::settings_update_install_failed(e.to_string()).to_string();
    let conn = Connection::session().map_err(bus)?;
    let portal = Proxy::new(&conn, PORTAL, PATH, PORTAL).map_err(bus)?;
    let handle: OwnedObjectPath = portal.call("CreateUpdateMonitor", &(HashMap::<&str, Value>::new(),)).map_err(bus)?;
    let monitor = Proxy::new(&conn, PORTAL, handle, MONITOR).map_err(bus)?;
    // Subscribed before asking, so a quick answer isn't missed.
    let signals = monitor.receive_signal("Progress").map_err(bus)?; // i18n-exempt: D-Bus member
    let result = monitor.call::<_, _, ()>("Update", &("", HashMap::<&str, Value>::new())).map_err(bus).and_then(|()| { // i18n-exempt: D-Bus member
        for signal in signals {
            let Ok((info,)) = signal.body().deserialize::<(HashMap<String, OwnedValue>,)>() else { continue };
            match step(&info) {
                Step::Running(percent) => progress(percent),
                Step::Done => return Ok(()),
                Step::Empty if superseded() => return Ok(()),
                Step::Empty => return Err(crate::t::settings_update_flatpak_missing().into()),
                Step::Failed(name, message) => return Err(failure(&name, message)),
            }
        }
        Err(crate::t::settings_update_download_stopped().into())
    });
    let _ = monitor.call_method("Close", &()); // i18n-exempt: D-Bus member
    result
}

#[derive(Debug, PartialEq)]
enum Step {
    Running(u64),
    Done,
    Empty,
    Failed(String, String),
}

/// One `Progress` signal. The percent covers every operation, not only the current one.
fn step(info: &HashMap<String, OwnedValue>) -> Step {
    let num = |key: &str| info.get(key).and_then(|v| u32::try_from(v).ok()).unwrap_or(0) as u64;
    let text = |key: &str| info.get(key).and_then(|v| <&str>::try_from(v).ok()).unwrap_or_default().to_string();
    match num("status") {
        1 => Step::Empty,
        2 => Step::Done,
        3 => Step::Failed(text("error"), text("error_message")),
        _ => {
            let ops = num("n_ops").max(1);
            Step::Running(((num("op") * 100 + num("progress").min(100)) / ops).min(100))
        }
    }
}

fn failure(name: &str, message: String) -> String {
    match name {
        // Only the user's own software may grant a new version more than this one has.
        "org.freedesktop.DBus.Error.NotSupported" => crate::t::settings_update_flatpak_permissions().into(),
        "org.freedesktop.DBus.Error.AccessDenied" => crate::t::settings_update_flatpak_denied().into(),
        _ => crate::t::settings_update_install_failed(message).into(),
    }
}

/// Start the newest deployed copy once this one has let go of the single-instance name, so the
/// new one isn't handed straight back to us.
pub fn relaunch() -> Result<(), String> {
    // i18n-exempt: shell
    let wait = "n=0; while [ $n -lt 100 ] && gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
                --method org.freedesktop.DBus.NameHasOwner io.vectorapp.SingleInstance 2>/dev/null | grep -q true; \
                do sleep 0.1; n=$((n+1)); done; exec /app/bin/Vector";
    let argv: Vec<Vec<u8>> = ["/bin/sh", "-c", wait].iter().map(|a| nul(a)).collect();
    let bus = |e: zbus::Error| e.to_string();
    let conn = Connection::session().map_err(bus)?;
    let portal = Proxy::new(&conn, PORTAL, PATH, PORTAL).map_err(bus)?;
    let fds: HashMap<u32, Fd> = HashMap::new();
    let envs: HashMap<&str, &str> = HashMap::new();
    portal
        .call::<_, _, u32>("Spawn", &(nul("/"), argv, fds, envs, LATEST_VERSION, HashMap::<&str, Value>::new())) // i18n-exempt: D-Bus member
        .map(|_| ())
        .map_err(bus)
}

/// The portal takes paths and arguments as NUL-terminated bytes.
fn nul(s: &str) -> Vec<u8> {
    s.bytes().chain([0]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(pairs: &[(&str, Value)]) -> HashMap<String, OwnedValue> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.try_to_owned().unwrap())).collect()
    }

    #[test]
    fn progress_covers_every_operation() {
        let at = |op: u32, p: u32| step(&info(&[("status", 0u32.into()), ("n_ops", 2u32.into()), ("op", op.into()), ("progress", p.into())]));
        assert_eq!(at(0, 50), Step::Running(25));
        assert_eq!(at(1, 100), Step::Running(100));
    }

    #[test]
    fn the_end_states_are_told_apart() {
        assert_eq!(step(&info(&[("status", 1u32.into())])), Step::Empty);
        assert_eq!(step(&info(&[("status", 2u32.into())])), Step::Done);
        let failed = step(&info(&[("status", 3u32.into()), ("error", "a.b".into()), ("error_message", "no".into())]));
        assert_eq!(failed, Step::Failed("a.b".into(), "no".into()));
    }
}

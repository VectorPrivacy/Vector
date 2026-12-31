//! A page's sound is mixed by ordinary threads a few milliseconds ahead of the speakers, so a busy
//! CPU makes it crackle. RealtimeKit raises them, as it does the sound server's own.

use gtk::gio;
use gtk::glib::prelude::ToVariant;

/// The sound server's own niceness; RealtimeKit allows down to -15.
const NICE: i32 = -11;

/// Raises every sound thread of the web processes under this one that isn't raised yet.
pub fn raise() {
    let found = sound_threads();
    if found.is_empty() {
        return;
    }
    let Ok(bus) = gio::bus_get_sync(gio::BusType::System, gio::Cancellable::NONE) else { return };
    for (pid, tid) in found {
        bus.call(
            Some("org.freedesktop.RealtimeKit1"), // i18n-exempt: D-Bus name
            "/org/freedesktop/RealtimeKit1", // i18n-exempt: D-Bus path
            "org.freedesktop.RealtimeKit1", // i18n-exempt: D-Bus name
            "MakeThreadHighPriorityWithPID", // i18n-exempt: D-Bus method
            Some(&(pid, tid, NICE).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            2000,
            gio::Cancellable::NONE,
            |reply| {
                if let Err(e) = reply {
                    eprintln!("[MiniApp host] sound thread priority refused: {e}");
                }
            },
        );
    }
}

/// `(process, thread)` of each sound thread still at normal priority.
fn sound_threads() -> Vec<(u64, u64)> {
    let mut found = Vec::new();
    let mut processes = children(std::process::id().into());
    while let Some(pid) = processes.pop() {
        processes.extend(children(pid));
        for tid in threads(pid) {
            let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/task/{tid}/stat")) else { continue };
            if parse(&stat).is_some_and(|(name, nice)| mixes_sound(name) && nice > NICE) {
                found.push((pid, tid));
            }
        }
    }
    found
}

fn threads(pid: u64) -> impl Iterator<Item = u64> {
    std::fs::read_dir(format!("/proc/{pid}/task")).into_iter().flatten().filter_map(|t| t.ok()?.file_name().to_str()?.parse().ok())
}

fn children(pid: u64) -> Vec<u64> {
    threads(pid)
        .filter_map(|tid| std::fs::read_to_string(format!("/proc/{pid}/task/{tid}/children")).ok())
        .flat_map(|list| list.split_ascii_whitespace().filter_map(|c| c.parse().ok()).collect::<Vec<u64>>())
        .collect()
}

/// A thread's name and niceness from its `stat` line.
fn parse(stat: &str) -> Option<(&str, i32)> {
    let (head, rest) = stat.rsplit_once(") ")?;
    let (_, name) = head.split_once('(')?;
    Some((name, rest.split(' ').nth(16)?.parse().ok()?))
}

/// WebKitGTK's and libpulse's thread names, as Linux cuts them to 15 bytes.
fn mixes_sound(name: &str) -> bool {
    name.starts_with("webaudioSrc") // i18n-exempt: thread name
        || name.starts_with("queue") && name.ends_with(":src") // i18n-exempt: the queue ahead of the speakers
        || name == "threaded-ml" // i18n-exempt: thread name
        || name == "ckground thread" // i18n-exempt: the reverb's
        || name.ends_with("AudioWorklet") // i18n-exempt: thread name
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_name_and_niceness() {
        let stat = "42 (ckground thread) S 1 42 42 0 -1 4194304 1 0 0 0 0 0 0 0 9 -11 4 0 100 0 0";
        assert_eq!(parse(stat), Some(("ckground thread", -11)));
        assert_eq!(parse("7 (a) b) R 1 7 7 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0"), Some(("a) b", 0)));
    }
}

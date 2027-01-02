//! Who already holds a key combination, as each desktop can tell. A shortcut Vector took over
//! theirs, or one theirs would swallow, is one that lies about what it does.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

use super::wayland_linux::{self as wayland, Desktop};
use crate::overlay::layout::Hotkey;

/// A combination in one spelling: modifiers as bits, the keysym in lower case.
#[derive(Debug, PartialEq, Eq)]
pub struct Combo {
    mods: u8,
    key: String,
}

const CTRL: u8 = 1;
const ALT: u8 = 2;
const SHIFT: u8 = 4;
const SUPER: u8 = 8;

impl Combo {
    pub fn of(h: &Hotkey) -> Option<Combo> {
        let mods = [(h.ctrl, CTRL), (h.alt, ALT), (h.shift, SHIFT), (h.cmd, SUPER)].into_iter().filter(|(on, _)| *on).fold(0, |m, (_, bit)| m | bit);
        Some(Combo { mods, key: keysym_alias(&wayland::keysym(&h.code)?) })
    }
}

/// The other names one physical key goes by.
fn keysym_alias(name: &str) -> String {
    match name.to_ascii_lowercase().as_str() {
        "above_tab" | "asciitilde" => "grave".into(), // i18n-exempt: desktop protocol
        other => other.into(),
    }
}

fn modifier(name: &str) -> Option<u8> {
    Some(match name.to_ascii_lowercase().as_str() {
        "control" | "ctrl" | "primary" => CTRL, // i18n-exempt: desktop protocol
        "alt" | "mod1" => ALT, // i18n-exempt: desktop protocol
        "shift" | "shft" => SHIFT, // i18n-exempt: desktop protocol
        "super" | "mod4" | "logo" | "meta" => SUPER, // i18n-exempt: desktop protocol
        _ => return None,
    })
}

/// A GTK accelerator: `<Control><Shift>grave`.
fn gtk_accel(mut s: &str) -> Option<Combo> {
    let mut mods = 0;
    while let Some(rest) = s.strip_prefix('<') {
        let (name, rest) = rest.split_once('>')?;
        mods |= modifier(name)?;
        s = rest;
    }
    (!s.is_empty() && !s.contains(['/', ' '])).then(|| Combo { mods, key: keysym_alias(s) })
}

/// The quoted strings in `gsettings` output.
fn quoted(s: &str) -> impl Iterator<Item = &str> {
    s.split('\'').skip(1).step_by(2)
}

/// The GNOME setting in a `gsettings list-recursively` listing that holds `want`.
fn gnome_listing(listing: &str, want: &Combo) -> Option<String> {
    listing.lines().find_map(|line| {
        let mut words = line.splitn(3, ' ');
        let (_, key, value) = (words.next()?, words.next()?, words.next()?);
        quoted(value).any(|a| gtk_accel(a).as_ref() == Some(want)).then(|| key.replace('-', " "))
    })
}

const GNOME_SCHEMAS: [&str; 5] = [
    "org.gnome.desktop.wm.keybindings",
    "org.gnome.shell.keybindings",
    "org.gnome.mutter.keybindings",
    "org.gnome.mutter.wayland.keybindings",
    "org.gnome.settings-daemon.plugins.media-keys",
];

fn gnome(want: &Combo) -> Option<String> {
    if let Some(held) = GNOME_SCHEMAS.iter().find_map(|s| gnome_listing(&wayland::gsettings(&["list-recursively", s])?, want)) {
        return Some(held);
    }
    // The person's own custom shortcuts, ours aside.
    let list = wayland::gsettings(&["get", wayland::MEDIA_KEYS, "custom-keybindings"])?;
    quoted(&list).filter(|p| *p != wayland::GNOME_PATH).find_map(|path| {
        let entry = format!("{}.custom-keybinding:{path}", wayland::MEDIA_KEYS);
        let binding = wayland::gsettings(&["get", &entry, "binding"])?;
        if gtk_accel(quoted(&binding).next()?).as_ref() != Some(want) {
            return None;
        }
        let name = wayland::gsettings(&["get", &entry, "name"]).unwrap_or_default();
        Some(quoted(&name).next().filter(|n| !n.is_empty()).unwrap_or(path).to_string())
    })
}

/// The KDE action holding any of `keys`, Vector's aside.
fn kde(conn: &zbus::blocking::Connection, keys: &[i32]) -> Option<String> {
    keys.iter().find_map(|key| {
        let reply = conn.call_method(Some(wayland::KDE_SERVICE), "/kglobalaccel", Some("org.kde.KGlobalAccel"), "action", &(*key,)).ok()?;
        // The holder's component, action, and both as shown.
        let id: Vec<String> = reply.body().deserialize().ok()?;
        match id.as_slice() {
            [component, .., shown] if component != wayland::KDE_COMPONENT => Some(shown.clone()),
            _ => None,
        }
    })
}

/// What Hyprland's `j/binds` says holds `want`; `keycode` is X's, for binds made by code.
fn hyprland_binds(binds: &serde_json::Value, want: &Combo, keycode: Option<u32>) -> Option<String> {
    binds.as_array()?.iter().find_map(|b| {
        // Its bits: Shift 1, Ctrl 4, Alt 8, Super 64.
        let mask = b["modmask"].as_u64()?;
        let mods = [(1, SHIFT), (4, CTRL), (8, ALT), (64, SUPER)].into_iter().filter(|(bit, _)| mask & bit != 0).fold(0, |m, (_, ours)| m | ours);
        let key = b["key"].as_str().is_some_and(|k| keysym_alias(k) == want.key);
        let code = keycode.is_some_and(|c| b["keycode"].as_u64() == Some(u64::from(c)));
        let arg = b["arg"].as_str().unwrap_or_default();
        if mods != want.mods || !(key || code) || arg.contains(wayland::SERVICE) || b["description"].as_str() == Some(wayland::SERVICE) || !b["submap"].as_str().unwrap_or_default().is_empty() {
            return None;
        }
        Some(format!("{} {arg}", b["dispatcher"].as_str().unwrap_or_default()).trim().to_string())
    })
}

fn hyprland(want: &Combo, keycode: Option<u32>) -> Option<String> {
    let reply = wayland::hypr("j/binds")?;
    hyprland_binds(&serde_json::from_slice(&reply).ok()?, want, keycode)
}

/// A Sway config being read: its `set` variables, and the command holding the keys.
struct SwayConfig<'a> {
    want: &'a Combo,
    keycode: Option<u32>,
    vars: Vec<(String, String)>,
    found: Option<String>,
}

impl SwayConfig<'_> {
    /// Reads `text`, a config found in `dir`, following what it includes.
    fn read(&mut self, text: &str, dir: &Path, depth: u8) {
        // Blocks open here: only the default mode's bindings are live.
        let (mut nest, mut mode) = (0u32, None::<u32>);
        for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
            if line.ends_with('{') {
                nest += 1;
                if line.starts_with("mode ") { // i18n-exempt: config syntax
                    mode.get_or_insert(nest);
                }
                continue;
            }
            if line == "}" {
                if mode == Some(nest) {
                    mode = None;
                }
                nest = nest.saturating_sub(1);
                continue;
            }
            let mut words = line.split_whitespace();
            match words.next() {
                Some("set") => {
                    if let Some(name) = words.next() {
                        let value = self.expand(&words.collect::<Vec<_>>().join(" "));
                        self.vars.retain(|(n, _)| n != name);
                        self.vars.push((name.to_string(), value));
                        // Longest first, so `$mod2` isn't read as `$mod` and a 2.
                        self.vars.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
                    }
                }
                Some("include") if depth < 8 => {
                    let pattern = self.expand(&words.collect::<Vec<_>>().join(" "));
                    for file in included(&pattern, dir) {
                        if let Ok(text) = std::fs::read_to_string(&file) {
                            self.read(&text, file.parent().unwrap_or(dir), depth + 1);
                        }
                    }
                }
                Some(kind @ ("bindsym" | "bindcode")) if mode.is_none() => {
                    let mut rest = words.skip_while(|w| w.starts_with("--"));
                    let Some(combo) = rest.next() else { continue };
                    let command = rest.collect::<Vec<_>>().join(" ");
                    if !command.contains(wayland::SERVICE) && self.holds(kind, &self.expand(combo)) {
                        self.found = Some(command);
                    }
                }
                _ => {}
            }
        }
    }

    fn expand(&self, s: &str) -> String {
        self.vars.iter().fold(s.to_string(), |s, (name, value)| s.replace(name.as_str(), value))
    }

    fn holds(&self, kind: &str, combo: &str) -> bool {
        let mut parts: Vec<&str> = combo.split('+').collect();
        let Some(key) = parts.pop() else { return false };
        let Some(mods) = parts.iter().try_fold(0, |m, p| Some(m | modifier(p)?)) else { return false };
        let same = match kind {
            "bindcode" => self.keycode.is_some_and(|c| key.parse() == Ok(c)),
            _ => keysym_alias(key) == self.want.key,
        };
        same && mods == self.want.mods
    }
}

/// The files an `include` names: a path, or one with a `*` in its last part.
fn included(pattern: &str, dir: &Path) -> Vec<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let path = match pattern.strip_prefix("~/") {
        Some(rest) => PathBuf::from(home).join(rest),
        None => dir.join(pattern),
    };
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
    let (Some((before, after)), Some(parent)) = (name.split_once('*'), path.parent()) else { return vec![path] };
    let mut files: Vec<PathBuf> = std::fs::read_dir(parent)
        .into_iter()
        .flatten()
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.len() >= before.len() + after.len() && n.starts_with(before) && n.ends_with(after)))
        .collect();
    files.sort();
    files
}

const GET_VERSION: u32 = 7;
const GET_CONFIG: u32 = 9;

fn sway_ask(kind: u32) -> Option<serde_json::Value> {
    let mut s = UnixStream::connect(std::env::var_os("SWAYSOCK")?).ok()?;
    let mut msg = b"i3-ipc".to_vec();
    msg.extend_from_slice(&0u32.to_ne_bytes());
    msg.extend_from_slice(&kind.to_ne_bytes());
    s.write_all(&msg).ok()?;
    let mut head = [0u8; 14];
    s.read_exact(&mut head).ok()?;
    let len = u32::from_ne_bytes(head[6..10].try_into().ok()?) as usize;
    let mut body = vec![0; len.min(16 << 20)];
    s.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

/// From the config Sway loaded: bindings made while it runs aren't listed anywhere.
fn sway(want: &Combo, keycode: Option<u32>) -> Option<String> {
    let config = sway_ask(GET_CONFIG)?["config"].as_str()?.to_string();
    let file = sway_ask(GET_VERSION).and_then(|v| v["loaded_config_file_name"].as_str().map(PathBuf::from)).unwrap_or_default();
    let mut read = SwayConfig { want, keycode, vars: Vec::new(), found: None };
    read.read(&config, file.parent().unwrap_or(Path::new("/")), 0);
    read.found
}

/// What already holds `key` on `desktop`, by its name. `keycode` is X's for the key.
pub fn holder(desktop: Desktop, bus: Option<&zbus::blocking::Connection>, key: &Hotkey, keycode: Option<u32>) -> Option<String> {
    let want = Combo::of(key)?;
    match desktop {
        Desktop::Gnome => gnome(&want),
        Desktop::Kde => kde(bus?, &wayland::qt_keys(key)),
        Desktop::Sway => sway(&want, keycode),
        Desktop::Hyprland => hyprland(&want, keycode),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn combo(mods: u8, key: &str) -> Combo {
        Combo { mods, key: key.into() }
    }

    #[test]
    fn a_key_reads_the_same_from_every_spelling() {
        let ours = Combo::of(&Hotkey { code: "Backquote".into(), shift: true, ctrl: true, alt: false, cmd: false }).unwrap();
        assert_eq!(gtk_accel("<Primary><Shift>grave"), Some(combo(CTRL | SHIFT, "grave")));
        assert_eq!(gtk_accel("<Shift><Control>asciitilde").unwrap(), ours);
        assert_eq!(gtk_accel("<Alt>Above_Tab"), Some(combo(ALT, "grave")));
        assert_eq!(gtk_accel(""), None);
        assert_eq!(gtk_accel("/org/gnome/custom/"), None);
    }

    #[test]
    fn a_gnome_listing_names_what_holds_the_keys() {
        let listing = "org.gnome.desktop.wm.keybindings switch-group ['<Super>Above_Tab', '<Alt>Above_Tab']\norg.gnome.desktop.wm.keybindings close ['<Alt>F4']";
        assert_eq!(gnome_listing(listing, &combo(ALT, "grave")).as_deref(), Some("switch group"));
        assert_eq!(gnome_listing(listing, &combo(CTRL | SHIFT, "grave")), None);
    }

    #[test]
    fn a_sway_config_is_read_with_its_variables_and_modes() {
        let want = combo(SUPER | SHIFT, "q");
        let config = "set $mod Mod4\nbindsym --no-warn $mod+Shift+q kill\nmode \"resize\" {\n  bindsym $mod+Shift+q resize\n}";
        let mut read = SwayConfig { want: &want, keycode: Some(24), vars: Vec::new(), found: None };
        read.read(config, Path::new("/"), 0);
        assert_eq!(read.found.as_deref(), Some("kill"));
        read.found = None;
        read.read("bindcode Mod4+Shift+24 exec foot", Path::new("/"), 0);
        assert_eq!(read.found.as_deref(), Some("exec foot"));
    }

    #[test]
    fn our_own_bindings_are_not_someone_elses() {
        let want = combo(CTRL | SHIFT, "grave");
        let mut read = SwayConfig { want: &want, keycode: None, vars: Vec::new(), found: None };
        read.read("bindsym Ctrl+Shift+grave exec dbus-send --dest=io.vectorapp.Overlay x", Path::new("/"), 0);
        assert_eq!(read.found, None);
        let binds = serde_json::json!([
            {"modmask": 5, "key": "grave", "keycode": 0, "dispatcher": "exec", "arg": "dbus-send io.vectorapp.Overlay", "submap": ""},
            {"modmask": 5, "key": "GRAVE", "keycode": 0, "dispatcher": "killactive", "arg": "", "submap": ""},
        ]);
        assert_eq!(hyprland_binds(&binds, &want, None).as_deref(), Some("killactive"));
    }
}

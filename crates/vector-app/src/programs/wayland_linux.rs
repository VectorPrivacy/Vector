//! Games running natively on Wayland: no X window stands for them, so the process is found by
//! itself, and the summon key goes through the desktop's own shortcuts, as an X grab hears nothing
//! while a Wayland window has the keyboard.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::sync::Mutex;

use crate::overlay::layout::Hotkey;

pub use crate::overlay::keys::SINK_ROLE as KEYS_ROLE;

pub fn session() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some()
}

/// Whether `pid` draws on Wayland itself: what SDL, GLFW and Wine load only when they do.
fn draws_on_wayland(pid: u32) -> bool {
    let maps = std::fs::read_to_string(format!("/proc/{pid}/maps")).unwrap_or_default();
    ["libwayland-cursor", "winewayland"].iter().any(|lib| maps.contains(lib))
}

/// The first process `is_game` names that draws on Wayland. `known` is tried first, so the whole
/// of /proc is read only while the game is being looked for.
pub fn find(known: Option<u32>, is_game: impl Fn(u32) -> bool) -> Option<u32> {
    let fits = |pid: u32| is_game(pid) && draws_on_wayland(pid);
    if let Some(pid) = known.filter(|&p| fits(p)) {
        return Some(pid);
    }
    let me = std::process::id();
    std::fs::read_dir("/proc").ok()?.filter_map(|e| e.ok()?.file_name().to_str()?.parse::<u32>().ok()).find(|&p| p != me && fits(p))
}

/// Where Sway says `pid`'s window is, and whether it has the keyboard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub frame: [i32; 4],
    pub focused: bool,
}

const RUN_COMMAND: u32 = 0;
const GET_TREE: u32 = 4;

fn sway(kind: u32, payload: &str) -> Option<Vec<u8>> {
    let mut s = UnixStream::connect(std::env::var_os("SWAYSOCK")?).ok()?;
    let mut msg = b"i3-ipc".to_vec();
    msg.extend_from_slice(&(payload.len() as u32).to_ne_bytes());
    msg.extend_from_slice(&kind.to_ne_bytes());
    msg.extend_from_slice(payload.as_bytes());
    s.write_all(&msg).ok()?;
    let mut head = [0u8; 14];
    s.read_exact(&mut head).ok()?;
    let len = u32::from_ne_bytes(head[6..10].try_into().ok()?) as usize;
    if len > 16 << 20 {
        return None;
    }
    let mut body = vec![0; len];
    s.read_exact(&mut body).ok()?;
    Some(body)
}

/// Every window Sway holds, by its process.
pub fn sway_tree() -> Option<serde_json::Value> {
    serde_json::from_slice(&sway(GET_TREE, "")?).ok()
}

pub fn sway_window(node: &serde_json::Value, pid: u32) -> Option<Placed> {
    if node["pid"].as_u64() == Some(u64::from(pid)) {
        let r = &node["rect"];
        let n = |k: &str| r[k].as_i64().unwrap_or(0) as i32;
        return Some(Placed { frame: [n("x"), n("y"), n("width"), n("height")], focused: node["focused"].as_bool() == Some(true) });
    }
    ["nodes", "floating_nodes"].iter().filter_map(|k| node[*k].as_array()).flatten().find_map(|n| sway_window(n, pid))
}

/// The keysym name of a W3C `code`.
fn keysym(code: &str) -> Option<String> {
    Some(match code {
        "Backquote" => "grave".into(),
        "Minus" => "minus".into(),
        "Equal" => "equal".into(),
        "Tab" => "Tab".into(),
        "Space" => "space".into(),
        "BracketLeft" => "bracketleft".into(),
        "BracketRight" => "bracketright".into(),
        "Backslash" => "backslash".into(),
        "Semicolon" => "semicolon".into(),
        "Quote" => "apostrophe".into(),
        "Comma" => "comma".into(),
        "Period" => "period".into(),
        "Slash" => "slash".into(),
        c => match c.strip_prefix("Key") {
            Some(k) => k.to_ascii_lowercase(),
            None => match c.strip_prefix("Digit") {
                Some(d) => d.into(),
                None if c.starts_with('F') => c.into(),
                None => return None,
            },
        },
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Desktop {
    Sway,
    Gnome,
}

fn desktop() -> Option<Desktop> {
    if std::env::var_os("SWAYSOCK").is_some() {
        return Some(Desktop::Sway);
    }
    let names = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    names.split(':').any(|n| n.eq_ignore_ascii_case("GNOME")).then_some(Desktop::Gnome)
}

/// A desktop shortcut takes its keys from every window, not only the game: a key that types gains
/// Ctrl, so it can still be typed elsewhere.
fn desktop_key(h: &Hotkey) -> Hotkey {
    let mut h = h.clone();
    let function = h.code.len() > 1 && h.code.starts_with('F');
    if !function && !h.alt && !h.cmd {
        h.ctrl = true;
    }
    h
}

fn sway_combo(h: &Hotkey) -> Option<String> {
    let mut out = String::new();
    for (on, name) in [(h.cmd, "Mod4+"), (h.ctrl, "Ctrl+"), (h.alt, "Mod1+"), (h.shift, "Shift+")] {
        if on {
            out.push_str(name);
        }
    }
    Some(out + &keysym(&h.code)?)
}

fn gnome_combo(h: &Hotkey) -> Option<String> {
    let mut out = String::new();
    for (on, name) in [(h.cmd, "<Super>"), (h.ctrl, "<Control>"), (h.alt, "<Alt>"), (h.shift, "<Shift>")] {
        if on {
            out.push_str(name);
        }
    }
    Some(out + &keysym(&h.code)?)
}

const SERVICE: &str = "io.vectorapp.Overlay";
const PATH: &str = "/io/vectorapp/Overlay";

/// What the desktop runs when its shortcut is pressed.
fn press_command() -> String {
    format!("dbus-send --session --type=method_call --dest={SERVICE} {PATH} {SERVICE}.Press")
}

struct Presses(Box<dyn Fn() + Send + Sync>);

#[zbus::interface(name = "io.vectorapp.Overlay")]
impl Presses {
    fn press(&self) {
        (self.0)();
    }
}

/// Answers the desktop's shortcut with `on_press`, for the life of the connection returned.
pub fn serve(on_press: impl Fn() + Send + Sync + 'static) -> Option<zbus::blocking::Connection> {
    zbus::blocking::connection::Builder::session()
        .and_then(|b| b.serve_at(PATH, Presses(Box::new(on_press))))
        .and_then(|b| b.name(SERVICE))
        .and_then(|b| b.build())
        .map_err(|e| log::warn!("overlay shortcut service: {e}"))
        .ok()
}

const MEDIA_KEYS: &str = "org.gnome.settings-daemon.plugins.media-keys";
const GNOME_PATH: &str = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/vector-overlay/";

fn gsettings(args: &[&str]) -> Option<String> {
    let out = Command::new("gsettings").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The quoted paths in a GVariant string array.
fn paths(list: &str) -> Vec<String> {
    list.split('\'').skip(1).step_by(2).map(str::to_string).collect()
}

fn path_list(paths: &[String]) -> String {
    let quoted: Vec<String> = paths.iter().map(|p| format!("'{p}'")).collect();
    format!("[{}]", quoted.join(", "))
}

fn gnome_bind(combo: Option<&str>) {
    let Some(list) = gsettings(&["get", MEDIA_KEYS, "custom-keybindings"]) else { return };
    let mut all = paths(&list);
    let had = all.iter().any(|p| p == GNOME_PATH);
    all.retain(|p| p != GNOME_PATH);
    let entry = format!("{MEDIA_KEYS}.custom-keybinding:{GNOME_PATH}");
    if let Some(combo) = combo {
        gsettings(&["set", &entry, "name", "Vector overlay"]); // i18n-exempt: desktop settings entry
        gsettings(&["set", &entry, "command", &press_command()]);
        gsettings(&["set", &entry, "binding", combo]);
        all.push(GNOME_PATH.to_string());
    } else if had {
        for key in ["name", "command", "binding"] {
            gsettings(&["reset", &entry, key]);
        }
    } else {
        return;
    }
    gsettings(&["set", MEDIA_KEYS, "custom-keybindings", &path_list(&all)]);
}

/// The desktop shortcut held now.
static BOUND: Mutex<Option<String>> = Mutex::new(None);

/// Holds `key` as the desktop's shortcut while a native game is in front, or lets it go.
pub fn bind(key: Option<&Hotkey>) {
    let Some(desktop) = desktop() else { return };
    let want = key.map(desktop_key).and_then(|h| match desktop {
        Desktop::Sway => sway_combo(&h),
        Desktop::Gnome => gnome_combo(&h),
    });
    let mut bound = BOUND.lock().unwrap_or_else(|e| e.into_inner());
    if *bound == want {
        return;
    }
    match desktop {
        Desktop::Sway => {
            if let Some(old) = bound.as_deref() {
                sway(RUN_COMMAND, &format!("unbindsym {old}"));
            }
            if let Some(new) = want.as_deref() {
                sway(RUN_COMMAND, &format!("bindsym --no-repeat {new} exec {}", press_command()));
            }
        }
        Desktop::Gnome => gnome_bind(want.as_deref()),
    }
    *bound = want;
}

/// Drops a shortcut a run that didn't end cleanly left in GNOME's settings.
pub fn forget_stale() {
    if desktop() == Some(Desktop::Gnome) {
        gnome_bind(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: &str, shift: bool, ctrl: bool, alt: bool) -> Hotkey {
        Hotkey { code: code.into(), shift, ctrl, alt, cmd: false }
    }

    #[test]
    fn a_typing_key_gains_ctrl_as_a_desktop_shortcut() {
        assert_eq!(sway_combo(&desktop_key(&key("Backquote", true, false, false))).as_deref(), Some("Ctrl+Shift+grave"));
        assert_eq!(gnome_combo(&desktop_key(&key("KeyO", false, false, true))).as_deref(), Some("<Alt>o"));
        assert_eq!(gnome_combo(&desktop_key(&key("F9", false, false, false))).as_deref(), Some("F9"));
    }

    #[test]
    fn gnome_shortcut_paths_round_trip() {
        assert!(paths("@as []").is_empty());
        let two = vec!["/a/".to_string(), "/b/".to_string()];
        assert_eq!(paths(&path_list(&two)), two);
    }

    #[test]
    fn a_sway_tree_gives_a_window_its_rect_and_focus() {
        let tree = serde_json::json!({"nodes": [{"nodes": [], "floating_nodes": [{"pid": 7, "focused": true, "rect": {"x": 1, "y": 2, "width": 3, "height": 4}}]}]});
        assert_eq!(sway_window(&tree, 7), Some(Placed { frame: [1, 2, 3, 4], focused: true }));
        assert_eq!(sway_window(&tree, 8), None);
    }
}

//! Games running natively on Wayland: no X window stands for them, so the process is found by
//! itself, and the summon key goes through the desktop's own shortcuts, as an X grab hears nothing
//! while a Wayland window has the keyboard.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::sync::{Arc, Mutex};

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

/// The first process `is_game` names that draws on Wayland. `known` is tried first; the whole
/// of /proc is read only when `search` is set.
pub fn find(known: Option<u32>, search: bool, is_game: impl Fn(u32) -> bool) -> Option<u32> {
    let fits = |pid: u32| is_game(pid) && draws_on_wayland(pid);
    if let Some(pid) = known.filter(|&p| fits(p)) {
        return Some(pid);
    }
    if !search {
        return None;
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
        "Backquote" => "grave".into(), // i18n-exempt: desktop protocol
        "Minus" => "minus".into(), // i18n-exempt: desktop protocol
        "Equal" => "equal".into(), // i18n-exempt: desktop protocol
        "Tab" => "Tab".into(), // i18n-exempt: desktop protocol
        "Space" => "space".into(), // i18n-exempt: desktop protocol
        "BracketLeft" => "bracketleft".into(),
        "BracketRight" => "bracketright".into(),
        "Backslash" => "backslash".into(), // i18n-exempt: desktop protocol
        "Semicolon" => "semicolon".into(), // i18n-exempt: desktop protocol
        "Quote" => "apostrophe".into(), // i18n-exempt: desktop protocol
        "Comma" => "comma".into(), // i18n-exempt: desktop protocol
        "Period" => "period".into(), // i18n-exempt: desktop protocol
        "Slash" => "slash".into(), // i18n-exempt: desktop protocol
        c => match c.strip_prefix("Key") { // i18n-exempt: desktop protocol
            Some(k) => k.to_ascii_lowercase(),
            None => match c.strip_prefix("Digit") { // i18n-exempt: desktop protocol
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
    Hyprland,
    Gnome,
    Kde,
}

fn desktop() -> Option<Desktop> {
    if std::env::var_os("SWAYSOCK").is_some() {
        return Some(Desktop::Sway);
    }
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        return Some(Desktop::Hyprland);
    }
    let names = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let is = |want: &str| names.split(':').any(|n| n.eq_ignore_ascii_case(want));
    match () {
        _ if is("GNOME") => Some(Desktop::Gnome),
        _ if is("KDE") => Some(Desktop::Kde),
        _ => None,
    }
}

/// A desktop shortcut takes its keys from every window, not only the game: a key that types gains
/// Ctrl, so it can still be typed elsewhere.
pub fn desktop_key(h: &Hotkey) -> Hotkey {
    let mut h = h.clone();
    let function = h.code.len() > 1 && h.code.starts_with('F');
    if !function && !h.alt && !h.cmd {
        h.ctrl = true;
    }
    h
}

fn sway_combo(h: &Hotkey) -> Option<String> {
    let mut out = String::new();
    for (on, name) in [(h.cmd, "Mod4+"), (h.ctrl, "Ctrl+"), (h.alt, "Mod1+"), (h.shift, "Shift+")] { // i18n-exempt: desktop protocol
        if on {
            out.push_str(name);
        }
    }
    Some(out + &keysym(&h.code)?)
}

fn gnome_combo(h: &Hotkey) -> Option<String> {
    let mut out = String::new();
    for (on, name) in [(h.cmd, "<Super>"), (h.ctrl, "<Control>"), (h.alt, "<Alt>"), (h.shift, "<Shift>")] { // i18n-exempt: desktop protocol
        if on {
            out.push_str(name);
        }
    }
    Some(out + &keysym(&h.code)?)
}

fn hypr_combo(h: &Hotkey) -> Option<String> {
    let mods: Vec<&str> = [(h.cmd, "SUPER"), (h.ctrl, "CTRL"), (h.alt, "ALT"), (h.shift, "SHIFT")].into_iter().filter_map(|(on, name)| on.then_some(name)).collect();
    Some(format!("{}, {}", mods.join(" "), keysym(&h.code)?))
}

/// A request to Hyprland's control socket.
fn hypr(request: &str) -> Option<()> {
    let dir = std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("hypr").join(std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?);
    let mut s = UnixStream::connect(dir.join(".socket.sock")).ok()?;
    s.write_all(request.as_bytes()).ok()?;
    s.read_to_end(&mut Vec::new()).ok()?;
    Some(())
}

/// Qt's codes for `h`, as KDE's shortcut service takes them. A shifted mark may arrive as
/// itself or as what Shift makes of it, so both are asked for.
fn qt_keys(h: &Hotkey) -> Vec<i32> {
    let mods = [(h.shift, 0x0200_0000), (h.ctrl, 0x0400_0000), (h.alt, 0x0800_0000), (h.cmd, 0x1000_0000)];
    let mods = mods.into_iter().filter(|(on, _)| *on).fold(0, |m, (_, bit)| m | bit);
    let plain: &[i32] = match h.code.as_str() {
        "Backquote" if h.shift => &[0x60, 0x7e], // i18n-exempt: desktop protocol
        "Backquote" => &[0x60], // i18n-exempt: desktop protocol
        "Minus" => &[0x2d], // i18n-exempt: desktop protocol
        "Equal" => &[0x3d], // i18n-exempt: desktop protocol
        "Tab" => &[0x0100_0001], // i18n-exempt: desktop protocol
        "Space" => &[0x20], // i18n-exempt: desktop protocol
        "BracketLeft" => &[0x5b],
        "BracketRight" => &[0x5d],
        "Backslash" => &[0x5c], // i18n-exempt: desktop protocol
        "Semicolon" => &[0x3b], // i18n-exempt: desktop protocol
        "Quote" => &[0x27], // i18n-exempt: desktop protocol
        "Comma" => &[0x2c], // i18n-exempt: desktop protocol
        "Period" => &[0x2e], // i18n-exempt: desktop protocol
        "Slash" => &[0x2f], // i18n-exempt: desktop protocol
        c => {
            if let Some(k) = c.strip_prefix("Key").or_else(|| c.strip_prefix("Digit")) { // i18n-exempt: desktop protocol
                return k.bytes().next().map(|b| mods | i32::from(b)).into_iter().collect();
            }
            return c.strip_prefix('F').and_then(|n| n.parse::<i32>().ok()).map(|n| mods | (0x0100_0030 + n - 1)).into_iter().collect();
        }
    };
    let mut keys: Vec<i32> = plain.iter().map(|k| mods | k).collect();
    // Where Shift went into making the mark, KDE may report the mark without it.
    if h.code == "Backquote" && h.shift { // i18n-exempt: desktop protocol
        keys.push((mods & !0x0200_0000) | 0x7e);
    }
    keys
}

const KDE_SERVICE: &str = "org.kde.kglobalaccel";
const KDE_COMPONENT: &str = "vector-overlay";
const KDE_ACTION: [&str; 4] = [KDE_COMPONENT, "summon", "Vector", "Vector overlay"]; // i18n-exempt: desktop settings entry
/// Set as the shortcut present now, over whatever KDE remembered for it.
const KDE_SET: u32 = 2 | 4;

fn kde_bind(conn: &zbus::blocking::Connection, keys: Option<&[i32]>) {
    let call = |method: &str, body: &(dyn Fn() -> zbus::Result<zbus::Message> + '_)| {
        if let Err(e) = body() {
            log::warn!("overlay shortcut, KDE {method}: {e}");
        }
    };
    let dest = (Some(KDE_SERVICE), "/kglobalaccel", Some("org.kde.KGlobalAccel"));
    match keys {
        Some(keys) => {
            call("doRegister", &|| conn.call_method(dest.0, dest.1, dest.2, "doRegister", &(KDE_ACTION.as_slice(),)));
            call("setShortcut", &|| conn.call_method(dest.0, dest.1, dest.2, "setShortcut", &(KDE_ACTION.as_slice(), keys, KDE_SET)));
        }
        None => call("unregister", &|| conn.call_method(dest.0, dest.1, dest.2, "unregister", &(KDE_COMPONENT, "summon"))),
    }
}

/// Hears KDE say the shortcut was pressed.
fn kde_listen(conn: zbus::blocking::Connection, on_press: Arc<dyn Fn() + Send + Sync>) {
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.kde.kglobalaccel.Component")
        .and_then(|b| b.member("globalShortcutPressed"))
        .and_then(|b| b.arg(0, KDE_COMPONENT))
        .map(|b| b.build());
    let Ok(signals) = rule.and_then(|r| zbus::blocking::MessageIterator::for_match_rule(r, &conn, None)) else { return };
    let _ = std::thread::Builder::new().name("overlay-shortcut".into()).spawn(move || {
        for _ in signals.flatten() {
            on_press();
        }
    });
}

const SERVICE: &str = "io.vectorapp.Overlay";
const PATH: &str = "/io/vectorapp/Overlay";

/// What the desktop runs when its shortcut is pressed.
fn press_command() -> String {
    format!("dbus-send --session --type=method_call --dest={SERVICE} {PATH} {SERVICE}.Press") // i18n-exempt: desktop protocol
}

struct Presses(Arc<dyn Fn() + Send + Sync>);

#[zbus::interface(name = "io.vectorapp.Overlay")]
impl Presses {
    fn press(&self) {
        (self.0)();
    }
}

/// The connection KDE's shortcut is held on.
static BUS: Mutex<Option<zbus::blocking::Connection>> = Mutex::new(None);

/// Answers the desktop's shortcut with `on_press`, for as long as the app runs.
pub fn serve(on_press: impl Fn() + Send + Sync + 'static) {
    let on_press: Arc<dyn Fn() + Send + Sync> = Arc::new(on_press);
    let built = zbus::blocking::connection::Builder::session()
        .and_then(|b| b.serve_at(PATH, Presses(on_press.clone())))
        .and_then(|b| b.name(SERVICE))
        .and_then(|b| b.build());
    match built {
        Ok(conn) => {
            if desktop() == Some(Desktop::Kde) {
                kde_listen(conn.clone(), on_press);
            }
            *BUS.lock().unwrap_or_else(|e| e.into_inner()) = Some(conn);
        }
        Err(e) => log::warn!("overlay shortcut service: {e}"),
    }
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

/// The shortcut wanted now, and the one the desktop holds: apart, so asking never waits.
static WANT: Mutex<Option<Hotkey>> = Mutex::new(None);
static HELD: Mutex<Option<Hotkey>> = Mutex::new(None);

/// Holds `key` as the desktop's shortcut while a native game is in front, or lets it go.
pub fn bind(key: Option<&Hotkey>) {
    let want = key.map(desktop_key);
    {
        let mut cur = WANT.lock().unwrap_or_else(|e| e.into_inner());
        if *cur == want {
            return;
        }
        *cur = want;
    }
    // Some desktops are asked by running their tools: never on the UI thread.
    let _ = std::thread::Builder::new().name("overlay-bind".into()).spawn(apply);
}

/// Brings the desktop's shortcut up to what is wanted.
pub fn apply() {
    let Some(desktop) = desktop() else { return };
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    let want = WANT.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if *held == want {
        return;
    }
    match desktop {
        Desktop::Sway => {
            if let Some(old) = held.as_ref().and_then(sway_combo) {
                sway(RUN_COMMAND, &format!("unbindsym {old}")); // i18n-exempt: desktop protocol
            }
            if let Some(new) = want.as_ref().and_then(sway_combo) {
                sway(RUN_COMMAND, &format!("bindsym --no-repeat {new} exec {}", press_command())); // i18n-exempt: desktop protocol
            }
        }
        Desktop::Hyprland => {
            if let Some(old) = held.as_ref().and_then(hypr_combo) {
                hypr(&format!("keyword unbind {old}")); // i18n-exempt: desktop protocol
            }
            if let Some(new) = want.as_ref().and_then(hypr_combo) {
                hypr(&format!("keyword bind {new}, exec, {}", press_command())); // i18n-exempt: desktop protocol
            }
        }
        Desktop::Gnome => gnome_bind(want.as_ref().and_then(gnome_combo).as_deref()),
        Desktop::Kde => {
            if let Some(conn) = BUS.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                kde_bind(conn, want.as_ref().map(qt_keys).as_deref());
            }
        }
    }
    *held = want;
}

/// Whether the desktop is GNOME.
pub fn gnome() -> bool {
    desktop() == Some(Desktop::Gnome)
}

/// The keys the desktop's shortcut is wanted on now.
pub fn bound() -> Option<Hotkey> {
    WANT.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Drops a shortcut a run that didn't end cleanly left in GNOME's settings.
pub fn forget_stale() {
    if desktop() == Some(Desktop::Gnome) {
        let _ = std::thread::Builder::new().name("overlay-bind".into()).spawn(|| {
            let held = HELD.lock().unwrap_or_else(|e| e.into_inner());
            if held.is_none() {
                gnome_bind(None);
            }
        });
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
    fn hyprland_and_kde_take_the_same_keys() {
        let k = desktop_key(&key("Backquote", true, false, false));
        assert_eq!(hypr_combo(&k).as_deref(), Some("CTRL SHIFT, grave"));
        assert_eq!(qt_keys(&k), [0x0600_0060, 0x0600_007e, 0x0400_007e]);
        assert_eq!(qt_keys(&key("F1", false, false, false)), [0x0100_0030]);
        assert_eq!(qt_keys(&key("KeyO", false, false, true)), [0x0800_004f]);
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

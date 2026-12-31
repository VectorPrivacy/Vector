//! Games running natively on Wayland: no X window stands for them, so the process is found by
//! itself, and the summon key goes through the desktop's own shortcuts, as an X grab hears nothing
//! while a Wayland window has the keyboard.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::sync::{Arc, Mutex, OnceLock};

use super::{Trouble, shortcuts_linux as shortcuts};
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
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// In the desktop's own layout.
    pub frame: [i32; 4],
    pub focused: bool,
    /// The monitor it's on: the connector's name and its place in that layout.
    pub output: Option<(String, [i32; 4])>,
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
    sway_walk(node, pid, None)
}

fn sway_walk(node: &serde_json::Value, pid: u32, mut output: Option<(String, [i32; 4])>) -> Option<Placed> {
    let rect = |key: &str| {
        let n = |k: &str| node[key][k].as_i64().unwrap_or(0) as i32;
        [n("x"), n("y"), n("width"), n("height")]
    };
    if node["type"] == "output" {
        output = node["name"].as_str().map(|name| (name.to_string(), rect("rect")));
    }
    if node["pid"].as_u64() == Some(u64::from(pid)) {
        let [mut x, mut y, mut w, mut h] = rect("rect");
        // The window itself, inside its border.
        let [dx, dy, cw, ch] = rect("window_rect");
        if cw > 0 && ch > 0 {
            [x, y, w, h] = [x + dx, y + dy, cw, ch];
        }
        // A fullscreened floating window still reports where it floated.
        if node["fullscreen_mode"].as_i64() == Some(1)
            && let Some((_, screen)) = &output
        {
            [x, y, w, h] = *screen;
        }
        return Some(Placed { frame: [x, y, w, h], focused: node["focused"].as_bool() == Some(true), output });
    }
    ["nodes", "floating_nodes"].iter().filter_map(|k| node[*k].as_array()).flatten().find_map(|n| sway_walk(n, pid, output.clone()))
}

/// Asks Sway or Hyprland to close `pid`'s windows, as their close keys do. Other desktops give
/// no way to ask.
pub fn close_window(pid: u32) -> bool {
    // Sway's `kill` is a close request to the window, not a signal to its process.
    sway_run(&format!("[pid={pid}] kill")) // i18n-exempt: desktop protocol
        || hypr_ok(format!("dispatch closewindow pid:{pid}")) // i18n-exempt: desktop protocol
        || hypr_ok(format!("dispatch hl.dsp.window.close({{ window = \"pid:{pid}\" }})")) // i18n-exempt: desktop protocol
}

/// Hyprland's windows and monitors, from its `j/clients` and `j/monitors`.
pub fn hypr_tree() -> Option<(serde_json::Value, serde_json::Value)> {
    let ask = |q| serde_json::from_slice(&hypr(q)?).ok();
    Some((ask("j/clients")?, ask("j/monitors")?))
}

pub fn hypr_window((clients, monitors): &(serde_json::Value, serde_json::Value), pid: u32) -> Option<Placed> {
    let int = |v: &serde_json::Value| v.as_i64().unwrap_or(0) as i32;
    let client = clients.as_array()?.iter().filter(|c| c["pid"].as_u64() == Some(u64::from(pid))).min_by_key(|c| int(&c["focusHistoryID"]))?;
    let frame = [int(&client["at"][0]), int(&client["at"][1]), int(&client["size"][0]), int(&client["size"][1])];
    let output = monitors.as_array()?.iter().find(|m| m["id"] == client["monitor"]).and_then(|m| {
        let scale = m["scale"].as_f64().filter(|s| *s > 0.)?;
        let (mut w, mut h) = (m["width"].as_f64()?, m["height"].as_f64()?);
        // Odd transforms are the quarter turns.
        if int(&m["transform"]) % 2 == 1 {
            std::mem::swap(&mut w, &mut h);
        }
        let logical = [int(&m["x"]), int(&m["y"]), (w / scale).round() as i32, (h / scale).round() as i32];
        Some((m["name"].as_str()?.to_string(), logical))
    });
    Some(Placed { frame, focused: int(&client["focusHistoryID"]) == 0, output })
}

/// Whether the window of the program `pid` shows: its workspace is up on its monitor, and no
/// window focused since is drawn over it there.
pub fn hypr_on_screen((clients, monitors): &(serde_json::Value, serde_json::Value), pid: u32) -> bool {
    let ours = |c: &serde_json::Value| c["pid"].as_u64() == Some(u64::from(pid));
    // Lower is more recently focused; a window never focused has none.
    let rank = |c: &serde_json::Value| c["focusHistoryID"].as_i64().filter(|&r| r >= 0);
    let rect = |c: &serde_json::Value| [&c["at"][0], &c["at"][1], &c["size"][0], &c["size"][1]].map(|v| v.as_i64().unwrap_or(0));
    // Tiled windows are drawn under floating ones.
    let floating = |c: &serde_json::Value| c["floating"].as_bool() == Some(true);
    let full = |c: &serde_json::Value| c["fullscreen"].as_i64().is_some_and(|f| f > 0);
    let Some(clients) = clients.as_array() else { return false };
    let Some(game) = clients.iter().filter(|c| ours(c) && rank(c).is_some()).min_by_key(|c| rank(c)) else { return false };
    let Some(monitor) = monitors.as_array().and_then(|m| m.iter().find(|m| m["id"] == game["monitor"])) else { return false };
    let workspace = &game["workspace"]["id"];
    let special = &monitor["specialWorkspace"]["id"];
    let up = if special.as_i64().is_some_and(|id| id != 0) { workspace == special } else { *workspace == monitor["activeWorkspace"]["id"] };
    let [x, y, w, h] = rect(game);
    up && !clients.iter().any(|c| {
        let [cx, cy, cw, ch] = rect(c);
        let above = floating(c) || full(c) || !floating(game);
        !ours(c) && above && c["workspace"]["id"] == *workspace && rank(c).is_some_and(|r| Some(r) < rank(game)) && cx < x + w && x < cx + cw && cy < y + h && y < cy + ch
    })
}

/// `frame`, on the monitor at `from` in the desktop's layout, in the X server's pixels where that
/// monitor is at `to`. XWayland need not lay monitors out as the desktop does.
pub fn onto_x([x, y, w, h]: [i32; 4], from: [i32; 4], to: [i32; 4]) -> [i32; 4] {
    let across = |v: i32| (i64::from(v) * i64::from(to[2]) / i64::from(from[2].max(1))) as i32;
    let down = |v: i32| (i64::from(v) * i64::from(to[3]) / i64::from(from[3].max(1))) as i32;
    [to[0] + across(x - from[0]), to[1] + down(y - from[1]), across(w), down(h)]
}

/// The keysym name of a W3C `code`.
pub fn keysym(code: &str) -> Option<String> {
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
pub enum Desktop {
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

/// A request to Hyprland's control socket, and its answer.
pub fn hypr(request: &str) -> Option<Vec<u8>> {
    let dir = std::path::PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join("hypr").join(std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?);
    let mut s = UnixStream::connect(dir.join(".socket.sock")).ok()?;
    s.write_all(request.as_bytes()).ok()?;
    let mut reply = Vec::new();
    s.read_to_end(&mut reply).ok()?;
    Some(reply)
}

/// Whether a `GDK_SCALE` in the environment speaks for the screen X windows are on. On Wayland
/// the desktop scales XWayland itself or says so in the X settings, so one left set for another
/// program only doubles the overlay. Hyprland can leave XWayland unscaled with nothing but the
/// variable to say by how much.
pub fn gdk_scale_is_meant() -> bool {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return true;
    }
    let ask = |q| serde_json::from_slice::<serde_json::Value>(&hypr(q)?).ok();
    let unscaled = ask("j/getoption xwayland:force_zero_scaling").is_some_and(|o| o["int"] == 1 || o["bool"] == true); // i18n-exempt: desktop protocol
    unscaled && ask("j/monitors").is_some_and(|m| m.as_array().is_some_and(|m| m.iter().any(|m| m["scale"].as_f64().is_some_and(|s| s > 1.))))
}

/// Qt's codes for `h`, as KDE's shortcut service takes them. A shifted mark may arrive as
/// itself or as what Shift makes of it, so both are asked for.
pub fn qt_keys(h: &Hotkey) -> Vec<i32> {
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

pub const KDE_SERVICE: &str = "org.kde.kglobalaccel";
pub const KDE_COMPONENT: &str = "vector-overlay";
const KDE_ACTION: [&str; 4] = [KDE_COMPONENT, "summon", "Vector", "Vector overlay"]; // i18n-exempt: desktop settings entry
/// Set as the shortcut present now, over whatever KDE remembered for it.
const KDE_SET: u32 = 2 | 4;

/// Whether KDE now holds (or has let go of) the shortcut.
fn kde_bind(conn: &zbus::blocking::Connection, keys: Option<&[i32]>) -> bool {
    let call = |method: &str, reply: zbus::Result<zbus::Message>| reply.inspect_err(|e| log::warn!("overlay shortcut, KDE {method}: {e}")).ok();
    let dest = (Some(KDE_SERVICE), "/kglobalaccel", Some("org.kde.KGlobalAccel"));
    match keys {
        Some(keys) => {
            call("doRegister", conn.call_method(dest.0, dest.1, dest.2, "doRegister", &(KDE_ACTION.as_slice(),)));
            // The answer is what KDE actually assigned: nothing, where the keys weren't free.
            let set = call("setShortcut", conn.call_method(dest.0, dest.1, dest.2, "setShortcut", &(KDE_ACTION.as_slice(), keys, KDE_SET)));
            set.and_then(|m| m.body().deserialize::<Vec<i32>>().ok()).is_some_and(|got| got.iter().any(|k| *k != 0))
        }
        None => call("unregister", conn.call_method(dest.0, dest.1, dest.2, "unregister", &(KDE_COMPONENT, "summon"))).is_some(),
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

pub const SERVICE: &str = "io.vectorapp.Overlay";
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

pub const MEDIA_KEYS: &str = "org.gnome.settings-daemon.plugins.media-keys";
pub const GNOME_PATH: &str = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/vector-overlay/";

pub fn gsettings(args: &[&str]) -> Option<String> {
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

/// Whether GNOME's settings now say what was asked.
fn gnome_bind(combo: Option<&str>) -> bool {
    let Some(list) = gsettings(&["get", MEDIA_KEYS, "custom-keybindings"]) else { return false };
    let mut all = paths(&list);
    let had = all.iter().any(|p| p == GNOME_PATH);
    all.retain(|p| p != GNOME_PATH);
    let entry = format!("{MEDIA_KEYS}.custom-keybinding:{GNOME_PATH}");
    let mut ok = true;
    if let Some(combo) = combo {
        ok &= gsettings(&["set", &entry, "name", "Vector overlay"]).is_some(); // i18n-exempt: desktop settings entry
        ok &= gsettings(&["set", &entry, "command", &press_command()]).is_some();
        ok &= gsettings(&["set", &entry, "binding", combo]).is_some();
        all.push(GNOME_PATH.to_string());
    } else if had {
        for key in ["name", "command", "binding"] {
            gsettings(&["reset", &entry, key]);
        }
    } else {
        return true;
    }
    gsettings(&["set", MEDIA_KEYS, "custom-keybindings", &path_list(&all)]).is_some() && ok
}

/// Whether Sway took every command in `payload`.
fn sway_run(payload: &str) -> bool {
    let reply = sway(RUN_COMMAND, payload).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok());
    reply.as_ref().and_then(|r| r.as_array()).is_some_and(|r| r.iter().all(|c| c["success"] == true))
}

/// The keys that can't be had, as last looked, and who to tell when that changes.
static TROUBLE: Mutex<Vec<(Hotkey, Trouble)>> = Mutex::new(Vec::new());
static CHANGED: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

pub fn on_trouble(changed: impl Fn() + Send + Sync + 'static) {
    let _ = CHANGED.set(Box::new(changed));
}

pub fn trouble(key: &Hotkey) -> Option<Trouble> {
    TROUBLE.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(k, _)| k == key).map(|(_, t)| t.clone())
}

pub fn set_trouble(key: &Hotkey, to: Option<Trouble>) {
    {
        let mut all = TROUBLE.lock().unwrap_or_else(|e| e.into_inner());
        if all.iter().find(|(k, _)| k == key).map(|(_, t)| t) == to.as_ref() {
            return;
        }
        all.retain(|(k, _)| k != key);
        all.extend(to.map(|t| (key.clone(), t)));
    }
    if let Some(changed) = CHANGED.get() {
        changed();
    }
}

fn holder(desktop: Desktop, key: &Hotkey) -> Option<String> {
    let bus = BUS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    shortcuts::holder(desktop, bus.as_ref(), key, crate::overlay::keys::x_keycode(&key.code))
}

/// Looks again at who holds each of `keys`, off the UI thread, then binds what has come free.
pub fn check(keys: Vec<Hotkey>) {
    let Some(desktop) = desktop() else { return };
    let _ = std::thread::Builder::new().name("overlay-bind".into()).spawn(move || {
        for key in &keys {
            match holder(desktop, key) {
                Some(by) => set_trouble(key, Some(Trouble::Taken(Some(by)))),
                // Only a clash is cleared here: a refusal stands until the keys are asked for again.
                None if matches!(trouble(key), Some(Trouble::Taken(_))) && self::session() => set_trouble(key, None),
                None => {}
            }
        }
        apply();
    });
}

/// The shortcut wanted now, and the one the desktop holds: apart, so asking never waits.
static WANT: Mutex<Option<Hotkey>> = Mutex::new(None);
static HELD: Mutex<Option<Hotkey>> = Mutex::new(None);

/// Holds `key` as the desktop's shortcut while a native game is in front, or lets it go.
pub fn bind(key: Option<&Hotkey>) {
    let want = key.cloned();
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

/// Brings the desktop's shortcut up to what is wanted. Keys someone else holds are left alone.
pub fn apply() {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    let want = WANT.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if *held == want {
        return;
    }
    let Some(desktop) = desktop() else {
        if let Some(key) = &want {
            set_trouble(key, Some(Trouble::Refused));
        }
        return;
    };
    if let Some(old) = held.take() {
        match desktop {
            Desktop::Sway => {
                if let Some(old) = sway_combo(&old) {
                    sway_run(&format!("unbindsym {old}")); // i18n-exempt: desktop protocol
                }
            }
            Desktop::Hyprland => {
                if let Some(old) = hypr_combo(&old) {
                    hypr_unbind(&old);
                }
            }
            Desktop::Gnome => {
                gnome_bind(None);
            }
            Desktop::Kde => {
                if let Some(conn) = BUS.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                    kde_bind(conn, None);
                }
            }
        }
    }
    let Some(key) = want else { return };
    if let Some(by) = holder(desktop, &key) {
        set_trouble(&key, Some(Trouble::Taken(Some(by))));
        return;
    }
    // Without the service, the desktop's press would reach nobody.
    let bus = BUS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let ok = bus.is_some_and(|bus| match desktop {
        Desktop::Sway => sway_combo(&key).is_some_and(|new| sway_run(&format!("bindsym --no-repeat {new} exec {}", press_command()))), // i18n-exempt: desktop protocol
        Desktop::Hyprland => hypr_combo(&key).is_some_and(|new| hypr_bind(&new)),
        Desktop::Gnome => gnome_combo(&key).is_some_and(|new| gnome_bind(Some(&new))),
        Desktop::Kde => kde_bind(&bus, Some(&qt_keys(&key))),
    });
    set_trouble(&key, (!ok).then_some(Trouble::Refused));
    if ok {
        *held = Some(key);
    }
}

fn hypr_ok(request: String) -> bool {
    hypr(&request).is_some_and(|r| r == b"ok")
}

/// `combo` as a Lua config writes it; such a Hyprland refuses `keyword`.
fn hypr_lua_keys(combo: &str) -> String {
    combo.replace(',', " ").split_whitespace().collect::<Vec<_>>().join(" + ")
}

fn hypr_bind(combo: &str) -> bool {
    static RELOADS: std::sync::Once = std::sync::Once::new();
    let command = press_command();
    let ok = hypr_ok(format!("keyword bind {combo}, exec, {command}")) // i18n-exempt: desktop protocol
        || hypr_ok(format!("eval hl.bind(\"{}\", hl.dsp.exec_cmd([[{command}]]), {{ description = \"{SERVICE}\" }})", hypr_lua_keys(combo))); // i18n-exempt: desktop protocol
    if ok {
        RELOADS.call_once(|| {
            crate::capture::cast_linux::hypr::on_reload(|| {
                HELD.lock().unwrap_or_else(|e| e.into_inner()).take();
                apply();
            })
        });
    }
    ok
}

fn hypr_unbind(combo: &str) {
    if !hypr_ok(format!("keyword unbind {combo}")) { // i18n-exempt: desktop protocol
        hypr_ok(format!("eval hl.unbind(\"{}\")", hypr_lua_keys(combo))); // i18n-exempt: desktop protocol
    }
}

/// Whether the desktop is GNOME.
pub fn gnome() -> bool {
    desktop() == Some(Desktop::Gnome)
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
    fn a_shortcut_is_asked_for_as_chosen() {
        assert_eq!(sway_combo(&key("Backquote", true, true, false)).as_deref(), Some("Ctrl+Shift+grave"));
        assert_eq!(gnome_combo(&key("KeyO", false, false, true)).as_deref(), Some("<Alt>o"));
        assert_eq!(gnome_combo(&key("F9", false, false, false)).as_deref(), Some("F9"));
    }

    #[test]
    fn hyprland_and_kde_take_the_same_keys() {
        let k = key("Backquote", true, true, false);
        assert_eq!(hypr_combo(&k).as_deref(), Some("CTRL SHIFT, grave"));
        assert_eq!(hypr_lua_keys("CTRL SHIFT, grave"), "CTRL + SHIFT + grave");
        assert_eq!(hypr_lua_keys(", F9"), "F9");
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
        assert_eq!(sway_window(&tree, 7), Some(Placed { frame: [1, 2, 3, 4], focused: true, output: None }));
        assert_eq!(sway_window(&tree, 8), None);
        let under = serde_json::json!({"nodes": [{"type": "output", "name": "DP-1", "rect": {"x": -5, "y": 0, "width": 10, "height": 20}, "nodes": [{"pid": 7, "rect": {}}]}]});
        assert_eq!(sway_window(&under, 7).and_then(|p| p.output), Some(("DP-1".to_string(), [-5, 0, 10, 20])));
        let full = serde_json::json!({"type": "output", "name": "DP-1", "rect": {"x": 800, "y": 400, "width": 10, "height": 20}, "floating_nodes": [{"pid": 7, "fullscreen_mode": 1, "rect": {"x": 900, "y": 900, "width": 10, "height": 20}}]});
        assert_eq!(sway_window(&full, 7).map(|p| p.frame), Some([800, 400, 10, 20]));
        let bordered = serde_json::json!({"pid": 7, "rect": {"x": 10, "y": 20, "width": 104, "height": 80}, "window_rect": {"x": 2, "y": 0, "width": 100, "height": 78}});
        assert_eq!(sway_window(&bordered, 7).map(|p| p.frame), Some([12, 20, 100, 78]));
    }

    #[test]
    fn a_hyprland_game_shows_until_its_workspace_leaves_or_it_is_covered() {
        let window = |pid: u32, ws: i32, at: i32, rank: i32| serde_json::json!({"pid": pid, "at": [at, 0], "size": [100, 100], "monitor": 0, "workspace": {"id": ws}, "focusHistoryID": rank});
        let up = |ws: i32, special: i32| serde_json::json!([{"id": 0, "activeWorkspace": {"id": ws}, "specialWorkspace": {"id": special}}]);
        let on = |clients: Vec<serde_json::Value>, monitors: serde_json::Value| hypr_on_screen(&(serde_json::Value::Array(clients), monitors), 7);
        // Focused on another monitor, or beside it.
        assert!(on(vec![window(7, 1, 0, 1), window(8, 2, 100, 0)], up(1, 0)));
        assert!(on(vec![window(7, 1, 0, 1), window(8, 1, 100, 0)], up(1, 0)));
        assert!(!on(vec![window(7, 1, 0, 1), window(8, 1, 50, 0)], up(1, 0)));
        assert!(on(vec![window(7, 1, 0, 0), window(8, 1, 50, 1)], up(1, 0)));
        assert!(!on(vec![window(7, 1, 0, 0)], up(2, 0)));
        assert!(!on(vec![window(7, 1, 0, 0)], up(1, -98)));
        assert!(on(vec![window(7, -98, 0, 0)], up(1, -98)));
        assert!(!on(vec![window(8, 1, 0, 0)], up(1, 0)));
        // A floating game stays above the tiled window behind it.
        let mut game = window(7, 1, 0, 1);
        game["floating"] = true.into();
        assert!(on(vec![game.clone(), window(8, 1, 50, 0)], up(1, 0)));
        let mut full = window(8, 1, 50, 0);
        full["fullscreen"] = 2.into();
        assert!(!on(vec![game, full], up(1, 0)));
    }

    #[test]
    fn a_hyprland_window_lands_on_the_same_spot_of_xwaylands_monitor() {
        let tree = (
            serde_json::json!([{"pid": 7, "at": [-1500, -700], "size": [800, 500], "monitor": 0, "focusHistoryID": 0}]),
            serde_json::json!([{"id": 0, "name": "DP-1", "x": -1600, "y": -800, "width": 2560, "height": 1600, "scale": 1.0, "transform": 1}]),
        );
        let placed = hypr_window(&tree, 7).unwrap();
        assert!(placed.focused);
        let (name, from) = placed.output.unwrap();
        assert_eq!((name.as_str(), from), ("DP-1", [-1600, -800, 1600, 2560]));
        assert_eq!(onto_x(placed.frame, from, [0, 0, 1600, 2560]), [100, 100, 800, 500]);
        // XWayland at the panel's own pixels, on a desktop scaled by 2.
        assert_eq!(onto_x([10, 20, 30, 40], [0, 0, 960, 540], [1920, 0, 1920, 1080]), [1940, 40, 60, 80]);
    }
}

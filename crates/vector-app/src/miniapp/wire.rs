//! The pipe between the app and its Linux webview host process: a JSON header and a raw body
//! per frame, each length-prefixed, so served files cross without an encoding pass.

use std::io::{self, Read, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Open {
    pub label: String,
    pub title: String,
    pub url: String,
    pub init: String,
    pub farewell: String,
    pub proxy: Option<(String, u16)>,
    pub isolated: Option<Isolated>,
}

#[derive(Serialize, Deserialize)]
pub struct Isolated {
    pub data_dir: PathBuf,
    pub boot_url: String,
    pub sink: String,
    /// Hosts the null proxy lets through: the app's own origin and the realtime socket.
    pub bypass: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub enum ToHost {
    Open(Open),
    Player { label: String, title: String, url: String, size: (f32, f32), init: String, hidden: bool },
    Focus { label: String, navigate: Option<String> },
    Eval { label: String, js: String },
    Destroy { label: String },
    Close { label: String },
    /// Answers `FromHost::Serve`; the body travels in the frame.
    Reply { id: u64, status: u16, headers: Vec<(String, String)> },
    /// The game overlay over window `label`: frames arrive in `shm`, and each of `keys` (a W3C
    /// code and the modifiers held with it) is taken before the page can see it.
    Overlay { label: String, shm: String, keys: Vec<(String, u8)> },
    /// A frame landed in the overlay's shared memory: `size` the whole, `damage` what changed,
    /// `ink` the box holding everything not clear (empty when nothing shows).
    OverlayFrame { label: String, size: (u32, u32), scale: f32, damage: [u32; 4], ink: [u32; 4] },
    /// Open takes all input; closed, the game does.
    OverlayInput { label: String, open: bool },
    /// A button showing while the overlay is closed, as `[x, y, w, h]` in device pixels: presses
    /// there are the overlay's.
    OverlayPress { label: String, area: Option<[f32; 4]> },
    /// The controller's pointer as `[x, y, diameter, border]` in device pixels, drawn by the host:
    /// moving it then costs no overlay frame.
    Cursor { label: String, at: Option<[f32; 4]> },
    /// Instant replay: `None` stops it and frees its memory.
    Replay { label: String, spec: Option<ReplaySpec> },
    /// The replay as an MP4 at `path`; a PNG of the game at `path`.
    SaveClip { id: u64, label: String, path: String },
    /// The window the desktop remembers for game `label`, so it isn't asked for again.
    CastToken { label: String, token: String },
    Screenshot { id: u64, label: String, path: String },
    /// A program's overlay, over X11 window `xid` at `frame` (x, y, w, h on the root window):
    /// `front` while the game is the active window, when it shows and holds its keys; `under`
    /// is the lowest other window over the game (0 for none), which the overlay stays below.
    Program { label: String, xid: u32, frame: [i32; 4], front: bool, under: u32 },
    ProgramGone { label: String },
    /// The overlay over a Mini App that stays open was turned off.
    OverlayGone { label: String },
}

impl ToHost {
    /// The window a message is about.
    pub fn label(&self) -> Option<&str> {
        match self {
            ToHost::Open(o) => Some(&o.label),
            ToHost::Player { label, .. }
            | ToHost::Focus { label, .. }
            | ToHost::Eval { label, .. }
            | ToHost::Destroy { label }
            | ToHost::Close { label }
            | ToHost::Overlay { label, .. }
            | ToHost::OverlayFrame { label, .. }
            | ToHost::OverlayInput { label, .. }
            | ToHost::OverlayPress { label, .. }
            | ToHost::OverlayGone { label }
            | ToHost::Cursor { label, .. }
            | ToHost::Replay { label, .. }
            | ToHost::SaveClip { label, .. }
            | ToHost::Screenshot { label, .. }
            | ToHost::CastToken { label, .. }
            | ToHost::Program { label, .. }
            | ToHost::ProgramGone { label } => Some(label),
            ToHost::Reply { .. } => None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplaySpec {
    pub secs: u32,
    pub max: (u32, u32),
    pub fps: u32,
    pub kbps: u32,
}

/// Modifier bits in [`Input`].
pub const SHIFT: u8 = 1;
pub const CTRL: u8 = 2;
pub const ALT: u8 = 4;
pub const SUPER: u8 = 8;

/// Input over the overlay, in its logical pixels.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Input {
    Move { x: f32, y: f32, mods: u8, held: Option<u8> },
    Down { x: f32, y: f32, button: u8, clicks: u8, mods: u8 },
    Up { x: f32, y: f32, button: u8, mods: u8 },
    Scroll { x: f32, y: f32, dx: f32, dy: f32, precise: bool, mods: u8 },
    Key { down: bool, key: String, text: Option<String>, mods: u8, held: bool },
    Leave { x: f32, y: f32 },
}

#[derive(Serialize, Deserialize)]
pub enum FromHost {
    Ipc { label: String, body: String },
    Closed { label: String },
    /// Game `label`'s window took the keyboard, or lost it.
    Front { label: String, on: bool },
    Failed { label: String, error: String },
    Player { body: String },
    Browse { url: String },
    /// A `webxdc://` request; the body travels in the frame.
    Serve { id: u64, label: String, method: String, uri: String, headers: Vec<(String, String)> },
    /// One of the overlay's keys (by its place in `keys`), caught before the page.
    Hotkey { label: String, which: u8 },
    /// Another program holds one of the overlay's keys (by its place in `keys`).
    KeyTaken { which: u8 },
    /// The open overlay lost the keyboard to another window: shut it.
    Dismiss { label: String },
    /// Input for the open overlay.
    OverlayInput { label: String, input: Input },
    /// The game's area changed: the overlay renders at this size.
    OverlaySize { label: String, size: (f32, f32), scale: f32 },
    /// The last frame is on screen: the shared memory may take the next.
    OverlayShown { label: String },
    /// What the desktop remembers game `label`'s window by from now on.
    CastToken { label: String, token: String },
    /// A clip or screenshot was written (or not, with why).
    Saved { id: u64, secs: u32, error: Option<String> },
}

pub fn write<T: Serialize>(w: &mut impl Write, msg: &T, body: &[u8]) -> io::Result<()> {
    let head = serde_json::to_vec(msg).map_err(io::Error::other)?;
    w.write_all(&(head.len() as u32).to_le_bytes())?;
    w.write_all(&head)?;
    w.write_all(&(body.len() as u32).to_le_bytes())?;
    w.write_all(body)?;
    w.flush()
}

pub fn read<T: for<'de> Deserialize<'de>>(r: &mut impl Read) -> io::Result<(T, Vec<u8>)> {
    let head = chunk(r)?;
    let msg = serde_json::from_slice(&head).map_err(io::Error::other)?;
    Ok((msg, chunk(r)?))
}

fn chunk(r: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len)?;
    let mut buf = vec![0u8; u32::from_le_bytes(len) as usize];
    r.read_exact(&mut buf)?;
    Ok(buf)
}

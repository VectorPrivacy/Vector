//! The game overlay over a Linux Mini App window. An offscreen GPUI window renders it; each
//! frame reaches the helper through shared memory, which draws it over the page and hands
//! input back. One frame is in flight at a time: frames drawn meanwhile fold into the next.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use futures::StreamExt;
use futures::channel::{mpsc, oneshot};
use gpui::{
    App, AppContext, Bounds, DevicePixels, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseExitEvent,
    MouseMoveEvent, MouseUpEvent, NavigationDirection, OffscreenFrame, PlatformInput, ScrollDelta, ScrollEvent, TouchPhase, WindowBounds,
    WindowHandle, WindowKind, WindowOptions, point, px, size,
};

use super::host::send;
use super::wire::{self, FromHost, Input, ReplaySpec, ToHost};
use crate::overlay::{Game, Host, Overlay};

/// A helper that never says a frame showed (a hidden window) holds the next no longer than this.
const SHOWN_WAIT: Duration = Duration::from_millis(250);

static NOTES: Mutex<Option<mpsc::UnboundedSender<FromHost>>> = Mutex::new(None);

/// From the helper's reader thread: on to the UI thread.
pub(super) fn note(msg: FromHost) {
    if let Ok(tx) = NOTES.lock()
        && let Some(tx) = tx.as_ref()
    {
        let _ = tx.unbounded_send(msg);
    }
}

struct Shm {
    path: PathBuf,
    map: memmap2::MmapMut,
}

impl Shm {
    fn new(bytes: usize) -> std::io::Result<Shm> {
        use std::os::unix::fs::OpenOptionsExt;
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = if std::path::Path::new("/dev/shm").is_dir() { PathBuf::from("/dev/shm") } else { std::env::temp_dir() };
        let path = dir.join(format!("vector-overlay-{}-{n}", std::process::id()));
        let file = std::fs::OpenOptions::new().read(true).write(true).create_new(true).mode(0o600).open(&path)?;
        file.set_len(bytes as u64)?;
        // SAFETY: a private file of this process's; the helper only reads it.
        let map = unsafe { memmap2::MmapMut::map_mut(&file)? };
        Ok(Shm { path, map })
    }
}

impl Drop for Shm {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

#[derive(Default)]
struct Pipe {
    label: String,
    shm: Option<Shm>,
    /// Replaced memory the helper may still read until its next frame shows.
    retired: Vec<Shm>,
    size: (u32, u32),
    scale: f32,
    /// The helper has said how big the game is: frames before that would be the wrong size.
    sized: bool,
    in_flight: Option<Instant>,
    /// A frame drawn while one was in flight: the whole picture and what changed since the last sent.
    held: Option<((u32, u32), [u32; 4])>,
    held_pixels: Vec<u8>,
}

/// The box round every pixel that isn't clear, as `[x, y, w, h]`; all zero for a clear frame.
fn ink(pixels: &[u8], size: (u32, u32)) -> [u32; 4] {
    let (w, h) = (size.0 as usize, size.1 as usize);
    let row = |y: usize| &pixels[y * w * 4..(y + 1) * w * 4];
    let inked = |r: &[u8]| r.chunks_exact(4).position(|p| p[3] != 0);
    let Some(top) = (0..h).find(|&y| inked(row(y)).is_some()) else { return [0; 4] };
    let bottom = (top..h).rev().find(|&y| inked(row(y)).is_some()).unwrap_or(top);
    let (mut left, mut right) = (w, 0);
    for y in top..=bottom {
        let r = row(y);
        if let Some(x) = inked(&r[..left.min(w) * 4]) {
            left = x;
        }
        if let Some(x) = r[right * 4..].chunks_exact(4).rposition(|p| p[3] != 0) {
            right = right + x + 1;
        }
    }
    [left as u32, top as u32, right.saturating_sub(left) as u32, (bottom + 1 - top) as u32]
}

impl Pipe {
    fn frame(&mut self, f: OffscreenFrame<'_>) {
        if !self.sized {
            return;
        }
        let size = (f.width, f.height);
        if self.in_flight.is_some_and(|at| at.elapsed() < SHOWN_WAIT) {
            let damage = match self.held {
                Some((s, d)) if s == size => union(d, f.damage),
                Some(_) => [0, 0, size.0, size.1],
                None => f.damage,
            };
            // A held frame already has all but what this one changed.
            if self.held.is_some_and(|(s, _)| s == size) && self.held_pixels.len() == f.pixels.len() {
                copy_rect(&mut self.held_pixels, f.pixels, size, f.damage);
            } else {
                self.held_pixels.clear();
                self.held_pixels.extend_from_slice(f.pixels);
            }
            self.held = Some((size, damage));
            return;
        }
        self.send(f.pixels, size, f.damage);
    }

    fn send(&mut self, pixels: &[u8], size: (u32, u32), damage: [u32; 4]) {
        let need = size.0 as usize * size.1 as usize * 4;
        if pixels.len() < need {
            return;
        }
        let mut damage = if self.size == size { damage } else { [0, 0, size.0, size.1] };
        if self.shm.as_ref().is_none_or(|s| s.map.len() < need) {
            // Room for a little growth, so a window dragged larger doesn't remap every frame.
            let Ok(shm) = Shm::new(need + need / 4) else { return };
            send(&ToHost::Overlay { label: self.label.clone(), shm: shm.path.to_string_lossy().into_owned(), keys: keys() });
            if let Some(old) = self.shm.replace(shm) {
                self.retired.push(old);
            }
            damage = [0, 0, size.0, size.1];
        }
        let shm = self.shm.as_mut().expect("made above");
        copy_rect(&mut shm.map, pixels, size, damage);
        self.size = size;
        let ink = ink(pixels, size);
        send(&ToHost::OverlayFrame { label: self.label.clone(), size, scale: self.scale, damage, ink });
        self.in_flight = Some(Instant::now());
    }

    fn shown(&mut self) {
        self.in_flight = None;
        self.retired.clear();
        if let Some((size, damage)) = self.held.take() {
            let pixels = std::mem::take(&mut self.held_pixels);
            self.send(&pixels, size, damage);
            self.held_pixels = pixels;
        }
    }
}

/// Copies `rect` of one `size` picture of 4-byte pixels onto another.
fn copy_rect(to: &mut [u8], from: &[u8], size: (u32, u32), rect: [u32; 4]) {
    let (width, height) = (size.0 as usize, size.1 as usize);
    let stride = width * 4;
    let [x, y, w, h] = rect.map(|v| v as usize);
    let (x, w) = (x.min(width), w.min(width - x.min(width)));
    for row in y..(y + h).min(height) {
        let at = row * stride + x * 4;
        to[at..at + w * 4].copy_from_slice(&from[at..at + w * 4]);
    }
}

fn union(a: [u32; 4], b: [u32; 4]) -> [u32; 4] {
    if a[2] == 0 || a[3] == 0 {
        return b;
    }
    if b[2] == 0 || b[3] == 0 {
        return a;
    }
    let (x0, y0) = (a[0].min(b[0]), a[1].min(b[1]));
    let (x1, y1) = ((a[0] + a[2]).max(b[0] + b[2]), (a[1] + a[3]).max(b[1] + b[3]));
    [x0, y0, x1 - x0, y1 - y0]
}

fn mods_of(k: &crate::overlay::layout::Hotkey) -> u8 {
    (if k.shift { wire::SHIFT } else { 0 }) | (if k.ctrl { wire::CTRL } else { 0 }) | (if k.alt { wire::ALT } else { 0 }) | (if k.cmd { wire::SUPER } else { 0 })
}

/// The shortcuts the helper takes before the page, in [`crate::overlay::keys`]'s order.
fn keys() -> Vec<(String, u8)> {
    crate::overlay::keys().iter().map(|(_, h)| (h.code.clone(), mods_of(h))).collect()
}

struct Live {
    handle: WindowHandle<Overlay>,
    pipe: Rc<RefCell<Pipe>>,
}

thread_local! {
    static LIVE: RefCell<HashMap<String, Live>> = RefCell::new(HashMap::new());
    /// Games whose window has the keyboard, overlaid or not.
    static ACTIVE: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    /// Overlays open, which hold the keyboard themselves.
    static OPENED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    static SAVES: RefCell<HashMap<u64, oneshot::Sender<Result<u32, String>>>> = RefCell::new(HashMap::new());
}

/// Whether `window` is an overlay whose host draws the controller's pointer.
pub fn hosts_cursor(window: gpui::AnyWindowHandle) -> bool {
    label_of(window).is_some()
}

/// Places the pointer over `window`, if its host draws it.
pub fn cursor(window: gpui::AnyWindowHandle, at: Option<[f32; 4]>) -> bool {
    let Some(label) = label_of(window) else { return false };
    send(&ToHost::Cursor { label, at });
    true
}

fn label_of(window: gpui::AnyWindowHandle) -> Option<String> {
    LIVE.with(|l| l.borrow().iter().find(|(_, live)| gpui::AnyWindowHandle::from(live.handle) == window).map(|(label, _)| label.clone()))
}

/// Puts an overlay over each game in `games` and takes it off the ones that closed: whether any is up.
pub fn sync(games: Vec<Game>, cx: &mut App) -> bool {
    listen(cx);
    let gone: Vec<String> = LIVE.with(|l| l.borrow().keys().filter(|k| !games.iter().any(|g| &g.label == *k)).cloned().collect());
    for label in gone {
        // Turned off with its game still up: shut first, so the page resumes.
        if let Some(handle) = LIVE.with(|l| l.borrow().get(&label).map(|l| l.handle)) {
            let _ = handle.update(cx, |o, window, cx| o.set_open(false, window, cx));
        }
        if let Some(live) = LIVE.with(|l| l.borrow_mut().remove(&label)) {
            let _ = live.handle.update(cx, |_, window, _| window.remove_window());
            OPENED.with(|o| o.borrow_mut().remove(&label));
            crate::overlay::front::set(&label, false);
            // A program's goes with `ProgramGone`.
            if !crate::programs::is_program(&label) {
                send(&ToHost::OverlayGone { label });
            }
        }
    }
    for game in games {
        let have = LIVE.with(|l| l.borrow().get(&game.label).map(|l| l.handle));
        match have {
            Some(handle) => {
                let _ = handle.update(cx, |o, _, cx| {
                    if o.game != game {
                        o.game = game;
                        cx.notify();
                    }
                });
            }
            None => open(game, cx),
        }
    }
    let known: Vec<String> = ACTIVE.with(|a| a.borrow().iter().cloned().collect());
    for label in known {
        report_front(&label);
    }
    LIVE.with(|l| !l.borrow().is_empty())
}

fn report_front(label: &str) {
    // A program's is reported by the programs' watcher.
    if crate::programs::is_program(label) {
        return;
    }
    let live = LIVE.with(|l| l.borrow().contains_key(label));
    let front = ACTIVE.with(|a| a.borrow().contains(label)) || OPENED.with(|o| o.borrow().contains(label));
    crate::overlay::front::set(label, live && front);
}

fn listen(cx: &mut App) {
    let mut notes = NOTES.lock().unwrap_or_else(|e| e.into_inner());
    if notes.is_some() {
        return;
    }
    let (tx, mut rx) = mpsc::unbounded();
    *notes = Some(tx);
    cx.spawn(async move |cx| {
        while let Some(msg) = rx.next().await {
            cx.update(|cx| on_note(msg, cx));
        }
    })
    .detach();
}

fn on_note(msg: FromHost, cx: &mut App) {
    let find = |label: &str| LIVE.with(|l| l.borrow().get(label).map(|l| (l.handle, l.pipe.clone())));
    match msg {
        FromHost::Front { label, on } => {
            ACTIVE.with(|a| {
                let mut a = a.borrow_mut();
                if on { a.insert(label.clone()) } else { a.remove(&label) }
            });
            report_front(&label);
        }
        FromHost::Hotkey { label, which } => {
            let key = crate::overlay::keys().get(usize::from(which)).map(|(k, _)| *k);
            if let (Some((handle, _)), Some(key)) = (find(&label), key) {
                let _ = handle.update(cx, |o, window, cx| o.key(key, window, cx));
            }
        }
        FromHost::KeyTaken { which } => {
            #[cfg(target_os = "linux")]
            crate::programs::key_taken(usize::from(which));
            #[cfg(not(target_os = "linux"))]
            let _ = which;
        }
        FromHost::CastToken { label, token } => {
            let saved = crate::overlay::saved();
            saved.borrow_mut().casts.insert(label, token);
            saved.borrow().save();
        }
        FromHost::Dismiss { label } => {
            if let Some((handle, _)) = find(&label) {
                let _ = handle.update(cx, |o, window, cx| o.set_open(false, window, cx));
            }
        }
        FromHost::OverlayInput { label, input } => {
            if let Some((handle, pipe)) = find(&label) {
                let scale = pipe.borrow().scale.max(1.);
                let _ = handle.update(cx, |_, window, _| window.inject_input(platform(input, scale)));
            }
        }
        FromHost::OverlaySize { label, size: (w, h), scale } => {
            if let Some((handle, pipe)) = find(&label) {
                {
                    let mut p = pipe.borrow_mut();
                    p.scale = scale;
                    p.sized = true;
                }
                let _ = handle.update(cx, |_, window, _| {
                    window.set_offscreen_size(size(DevicePixels(w.round() as i32), DevicePixels(h.round() as i32)), scale);
                    window.refresh();
                });
            }
        }
        FromHost::OverlayShown { label } => {
            if let Some((_, pipe)) = find(&label) {
                pipe.borrow_mut().shown();
            }
        }
        FromHost::Saved { id, secs, error } => {
            if let Some(tx) = SAVES.with(|s| s.borrow_mut().remove(&id)) {
                let _ = tx.send(match error {
                    Some(e) => Err(e),
                    None => Ok(secs),
                });
            }
        }
        _ => {}
    }
}

fn open(game: Game, cx: &mut App) {
    let label = game.label.clone();
    let options = WindowOptions {
        kind: WindowKind::Offscreen,
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(point(px(0.), px(0.)), size(px(480.), px(640.))))),
        titlebar: None,
        focus: false,
        show: false,
        ..Default::default()
    };
    let handle = match cx.open_window(options, |_, cx| cx.new(|cx| Overlay::new(game, cx))) {
        Ok(h) => h,
        Err(e) => {
            log::warn!("game overlay window failed: {e:#}");
            return;
        }
    };
    let pipe = Rc::new(RefCell::new(Pipe { label: label.clone(), scale: 1., ..Default::default() }));
    let sink = pipe.clone();
    let host = Rc::new(LinuxHost { label: label.clone() });
    let _ = handle.update(cx, |o, window, _| {
        window.set_frame_sink(Box::new(move |f| sink.borrow_mut().frame(f)));
        o.set_host(host);
    });
    // The helper attaches its layer now; the shared memory follows with the first frame.
    send(&ToHost::Overlay { label: label.clone(), shm: String::new(), keys: keys() });
    if let Some(token) = crate::overlay::saved().borrow().casts.get(&label).cloned() {
        send(&ToHost::CastToken { label: label.clone(), token });
    }
    let replay = crate::overlay::saved().borrow().replay.clone();
    crate::capture::configure(&label, &replay);
    LIVE.with(|l| l.borrow_mut().insert(label, Live { handle, pipe }));
}

/// One of the overlay's keys, pressed outside the helper (a desktop shortcut).
pub fn hotkey(label: String, which: u8) {
    note(FromHost::Hotkey { label, which });
}

/// A program's overlay over X11 window `xid`, `front` while it is the active window.
pub fn place_program(label: &str, xid: u32, frame: [i32; 4], front: bool, under: u32) {
    super::host::program(&ToHost::Program { label: label.to_string(), xid, frame, front, under });
}

pub fn program_gone(label: &str) {
    super::host::program(&ToHost::ProgramGone { label: label.to_string() });
}

/// A shortcut changed: every helper window listens for the new ones.
pub fn rebind() {
    LIVE.with(|l| {
        for (label, live) in l.borrow().iter() {
            let shm = live.pipe.borrow().shm.as_ref().map(|s| s.path.to_string_lossy().into_owned()).unwrap_or_default();
            send(&ToHost::Overlay { label: label.clone(), shm, keys: keys() });
        }
    });
}

struct LinuxHost {
    label: String,
}

impl Host for LinuxHost {
    fn quit(&self, _: &mut App) {
        if crate::programs::is_program(&self.label) {
            crate::programs::quit(&self.label);
        } else {
            super::close(&self.label);
        }
    }

    fn backdrop(&self, px: u8, instant: bool) {
        super::host::eval(&self.label, crate::overlay::backdrop_js(px, instant));
    }

    fn opened(&self, open: bool, _: &mut gpui::Window, _: &mut App) {
        let pads = if open { crate::overlay::PADS_HOLD_JS } else { crate::overlay::PADS_FREE_JS };
        super::host::eval(&self.label, pads.to_string());
        OPENED.with(|o| {
            let mut o = o.borrow_mut();
            if open { o.insert(self.label.clone()) } else { o.remove(&self.label) }
        });
        report_front(&self.label);
        if crate::programs::is_program(&self.label) {
            crate::programs::set_opened(&self.label, open);
        }
        send(&ToHost::OverlayInput { label: self.label.clone(), open });
    }

    fn press_area(&self, area: Option<Bounds<gpui::Pixels>>, window: &mut gpui::Window, _: &mut App) {
        let k = window.scale_factor();
        let area = area.map(|a| [f32::from(a.origin.x) * k, f32::from(a.origin.y) * k, f32::from(a.size.width) * k, f32::from(a.size.height) * k]);
        send(&ToHost::OverlayPress { label: self.label.clone(), area });
    }

    fn screenshot(&self, game: &str, done: Box<dyn FnOnce(Option<PathBuf>)>, cx: &mut App) {
        let path = crate::capture::shot_path(game);
        let rx = save(|id| ToHost::Screenshot { id, label: self.label.clone(), path: path.to_string_lossy().into_owned() });
        cx.spawn(async move |_| {
            let ok = matches!(rx.await, Ok(Ok(_)));
            done(ok.then_some(path));
        })
        .detach();
    }
}

fn save(msg: impl FnOnce(u64) -> ToHost) -> oneshot::Receiver<Result<u32, String>> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let id = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let (tx, rx) = oneshot::channel();
    SAVES.with(|s| s.borrow_mut().insert(id, tx));
    send(&msg(id));
    rx
}

/// Instant replay over window `label`: `None` stops it and frees its memory.
pub fn replay(label: &str, spec: Option<crate::capture::replay::Spec>) {
    let spec = spec.map(|s| ReplaySpec { secs: s.secs, max: s.max, fps: s.fps, kbps: s.kbps });
    send(&ToHost::Replay { label: label.to_string(), spec });
}

/// The replay so far as an MP4 at `path`: how many seconds it holds.
pub fn save_clip(label: &str, path: &std::path::Path) -> oneshot::Receiver<Result<u32, String>> {
    save(|id| ToHost::SaveClip { id, label: label.to_string(), path: path.to_string_lossy().into_owned() })
}

fn platform(input: Input, scale: f32) -> PlatformInput {
    let at = |x: f32, y: f32| point(px(x / scale), px(y / scale));
    let mods = |m: u8| Modifiers {
        shift: m & wire::SHIFT != 0,
        control: m & wire::CTRL != 0,
        alt: m & wire::ALT != 0,
        platform: m & wire::SUPER != 0,
        function: false,
    };
    let button = |b: u8| match b {
        2 => MouseButton::Middle,
        3 => MouseButton::Right,
        8 => MouseButton::Navigate(NavigationDirection::Back),
        9 => MouseButton::Navigate(NavigationDirection::Forward),
        _ => MouseButton::Left,
    };
    match input {
        Input::Move { x, y, mods: m, held } => PlatformInput::MouseMove(MouseMoveEvent { position: at(x, y), pressed_button: held.map(button), modifiers: mods(m) }),
        Input::Down { x, y, button: b, clicks, mods: m } => PlatformInput::MouseDown(MouseDownEvent {
            button: button(b),
            position: at(x, y),
            modifiers: mods(m),
            click_count: usize::from(clicks.max(1)),
            first_mouse: false,
        }),
        Input::Up { x, y, button: b, mods: m } => PlatformInput::MouseUp(MouseUpEvent { button: button(b), position: at(x, y), modifiers: mods(m), click_count: 1 }),
        Input::Scroll { x, y, dx, dy, precise, mods: m } => PlatformInput::Scroll(ScrollEvent {
            position: at(x, y),
            delta: if precise { ScrollDelta::Pixels(point(px(dx / scale), px(dy / scale))) } else { ScrollDelta::Lines(point(dx, dy)) },
            modifiers: mods(m),
            touch_phase: TouchPhase::Moved,
            ..Default::default()
        }),
        Input::Key { down: true, key, text, mods: m, held } => {
            PlatformInput::KeyDown(KeyDownEvent { keystroke: Keystroke { modifiers: mods(m), key, key_char: text }, is_held: held, prefer_character_input: false })
        }
        Input::Key { down: false, key, mods: m, .. } => PlatformInput::KeyUp(KeyUpEvent { keystroke: Keystroke { modifiers: mods(m), key, key_char: None } }),
        Input::Leave { x, y } => PlatformInput::MouseExited(MouseExitEvent { position: at(x, y), pressed_button: None, modifiers: Modifiers::default() }),
    }
}

#[cfg(test)]
mod tests {
    use super::ink;

    #[test]
    fn ink_bounds_what_shows_and_nothing_when_clear() {
        let (w, h) = (8u32, 6u32);
        let mut px = vec![0u8; (w * h * 4) as usize];
        assert_eq!(ink(&px, (w, h)), [0; 4]);
        let mut put = |x: u32, y: u32| px[((y * w + x) * 4 + 3) as usize] = 255;
        put(2, 1);
        put(5, 4);
        put(1, 3);
        assert_eq!(ink(&px, (w, h)), [1, 1, 5, 4]);
    }
}

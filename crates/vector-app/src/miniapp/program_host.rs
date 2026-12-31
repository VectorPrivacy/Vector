//! Programs' overlays in the Linux helper: an override-redirect window of the helper's own over
//! the game's X11 window, its keys grabbed on the root window while the game is active, and the
//! game's pixels read from the X server for instant replay and screenshots. Nothing touches the
//! game's process. Compiled into `vector-app-miniapp` only, run with GDK on X11.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

use gtk::glib::translate::ToGlibPtr;
use gtk::prelude::*;
use gtk::{cairo, gdk, glib};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::{ConfigureWindowAux, ConnectionExt as _, GrabMode, ImageFormat, ModMask, StackMode};
use x11rb::rust_connection::RustConnection;

use crate::cast::ScreenCast;
use crate::input_layer::Cover;
use crate::overlay_layer::{self, Layer};
use crate::replay::{Replay, Spec};
use crate::wire::{self, FromHost, ReplaySpec};

struct Program {
    window: gtk::Window,
    layer: Rc<Layer>,
    xid: u32,
    /// Instant replay: the ring and the flag that stops its reader.
    replay: Option<(Arc<Replay>, Arc<AtomicBool>)>,
    /// The window of a game on Wayland itself, as the desktop shares it.
    native: Arc<NativeWindow>,
    /// Where the game is, in the X server's pixels.
    frame: Rc<Cell<[i32; 4]>>,
    /// The monitor it was last shown on (Hyprland only).
    on: Option<(i32, i32)>,
    /// GNOME and KDE don't say which monitor a Wayland game is on. A new window opens on the
    /// one in use, so this is where the keys window last landed, in GTK's coordinates.
    screen: Option<(i32, i32)>,
}

struct NativeWindow {
    label: String,
    /// Held while the desktop is asked, so a screenshot waits for the answer replay is waiting for.
    cast: Mutex<Option<ScreenCast>>,
    token: Mutex<Option<String>>,
    /// The person said no, or the desktop can't: replay doesn't ask again.
    refused: AtomicBool,
    send: fn(&FromHost, &[u8]),
}

impl NativeWindow {
    /// The window's newest picture into `into`. `asked` is the person's own press, which asks
    /// the desktop again after a no.
    fn picture(&self, into: &mut Vec<u8>, asked: bool) -> Option<(usize, usize)> {
        let mut cast = self.cast.lock().unwrap_or_else(|e| e.into_inner());
        if cast.as_ref().is_some_and(|c| !c.alive()) {
            *cast = None;
        }
        if cast.is_none() {
            if !asked && self.refused.load(Ordering::Relaxed) {
                return None;
            }
            let token = self.token.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let (send, label) = (self.send, self.label.clone());
            // The overlay sits above every window, the desktop's question among them.
            match ScreenCast::window(token.as_deref(), move || send(&FromHost::Dismiss { label }, &[])) {
                Ok(c) => {
                    self.refused.store(false, Ordering::Relaxed);
                    if let Some(token) = &c.restore {
                        *self.token.lock().unwrap_or_else(|e| e.into_inner()) = Some(token.clone());
                        (self.send)(&FromHost::CastToken { label: self.label.clone(), token: token.clone() }, &[]);
                    }
                    *cast = Some(c);
                }
                Err(e) => {
                    eprintln!("[MiniApp host] the game's window can't be captured: {e}");
                    self.refused.store(true, Ordering::Relaxed);
                    return None;
                }
            }
        }
        cast.as_ref()?.picture(into, Duration::from_secs(2))
    }

    /// Stops sharing, so the desktop's sharing mark goes; off the UI thread, which this can block.
    fn release(self: &Arc<Self>) {
        let this = self.clone();
        let _ = std::thread::Builder::new().name("program-cast".into()).spawn(move || {
            this.cast.lock().unwrap_or_else(|e| e.into_inner()).take();
        });
    }
}

pub fn cast_token(label: &str, token: String) {
    PROGRAMS.with(|p| {
        if let Some(prog) = p.borrow().get(label) {
            *prog.native.token.lock().unwrap_or_else(|e| e.into_inner()) = Some(token);
        }
    });
}

thread_local! {
    static PROGRAMS: RefCell<HashMap<String, Program>> = RefCell::new(HashMap::new());
}

/// The program whose keys are held, and its keys.
static FRONT: Mutex<Option<(String, Vec<(String, u8)>)>> = Mutex::new(None);

/// Places `label`'s overlay over window `xid`, making it on first sight.
pub fn place(label: &str, xid: u32, frame: [i32; 4], front: bool, under: u32, send: fn(&FromHost, &[u8])) {
    let made = PROGRAMS.with(|p| p.borrow().contains_key(label));
    if !made {
        let window = gtk::Window::new(gtk::WindowType::Popup);
        window.set_app_paintable(true);
        window.set_decorated(false);
        window.set_skip_taskbar_hint(true);
        window.set_title(TITLE);
        if let Some(v) = WidgetExt::screen(&window).and_then(|s| s.rgba_visual()) {
            window.set_visual(Some(&v));
        }
        window.connect_draw(|_, cr| {
            cr.set_operator(cairo::Operator::Source);
            cr.set_source_rgba(0., 0., 0., 0.);
            let _ = cr.paint();
            glib::Propagation::Proceed
        });
        let holder = gtk::Overlay::new();
        let under = gtk::DrawingArea::new();
        under.set_can_focus(true);
        holder.add(&under);
        window.add(&holder);
        let layer = overlay_layer::attach(label, &holder, under.upcast_ref(), &window, send);
        // Before the window maps: rules are read then.
        LazyLock::force(&HYPR_RULES);
        layer.set_top(&window);
        let program = label.to_string();
        layer.on_keys_window_placed(move |x, y| moved_to(&program, x, y));
        holder.show_all();
        let frame = Rc::new(Cell::new(frame));
        let at = frame.clone();
        window.connect_scale_factor_notify(move |w| fit(w, at.get()));
        let native = Arc::new(NativeWindow { label: label.to_string(), cast: Mutex::new(None), token: Mutex::new(None), refused: AtomicBool::new(false), send });
        PROGRAMS.with(|p| p.borrow_mut().insert(label.to_string(), Program { window, layer, xid, replay: None, native, frame, on: None, screen: None }));
    }
    PROGRAMS.with(|p| {
        let mut p = p.borrow_mut();
        let Some(prog) = p.get_mut(label) else { return };
        prog.xid = xid;
        prog.layer.set_native(xid == 0);
        let frame = match prog.screen {
            Some((x, y)) if xid == 0 => monitor_frame(&prog.window, x, y).unwrap_or(frame),
            _ => frame,
        };
        prog.frame.set(frame);
        fit(&prog.window, frame);
        if front {
            let cover = cover_of(frame);
            zoom(&prog.layer, cover.as_ref());
            // Newer Hyprland reads a moved overlay's position against the monitor it was mapped
            // on, and XWayland's layout need not match its own: a new monitor needs a new map.
            // A Wayland game's frame is its whole monitor, and a new map leaves it underneath.
            if *HYPR_REMAPS && xid != 0 {
                let on = monitor_under(&prog.window, frame);
                if prog.on != on && prog.window.is_visible() {
                    prog.window.hide();
                    prog.layer.lost_front();
                }
                prog.on = on;
            }
            let shown = prog.window.is_visible();
            prog.window.show();
            restack(&prog.window, under);
            if xid == 0 && !shown && *HYPR_REMAPS {
                lift(label);
            }
            prog.layer.cover(cover);
        } else {
            prog.window.hide();
            prog.layer.cover(None);
            prog.layer.lost_front();
        }
    });
    hold_keys(label, front);
}

/// Draws the overlay at the scale of the monitor under it, where only Hyprland knows it.
fn zoom(layer: &Layer, cover: Option<&Cover>) {
    if let Some(c) = cover {
        layer.set_zoom(crate::cast::hypr::unscaled_zoom(&c.output));
    }
}

/// Asks again: the desktop's scales can change with no window moving.
pub fn rezoom() {
    PROGRAMS.with(|p| {
        for prog in p.borrow().values() {
            zoom(&prog.layer, cover_of(prog.frame.get()).as_ref());
        }
    });
}

/// Puts `window` over `frame`. The frame is in the X server's pixels; GTK multiplies what it's
/// given by its window scale.
fn fit(window: &gtk::Window, [x, y, w, h]: [i32; 4]) {
    let s = window.scale_factor().max(1);
    window.move_(x.div_euclid(s), y.div_euclid(s));
    window.resize((w + s - 1).div_euclid(s).max(1), (h + s - 1).div_euclid(s).max(1));
}

/// Newer Hyprland draws a window over a fullscreen one again once it moves: off by a few pixels
/// and back. Unmapping it instead would take the keyboard from the keys window.
fn lift(label: &str) {
    let label = label.to_string();
    glib::timeout_add_local_once(Duration::from_millis(50), move || {
        let at = |nudge: i32| {
            PROGRAMS.with(|p| {
                if let Some(prog) = p.borrow().get(&label) {
                    let [x, y, w, h] = prog.frame.get();
                    fit(&prog.window, [x + nudge, y, w, h]);
                }
            })
        };
        // Far enough to count at any window scale.
        at(16);
        at(0);
    });
}

/// Hyprland 0.56 reads a move against the window's monitor. Older ones read a move right and a
/// new map wrong.
static HYPR_REMAPS: LazyLock<bool> = LazyLock::new(|| crate::cast::hypr::version().is_some_and(|v| v >= (0, 56)));

/// The overlay window's title, which Hyprland's rules tell it by.
const TITLE: &str = "vector-program-overlay"; // i18n-exempt: desktop protocol

static HYPR_RULES: LazyLock<()> = LazyLock::new(|| {
    let rules = || {
        let class = "^([Vv]ector-app-miniapp)$"; // i18n-exempt: desktop protocol
        crate::cast::hypr::no_blur_behind(class);
        // The overlay only draws where its input has a surface of its own.
        if crate::input_layer::available() {
            crate::cast::hypr::pass_over(class, &format!("^({TITLE})$"));
        }
    };
    rules();
    crate::cast::hypr::on_reload(move || {
        rules();
        glib::idle_add_once(rezoom);
    });
});

/// The monitor at a point of GTK's, in the X server's pixels.
fn monitor_frame(window: &gtk::Window, x: i32, y: i32) -> Option<[i32; 4]> {
    let s = window.scale_factor().max(1);
    let m = WidgetExt::display(window).monitor_at_point(x, y)?.geometry();
    Some([m.x() * s, m.y() * s, m.width() * s, m.height() * s])
}

/// The keys window of a Wayland game's overlay opened at `x`, `y`: the overlay joins it there.
fn moved_to(label: &str, x: i32, y: i32) {
    let told = ["SWAYSOCK", "HYPRLAND_INSTANCE_SIGNATURE"].iter().any(|v| std::env::var_os(v).is_some());
    PROGRAMS.with(|p| {
        let mut p = p.borrow_mut();
        // Opening the keys window can leave the overlay under the game again.
        if *HYPR_REMAPS && p.get(label).is_some_and(|p| p.xid == 0) {
            lift(label);
        }
        let Some(prog) = p.get_mut(label).filter(|p| p.xid == 0 && !told) else { return };
        let Some(frame) = monitor_frame(&prog.window, x, y) else { return };
        prog.screen = Some((x, y));
        if prog.frame.replace(frame) != frame {
            fit(&prog.window, frame);
        }
    });
}

/// The monitor holding the middle of `frame`, as its place in the layout.
fn monitor_under(window: &gtk::Window, [x, y, w, h]: [i32; 4]) -> Option<(i32, i32)> {
    let s = window.scale_factor().max(1);
    let m = WidgetExt::display(window).monitor_at_point((x + w / 2).div_euclid(s), (y + h / 2).div_euclid(s))?;
    Some((m.geometry().x(), m.geometry().y()))
}

/// The monitor holding the middle of `frame`, by its output's name. Hyprland only: there the open
/// overlay takes its input on a surface of its own.
fn cover_of(frame: [i32; 4]) -> Option<Cover> {
    static HYPR: LazyLock<bool> = LazyLock::new(|| std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some());
    if !*HYPR {
        return None;
    }
    let g = grabber();
    let conn = g.conn.as_ref()?;
    let [x, y, w, h] = frame;
    let (cx, cy) = (x + w / 2, y + h / 2);
    let all = conn.randr_get_monitors(g.root, true).ok()?.reply().ok()?.monitors;
    let within = |v: i32, from: i16, len: u16| (i32::from(from)..i32::from(from) + i32::from(len)).contains(&v);
    let m = all.iter().find(|m| within(cx, m.x, m.width) && within(cy, m.y, m.height)).or_else(|| all.first())?;
    let name = conn.get_atom_name(m.name).ok()?.reply().ok()?.name;
    Some(Cover { output: String::from_utf8_lossy(&name).into_owned(), monitor: [i32::from(m.x), i32::from(m.y), i32::from(m.width), i32::from(m.height)], frame })
}

unsafe extern "C" {
    fn gdk_x11_window_get_xid(window: *mut gdk::ffi::GdkWindow) -> std::ffi::c_ulong;
}

/// Keeps the overlay directly over its game: below `under`, the lowest other window over the
/// game, or on top when there is none.
fn restack(window: &gtk::Window, under: u32) {
    let Some(shown) = window.window() else { return };
    // SAFETY: programs' overlays exist only where GDK is on X11, and the window is live.
    let ours = unsafe { gdk_x11_window_get_xid(shown.to_glib_none().0) } as u32;
    let g = grabber();
    let Some(conn) = &g.conn else { return };
    // GDK's own raise on showing must land first.
    WidgetExt::display(window).sync();
    let mut aux = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
    if under != 0 {
        // A sibling must share our parent: the window manager's frame, where it has one.
        let mut top = under;
        while let Some(tree) = conn.query_tree(top).ok().and_then(|c| c.reply().ok())
            && tree.parent != g.root
            && tree.parent != 0
        {
            top = tree.parent;
        }
        aux = aux.sibling(top).stack_mode(StackMode::BELOW);
    }
    let _ = conn.configure_window(ours, &aux);
    let _ = conn.flush();
}

pub fn gone(label: &str) {
    if let Some(p) = PROGRAMS.with(|p| p.borrow_mut().remove(label)) {
        if let Some((_, stop)) = &p.replay {
            stop.store(true, Ordering::Relaxed);
        }
        p.layer.cover(None);
        // SAFETY: a window of ours, dropped from the map above.
        unsafe { p.window.destroy() };
    }
    hold_keys(label, false);
}

pub fn layer(label: &str) -> Option<Rc<Layer>> {
    PROGRAMS.with(|p| p.borrow().get(label).map(|p| p.layer.clone()))
}

/// The overlay's keys changed (or arrived): grabbed again if this game holds them.
pub fn keys_changed(label: &str) {
    let front = FRONT.lock().ok().and_then(|f| f.as_ref().map(|(l, _)| l.clone()));
    if front.as_deref() == Some(label) {
        hold_keys(label, true);
    }
}

fn hold_keys(label: &str, front: bool) {
    let keys = layer(label).map(|l| l.keys()).unwrap_or_default();
    let want = front.then(|| (label.to_string(), keys));
    let mut cur = FRONT.lock().unwrap_or_else(|e| e.into_inner());
    if *cur == want || (!front && cur.as_ref().is_some_and(|(l, _)| l != label)) {
        return;
    }
    *cur = want.clone();
    drop(cur);
    // A native game's shortcut is the desktop's: an X grab too would answer keys that are someone else's.
    let native = PROGRAMS.with(|p| p.borrow().get(label).is_some_and(|p| p.xid == 0));
    grabber().set(want.filter(|_| !native).map(|(_, k)| k).unwrap_or_default());
}

/// Key grabs on the root window, and the thread that hears them.
struct Grabber {
    conn: Option<Arc<RustConnection>>,
    root: u32,
    held: Mutex<Vec<(u8, u16)>>,
}

const SHIFT: u16 = 1 << 0;
const LOCK: u16 = 1 << 1;
const CONTROL: u16 = 1 << 2;
const ALT: u16 = 1 << 3;
const NUM: u16 = 1 << 4;
const SUPER: u16 = 1 << 6;

fn grabber() -> &'static Grabber {
    static G: std::sync::OnceLock<Grabber> = std::sync::OnceLock::new();
    G.get_or_init(|| {
        let Ok((conn, n)) = x11rb::connect(None) else {
            eprintln!("[MiniApp host] no X11 display: program overlay keys unavailable");
            return Grabber { conn: None, root: 0, held: Mutex::new(Vec::new()) };
        };
        let root = conn.setup().roots[n].root;
        let conn = Arc::new(conn);
        let ctx = glib::MainContext::default();
        let reader = conn.clone();
        let _ = std::thread::Builder::new().name("program-keys".into()).spawn(move || {
            while let Ok(e) = reader.wait_for_event() {
                if let Event::KeyPress(k) = e {
                    // The press activated a passive grab: let go at once, so the overlay can take the keyboard.
                    let _ = reader.ungrab_keyboard(x11rb::CURRENT_TIME);
                    let _ = reader.flush();
                    let mods = u16::from(k.state) & (SHIFT | CONTROL | ALT | SUPER);
                    ctx.invoke(move || pressed(k.detail, mods));
                }
            }
        });
        Grabber { conn: Some(conn), root, held: Mutex::new(Vec::new()) }
    })
}

fn keycode(code: &str) -> Option<u8> {
    crate::keys::x_keycode(code).and_then(|k| u8::try_from(k).ok())
}

fn x_mods(m: u8) -> u16 {
    (if m & wire::SHIFT != 0 { SHIFT } else { 0 })
        | (if m & wire::CTRL != 0 { CONTROL } else { 0 })
        | (if m & wire::ALT != 0 { ALT } else { 0 })
        | (if m & wire::SUPER != 0 { SUPER } else { 0 })
}

impl Grabber {
    fn set(&self, keys: Vec<(String, u8)>) {
        let Some(conn) = &self.conn else { return };
        let want: Vec<(u8, u16)> = keys.iter().filter_map(|(c, m)| Some((keycode(c)?, x_mods(*m)))).collect();
        let mut held = self.held.lock().unwrap_or_else(|e| e.into_inner());
        if *held == want {
            return;
        }
        // Caps Lock and Num Lock ride along on the state: each key is grabbed under every mix.
        let extras = [0, LOCK, NUM, LOCK | NUM];
        for &(k, m) in held.iter() {
            for x in extras {
                let _ = conn.ungrab_key(k, self.root, ModMask::from(m | x));
            }
        }
        for &(k, m) in &want {
            for x in extras {
                let grab = conn.grab_key(false, self.root, ModMask::from(m | x), k, GrabMode::ASYNC, GrabMode::ASYNC);
                // Refused where another client holds it: said once, of the plain mix.
                if x == 0
                    && grab.is_ok_and(|g| g.check().is_err())
                    && let Some(which) = keys.iter().position(|(c, held)| keycode(c) == Some(k) && x_mods(*held) == m)
                    && let Some(send) = SEND.with(|s| s.get())
                {
                    send(&FromHost::KeyTaken { which: which as u8 }, &[]);
                }
            }
        }
        let _ = conn.flush();
        *held = want;
    }
}

thread_local! {
    static SEND: Cell<Option<fn(&FromHost, &[u8])>> = const { Cell::new(None) };
}

pub fn init(send: fn(&FromHost, &[u8])) {
    SEND.with(|s| s.set(Some(send)));
}

fn pressed(key: u8, mods: u16) {
    let Some((label, keys)) = FRONT.lock().ok().and_then(|f| f.clone()) else { return };
    let which = keys.iter().position(|(c, m)| keycode(c) == Some(key) && x_mods(*m) == mods);
    if let (Some(which), Some(send)) = (which, SEND.with(|s| s.get())) {
        send(&FromHost::Hotkey { label, which: which as u8 }, &[]);
    }
}

/// The game window's pixels now, as opaque BGRA rows `w * 4` bytes apart.
fn grab(conn: &RustConnection, xid: u32) -> Option<(Vec<u8>, usize, usize)> {
    let g = conn.get_geometry(xid).ok()?.reply().ok()?;
    let img = conn.get_image(ImageFormat::Z_PIXMAP, xid, 0, 0, g.width, g.height, !0).ok()?.reply().ok()?;
    let (w, h) = (usize::from(g.width), usize::from(g.height));
    if w == 0 || h == 0 || img.data.len() < w * h * 4 {
        return None;
    }
    let stride = img.data.len() / h;
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for p in img.data[y * stride..y * stride + w * 4].chunks_exact(4) {
            out.extend_from_slice(&[p[0], p[1], p[2], 255]);
        }
    }
    Some((out, w, h))
}

/// Instant replay of `label`'s window: `None` stops it and frees the ring.
pub fn replay(label: &str, spec: Option<ReplaySpec>) {
    PROGRAMS.with(|p| {
        let mut p = p.borrow_mut();
        let Some(prog) = p.get_mut(label) else { return };
        if let Some((_, stop)) = prog.replay.take() {
            stop.store(true, Ordering::Relaxed);
        }
        let Some(spec) = spec else { return prog.native.release() };
        // Set by the person: a desktop that was told no is asked again.
        prog.native.refused.store(false, Ordering::Relaxed);
        let r = Replay::new(Spec { secs: spec.secs, max: spec.max, fps: spec.fps, kbps: spec.kbps });
        let stop = Arc::new(AtomicBool::new(false));
        let (ring, halt, xid, native) = (r.clone(), stop.clone(), prog.xid, prog.native.clone());
        let gap = Duration::from_micros(1_000_000 / u64::from(spec.fps.clamp(1, 60)));
        let _ = std::thread::Builder::new().name("program-replay".into()).spawn(move || {
            let x = (xid != 0).then(|| x11rb::connect(None).ok()).flatten();
            let mut shared = Vec::new();
            while !halt.load(Ordering::Relaxed) {
                if ring.wants() {
                    let picture = match &x {
                        Some((conn, _)) => grab(conn, xid),
                        None => native.picture(&mut shared, false).map(|(w, h)| (std::mem::take(&mut shared), w, h)),
                    };
                    if let Some((bgra, w, h)) = picture {
                        ring.push_bgra(bgra, w, h, w * 4);
                    }
                }
                std::thread::sleep(gap);
            }
        });
        prog.replay = Some((r, stop));
    });
}

pub fn save_clip(label: &str, path: String, done: impl FnOnce(Result<u32, String>) + 'static) {
    let r = PROGRAMS.with(|p| p.borrow().get(label).and_then(|p| p.replay.as_ref().map(|(r, _)| r.clone())));
    let Some(r) = r else { return done(Err("instant replay is off".into())) }; // i18n-exempt: log only
    overlay_layer::save_in_background(move || r.save(std::path::Path::new(&path)), done);
}

pub fn screenshot(label: &str, path: String, done: impl FnOnce(Result<u32, String>) + 'static) {
    let found = PROGRAMS.with(|p| p.borrow().get(label).map(|p| (p.xid, p.replay.is_some(), p.native.clone())));
    let Some((xid, recording, native)) = found else { return done(Err("no game window".into())) }; // i18n-exempt: log only
    overlay_layer::save_in_background(
        move || {
            let picture = if xid != 0 {
                let (conn, _) = x11rb::connect(None).map_err(|e| e.to_string())?;
                grab(&conn, xid)
            } else {
                let mut shared = Vec::new();
                let size = native.picture(&mut shared, true);
                if !recording {
                    native.release();
                }
                size.map(|(w, h)| (shared, w, h))
            };
            let (bgra, w, h) = picture.ok_or_else(|| "no picture".to_string())?; // i18n-exempt: log only
            overlay_layer::write_png(&path, &bgra, w, h, w * 4).map(|_| 0)
        },
        done,
    );
}

/// Whether GDK runs on X11 here: programs' overlays need it.
pub fn on_x11() -> bool {
    gdk::Display::default().is_some_and(|d| d.type_().name().contains("X11"))
}

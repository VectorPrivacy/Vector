//! The game overlay's layer in the Linux Mini App helper: Vector's overlay, rendered by the app
//! into shared memory, drawn over the WebView; its summon key taken before the page; input over
//! it handed back to the app; and the game's own pixels for instant replay and screenshots.
//! Compiled into `vector-app-miniapp` only.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{cairo, gdk, glib};

use crate::input_layer::{self, Cover, InputLayer};
use crate::replay::{Replay, Spec};
use crate::wire::{self, FromHost, Input, ReplaySpec};

struct Frame {
    /// Kept alive for the surface drawn from it.
    _map: memmap2::MmapMut,
    surface: cairo::ImageSurface,
    size: (u32, u32),
    scale: f32,
    ink: [u32; 4],
}

pub struct Layer {
    label: String,
    /// What the overlay is painted on and reads input from: an area of its own, or the page itself.
    surface: gtk::Widget,
    /// The Mini App's page, when it is the surface.
    page: Option<webkit2gtk::WebView>,
    /// Signal handlers on `surface`, taken off with the layer.
    hooks: RefCell<Vec<glib::SignalHandlerId>>,
    web: gtk::Widget,
    shm: RefCell<Option<(String, Option<memmap2::MmapMut>)>>,
    frame: RefCell<Option<Frame>>,
    /// The app waits for this frame to show before it writes the next.
    owed: Cell<bool>,
    open: Rc<Cell<bool>>,
    /// A button shown while closed, and whether a press on it is still down.
    press: Cell<Option<[f32; 4]>>,
    pressed: Cell<bool>,
    /// How big a point is, where the desktop says and the window's own scale doesn't.
    zoom: Cell<Option<f32>>,
    /// The controller's pointer: `[x, y, diameter, border]` in device pixels.
    pointer: Cell<Option<[f32; 4]>>,
    keys: RefCell<Vec<(String, u8)>>,
    clicks: Cell<(Option<Instant>, f64, f64, u8)>,
    replay: RefCell<Option<(Arc<Replay>, glib::SourceId)>>,
    snapping: Rc<Cell<bool>>,
    /// A window of its own over another app's (a program's overlay): it takes the input shape,
    /// and the keyboard while open.
    top: RefCell<Option<gtk::Window>>,
    /// The game below is on Wayland itself: keys come through a window of their own (`sink`).
    native: Cell<bool>,
    sink: RefCell<Option<gtk::Window>>,
    /// Where a program's overlay is in front, on a desktop that gives it an input surface.
    cover: RefCell<Option<Cover>>,
    /// That surface, while open.
    held: RefCell<Option<InputLayer>>,
    /// Told where the window manager put the keys window, in GTK's root coordinates.
    landed: RefCell<Option<Box<dyn Fn(i32, i32)>>>,
    send: fn(&FromHost, &[u8]),
}

/// An overlay area of its own over `web` inside `holder`, in a window that is all overlay.
pub fn attach(label: &str, holder: &gtk::Overlay, web: &gtk::Widget, window: &gtk::Window, send: fn(&FromHost, &[u8])) -> Rc<Layer> {
    let area = gtk::DrawingArea::new();
    area.set_hexpand(true);
    area.set_vexpand(true);
    area.set_can_focus(true);
    area.add_events(
        gdk::EventMask::BUTTON_PRESS_MASK
            | gdk::EventMask::BUTTON_RELEASE_MASK
            | gdk::EventMask::POINTER_MOTION_MASK
            | gdk::EventMask::SCROLL_MASK
            | gdk::EventMask::SMOOTH_SCROLL_MASK
            | gdk::EventMask::KEY_PRESS_MASK
            | gdk::EventMask::KEY_RELEASE_MASK
            | gdk::EventMask::LEAVE_NOTIFY_MASK,
    );
    holder.add_overlay(&area);
    holder.set_overlay_pass_through(&area, true);
    let layer = build(label, area.clone().upcast(), None, web, window, send);
    {
        let l = layer.clone();
        area.connect_realize(move |_| l.shape(Some(&cairo::Region::create())));
    }
    area.show();
    layer
}

/// The overlay of a Mini App, painted onto the page. A widget over the page would blank it:
/// capturing the mouse gives the page an X window of its own, which GDK clips to what nothing covers.
pub fn attach_page(label: &str, view: &webkit2gtk::WebView, window: &gtk::Window, send: fn(&FromHost, &[u8])) -> Rc<Layer> {
    let web: gtk::Widget = view.clone().upcast();
    let layer = build(label, web.clone(), Some(view.clone()), &web, window, send);
    // Already on screen, so no allocation is coming to say how big to draw.
    if web.is_realized() {
        layer.sized(&web, &web.allocation());
    }
    web.queue_draw();
    layer
}

fn build(label: &str, surface: gtk::Widget, page: Option<webkit2gtk::WebView>, web: &gtk::Widget, window: &gtk::Window, send: fn(&FromHost, &[u8])) -> Rc<Layer> {
    let layer = Rc::new(Layer {
        label: label.to_string(),
        surface: surface.clone(),
        page,
        hooks: RefCell::default(),
        web: web.clone(),
        shm: RefCell::new(None),
        frame: RefCell::new(None),
        owed: Cell::new(false),
        open: Rc::new(Cell::new(false)),
        press: Cell::new(None),
        pressed: Cell::new(false),
        zoom: Cell::new(None),
        pointer: Cell::new(None),
        keys: RefCell::new(vec![(crate::keys::BACKQUOTE.into(), wire::SHIFT)]),
        clicks: Cell::new((None, 0., 0., 0)),
        replay: RefCell::new(None),
        snapping: Rc::new(Cell::new(false)),
        top: RefCell::new(None),
        native: Cell::new(false),
        sink: RefCell::new(None),
        cover: RefCell::new(None),
        held: RefCell::new(None),
        landed: RefCell::new(None),
        send,
    });
    let mut hooks = Vec::new();
    {
        let l = layer.clone();
        // After the widget's own drawing, so the overlay lies over the page's frame.
        hooks.push(surface.connect_local("draw", true, move |args| {
            let a = args[0].get::<gtk::Widget>().ok()?;
            let cr = args[1].get::<cairo::Context>().ok()?;
            l.paint(&a, &cr);
            Some(false.to_value())
        }));
    }
    {
        let l = layer.clone();
        hooks.push(surface.connect_size_allocate(move |a, alloc| l.sized(a, alloc)));
    }
    // A scale changed mid-game leaves the allocation alone, so it is told apart.
    {
        let l = layer.clone();
        hooks.push(surface.connect_scale_factor_notify(move |a| l.sized(a, &a.allocation())));
    }
    if let Some(settings) = gtk::Settings::default() {
        let (l, a) = (Rc::downgrade(&layer), surface.downgrade());
        settings.connect_gtk_xft_dpi_notify(move |_| {
            if let (Some(l), Some(a)) = (l.upgrade(), a.upgrade()) {
                l.sized(&a, &a.allocation());
            }
        });
    }
    // The overlay's keys, on the window: it runs before the WebView ever sees the key.
    {
        let l = layer.clone();
        window.connect_key_press_event(move |_, e| if l.hotkey(e) { glib::Propagation::Stop } else { glib::Propagation::Proceed });
    }
    // A page keeps its input until the overlay opens; an area of the overlay's own gets only
    // what its input shape lets through.
    let taken = |l: &Layer| l.page.is_none() || l.open.get();
    let input = move |l: &Layer, i: Input| send(&FromHost::OverlayInput { label: l.label.clone(), input: i }, &[]);
    let on_button = |l: &Layer, (x, y): (f32, f32)| l.press.get().is_some_and(|[left, top, w, h]| x >= left && y >= top && x < left + w && y < top + h);
    {
        let l = layer.clone();
        hooks.push(surface.connect_motion_notify_event(move |a, e| {
            let (x, y) = dev(a, e.position());
            if !taken(&l) && !l.pressed.get() && !on_button(&l, (x, y)) {
                return glib::Propagation::Proceed;
            }
            let held = if e.state().contains(gdk::ModifierType::BUTTON1_MASK) { Some(1) } else { None };
            input(&l, Input::Move { x, y, mods: mods_of(e.state()), held });
            glib::Propagation::Stop
        }));
    }
    {
        let l = layer.clone();
        hooks.push(surface.connect_button_press_event(move |a, e| {
            if !taken(&l) {
                if !on_button(&l, dev(a, e.position())) {
                    return glib::Propagation::Proceed;
                }
                l.pressed.set(true);
            }
            if e.event_type() != gdk::EventType::ButtonPress {
                return glib::Propagation::Stop;
            }
            if l.open.get() {
                a.grab_focus();
            }
            let (x, y) = dev(a, e.position());
            let clicks = l.click(x, y);
            input(&l, Input::Down { x, y, button: e.button() as u8, clicks, mods: mods_of(e.state()) });
            glib::Propagation::Stop
        }));
    }
    {
        let l = layer.clone();
        hooks.push(surface.connect_button_release_event(move |a, e| {
            if !l.pressed.replace(false) && !taken(&l) {
                return glib::Propagation::Proceed;
            }
            let (x, y) = dev(a, e.position());
            input(&l, Input::Up { x, y, button: e.button() as u8, mods: mods_of(e.state()) });
            glib::Propagation::Stop
        }));
    }
    {
        let l = layer.clone();
        hooks.push(surface.connect_scroll_event(move |a, e| {
            if !taken(&l) {
                return glib::Propagation::Proceed;
            }
            let (x, y) = dev(a, e.position());
            let s = f64::from(a.scale_factor().max(1));
            let (dx, dy, precise) = match e.direction() {
                gdk::ScrollDirection::Up => (0., 1., false),
                gdk::ScrollDirection::Down => (0., -1., false),
                gdk::ScrollDirection::Left => (1., 0., false),
                gdk::ScrollDirection::Right => (-1., 0., false),
                _ => {
                    let (dx, dy) = e.delta();
                    ((-dx * 40. * s) as f32, (-dy * 40. * s) as f32, true)
                }
            };
            let (dx, dy) = if precise { (dx as f32, dy as f32) } else { (dx as f32, dy as f32) };
            input(&l, Input::Scroll { x, y, dx, dy, precise, mods: mods_of(e.state()) });
            glib::Propagation::Stop
        }));
    }
    {
        let l = layer.clone();
        hooks.push(surface.connect_leave_notify_event(move |a, e| {
            if taken(&l) {
                let (x, y) = dev(a, e.position());
                input(&l, Input::Leave { x, y });
            }
            glib::Propagation::Proceed
        }));
    }
    // A touch the page selects for is never turned into a pointer's events.
    if layer.page.is_some() {
        let l = layer.clone();
        hooks.push(surface.connect_touch_event(move |a, e| {
            let Some(at) = e.coords() else { return if taken(&l) { glib::Propagation::Stop } else { glib::Propagation::Proceed } };
            let (x, y) = dev(a, at);
            if !taken(&l) {
                match e.event_type() {
                    gdk::EventType::TouchBegin if on_button(&l, (x, y)) => l.pressed.set(true),
                    gdk::EventType::TouchUpdate if l.pressed.get() => {}
                    gdk::EventType::TouchEnd | gdk::EventType::TouchCancel if l.pressed.replace(false) => {}
                    _ => return glib::Propagation::Proceed,
                }
            }
            let mods = e.state().map_or(0, mods_of);
            match e.event_type() {
                gdk::EventType::TouchBegin => input(&l, Input::Down { x, y, button: 1, clicks: 1, mods }),
                gdk::EventType::TouchUpdate => input(&l, Input::Move { x, y, mods, held: Some(1) }),
                _ => input(&l, Input::Up { x, y, button: 1, mods }),
            }
            glib::Propagation::Stop
        }));
    }
    for down in [true, false] {
        let l = layer.clone();
        let f = move |_: &gtk::Widget, e: &gdk::EventKey| {
            if !taken(&l) {
                return glib::Propagation::Proceed;
            }
            let (key, text) = key_of(e.keyval());
            input(&l, Input::Key { down, key, text, mods: mods_of(e.state()), held: false });
            glib::Propagation::Stop
        };
        hooks.push(if down { surface.connect_key_press_event(f) } else { surface.connect_key_release_event(f) });
    }
    *layer.hooks.borrow_mut() = hooks;
    layer
}

impl Layer {
    fn paint(&self, a: &gtk::Widget, cr: &cairo::Context) {
        // Each frame below redraws what lies over it: only the overlay's ink is painted.
        if let Some(f) = self.frame.borrow().as_ref().filter(|f| f.ink[2] > 0 && f.ink[3] > 0) {
            let k = 1. / f64::from(a.scale_factor().max(1));
            let _ = cr.save();
            cr.scale(k, k);
            let [x, y, w, h] = f.ink.map(f64::from);
            cr.rectangle(x, y, w, h);
            cr.clip();
            let _ = cr.set_source_surface(&f.surface, 0., 0.);
            let _ = cr.paint();
            let _ = cr.restore();
        }
        // A move can trail the overlay's close.
        if let Some([x, y, d, border]) = self.pointer.get().filter(|_| self.open.get()) {
            let k = 1. / f64::from(a.scale_factor().max(1));
            let [x, y, d, border] = [x, y, d, border].map(|v| f64::from(v) * k);
            let _ = cr.save();
            cr.new_path();
            cr.arc(x, y, (d - border) / 2., 0., std::f64::consts::TAU);
            cr.set_source_rgba(0., 0., 0., 0.45);
            let _ = cr.fill_preserve();
            cr.set_line_width(border);
            cr.set_source_rgb(1., 1., 1.);
            let _ = cr.stroke();
            let _ = cr.restore();
        }
        if self.owed.replace(false) {
            (self.send)(&FromHost::OverlayShown { label: self.label.clone() }, &[]);
        }
    }

    /// Whether `e` was one of the overlay's keys, now passed to the app.
    fn hotkey(&self, e: &gdk::EventKey) -> bool {
        wire_code(e).is_some_and(|code| self.shortcut(&code, mods_of(e.state())))
    }

    fn shortcut(&self, code: &str, mods: u8) -> bool {
        let which = self.keys.borrow().iter().position(|(k, m)| *k == code && *m == mods);
        if let Some(which) = which {
            (self.send)(&FromHost::Hotkey { label: self.label.clone(), which: which as u8 }, &[]);
        }
        which.is_some()
    }

    /// How many presses in a row this one is.
    fn click(&self, x: f32, y: f32) -> u8 {
        let (at, px, py, n) = self.clicks.get();
        let again = at.is_some_and(|t| t.elapsed() < Duration::from_millis(400)) && (px - f64::from(x)).abs() < 6. && (py - f64::from(y)).abs() < 6.;
        let clicks = if again { n.saturating_add(1) } else { 1 };
        self.clicks.set((Some(Instant::now()), f64::from(x), f64::from(y), clicks));
        clicks
    }

    /// Input from the surface of its own: whether it was one of the overlay's keys.
    fn heard(&self, event: input_layer::Event) -> bool {
        use input_layer::Event;
        let input = match event {
            Event::Move { x, y, mods, held } => Input::Move { x, y, mods, held: held.then_some(1) },
            Event::Down { x, y, button, mods } => Input::Down { x, y, button, clicks: self.click(x, y), mods },
            Event::Up { x, y, button, mods } => Input::Up { x, y, button, mods },
            Event::Scroll { x, y, dx, dy, precise, mods } => Input::Scroll { x, y, dx, dy, precise, mods },
            Event::Leave { x, y } => Input::Leave { x, y },
            Event::Key { down, key, sym, mods } => {
                if down && crate::keys::evdev_code(key).is_some_and(|code| self.shortcut(code, mods)) {
                    return true;
                }
                let (key, text) = key_of(sym.into());
                Input::Key { down, key, text, mods, held: false }
            }
        };
        (self.send)(&FromHost::OverlayInput { label: self.label.clone(), input }, &[]);
        false
    }

    /// The game is in front at `cover`, or isn't, or the desktop has no such surface.
    pub fn cover(self: &Rc<Self>, cover: Option<Cover>) {
        if *self.cover.borrow() == cover {
            return;
        }
        *self.cover.borrow_mut() = cover.clone();
        if let (Some(cover), Some(held)) = (&cover, self.held.borrow().as_ref())
            && held.output() == cover.output
        {
            held.move_to(cover.clone());
            return;
        }
        let held = self.held.borrow_mut().take();
        drop(held);
        if cover.is_some() && self.open.get() {
            self.take();
        }
    }

    /// A surface of its own for the pointer and keyboard: a game that locked the mouse lets go,
    /// and no window opens to unfullscreen it. `false` where there is none to be had.
    fn hold(self: &Rc<Self>) -> bool {
        let Some(cover) = self.cover.borrow().clone() else { return false };
        if self.held.borrow().is_some() {
            return true;
        }
        let l = Rc::downgrade(self);
        let held = InputLayer::open(cover, Rc::new(move |e| l.upgrade().is_some_and(|l| l.heard(e))));
        let ok = held.is_some();
        *self.held.borrow_mut() = held;
        ok
    }

    /// Gives the open overlay its input.
    fn take(self: &Rc<Self>) {
        if self.hold() {
            return;
        }
        self.shape(None);
        if self.native.get() {
            self.open_sink();
        } else if let Some(top) = self.top.borrow().as_ref() {
            grab_keyboard(top, self.open.clone(), 0);
        }
    }

    /// Tells the app what to draw at: the area in device pixels, and how big a point is there.
    fn sized(&self, a: &gtk::Widget, alloc: &gtk::Allocation) {
        let s = a.scale_factor().max(1);
        let size = ((alloc.width() * s) as f32, (alloc.height() * s) as f32);
        // GTK scales windows by whole numbers only: a desktop set to 150% says so in its DPI.
        let dpi = gtk::Settings::default().map_or(0, |g| g.gtk_xft_dpi());
        let scale = self.zoom.get().unwrap_or_else(|| ui_scale(s, dpi));
        (self.send)(&FromHost::OverlaySize { label: self.label.clone(), size, scale }, &[]);
    }

    pub fn set_zoom(&self, zoom: Option<f32>) {
        let alloc = self.surface.allocation();
        // Before its first allocation there is no size to tell; that one carries the new scale.
        if self.zoom.replace(zoom) != zoom && alloc.width() > 1 {
            self.sized(&self.surface, &alloc);
        }
    }

    pub fn set_native(&self, native: bool) {
        self.native.set(native);
        if !native {
            self.drop_sink();
        }
    }

    /// The native game below lost the keyboard: an open overlay shuts, and lets its grab go.
    pub fn lost_front(&self) {
        if self.native.get() && self.open.get() {
            (self.send)(&FromHost::Dismiss { label: self.label.clone() }, &[]);
        }
    }

    fn drop_sink(&self) {
        let sink = self.sink.borrow_mut().take();
        if let Some(sink) = sink {
            if let Some(seat) = sink.display().default_seat() {
                seat.ungrab();
            }
            // SAFETY: a window of this layer's own, taken out of it above.
            unsafe { sink.destroy() };
        }
    }

    /// A window of its own for the keyboard over a native game. Compositors give a window over
    /// all others no keys there: GNOME and KDE want an ordinary window asking to be activated,
    /// Sway refuses that under a fullscreen game but honours a grab.
    fn open_sink(self: &Rc<Self>) {
        if self.sink.borrow().is_some() {
            return;
        }
        let grabs = std::env::var_os("SWAYSOCK").is_some();
        let sink = gtk::Window::new(if grabs { gtk::WindowType::Popup } else { gtk::WindowType::Toplevel });
        sink.set_role(crate::keys::SINK_ROLE);
        sink.set_title("Vector"); // i18n-exempt: product name
        sink.set_decorated(false);
        sink.set_skip_taskbar_hint(true);
        sink.set_skip_pager_hint(true);
        sink.set_keep_above(true);
        sink.set_app_paintable(true);
        if let Some(v) = WidgetExt::screen(&sink).and_then(|s| s.rgba_visual()) {
            sink.set_visual(Some(&v));
        }
        sink.connect_draw(|_, cr| {
            cr.set_operator(cairo::Operator::Source);
            cr.set_source_rgba(0., 0., 0., 0.);
            let _ = cr.paint();
            glib::Propagation::Proceed
        });
        sink.add_events(gdk::EventMask::KEY_PRESS_MASK | gdk::EventMask::KEY_RELEASE_MASK | gdk::EventMask::FOCUS_CHANGE_MASK | gdk::EventMask::PROPERTY_CHANGE_MASK);
        sink.resize(1, 1);
        for down in [true, false] {
            let l = self.clone();
            let f = move |_: &gtk::Window, e: &gdk::EventKey| {
                if !(down && l.hotkey(e)) {
                    let (key, text) = key_of(e.keyval());
                    (l.send)(&FromHost::OverlayInput { label: l.label.clone(), input: Input::Key { down, key, text, mods: mods_of(e.state()), held: false } }, &[]);
                }
                glib::Propagation::Stop
            };
            if down {
                sink.connect_key_press_event(f);
            } else {
                sink.connect_key_release_event(f);
            }
        }
        let l = self.clone();
        sink.connect_focus_out_event(move |_, _| {
            // Still ours and still open: another window took the keyboard from the overlay.
            if !grabs && l.open.get() && l.sink.borrow().is_some() {
                (l.send)(&FromHost::Dismiss { label: l.label.clone() }, &[]);
            }
            glib::Propagation::Proceed
        });
        *self.sink.borrow_mut() = Some(sink.clone());
        if !grabs {
            stamp(&sink);
        }
        sink.show_all();
        if grabs {
            grab_keyboard(&sink, self.open.clone(), 0);
        } else {
            sink.present();
            activate(&sink);
            // Once the window manager has had time to place it.
            let (l, sink) = (self.clone(), sink.downgrade());
            glib::timeout_add_local_once(Duration::from_millis(150), move || {
                if let Some((_, x, y)) = sink.upgrade().and_then(|s| s.window()).map(|w| w.origin())
                    && let Some(tell) = l.landed.borrow().as_ref()
                {
                    tell(x, y);
                }
            });
        }
    }

    pub fn on_keys_window_placed(&self, tell: impl Fn(i32, i32) + 'static) {
        *self.landed.borrow_mut() = Some(Box::new(tell));
    }

    /// The overlay stands in `window` of its own: input passes through it to the game below.
    pub fn set_top(self: &Rc<Self>, window: &gtk::Window) {
        // A window over all others that may take focus is given it as it shows, by some.
        window.set_type_hint(gdk::WindowTypeHint::Notification);
        *self.top.borrow_mut() = Some(window.clone());
        let l = self.clone();
        window.connect_realize(move |_| l.shape(Some(&cairo::Region::create())));
    }

    pub fn keys(&self) -> Vec<(String, u8)> {
        self.keys.borrow().clone()
    }

    pub fn configure(&self, shm: String, keys: Vec<(String, u8)>) {
        *self.keys.borrow_mut() = keys;
        let mut cur = self.shm.borrow_mut();
        if cur.as_ref().is_some_and(|(p, _)| *p == shm) {
            return;
        }
        *self.frame.borrow_mut() = None;
        *cur = Some((shm, None));
    }

    /// A frame landed in shared memory: map it (once per size) and show what changed.
    pub fn frame(&self, size: (u32, u32), scale: f32, damage: [u32; 4], ink: [u32; 4], send: fn(&FromHost, &[u8])) {
        let stale = self.frame.borrow().as_ref().is_none_or(|f| f.size != size);
        if stale {
            let path = self.shm.borrow().as_ref().map(|(p, _)| p.clone());
            let Some(path) = path else { return };
            let map = std::fs::OpenOptions::new().read(true).write(true).open(&path).and_then(|f| unsafe { memmap2::MmapMut::map_mut(&f) });
            let Ok(map) = map else {
                send(&FromHost::OverlayShown { label: self.label.clone() }, &[]);
                return;
            };
            let need = size.0 as usize * size.1 as usize * 4;
            if map.len() < need {
                send(&FromHost::OverlayShown { label: self.label.clone() }, &[]);
                return;
            }
            // SAFETY: the mapping outlives the surface: both live in the same `Frame`, the surface
            // dropped first, and the app writes it only between a frame's `OverlayShown` and the next.
            let surface = unsafe { cairo::ImageSurface::create_for_data_unsafe(map.as_ptr() as *mut u8, cairo::Format::ARgb32, size.0 as i32, size.1 as i32, (size.0 * 4) as i32) };
            let Ok(surface) = surface else {
                send(&FromHost::OverlayShown { label: self.label.clone() }, &[]);
                return;
            };
            *self.frame.borrow_mut() = Some(Frame { _map: map, surface, size, scale, ink });
        }
        if let Some(f) = self.frame.borrow_mut().as_mut() {
            f.scale = scale;
            f.ink = ink;
            f.surface.mark_dirty();
        }
        self.owed.set(true);
        let s = self.surface.scale_factor().max(1) as u32;
        if self.surface.is_drawable() {
            self.redraw((damage[0] / s) as i32, (damage[1] / s) as i32, damage[2].div_ceil(s) as i32 + 1, damage[3].div_ceil(s) as i32 + 1);
        } else if self.owed.replace(false) {
            send(&FromHost::OverlayShown { label: self.label.clone() }, &[]);
        }
    }

    fn redraw(&self, x: i32, y: i32, w: i32, h: i32) {
        if self.page.is_some() {
            queue_page_draw(&self.surface, x, y, w, h);
        } else {
            self.surface.queue_draw_area(x, y, w, h);
        }
    }

    /// Moves the controller's pointer, repainting only where it was and where it is.
    pub fn point(&self, at: Option<[f32; 4]>) {
        let was = self.pointer.replace(at);
        if was == at {
            return;
        }
        let s = self.surface.scale_factor().max(1) as f32;
        for [x, y, d, _] in [was, at].into_iter().flatten() {
            let r = d / 2. + 1.;
            let side = (2. * r / s).ceil() as i32 + 1;
            self.redraw(((x - r) / s).floor() as i32, ((y - r) / s).floor() as i32, side, side);
        }
    }

    /// A button showing while closed: presses there are the overlay's.
    pub fn press_area(&self, area: Option<[f32; 4]>) {
        self.press.set(area);
    }

    /// Open: the overlay takes every press and the keyboard. Closed: the game has both.
    pub fn input(self: &Rc<Self>, open: bool) {
        self.open.set(open);
        if open {
            // A captured mouse could not reach the overlay.
            if let Some(page) = &self.page {
                use webkit2gtk::WebViewExt;
                page.evaluate_javascript("document.exitPointerLock()", None, None, None::<&gtk::gio::Cancellable>, |_| ()); // i18n-exempt: page script
            } else {
                self.take();
            }
            self.surface.grab_focus();
        } else {
            self.point(None);
            let held = self.held.borrow_mut().take();
            drop(held);
            self.drop_sink();
            if let Some(seat) = self.top.borrow().as_ref().and_then(|t| t.display().default_seat()) {
                seat.ungrab();
            }
            if self.page.is_none() {
                self.shape(Some(&cairo::Region::create()));
            }
            self.web.grab_focus();
        }
    }

    /// What of an area of the overlay's own takes the pointer: `None` is all of it.
    fn shape(&self, region: Option<&cairo::Region>) {
        self.surface.input_shape_combine_region(region);
        if let Some(top) = self.top.borrow().as_ref() {
            top.input_shape_combine_region(region);
        }
    }

    /// Takes the layer off a page whose overlay was turned off: nothing painted, no keys taken.
    pub fn retire(self: &Rc<Self>, view: webkit2gtk::WebView) {
        self.replay(None, view);
        // The window's key handler outlives the layer: with no keys, everything passes.
        self.keys.borrow_mut().clear();
        self.input(false);
        for hook in self.hooks.take() {
            self.surface.disconnect(hook);
        }
        self.surface.queue_draw();
    }

    /// Instant replay from the WebView's own pictures: `None` stops it and frees the ring.
    pub fn replay(&self, spec: Option<ReplaySpec>, view: webkit2gtk::WebView) {
        let had = self.replay.borrow_mut().take();
        if let Some((r, src)) = had {
            src.remove();
            if let Some(spec) = spec {
                let fps = spec.fps.min(30);
                r.set_spec(Spec { secs: spec.secs, max: spec.max, fps, kbps: spec.kbps });
                let src = self.tick(r.clone(), fps, view);
                *self.replay.borrow_mut() = Some((r, src));
            }
            return;
        }
        let Some(spec) = spec else { return };
        // WebKitGTK's snapshots are slow: 30 fps is the most this host keeps.
        let fps = spec.fps.min(30);
        let r = Replay::new(Spec { secs: spec.secs, max: spec.max, fps, kbps: spec.kbps });
        let src = self.tick(r.clone(), fps, view);
        *self.replay.borrow_mut() = Some((r, src));
    }

    fn tick(&self, r: Arc<Replay>, fps: u32, view: webkit2gtk::WebView) -> glib::SourceId {
        let busy = self.snapping.clone();
        glib::timeout_add_local(Duration::from_micros(1_000_000 / u64::from(fps.max(1))), move || {
            if busy.get() || !r.wants() {
                return glib::ControlFlow::Continue;
            }
            busy.set(true);
            let (r, busy) = (r.clone(), busy.clone());
            snapshot(&view, move |pic| {
                busy.set(false);
                if let Some((bgra, w, h, stride)) = pic {
                    r.push_bgra(bgra, w, h, stride);
                }
            });
            glib::ControlFlow::Continue
        })
    }

    pub fn save_clip(&self, path: String, done: impl FnOnce(Result<u32, String>) + 'static) {
        let Some(r) = self.replay.borrow().as_ref().map(|(r, _)| r.clone()) else {
            return done(Err("instant replay is off".into())); // i18n-exempt: log only
        };
        save_in_background(move || r.save(std::path::Path::new(&path)), done);
    }
}

/// WebKitGTK before 2.54 flips the clip along with its shared-memory picture, so it paints the
/// mirror image of what GTK asked for and leaves the window's background: ask for both.
fn queue_page_draw(page: &gtk::Widget, x: i32, y: i32, w: i32, h: i32) {
    page.queue_draw_area(x, y, w, h);
    page.queue_draw_area(x, page.allocated_height() - y - h, w, h);
}

/// Redraws after a repaint that wasn't asked for in such a pair, as when a window uncovers the page.
pub fn mend_partial_draws(page: &webkit2gtk::WebView) {
    page.connect_draw(|page, cr| {
        if let Ok((x1, y1, x2, y2)) = cr.clip_extents()
            && (y1 + y2 - f64::from(page.allocated_height())).abs() > 1.
        {
            queue_page_draw(page.upcast_ref(), x1 as i32, y1 as i32, (x2 - x1).ceil() as i32, (y2 - y1).ceil() as i32);
        }
        glib::Propagation::Proceed
    });
}

/// Runs `work` on a thread of its own and answers `done` on this main loop.
pub fn save_in_background(work: impl FnOnce() -> Result<u32, String> + Send + 'static, done: impl FnOnce(Result<u32, String>) + 'static) {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(work());
    });
    let mut done = Some(done);
    glib::timeout_add_local(Duration::from_millis(20), move || match rx.try_recv() {
        Ok(res) => {
            if let Some(d) = done.take() {
                d(res);
            }
            glib::ControlFlow::Break
        }
        Err(std::sync::mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(_) => {
            if let Some(d) = done.take() {
                d(Err("clip writer stopped".into())); // i18n-exempt: log only
            }
            glib::ControlFlow::Break
        }
    });
}

/// The page's pixels now, as BGRA.
pub fn snapshot(view: &webkit2gtk::WebView, done: impl FnOnce(Option<(Vec<u8>, usize, usize, usize)>) + 'static) {
    use webkit2gtk::WebViewExt;
    view.snapshot(webkit2gtk::SnapshotRegion::Visible, webkit2gtk::SnapshotOptions::NONE, None::<&gtk::gio::Cancellable>, move |res| {
        let pic = res.ok().and_then(|s| {
            let mut img = cairo::ImageSurface::try_from(s).ok()?;
            img.flush();
            let (w, h, stride) = (img.width() as usize, img.height() as usize, img.stride() as usize);
            let data = img.data().ok()?.to_vec();
            Some((data, w, h, stride))
        });
        done(pic);
    });
}

/// A PNG of the page at `path`.
pub fn screenshot(view: &webkit2gtk::WebView, path: String, done: impl FnOnce(Result<u32, String>) + 'static) {
    snapshot(view, move |pic| {
        let Some((bgra, w, h, stride)) = pic else { return done(Err("no picture".into())) }; // i18n-exempt: log only
        done(write_png(&path, &bgra, w, h, stride).map(|_| 0));
    });
}

/// A PNG at `path` from premultiplied BGRA rows `stride` bytes apart.
pub fn write_png(path: &str, bgra: &[u8], w: usize, h: usize, stride: usize) -> Result<(), String> {
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for p in bgra[y * stride..y * stride + w * 4].chunks_exact(4) {
            let a = p[3].max(1) as u32;
            // Un-premultiply: cairo keeps colour multiplied by alpha.
            let un = |c: u8| ((u32::from(c) * 255 + a / 2) / a).min(255) as u8;
            rgba.extend_from_slice(&[un(p[2]), un(p[1]), un(p[0]), p[3]]);
        }
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(&rgba).map_err(|e| e.to_string())
}

/// `xft_dpi` is in 1024ths, unset when not positive.
fn ui_scale(window: i32, xft_dpi: i32) -> f32 {
    let dpi = xft_dpi.max(0) as f32 / (96. * 1024.);
    dpi.clamp(window as f32, window.max(4) as f32)
}

fn dev(a: &gtk::Widget, (x, y): (f64, f64)) -> (f32, f32) {
    let s = f64::from(a.scale_factor().max(1));
    ((x * s) as f32, (y * s) as f32)
}

fn mods_of(m: gdk::ModifierType) -> u8 {
    let mut out = 0;
    if m.contains(gdk::ModifierType::SHIFT_MASK) {
        out |= wire::SHIFT;
    }
    if m.contains(gdk::ModifierType::CONTROL_MASK) {
        out |= wire::CTRL;
    }
    if m.contains(gdk::ModifierType::MOD1_MASK) {
        out |= wire::ALT;
    }
    if m.contains(gdk::ModifierType::SUPER_MASK) || m.contains(gdk::ModifierType::MOD4_MASK) {
        out |= wire::SUPER;
    }
    out
}

/// The pressed key's physical position, as a W3C code.
fn wire_code(e: &gdk::EventKey) -> Option<String> {
    let hw = u32::from(e.hardware_keycode());
    crate::keys::evdev_code(hw.saturating_sub(8)).map(str::to_string)
}

/// The key as GPUI names it, and the text it types.
fn key_of(v: gdk::keys::Key) -> (String, Option<String>) {
    use gdk::keys::constants as k;
    let named = match v {
        k::Return | k::KP_Enter => Some("enter"),
        k::BackSpace => Some("backspace"),
        k::Tab | k::ISO_Left_Tab => Some("tab"),
        k::Escape => Some("escape"),
        k::Delete => Some("delete"),
        k::Left => Some("left"),
        k::Right => Some("right"),
        k::Up => Some("up"),
        k::Down => Some("down"),
        k::Home => Some("home"),
        k::End => Some("end"),
        k::Page_Up => Some("pageup"),
        k::Page_Down => Some("pagedown"),
        k::space => Some("space"),
        k::Shift_L | k::Shift_R => Some("shift"),
        k::Control_L | k::Control_R => Some("control"),
        k::Alt_L | k::Alt_R => Some("alt"),
        k::Super_L | k::Super_R => Some("platform"),
        _ => None,
    };
    let text = v.to_unicode().filter(|c| !c.is_control()).map(|c| c.to_string());
    if let Some(n) = named {
        return (n.to_string(), if n == "space" { Some(" ".into()) } else { None });
    }
    let key = v.to_lower().to_unicode().map(|c| c.to_string()).unwrap_or_else(|| v.name().map(|n| n.to_lowercase()).unwrap_or_default());
    (key, text)
}

unsafe extern "C" {
    fn gdk_x11_window_get_xid(window: *mut gdk::ffi::GdkWindow) -> std::ffi::c_ulong;
}

unsafe extern "C" {
    /// The X server's clock now. The window must hear its own property changes, or this waits forever.
    fn gdk_x11_get_server_time(window: *mut gdk::ffi::GdkWindow) -> u32;
    fn gdk_x11_window_set_user_time(window: *mut gdk::ffi::GdkWindow, timestamp: u32);
}

/// Dates a window from now, before it shows. GDK would date it from the last input this helper
/// saw, and GNOME gives no keys to a window older than the game's last one.
fn stamp(window: &gtk::Window) {
    use gtk::glib::translate::ToGlibPtr;
    window.realize();
    let Some(w) = window.window() else { return };
    // SAFETY: programs' overlays exist only where GDK is on X11, and the window is live and was
    // made with `PROPERTY_CHANGE_MASK`.
    unsafe { gdk_x11_window_set_user_time(w.to_glib_none().0, gdk_x11_get_server_time(w.to_glib_none().0)) };
}

/// Asks to be the active window, as a pager does: compositors grant that with no click first.
fn activate(window: &gtk::Window) {
    use gtk::glib::translate::ToGlibPtr;
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ClientMessageEvent, ConnectionExt, EventMask};
    let Some(shown) = window.window() else { return };
    // SAFETY: programs' overlays exist only where GDK is on X11, and the window is live.
    let id = unsafe { gdk_x11_window_get_xid(shown.to_glib_none().0) } as u32;
    WidgetExt::display(window).sync();
    let Ok((conn, n)) = x11rb::connect(None) else { return };
    let root = conn.setup().roots[n].root;
    let Some(atom) = conn.intern_atom(false, b"_NET_ACTIVE_WINDOW").ok().and_then(|c| c.reply().ok()) else { return };
    // Source 2: a pager, which is not held to the focus stealing rules. It carries the time now,
    // for a compositor that holds even a pager to them.
    // SAFETY: as for the id above; this window was made with `PROPERTY_CHANGE_MASK`.
    let now = unsafe { gdk_x11_get_server_time(shown.to_glib_none().0) };
    let event = ClientMessageEvent::new(32, id, atom.atom, [2, now, 0, 0, 0]);
    let _ = conn.send_event(false, root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, event);
    let _ = conn.flush();
}

/// A window the window manager doesn't manage gets the keyboard only by grabbing it. Tried again
/// for a moment while another client still holds it, as one does while a shortcut is held down.
fn grab_keyboard(top: &gtk::Window, open: Rc<Cell<bool>>, tries: u32) {
    let (Some(w), Some(seat)) = (top.window(), top.display().default_seat()) else { return };
    if seat.grab(&w, gdk::SeatCapabilities::KEYBOARD, false, None, None, None) == gdk::GrabStatus::Success || tries >= 40 {
        return;
    }
    let top = top.clone();
    glib::timeout_add_local_once(Duration::from_millis(50), move || {
        if open.get() {
            grab_keyboard(&top, open, tries + 1);
        }
    });
}

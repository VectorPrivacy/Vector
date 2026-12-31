//! The keyboard and pointer of a program's open overlay on Hyprland: a clear layer surface over
//! the game's monitor, the picture still drawn by the window below. Focus on it ends a game's
//! mouse lock without opening a window that would unfullscreen it, and the desktop hands both
//! back when it goes. Compiled into `vector-app-miniapp` only.

use std::cell::RefCell;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::rc::{Rc, Weak};
use std::time::Duration;

use gtk::glib;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::{wl_buffer, wl_compositor, wl_keyboard, wl_output, wl_pointer, wl_region, wl_registry, wl_seat, wl_shm, wl_shm_pool, wl_surface};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::wp::cursor_shape::v1::client::{wp_cursor_shape_device_v1, wp_cursor_shape_manager_v1};
use wayland_protocols::wp::viewporter::client::{wp_viewport, wp_viewporter};
use wayland_protocols_wlr::layer_shell::v1::client::{zwlr_layer_shell_v1, zwlr_layer_surface_v1};
use xkbcommon::xkb;

/// Where the overlay is, in the X server's pixels: its game's monitor and its own frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Cover {
    pub output: String,
    pub monitor: [i32; 4],
    pub frame: [i32; 4],
}

/// What the surface hears, placed in the overlay's own pixels.
pub enum Event {
    Move { x: f32, y: f32, mods: u8, held: bool },
    Down { x: f32, y: f32, button: u8, mods: u8 },
    Up { x: f32, y: f32, button: u8, mods: u8 },
    Scroll { x: f32, y: f32, dx: f32, dy: f32, precise: bool, mods: u8 },
    Leave { x: f32, y: f32 },
    /// `key` is the evdev code, `sym` what the layout makes of it.
    Key { down: bool, key: u32, sym: u32, mods: u8 },
}

/// Says whether a key press was taken as a shortcut: such a press isn't repeated.
type Heard = Rc<dyn Fn(Event) -> bool>;

/// The X button number, as the window's own events carry it.
fn button_of(code: u32) -> u8 {
    match code {
        0x111 => 3,
        0x112 => 2,
        0x113 => 8,
        0x114 => 9,
        _ => 1,
    }
}

#[derive(Default)]
struct Axis {
    /// From a touchpad or the like: pixels, not wheel steps.
    smooth: bool,
    value: (f64, f64),
    steps: (f64, f64),
}

struct State {
    heard: Heard,
    cover: Cover,
    pipe: Weak<RefCell<Pipe>>,
    compositor: wl_compositor::WlCompositor,
    surface: wl_surface::WlSurface,
    layer: Option<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1>,
    viewport: wp_viewport::WpViewport,
    shapes: Option<wp_cursor_shape_manager_v1::WpCursorShapeManagerV1>,
    buffer: wl_buffer::WlBuffer,
    outputs: Vec<(wl_output::WlOutput, String)>,
    /// The surface's size once configured.
    size: (i32, i32),
    /// Holding the keyboard outright, as it does until the pointer first leaves.
    exclusive: bool,
    at: (f64, f64),
    held: bool,
    axis: Axis,
    xkb: xkb::Context,
    keys: Option<xkb::State>,
    /// Keys a second and milliseconds before the first repeat.
    rate: (i32, i32),
    repeating: Option<(u32, glib::SourceId)>,
}

impl State {
    /// The X server's pixels per surface pixel.
    fn ratio(&self) -> (f64, f64) {
        let per = |x: i32, s: i32| if s > 0 { f64::from(x) / f64::from(s) } else { 1. };
        (per(self.cover.monitor[2], self.size.0), per(self.cover.monitor[3], self.size.1))
    }

    /// The frame's place on its monitor.
    fn offset(&self) -> (f64, f64) {
        (f64::from(self.cover.frame[0] - self.cover.monitor[0]), f64::from(self.cover.frame[1] - self.cover.monitor[1]))
    }

    fn here(&self) -> (f32, f32) {
        let ((sx, sy), (ox, oy)) = (self.ratio(), self.offset());
        ((self.at.0 * sx - ox) as f32, (self.at.1 * sy - oy) as f32)
    }

    fn mods(&self) -> u8 {
        let Some(keys) = &self.keys else { return 0 };
        [(xkb::MOD_NAME_SHIFT, crate::wire::SHIFT), (xkb::MOD_NAME_CTRL, crate::wire::CTRL), (xkb::MOD_NAME_ALT, crate::wire::ALT), (xkb::MOD_NAME_LOGO, crate::wire::SUPER)]
            .into_iter()
            .filter(|(name, _)| keys.mod_name_is_active(name, xkb::STATE_MODS_EFFECTIVE))
            .fold(0, |m, (_, bit)| m | bit)
    }

    /// Only the game's own area takes the pointer: beside a windowed game the desktop stays usable.
    fn region(&self, qh: &QueueHandle<State>) {
        if self.size.0 <= 0 {
            return;
        }
        let ((sx, sy), (ox, oy)) = (self.ratio(), self.offset());
        let region = self.compositor.create_region(qh, ());
        let [_, _, w, h] = self.cover.frame;
        region.add((ox / sx).floor() as i32, (oy / sy).floor() as i32, (f64::from(w) / sx).ceil() as i32, (f64::from(h) / sy).ceil() as i32);
        self.surface.set_input_region(Some(&region));
        region.destroy();
    }

    fn key(&mut self, key: u32, down: bool) -> bool {
        let Some(keys) = &self.keys else { return false };
        let sym = keys.key_get_one_sym((key + 8).into()).raw();
        (self.heard)(Event::Key { down, key, sym, mods: self.mods() })
    }

    fn stop_repeat(&mut self) {
        if let Some((_, source)) = self.repeating.take() {
            source.remove();
        }
    }

    /// Wayland sends a key once: repeating it is the client's part.
    fn repeat(&mut self, key: u32) {
        self.stop_repeat();
        let (rate, delay) = self.rate;
        if rate <= 0 || !self.keys.as_ref().is_some_and(|k| k.get_keymap().key_repeats((key + 8).into())) {
            return;
        }
        let every = Duration::from_millis(1000 / rate.clamp(1, 1000) as u64);
        let pipe = self.pipe.clone();
        // The first wait is the longer one: the source swaps itself for the steady one.
        let first = glib::timeout_add_local_once(Duration::from_millis(delay.max(0) as u64), move || {
            let Some(strong) = pipe.upgrade() else { return };
            let steady = glib::timeout_add_local(every, move || match pipe.upgrade() {
                Some(p) => {
                    p.borrow_mut().state.key(key, true);
                    glib::ControlFlow::Continue
                }
                None => glib::ControlFlow::Break,
            });
            let mut p = strong.borrow_mut();
            p.state.repeating = Some((key, steady));
            p.state.key(key, true);
        });
        self.repeating = Some((key, first));
    }
}

struct Pipe {
    queue: EventQueue<State>,
    state: State,
}

/// Whether the desktop can give such a surface.
pub fn available() -> bool {
    let shell = || {
        let conn = Connection::connect_to_env().ok()?;
        let (globals, queue) = registry_queue_init::<State>(&conn).ok()?;
        globals.bind::<zwlr_layer_shell_v1::ZwlrLayerShellV1, _, _>(&queue.handle(), 4..=4, ()).ok()
    };
    shell().is_some()
}

pub struct InputLayer {
    conn: Connection,
    pipe: Rc<RefCell<Pipe>>,
    watch: Rc<RefCell<Option<glib::SourceId>>>,
}

impl InputLayer {
    /// `None` where the desktop can't give one: the caller takes the keyboard another way.
    pub fn open(cover: Cover, heard: Heard) -> Option<InputLayer> {
        let conn = Connection::connect_to_env().ok()?;
        let (globals, mut queue) = registry_queue_init::<State>(&conn).ok()?;
        let qh = queue.handle();
        let compositor: wl_compositor::WlCompositor = globals.bind(&qh, 4..=4, ()).ok()?;
        // Version 4 is the first with focus that can be given up and taken back.
        let shell: zwlr_layer_shell_v1::ZwlrLayerShellV1 = globals.bind(&qh, 4..=4, ()).ok()?;
        let viewporter: wp_viewporter::WpViewporter = globals.bind(&qh, 1..=1, ()).ok()?;
        let shm: wl_shm::WlShm = globals.bind(&qh, 1..=1, ()).ok()?;
        let _: wl_seat::WlSeat = globals.bind(&qh, 5..=8, ()).ok()?;
        let shapes = globals.bind(&qh, 1..=1, ()).ok();
        let outputs = globals
            .contents()
            .clone_list()
            .iter()
            .filter(|g| g.interface == wl_output::WlOutput::interface().name && g.version >= 4)
            .map(|g| (globals.registry().bind(g.name, 4, &qh, ()), String::new()))
            .collect();

        // SAFETY: a fresh descriptor of our own, owned from here.
        let memory = unsafe {
            let fd = libc::memfd_create(c"vector-overlay".as_ptr(), libc::MFD_CLOEXEC);
            (fd >= 0).then(|| OwnedFd::from_raw_fd(fd))?
        };
        // Grown with zeroes: one clear pixel.
        // SAFETY: the descriptor above.
        if unsafe { libc::ftruncate(memory.as_raw_fd(), 4) } != 0 {
            return None;
        }
        let pool = shm.create_pool(memory.as_fd(), 4, &qh, ());
        let buffer = pool.create_buffer(0, 1, 1, 4, wl_shm::Format::Argb8888, &qh, ());
        pool.destroy();

        let surface = compositor.create_surface(&qh, ());
        let viewport = viewporter.get_viewport(&surface, &qh, ());
        let mut state = State {
            heard,
            cover,
            pipe: Weak::new(),
            compositor,
            surface,
            layer: None,
            viewport,
            shapes,
            buffer,
            outputs,
            size: (0, 0),
            exclusive: true,
            at: (0., 0.),
            held: false,
            axis: Axis::default(),
            xkb: xkb::Context::new(xkb::CONTEXT_NO_FLAGS),
            keys: None,
            rate: (25, 600),
            repeating: None,
        };
        // The outputs' names, so the surface is made for the game's.
        queue.roundtrip(&mut state).ok()?;
        let output = state.outputs.iter().find(|(_, name)| *name == state.cover.output).map(|(o, _)| o);
        let layer = shell.get_layer_surface(&state.surface, output, zwlr_layer_shell_v1::Layer::Overlay, "vector-overlay-input".into(), &qh, ()); // i18n-exempt: desktop protocol
        layer.set_anchor(zwlr_layer_surface_v1::Anchor::all());
        layer.set_exclusive_zone(-1);
        layer.set_keyboard_interactivity(zwlr_layer_surface_v1::KeyboardInteractivity::Exclusive);
        state.layer = Some(layer);
        state.surface.commit();
        queue.flush().ok()?;

        let pipe = Rc::new(RefCell::new(Pipe { queue, state }));
        pipe.borrow_mut().state.pipe = Rc::downgrade(&pipe);
        let watch = Rc::new(RefCell::new(None));
        let (weak, gone, fd) = (Rc::downgrade(&pipe), watch.clone(), conn.backend().poll_fd().as_raw_fd());
        let source = glib::unix_fd_add_local(fd, glib::IOCondition::IN | glib::IOCondition::HUP | glib::IOCondition::ERR, move |_, _| {
            if weak.upgrade().is_some_and(|p| p.borrow_mut().read().is_some()) {
                return glib::ControlFlow::Continue;
            }
            gone.borrow_mut().take();
            glib::ControlFlow::Break
        });
        *watch.borrow_mut() = Some(source);
        // The first configure, so it takes the keyboard before this returns to the loop.
        pipe.borrow_mut().read_roundtrip()?;
        Some(InputLayer { conn, pipe, watch })
    }

    /// The game moved or changed size on the same monitor.
    pub fn move_to(&self, cover: Cover) {
        let mut p = self.pipe.borrow_mut();
        if p.state.cover != cover {
            p.state.cover = cover;
            let qh = p.queue.handle();
            p.state.region(&qh);
            p.state.surface.commit();
            let _ = p.queue.flush();
        }
    }

    pub fn output(&self) -> String {
        self.pipe.borrow().state.cover.output.clone()
    }
}

impl Pipe {
    fn read(&mut self) -> Option<()> {
        self.queue.dispatch_pending(&mut self.state).ok()?;
        if let Some(guard) = self.queue.prepare_read() {
            match guard.read() {
                Ok(_) => {}
                Err(wayland_client::backend::WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => return None,
            }
        }
        self.queue.dispatch_pending(&mut self.state).ok()?;
        self.queue.flush().ok()
    }

    fn read_roundtrip(&mut self) -> Option<()> {
        self.queue.roundtrip(&mut self.state).ok()?;
        self.queue.flush().ok()
    }
}

impl Drop for InputLayer {
    fn drop(&mut self) {
        if let Some(source) = self.watch.borrow_mut().take() {
            source.remove();
        }
        let mut p = self.pipe.borrow_mut();
        p.state.stop_repeat();
        if let Some(layer) = p.state.layer.take() {
            layer.destroy();
        }
        p.state.surface.destroy();
        let _ = self.conn.flush();
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<wl_output::WlOutput, ()> for State {
    fn event(s: &mut Self, output: &wl_output::WlOutput, event: wl_output::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_output::Event::Name { name } = event
            && let Some(o) = s.outputs.iter_mut().find(|(o, _)| o == output)
        {
            o.1 = name;
        }
    }
}

impl Dispatch<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()> for State {
    fn event(s: &mut Self, layer: &zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, event: zwlr_layer_surface_v1::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let zwlr_layer_surface_v1::Event::Configure { serial, width, height } = event {
            layer.ack_configure(serial);
            s.size = (width as i32, height as i32);
            if s.size.0 > 0 && s.size.1 > 0 {
                s.viewport.set_destination(s.size.0, s.size.1);
                s.surface.attach(Some(&s.buffer), 0, 0);
                s.region(qh);
                s.surface.commit();
            }
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(_: &mut Self, seat: &wl_seat::WlSeat, event: wl_seat::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        if let wl_seat::Event::Capabilities { capabilities: WEnum::Value(has) } = event {
            if has.contains(wl_seat::Capability::Keyboard) {
                seat.get_keyboard(qh, ());
            }
            if has.contains(wl_seat::Capability::Pointer) {
                seat.get_pointer(qh, ());
            }
        }
    }
}

impl Dispatch<wl_keyboard::WlKeyboard, ()> for State {
    fn event(s: &mut Self, _: &wl_keyboard::WlKeyboard, event: wl_keyboard::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            wl_keyboard::Event::Keymap { format: WEnum::Value(wl_keyboard::KeymapFormat::XkbV1), fd, size } => {
                // SAFETY: the compositor's keymap, mapped privately and read once.
                let map = unsafe { xkb::Keymap::new_from_fd(&s.xkb, fd, size as usize, xkb::KEYMAP_FORMAT_TEXT_V1, xkb::KEYMAP_COMPILE_NO_FLAGS) };
                s.keys = map.ok().flatten().map(|m| xkb::State::new(&m));
            }
            wl_keyboard::Event::Leave { .. } => s.stop_repeat(),
            wl_keyboard::Event::Modifiers { mods_depressed, mods_latched, mods_locked, group, .. } => {
                if let Some(keys) = &mut s.keys {
                    keys.update_mask(mods_depressed, mods_latched, mods_locked, 0, 0, group);
                }
            }
            wl_keyboard::Event::Key { key, state, .. } => {
                if state == WEnum::Value(wl_keyboard::KeyState::Pressed) {
                    if !s.key(key, true) {
                        s.repeat(key);
                    }
                } else {
                    if s.repeating.as_ref().is_some_and(|(k, _)| *k == key) {
                        s.stop_repeat();
                    }
                    s.key(key, false);
                }
            }
            wl_keyboard::Event::RepeatInfo { rate, delay } => s.rate = (rate, delay),
            _ => {}
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for State {
    fn event(s: &mut Self, pointer: &wl_pointer::WlPointer, event: wl_pointer::Event, _: &(), _: &Connection, qh: &QueueHandle<Self>) {
        match event {
            wl_pointer::Event::Enter { serial, surface_x, surface_y, .. } => {
                s.at = (surface_x, surface_y);
                // The game may have hidden the pointer: it is shown again here.
                if let Some(shapes) = &s.shapes {
                    let shape = shapes.get_pointer(pointer, qh, ());
                    shape.set_shape(serial, wp_cursor_shape_device_v1::Shape::Default);
                    shape.destroy();
                }
                let ((x, y), mods) = (s.here(), s.mods());
                (s.heard)(Event::Move { x, y, mods, held: s.held });
            }
            wl_pointer::Event::Leave { .. } => {
                s.held = false;
                let (x, y) = s.here();
                (s.heard)(Event::Leave { x, y });
                // Gone to another monitor: from now the keyboard follows as between windows.
                if s.exclusive
                    && let Some(layer) = &s.layer
                {
                    s.exclusive = false;
                    layer.set_keyboard_interactivity(zwlr_layer_surface_v1::KeyboardInteractivity::OnDemand);
                    s.surface.commit();
                }
            }
            wl_pointer::Event::Motion { surface_x, surface_y, .. } => {
                s.at = (surface_x, surface_y);
                let ((x, y), mods) = (s.here(), s.mods());
                (s.heard)(Event::Move { x, y, mods, held: s.held });
            }
            wl_pointer::Event::Button { button, state, .. } => {
                let down = state == WEnum::Value(wl_pointer::ButtonState::Pressed);
                let button = button_of(button);
                if button == 1 {
                    s.held = down;
                }
                let ((x, y), mods) = (s.here(), s.mods());
                (s.heard)(if down { Event::Down { x, y, button, mods } } else { Event::Up { x, y, button, mods } });
            }
            wl_pointer::Event::AxisSource { axis_source } => {
                s.axis.smooth = !matches!(axis_source, WEnum::Value(wl_pointer::AxisSource::Wheel | wl_pointer::AxisSource::WheelTilt));
            }
            wl_pointer::Event::Axis { axis, value, .. } => match axis {
                WEnum::Value(wl_pointer::Axis::HorizontalScroll) => s.axis.value.0 += value,
                _ => s.axis.value.1 += value,
            },
            wl_pointer::Event::AxisDiscrete { axis, discrete } => match axis {
                WEnum::Value(wl_pointer::Axis::HorizontalScroll) => s.axis.steps.0 += f64::from(discrete),
                _ => s.axis.steps.1 += f64::from(discrete),
            },
            wl_pointer::Event::AxisValue120 { axis, value120 } => match axis {
                WEnum::Value(wl_pointer::Axis::HorizontalScroll) => s.axis.steps.0 += f64::from(value120) / 120.,
                _ => s.axis.steps.1 += f64::from(value120) / 120.,
            },
            wl_pointer::Event::Frame => {
                let axis = std::mem::take(&mut s.axis);
                if axis.value == (0., 0.) && axis.steps == (0., 0.) {
                    return;
                }
                let ((x, y), mods, (sx, sy)) = (s.here(), s.mods(), s.ratio());
                // A wheel scrolls by steps, the rest by pixels, scaled as the window's events are.
                let (dx, dy, precise) = if !axis.smooth && axis.steps != (0., 0.) {
                    (-axis.steps.0, -axis.steps.1, false)
                } else {
                    (-axis.value.0 * 4. * sx, -axis.value.1 * 4. * sy, true)
                };
                (s.heard)(Event::Scroll { x, y, dx: dx as f32, dy: dy as f32, precise, mods });
            }
            _ => {}
        }
    }
}

delegate_noop!(State: wl_compositor::WlCompositor);
delegate_noop!(State: ignore wl_surface::WlSurface);
delegate_noop!(State: wl_region::WlRegion);
delegate_noop!(State: ignore wl_shm::WlShm);
delegate_noop!(State: wl_shm_pool::WlShmPool);
delegate_noop!(State: ignore wl_buffer::WlBuffer);
delegate_noop!(State: zwlr_layer_shell_v1::ZwlrLayerShellV1);
delegate_noop!(State: wp_viewporter::WpViewporter);
delegate_noop!(State: wp_viewport::WpViewport);
delegate_noop!(State: wp_cursor_shape_manager_v1::WpCursorShapeManagerV1);
delegate_noop!(State: wp_cursor_shape_device_v1::WpCursorShapeDeviceV1);

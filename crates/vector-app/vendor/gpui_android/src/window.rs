//! The app's one window: the activity's `SurfaceView`, drawn by wgpu. The surface comes and
//! goes with the activity; the renderer, atlas and window outlive it, so a return from the
//! background redraws without re-uploading anything.

use crate::bridge;
use crate::display::AndroidDisplay;
use crate::keys;
use crate::platform::PlatformState;
use crate::text_input::{self, Field, History};
use crate::CallbackSlot;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use gpui::{
    AnyWindowHandle, Bounds, Capslock, DevicePixels, DispatchEventResult, Edges, GpuSpecs,
    KeyDownEvent, KeyUpEvent, Modifiers, Pixels, PlatformAtlas, PlatformDisplay, PlatformInput,
    PlatformInputHandler, PlatformWindow, Point, PromptButton, PromptLevel, RequestFrameOptions,
    Scene, Size, TextInputConfiguration, TextInputStateChange, TouchEvent, TouchId, TouchPhase, PinchEvent,
    WindowAppearance, WindowBackgroundAppearance, WindowBounds, WindowControlArea, WindowInsets,
    WindowVisibility, point, px, size,
};
use gpui_wgpu::{GpuContext, WgpuRenderer, WgpuSurfaceConfig};
use ndk::native_window::NativeWindow;
use raw_window_handle as rwh;
use std::cell::{Cell, RefCell};
use std::ffi::{c_long, c_void};
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::panic::AssertUnwindSafe;
use std::rc::{Rc, Weak};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

/// The surface as wgpu takes it.
#[derive(Clone, Debug)]
pub(crate) struct RawWindow(pub NativeWindow);

impl rwh::HasWindowHandle for RawWindow {
    fn window_handle(&self) -> Result<rwh::WindowHandle<'_>, rwh::HandleError> {
        rwh::HasWindowHandle::window_handle(&self.0)
    }
}

impl rwh::HasDisplayHandle for RawWindow {
    fn display_handle(&self) -> Result<rwh::DisplayHandle<'_>, rwh::HandleError> {
        Ok(rwh::DisplayHandle::android())
    }
}

fn surface_config(width: i32, height: i32) -> WgpuSurfaceConfig {
    WgpuSurfaceConfig {
        size: size(DevicePixels(width.max(1)), DevicePixels(height.max(1))),
        transparent: false,
        // FIFO would block in `get_current_texture` while the surface is being torn down.
        preferred_present_mode: Some(gpui_wgpu::wgpu::PresentMode::Mailbox),
    }
}

pub(crate) struct AndroidWindow(pub(crate) Rc<WindowState>);

#[derive(Default)]
struct Callbacks {
    request_frame: CallbackSlot<Box<dyn FnMut(RequestFrameOptions)>>,
    input: CallbackSlot<Box<dyn FnMut(PlatformInput) -> DispatchEventResult>>,
    active: CallbackSlot<Box<dyn FnMut(bool)>>,
    visibility: CallbackSlot<Box<dyn FnMut(WindowVisibility)>>,
    hover: CallbackSlot<Box<dyn FnMut(bool)>>,
    resize: CallbackSlot<Box<dyn FnMut(Size<Pixels>, f32)>>,
    moved: CallbackSlot<Box<dyn FnMut()>>,
    display_changed: CallbackSlot<Box<dyn FnMut()>>,
    should_close: CallbackSlot<Box<dyn FnMut() -> bool>>,
    hit_test: CallbackSlot<Box<dyn FnMut() -> Option<WindowControlArea>>>,
    close: CallbackSlot<Box<dyn FnOnce()>>,
    appearance: CallbackSlot<Box<dyn FnMut()>>,
    insets: CallbackSlot<Box<dyn FnMut(WindowInsets)>>,
    back: CallbackSlot<Box<dyn FnMut()>>,
}

pub(crate) struct WindowState {
    platform: Weak<PlatformState>,
    renderer: RefCell<WgpuRenderer>,
    gpu: GpuContext,
    surface: RefCell<Option<RawWindow>>,
    /// Device pixels.
    surface_size: Cell<(i32, i32)>,
    scale: Cell<f32>,
    dark: Cell<bool>,
    /// Device pixels: top, right, bottom, left, then the keyboard.
    raw_insets: Cell<([f32; 4], f32)>,
    /// The last finger lift, and when the keyboard was asked for while down: how long a tap
    /// takes to bring it up.
    lifted: Cell<Option<Instant>>,
    keyboard_asked: Cell<Option<(Instant, std::time::Duration)>>,
    visibility: Cell<WindowVisibility>,
    active: Cell<bool>,
    /// Another view hides the window: frames wait for a beat, and none reaches the GPU.
    covered: Cell<bool>,
    /// When that began, and the frames built since.
    covered_since: Cell<(Instant, u32)>,
    /// A frame asked for since the last beat.
    due: Cell<bool>,
    mouse_position: Cell<Point<Pixels>>,
    /// Fingers down, oldest first, where each last was.
    fingers: RefCell<Vec<(i32, Point<Pixels>)>>,
    /// A two-finger pinch in progress: the fingers' last spread.
    pinch: Cell<Option<f32>>,
    /// Fingers left from a pinch, swallowed until they lift so they don't tap or pan.
    after_pinch: RefCell<Vec<i32>>,
    modifiers: Cell<Modifiers>,
    capslock: Cell<bool>,
    frame_pending: Cell<bool>,
    force_next_frame: Cell<bool>,
    /// A frame is being drawn; a frame asked for meanwhile is placed when it ends.
    drawing: Cell<bool>,
    again: Cell<bool>,
    /// When the last frame ended, and how long it took.
    pace: RefCell<crate::pace::Pace>,
    /// Whether motion fits the display's fastest rate, and what was last asked of Android.
    rate: RefCell<crate::pace::Rate>,
    rate_asked: Cell<Option<(Instant, f32)>>,
    /// A finger landed or lifted since the last frame: the next one is not paced.
    touched: Cell<bool>,
    /// The vsync, or else the moment, the last frame was drawn at.
    drawn_at: Cell<i64>,
    /// The last frame ended after the vsync following its own.
    overran: Cell<bool>,
    /// Motion that is shown a refresh later since a frame overran.
    behind: Cell<bool>,
    /// The vsync that asked for the frame about to be drawn.
    vsync_at: Cell<Option<i64>>,
    /// When the choreographer was last asked for a vsync it has yet to call back for.
    vsync_asked: Cell<Option<Instant>>,
    last_frame: Cell<Option<(Instant, Duration)>>,
    /// The last draw's time, its acquire, submit and present, and its scene's quads, shadows,
    /// paths, glyphs and images.
    drawn: Cell<Option<(Duration, [Duration; 3], [usize; 5])>>,
    /// When a slow frame was last logged, and how many have gone unlogged since.
    slow: Cell<(Option<Instant>, u32)>,
    frames: RefCell<FrameStats>,
    input_handler: CallbackSlot<PlatformInputHandler>,
    /// The field as the keyboard's copy last stood, when both sides agreed.
    field: RefCell<Option<Field>>,
    history: RefCell<History>,
    ime_serial: Cell<i32>,
    /// The first serial of the field typed in now: an older edit was meant for the one before.
    ime_since: Cell<i32>,
    /// A field took focus in this frame, which can't be read until the frame is over.
    field_moved: Cell<bool>,
    /// The keyboard rises after the frame that names its field, or it opens as the last one's.
    keyboard_due: Cell<bool>,
    callbacks: Callbacks,
    /// Frames handed to SurfaceFlinger in buffers of the window's own: `crate::surfaces`.
    surfaces: RefCell<Option<crate::surfaces::Surfaces>>,
    /// They failed at run time: the swap chain draws from then on.
    own_failed: Cell<bool>,
    /// New surfaces since GPUI last asked, which have none of its pictures yet.
    layers_lost: Cell<bool>,
}

/// Drawn frames since the last summary line, which comes every few seconds while frames keep
/// coming: where the time of a typical frame goes, not only of the slow ones.
#[derive(Default)]
struct FrameStats {
    since: Option<Instant>,
    /// Per frame, in tenths of a millisecond: layout and paint, rendering, and presenting.
    times: Vec<[u16; 3]>,
    /// Frames drawn without waiting for vsync.
    early: usize,
}

impl FrameStats {
    const EVERY: Duration = Duration::from_secs(5);

    fn add(&mut self, took: Duration, drawing: Duration, present: Duration, early: bool) {
        self.early += usize::from(early);
        let tenths = |d: Duration| (d.as_micros() / 100).min(u16::MAX as u128) as u16;
        let since = *self.since.get_or_insert_with(Instant::now);
        self.times.push([tenths(took.saturating_sub(drawing)), tenths(drawing), tenths(present)]);
        let elapsed = since.elapsed();
        if elapsed < Self::EVERY {
            return;
        }
        let n = self.times.len();
        let mut line = format!("gpui_android: {n} frames in {:.1} s ({} without waiting for vsync)", elapsed.as_secs_f32(), self.early);
        for (i, name) in ["layout and paint", "rendering", "of it presenting"].iter().enumerate() {
            self.times.sort_unstable_by_key(|t| t[i]);
            let ms = |t: u16| t as f32 / 10.;
            line += &format!("; {name} p50 {:.1} ms, p90 {:.1}, max {:.1}", ms(self.times[n / 2][i]), ms(self.times[n * 9 / 10][i]), ms(self.times[n - 1][i]));
        }
        log::info!("{line}");
        self.times.clear();
        self.early = 0;
        self.since = None;
    }
}

thread_local! {
    static FRAME_WINDOW: RefCell<Weak<WindowState>> = const { RefCell::new(Weak::new()) };
}

static FIT: std::sync::Mutex<crate::pace::RateFit> = std::sync::Mutex::new(crate::pace::RateFit::new());

/// Frames of motion since launch against the display's fastest rate.
pub fn rate_fit() -> crate::pace::RateFit {
    *FIT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Wakes the looper for a frame that should not wait for vsync.
static FRAME_WAKE: OnceLock<OwnedFd> = OnceLock::new();

pub(crate) fn frame_wake_fd() -> RawFd {
    FRAME_WAKE.get_or_init(bridge::new_eventfd).as_raw_fd()
}

/// Settings' steady pace: `crate::pace`.
static STEADY: AtomicBool = AtomicBool::new(false);

pub fn set_steady_pace(on: bool) {
    STEADY.store(on, Ordering::Relaxed);
}

/// When the frame being drawn should reach the screen, in `CLOCK_MONOTONIC` nanoseconds; 0 for
/// as soon as it can.
static SHOW_AT: AtomicI64 = AtomicI64::new(0);

pub(crate) fn show_at() -> i64 {
    SHOW_AT.load(Ordering::Relaxed)
}

fn now_ns() -> i64 {
    let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: the clock the choreographer and SurfaceFlinger count on.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut now) };
    // `c_long` is 32 bits on armv7.
    #[allow(clippy::useless_conversion)]
    let ns = i64::from(now.tv_sec) * 1_000_000_000 + i64::from(now.tv_nsec);
    ns
}

unsafe extern "C" fn on_frame(frame_time_nanos: c_long, _data: *mut c_void) {
    // Too narrow to hold a time on armv7.
    let at = if size_of::<c_long>() == 8 { frame_time_nanos as i64 } else { now_ns() };
    let Some(window) = FRAME_WINDOW.with(|w| w.borrow().upgrade()) else { return };
    window.vsync_asked.set(None);
    // At half rate the vsync after a frame's own passes untouched.
    if window.halved() && !window.touched.get() && window.frame_pending.get() && at - window.drawn_at.get() < window.vsync().as_nanos() as i64 * 3 / 2 {
        window.post_vsync();
        return;
    }
    window.vsync_at.set(window.frame_pending.get().then_some(at));
    draw_pending(false);
}

/// Draws the frame `schedule_frame` asked for, from the choreographer or, when `early`, the
/// looper.
pub(crate) fn draw_pending(early: bool) {
    let Some(window) = FRAME_WINDOW.with(|w| w.borrow().upgrade()) else { return };
    if !window.frame_pending.replace(false) {
        return;
    }
    // A panic cannot unwind into the Choreographer or the looper: it would abort the process.
    if std::panic::catch_unwind(AssertUnwindSafe(|| window.request_frame(early))).is_err() {
        window.drawing.set(false);
        if window.again.take() {
            window.frame_pending.set(false);
        }
        log::error!("gpui_android: a frame panicked; skipping it");
    }
}

impl AndroidWindow {
    pub fn new(
        _handle: AnyWindowHandle,
        platform: &Rc<PlatformState>,
        surface: NativeWindow,
    ) -> anyhow::Result<Self> {
        let config = platform.config.get();
        let (width, height) = (surface.width(), surface.height());
        let raw = RawWindow(surface);
        let gpu = platform.gpu.clone();
        let renderer = WgpuRenderer::new(gpu.clone(), &raw, surface_config(width, height), None)?;
        let state = Rc::new(WindowState {
            platform: Rc::downgrade(platform),
            renderer: RefCell::new(renderer),
            gpu,
            surface: RefCell::new(Some(raw)),
            surface_size: Cell::new((width, height)),
            scale: Cell::new(config.density),
            dark: Cell::new(config.dark),
            raw_insets: Cell::new(platform.insets.get()),
            lifted: Cell::new(None),
            keyboard_asked: Cell::new(None),
            visibility: Cell::new(WindowVisibility::Visible),
            active: Cell::new(true),
            covered: Cell::new(false),
            covered_since: Cell::new((Instant::now(), 0)),
            due: Cell::new(false),
            mouse_position: Cell::new(Point::default()),
            fingers: RefCell::new(Vec::new()),
            pinch: Cell::new(None),
            after_pinch: RefCell::new(Vec::new()),
            modifiers: Cell::new(Modifiers::default()),
            capslock: Cell::new(false),
            frame_pending: Cell::new(false),
            force_next_frame: Cell::new(true),
            drawing: Cell::new(false),
            again: Cell::new(false),
            last_frame: Cell::new(None),
            pace: RefCell::new(crate::pace::Pace::new()),
            rate: RefCell::new(crate::pace::Rate::new()),
            rate_asked: Cell::new(None),
            touched: Cell::new(false),
            drawn_at: Cell::new(0),
            vsync_at: Cell::new(None),
            vsync_asked: Cell::new(None),
            overran: Cell::new(false),
            behind: Cell::new(false),
            drawn: Cell::new(None),
            slow: Cell::new((None, 0)),
            frames: RefCell::new(FrameStats::default()),
            input_handler: CallbackSlot::default(),
            field: RefCell::new(None),
            history: Default::default(),
            ime_serial: Cell::new(0),
            ime_since: Cell::new(0),
            field_moved: Cell::new(false),
            keyboard_due: Cell::new(false),
            callbacks: Callbacks::default(),
            surfaces: RefCell::new(None),
            own_failed: Cell::new(false),
            layers_lost: Cell::new(false),
        });
        FRAME_WINDOW.with(|w| *w.borrow_mut() = Rc::downgrade(&state));
        Ok(Self(state))
    }
}

impl WindowState {
    fn content_size(&self) -> Size<Pixels> {
        let (w, h) = self.surface_size.get();
        let scale = self.scale.get();
        size(px(w as f32 / scale), px(h as f32 / scale))
    }

    pub(crate) fn display(&self) -> AndroidDisplay {
        let (refresh_hz, fastest_hz) = self.platform.upgrade().map_or((60., 60.), |p| {
            let config = p.config.get();
            (config.refresh_hz, config.fastest_hz)
        });
        AndroidDisplay { size: self.content_size(), refresh_hz, fastest_hz }
    }

    fn vsync(&self) -> Duration {
        Duration::from_secs_f32(1. / self.display().refresh_hz.max(1.))
    }

    /// Asks for the next frame, once: at the next vsync while frames keep up, at once after
    /// idle or an overrun, when waiting for vsync would only add latency.
    pub(crate) fn schedule_frame(&self) {
        if self.covered.get() {
            self.due.set(true);
            return;
        }
        if self.frame_pending.replace(true) {
            return;
        }
        if self.drawing.get() {
            self.again.set(true);
            return;
        }
        let vsync = self.vsync();
        // At half rate motion stays on the vsync grid unless it overran the whole of it.
        let spare = if self.halved() && !self.touched.get() { vsync * 2 } else { vsync };
        let late = !self.vsync_coming() && self.last_frame.get().is_none_or(|(ended, took)| took >= spare || ended.elapsed() >= spare);
        if late {
            bridge::signal(frame_wake_fd());
        } else {
            self.next_vsync();
        }
    }

    /// The display's fastest rate, and the rate to aim for on it.
    fn aim(&self) -> (f32, f32) {
        let (top, saving) = self.platform.upgrade().map_or((60., false), |p| {
            let config = p.config.get();
            (config.fastest_hz, config.power_save)
        });
        (top, gpui::frame_target::ceiling(gpui::frame_target::chosen(), saving, top))
    }

    /// Asks the display for the rate aimed for while things move, or a slower one once frames stop
    /// fitting: an even 60 looks smoother than a 120 that keeps slipping.
    fn ask_rate(&self, took: Duration) {
        let (top, aim) = self.aim();
        // A 60 Hz display left to itself has nothing to ask for.
        if top < 70. && aim > top - 1. {
            return;
        }
        let mut hz = aim;
        if aim >= 70. {
            let mut rate = self.rate.borrow_mut();
            rate.note(took, Duration::from_secs_f32(1. / aim));
            if rate.slow() {
                hz = crate::pace::slower(aim);
            }
            FIT.lock().unwrap_or_else(|e| e.into_inner()).note(took, aim, !rate.slow());
        }
        let now = Instant::now();
        if self.rate_asked.get().is_none_or(|(at, was)| was != hz || now - at > Duration::from_secs(1)) {
            self.rate_asked.set(Some((now, hz)));
            bridge::moving(hz);
        }
    }

    fn halved(&self) -> bool {
        STEADY.load(Ordering::Relaxed) && self.pace.borrow().half()
    }

    /// Whether frames are held to a rate under the display's own.
    fn held(&self) -> bool {
        self.aim().1 < 0.9 / self.vsync().as_secs_f32()
    }

    /// Before a frame: whether it continues motion, and if it is paced, when to show it.
    fn pace_frame(&self, vsync_at: Option<i64>) -> bool {
        let moving = self.last_frame.get().is_some_and(|(ended, _)| ended.elapsed() < self.vsync() * 3);
        let vsync = self.vsync().as_nanos() as i64;
        let at = vsync_at.unwrap_or_else(now_ns);
        let last = self.drawn_at.replace(at);
        let touched = self.touched.take();
        // Once a frame ran past its refresh the picture before it stays up one longer. Every frame
        // after it, until the motion ends, is shown that one later too, so the next to run over
        // still arrives in time. A finger waits for nothing.
        let free = moving && !touched && !self.halved() && self.fingers.borrow().is_empty();
        // Frames held to a rate under the display's are far apart by design, not late.
        let held = self.held();
        self.behind.set(free && !held && (self.behind.get() || self.overran.get() || at - last >= vsync * 3 / 2));
        // The halves keep each time clear of the refresh it is after. At half or a held rate it is
        // the fourth: with the GPU clocked down for half the frames, many miss the third, and one
        // shown as soon as it is ready lands a refresh early or late.
        let later = match () {
            _ if (self.halved() || held) && moving && !touched => vsync * 7 / 2,
            _ if self.behind.get() => vsync * 5 / 2,
            _ => 0,
        };
        let show = vsync_at.filter(|_| later != 0).map_or(0, |at| at + later);
        SHOW_AT.store(show, Ordering::Relaxed);
        moving
    }

    /// Whether the choreographer still owes a call. One it never makes must not hold frames up.
    fn vsync_coming(&self) -> bool {
        self.vsync_asked.get().is_some_and(|at| at.elapsed() < Duration::from_millis(100))
    }

    fn next_vsync(&self) {
        if !self.vsync_coming() {
            self.post_vsync();
        }
    }

    fn post_vsync(&self) {
        // SAFETY: GPUI's thread has a looper, which the choreographer needs; the callback
        // takes no data.
        unsafe {
            let choreographer = ndk_sys::AChoreographer_getInstance();
            if choreographer.is_null() {
                self.frame_pending.set(false);
                return;
            }
            self.vsync_asked.set(Some(Instant::now()));
            #[allow(deprecated)]
            ndk_sys::AChoreographer_postFrameCallback(choreographer, Some(on_frame), std::ptr::null_mut());
        }
    }

    fn request_frame(&self, early: bool) {
        if self.surface.borrow().is_none() || self.visibility.get() == WindowVisibility::Hidden {
            return;
        }
        let force_render = self.force_next_frame.replace(false);
        let mut vsync_at = self.vsync_at.take();
        if self.held() {
            // A tick that waited out a long frame carries an old time. Moved to the refresh just
            // gone, the frame due there starts now and is still shown in its turn.
            let vsync = self.vsync().as_nanos() as i64;
            vsync_at = vsync_at.map(|at| at + (now_ns() - at).max(0) / vsync * vsync);
        }
        let moving = self.pace_frame(vsync_at);
        let started = Instant::now();
        // Asked for before the drawing: a frame that ends just past the next vsync is followed at
        // once, where one asked for only then would wait out the vsync after it.
        if !self.halved() {
            self.next_vsync();
        }
        self.drawing.set(true);
        self.callbacks.request_frame.with(|callback| {
            callback(RequestFrameOptions {
                force_render,
                vsync_at: vsync_at.map(|at| started - Duration::from_nanos((now_ns() - at).max(0) as u64)),
                ..Default::default()
            })
        });
        self.drawing.set(false);
        if self.field_moved.take() {
            self.sync_field();
        }
        if self.keyboard_due.take() {
            bridge::show_keyboard(true);
        }
        let took = started.elapsed();
        self.overran.set(now_ns() - self.drawn_at.get() > self.vsync().as_nanos() as i64);
        self.last_frame.set(Some((Instant::now(), took)));
        // A tick the frame limit passed over drew nothing to judge.
        if moving && self.drawn.get().is_some() {
            self.ask_rate(took);
        } else if !moving {
            self.rate.borrow_mut().settle();
        }
        if moving && STEADY.load(Ordering::Relaxed) {
            let mut pace = self.pace.borrow_mut();
            if pace.note(took, self.vsync()) {
                log::info!("gpui_android: steady pace: every {} vsync", if pace.half() { "second" } else { "single" });
            }
        }
        self.note_frame(took, early);
        if self.again.take() {
            if took >= self.vsync() * if self.halved() { 2 } else { 1 } && !self.vsync_coming() {
                bridge::signal(frame_wake_fd());
            } else {
                self.next_vsync();
            }
        }
    }

    /// A slow frame, at most once a second: how long it took, how much of that was the renderer,
    /// and what it drew.
    fn note_frame(&self, took: Duration, early: bool) {
        const SLOW: Duration = Duration::from_millis(100);
        let Some((drawing, [acquire, submit, present], [quads, shadows, paths, glyphs, images])) = self.drawn.take() else { return };
        self.frames.borrow_mut().add(took, drawing, present, early);
        if took < SLOW {
            return;
        }
        let (last, unlogged) = self.slow.get();
        if last.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
            self.slow.set((last, unlogged + 1));
            return;
        }
        self.slow.set((Some(Instant::now()), 0));
        log::info!(
            "gpui_android: slow frame {} ms, {} ms of it rendering (acquire {}, record and submit {}, present {}; {quads} quads, {shadows} shadows, {paths} paths, {glyphs} glyphs, {images} images); {unlogged} more slow since the last line",
            took.as_millis(),
            drawing.as_millis(),
            acquire.as_millis(),
            submit.as_millis(),
            present.as_millis()
        );
    }

    fn redraw_all(&self) {
        self.force_next_frame.set(true);
        self.schedule_frame();
    }

    fn dispatch(&self, input: PlatformInput) -> DispatchEventResult {
        self.callbacks
            .input
            .with(|callback| callback(input))
            .unwrap_or_default()
    }

    pub(crate) fn attach_surface(&self, surface: NativeWindow) {
        let (width, height) = (surface.width(), surface.height());
        let raw = RawWindow(surface);
        let instance = self.gpu.borrow().as_ref().map(|context| context.instance.clone());
        let Some(instance) = instance else {
            return;
        };
        // Frames in buffers of the window's own leave the swap chain unmade.
        if !self.own_frames()
            && let Err(error) = self.renderer.borrow_mut().replace_surface(&raw, surface_config(width, height), &instance)
        {
            log::error!("gpui_android: the new surface could not be used: {error:#}");
            return;
        }
        self.surface.replace(Some(raw));
        self.set_surface_size(width, height);
        self.redraw_all();
    }

    pub(crate) fn detach_surface(&self) {
        self.surfaces.replace(None);
        self.renderer.borrow_mut().unconfigure_surface();
        self.surface.replace(None);
    }

    pub(crate) fn set_surface_size(&self, width: i32, height: i32) {
        if self.surface_size.replace((width, height)) == (width, height) {
            return;
        }
        self.surfaces.replace(None);
        self.renderer
            .borrow_mut()
            .update_drawable_size(size(DevicePixels(width), DevicePixels(height)));
        let content = self.content_size();
        let scale = self.scale.get();
        self.callbacks.resize.with(|callback| callback(content, scale));
        self.redraw_all();
    }

    pub(crate) fn set_configuration(&self, density: f32, dark: bool) {
        if self.scale.replace(density) != density {
            let content = self.content_size();
            self.callbacks.resize.with(|callback| callback(content, density));
            self.notify_insets();
        }
        if self.dark.replace(dark) != dark {
            self.callbacks.appearance.with(|callback| callback());
        }
        self.redraw_all();
    }

    pub(crate) fn set_insets(&self, safe: [f32; 4], ime: f32) {
        let was = self.raw_insets.get().1;
        if was <= 0. && ime > 0.
            && let Some((asked, tap)) = self.keyboard_asked.take()
        {
            let shown = asked.elapsed();
            log::info!("gpui_android: keyboard {:.0} ms after the tap, {:.0} ms after the ask", (tap + shown).as_secs_f64() * 1e3, shown.as_secs_f64() * 1e3);
            gpui::draw_stats::keyboard(tap, shown);
        }
        if self.raw_insets.replace((safe, ime)) != (safe, ime) {
            self.notify_insets();
        }
    }

    fn current_insets(&self) -> WindowInsets {
        let ([top, right, bottom, left], ime) = self.raw_insets.get();
        let scale = self.scale.get();
        WindowInsets {
            safe_area: Edges {
                top: px(top / scale),
                right: px(right / scale),
                bottom: px(bottom / scale),
                left: px(left / scale),
            },
            ime: Edges {
                bottom: px(ime / scale),
                ..Default::default()
            },
            corner_radii: Default::default(),
        }
    }

    fn notify_insets(&self) {
        let insets = self.current_insets();
        self.callbacks.insets.with(|callback| callback(insets));
        self.schedule_frame();
    }

    pub(crate) fn set_visible(&self, visible: bool) {
        let visibility = if visible { WindowVisibility::Visible } else { WindowVisibility::Hidden };
        if self.visibility.replace(visibility) != visibility {
            self.callbacks.visibility.with(|callback| callback(visibility));
            if visible {
                self.redraw_all();
            }
        }
    }

    /// Each `true` is a beat: one frame if any was asked for, so what the app does as it draws
    /// still happens.
    pub(crate) fn set_covered(&self, covered: bool) {
        let was = self.covered.replace(covered);
        let due = self.due.take();
        if !covered {
            if was {
                let (since, frames) = self.covered_since.get();
                log::info!("covered for {:.1?}: {frames} frames, none drawn", since.elapsed());
                self.redraw_all();
            }
            return;
        }
        if !was {
            self.covered_since.set((Instant::now(), 0));
        }
        if due || !was {
            self.frame_pending.set(true);
            draw_pending(true);
        }
    }

    pub(crate) fn set_active(&self, active: bool) {
        if self.active.replace(active) != active {
            self.callbacks.active.with(|callback| callback(active));
        }
    }

    pub(crate) fn handle_touch(&self, id: i32, phase: i32, x: f32, y: f32, pressure: f32, time: Instant) {
        let phase = match phase {
            0 => TouchPhase::Started,
            1 => TouchPhase::Moved,
            2 => TouchPhase::Ended,
            _ => TouchPhase::Cancelled,
        };
        if phase == TouchPhase::Ended {
            self.lifted.set(Some(time));
        }
        // What a touch or a tap changes shows as soon as it can.
        if phase != TouchPhase::Moved {
            self.touched.set(true);
        }
        let scale = self.scale.get();
        let position = point(px(x / scale), px(y / scale));
        if self.pinched(id, phase, position) {
            return;
        }
        self.mouse_position.set(position);
        self.dispatch(PlatformInput::Touch(TouchEvent {
            id: TouchId(id as u64),
            phase,
            position,
            predicted_position: None,
            force: (pressure > 0.).then(|| pressure.clamp(0., 1.)),
            time: Some(time),
        }));
        if phase == TouchPhase::Ended {
            self.sync_field();
        }
    }

    /// Two fingers down become a pinch, reported as [`PinchEvent`]s about their midpoint; the
    /// first finger's touch is cancelled so it neither taps nor pans. Whether `id`'s touch was
    /// taken by a pinch.
    fn pinched(&self, id: i32, phase: TouchPhase, position: Point<Pixels>) -> bool {
        let mut fingers = self.fingers.borrow_mut();
        match phase {
            TouchPhase::Started => fingers.push((id, position)),
            TouchPhase::Moved => {
                if let Some(f) = fingers.iter_mut().find(|f| f.0 == id) {
                    f.1 = position;
                }
            }
            TouchPhase::Ended | TouchPhase::Cancelled => fingers.retain(|f| f.0 != id),
        }
        let pair = (fingers.len() >= 2).then(|| (fingers[0], fingers[1]));
        drop(fingers);
        let spread = |(a, b): ((i32, Point<Pixels>), (i32, Point<Pixels>))| {
            let d = b.1 - a.1;
            (f32::from(d.x).hypot(f32::from(d.y)), point((a.1.x + b.1.x) / 2., (a.1.y + b.1.y) / 2.))
        };
        let pinch = |phase, delta, at: Point<Pixels>| {
            self.mouse_position.set(at);
            self.dispatch(PlatformInput::Pinch(PinchEvent { position: at, delta, modifiers: self.modifiers.get(), phase }))
        };
        match (self.pinch.get(), pair) {
            (None, Some(pair)) if phase == TouchPhase::Started => {
                // Only where something takes pinches: elsewhere a second finger changes nothing.
                let (d, at) = spread(pair);
                if pinch(TouchPhase::Started, 0., at).propagate {
                    return false;
                }
                let (first, _) = pair;
                self.dispatch(PlatformInput::Touch(TouchEvent {
                    id: TouchId(first.0 as u64),
                    phase: TouchPhase::Cancelled,
                    position: first.1,
                    predicted_position: None,
                    force: None,
                    time: Some(Instant::now()),
                }));
                self.pinch.set(Some(d));
                true
            }
            (Some(last), Some(pair)) => {
                if phase == TouchPhase::Moved && (pair.0.0 == id || pair.1.0 == id) {
                    let (d, at) = spread(pair);
                    if last > 0. && d > 0. {
                        self.pinch.set(Some(d));
                        pinch(TouchPhase::Moved, d / last - 1., at);
                    }
                }
                true
            }
            (Some(_), None) => {
                self.pinch.set(None);
                pinch(TouchPhase::Ended, 0., self.mouse_position.get());
                *self.after_pinch.borrow_mut() = self.fingers.borrow().iter().map(|f| f.0).collect();
                true
            }
            (None, _) => {
                let mut after = self.after_pinch.borrow_mut();
                let swallowed = after.contains(&id);
                if swallowed && matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                    after.retain(|&f| f != id);
                }
                swallowed
            }
        }
    }

    pub(crate) fn handle_key(&self, down: bool, key_code: i32, unicode: u32, base: u32, meta: i32, repeat: i32) {
        self.modifiers.set(keys::modifiers(meta));
        self.capslock.set(meta & keys::META_CAPS_LOCK_ON != 0);
        let Some(keystroke) = keys::keystroke(key_code, unicode, base, meta) else {
            return;
        };
        if !down {
            self.dispatch(PlatformInput::KeyUp(KeyUpEvent { keystroke }));
            return;
        }
        self.press(keystroke, repeat > 0);
    }

    fn press(&self, keystroke: gpui::Keystroke, is_held: bool) {
        // A key ends the word the on-screen keyboard is composing, or its text would replace it.
        self.input_handler.with(|handler| {
            if handler.marked_text_range().is_some() {
                handler.unmark_text();
            }
        });
        let typed = keystroke
            .modifiers
            .is_subset_of(&Modifiers::shift())
            .then(|| keystroke.key_char.clone())
            .flatten();
        let result = self.dispatch(PlatformInput::KeyDown(KeyDownEvent {
            keystroke,
            is_held,
            prefer_character_input: false,
        }));
        if result.propagate
            && let Some(text) = typed
        {
            self.input_handler.with(|handler| handler.replace_text_in_range(None, &text));
        }
        self.sync_field();
    }

    /// The keyboard's action key: delivered as Enter, which is what the field binds.
    pub(crate) fn handle_ime_action(&self) {
        self.press(
            gpui::Keystroke {
                modifiers: Modifiers::default(),
                key: "enter".into(),
                key_char: Some("\n".into()),
            },
            false,
        );
    }

    pub(crate) fn handle_ime_state(&self, edited: Field, serial: i32, seen: i32) {
        if serial.wrapping_sub(self.ime_since.get()) < 0 {
            return;
        }
        self.ime_serial.set(serial);
        let held = self.history.borrow_mut().typed(seen, &edited);
        let before = self.field.borrow().clone();
        let Some(before) = before else {
            self.sync_field();
            return;
        };
        if seen != self.history.borrow().revision() {
            log::warn!("gpui_android: keyboard edit {} states behind", self.history.borrow().revision().wrapping_sub(seen));
            self.input_handler.with(|handler| {
                if let Some(held) = &held
                    && let Some(now) = Field::read(handler)
                    && let Some((range, text)) = text_input::rebase(&held.text, &edited.text, &now)
                {
                    handler.replace_text_in_range(Some(range), &text);
                }
            });
            self.sync_field();
        } else {
            self.input_handler.with(|handler| text_input::apply(handler, &before, &edited));
            let now = self.input_handler.with(Field::read).flatten();
            if let Some(now) = &now
                && *now != edited
            {
                self.send_field(now);
            }
            self.field.replace(now);
        }
        self.schedule_frame();
    }

    fn send_field(&self, field: &Field) {
        let revision = self.history.borrow_mut().send(field);
        field.send(revision);
    }

    pub(crate) fn handle_ime_picture(&self, picture: gpui::Image) {
        self.input_handler.with(|handler| handler.paste(gpui::ClipboardItem::new_image(&picture)));
        self.schedule_frame();
    }

    /// Sends GPUI's field to the keyboard when it differs from the keyboard's copy.
    fn sync_field(&self) {
        let now = self.input_handler.with(Field::read).flatten();
        let changed = *self.field.borrow() != now;
        if changed {
            if let Some(now) = &now {
                self.send_field(now);
            }
            self.field.replace(now);
        }
    }

    pub(crate) fn handle_back(&self) {
        self.callbacks.back.with(|callback| callback());
    }
}

impl rwh::HasWindowHandle for AndroidWindow {
    fn window_handle(&self) -> Result<rwh::WindowHandle<'_>, rwh::HandleError> {
        let surface = self.0.surface.borrow();
        let surface = surface.as_ref().ok_or(rwh::HandleError::Unavailable)?;
        let handle = rwh::AndroidNdkWindowHandle::new(surface.0.ptr().cast());
        // SAFETY: the handle names the surface GPUI currently draws into.
        Ok(unsafe { rwh::WindowHandle::borrow_raw(handle.into()) })
    }
}

impl rwh::HasDisplayHandle for AndroidWindow {
    fn display_handle(&self) -> Result<rwh::DisplayHandle<'_>, rwh::HandleError> {
        Ok(rwh::DisplayHandle::android())
    }
}

impl WindowState {
    fn own_frames(&self) -> bool {
        crate::surfaces::Surfaces::wanted() && gpui_wgpu::hardware_buffers::enabled() && !self.own_failed.get()
    }

    /// Draws into the window's own buffers when it does: whether it did. A failure there
    /// falls back to the swap chain for good.
    fn present_own(&self, renderer: &mut WgpuRenderer, scene: &Scene) -> bool {
        if !self.own_frames() || self.surface.borrow().is_none() {
            return false;
        }
        self.ensure_surfaces(renderer);
        if self.surfaces.borrow_mut().as_mut().is_some_and(|s| s.present(renderer, scene)) {
            return true;
        }
        self.fall_back(renderer);
        false
    }

    fn ensure_surfaces(&self, renderer: &mut WgpuRenderer) {
        let mut surfaces = self.surfaces.borrow_mut();
        let (w, h) = self.surface_size.get();
        if surfaces.as_ref().is_some_and(|s| s.size() != (w as u32, h as u32)) {
            *surfaces = None;
        }
        if surfaces.is_some() {
            return;
        }
        let window = self.surface.borrow().as_ref().map(|r| r.0.ptr().as_ptr());
        let device = self.gpu.borrow().as_ref().map(|c| c.device.clone());
        if let (Some(window), Some(device)) = (window, device) {
            *surfaces = crate::surfaces::Surfaces::new(window, renderer, &device, w as u32, h as u32);
            if surfaces.is_some() {
                renderer.unconfigure_surface();
                self.layers_lost.set(true);
                // The pictures place on the next frame, so there must be one.
                self.redraw_all();
            }
        }
    }

    fn fall_back(&self, renderer: &mut WgpuRenderer) {
        log::warn!("gpui_android: drawing through the swap chain from now on");
        self.surfaces.replace(None);
        self.own_failed.set(true);
        let surface = self.surface.borrow().clone();
        let instance = self.gpu.borrow().as_ref().map(|c| c.instance.clone());
        if let (Some(surface), Some(instance)) = (surface, instance)
            && !renderer.is_configured()
        {
            let (w, h) = self.surface_size.get();
            if let Err(error) = renderer.replace_surface(&surface, surface_config(w, h), &instance) {
                log::error!("gpui_android: the swap chain could not be made: {error:#}");
            }
        }
        self.redraw_all();
    }
}

impl PlatformWindow for AndroidWindow {
    fn haptic(&self, kind: gpui::Haptic) {
        bridge::haptic(match kind {
            gpui::Haptic::Press => 0,
            gpui::Haptic::Lift => 1,
            gpui::Haptic::Tick => 2,
        });
    }

    fn supports_native_views(&self) -> bool {
        gpui::native_view_sink().is_some()
    }

    fn set_native_views(&self, views: &[gpui::NativeView]) {
        if let Some(sink) = gpui::native_view_sink() {
            sink(views);
        }
    }

    fn supports_media_layers(&self) -> bool {
        self.0.own_frames()
    }

    fn media_layers_lost(&self) -> bool {
        self.0.layers_lost.take()
    }

    fn media_layers_below(&self) -> bool {
        true
    }

    fn media_layer_unit(&self) -> f32 {
        1.0
    }

    fn set_media_layers(&self, layers: &[gpui::MediaLayer]) {
        if let Ok(mut renderer) = self.0.renderer.try_borrow_mut()
            && self.0.own_frames()
            && self.0.surface.borrow().is_some()
        {
            self.0.ensure_surfaces(&mut renderer);
        }
        if let Some(s) = self.0.surfaces.borrow_mut().as_mut() {
            s.set_layers(layers);
        }
    }

    fn show_media_frame(&self, id: u64, frame: gpui::MediaFrame<'_>) {
        if let Some(s) = self.0.surfaces.borrow_mut().as_mut() {
            s.show(id, frame);
        }
    }

    fn bounds(&self) -> Bounds<Pixels> {
        Bounds {
            origin: Point::default(),
            size: self.0.content_size(),
        }
    }

    fn is_maximized(&self) -> bool {
        true
    }

    fn window_bounds(&self) -> WindowBounds {
        WindowBounds::Fullscreen(self.bounds())
    }

    fn content_size(&self) -> Size<Pixels> {
        self.0.content_size()
    }

    fn resize(&mut self, _size: Size<Pixels>) {}

    fn scale_factor(&self) -> f32 {
        self.0.scale.get()
    }

    fn appearance(&self) -> WindowAppearance {
        if self.0.dark.get() { WindowAppearance::Dark } else { WindowAppearance::Light }
    }

    fn display(&self) -> Option<Rc<dyn PlatformDisplay>> {
        Some(Rc::new(self.0.display()))
    }

    fn mouse_position(&self) -> Point<Pixels> {
        self.0.mouse_position.get()
    }

    fn modifiers(&self) -> Modifiers {
        self.0.modifiers.get()
    }

    fn capslock(&self) -> Capslock {
        Capslock { on: self.0.capslock.get() }
    }

    fn set_input_handler(&mut self, input_handler: PlatformInputHandler) {
        self.0.input_handler.set(input_handler);
    }

    fn take_input_handler(&mut self) -> Option<PlatformInputHandler> {
        self.0.input_handler.take()
    }

    fn prompt(
        &self,
        _level: PromptLevel,
        _msg: &str,
        _detail: Option<&str>,
        _answers: &[PromptButton],
    ) -> Option<futures::channel::oneshot::Receiver<usize>> {
        None
    }

    fn activate(&self) {}

    fn is_active(&self) -> bool {
        self.0.active.get()
    }

    fn visibility(&self) -> WindowVisibility {
        self.0.visibility.get()
    }

    fn is_hovered(&self) -> bool {
        false
    }

    fn background_appearance(&self) -> WindowBackgroundAppearance {
        WindowBackgroundAppearance::Opaque
    }

    fn set_title(&mut self, _title: &str) {}

    fn set_background_appearance(&self, _background_appearance: WindowBackgroundAppearance) {}

    /// Android's own Back on a root screen: the task goes behind, its state kept.
    fn minimize(&self) {
        bridge::move_to_back();
    }

    fn zoom(&self) {}

    fn toggle_fullscreen(&self) {}

    fn is_fullscreen(&self) -> bool {
        true
    }

    fn frame_waker(&self) -> Option<Rc<dyn Fn()>> {
        let window = Rc::downgrade(&self.0);
        Some(Rc::new(move || {
            if let Some(window) = window.upgrade() {
                window.schedule_frame();
            }
        }))
    }

    fn on_request_frame(&self, callback: Box<dyn FnMut(RequestFrameOptions)>) {
        self.0.callbacks.request_frame.set(callback);
        self.0.redraw_all();
    }

    fn on_input(&self, callback: Box<dyn FnMut(PlatformInput) -> DispatchEventResult>) {
        self.0.callbacks.input.set(callback);
    }

    fn on_active_status_change(&self, callback: Box<dyn FnMut(bool)>) {
        self.0.callbacks.active.set(callback);
    }

    fn on_visibility_change(&self, callback: Box<dyn FnMut(WindowVisibility)>) {
        self.0.callbacks.visibility.set(callback);
    }

    fn on_hover_status_change(&self, callback: Box<dyn FnMut(bool)>) {
        self.0.callbacks.hover.set(callback);
    }

    fn on_resize(&self, callback: Box<dyn FnMut(Size<Pixels>, f32)>) {
        self.0.callbacks.resize.set(callback);
    }

    fn on_moved(&self, callback: Box<dyn FnMut()>) {
        self.0.callbacks.moved.set(callback);
    }

    fn on_display_changed(&self, callback: Box<dyn FnMut()>) {
        self.0.callbacks.display_changed.set(callback);
    }

    fn on_should_close(&self, callback: Box<dyn FnMut() -> bool>) {
        self.0.callbacks.should_close.set(callback);
    }

    fn on_hit_test_window_control(&self, callback: Box<dyn FnMut() -> Option<WindowControlArea>>) {
        self.0.callbacks.hit_test.set(callback);
    }

    fn on_close(&self, callback: Box<dyn FnOnce()>) {
        self.0.callbacks.close.set(callback);
    }

    fn on_appearance_changed(&self, callback: Box<dyn FnMut()>) {
        self.0.callbacks.appearance.set(callback);
    }

    fn draw(&self, scene: &Scene) {
        let mut renderer = self.0.renderer.borrow_mut();
        if self.0.covered.get() {
            let (since, frames) = self.0.covered_since.get();
            self.0.covered_since.set((since, frames + 1));
            renderer.upload_only();
            return;
        }
        if renderer.device_lost() {
            self.0.surfaces.replace(None);
        }
        if renderer.device_lost()
            && let Some(surface) = self.0.surface.borrow().clone()
            && let Err(error) = renderer.recover(&surface)
        {
            log::error!("gpui_android: the GPU could not recover: {error:#}");
            return;
        }
        let started = Instant::now();
        if !self.0.present_own(&mut renderer, scene) && renderer.draw(scene) {
            gpui::draw_stats::present_parts(renderer.frame_timing());
        }
        let counts = [scene.quads.len(), scene.shadows.len(), scene.paths.len(), scene.monochrome_sprites.len(), scene.polychrome_sprites.len()];
        self.0.drawn.set(Some((started.elapsed(), renderer.frame_timing(), counts)));
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| log::info!("gpui_android: first frame drawn"));
        // Once, on the first frame with something drawn, when the app asks for it.
        static TESTED: std::sync::Once = std::sync::Once::new();
        if scene.len() > 0 && gpui::draw_stats::self_test_asked() {
            gpui::draw_stats::self_test_done(renderer.gpu_self_test(scene));
            gpui::hitch::forget_frame();
        } else if scene.len() > 0 && std::env::var_os("VECTOR_GPU_SELF_TEST").is_some() {
            TESTED.call_once(|| {
                log::info!("gpui_android: GPU self-test at {:?}", renderer.viewport_size());
                for line in renderer.gpu_self_test(scene) {
                    log::info!("gpui_android: GPU self-test, {line}");
                }
            });
        }
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.0.renderer.borrow().sprite_atlas().clone()
    }

    fn is_subpixel_rendering_supported(&self) -> bool {
        false
    }

    fn gpu_specs(&self) -> Option<GpuSpecs> {
        self.0.renderer.borrow().gpu_specs()
    }

    fn update_ime_position(&self, _bounds: Bounds<Pixels>) {}

    fn a11y_init(&self, callbacks: gpui::A11yCallbacks) {
        crate::a11y::init(callbacks);
    }

    fn a11y_tree_update(&self, tree_update: gpui::accesskit::TreeUpdate) {
        crate::a11y::update(tree_update);
    }

    fn insets(&self) -> WindowInsets {
        self.0.current_insets()
    }

    fn on_insets_changed(&self, callback: Box<dyn FnMut(WindowInsets)>) {
        self.0.callbacks.insets.set(callback);
    }

    fn set_back_handler(&self, callback: Box<dyn FnMut()>) {
        self.0.callbacks.back.set(callback);
    }

    fn set_back_enabled(&self, enabled: bool) {
        bridge::set_back_enabled(enabled);
    }

    fn show_soft_keyboard(&self) {
        if self.0.raw_insets.get().1 <= 0. && self.0.keyboard_asked.get().is_none() {
            let tap = self.0.lifted.get().map(|t| t.elapsed()).unwrap_or_default();
            self.0.keyboard_asked.set(Some((Instant::now(), tap)));
        }
        self.0.keyboard_due.set(true);
        self.0.schedule_frame();
    }

    fn hide_soft_keyboard(&self) {
        self.0.keyboard_due.set(false);
        bridge::show_keyboard(false);
    }

    fn text_input_moved(&self) {
        // Far past any edit still on its way from the keyboard.
        let since = self.0.ime_serial.get().wrapping_add(1 << 16);
        self.0.ime_since.set(since);
        self.0.ime_serial.set(since);
        self.0.field.replace(None);
        bridge::new_field(since);
        self.0.field_moved.set(true);
    }

    fn text_input_state_changed(&self, change: TextInputStateChange) {
        match change {
            // No field has focus any more, so nothing is left for the keyboard to type into. A
            // hand-off between fields keeps one focused throughout and never comes here.
            TextInputStateChange::FocusLost => {
                self.0.field.replace(None);
                self.0.send_field(&Field::default());
                self.0.keyboard_due.set(false);
                bridge::show_keyboard(false);
            }
            _ => self.0.sync_field(),
        }
    }

    fn set_text_input_configuration(&mut self, configuration: TextInputConfiguration) {
        bridge::set_input_options(text_input::options(&configuration));
    }
}

impl Drop for AndroidWindow {
    fn drop(&mut self) {
        self.0.renderer.borrow_mut().destroy();
    }
}

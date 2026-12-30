//! On Vulkan, API 29+ (`debug.vector.ahb` 0 turns it off): the window draws into hardware
//! buffers of its own and hands them to SurfaceFlinger in an `ASurfaceTransaction`, with each
//! animated picture on a surface below it, through holes the drawing punches. A picture's frames
//! then show in a transaction of their own, with no render of the window.

use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::os::fd::{AsRawFd, IntoRawFd, OwnedFd};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use gpui::{MediaFrame, MediaLayer, RenderImage, Scene};
use gpui_wgpu::WgpuRenderer;
use gpui_wgpu::hardware_buffers::gl::GpuWait;
use gpui_wgpu::hardware_buffers::{self, Done, Handoff, Target};
use ndk_sys::{AHardwareBuffer, AHardwareBuffer_Desc, ANativeWindow, ARect};

type Sc = c_void;
type Txn = c_void;
type Stats = c_void;

/// The API 29 surface calls, looked up at run time so the library still loads on API 26.
struct Api {
    create_from_window: unsafe extern "C" fn(*mut ANativeWindow, *const c_char) -> *mut Sc,
    release: unsafe extern "C" fn(*mut Sc),
    txn_create: unsafe extern "C" fn() -> *mut Txn,
    txn_delete: unsafe extern "C" fn(*mut Txn),
    txn_apply: unsafe extern "C" fn(*mut Txn),
    set_buffer: unsafe extern "C" fn(*mut Txn, *mut Sc, *mut AHardwareBuffer, c_int),
    set_visibility: unsafe extern "C" fn(*mut Txn, *mut Sc, i8),
    set_z_order: unsafe extern "C" fn(*mut Txn, *mut Sc, i32),
    set_transparency: unsafe extern "C" fn(*mut Txn, *mut Sc, i8),
    set_geometry: unsafe extern "C" fn(*mut Txn, *mut Sc, *const ARect, *const ARect, i32),
    reparent: unsafe extern "C" fn(*mut Txn, *mut Sc, *mut Sc),
    set_present_time: unsafe extern "C" fn(*mut Txn, i64),
    on_complete: unsafe extern "C" fn(*mut Txn, *mut c_void, unsafe extern "C" fn(*mut c_void, *mut Stats)),
    latch_time: unsafe extern "C" fn(*mut Stats) -> i64,
    release_fence: unsafe extern "C" fn(*mut Stats, *mut Sc) -> c_int,
}

fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        // SAFETY: libandroid is always loaded; each symbol is cast to its NDK signature.
        unsafe {
            let lib = libc::dlopen(c"libandroid.so".as_ptr(), libc::RTLD_NOW | libc::RTLD_NOLOAD);
            if lib.is_null() {
                return None;
            }
            let sym = |name: &CStr| {
                let p = libc::dlsym(lib, name.as_ptr());
                (!p.is_null()).then_some(p)
            };
            Some(Api {
                create_from_window: std::mem::transmute(sym(c"ASurfaceControl_createFromWindow")?),
                release: std::mem::transmute(sym(c"ASurfaceControl_release")?),
                txn_create: std::mem::transmute(sym(c"ASurfaceTransaction_create")?),
                txn_delete: std::mem::transmute(sym(c"ASurfaceTransaction_delete")?),
                txn_apply: std::mem::transmute(sym(c"ASurfaceTransaction_apply")?),
                set_buffer: std::mem::transmute(sym(c"ASurfaceTransaction_setBuffer")?),
                set_visibility: std::mem::transmute(sym(c"ASurfaceTransaction_setVisibility")?),
                set_z_order: std::mem::transmute(sym(c"ASurfaceTransaction_setZOrder")?),
                set_transparency: std::mem::transmute(sym(c"ASurfaceTransaction_setBufferTransparency")?),
                set_geometry: std::mem::transmute(sym(c"ASurfaceTransaction_setGeometry")?),
                reparent: std::mem::transmute(sym(c"ASurfaceTransaction_reparent")?),
                set_present_time: std::mem::transmute(sym(c"ASurfaceTransaction_setDesiredPresentTime")?),
                on_complete: std::mem::transmute(sym(c"ASurfaceTransaction_setOnComplete")?),
                latch_time: std::mem::transmute(sym(c"ASurfaceTransactionStats_getLatchTime")?),
                release_fence: std::mem::transmute(sym(c"ASurfaceTransactionStats_getPreviousReleaseFenceFd")?),
            })
        }
    })
    .as_ref()
}

const BUFFERS: usize = 4;
/// With the one more that paced motion may keep waiting for its refresh.
const MOST_BUFFERS: usize = 5;
const FORMAT_RGBA8: u32 = 1;
const USAGE_CPU_WRITE_OFTEN: u64 = 3 << 4;
const USAGE_GPU_SAMPLED: u64 = 1 << 8;
const USAGE_GPU_COLOR_OUTPUT: u64 = 1 << 9;
const USAGE_COMPOSER_OVERLAY: u64 = 1 << 11;

fn allocate(width: u32, height: u32, usage: u64) -> Option<*mut AHardwareBuffer> {
    let desc = AHardwareBuffer_Desc { width, height, layers: 1, format: FORMAT_RGBA8, usage, stride: 0, rfu0: 0, rfu1: 0 };
    let mut buffer = std::ptr::null_mut();
    // SAFETY: a plain allocation, released by the owner.
    let ok = unsafe { ndk_sys::AHardwareBuffer_allocate(&desc, &mut buffer) } == 0;
    (ok && !buffer.is_null()).then_some(buffer)
}

/// Whether pictures, BGRA, are swapped into the RGBA buffers' order. The emulator's composer
/// shows CPU-written buffers the other way round: `debug.vector.ahb_swap` 0 turns it off there.
fn picture_swap() -> bool {
    hardware_buffers::android_property(c"debug.vector.ahb_swap") != "0"
}

/// Waits for SurfaceFlinger to let go of a buffer: almost always already done.
fn wait(fence: Option<OwnedFd>) {
    if let Some(fd) = fence {
        signalled(&fd, 100);
    }
}

/// Whether `fence` signals within `ms`.
fn signalled(fence: &OwnedFd, ms: c_int) -> bool {
    let mut p = libc::pollfd { fd: fence.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    // SAFETY: one live descriptor.
    unsafe { libc::poll(&mut p, 1, ms) != 0 }
}

/// Whether SurfaceFlinger holds a buffer, and the fence that signals once it lets go.
#[derive(Default)]
struct Hold {
    state: Mutex<(bool, Option<OwnedFd>)>,
    freed: Condvar,
}

impl Hold {
    fn take(&self) {
        self.state.lock().unwrap().0 = true;
    }

    fn give_back(&self, fence: Option<OwnedFd>) {
        *self.state.lock().unwrap() = (false, fence);
        self.freed.notify_all();
    }

    fn is_held(&self) -> bool {
        self.state.lock().unwrap().0
    }

    /// Whether drawing into the buffer now would wait: it is held, or given back with its fence
    /// still to signal.
    fn would_wait(&self) -> bool {
        let state = self.state.lock().unwrap();
        state.0 || state.1.as_ref().is_some_and(|f| !signalled(f, 0))
    }

    /// Waits up to `limit` for the buffer to come back, then for its fence: whether it did.
    fn wait_free(&self, limit: Duration) -> bool {
        let state = self.state.lock().unwrap();
        let (mut state, _) = self.freed.wait_timeout_while(state, limit, |s| s.0).unwrap();
        if state.0 {
            return false;
        }
        let fence = state.1.take();
        drop(state);
        wait(fence);
        true
    }
}

struct Slot {
    buffer: *mut AHardwareBuffer,
    texture: gpui_wgpu::wgpu::Texture,
    target: Target,
    hold: Arc<Hold>,
    /// The frame last drawn into it, by count of frames drawn.
    drawn: Option<u64>,
}

impl Slot {
    fn new(handoff: &Handoff, device: &gpui_wgpu::wgpu::Device, width: u32, height: u32, format: gpui_wgpu::wgpu::TextureFormat) -> Option<Self> {
        let buffer = allocate(width, height, USAGE_GPU_COLOR_OUTPUT | USAGE_GPU_SAMPLED | USAGE_COMPOSER_OVERLAY)?;
        // SAFETY: allocated just above for GPU color output, at this size, kept with the texture.
        let texture = unsafe { hardware_buffers::import(device, buffer.cast(), width, height, format) };
        let target = texture.as_ref().ok().and_then(|t| handoff.target(device, t));
        match (texture, target) {
            (Ok(texture), Some(target)) => Some(Self { buffer, texture, target, hold: Arc::default(), drawn: None }),
            (texture, _) => {
                log::error!("surfaces: importing a hardware buffer failed: {:#}", texture.err().unwrap_or_else(|| anyhow::anyhow!("no hand-off")));
                // SAFETY: ours, its texture gone.
                unsafe { ndk_sys::AHardwareBuffer_release(buffer) };
                None
            }
        }
    }
}

struct Picture {
    buffer: *mut AHardwareBuffer,
    hold: Arc<Hold>,
}

struct Layer {
    pictures: Arc<Pictures>,
    size: (u32, u32),
    /// The size its last frame was asked for at.
    shown_size: Option<(u32, u32)>,
    geometry: Option<(ARect, ARect)>,
    /// Whether the window's drawing waits for its first picture: the hole over it would show
    /// nothing until then.
    first: bool,
}

/// A layer's surface and the buffers that go on it, written by whichever thread shows a frame.
struct Pictures {
    api: &'static Api,
    sc: *mut Sc,
    written: Mutex<Written>,
    on: Mutex<On>,
    /// The frame to write next, a newer one taking its place.
    due: Mutex<Option<Due>>,
    ready: Mutex<bool>,
    readied: Condvar,
}

// SAFETY: a surface and its buffers belong to no thread; `written` admits one at a time.
unsafe impl Send for Pictures {}
unsafe impl Sync for Pictures {}

#[derive(Default)]
struct Written {
    size: (u32, u32),
    buffers: Vec<Picture>,
}

#[derive(Default)]
struct On {
    /// Written, and on its way with the next transaction.
    staged: Option<(*mut AHardwareBuffer, Arc<Hold>)>,
    /// The buffer on the surface.
    shown: Option<Arc<Hold>>,
}

struct Due {
    image: Arc<RenderImage>,
    frame: usize,
    size: (u32, u32),
}

impl Pictures {
    fn write_due(&self, swap: bool, tally: &Mutex<Tally>) {
        let Some(Due { image, frame, size }) = self.due.lock().unwrap().take() else { return };
        let write = |frame| image.with_media_frame(frame, |pixels| self.write(pixels, size, swap, tally));
        // The window's drawing waits for a first picture: one that takes a single unpacking goes
        // on, the frame due after it.
        let quick = if *self.ready.lock().unwrap() { frame } else { image.quick_frame(frame) };
        write(quick);
        self.set_ready(true);
        if quick != frame {
            write(frame);
        }
    }

    fn set_ready(&self, ready: bool) {
        *self.ready.lock().unwrap() = ready;
        self.readied.notify_all();
    }

    fn wait_ready(&self) {
        let ready = self.ready.lock().unwrap();
        drop(self.readied.wait_timeout_while(ready, Duration::from_millis(100), |ready| !*ready));
    }

    /// Writes `frame` into a buffer that SurfaceFlinger doesn't hold, for [`Self::put`] to show.
    fn write(&self, frame: MediaFrame<'_>, size: (u32, u32), swap: bool, tally: &Mutex<Tally>) {
        let started = Instant::now();
        let mut written = self.written.lock().unwrap();
        let written = &mut *written;
        if written.size != size {
            written.size = size;
            *self.on.lock().unwrap() = On::default();
            // The surface holds its own reference to any shown.
            written.buffers.clear();
        }
        let (w, h) = size;
        let free = match written.buffers.iter().position(|b| !b.hold.is_held()) {
            Some(i) => i,
            None if written.buffers.len() < 3 => match allocate(w, h, USAGE_CPU_WRITE_OFTEN | USAGE_GPU_SAMPLED | USAGE_COMPOSER_OVERLAY) {
                Some(buffer) => {
                    written.buffers.push(Picture { buffer, hold: Arc::default() });
                    written.buffers.len() - 1
                }
                None => return,
            },
            None => {
                tally.lock().unwrap().skipped += 1;
                return;
            }
        };
        let picture = &written.buffers[free];
        picture.hold.wait_free(Duration::ZERO);
        let buffer = picture.buffer;
        let mut desc = AHardwareBuffer_Desc { width: 0, height: 0, layers: 0, format: 0, usage: 0, stride: 0, rfu0: 0, rfu1: 0 };
        let mut at: *mut c_void = std::ptr::null_mut();
        // SAFETY: our buffer, which SurfaceFlinger has let go of, locked for CPU writes for the
        // length of the copy.
        unsafe {
            ndk_sys::AHardwareBuffer_describe(buffer, &mut desc);
            if ndk_sys::AHardwareBuffer_lock(buffer, USAGE_CPU_WRITE_OFTEN, -1, std::ptr::null(), &mut at) != 0 || at.is_null() {
                return;
            }
            let stride = desc.stride as usize * 4;
            let dst = std::slice::from_raw_parts_mut(at.cast::<u8>(), stride * h as usize);
            frame.premultiplied_rows(!swap, w as usize, h as usize, |y, row| dst[y * stride..][..row.len()].copy_from_slice(row));
            ndk_sys::AHardwareBuffer_unlock(buffer, std::ptr::null_mut());
        }
        picture.hold.take();
        if let Some((_, unseen)) = self.on.lock().unwrap().staged.replace((buffer, picture.hold.clone())) {
            unseen.give_back(None);
        }
        let mut t = tally.lock().unwrap();
        t.pictures += 1;
        t.picture += started.elapsed();
        log_tally(&mut t);
    }

    /// Adds the picture staged, if any, to `t`. False when there was none.
    ///
    /// # Safety
    /// `t` is a live transaction of the caller's.
    unsafe fn put(&self, t: *mut Txn, off: &mut Vec<Off>) -> bool {
        let mut on = self.on.lock().unwrap();
        let Some((buffer, hold)) = on.staged.take() else { return false };
        // SAFETY: a buffer goes only once it is no longer staged, and the transaction takes its
        // own reference.
        unsafe { (self.api.set_buffer)(t, self.sc, buffer, -1) };
        off.extend(on.shown.replace(hold).map(|hold| Off { sc: self.sc, hold }));
        true
    }

    /// Shows the picture staged, if any, in a transaction of its own.
    fn put_alone(&self) {
        let mut off = Vec::new();
        // SAFETY: a transaction made here, applied or deleted here.
        unsafe {
            let t = (self.api.txn_create)();
            if self.put(t, &mut off) {
                apply(self.api, t, Completion { submitted: Instant::now(), off, tally: None });
            } else {
                (self.api.txn_delete)(t);
            }
        }
    }
}

impl Drop for Pictures {
    fn drop(&mut self) {
        // SAFETY: ours, and off screen: the last to hold it lets go once a transaction hid it.
        unsafe { (self.api.release)(self.sc) };
    }
}

impl Drop for Picture {
    fn drop(&mut self) {
        // SAFETY: ours; SurfaceFlinger keeps its own reference while it needs one.
        unsafe { ndk_sys::AHardwareBuffer_release(self.buffer) };
    }
}

/// A picture's surface on `window`: below the main one, hidden until the window's frame that
/// punches its hole places it. Null when it could not be made.
///
/// # Safety
/// `window` is live.
unsafe fn picture_surface(api: &Api, window: *mut ANativeWindow) -> *mut Sc {
    // SAFETY: a sibling of the main surface on the same window, and a transaction on it alone.
    unsafe {
        let sc = (api.create_from_window)(window, c"gpui-media".as_ptr());
        if !sc.is_null() {
            let t = (api.txn_create)();
            (api.set_z_order)(t, sc, 0);
            (api.set_transparency)(t, sc, 2);
            (api.set_visibility)(t, sc, 0);
            (api.txn_apply)(t);
            (api.txn_delete)(t);
        }
        sc
    }
}

/// Surfaces made ahead: SurfaceFlinger takes over a millisecond to make each.
struct Spares {
    api: &'static Api,
    window: *mut ANativeWindow,
    made: Mutex<Vec<*mut Sc>>,
}

// SAFETY: surfaces belong to no thread, and the window outlives the thread that fills these.
unsafe impl Send for Spares {}
unsafe impl Sync for Spares {}

impl Spares {
    const KEPT: usize = 4;

    fn fill(&self) {
        while self.made.lock().unwrap().len() < Self::KEPT {
            // SAFETY: the window is live until `Surfaces`, which joins the filling thread, goes.
            let sc = unsafe { picture_surface(self.api, self.window) };
            if sc.is_null() {
                return;
            }
            self.made.lock().unwrap().push(sc);
        }
    }

    fn take(&self) -> Option<*mut Sc> {
        self.made.lock().unwrap().pop()
    }
}

enum Job {
    /// Its due frame is to be written.
    Picture(Arc<Pictures>),
    /// A spare surface was taken.
    Spare,
}

/// A window that draws every refresh takes the pictures written since along with its own frame:
/// put on by themselves between two, they made SurfaceFlinger miss it.
#[derive(Default)]
struct Moving(Mutex<Option<Instant>>);

/// How long pictures wait for the window's next frame before they go on alone.
const WINDOW_DUE: Duration = Duration::from_millis(25);

impl Moving {
    fn drew(&self) {
        *self.0.lock().unwrap() = Some(Instant::now());
    }

    fn is(&self) -> bool {
        self.0.lock().unwrap().is_some_and(|at| at.elapsed() < WINDOW_DUE)
    }
}

/// The thread that unpacks and writes pictures' frames, so the window's never waits for them.
struct Writer {
    jobs: Sender<Job>,
    thread: JoinHandle<()>,
}

impl Writer {
    fn new(swap: bool, tally: Arc<Mutex<Tally>>, spares: Arc<Spares>, moving: Arc<Moving>) -> Option<Self> {
        let (jobs, due) = channel::<Job>();
        let thread = std::thread::Builder::new()
            .name("gpui-pictures".into())
            .spawn(move || {
                spares.fill();
                let mut taken = false;
                let mut staged: Vec<Arc<Pictures>> = Vec::new();
                loop {
                    let mut next = if staged.is_empty() {
                        match due.recv() {
                            Ok(job) => Some(job),
                            Err(_) => return,
                        }
                    } else {
                        match due.recv_timeout(WINDOW_DUE) {
                            Ok(job) => Some(job),
                            Err(RecvTimeoutError::Timeout) => None,
                            Err(RecvTimeoutError::Disconnected) => return,
                        }
                    };
                    // Pictures first: a surface to replace can wait for them.
                    while let Some(job) = next {
                        match job {
                            Job::Picture(p) => {
                                p.write_due(swap, &tally);
                                if !staged.iter().any(|s| Arc::ptr_eq(s, &p)) {
                                    staged.push(p);
                                }
                            }
                            Job::Spare => taken = true,
                        }
                        if !moving.is() {
                            staged.drain(..).for_each(|p| p.put_alone());
                        }
                        next = due.try_recv().ok();
                    }
                    if !moving.is() {
                        staged.drain(..).for_each(|p| p.put_alone());
                    }
                    staged.retain(|p| p.on.lock().unwrap().staged.is_some());
                    if std::mem::take(&mut taken) {
                        spares.fill();
                    }
                }
            })
            .ok()?;
        Some(Self { jobs, thread })
    }
}

/// Measured per second and logged.
#[derive(Default)]
struct Tally {
    frames: u32,
    draw: Duration,
    draw_max: Duration,
    latch_ns: i64,
    latch_max_ns: i64,
    latched: u32,
    pictures: u32,
    picture: Duration,
    /// Picture frames dropped with every buffer still held.
    skipped: u32,
    /// Waits for SurfaceFlinger to let go of the next window buffer.
    waits: u32,
    since: Option<Instant>,
}

pub(crate) struct Surfaces {
    api: &'static Api,
    main: *mut Sc,
    slots: Vec<Slot>,
    next: usize,
    /// The slot on the main surface.
    shown: Option<usize>,
    handoff: Option<Handoff>,
    device: gpui_wgpu::wgpu::Device,
    window: *mut ANativeWindow,
    layers: HashMap<u64, Layer>,
    gone: Vec<Layer>,
    moved: bool,
    /// From [`picture_swap`].
    swap: bool,
    tally: Arc<Mutex<Tally>>,
    /// Frames drawn, so a buffer's age is known: it redraws only what changed since.
    drawn: u64,
    /// Started by the first frame that has to be waited for.
    presenter: Option<Presenter>,
    writer: Option<Writer>,
    spares: Arc<Spares>,
    moving: Arc<Moving>,
}

struct Off {
    sc: *mut Sc,
    hold: Arc<Hold>,
}

struct Completion {
    submitted: Instant,
    /// The buffers this transaction took off surfaces.
    off: Vec<Off>,
    /// For the window's frames.
    tally: Option<Arc<Mutex<Tally>>>,
}

unsafe extern "C" fn completed(context: *mut c_void, stats: *mut Stats) {
    // SAFETY: the box handed to `setOnComplete`, called once.
    let c = unsafe { Box::from_raw(context.cast::<Completion>()) };
    let Some(api) = api() else { return };
    for off in &c.off {
        // SAFETY: `stats` is live for this call and holds each surface given a buffer; the fence is
        // ours to close.
        let fence = unsafe { (api.release_fence)(stats, off.sc) };
        // SAFETY: a descriptor SurfaceFlinger handed over, or none.
        off.hold.give_back((fence >= 0).then(|| unsafe { std::os::fd::FromRawFd::from_raw_fd(fence) }));
    }
    let Some(tally) = &c.tally else { return };
    // SAFETY: as above.
    let latch = unsafe { (api.latch_time)(stats) };
    if latch <= 0 {
        return;
    }
    let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: CLOCK_MONOTONIC, the clock the latch time is on.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut now) };
    // `c_long` is 32 bits on armv7.
    #[allow(clippy::useless_conversion)]
    let now_ns = i64::from(now.tv_sec) * 1_000_000_000 + i64::from(now.tv_nsec);
    let since_submit = c.submitted.elapsed().as_nanos() as i64;
    // Latch relative to the submit: how long after it the frame reached the screen's next pass.
    let latency = since_submit - (now_ns - latch).max(0);
    let mut t = tally.lock().unwrap();
    t.latched += 1;
    t.latch_ns += latency;
    t.latch_max_ns = t.latch_max_ns.max(latency);
}

/// The pictures under a window frame: those written since the last go on with it.
struct Going {
    /// Uncovered by it, so it waits for them to be written.
    first: Vec<Arc<Pictures>>,
    all: Vec<Arc<Pictures>>,
}

impl Going {
    /// # Safety
    /// `t` is a live transaction of the caller's.
    unsafe fn put(self, t: *mut Txn, off: &mut Vec<Off>) {
        self.first.iter().for_each(|p| p.wait_ready());
        for p in &self.all {
            // SAFETY: the caller's.
            unsafe { p.put(t, off) };
        }
    }
}

/// A window frame the GPU is still drawing: its transaction, applied once it is through.
struct Pending {
    wait: GpuWait,
    txn: *mut Txn,
    completion: Completion,
    pictures: Going,
    /// Surfaces the transaction takes off screen.
    gone: Vec<Layer>,
}

// SAFETY: the transaction, surfaces and buffers it names belong to no thread.
unsafe impl Send for Pending {}

/// The thread that shows pending frames, in the order they were drawn.
struct Presenter {
    frames: Sender<Pending>,
    thread: JoinHandle<()>,
}

impl Presenter {
    fn new(api: &'static Api) -> Option<Self> {
        let (frames, pending) = channel::<Pending>();
        let thread = std::thread::Builder::new()
            .name("gpui-present".into())
            .spawn(move || {
                for mut p in pending {
                    p.wait.wait();
                    // SAFETY: the live transaction the drawing thread built and gave up.
                    unsafe {
                        p.pictures.put(p.txn, &mut p.completion.off);
                        apply(api, p.txn, Completion { submitted: Instant::now(), ..p.completion });
                    }
                    drop(p.gone);
                }
            })
            .ok()?;
        Some(Self { frames, thread })
    }
}

/// Applies a transaction, with `completion` told when it is done.
///
/// # Safety
/// `t` is a live transaction, deleted here.
unsafe fn apply(api: &Api, t: *mut Txn, completion: Completion) {
    // SAFETY: the box is handed back to `completed`, called once per transaction.
    unsafe {
        (api.on_complete)(t, Box::into_raw(Box::new(completion)).cast(), completed);
        (api.txn_apply)(t);
        (api.txn_delete)(t);
    }
}

impl Surfaces {
    /// Whether the window draws this way, where the device can: Vulkan opened with the
    /// extensions, which [`hardware_buffers::enabled`] answers.
    pub(crate) fn wanted() -> bool {
        hardware_buffers::wanted()
    }

    pub(crate) fn new(window: *mut ANativeWindow, renderer: &WgpuRenderer, device: &gpui_wgpu::wgpu::Device, width: u32, height: u32) -> Option<Self> {
        if !hardware_buffers::enabled() {
            return None;
        }
        let api = api()?;
        let started = Instant::now();
        let format = renderer.surface_format();
        let handoff = Handoff::new(device)?;
        let mut this = Self {
            api,
            main: std::ptr::null_mut(),
            slots: Vec::new(),
            next: 0,
            shown: None,
            handoff: None,
            device: device.clone(),
            window,
            layers: HashMap::new(),
            gone: Vec::new(),
            moved: false,
            swap: picture_swap(),
            tally: Arc::default(),
            drawn: 0,
            presenter: None,
            writer: None,
            moving: Arc::default(),
            spares: Arc::new(Spares { api, window, made: Mutex::default() }),
        };
        // One on screen, one with the compositor, one the GPU is drawing and one to draw next: with
        // three, a GE8300 scrolling media waited for a buffer and missed every third refresh.
        for _ in 0..BUFFERS {
            let Some(slot) = Slot::new(&handoff, device, width, height, format) else {
                handoff.destroy(device, this.slots.drain(..).map(|s| s.target));
                return None;
            };
            this.slots.push(slot);
        }
        this.handoff = Some(handoff);
        renderer.prepare_late(Duration::from_secs(2));
        // SAFETY: the window is the activity's live surface.
        this.main = unsafe { (api.create_from_window)(window, c"gpui".as_ptr()) };
        if this.main.is_null() {
            return None;
        }
        // SAFETY: a transaction on our own surface.
        unsafe {
            let t = (api.txn_create)();
            (api.set_z_order)(t, this.main, 1);
            (api.set_transparency)(t, this.main, 1);
            (api.set_visibility)(t, this.main, 1);
            (api.txn_apply)(t);
            (api.txn_delete)(t);
        }
        this.writer = Writer::new(this.swap, this.tally.clone(), this.spares.clone(), this.moving.clone());
        log::info!("surfaces: {BUFFERS} buffers of {width}x{height} {format:?} imported in {:?}", started.elapsed());
        Some(this)
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        let t = &self.slots[0].texture;
        (t.width(), t.height())
    }

    /// Draws `scene` into the next buffer and shows it, with the pictures' moves since the
    /// last frame in the same transaction. False when it couldn't, the window then drawing
    /// through its swap chain.
    pub(crate) fn present(&mut self, renderer: &mut WgpuRenderer, scene: &Scene) -> bool {
        let started = Instant::now();
        let Some(handoff) = &self.handoff else { return false };
        let ix = self.next;
        if crate::window::show_at() != 0 && self.slots.len() < MOST_BUFFERS && self.slots[ix].hold.would_wait() {
            let t = &self.slots[ix].texture;
            if let Some(slot) = Slot::new(handoff, &self.device, t.width(), t.height(), t.format()) {
                self.slots.insert(ix, slot);
                self.shown = self.shown.map(|s| s + (s >= ix) as usize);
                log::info!("surfaces: one more buffer, for paced motion");
            }
        }
        let slot = &mut self.slots[ix];
        if slot.hold.is_held() {
            self.tally.lock().unwrap().waits += 1;
        }
        if !slot.hold.wait_free(Duration::from_millis(250)) {
            log::warn!("surfaces: SurfaceFlinger kept a buffer");
            return false;
        }
        let freed = Instant::now();
        // This frame is number `drawn + 1`.
        let age = slot.drawn.map(|d| (self.drawn + 1 - d) as usize);
        if !handoff.acquire(&self.device, &slot.target) || !renderer.draw_into(scene, &slot.texture, gpui_wgpu::wgpu::Color::TRANSPARENT, age) {
            slot.drawn = None;
            return false;
        }
        let rendered = Instant::now();
        self.drawn += 1;
        slot.drawn = Some(self.drawn);
        let Some(done) = handoff.release(&self.device, &mut slot.target) else {
            return false;
        };
        slot.hold.take();
        let mut off: Vec<Off> = self.shown.replace(ix).map(|p| Off { sc: self.main, hold: self.slots[p].hold.clone() }).into_iter().collect();
        self.moving.drew();
        let api = self.api;
        let (fence, wait) = match done {
            Done::Fence(fence) => (fence.into_raw_fd(), None),
            Done::Ready => (-1, None),
            Done::Later(wait) => (-1, Some(wait)),
        };
        if wait.is_some() && self.presenter.is_none() {
            self.presenter = Presenter::new(api);
        }
        let mut first = Vec::new();
        // SAFETY: a transaction on our own surfaces; the fence's ownership passes to it.
        let t = unsafe {
            let t = (api.txn_create)();
            (api.set_buffer)(t, self.main, self.slots[ix].buffer, fence);
            let show_at = crate::window::show_at();
            if show_at != 0 {
                (api.set_present_time)(t, show_at);
            }
            if std::mem::take(&mut self.moved) {
                for layer in self.layers.values_mut() {
                    if let Some((src, dst)) = &layer.geometry {
                        if std::mem::take(&mut layer.first) {
                            first.push(layer.pictures.clone());
                        }
                        (api.set_geometry)(t, layer.pictures.sc, src, dst, 0);
                        (api.set_visibility)(t, layer.pictures.sc, 1);
                    }
                }
                for layer in &self.gone {
                    (api.reparent)(t, layer.pictures.sc, std::ptr::null_mut());
                }
            }
            t
        };
        let pictures = Going { first, all: self.layers.values().map(|l| l.pictures.clone()).collect() };
        let tally = Some(self.tally.clone());
        let gone: Vec<Layer> = self.gone.drain(..).collect();
        match (wait, &self.presenter) {
            (Some(wait), Some(presenter)) => {
                // Its receiver lives as long as the sender does.
                let completion = Completion { submitted: Instant::now(), off, tally };
                let _ = presenter.frames.send(Pending { wait, txn: t, completion, pictures, gone });
            }
            (wait, _) => {
                if let Some(wait) = wait {
                    wait.wait();
                }
                // SAFETY: the transaction built above.
                unsafe {
                    pictures.put(t, &mut off);
                    apply(api, t, Completion { submitted: Instant::now(), off, tally });
                }
                drop(gone);
            }
        }
        self.next = (self.next + 1) % self.slots.len();
        let took = started.elapsed();
        let handed = rendered.elapsed();
        gpui::draw_stats::present_parts([freed - started, rendered - freed, handed]);
        gpui::hitch::part(gpui::hitch::DRAWABLE_WAIT, freed - started);
        gpui::hitch::part(gpui::hitch::HAND_OFF, handed);
        let mut t = self.tally.lock().unwrap();
        t.frames += 1;
        t.draw += took;
        t.draw_max = t.draw_max.max(took);
        log_tally(&mut t);
        true
    }

    pub(crate) fn set_layers(&mut self, layers: &[MediaLayer]) {
        let ids: Vec<u64> = self.layers.keys().copied().filter(|id| !layers.iter().any(|l| l.id == *id)).collect();
        for id in ids {
            self.gone.extend(self.layers.remove(&id));
        }
        for l in layers {
            let size = (l.size.width.0.max(1) as u32, l.size.height.0.max(1) as u32);
            let layer = match self.layers.entry(l.id) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    let sc = match self.spares.take() {
                        Some(sc) => {
                            if let Some(writer) = &self.writer {
                                let _ = writer.jobs.send(Job::Spare);
                            }
                            sc
                        }
                        // SAFETY: the window is live.
                        None => unsafe { picture_surface(self.api, self.window) },
                    };
                    if sc.is_null() {
                        continue;
                    }
                    let pictures = Pictures {
                        api: self.api,
                        sc,
                        written: Mutex::default(),
                        on: Mutex::default(),
                        due: Mutex::default(),
                        ready: Mutex::new(true),
                        readied: Condvar::new(),
                    };
                    e.insert(Layer { pictures: Arc::new(pictures), size, shown_size: None, geometry: None, first: false })
                }
            };
            layer.size = size;
            let geometry = geometry(l);
            if layer.geometry.as_ref().map(corners) != Some(corners(&geometry)) {
                layer.geometry = Some(geometry);
                self.moved = true;
            }
        }
        if !self.gone.is_empty() {
            self.moved = true;
        }
    }

    /// Shows `frame` in layer `id` now, on this thread.
    pub(crate) fn show(&mut self, id: u64, frame: MediaFrame<'_>) {
        if let Some(layer) = self.layers.get(&id) {
            layer.pictures.write(frame, layer.size, self.swap, &self.tally);
            layer.pictures.put_alone();
        }
    }

    /// Shows frame `frame` of `image` in layer `id` once the writer has got to it.
    pub(crate) fn show_image(&mut self, id: u64, image: Arc<RenderImage>, frame: usize) {
        let Some(layer) = self.layers.get_mut(&id) else { return };
        let pictures = &layer.pictures;
        if layer.shown_size != Some(layer.size) {
            layer.shown_size = Some(layer.size);
            layer.first = true;
            // The window's next frame uncovers it, or shows it at its new size.
            self.moved = true;
            pictures.set_ready(false);
        }
        let waiting = pictures.due.lock().unwrap().replace(Due { image, frame, size: layer.size }).is_some();
        if waiting {
            return;
        }
        let sent = self.writer.as_ref().is_some_and(|w| w.jobs.send(Job::Picture(pictures.clone())).is_ok());
        if !sent {
            pictures.write_due(self.swap, &self.tally);
        }
    }
}

fn corners((s, d): &(ARect, ARect)) -> [i32; 8] {
    [s.left, s.top, s.right, s.bottom, d.left, d.top, d.right, d.bottom]
}

fn geometry(l: &MediaLayer) -> (ARect, ARect) {
    let b = l.bounds;
    let v = b.intersect(&l.clip);
    let (fw, fh) = (l.size.width.0 as f32, l.size.height.0 as f32);
    let (kx, ky) = (l.source.size.width * fw / b.size.width.0.max(1.), l.source.size.height * fh / b.size.height.0.max(1.));
    let (sx0, sy0) = (l.source.origin.x * fw, l.source.origin.y * fh);
    // Geometry takes whole buffer pixels, so a clip that cuts a pixel can't be shown exactly.
    // The whole picture can, the window's opaque drawing around the hole hiding what is clipped.
    let whole = |x: f32| (x - x.round()).abs() < 1e-3;
    let (sx1, sy1) = (sx0 + l.source.size.width * fw, sy0 + l.source.size.height * fh);
    let (bx1, by1) = (b.origin.x.0 + b.size.width.0, b.origin.y.0 + b.size.height.0);
    if [sx0, sy0, sx1, sy1, b.origin.x.0, b.origin.y.0, bx1, by1].into_iter().all(whole) {
        let r = |l: f32, t: f32, r: f32, b: f32| ARect { left: l.round() as i32, top: t.round() as i32, right: r.round() as i32, bottom: b.round() as i32 };
        return (r(sx0, sy0, sx1, sy1), r(b.origin.x.0, b.origin.y.0, bx1, by1));
    }
    let src = ARect {
        left: (sx0 + (v.origin.x.0 - b.origin.x.0) * kx).round() as i32,
        top: (sy0 + (v.origin.y.0 - b.origin.y.0) * ky).round() as i32,
        right: (sx0 + (v.origin.x.0 + v.size.width.0 - b.origin.x.0) * kx).round() as i32,
        bottom: (sy0 + (v.origin.y.0 + v.size.height.0 - b.origin.y.0) * ky).round() as i32,
    };
    let dst = ARect {
        left: v.origin.x.0.round() as i32,
        top: v.origin.y.0.round() as i32,
        right: (v.origin.x.0 + v.size.width.0).round() as i32,
        bottom: (v.origin.y.0 + v.size.height.0).round() as i32,
    };
    (src, dst)
}

fn log_tally(t: &mut Tally) {
    let since = *t.since.get_or_insert_with(Instant::now);
    if since.elapsed() < Duration::from_secs(2) {
        return;
    }
    let ms = |d: Duration| d.as_secs_f64() * 1e3;
    log::info!(
        "surfaces: {} frames, draw+present avg {:.2} max {:.2} ms, {} waited on a buffer; latch after submit avg {:.2} max {:.2} ms ({}); {} picture frames, avg {:.3} ms each, {} dropped",
        t.frames,
        if t.frames > 0 { ms(t.draw) / t.frames as f64 } else { 0. },
        ms(t.draw_max),
        t.waits,
        if t.latched > 0 { t.latch_ns as f64 / 1e6 / t.latched as f64 } else { 0. },
        t.latch_max_ns as f64 / 1e6,
        t.latched,
        t.pictures,
        if t.pictures > 0 { ms(t.picture) / t.pictures as f64 } else { 0. },
        t.skipped,
    );
    *t = Tally { since: Some(Instant::now()), ..Tally::default() };
}

impl Drop for Surfaces {
    fn drop(&mut self) {
        let api = self.api;
        if let Some(Writer { jobs, thread }) = self.writer.take() {
            drop(jobs);
            let _ = thread.join();
        }
        // Every pending frame is shown before its surfaces go.
        if let Some(Presenter { frames, thread }) = self.presenter.take() {
            drop(frames);
            let _ = thread.join();
        }
        let layers: Vec<Layer> = self.layers.drain().map(|(_, l)| l).chain(self.gone.drain(..)).collect();
        // SAFETY: our surfaces, taken off screen before they are released.
        unsafe {
            let t = (api.txn_create)();
            for layer in &layers {
                (api.reparent)(t, layer.pictures.sc, std::ptr::null_mut());
            }
            if !self.main.is_null() {
                (api.reparent)(t, self.main, std::ptr::null_mut());
            }
            (api.txn_apply)(t);
            (api.txn_delete)(t);
        }
        drop(layers);
        while let Some(sc) = self.spares.take() {
            // SAFETY: ours, never shown.
            unsafe {
                let t = (api.txn_create)();
                (api.reparent)(t, sc, std::ptr::null_mut());
                (api.txn_apply)(t);
                (api.txn_delete)(t);
                (api.release)(sc);
            }
        }
        if !self.main.is_null() {
            // SAFETY: ours, off screen.
            unsafe { (api.release)(self.main) };
        }
        let mut buffers = Vec::new();
        let mut targets = Vec::new();
        for slot in self.slots.drain(..) {
            drop(slot.texture);
            buffers.push(slot.buffer);
            targets.push(slot.target);
        }
        if let Some(handoff) = self.handoff.take() {
            handoff.destroy(&self.device, targets);
        }
        for b in buffers {
            // SAFETY: ours; the imported memory keeps its own reference until wgpu frees it.
            unsafe { ndk_sys::AHardwareBuffer_release(b) };
        }
    }
}

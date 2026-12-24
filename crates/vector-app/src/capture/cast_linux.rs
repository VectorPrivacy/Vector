//! Nothing on Wayland itself can be read off the X server: the desktop's screen-cast portal hands
//! it over, over PipeWire. For a game's captures only a single window is ever asked for, so nothing
//! drawn over the game (the overlay, a toast with someone's message) can end up in a picture; a
//! call shares whatever the person picks, whole screens included.
//! libpipewire is loaded when first needed: a package installs without it.

use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::os::fd::{IntoRawFd, OwnedFd};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use zbus::blocking::{Connection, MessageIterator};
use futures::{FutureExt, StreamExt};
use zbus::MessageStream;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};

#[path = "hypr_linux.rs"]
pub mod hypr;

/// The parts of SPA's binary parameter format a video capture needs.
mod pod {
    const ID: u32 = 3;
    const INT: u32 = 4;
    const RECTANGLE: u32 = 10;
    const FRACTION: u32 = 11;
    const OBJECT: u32 = 15;
    const CHOICE: u32 = 19;

    const OBJECT_FORMAT: u32 = 0x40003;
    const OBJECT_BUFFERS: u32 = 0x40004;
    const OBJECT_META: u32 = 0x40005;

    const PARAM_ENUM_FORMAT: u32 = 3;
    pub const PARAM_FORMAT: u32 = 4;
    const PARAM_BUFFERS: u32 = 5;
    const PARAM_META: u32 = 6;

    const FORMAT_MEDIA_TYPE: u32 = 1;
    const FORMAT_MEDIA_SUBTYPE: u32 = 2;
    const VIDEO_FORMAT: u32 = 0x20001;
    const VIDEO_SIZE: u32 = 0x20003;
    const VIDEO_FRAMERATE: u32 = 0x20004;

    pub const RGBX: u32 = 7;
    pub const BGRX: u32 = 8;
    pub const RGBA: u32 = 11;
    pub const BGRA: u32 = 12;

    pub const META_VIDEO_CROP: u32 = 2;
    pub const META_VIDEO_TRANSFORM: u32 = 8;

    const RANGE: u32 = 1;
    const ENUM: u32 = 3;
    const FLAGS: u32 = 4;

    /// An object being written, as 32-bit words.
    struct Object(Vec<u32>);

    impl Object {
        fn new(kind: u32, id: u32) -> Self {
            Object(vec![0, OBJECT, kind, id])
        }

        fn prop(mut self, key: u32, ty: u32, body: &[u32]) -> Self {
            self.0.extend([key, 0, body.len() as u32 * 4, ty]);
            self.0.extend_from_slice(body);
            if body.len() % 2 == 1 {
                self.0.push(0);
            }
            self
        }

        fn choice(self, key: u32, choice: u32, ty: u32, size: u32, values: &[u32]) -> Self {
            let mut body = vec![choice, 0, size, ty];
            body.extend_from_slice(values);
            self.prop(key, CHOICE, &body)
        }

        /// Eight-byte aligned, as SPA reads it.
        fn done(mut self) -> Vec<u64> {
            self.0[0] = (self.0.len() as u32 - 2) * 4;
            self.0.chunks(2).map(|w| u64::from(w[0]) | (u64::from(*w.get(1).unwrap_or(&0)) << 32)).collect()
        }
    }

    /// Raw video in any 32-bit layout, any size and rate.
    pub fn format() -> Vec<u64> {
        Object::new(OBJECT_FORMAT, PARAM_ENUM_FORMAT)
            .prop(FORMAT_MEDIA_TYPE, ID, &[2])
            .prop(FORMAT_MEDIA_SUBTYPE, ID, &[1])
            .choice(VIDEO_FORMAT, ENUM, ID, 4, &[BGRX, BGRX, BGRA, RGBX, RGBA])
            .choice(VIDEO_SIZE, RANGE, RECTANGLE, 8, &[1920, 1080, 1, 1, 16384, 16384])
            .choice(VIDEO_FRAMERATE, RANGE, FRACTION, 8, &[30, 1, 0, 1, 360, 1])
            .done()
    }

    /// Frames in memory the CPU reads: MemPtr or MemFd. At least three, as one is held between
    /// reads: a desktop left with a single buffer can spin waiting for the other.
    pub fn buffers() -> Vec<u64> {
        Object::new(OBJECT_BUFFERS, PARAM_BUFFERS).choice(1, RANGE, INT, 4, &[4, 3, 16]).choice(6, FLAGS, INT, 4, &[(1 << 1) | (1 << 2)]).done()
    }

    /// Asks for the part of each frame that is the window: some desktops send it on a larger one.
    pub fn crop() -> Vec<u64> {
        Object::new(OBJECT_META, PARAM_META).prop(1, ID, &[META_VIDEO_CROP]).prop(2, INT, &[16]).done()
    }

    /// Asks how each frame is turned: a rotated screen can come as its panel is wired.
    pub fn transform() -> Vec<u64> {
        Object::new(OBJECT_META, PARAM_META).prop(1, ID, &[META_VIDEO_TRANSFORM]).prop(2, INT, &[4]).done()
    }

    /// The layout and size a format object settled on. `words` is the whole object.
    pub fn read_format(words: &[u32]) -> Option<(u32, u32, u32)> {
        let (size, ty) = (*words.first()? as usize, *words.get(1)?);
        if ty != OBJECT || *words.get(2)? != OBJECT_FORMAT {
            return None;
        }
        let end = (2 + size / 4).min(words.len());
        let (mut at, mut format, mut dims) = (4, None, None);
        while at + 4 <= end {
            let (key, len, ty) = (words[at], words[at + 2] as usize, words[at + 3]);
            let body = words.get(at + 4..(at + 4 + len / 4).min(end))?;
            // A choice still open holds its default first, after its own header.
            let value = if ty == CHOICE { body.get(4..)? } else { body };
            match key {
                VIDEO_FORMAT => format = value.first().copied(),
                VIDEO_SIZE => dims = Some((*value.first()?, *value.get(1)?)),
                _ => {}
            }
            at += 4 + len.div_ceil(8) * 2;
        }
        let (w, h) = dims?;
        Some((format?, w, h))
    }
}

#[repr(C)]
struct SpaChunk {
    offset: u32,
    size: u32,
    stride: i32,
    flags: i32,
}

#[repr(C)]
struct SpaData {
    kind: u32,
    flags: u32,
    fd: i64,
    mapoffset: u32,
    maxsize: u32,
    data: *mut u8,
    chunk: *mut SpaChunk,
}

#[repr(C)]
struct SpaMeta {
    kind: u32,
    size: u32,
    data: *const u32,
}

#[repr(C)]
struct SpaBuffer {
    n_metas: u32,
    n_datas: u32,
    metas: *const SpaMeta,
    datas: *const SpaData,
}

#[repr(C)]
struct PwBuffer {
    buffer: *mut SpaBuffer,
}

#[repr(C)]
struct StreamEvents {
    version: u32,
    destroy: Option<unsafe extern "C" fn(*mut c_void)>,
    state_changed: Option<unsafe extern "C" fn(*mut c_void, c_int, c_int, *const c_char)>,
    control_info: Option<unsafe extern "C" fn()>,
    io_changed: Option<unsafe extern "C" fn()>,
    param_changed: Option<unsafe extern "C" fn(*mut c_void, u32, *const u32)>,
    add_buffer: Option<unsafe extern "C" fn()>,
    remove_buffer: Option<unsafe extern "C" fn(*mut c_void, *mut PwBuffer)>,
    process: Option<unsafe extern "C" fn(*mut c_void)>,
    drained: Option<unsafe extern "C" fn()>,
    command: Option<unsafe extern "C" fn()>,
    trigger_done: Option<unsafe extern "C" fn()>,
}

static EVENTS: StreamEvents = StreamEvents {
    version: 2,
    destroy: None,
    state_changed: Some(on_state),
    control_info: None,
    io_changed: None,
    param_changed: Some(on_param),
    add_buffer: None,
    remove_buffer: Some(on_remove),
    process: Some(on_process),
    drained: None,
    command: None,
    trigger_done: None,
};

macro_rules! pipewire {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        #[allow(non_snake_case)]
        struct Pw { $($name: unsafe extern "C" fn($($arg),*) $(-> $ret)?,)* }

        impl Pw {
            fn load() -> Option<Pw> {
                // SAFETY: the library's own documented entry points, at the types its headers give.
                unsafe {
                    let lib = libc::dlopen(c"libpipewire-0.3.so.0".as_ptr(), libc::RTLD_NOW);
                    if lib.is_null() {
                        return None;
                    }
                    Some(Pw { $($name: {
                        let f = libc::dlsym(lib, concat!(stringify!($name), "\0").as_ptr().cast());
                        if f.is_null() {
                            return None;
                        }
                        std::mem::transmute::<*mut c_void, unsafe extern "C" fn($($arg),*) $(-> $ret)?>(f)
                    },)* })
                }
            }
        }
    };
}

pipewire! {
    pw_init: fn(*mut c_int, *mut c_void);
    pw_thread_loop_new: fn(*const c_char, *const c_void) -> *mut c_void;
    pw_thread_loop_get_loop: fn(*mut c_void) -> *mut c_void;
    pw_thread_loop_start: fn(*mut c_void) -> c_int;
    pw_thread_loop_stop: fn(*mut c_void);
    pw_thread_loop_lock: fn(*mut c_void);
    pw_thread_loop_unlock: fn(*mut c_void);
    pw_thread_loop_destroy: fn(*mut c_void);
    pw_context_new: fn(*mut c_void, *mut c_void, usize) -> *mut c_void;
    pw_context_connect_fd: fn(*mut c_void, c_int, *mut c_void, usize) -> *mut c_void;
    pw_context_destroy: fn(*mut c_void);
    pw_core_disconnect: fn(*mut c_void) -> c_int;
    pw_stream_new: fn(*mut c_void, *const c_char, *mut c_void) -> *mut c_void;
    pw_stream_add_listener: fn(*mut c_void, *mut c_void, *const StreamEvents, *mut c_void);
    pw_stream_connect: fn(*mut c_void, c_int, u32, u32, *mut *const u64, u32) -> c_int;
    pw_stream_update_params: fn(*mut c_void, *mut *const u64, u32) -> c_int;
    pw_stream_dequeue_buffer: fn(*mut c_void) -> *mut PwBuffer;
    pw_stream_queue_buffer: fn(*mut c_void, *mut PwBuffer) -> c_int;
    pw_stream_destroy: fn(*mut c_void);
}

fn pw() -> Option<&'static Pw> {
    static PW: std::sync::OnceLock<Option<Pw>> = std::sync::OnceLock::new();
    PW.get_or_init(|| {
        let pw = Pw::load()?;
        // SAFETY: once, before anything else of the library's is called.
        unsafe { (pw.pw_init)(std::ptr::null_mut(), std::ptr::null_mut()) };
        Some(pw)
    })
    .as_ref()
}

/// A frame still in the desktop's own buffer: 32-bit pixels, rows `stride` bytes apart.
pub struct Frame<'a> {
    pub data: &'a [u8],
    pub w: usize,
    pub h: usize,
    pub stride: usize,
    /// Blue first, or red.
    pub bgr: bool,
    /// The `wl_output` transform the screen's picture went through to become this frame.
    pub turn: u32,
}

impl Frame<'_> {
    /// Copies the frame the right way up into `out`, as opaque BGRA rows `w * 4` bytes apart.
    pub fn upright(&self, out: &mut Vec<u8>) -> (usize, usize) {
        let (w, h, turn) = (self.w, self.h, self.turn & 7);
        let (ow, oh) = if turn & 1 == 1 { (h, w) } else { (w, h) };
        out.resize(ow * oh * 4, 255);
        let put = |p: &[u8], q: &mut [u8]| {
            let (b, r) = if self.bgr { (p[0], p[2]) } else { (p[2], p[0]) };
            q.copy_from_slice(&[b, p[1], r, 255]);
        };
        if turn == 0 {
            for (row, out) in out.chunks_exact_mut(w * 4).enumerate() {
                let line = &self.data[row * self.stride..][..w * 4];
                line.chunks_exact(4).zip(out.chunks_exact_mut(4)).for_each(|(p, q)| put(p, q));
            }
            return (ow, oh);
        }
        // In squares: a quarter turn reads down the columns, a cache miss a pixel otherwise.
        const SQUARE: usize = 32;
        for (band, rows) in out.chunks_mut(ow * 4 * SQUARE).enumerate() {
            for left in (0..ow).step_by(SQUARE) {
                for (i, row) in rows.chunks_exact_mut(ow * 4).enumerate() {
                    let y = band * SQUARE + i;
                    for x in left..(left + SQUARE).min(ow) {
                        let (fx, fy) = match turn {
                            1 => (y, h - 1 - x),
                            2 => (w - 1 - x, h - 1 - y),
                            3 => (w - 1 - y, x),
                            4 => (w - 1 - x, y),
                            5 => (y, x),
                            6 => (x, h - 1 - y),
                            _ => (w - 1 - y, h - 1 - x),
                        };
                        put(&self.data[fy * self.stride + fx * 4..][..4], &mut row[x * 4..][..4]);
                    }
                }
            }
        }
        (ow, oh)
    }
}

/// What the stream's thread writes and the captures read.
struct Shared {
    pw: &'static Pw,
    stream: AtomicPtr<c_void>,
    /// The newest frame, kept from the desktop until it is read or a newer one lands: one that
    /// comes just before the picture goes still is never lost. Touched under the loop's lock.
    held: AtomicPtr<PwBuffer>,
    /// A frame has arrived that nobody has waited for yet.
    fresh: Mutex<bool>,
    arrived: Condvar,
    format: AtomicU32,
    width: AtomicU32,
    height: AtomicU32,
    /// Every frame there has been.
    frames: AtomicU32,
    /// Frames come upright whatever they are labelled.
    upright: bool,
    dead: AtomicBool,
}

unsafe extern "C" fn on_state(data: *mut c_void, _old: c_int, state: c_int, _error: *const c_char) {
    // SAFETY: `data` is the `Shared` the listener was given, alive until the stream is destroyed.
    let shared = unsafe { &*data.cast::<Shared>() };
    // Error is -1, unconnected 0: a window that closed, or a share the person ended.
    if state <= 0 {
        shared.dead.store(true, Ordering::Relaxed);
        shared.arrived.notify_all();
    }
}

unsafe extern "C" fn on_param(data: *mut c_void, id: u32, param: *const u32) {
    if id != pod::PARAM_FORMAT || param.is_null() {
        return;
    }
    // SAFETY: as in `on_state`; `param` is a pod of the size its first word gives.
    let (shared, words) = unsafe { (&*data.cast::<Shared>(), std::slice::from_raw_parts(param, 2 + (*param as usize).min(1 << 16) / 4)) };
    let Some((format, w, h)) = pod::read_format(words) else { return };
    shared.format.store(format, Ordering::Relaxed);
    shared.width.store(w, Ordering::Relaxed);
    shared.height.store(h, Ordering::Relaxed);
    let (buffers, crop, transform) = (pod::buffers(), pod::crop(), pod::transform());
    let mut params = [buffers.as_ptr(), crop.as_ptr(), transform.as_ptr()];
    let stream = shared.stream.load(Ordering::Relaxed);
    // SAFETY: on the stream's own thread; the params are copied before this returns.
    unsafe { (shared.pw.pw_stream_update_params)(stream, params.as_mut_ptr(), params.len() as u32) };
}

unsafe extern "C" fn on_process(data: *mut c_void) {
    // SAFETY: as in `on_state`.
    let shared = unsafe { &*data.cast::<Shared>() };
    let stream = shared.stream.load(Ordering::Relaxed);
    // SAFETY: on the stream's own thread; every buffer taken is given back, here or by a reader.
    unsafe {
        let buffer = (shared.pw.pw_stream_dequeue_buffer)(stream);
        if buffer.is_null() {
            return;
        }
        let empty = view(shared, &*(*buffer).buffer).is_none();
        let back = if empty { buffer } else { shared.held.swap(buffer, Ordering::Relaxed) };
        if !back.is_null() {
            (shared.pw.pw_stream_queue_buffer)(stream, back);
        }
        if empty {
            return;
        }
    }
    shared.frames.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut fresh) = shared.fresh.lock() {
        *fresh = true;
        shared.arrived.notify_all();
    }
}

unsafe extern "C" fn on_remove(data: *mut c_void, buffer: *mut PwBuffer) {
    // SAFETY: as in `on_state`.
    let shared = unsafe { &*data.cast::<Shared>() };
    // A new size replaces every buffer: the one held goes with them.
    let _ = shared.held.compare_exchange(buffer, std::ptr::null_mut(), Ordering::Relaxed, Ordering::Relaxed);
}

/// The picture in `buffer`; none in one that is empty or corrupted.
///
/// # Safety
/// `buffer` must be dequeued from the stream, and stay so while the frame is used.
unsafe fn view<'a>(shared: &Shared, buffer: &'a SpaBuffer) -> Option<Frame<'a>> {
    if buffer.n_datas == 0 {
        return None;
    }
    // SAFETY: `datas` holds as many as its count says, mapped by MAP_BUFFERS.
    let d = unsafe { &*buffer.datas };
    if d.data.is_null() || d.chunk.is_null() {
        return None;
    }
    // SAFETY: as above.
    let chunk = unsafe { &*d.chunk };
    let (w, h) = (shared.width.load(Ordering::Relaxed) as usize, shared.height.load(Ordering::Relaxed) as usize);
    let stride = usize::try_from(chunk.stride).unwrap_or(0);
    let offset = chunk.offset as usize;
    if chunk.size == 0 || chunk.flags & 1 != 0 || w == 0 || h == 0 || stride < w * 4 || offset + stride * (h - 1) + w * 4 > d.maxsize as usize {
        return None;
    }
    let meta = |kind: u32, words: usize| {
        if buffer.n_metas == 0 {
            return None;
        }
        // SAFETY: `metas` holds as many as its count says, each `size` bytes long.
        unsafe {
            let metas = std::slice::from_raw_parts(buffer.metas, buffer.n_metas as usize);
            let m = metas.iter().find(|m| m.kind == kind && m.size as usize >= words * 4 && !m.data.is_null())?;
            Some(std::slice::from_raw_parts(m.data, words))
        }
    };
    let crop = meta(pod::META_VIDEO_CROP, 4).map(|r| (r[0] as usize, r[1] as usize, r[2] as usize, r[3] as usize));
    let (x, y, cw, ch) = match crop {
        Some((x, y, cw, ch)) if cw > 0 && ch > 0 && x < w && y < h => (x, y, cw.min(w - x), ch.min(h - y)),
        _ => (0, 0, w, h),
    };
    // SAFETY: the bounds checked above cover every row and column of it.
    let data = unsafe { std::slice::from_raw_parts(d.data.add(offset + y * stride + x * 4), stride * (ch - 1) + cw * 4) };
    let bgr = !matches!(shared.format.load(Ordering::Relaxed), pod::RGBX | pod::RGBA);
    let turn = if shared.upright { 0 } else { meta(pod::META_VIDEO_TRANSFORM, 1).map_or(0, |t| t[0]) };
    Some(Frame { data, w: cw, h: ch, stride, bgr, turn })
}

/// The PipeWire side of a capture: its thread, connection and stream.
struct Stream {
    pw: &'static Pw,
    thread: *mut c_void,
    context: *mut c_void,
    core: *mut c_void,
    stream: *mut c_void,
    _hook: Box<[usize; 8]>,
    shared: Box<Shared>,
}

// SAFETY: the pointers are only used under the thread loop's lock, or after it stopped.
unsafe impl Send for Stream {}
// SAFETY: other threads only reach `shared`, which is all atomics and locks.
unsafe impl Sync for Stream {}

impl Stream {
    fn open(fd: OwnedFd, node: u32) -> Result<Stream, String> {
        let pw = pw().ok_or("libpipewire is missing")?; // i18n-exempt: log only
        let shared = Box::new(Shared {
            pw,
            stream: AtomicPtr::new(std::ptr::null_mut()),
            held: AtomicPtr::new(std::ptr::null_mut()),
            fresh: Mutex::new(false),
            arrived: Condvar::new(),
            format: AtomicU32::new(0),
            width: AtomicU32::new(0),
            height: AtomicU32::new(0),
            frames: AtomicU32::new(0),
            // From 0.57 Hyprland turns a rotated screen itself, and its portal still says it is turned.
            upright: hypr::version().is_some_and(|v| v >= (0, 57)),
            dead: AtomicBool::new(false),
        });
        let mut out = Stream { pw, thread: std::ptr::null_mut(), context: std::ptr::null_mut(), core: std::ptr::null_mut(), stream: std::ptr::null_mut(), _hook: Box::new([0; 8]), shared };
        const NAME: &CStr = c"vector-cast";
        // SAFETY: each object is made from the one before and checked; `drop` unmakes what was made.
        // The loop's thread starts only once the stream is connected.
        unsafe {
            out.thread = (pw.pw_thread_loop_new)(NAME.as_ptr(), std::ptr::null());
            if out.thread.is_null() {
                return Err("no PipeWire loop".into()); // i18n-exempt: log only
            }
            out.context = (pw.pw_context_new)((pw.pw_thread_loop_get_loop)(out.thread), std::ptr::null_mut(), 0);
            if out.context.is_null() {
                return Err("no PipeWire context".into()); // i18n-exempt: log only
            }
            // The connection owns the descriptor from here.
            out.core = (pw.pw_context_connect_fd)(out.context, fd.into_raw_fd(), std::ptr::null_mut(), 0);
            if out.core.is_null() {
                return Err("PipeWire refused the portal's connection".into()); // i18n-exempt: log only
            }
            out.stream = (pw.pw_stream_new)(out.core, NAME.as_ptr(), std::ptr::null_mut());
            if out.stream.is_null() {
                return Err("no PipeWire stream".into()); // i18n-exempt: log only
            }
            out.shared.stream.store(out.stream, Ordering::Relaxed);
            let data = std::ptr::from_ref::<Shared>(&out.shared).cast_mut().cast();
            (pw.pw_stream_add_listener)(out.stream, out._hook.as_mut_ptr().cast(), &EVENTS, data);
            let format = pod::format();
            let mut params = [format.as_ptr()];
            // An input stream, connected to the portal's node with its buffers mapped, and never
            // moved to another node when that one goes.
            if (pw.pw_stream_connect)(out.stream, 0, node, 1 | 4 | 128, params.as_mut_ptr(), 1) < 0 {
                return Err("PipeWire stream refused".into()); // i18n-exempt: log only
            }
            if (pw.pw_thread_loop_start)(out.thread) < 0 {
                return Err("PipeWire loop didn't start".into()); // i18n-exempt: log only
            }
        }
        Ok(out)
    }

    /// Waits up to `wait` for a frame nobody has waited for yet: whether one came.
    fn wait(&self, wait: Duration) -> bool {
        let Ok(fresh) = self.shared.fresh.lock() else { return false };
        let waiting = |fresh: &mut bool| !*fresh && !self.shared.dead.load(Ordering::Relaxed);
        let Ok((mut fresh, _)) = self.shared.arrived.wait_timeout_while(fresh, wait, waiting) else { return false };
        std::mem::take(&mut *fresh)
    }

    /// Reads the newest frame where it lies, once: None until another arrives.
    fn read<R>(&self, read: impl FnOnce(Frame) -> R) -> Option<R> {
        struct Locked<'a>(&'a Stream);
        impl Drop for Locked<'_> {
            fn drop(&mut self) {
                // SAFETY: locked below, by this thread.
                unsafe { (self.0.pw.pw_thread_loop_unlock)(self.0.thread) };
            }
        }
        // SAFETY: the loop runs for as long as the stream does.
        unsafe { (self.pw.pw_thread_loop_lock)(self.thread) };
        let _locked = Locked(self);
        let buffer = self.shared.held.swap(std::ptr::null_mut(), Ordering::Relaxed);
        if buffer.is_null() {
            return None;
        }
        // SAFETY: under the loop's lock, and the buffer is ours until queued.
        unsafe {
            let out = view(&self.shared, &*(*buffer).buffer).map(read);
            (self.pw.pw_stream_queue_buffer)(self.stream, buffer);
            out
        }
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        // SAFETY: the loop is stopped first, so nothing runs while its objects go.
        unsafe {
            if !self.thread.is_null() {
                (self.pw.pw_thread_loop_stop)(self.thread);
            }
            if !self.stream.is_null() {
                (self.pw.pw_stream_destroy)(self.stream);
            }
            if !self.core.is_null() {
                (self.pw.pw_core_disconnect)(self.core);
            }
            if !self.context.is_null() {
                (self.pw.pw_context_destroy)(self.context);
            }
            if !self.thread.is_null() {
                (self.pw.pw_thread_loop_destroy)(self.thread);
            }
        }
    }
}

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const DESKTOP: &str = "/org/freedesktop/portal/desktop";
const SCREEN_CAST: &str = "org.freedesktop.portal.ScreenCast";
/// The source types the portal calls a monitor and a window.
const MONITOR: u32 = 1;
const WINDOW: u32 = 2;

type Results = HashMap<String, OwnedValue>;

/// Why there is no cast.
pub enum Refused {
    /// The person closed the desktop's question.
    Declined,
    Failed(String),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::Declined => f.write_str("declined"),
            Refused::Failed(why) => f.write_str(why),
        }
    }
}

impl From<String> for Refused {
    fn from(why: String) -> Self {
        Refused::Failed(why)
    }
}

impl From<&str> for Refused {
    fn from(why: &str) -> Self {
        Refused::Failed(why.into())
    }
}

fn e(err: impl std::fmt::Display) -> String {
    err.to_string()
}

fn property(conn: &Connection, name: &str) -> Option<u32> {
    let reply = conn.call_method(Some(PORTAL), DESKTOP, Some("org.freedesktop.DBus.Properties"), "Get", &(SCREEN_CAST, name)).ok()?; // i18n-exempt: D-Bus member
    u32::try_from(reply.body().deserialize::<OwnedValue>().ok()?).ok()
}

/// A screen-cast call that answers later, by a signal on a path named for `token`.
fn request<B>(conn: &Connection, method: &str, token: &str, body: &B) -> Result<Results, Refused>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
{
    let sender = conn.unique_name().ok_or("no bus name")?.trim_start_matches(':').replace('.', "_"); // i18n-exempt: log only
    let path = format!("{DESKTOP}/request/{sender}/{token}");
    // Listening before asking: an answer can beat the call's own reply.
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface("org.freedesktop.portal.Request")
        .and_then(|b| b.member("Response")) // i18n-exempt: D-Bus member
        .and_then(|b| b.path(path.as_str()))
        .map_err(e)?
        .build();
    let mut answers = MessageIterator::for_match_rule(rule, conn, None).map_err(e)?;
    conn.call_method(Some(PORTAL), DESKTOP, Some(SCREEN_CAST), method, body).map_err(|err| format!("{method}: {err}"))?;
    let answer = answers.next().ok_or("the portal went away")?.map_err(e)?; // i18n-exempt: log only
    match answer.body().deserialize::<(u32, Results)>().map_err(e)? {
        (0, results) => Ok(results),
        (1, _) => Err(Refused::Declined),
        (code, _) => Err(format!("{method}: portal answered {code}").into()), // i18n-exempt: log only
    }
}

/// Whether the desktop can be asked what to share. Blocks on the first ask, which may start the
/// portal.
pub fn available() -> bool {
    let types = || property(&Connection::session().ok()?, "AvailableSourceTypes"); // i18n-exempt: D-Bus member
    types().is_some_and(|t| t & (MONITOR | WINDOW) != 0) && pw().is_some()
}

/// A window or a screen, being cast.
pub struct ScreenCast {
    stream: Stream,
    conn: Connection,
    session: OwnedObjectPath,
    /// The desktop's word that it ended the session: its stream only falls silent.
    closed: Mutex<MessageStream>,
    /// Hyprland's portal gives no such word when a shared window closes.
    window: Mutex<Option<hypr::Watch>>,
    /// The last frame [`ScreenCast::picture`] read, and its size.
    last: Mutex<(Vec<u8>, usize, usize)>,
    /// Hands the same window back next time without asking.
    pub restore: Option<String>,
}

impl ScreenCast {
    /// Asks the desktop for the game's window: without a `restore` it still honours, it asks the
    /// person which, and `ask` runs so that nothing of ours covers the question. Blocks until
    /// they answer.
    pub fn window(restore: Option<&str>, ask: impl FnOnce() + Send + 'static) -> Result<ScreenCast, Refused> {
        Self::open(WINDOW, true, restore, ask)
    }

    /// Has the person pick any screen or window, afresh each time. Blocks until they answer.
    pub fn chosen() -> Result<ScreenCast, Refused> {
        Self::open(MONITOR | WINDOW, false, None, || {})
    }

    fn open(types: u32, remember: bool, restore: Option<&str>, ask: impl FnOnce() + Send + 'static) -> Result<ScreenCast, Refused> {
        let conn = Connection::session().map_err(e)?;
        let types = types & property(&conn, "AvailableSourceTypes").unwrap_or(0); // i18n-exempt: D-Bus member
        if types == 0 {
            return Err("this desktop can't share that".into()); // i18n-exempt: log only
        }
        let (version, cursors) = (property(&conn, "version").unwrap_or(0), property(&conn, "AvailableCursorModes").unwrap_or(0));
        let unique = format!("vector{}_{}", std::process::id(), Instant::now().elapsed().as_nanos() + u128::from(next()));

        let (create, session_token) = (format!("{unique}c"), format!("{unique}s"));
        let options = HashMap::from([("handle_token", Value::from(create.as_str())), ("session_handle_token", Value::from(session_token.as_str()))]);
        let results = request(&conn, "CreateSession", &create, &(&options,))?;
        let session = results.get("session_handle").and_then(|v| String::try_from(v.try_clone().ok()?).ok()).ok_or("no session")?; // i18n-exempt: log only
        let session = OwnedObjectPath::try_from(session).map_err(e)?;
        let path: ObjectPath = session.as_ref();
        let rule = zbus::MatchRule::builder()
            .msg_type(zbus::message::Type::Signal)
            .interface("org.freedesktop.portal.Session")
            .and_then(|b| b.member("Closed")) // i18n-exempt: D-Bus member
            .and_then(|b| b.path(path.clone()))
            .map_err(e)?
            .build();
        let closed = MessageIterator::for_match_rule(rule, &conn, None).map_err(e)?.into_inner();

        let select = format!("{unique}o");
        let mut options = HashMap::from([("handle_token", Value::from(select.as_str())), ("types", Value::from(types)), ("multiple", Value::from(false))]);
        // The pointer drawn into the picture, where the desktop can.
        if cursors & 2 != 0 {
            options.insert("cursor_mode", Value::from(2u32));
        }
        if version >= 4 && remember {
            // Remembered until the person revokes it.
            options.insert("persist_mode", Value::from(2u32));
            if let Some(token) = restore {
                options.insert("restore_token", Value::from(token));
            }
        }
        request(&conn, "SelectSources", &select, &(&path, &options))?;

        let mut window = hypr::Watch::new();
        // Only an answer that doesn't come at once is waiting on the person.
        let (answered, waiting) = std::sync::mpsc::channel::<()>();
        let _ = std::thread::Builder::new().name("program-cast-ask".into()).spawn(move || {
            if waiting.recv_timeout(Duration::from_millis(700)) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
                ask();
            }
        });
        let start = format!("{unique}t");
        let options = HashMap::from([("handle_token", Value::from(start.as_str()))]);
        let results = request(&conn, "Start", &start, &(&path, "", &options)); // i18n-exempt: D-Bus member
        let _ = answered.send(());
        let results = results?;
        let streams: Vec<(u32, Results)> = results.get("streams").and_then(|v| v.try_clone().ok()).and_then(|v| v.try_into().ok()).ok_or("no streams")?; // i18n-exempt: log only
        let node = streams.first().ok_or("nothing shared")?.0; // i18n-exempt: log only
        let restore = results.get("restore_token").and_then(|v| String::try_from(v.try_clone().ok()?).ok());

        let options: HashMap<&str, Value> = HashMap::new();
        let reply = conn.call_method(Some(PORTAL), DESKTOP, Some(SCREEN_CAST), "OpenPipeWireRemote", &(&path, &options)).map_err(e)?;
        let fd: zbus::zvariant::OwnedFd = reply.body().deserialize().map_err(e)?;
        if let Some(w) = &mut window {
            w.begin();
        }
        let stream = Stream::open(fd.into(), node)?;
        Ok(ScreenCast { stream, conn, session, closed: Mutex::new(closed), window: Mutex::new(window), last: Mutex::default(), restore })
    }

    /// False once the window closed or the person stopped sharing it.
    pub fn alive(&self) -> bool {
        let Ok(mut closed) = self.closed.lock() else { return false };
        let shared = &self.stream.shared;
        let gone = || self.window.lock().is_ok_and(|mut w| w.as_mut().is_some_and(|w| w.over(shared.frames.load(Ordering::Relaxed))));
        if closed.next().now_or_never().is_some() || gone() {
            shared.dead.store(true, Ordering::Relaxed);
        }
        !shared.dead.load(Ordering::Relaxed)
    }

    /// Copies the newest picture into `into`, upright: its size, or `None` while there is none.
    /// Waits up to `wait` for the first.
    pub fn picture(&self, into: &mut Vec<u8>, wait: Duration) -> Option<(usize, usize)> {
        let mut last = self.last.lock().ok()?;
        if last.1 == 0 {
            self.stream.wait(wait);
        }
        let (bgra, w, h) = &mut *last;
        if let Some(size) = self.stream.read(|f| f.upright(bgra)) {
            (*w, *h) = size;
        }
        if *w == 0 {
            return None;
        }
        into.clear();
        into.extend_from_slice(bgra);
        Some((*w, *h))
    }

    /// Reads the next frame that hasn't been read, waiting up to `wait` for one.
    pub fn next<R>(&self, wait: Duration, read: impl FnOnce(Frame) -> R) -> Option<R> {
        self.stream.wait(wait);
        self.stream.read(read)
    }
}

impl Drop for ScreenCast {
    fn drop(&mut self) {
        let _ = self.conn.call_method(Some(PORTAL), &self.session, Some("org.freedesktop.portal.Session"), "Close", &()); // i18n-exempt: D-Bus member
    }
}

fn next() -> u32 {
    static N: AtomicU32 = AtomicU32::new(0);
    N.fetch_add(1, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::{Frame, pod};

    fn words(pod: &[u64]) -> Vec<u32> {
        pod.iter().flat_map(|w| [*w as u32, (*w >> 32) as u32]).collect()
    }

    /// The words SPA's own builder writes for the same objects.
    #[test]
    fn params_match_spas_own_builder() {
        let format = [
            0xe0, 0xf, 0x40003, 0x3, 0x1, 0, 0x4, 0x3, 0x2, 0, 0x2, 0, 0x4, 0x3, 0x1, 0, 0x20001, 0, 0x24, 0x13, 0x3, 0, 0x4, 0x3, 0x8, 0x8, 0xc, 0x7, 0xb, 0, 0x20003, 0, 0x28, 0x13, 0x1, 0, 0x8, 0xa, 0x780,
            0x438, 0x1, 0x1, 0x4000, 0x4000, 0x20004, 0, 0x28, 0x13, 0x1, 0, 0x8, 0xb, 0x1e, 0x1, 0, 0x1, 0x168, 0x1,
        ];
        assert_eq!(words(&pod::format()), format);
        assert_eq!(words(&pod::buffers()), [0x60, 0xf, 0x40004, 0x5, 0x1, 0, 0x1c, 0x13, 0x1, 0, 0x4, 0x4, 0x4, 0x3, 0x10, 0, 0x6, 0, 0x14, 0x13, 0x4, 0, 0x4, 0x4, 0x6, 0]);
        assert_eq!(words(&pod::crop()), [0x38, 0xf, 0x40005, 0x6, 0x1, 0, 0x4, 0x3, 0x2, 0, 0x2, 0, 0x4, 0x4, 0x10, 0]);
        assert_eq!(words(&pod::transform()), [0x38, 0xf, 0x40005, 0x6, 0x1, 0, 0x4, 0x3, 0x8, 0, 0x2, 0, 0x4, 0x4, 0x4, 0]);
    }

    /// A 3x2 screen as each `wl_output` transform sends it, and upright again.
    #[test]
    fn a_turned_frame_comes_out_upright() {
        // Rows of the frame, by transform: the screen reads "abc" over "def".
        let frames: [&[&str]; 8] = [&["abc", "def"], &["cf", "be", "ad"], &["fed", "cba"], &["da", "eb", "fc"], &["cba", "fed"], &["ad", "be", "cf"], &["def", "abc"], &["fc", "eb", "da"]];
        for (turn, rows) in frames.iter().enumerate() {
            let (w, h) = (rows[0].len(), rows.len());
            // Red first, and rows padded past their pixels.
            let data: Vec<u8> = rows.iter().flat_map(|r| r.bytes().flat_map(|c| [c, 1, 2, 9]).chain([0; 8])).collect();
            let mut out = Vec::new();
            let size = Frame { data: &data, w, h, stride: w * 4 + 8, bgr: false, turn: turn as u32 }.upright(&mut out);
            assert_eq!(size, (3, 2), "transform {turn}");
            assert_eq!(out, b"abcdef".iter().flat_map(|&c| [2, 1, c, 255]).collect::<Vec<_>>(), "transform {turn}");
        }
    }

    #[test]
    fn a_format_gives_its_layout_and_size() {
        assert_eq!(pod::read_format(&words(&pod::format())), Some((pod::BGRX, 1920, 1080)));
        assert_eq!(pod::read_format(&[8, 0xf, 0x40004, 5]), None);
        assert_eq!(pod::read_format(&[]), None);
    }
}

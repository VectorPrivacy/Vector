//! Measuring only (`setprop debug.vector.ahb 1`, API 29+, Vulkan): the window draws into
//! hardware buffers of its own and hands them to SurfaceFlinger in an `ASurfaceTransaction`,
//! with each animated picture on a surface below it, through holes the drawing punches. A
//! picture's frames then show in a transaction of their own, with no render of the window.

use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::os::fd::{AsRawFd, IntoRawFd, OwnedFd};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use gpui::{MediaFrame, MediaLayer, Scene};
use gpui_wgpu::WgpuRenderer;
use gpui_wgpu::hardware_buffers::{self, Fences};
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
                on_complete: std::mem::transmute(sym(c"ASurfaceTransaction_setOnComplete")?),
                latch_time: std::mem::transmute(sym(c"ASurfaceTransactionStats_getLatchTime")?),
                release_fence: std::mem::transmute(sym(c"ASurfaceTransactionStats_getPreviousReleaseFenceFd")?),
            })
        }
    })
    .as_ref()
}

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
        let mut p = libc::pollfd { fd: fd.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one live descriptor.
        unsafe { libc::poll(&mut p, 1, 100) };
    }
}

struct Slot {
    buffer: *mut AHardwareBuffer,
    texture: gpui_wgpu::wgpu::Texture,
    released: Arc<Mutex<Option<OwnedFd>>>,
}

struct Layer {
    sc: *mut Sc,
    size: (u32, u32),
    buffers: Vec<*mut AHardwareBuffer>,
    next: usize,
    geometry: Option<(ARect, ARect)>,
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
    since: Option<Instant>,
}

pub(crate) struct Surfaces {
    api: &'static Api,
    main: *mut Sc,
    slots: Vec<Slot>,
    next: usize,
    fences: Fences,
    device: gpui_wgpu::wgpu::Device,
    window: *mut ANativeWindow,
    layers: HashMap<u64, Layer>,
    gone: Vec<Layer>,
    moved: bool,
    /// From [`picture_swap`].
    swap: bool,
    tally: Arc<Mutex<Tally>>,
}

struct Completion {
    submitted: Instant,
    main: *mut Sc,
    previous: Arc<Mutex<Option<OwnedFd>>>,
    tally: Arc<Mutex<Tally>>,
}

unsafe extern "C" fn completed(context: *mut c_void, stats: *mut Stats) {
    // SAFETY: the box handed to `setOnComplete`, called once.
    let c = unsafe { Box::from_raw(context.cast::<Completion>()) };
    let Some(api) = api() else { return };
    // SAFETY: `stats` is live for this call; the fence is ours to close.
    let (latch, fence) = unsafe { ((api.latch_time)(stats), (api.release_fence)(stats, c.main)) };
    if fence >= 0 {
        // SAFETY: a descriptor SurfaceFlinger handed over.
        *c.previous.lock().unwrap() = Some(unsafe { std::os::fd::FromRawFd::from_raw_fd(fence) });
    }
    let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: CLOCK_MONOTONIC, the clock the latch time is on.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut now) };
    if latch <= 0 {
        return;
    }
    let now_ns = now.tv_sec * 1_000_000_000 + now.tv_nsec;
    let since_submit = c.submitted.elapsed().as_nanos() as i64;
    // Latch relative to the submit: how long after it the frame reached the screen's next pass.
    let latency = since_submit - (now_ns - latch).max(0);
    let mut t = c.tally.lock().unwrap();
    t.latched += 1;
    t.latch_ns += latency;
    t.latch_max_ns = t.latch_max_ns.max(latency);
}

impl Surfaces {
    /// Whether the window draws this way: asked for, and the device and system can.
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
        let mut slots = Vec::new();
        for _ in 0..3 {
            let buffer = allocate(width, height, USAGE_GPU_COLOR_OUTPUT | USAGE_GPU_SAMPLED | USAGE_COMPOSER_OVERLAY)?;
            // SAFETY: allocated just above for GPU color output, at this size, kept with the texture.
            match unsafe { hardware_buffers::import(device, buffer.cast(), width, height, format) } {
                Ok(texture) => slots.push(Slot { buffer, texture, released: Arc::default() }),
                Err(e) => {
                    log::error!("surfaces: importing a hardware buffer failed: {e:#}");
                    // SAFETY: ours, unused.
                    unsafe { ndk_sys::AHardwareBuffer_release(buffer) };
                    return None;
                }
            }
        }
        let fences = Fences::new(device)?;
        // SAFETY: the window is the activity's live surface.
        let main = unsafe { (api.create_from_window)(window, c"gpui".as_ptr()) };
        if main.is_null() {
            return None;
        }
        // SAFETY: a transaction on our own surface.
        unsafe {
            let t = (api.txn_create)();
            (api.set_z_order)(t, main, 1);
            (api.set_transparency)(t, main, 1);
            (api.set_visibility)(t, main, 1);
            (api.txn_apply)(t);
            (api.txn_delete)(t);
        }
        log::info!("surfaces: 3 buffers of {width}x{height} {format:?} imported in {:?}", started.elapsed());
        Some(Self {
            api,
            main,
            slots,
            next: 0,
            fences,
            device: device.clone(),
            window,
            layers: HashMap::new(),
            gone: Vec::new(),
            moved: false,
            swap: picture_swap(),
            tally: Arc::default(),
        })
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        let t = &self.slots[0].texture;
        (t.width(), t.height())
    }

    /// Draws `scene` into the next buffer and shows it, with the pictures' moves since the
    /// last frame in the same transaction.
    pub(crate) fn present(&mut self, renderer: &mut WgpuRenderer, scene: &Scene) -> bool {
        let started = Instant::now();
        let slot = &self.slots[self.next];
        wait(slot.released.lock().unwrap().take());
        if !renderer.draw_into(scene, &slot.texture, gpui_wgpu::wgpu::Color::TRANSPARENT) {
            return false;
        }
        let fence = self.fences.signal(&self.device).map_or(-1, |f| f.into_raw_fd());
        let previous = self.slots[(self.next + self.slots.len() - 1) % self.slots.len()].released.clone();
        let api = self.api;
        // SAFETY: a transaction on our own surfaces; the fence's ownership passes to it.
        unsafe {
            let t = (api.txn_create)();
            (api.set_buffer)(t, self.main, slot.buffer, fence);
            if std::mem::take(&mut self.moved) {
                for layer in self.layers.values_mut() {
                    if let Some((src, dst)) = &layer.geometry {
                        (api.set_geometry)(t, layer.sc, src, dst, 0);
                        (api.set_visibility)(t, layer.sc, 1);
                    }
                }
                for layer in &self.gone {
                    (api.reparent)(t, layer.sc, std::ptr::null_mut());
                }
            }
            let completion = Box::new(Completion { submitted: Instant::now(), main: self.main, previous, tally: self.tally.clone() });
            (api.on_complete)(t, Box::into_raw(completion).cast(), completed);
            (api.txn_apply)(t);
            (api.txn_delete)(t);
        }
        for layer in self.gone.drain(..) {
            release_layer(layer);
        }
        self.next = (self.next + 1) % self.slots.len();
        let took = started.elapsed();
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
                    // SAFETY: a sibling of the main surface on the same window.
                    let sc = unsafe { (self.api.create_from_window)(self.window, c"gpui-media".as_ptr()) };
                    if sc.is_null() {
                        continue;
                    }
                    // SAFETY: our own new surface, below the main one.
                    unsafe {
                        let t = (self.api.txn_create)();
                        (self.api.set_z_order)(t, sc, 0);
                        (self.api.set_transparency)(t, sc, 2);
                        (self.api.txn_apply)(t);
                        (self.api.txn_delete)(t);
                    }
                    e.insert(Layer { sc, size, buffers: Vec::new(), next: 0, geometry: None })
                }
            };
            if layer.size != size {
                layer.size = size;
                for b in layer.buffers.drain(..) {
                    // SAFETY: ours; the surface holds its own reference to any shown.
                    unsafe { ndk_sys::AHardwareBuffer_release(b) };
                }
            }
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

    pub(crate) fn show(&mut self, id: u64, frame: MediaFrame<'_>) {
        let started = Instant::now();
        let Some(layer) = self.layers.get_mut(&id) else { return };
        let (w, h) = layer.size;
        if layer.buffers.len() < 3 {
            match allocate(w, h, USAGE_CPU_WRITE_OFTEN | USAGE_GPU_SAMPLED | USAGE_COMPOSER_OVERLAY) {
                Some(b) => layer.buffers.push(b),
                None => return,
            }
        }
        let buffer = layer.buffers[layer.next % layer.buffers.len()];
        layer.next += 1;
        let mut desc = AHardwareBuffer_Desc { width: 0, height: 0, layers: 0, format: 0, usage: 0, stride: 0, rfu0: 0, rfu1: 0 };
        let mut at: *mut c_void = std::ptr::null_mut();
        // SAFETY: our buffer, locked for CPU writes for the length of the copy.
        unsafe {
            ndk_sys::AHardwareBuffer_describe(buffer, &mut desc);
            if ndk_sys::AHardwareBuffer_lock(buffer, USAGE_CPU_WRITE_OFTEN, -1, std::ptr::null(), &mut at) != 0 || at.is_null() {
                return;
            }
            let stride = desc.stride as usize * 4;
            let dst = std::slice::from_raw_parts_mut(at.cast::<u8>(), stride * h as usize);
            frame.write_premultiplied(&[], w as usize, h as usize, dst, stride);
            if self.swap {
                for row in dst.chunks_exact_mut(stride) {
                    for px in row[..w as usize * 4].chunks_exact_mut(4) {
                        px.swap(0, 2);
                    }
                }
            }
            ndk_sys::AHardwareBuffer_unlock(buffer, std::ptr::null_mut());
            let t = (self.api.txn_create)();
            (self.api.set_buffer)(t, layer.sc, buffer, -1);
            (self.api.txn_apply)(t);
            (self.api.txn_delete)(t);
        }
        let mut t = self.tally.lock().unwrap();
        t.pictures += 1;
        t.picture += started.elapsed();
        log_tally(&mut t);
    }
}

fn release_layer(layer: Layer) {
    if let Some(api) = api() {
        // SAFETY: reparented away in the transaction just applied.
        unsafe { (api.release)(layer.sc) };
    }
    for b in layer.buffers {
        // SAFETY: ours.
        unsafe { ndk_sys::AHardwareBuffer_release(b) };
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
        "surfaces: {} frames, draw+present avg {:.2} max {:.2} ms; latch after submit avg {:.2} max {:.2} ms ({}); {} picture frames, avg {:.3} ms each",
        t.frames,
        if t.frames > 0 { ms(t.draw) / t.frames as f64 } else { 0. },
        ms(t.draw_max),
        if t.latched > 0 { t.latch_ns as f64 / 1e6 / t.latched as f64 } else { 0. },
        t.latch_max_ns as f64 / 1e6,
        t.latched,
        t.pictures,
        if t.pictures > 0 { ms(t.picture) / t.pictures as f64 } else { 0. },
    );
    *t = Tally { since: Some(Instant::now()), ..Tally::default() };
}

impl Drop for Surfaces {
    fn drop(&mut self) {
        for (_, layer) in self.layers.drain() {
            release_layer(layer);
        }
        // SAFETY: our surface; the buffers' textures go first.
        unsafe { (self.api.release)(self.main) };
        for slot in self.slots.drain(..) {
            drop(slot.texture);
            // SAFETY: ours, no texture left on it.
            unsafe { ndk_sys::AHardwareBuffer_release(slot.buffer) };
        }
    }
}


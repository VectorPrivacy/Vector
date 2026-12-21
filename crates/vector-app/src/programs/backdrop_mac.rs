//! The program overlay's background blur on macOS, drawn on the graphics card. While the overlay
//! is open, ScreenCaptureKit hands over the game window already shrunk by the window server;
//! Metal Performance Shaders blur each new frame straight from the frame's IOSurface into a
//! `CAMetalLayer`, in a click-through panel kept just under the overlay's, and the compositor
//! scales that small picture up. Nothing is read back to the CPU, an unchanged game costs
//! nothing, and the panel is a window of ours, so no capture of the game ever sees it.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};
use objc2_core_foundation::CFRetained;
use objc2_core_video::{CVPixelBuffer, CVPixelBufferGetHeight, CVPixelBufferGetWidth};
use objc2_foundation::{NSRect, NSSize};

use super::capture_mac::{self, Area, Capture};

// The frameworks the raw messages below go to.
#[link(name = "MetalPerformanceShaders", kind = "framework")]
#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {}

#[link(name = "CoreVideo", kind = "framework")]
unsafe extern "C" {
    fn CVPixelBufferGetIOSurface(buffer: *const CVPixelBuffer) -> *mut c_void;
}

/// The fade in and out, as the page blur eases in the browser overlay.
const FADE_IN: f64 = 0.24;
const FADE_OUT: f64 = 0.14;
/// How often the game's picture is taken while the overlay is up.
const FPS: u32 = 15;
/// How much of the game's size the blur works at, by strength: the stronger the blur, the
/// fewer pixels it has to smooth, and the window server shrinks the picture before it arrives.
const RATIOS: [f64; 3] = [0.5, 0.25, 0.125];
/// `MTLPixelFormatBGRA8Unorm`.
const BGRA8: usize = 80;

fn tier_of(px: u8) -> u8 {
    match px {
        0..=6 => 0,
        7..=20 => 1,
        _ => 2,
    }
}

/// The blur's sigma in the shrunk picture's pixels: `px` is in the game's points.
fn sigma(px: u8, tier: u8) -> f32 {
    (f64::from(px) * RATIOS[tier as usize]).max(0.6) as f32
}

/// What is being captured: the window, the part of it, and the size tier.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Target {
    id: u32,
    top: f64,
    w: f64,
    h: f64,
    tier: u8,
}

impl Target {
    fn area(&self) -> Area {
        Area { top: self.top, w: self.w, h: self.h }
    }

    fn size(&self) -> (usize, usize) {
        let r = RATIOS[self.tier as usize];
        (((self.w * r).round() as usize).max(16), ((self.h * r).round() as usize).max(16))
    }
}

/// The graphics card's side: a layer drawn into, and the last frame to draw again from when the
/// strength moves while the game stands still.
struct Gpu {
    device: Retained<AnyObject>,
    queue: Retained<AnyObject>,
    layer: Retained<AnyObject>,
    kernel: Option<(f32, Retained<AnyObject>)>,
    last: Option<CFRetained<CVPixelBuffer>>,
    size: (usize, usize),
}

// SAFETY: Metal's device, queue and layer are used from any thread; the rest is plain data.
unsafe impl Send for Gpu {}

impl Gpu {
    fn new() -> Option<Gpu> {
        let device = objc2_metal::MTLCreateSystemDefaultDevice()?;
        // SAFETY: a protocol object is an object; messages below are Metal's and QuartzCore's own.
        unsafe {
            let device: Retained<AnyObject> = Retained::cast_unchecked(device);
            let queue: Option<Retained<AnyObject>> = msg_send![&*device, newCommandQueue];
            let layer: Retained<AnyObject> = msg_send![class!(CAMetalLayer), new];
            let _: () = msg_send![&*layer, setDevice: &*device];
            let _: () = msg_send![&*layer, setPixelFormat: BGRA8];
            // The blur is written into the drawable by a compute kernel.
            let _: () = msg_send![&*layer, setFramebufferOnly: Bool::NO];
            let _: () = msg_send![&*layer, setOpaque: Bool::NO];
            Some(Gpu { device, queue: queue?, layer, kernel: None, last: None, size: (0, 0) })
        }
    }

    /// Blurs the last frame by `sigma` into the layer.
    fn render(&mut self, sigma: f32) {
        let Some(pb) = self.last.clone() else { return };
        let (w, h) = (CVPixelBufferGetWidth(&pb), CVPixelBufferGetHeight(&pb));
        // SAFETY: the buffer is retained by `last`; the messages are Metal's and MPS's own, on
        // objects this thread holds.
        objc2::rc::autoreleasepool(|_| unsafe {
            let surface = CVPixelBufferGetIOSurface(&*pb);
            if surface.is_null() || w == 0 || h == 0 {
                log::warn!("overlay backdrop: frame without a surface ({w}x{h})");
                return;
            }
            let desc: *mut AnyObject = msg_send![class!(MTLTextureDescriptor), texture2DDescriptorWithPixelFormat: BGRA8, width: w, height: h, mipmapped: Bool::NO];
            let src: Option<Retained<AnyObject>> = msg_send![&*self.device, newTextureWithDescriptor: desc, iosurface: surface, plane: 0usize];
            let Some(src) = src else {
                log::warn!("overlay backdrop: no texture from the frame's surface");
                return;
            };
            if self.size != (w, h) {
                self.size = (w, h);
                let _: () = msg_send![&*self.layer, setDrawableSize: NSSize::new(w as f64, h as f64)];
            }
            let drawable: Option<Retained<AnyObject>> = msg_send![&*self.layer, nextDrawable];
            let Some(drawable) = drawable else {
                log::warn!("overlay backdrop: no drawable");
                return;
            };
            let target: Retained<AnyObject> = msg_send![&*drawable, texture];
            if self.kernel.as_ref().is_none_or(|(s, _)| (*s - sigma).abs() > 0.01) {
                let alloc: objc2::rc::Allocated<AnyObject> = msg_send![class!(MPSImageGaussianBlur), alloc];
                let kernel: Option<Retained<AnyObject>> = msg_send![alloc, initWithDevice: &*self.device, sigma: sigma];
                let Some(kernel) = kernel else { return };
                // MPSImageEdgeModeClamp: the picture's rim blurs against itself, not against black.
                let _: () = msg_send![&*kernel, setEdgeMode: 1usize];
                self.kernel = Some((sigma, kernel));
            }
            let Some((_, kernel)) = self.kernel.as_ref() else { return };
            let cb: Retained<AnyObject> = msg_send![&*self.queue, commandBuffer];
            let _: () = msg_send![&**kernel, encodeToCommandBuffer: &*cb, sourceTexture: &*src, destinationTexture: &*target];
            let _: () = msg_send![&*cb, presentDrawable: &*drawable];
            let _: () = msg_send![&*cb, commit];
        });
    }
}

/// Where a backdrop's capture stands: started on a thread of its own, as ScreenCaptureKit's
/// first answer can take a while.
struct Slot {
    stop: bool,
    generation: u64,
    capture: Option<(Capture, Target)>,
    target: Target,
}

struct Shared {
    px: AtomicU8,
    /// The overlay panel's blur layer window, for the fade.
    panel: usize,
    layer: usize,
    alive: AtomicBool,
    shown: AtomicBool,
    gpu: Mutex<Option<Gpu>>,
    generation: AtomicU64,
}

impl Shared {
    fn tier(&self) -> u8 {
        tier_of(self.px.load(Ordering::Relaxed))
    }

    /// A new frame from the window server, on its queue.
    fn frame(self: &Arc<Self>, pb: CFRetained<CVPixelBuffer>) {
        if !self.alive.load(Ordering::Acquire) {
            return;
        }
        let px = self.px.load(Ordering::Relaxed);
        {
            let mut gpu = self.gpu.lock().unwrap_or_else(|e| e.into_inner());
            let Some(g) = gpu.as_mut() else { return };
            g.last = Some(pb);
            g.render(sigma(px, tier_of(px)));
        }
        // The layer is empty until its first picture: the fade waits for it.
        if !self.shown.swap(true, Ordering::AcqRel) {
            log::info!("overlay backdrop first frame");
            let me = self.clone();
            super::mac::on_ui_from_any(move |_| {
                if me.alive.load(Ordering::Acquire) && me.px.load(Ordering::Relaxed) > 0 {
                    fade(me.layer, 1., FADE_IN);
                }
            });
        }
    }

    /// Draws the last frame again at the current strength.
    fn redraw(&self) {
        let px = self.px.load(Ordering::Relaxed);
        if let Ok(mut gpu) = self.gpu.lock()
            && let Some(g) = gpu.as_mut()
        {
            g.render(sigma(px, tier_of(px)));
        }
    }
}

/// A running blur for one overlay; dropping it takes the panel away at once.
pub struct Backdrop {
    shared: Arc<Shared>,
    slot: Arc<Mutex<Slot>>,
    /// Whether the panel has been placed under the overlay since it last hid.
    placed: Cell<Option<NSRectKey>>,
}

/// A panel frame, to tell when it moved.
#[derive(Clone, Copy, PartialEq)]
struct NSRectKey([f64; 4]);

impl Backdrop {
    /// The blur over `window` of the game, under `overlay`'s panel, at `px`.
    fn new(overlay: usize, target: Target, px: u8) -> Option<Backdrop> {
        let gpu = Gpu::new()?;
        // SAFETY: the overlay's own panel, on the main thread; the layer is held by the view.
        let panel = unsafe { make_panel(overlay as *mut AnyObject, &gpu.layer) };
        let shared = Arc::new(Shared {
            px: AtomicU8::new(px),
            panel,
            layer: Retained::as_ptr(&gpu.layer) as usize,
            alive: AtomicBool::new(true),
            shown: AtomicBool::new(false),
            gpu: Mutex::new(Some(gpu)),
            generation: AtomicU64::new(0),
        });
        let slot = Arc::new(Mutex::new(Slot { stop: false, generation: 0, capture: None, target }));
        let b = Backdrop { shared, slot, placed: Cell::new(None) };
        b.launch(target);
        Some(b)
    }

    /// Starts a capture of `target`; whatever ran before is dropped by the caller.
    fn launch(&self, target: Target) {
        let generation = self.shared.generation.fetch_add(1, Ordering::AcqRel) + 1;
        if let Ok(mut s) = self.slot.lock() {
            s.generation = generation;
        }
        let (shared, slot) = (self.shared.clone(), self.slot.clone());
        let started = std::thread::Builder::new().name("overlay-backdrop".into()).spawn(move || {
            let each = {
                let shared = shared.clone();
                move |pb| shared.frame(pb)
            };
            match capture_mac::tap(target.id, target.area(), target.size(), FPS, each) {
                Ok(c) => {
                    log::info!("overlay backdrop capture running: window {} at {:?}", target.id, target.size());
                    let Ok(mut s) = slot.lock() else { return };
                    if s.stop || s.generation != generation {
                        return;
                    }
                    // The window moved or the blur changed tier while the stream was starting.
                    if s.target != target {
                        c.retarget(s.target.area(), s.target.size());
                    }
                    let now = s.target;
                    s.capture = Some((c, now));
                }
                Err(e) => log::warn!("overlay backdrop capture failed: {e}"),
            }
        });
        if let Err(e) = started {
            log::warn!("overlay backdrop thread failed: {e}");
        }
    }

    /// Follows the game's window and the overlay's panel.
    fn follow(&self, overlay: usize, target: Option<Target>) {
        if let Some(t) = target {
            let restart = {
                let Ok(mut s) = self.slot.lock() else { return };
                if s.target == t {
                    false
                } else {
                    let same_window = s.target.id == t.id;
                    s.target = t;
                    if same_window {
                        if let Some((c, at)) = s.capture.as_mut()
                            && *at != t
                        {
                            c.retarget(t.area(), t.size());
                            *at = t;
                        }
                        false
                    } else {
                        s.capture = None;
                        true
                    }
                }
            };
            if restart {
                self.launch(t);
            }
        }
        // SAFETY: the overlay's panel and ours, on the main thread.
        unsafe {
            let o = overlay as *mut AnyObject;
            let p = self.shared.panel as *mut AnyObject;
            let visible: Bool = msg_send![o, isVisible];
            if !visible.as_bool() {
                if self.placed.take().is_some() {
                    let _: () = msg_send![p, orderOut: std::ptr::null::<AnyObject>()];
                }
                return;
            }
            let frame: NSRect = msg_send![o, frame];
            let key = NSRectKey([frame.origin.x, frame.origin.y, frame.size.width, frame.size.height]);
            if self.placed.get() != Some(key) {
                let _: () = msg_send![p, setFrame: frame, display: Bool::NO];
                let number: isize = msg_send![o, windowNumber];
                // NSWindowBelow: just under the overlay, over the game.
                let _: () = msg_send![p, orderWindow: -1isize, relativeTo: number];
                self.placed.set(Some(key));
            }
        }
    }

    /// Sets the strength: 0 fades the panel out.
    fn level(&self, px: u8, instant: bool) {
        let before = self.shared.px.swap(px, Ordering::AcqRel);
        if px == 0 {
            fade(self.shared.layer, 0., if instant { 0. } else { FADE_OUT });
            return;
        }
        let tier = tier_of(px);
        if tier != tier_of(before) {
            if let Ok(mut s) = self.slot.lock() {
                let t = Target { tier, ..s.target };
                s.target = t;
                if let Some((c, at)) = s.capture.as_mut() {
                    c.retarget(t.area(), t.size());
                    *at = t;
                }
            }
        }
        self.shared.redraw();
        if self.shared.shown.load(Ordering::Acquire) {
            fade(self.shared.layer, 1., if before == 0 { FADE_IN } else { 0.05 });
        }
    }
}

impl Drop for Backdrop {
    fn drop(&mut self) {
        self.shared.alive.store(false, Ordering::Release);
        if let Ok(mut s) = self.slot.lock() {
            s.stop = true;
            s.capture = None;
        }
        if let Ok(mut g) = self.shared.gpu.lock() {
            *g = None;
        }
        // SAFETY: our own panel, made in `make_panel` and owned here.
        unsafe {
            let p = self.shared.panel as *mut AnyObject;
            let _: () = msg_send![p, orderOut: std::ptr::null::<AnyObject>()];
            let _: () = msg_send![p, close];
            let _: () = msg_send![p, release];
        }
    }
}

/// The blur's panel: borderless, click-through, never key, on every Space the overlay is, left
/// out of screen sharing, and transparent until its first picture.
///
/// # Safety
/// `overlay` is a live `NSWindow`; the main thread.
unsafe fn make_panel(overlay: *mut AnyObject, layer: &AnyObject) -> usize {
    // SAFETY: the caller's contract; AppKit calls on windows and views made here.
    unsafe {
        let frame: NSRect = msg_send![overlay, frame];
        let alloc: *mut AnyObject = msg_send![class!(NSPanel), alloc];
        // Borderless and non-activating; buffered backing.
        let p: *mut AnyObject = msg_send![alloc, initWithContentRect: frame, styleMask: 1usize << 7, backing: 2usize, defer: Bool::NO];
        let clear: *mut AnyObject = msg_send![class!(NSColor), clearColor];
        let _: () = msg_send![p, setBackgroundColor: clear];
        let _: () = msg_send![p, setOpaque: Bool::NO];
        let _: () = msg_send![p, setHasShadow: Bool::NO];
        let _: () = msg_send![p, setIgnoresMouseEvents: Bool::YES];
        let _: () = msg_send![p, setHidesOnDeactivate: Bool::NO];
        let _: () = msg_send![p, setReleasedWhenClosed: Bool::NO];
        // NSWindowSharingNone: no screen capture or share carries it.
        // VECTOR_BACKDROP_SEEN leaves the panel in screenshots, to check its look.
        if std::env::var_os("VECTOR_BACKDROP_SEEN").is_none() {
            let _: () = msg_send![p, setSharingType: 0usize];
        }
        let level: isize = msg_send![overlay, level];
        let _: () = msg_send![p, setLevel: level];
        let behavior: usize = msg_send![overlay, collectionBehavior];
        let _: () = msg_send![p, setCollectionBehavior: behavior];
        let view: *mut AnyObject = msg_send![class!(NSView), new];
        // A layer-hosting view: the layer is set before the view is told to want one.
        let _: () = msg_send![layer, setOpacity: 0f32];
        let _: () = msg_send![view, setLayer: layer];
        let _: () = msg_send![view, setWantsLayer: Bool::YES];
        // A layer-hosting view leaves its layer's geometry to us.
        let bounds = NSRect::new(objc2_foundation::NSPoint::new(0., 0.), frame.size);
        let _: () = msg_send![layer, setFrame: bounds];
        let _: () = msg_send![layer, setAutoresizingMask: 18usize];
        let _: () = msg_send![p, setContentView: view];
        let _: () = msg_send![view, release];
        p as usize
    }
}

/// Eases the blur layer's opacity to `to` over `secs`.
fn fade(layer: usize, to: f32, secs: f64) {
    // SAFETY: the layer lives as long as its panel's view; Core Animation's transaction is
    // thread-safe and the layer is only touched while the backdrop is alive.
    unsafe {
        let l = layer as *mut AnyObject;
        let _: () = msg_send![class!(CATransaction), begin];
        let _: () = msg_send![class!(CATransaction), setAnimationDuration: secs];
        let _: () = msg_send![l, setOpacity: to];
        let _: () = msg_send![class!(CATransaction), commit];
    }
}

thread_local! {
    static LIVE: RefCell<HashMap<String, Rc<Backdrop>>> = RefCell::new(HashMap::new());
}

fn target_of(label: &str, tier: u8) -> Option<Target> {
    let (id, area) = super::mac::window_of(label)?;
    Some(Target { id, top: area.top, w: area.w, h: area.h, tier })
}

/// Blurs program `label`'s game by `px` under its overlay (0 clears it).
pub fn set(label: &str, px: u8, instant: bool) {
    let have = LIVE.with(|l| l.borrow().get(label).cloned());
    if px == 0 {
        let Some(b) = have else { return };
        b.level(0, instant);
        // Gone once the fade has run, unless the blur came back meanwhile.
        let label = label.to_string();
        let _ = std::thread::Builder::new().name("overlay-backdrop-end".into()).spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            super::mac::on_ui_from_any(move |_| {
                LIVE.with(|l| {
                    let mut l = l.borrow_mut();
                    if l.get(&label).is_some_and(|b| b.shared.px.load(Ordering::Relaxed) == 0) {
                        l.remove(&label);
                    }
                });
            });
        });
        return;
    }
    let b = match have {
        Some(b) => b,
        None => {
            let Some(overlay) = super::mac::overlay_panel(label) else { return };
            let Some(target) = target_of(label, tier_of(px)) else { return };
            let Some(b) = Backdrop::new(overlay, target, px) else {
                log::warn!("overlay backdrop: no graphics device");
                return;
            };
            let b = Rc::new(b);
            LIVE.with(|l| l.borrow_mut().insert(label.to_string(), b.clone()));
            b.follow(overlay, None);
            return;
        }
    };
    b.level(px, instant);
}

/// The overlay moved, showed or hid, or the game's window changed: the blur follows.
pub fn follow(label: &str, overlay: usize) {
    let Some(b) = LIVE.with(|l| l.borrow().get(label).cloned()) else { return };
    let tier = b.shared.tier();
    b.follow(overlay, target_of(label, tier));
}

/// The game ended or its overlay closed.
pub fn stop(label: &str) {
    LIVE.with(|l| l.borrow_mut().remove(label));
}

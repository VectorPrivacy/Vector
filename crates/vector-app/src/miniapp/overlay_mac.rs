//! The game overlay in a macOS Mini App window. The page sits below the window's own drawing, a
//! native view showing through a hole, so the overlay is ordinary GPUI painted over it: it moves,
//! resizes and presents with the game in the same frame, and the page can't see or reach it.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::path::PathBuf;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use block2::RcBlock;
use futures::channel::oneshot;
use gpui::{App, AppContext, Window};
use objc2::encode::{Encoding, RefEncode};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::capture::replay::{Replay, Spec};
use crate::overlay::{Game, Host};

/// The page's view in its window.
pub const PAGE_VIEW: u32 = 2;

/// `NSEventMaskKeyDown`.
const KEY_DOWN: u64 = 1 << 10;

struct Page {
    /// Its `NSWindow`, to match a key's window by.
    window: usize,
    web: Retained<AnyObject>,
    /// The blur radius last asked of its view, in points.
    blur: f64,
    /// A field in its open overlay has the keyboard.
    typing: bool,
    /// Its overlay is up: the keyboard is the overlay's.
    open: bool,
}

thread_local! {
    static PAGES: RefCell<HashMap<String, Page>> = RefCell::new(HashMap::new());
    /// The shortcuts taken before the page, in [`crate::overlay::keys`]'s order: code and modifiers.
    static KEYS: RefCell<Vec<(String, u8)>> = const { RefCell::new(Vec::new()) };
    static MONITOR: Cell<bool> = const { Cell::new(false) };
    /// Games with an overlay: only theirs take shortcuts.
    static ARMED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
    static REPLAYS: RefCell<HashMap<String, (Arc<Replay>, gpui::Task<()>)>> = RefCell::new(HashMap::new());
}

const SHIFT: u8 = 1;
const CTRL: u8 = 2;
const ALT: u8 = 4;
const CMD: u8 = 8;

/// Puts an overlay in each open game's window and takes it out of the rest: whether any is up.
pub fn sync(games: Vec<Game>, cx: &mut App) -> bool {
    super::host::overlays(games, cx)
}

/// A shortcut changed.
pub fn rebind() {
    KEYS.with(|k| *k.borrow_mut() = keys());
}

fn keys() -> Vec<(String, u8)> {
    crate::overlay::keys()
        .iter()
        .map(|(_, h)| {
            let mods = (if h.shift { SHIFT } else { 0 }) | (if h.ctrl { CTRL } else { 0 }) | (if h.alt { ALT } else { 0 }) | (if h.cmd { CMD } else { 0 });
            (h.code.clone(), mods)
        })
        .collect()
}

/// Takes `view`'s page under `window`'s drawing, where the overlay can paint over it.
pub fn attach(label: &str, view: &wry::WebView, window: &mut Window) {
    use wry::WebViewExtMacOS;
    let wk = view.webview();
    let ptr = Retained::as_ptr(&wk) as *mut AnyObject;
    window.attach_native_view(PAGE_VIEW, ptr.cast::<c_void>());
    window.set_native_wheel(true);
    // SAFETY: a live WKWebView on the main thread, retained here for the page's life.
    let Some(web) = (unsafe { Retained::retain(ptr) }) else { return };
    let ns_window: *mut AnyObject = unsafe { msg_send![&*web, window] };
    // Attaching took the keyboard to the window's own view: the game has it until the overlay opens.
    unsafe {
        if !ns_window.is_null() {
            let _: Bool = msg_send![ns_window, makeFirstResponder: &*web];
        }
    }
    // Element fullscreen moves the page into WebKit's own window, beyond the overlay and its keys.
    unsafe {
        let config: *mut AnyObject = msg_send![&*web, configuration];
        let prefs: *mut AnyObject = if config.is_null() { std::ptr::null_mut() } else { msg_send![config, preferences] };
        if !prefs.is_null() {
            let modern: Bool = msg_send![prefs, respondsToSelector: objc2::sel!(setElementFullscreenEnabled:)];
            if modern.as_bool() {
                let _: () = msg_send![prefs, setElementFullscreenEnabled: Bool::NO];
            }
            let no: *mut AnyObject = msg_send![class!(NSNumber), numberWithBool: Bool::NO];
            let key = objc2_foundation::NSString::from_str("fullScreenEnabled"); // i18n-exempt: WebKit preference key
            let _: () = msg_send![prefs, setValue: no, forKey: &*key];
        }
    }
    PAGES.with(|p| p.borrow_mut().insert(label.to_string(), Page { window: ns_window as usize, web, blur: 0., typing: false, open: false }));
    watch_keys();
    window.refresh();
}

/// Game `label`'s page takes the keyboard back, unless it holds it already.
pub fn give_keys(label: &str) {
    PAGES.with(|p| {
        let p = p.borrow();
        let Some(page) = p.get(label) else { return };
        // SAFETY: on the main thread; the page's view lives in its window.
        unsafe {
            let w = page.window as *mut AnyObject;
            let held: *mut AnyObject = msg_send![w, firstResponder];
            let is_view: Bool = if held.is_null() { Bool::NO } else { msg_send![held, isKindOfClass: class!(NSView)] };
            let inside: Bool = if is_view.as_bool() { msg_send![held, isDescendantOf: &*page.web] } else { Bool::NO };
            if !inside.as_bool() {
                let _: Bool = msg_send![w, makeFirstResponder: &*page.web];
            }
        }
    });
}

/// Blurs the page's view in the window's compositor rather than in the page, so WebKit's
/// snapshots, which screenshots and Instant Replay read, stay sharp.
fn blur(web: &AnyObject, label: &str, from: f64, to: f64, instant: bool) {
    use objc2::runtime::AnyClass;
    use objc2_foundation::NSString;
    let (Some(filters), Some(animation), Some(tx), Some(timing)) = (
        AnyClass::get(c"CIFilter"), // i18n-exempt: class name
        AnyClass::get(c"CABasicAnimation"), // i18n-exempt: class name
        AnyClass::get(c"CATransaction"), // i18n-exempt: class name
        AnyClass::get(c"CAMediaTimingFunction"), // i18n-exempt: class name
    ) else {
        return;
    };
    // i18n-exempt: Core Image and Core Animation names
    let (gaussian, named, radius, path) = (
        NSString::from_str("CIGaussianBlur"),
        NSString::from_str("blur"),
        NSString::from_str("inputRadius"),
        NSString::from_str("filters.blur.inputRadius"),
    );
    // SAFETY: on the main thread, with the page's live view.
    unsafe {
        let _: () = msg_send![web, setWantsLayer: Bool::YES];
        let _: () = msg_send![web, setLayerUsesCoreImageFilters: Bool::YES];
        let layer: *mut AnyObject = msg_send![web, layer];
        if layer.is_null() {
            return;
        }
        let _: () = msg_send![tx, begin];
        let _: () = msg_send![tx, setDisableActions: Bool::YES];
        let shown = if to > 0. || !instant {
            let f: *mut AnyObject = msg_send![filters, filterWithName: &*gaussian];
            if !f.is_null() {
                let _: () = msg_send![f, setDefaults];
                let _: () = msg_send![f, setName: &*named];
                let r: *mut AnyObject = msg_send![class!(NSNumber), numberWithDouble: to];
                let _: () = msg_send![f, setValue: r, forKey: &*radius];
            }
            f
        } else {
            std::ptr::null_mut()
        };
        let list: *mut AnyObject = if shown.is_null() {
            msg_send![class!(NSArray), array]
        } else {
            msg_send![class!(NSArray), arrayWithObject: shown]
        };
        let _: () = msg_send![web, setContentFilters: list];
        if !instant && !shown.is_null() {
            let a: *mut AnyObject = msg_send![animation, animationWithKeyPath: &*path];
            let (start, end): (*mut AnyObject, *mut AnyObject) =
                (msg_send![class!(NSNumber), numberWithDouble: from], msg_send![class!(NSNumber), numberWithDouble: to]);
            let _: () = msg_send![a, setFromValue: start];
            let _: () = msg_send![a, setToValue: end];
            let _: () = msg_send![a, setDuration: if to > from { 0.24f64 } else { 0.14f64 }];
            // i18n-exempt: Core Animation timing names
            let curve = NSString::from_str(if to > from { "easeOut" } else { "easeIn" });
            let t: *mut AnyObject = msg_send![timing, functionWithName: &*curve];
            let _: () = msg_send![a, setTimingFunction: t];
            if to == 0. {
                // A cleared blur leaves no filter behind once it has eased out: it costs a pass.
                let label = label.to_string();
                let done = RcBlock::new(move || {
                    PAGES.with(|p| {
                        let p = p.borrow();
                        let Some(page) = p.get(&label).filter(|pg| pg.blur == 0.) else { return };
                        let none: *mut AnyObject = msg_send![class!(NSArray), array];
                        let _: () = msg_send![&*page.web, setContentFilters: none];
                    });
                });
                let _: () = msg_send![tx, setCompletionBlock: &*done];
            }
            let _: () = msg_send![layer, addAnimation: a, forKey: &*named];
        }
        let _: () = msg_send![tx, commit];
    }
}

/// The page's window closed.
/// Whether game `label` has an overlay, so its shortcuts are taken before the page.
pub fn arm(label: &str, on: bool) {
    ARMED.with(|a| {
        let mut a = a.borrow_mut();
        if on { a.insert(label.to_string()) } else { a.remove(label) }
    });
}

pub fn forget(label: &str) {
    arm(label, false);
    crate::overlay::front::set(label, false);
    PAGES.with(|p| p.borrow_mut().remove(label));
    REPLAYS.with(|r| r.borrow_mut().remove(label));
    crate::capture::hear(label, None);
    crate::capture::stop(label);
}

/// The shortcuts, caught before the page's window dispatches them: the page never sees them.
fn watch_keys() {
    if MONITOR.replace(true) {
        return;
    }
    rebind();
    let block = RcBlock::new(|event: NonNull<AnyObject>| -> *mut AnyObject {
        let ev = event.as_ptr();
        match unsafe { shortcut(ev) } {
            Some((label, which, repeat)) => {
                if !repeat {
                    super::host::overlay_key(label, which);
                }
                std::ptr::null_mut()
            }
            None => {
                // With the overlay shut, the game's keys are the game's, whoever took the keyboard since.
                if let Some(label) = unsafe { closed_page(ev) } {
                    give_keys(&label);
                }
                ev
            }
        }
    });
    // SAFETY: on the main thread; AppKit copies the block and keeps the monitor for the process.
    let monitor: *mut AnyObject = unsafe { msg_send![class!(NSEvent), addLocalMonitorForEventsMatchingMask: KEY_DOWN, handler: &*block] };
    let _ = monitor;
}

/// The game whose window `ev` is for, while its overlay is shut.
///
/// # Safety
/// `ev` is a live `NSEvent`.
unsafe fn closed_page(ev: *mut AnyObject) -> Option<String> {
    let window: *mut AnyObject = unsafe { msg_send![ev, window] };
    if window.is_null() {
        return None;
    }
    PAGES.with(|p| p.borrow().iter().find(|(_, pg)| pg.window == window as usize && !pg.open).map(|(l, _)| l.clone()))
}

/// The game and shortcut a key down is for, and whether it is a repeat.
///
/// # Safety
/// `ev` is a live `NSEvent`.
unsafe fn shortcut(ev: *mut AnyObject) -> Option<(String, usize, bool)> {
    let window: *mut AnyObject = unsafe { msg_send![ev, window] };
    if window.is_null() {
        return None;
    }
    let (label, typing) = PAGES.with(|p| p.borrow().iter().find(|(_, pg)| pg.window == window as usize).map(|(l, pg)| (l.clone(), pg.typing)))?;
    if !ARMED.with(|a| a.borrow().contains(&label)) {
        return None;
    }
    let code: u16 = unsafe { msg_send![ev, keyCode] };
    let code = crate::overlay::keys::mac_code(code)?;
    let flags: usize = unsafe { msg_send![ev, modifierFlags] };
    let mods = (if flags & (1 << 17) != 0 { SHIFT } else { 0 })
        | (if flags & (1 << 18) != 0 { CTRL } else { 0 })
        | (if flags & (1 << 19) != 0 { ALT } else { 0 })
        | (if flags & (1 << 20) != 0 { CMD } else { 0 });
    let which = KEYS.with(|k| k.borrow().iter().position(|(c, m)| c == code && *m == mods))?;
    // Option+letter types a character: in an overlay field it stays text. The summon key, first, still closes.
    if typing && which > 0 {
        return None;
    }
    let repeat: Bool = unsafe { msg_send![ev, isARepeat] };
    Some((label, which, repeat.as_bool()))
}

pub struct MacHost {
    pub label: String,
}

impl Host for MacHost {
    fn quit(&self, _: &mut App) {
        super::close(&self.label);
    }

    fn backdrop(&self, px: u8, instant: bool) {
        let to = f64::from(px);
        let Some((web, from)) = PAGES.with(|p| {
            let mut p = p.borrow_mut();
            let page = p.get_mut(&self.label)?;
            let from = std::mem::replace(&mut page.blur, to);
            Some((page.web.clone(), from))
        }) else {
            return;
        };
        if from != to {
            blur(&web, &self.label, from, to, instant);
        }
    }

    fn captures_backdrop(&self) -> bool {
        false
    }

    fn typing(&self, on: bool) {
        PAGES.with(|p| {
            if let Some(page) = p.borrow_mut().get_mut(&self.label) {
                page.typing = on;
            }
        });
    }

    fn opened(&self, open: bool, window: &mut Window, _cx: &mut App) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let own = match window.window_handle().map(|h| h.as_raw()) {
            Ok(RawWindowHandle::AppKit(h)) => h.ns_view.as_ptr().cast::<AnyObject>(),
            _ => return,
        };
        PAGES.with(|p| {
            let mut p = p.borrow_mut();
            let Some(page) = p.get_mut(&self.label) else { return };
            page.open = open;
            // SAFETY: on the main thread; both views live in this window.
            unsafe {
                let w = page.window as *mut AnyObject;
                if open {
                    let _: Bool = msg_send![w, makeFirstResponder: own];
                } else {
                    let _: Bool = msg_send![w, makeFirstResponder: &*page.web];
                }
            }
        });
        // The cursor is the overlay's while it is up; the game has its lock back after.
        let js = if open { [crate::overlay::PAGE_PAUSE_JS, crate::overlay::PADS_HOLD_JS] } else { [crate::overlay::PAGE_RESUME_JS, crate::overlay::PADS_FREE_JS] }.join(";");
        super::host::eval(&self.label, js.into());
    }

    fn screenshot(&self, game: &str, done: Box<dyn FnOnce(Option<PathBuf>)>, cx: &mut App) {
        let path = crate::capture::shot_path(game);
        let Some(web) = PAGES.with(|p| p.borrow().get(&self.label).map(|pg| pg.web.clone())) else { return done(None) };
        let (tx, rx) = oneshot::channel();
        snapshot(&web, None, move |img| {
            let _ = tx.send(img);
        });
        cx.spawn(async move |cx| {
            let img = rx.await.ok().flatten();
            let ok = match img {
                Some(img) => {
                    let to = path.clone();
                    cx.background_spawn(async move {
                        let (bgra, w, h) = img.bgra()?;
                        crate::capture::write_png_bgra(&to, &bgra, w, h, w * 4).ok()
                    })
                    .await
                    .is_some()
                }
                None => false,
            };
            done(ok.then_some(path));
        })
        .detach();
    }
}

/// Starts, retunes or (with `None`) stops game `label`'s instant replay.
pub fn replay(label: &str, spec: Option<Spec>) {
    let label = label.to_string();
    super::host::on_app(move |cx| {
        let had = REPLAYS.with(|r| r.borrow_mut().remove(&label));
        super::host::eval(&label, crate::capture::tap_js(spec.is_some()));
        let Some(spec) = spec else {
            crate::capture::hear(&label, None);
            return;
        };
        let fps = spec.fps.clamp(1, 60);
        let replay = match had {
            Some((r, _)) => {
                r.set_spec(spec);
                r
            }
            None => Replay::new(spec),
        };
        let task = cx.spawn({
            let (label, r) = (label.clone(), replay.clone());
            async move |cx| tick(label, r, fps, cx).await
        });
        crate::capture::hear(&label, Some(&replay));
        REPLAYS.with(|r| r.borrow_mut().insert(label, (replay, task)));
    });
}

/// The page's pictures into the replay, `fps` a second, one in flight at a time.
async fn tick(label: String, r: Arc<Replay>, fps: u32, cx: &mut gpui::AsyncApp) {
    let every = Duration::from_micros(1_000_000 / u64::from(fps));
    let busy = Rc::new(Cell::new(false));
    loop {
        cx.background_executor().timer(every).await;
        if busy.get() || !r.wants() {
            continue;
        }
        let Some(web) = PAGES.with(|p| p.borrow().get(&label).map(|pg| pg.web.clone())) else { return };
        let (max_w, max_h) = r.spec().max;
        busy.set(true);
        let (tx, rx) = oneshot::channel();
        // Fit both sides: a tall window sized by width alone comes out several times the pixels kept.
        let (scale, size): (f64, NSRect) = unsafe {
            let w: *mut AnyObject = msg_send![&*web, window];
            (if w.is_null() { 1. } else { msg_send![w, backingScaleFactor] }, msg_send![&*web, bounds])
        };
        let (pw, ph) = (size.size.width.max(1.) * scale.max(1.), size.size.height.max(1.) * scale.max(1.));
        let fit = (f64::from(max_w) / pw).min(f64::from(max_h) / ph).min(1.);
        snapshot(&web, Some(size.size.width.max(1.) * fit), move |img| {
            let _ = tx.send(img);
        });
        let img = rx.await.ok().flatten();
        busy.set(false);
        if let Some(img) = img {
            let r = r.clone();
            cx.background_spawn(async move {
                if let Some((bgra, w, h)) = img.bgra() {
                    r.push_bgra(bgra, w, h, w * 4);
                }
            })
            .detach();
        }
    }
}

/// Writes game `label`'s replay to `path`: its length in seconds.
pub fn save_clip(label: &str, path: &std::path::Path) -> oneshot::Receiver<Result<u32, String>> {
    let (tx, rx) = oneshot::channel();
    let r = REPLAYS.with(|r| r.borrow().get(label).map(|(r, _)| r.clone()));
    let path = path.to_path_buf();
    match r {
        Some(r) => {
            std::thread::spawn(move || {
                let _ = tx.send(r.save(&path));
            });
        }
        None => {
            let _ = tx.send(Err("instant replay is off".into())); // i18n-exempt: log only
        }
    }
    rx
}

/// An opaque `CGImage`.
#[repr(C)]
struct CgImageRef {
    _p: [u8; 0],
}

unsafe impl RefEncode for CgImageRef {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("CGImage", &[])); // i18n-exempt: type encoding
}

/// A retained `CGImage`: immutable, so it may be read on any thread.
struct CgImage(NonNull<CgImageRef>);

// SAFETY: CGImage is immutable and its retain count is atomic.
unsafe impl Send for CgImage {}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGImageRetain(img: *mut CgImageRef) -> *mut CgImageRef;
    fn CGImageRelease(img: *mut CgImageRef);
    fn CGImageGetWidth(img: *mut CgImageRef) -> usize;
    fn CGImageGetHeight(img: *mut CgImageRef) -> usize;
    fn CGColorSpaceCreateDeviceRGB() -> *mut c_void;
    fn CGColorSpaceRelease(space: *mut c_void);
    fn CGBitmapContextCreate(data: *mut c_void, w: usize, h: usize, bits: usize, row: usize, space: *mut c_void, info: u32) -> *mut c_void;
    fn CGContextDrawImage(ctx: *mut c_void, rect: NSRect, img: *mut CgImageRef);
    fn CGContextRelease(ctx: *mut c_void);
}

impl Drop for CgImage {
    fn drop(&mut self) {
        // SAFETY: retained when made.
        unsafe { CGImageRelease(self.0.as_ptr()) };
    }
}

impl CgImage {
    /// Its pixels as premultiplied BGRA, rows packed: the bytes, width and height.
    fn bgra(&self) -> Option<(Vec<u8>, usize, usize)> {
        // kCGImageAlphaPremultipliedFirst | kCGBitmapByteOrder32Little: BGRA in memory.
        const BGRA: u32 = 2 | (2 << 12);
        let img = self.0.as_ptr();
        // SAFETY: a retained image; the context draws into `buf`, which outlives it.
        unsafe {
            let (w, h) = (CGImageGetWidth(img), CGImageGetHeight(img));
            if w == 0 || h == 0 {
                return None;
            }
            let mut buf = vec![0u8; w * h * 4];
            let space = CGColorSpaceCreateDeviceRGB();
            let ctx = CGBitmapContextCreate(buf.as_mut_ptr().cast(), w, h, 8, w * 4, space, BGRA);
            CGColorSpaceRelease(space);
            if ctx.is_null() {
                return None;
            }
            CGContextDrawImage(ctx, NSRect::new(NSPoint::new(0., 0.), NSSize::new(w as f64, h as f64)), img);
            CGContextRelease(ctx);
            Some((buf, w, h))
        }
    }
}

/// The page as it shows now, `width` points wide (its own size with `None`).
fn snapshot(web: &AnyObject, width: Option<f64>, done: impl FnOnce(Option<CgImage>) + 'static) {
    let done = RefCell::new(Some(done));
    let block = RcBlock::new(move |image: *mut AnyObject, _error: *mut AnyObject| {
        let Some(done) = done.borrow_mut().take() else { return };
        if image.is_null() {
            return done(None);
        }
        let none: *mut AnyObject = std::ptr::null_mut();
        // SAFETY: an NSImage handed to this block; the CGImage it returns is retained before use.
        let cg: *mut CgImageRef = unsafe { msg_send![image, CGImageForProposedRect: std::ptr::null_mut::<NSRect>(), context: none, hints: none] };
        let cg = NonNull::new(cg).map(|p| CgImage(unsafe { NonNull::new_unchecked(CGImageRetain(p.as_ptr())) }));
        done(cg);
    });
    // SAFETY: on the main thread with a live WKWebView; WebKit copies the block.
    unsafe {
        let config: Option<Retained<AnyObject>> = width.and_then(|w| {
            let c: Option<Retained<AnyObject>> = msg_send![class!(WKSnapshotConfiguration), new];
            let c = c?;
            let n: Retained<AnyObject> = msg_send![class!(NSNumber), numberWithDouble: w.max(1.)];
            let _: () = msg_send![&*c, setSnapshotWidth: &*n];
            // The last frame shown will do: waiting for the next costs the game a frame.
            let _: () = msg_send![&*c, setAfterScreenUpdates: Bool::NO];
            Some(c)
        });
        let config: *const AnyObject = config.as_deref().map_or(std::ptr::null(), |c| c as *const AnyObject);
        let _: () = msg_send![web, takeSnapshotWithConfiguration: config, completionHandler: &*block];
    }
}

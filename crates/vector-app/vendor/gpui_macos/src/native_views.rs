//! Native views (webviews) below the window's own view, showing through the holes its drawing
//! punches: whatever the window draws over a hole shows over the view, clipped and rounded as drawn.

use std::collections::HashMap;
use std::ffi::c_void;

use gpui::{Bounds, NativeView, ScaledPixels};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::msg_send;
use objc2_foundation::{NSPoint, NSRect, NSSize};

/// `NSWindowBelow`.
const BELOW: isize = -1;

#[derive(Default)]
pub(crate) struct NativeViews {
    views: HashMap<u32, Retained<AnyObject>>,
    /// Each view's box: it clips the view to the part its hole shows, as the window's
    /// drawing over the rest may be see-through.
    boxes: HashMap<u32, Retained<AnyObject>>,
    shown: Vec<NativeView>,
    /// The wheel over a hole is the view's too.
    pub(crate) wheel: bool,
}

/// The AppKit half of a change to the native views, run with the window's state unlocked: AppKit
/// calls back into the window's view (hit tests, drag regions), which lock it.
#[must_use]
pub(crate) enum NativeCalls {
    /// A view and its box.
    Attach(Retained<AnyObject>, Retained<AnyObject>),
    Detach(Retained<AnyObject>, Retained<AnyObject>),
    /// Each view, its box, and its hole and the part of it shown, in device pixels; `None`
    /// hides it.
    Place(Vec<(Retained<AnyObject>, Retained<AnyObject>, Option<(Bounds<ScaledPixels>, Bounds<ScaledPixels>)>)>, f32),
}

/// The box's class: a view that drops the keys its webview hands back unhandled, which AppKit
/// would otherwise pass up to the window and answer with a beep.
fn box_class() -> &'static objc2::runtime::AnyClass {
    use objc2::runtime::{AnyClass, ClassBuilder, Sel};
    static CLASS: std::sync::OnceLock<&'static AnyClass> = std::sync::OnceLock::new();
    extern "C" fn drop_key(_: &AnyObject, _: Sel, _: *mut AnyObject) {}
    CLASS.get_or_init(|| {
        let name = c"VectorNativeViewBox";
        match ClassBuilder::new(name, objc2::class!(NSView)) {
            Some(mut decl) => {
                // SAFETY: both selectors take one object and return nothing, as `drop_key` does.
                unsafe {
                    decl.add_method(objc2::sel!(keyDown:), drop_key as extern "C" fn(_, _, _));
                    decl.add_method(objc2::sel!(keyUp:), drop_key as extern "C" fn(_, _, _));
                }
                decl.register()
            }
            None => AnyClass::get(name).unwrap_or(objc2::class!(NSView)),
        }
    })
}

/// A layer-backed view that clips what it holds to its bounds.
fn clip_box() -> Option<Retained<AnyObject>> {
    // SAFETY: on the main thread (the window's own calls); alloc + init hands over one retain.
    unsafe {
        let b: *mut AnyObject = msg_send![box_class(), alloc];
        let b: *mut AnyObject = msg_send![b, initWithFrame: NSRect::ZERO];
        let b = Retained::from_raw(b)?;
        let _: () = msg_send![&*b, setWantsLayer: Bool::YES];
        let layer: *mut AnyObject = msg_send![&*b, layer];
        if !layer.is_null() {
            let _: () = msg_send![layer, setMasksToBounds: Bool::YES];
        }
        let _: () = msg_send![&*b, setAutoresizingMask: 0usize];
        let _: () = msg_send![&*b, setHidden: Bool::YES];
        Some(b)
    }
}

/// Hands keyboard focus back to the window's view when `view` (or something inside it) holds it:
/// a hidden or removed webview keeps first responder, and every key then beeps.
unsafe fn release_focus(view: &AnyObject, host: &AnyObject) {
    let window: *mut AnyObject = msg_send![host, window];
    if window.is_null() {
        return;
    }
    let held: *mut AnyObject = msg_send![window, firstResponder];
    if held.is_null() || held.cast_const() == std::ptr::from_ref(host) {
        return;
    }
    let is_view: Bool = msg_send![held, isKindOfClass: objc2::class!(NSView)];
    let inside: Bool = if held.cast_const() == std::ptr::from_ref(view) {
        Bool::YES
    } else if is_view.as_bool() {
        msg_send![held, isDescendantOf: view]
    } else {
        Bool::NO
    };
    if inside.as_bool() {
        let _: Bool = msg_send![window, makeFirstResponder: host];
    }
}

impl NativeCalls {
    pub(crate) fn run(self, host: &AnyObject) {
        // SAFETY: on the main thread; `host` is the window's own view, and each view is retained.
        unsafe {
            match self {
                Self::Attach(view, boxed) => {
                    let content: *mut AnyObject = msg_send![host, superview];
                    if content.is_null() {
                        return;
                    }
                    release_focus(&view, host);
                    let _: () = msg_send![&*view, setHidden: Bool::YES];
                    let _: () = msg_send![&*view, removeFromSuperview];
                    let _: () = msg_send![&*view, setAutoresizingMask: 0usize];
                    let _: () = msg_send![&*boxed, addSubview: &*view];
                    let _: () = msg_send![content, addSubview: &*boxed, positioned: BELOW, relativeTo: host];
                }
                Self::Detach(view, boxed) => {
                    release_focus(&view, host);
                    let _: () = msg_send![&*view, setHidden: Bool::YES];
                    // Another window may have taken the view since: only our box lets go of it.
                    let parent: *mut AnyObject = msg_send![&*view, superview];
                    if std::ptr::eq(parent.cast_const(), Retained::as_ptr(&boxed)) {
                        let _: () = msg_send![&*view, removeFromSuperview];
                    }
                    let _: () = msg_send![&*boxed, removeFromSuperview];
                }
                Self::Place(views, scale) => {
                    let content: *mut AnyObject = msg_send![host, superview];
                    let size: NSRect = if content.is_null() { NSRect::ZERO } else { msg_send![content, bounds] };
                    let flipped: Bool = if content.is_null() { Bool::NO } else { msg_send![content, isFlipped] };
                    // No transaction of our own: committing one runs AppKit's display cycle at once,
                    // inside this frame's present. The run loop turn's commits these moves.
                    crate::media_layers::unanimated();
                    let s = f64::from(scale.max(0.5));
                    let pt = |b: &Bounds<ScaledPixels>| {
                        (f64::from(b.origin.x.0) / s, f64::from(b.origin.y.0) / s, f64::from(b.size.width.0) / s, f64::from(b.size.height.0) / s)
                    };
                    for (view, boxed, hole) in views {
                        let Some((whole, shown)) = hole else {
                            release_focus(&view, host);
                            let _: () = msg_send![&*boxed, setHidden: Bool::YES];
                            continue;
                        };
                        let (cx, cy, cw, ch) = pt(&shown);
                        let (x, y, w, h) = pt(&whole);
                        let top = if flipped.as_bool() { cy } else { size.size.height - cy - ch };
                        let _: () = msg_send![&*boxed, setFrame: NSRect::new(NSPoint::new(cx, top), NSSize::new(cw, ch))];
                        // The box is unflipped: its origin is its bottom left.
                        let inner = NSRect::new(NSPoint::new(x - cx, (cy + ch) - (y + h)), NSSize::new(w, h));
                        let _: () = msg_send![&*view, setFrame: inner];
                        let _: () = msg_send![&*view, setHidden: Bool::NO];
                        let _: () = msg_send![&*boxed, setHidden: Bool::NO];
                    }
                }
            }
        }
    }
}

impl NativeViews {
    /// Takes `view` from wherever it is into the window's content view, just under its own.
    pub(crate) fn attach(&mut self, id: u32, view: *mut c_void) -> Option<NativeCalls> {
        // SAFETY: the caller hands an NSView it keeps alive until detach; we hold a retain too.
        let view = unsafe { Retained::retain(view.cast::<AnyObject>()) }?;
        let boxed = match self.boxes.get(&id) {
            Some(b) => b.clone(),
            None => clip_box()?,
        };
        self.views.insert(id, view.clone());
        self.boxes.insert(id, boxed.clone());
        Some(NativeCalls::Attach(view, boxed))
    }

    pub(crate) fn detach(&mut self, id: u32) -> Option<NativeCalls> {
        self.shown.retain(|v| v.id != id);
        let view = self.views.remove(&id)?;
        let boxed = self.boxes.remove(&id)?;
        Some(NativeCalls::Detach(view, boxed))
    }

    /// Moves each view to its hole and hides those with none.
    pub(crate) fn set(&mut self, views: &[NativeView], scale: f32) -> NativeCalls {
        self.shown = views.iter().filter(|v| self.views.contains_key(&v.id)).cloned().collect();
        let moves = self
            .views
            .iter()
            .filter_map(|(id, view)| {
                let boxed = self.boxes.get(id)?.clone();
                Some((view.clone(), boxed, self.shown.iter().find(|v| v.id == *id).map(|v| (v.bounds, v.clip))))
            })
            .collect();
        NativeCalls::Place(moves, scale)
    }

    /// Whether a press at `at` (device pixels from the window's top left) is a native view's:
    /// in its hole, with nothing the window draws over it there.
    pub(crate) fn takes(&self, at: (f32, f32)) -> bool {
        let inside = |b: &Bounds<ScaledPixels>| {
            at.0 >= b.origin.x.0 && at.1 >= b.origin.y.0 && at.0 < b.origin.x.0 + b.size.width.0 && at.1 < b.origin.y.0 + b.size.height.0
        };
        self.shown.iter().any(|v| !v.covered && inside(&v.clip) && !v.over.iter().any(inside))
    }

    pub(crate) fn any(&self) -> bool {
        !self.shown.is_empty()
    }
}

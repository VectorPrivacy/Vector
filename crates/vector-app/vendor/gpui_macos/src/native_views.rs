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
    shown: Vec<NativeView>,
    /// The wheel over a hole is the view's too.
    pub(crate) wheel: bool,
}

/// The AppKit half of a change to the native views, run with the window's state unlocked: AppKit
/// calls back into the window's view (hit tests, drag regions), which lock it.
#[must_use]
pub(crate) enum NativeCalls {
    Attach(Retained<AnyObject>),
    Detach(Retained<AnyObject>),
    /// Each view and the hole it moves to, in device pixels; `None` hides it.
    Place(Vec<(Retained<AnyObject>, Option<Bounds<ScaledPixels>>)>, f32),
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
                Self::Attach(view) => {
                    let content: *mut AnyObject = msg_send![host, superview];
                    if content.is_null() {
                        return;
                    }
                    release_focus(&view, host);
                    let _: () = msg_send![&*view, setHidden: Bool::YES];
                    let _: () = msg_send![&*view, removeFromSuperview];
                    let _: () = msg_send![&*view, setAutoresizingMask: 0usize];
                    let _: () = msg_send![content, addSubview: &*view, positioned: BELOW, relativeTo: host];
                }
                Self::Detach(view) => {
                    release_focus(&view, host);
                    let _: () = msg_send![&*view, setHidden: Bool::YES];
                    let _: () = msg_send![&*view, removeFromSuperview];
                }
                Self::Place(views, scale) => {
                    let content: *mut AnyObject = msg_send![host, superview];
                    let size: NSRect = if content.is_null() { NSRect::ZERO } else { msg_send![content, bounds] };
                    let flipped: Bool = if content.is_null() { Bool::NO } else { msg_send![content, isFlipped] };
                    // No transaction of our own: committing one runs AppKit's display cycle at once,
                    // inside this frame's present. The run loop turn's commits these moves.
                    crate::media_layers::unanimated();
                    let s = f64::from(scale.max(0.5));
                    for (view, hole) in views {
                        let Some(b) = hole else {
                            release_focus(&view, host);
                            let _: () = msg_send![&*view, setHidden: Bool::YES];
                            continue;
                        };
                        let (x, y) = (f64::from(b.origin.x.0) / s, f64::from(b.origin.y.0) / s);
                        let (w, h) = (f64::from(b.size.width.0) / s, f64::from(b.size.height.0) / s);
                        let y = if flipped.as_bool() { y } else { size.size.height - y - h };
                        let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
                        let _: () = msg_send![&*view, setFrame: frame];
                        let _: () = msg_send![&*view, setHidden: Bool::NO];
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
        self.views.insert(id, view.clone());
        Some(NativeCalls::Attach(view))
    }

    pub(crate) fn detach(&mut self, id: u32) -> Option<NativeCalls> {
        self.shown.retain(|v| v.id != id);
        self.views.remove(&id).map(NativeCalls::Detach)
    }

    /// Moves each view to its hole and hides those with none.
    pub(crate) fn set(&mut self, views: &[NativeView], scale: f32) -> NativeCalls {
        self.shown = views.iter().filter(|v| self.views.contains_key(&v.id)).cloned().collect();
        let moves = self
            .views
            .iter()
            .map(|(id, view)| (view.clone(), self.shown.iter().find(|v| v.id == *id).map(|v| v.bounds)))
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

//! Native views (webviews) below the window's own view, showing through the holes its drawing
//! punches: whatever the window draws over a hole shows over the view, clipped and rounded as drawn.

use std::collections::HashMap;
use std::ffi::c_void;

use gpui::{Bounds, NativeView, ScaledPixels};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};
use objc2_foundation::{NSPoint, NSRect, NSSize};

/// `NSWindowBelow`.
const BELOW: isize = -1;

#[derive(Default)]
pub(crate) struct NativeViews {
    views: HashMap<u32, Retained<AnyObject>>,
    shown: Vec<NativeView>,
}

impl NativeViews {
    /// Takes `view` from wherever it is into the window's content view, just under `host`.
    pub(crate) fn attach(&mut self, id: u32, view: *mut c_void, host: &AnyObject) {
        // SAFETY: the caller hands an NSView it keeps alive until detach; we hold a retain too.
        let Some(view) = (unsafe { Retained::retain(view.cast::<AnyObject>()) }) else { return };
        unsafe {
            let content: *mut AnyObject = msg_send![host, superview];
            if content.is_null() {
                return;
            }
            let _: () = msg_send![&*view, setHidden: Bool::YES];
            let _: () = msg_send![&*view, removeFromSuperview];
            let _: () = msg_send![&*view, setAutoresizingMask: 0usize];
            let _: () = msg_send![content, addSubview: &*view, positioned: BELOW, relativeTo: host];
        }
        self.views.insert(id, view);
    }

    pub(crate) fn detach(&mut self, id: u32) {
        if let Some(view) = self.views.remove(&id) {
            unsafe {
                let _: () = msg_send![&*view, setHidden: Bool::YES];
                let _: () = msg_send![&*view, removeFromSuperview];
            }
        }
        self.shown.retain(|v| v.id != id);
    }

    /// Moves each view to its hole and hides those with none. Whether any shows.
    pub(crate) fn set(&mut self, views: &[NativeView], scale: f32, host: &AnyObject) -> bool {
        self.shown = views.iter().filter(|v| self.views.contains_key(&v.id)).cloned().collect();
        unsafe {
            let content: *mut AnyObject = msg_send![host, superview];
            let size: NSRect = if content.is_null() { NSRect::ZERO } else { msg_send![content, bounds] };
            let flipped: Bool = if content.is_null() { Bool::NO } else { msg_send![content, isFlipped] };
            let _: () = msg_send![class!(CATransaction), begin];
            let _: () = msg_send![class!(CATransaction), setDisableActions: Bool::YES];
            for (id, view) in &self.views {
                match self.shown.iter().find(|v| v.id == *id) {
                    Some(v) => {
                        let s = f64::from(scale.max(0.5));
                        let (x, y) = (f64::from(v.bounds.origin.x.0) / s, f64::from(v.bounds.origin.y.0) / s);
                        let (w, h) = (f64::from(v.bounds.size.width.0) / s, f64::from(v.bounds.size.height.0) / s);
                        let y = if flipped.as_bool() { y } else { size.size.height - y - h };
                        let frame = NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
                        let _: () = msg_send![&**view, setFrame: frame];
                        let _: () = msg_send![&**view, setHidden: Bool::NO];
                    }
                    None => {
                        let _: () = msg_send![&**view, setHidden: Bool::YES];
                    }
                }
            }
            let _: () = msg_send![class!(CATransaction), commit];
        }
        !self.shown.is_empty()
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

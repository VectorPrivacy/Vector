//! Compositor layers for pictures that play over the window's Metal drawing: each frame is
//! written into an IOSurface and handed to Core Animation, so stepping one issues no render
//! pass and the GPU driver's render working memory can drain while only animations move.

use std::collections::HashMap;
use std::ffi::c_void;

use gpui::MediaLayer;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use objc2_foundation::{NSPoint as CGPoint, NSRect as CGRect, NSSize as CGSize};
use objc2_foundation::{NSDictionary, NSNumber, NSString};
use objc2_quartz_core::CALayer;

#[link(name = "IOSurface", kind = "framework")]
unsafe extern "C" {
    fn IOSurfaceCreate(properties: *const c_void) -> *mut c_void;
    fn IOSurfaceLock(surface: *mut c_void, options: u32, seed: *mut u32) -> i32;
    fn IOSurfaceUnlock(surface: *mut c_void, options: u32, seed: *mut u32) -> i32;
    fn IOSurfaceGetBaseAddress(surface: *mut c_void) -> *mut c_void;
    fn IOSurfaceGetBytesPerRow(surface: *mut c_void) -> usize;
}

#[link(name = "IOSurface", kind = "framework")]
unsafe extern "C" {
    fn IOSurfaceSetValue(surface: *mut c_void, key: *const c_void, value: *const c_void);
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(cf: *const c_void);
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    static kCGColorSpaceSRGB: *const c_void;
    fn CGColorSpaceCreateWithName(name: *const c_void) -> *mut c_void;
    fn CGColorSpaceCopyPropertyList(space: *const c_void) -> *const c_void;
    fn CGColorSpaceRelease(space: *mut c_void);
}

/// The colour space the window's drawing is matched from, as a surface attachment: an untagged
/// surface would show its values unmatched, brighter than the same values drawn by the window.
struct Tag(*const c_void);

impl Tag {
    /// `space` (a CGColorSpaceRef), or sRGB when the window's layer carries none.
    fn new(space: Option<*const c_void>) -> Self {
        // SAFETY: CoreGraphics create/copy/release pairs; a null space yields a null list.
        unsafe {
            match space {
                Some(space) => Self(CGColorSpaceCopyPropertyList(space)),
                None => {
                    let srgb = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
                    let list = if srgb.is_null() { std::ptr::null() } else { CGColorSpaceCopyPropertyList(srgb) };
                    if !srgb.is_null() {
                        CGColorSpaceRelease(srgb);
                    }
                    Self(list)
                }
            }
        }
    }

    fn apply(&self, surface: &Surface) {
        if self.0.is_null() {
            return;
        }
        let key = NSString::from_str("IOSurfaceColorSpace");
        // SAFETY: an NSString is toll-free bridged to the CFString key; the value is a property list.
        unsafe { IOSurfaceSetValue(surface.0, Retained::as_ptr(&key).cast(), self.0) }
    }
}

impl Drop for Tag {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: copied above and released once.
            unsafe { CFRelease(self.0) }
        }
    }
}

/// Frames in flight per layer: the compositor may still read the one before the shown one.
const RING: usize = 3;

struct Surface(*mut c_void);

impl Surface {
    fn new(width: i32, height: i32) -> Option<Self> {
        let keys = [
            NSString::from_str("IOSurfaceWidth"),
            NSString::from_str("IOSurfaceHeight"),
            NSString::from_str("IOSurfaceBytesPerElement"),
            NSString::from_str("IOSurfacePixelFormat"),
        ];
        let values = [
            NSNumber::new_i32(width),
            NSNumber::new_i32(height),
            NSNumber::new_i32(4),
            NSNumber::new_u32(u32::from_be_bytes(*b"BGRA")),
        ];
        let key_refs: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
        let value_refs: Vec<&AnyObject> = values.iter().map(|v| -> &AnyObject { v }).collect();
        let properties = NSDictionary::from_slices(&key_refs, &value_refs);
        // SAFETY: an NSDictionary is toll-free bridged to the CFDictionary IOSurfaceCreate reads.
        let surface = unsafe { IOSurfaceCreate(Retained::as_ptr(&properties).cast()) };
        (!surface.is_null()).then_some(Self(surface))
    }

    /// Copies `bgra`, `width` pixels a row, into the surface's own rows, premultiplying
    /// straight alpha as the compositor reads it.
    fn write(&self, bgra: &[u8], width: usize, height: usize, straight: bool) {
        // SAFETY: the surface is locked for the copy, which stays within its rows.
        unsafe {
            if IOSurfaceLock(self.0, 0, std::ptr::null_mut()) != 0 {
                return;
            }
            let base = IOSurfaceGetBaseAddress(self.0).cast::<u8>();
            let stride = IOSurfaceGetBytesPerRow(self.0);
            let row = width * 4;
            for (y, src) in bgra.chunks_exact(row).take(height).enumerate() {
                let dst = std::slice::from_raw_parts_mut(base.add(y * stride), row);
                dst.copy_from_slice(src);
                if straight {
                    premultiply(dst);
                }
            }
            IOSurfaceUnlock(self.0, 0, std::ptr::null_mut());
        }
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: created by IOSurfaceCreate and released once.
        unsafe { CFRelease(self.0) }
    }
}

/// Straight-alpha BGRA pixels premultiplied in place.
fn premultiply(px: &mut [u8]) {
    for p in px.chunks_exact_mut(4) {
        let a = u32::from(p[3]);
        if a != 255 {
            for c in &mut p[..3] {
                *c = ((u32::from(*c) * a + 127) / 255) as u8;
            }
        }
    }
}

struct Entry {
    clip: Retained<CALayer>,
    layer: Retained<CALayer>,
    ring: Vec<Surface>,
    next: usize,
    size: (i32, i32),
    covers: Vec<Cover>,
}

/// A fill laid over a picture, and what it showed last: an unchanged one is not written again.
struct Cover {
    layer: Retained<CALayer>,
    shown: Option<(gpui::MediaCover, Surface)>,
}

/// The compositor layers over one window's Metal layer.
#[derive(Default)]
pub(crate) struct MediaLayers {
    root: Option<Retained<CALayer>>,
    entries: HashMap<u64, Entry>,
    tag: Option<Tag>,
    /// The layers' ids, lowest first.
    order: Vec<u64>,
    /// The last layers went: the next present still joins their removal.
    emptied: bool,
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> CGRect {
    CGRect::new(CGPoint::new(x, y), CGSize::new(w, h))
}

/// Turns implicit animations off in the transaction this run loop turn commits, which the
/// Metal present joins when it presents with transactions.
fn unanimated() {
    // SAFETY: a CATransaction class method, on the main thread like every layer change here.
    unsafe {
        let _: () = msg_send![class!(CATransaction), setDisableActions: true];
    }
}

/// Runs `f` in a transaction of its own with implicit animations off.
fn quietly(f: impl FnOnce()) {
    // SAFETY: CATransaction's class methods, on the main thread like every layer change here.
    unsafe {
        let _: () = msg_send![class!(CATransaction), begin];
        let _: () = msg_send![class!(CATransaction), setDisableActions: true];
        f();
        let _: () = msg_send![class!(CATransaction), commit];
    }
}

impl Entry {
    /// Lays `l`'s covers over its picture, inside its rounding, each where the window draws it.
    fn set_covers(&mut self, l: &MediaLayer, scale: f64, tag: Option<&Tag>) {
        while self.covers.len() > l.covers.len() {
            if let Some(c) = self.covers.pop() {
                c.layer.removeFromSuperlayer();
            }
        }
        while self.covers.len() < l.covers.len() {
            let layer = CALayer::new();
            layer.setAnchorPoint(CGPoint::new(0., 0.));
            self.layer.addSublayer(&layer);
            self.covers.push(Cover { layer, shown: None });
        }
        let (ox, oy) = (f64::from(l.bounds.origin.x.0), f64::from(l.bounds.origin.y.0));
        for (c, want) in self.covers.iter_mut().zip(&l.covers) {
            let b = want.bounds;
            c.layer.setFrame(rect(
                (f64::from(b.origin.x.0) - ox) / scale,
                (f64::from(b.origin.y.0) - oy) / scale,
                f64::from(b.size.width.0) / scale,
                f64::from(b.size.height.0) / scale,
            ));
            if c.shown.as_ref().is_some_and(|(was, _)| was.size == want.size && was.pixels == want.pixels) {
                continue;
            }
            let (w, h) = (want.size.width.0, want.size.height.0);
            let Some(surface) = Surface::new(w, h) else { continue };
            if let Some(tag) = tag {
                tag.apply(&surface);
            }
            surface.write(&want.pixels, w.max(0) as usize, h.max(0) as usize, false);
            // SAFETY: an IOSurfaceRef is a valid object for a layer's contents.
            let contents = unsafe { &*surface.0.cast::<AnyObject>() };
            // SAFETY: the surface outlives its use as contents: `shown` holds it until replaced.
            unsafe { c.layer.setContents(Some(contents)) };
            c.shown = Some((want.clone(), surface));
        }
    }
}

impl MediaLayers {
    /// Whether the next present must join the transaction that changes the layers.
    pub(crate) fn joins_present(&mut self) -> bool {
        !self.entries.is_empty() || std::mem::take(&mut self.emptied)
    }

    /// Shows `layers` over `host` (the window's Metal layer) from the next commit, which the
    /// Metal present joins, so a scroll moves pictures and drawing together.
    pub(crate) fn set(&mut self, host: &CALayer, scale: f32, layers: &[MediaLayer]) {
        let scale = f64::from(scale.max(0.01));
        if layers.is_empty() && self.entries.is_empty() {
            return;
        }
        if self.tag.is_none() {
            // SAFETY: a CAMetalLayer's `colorspace` getter, returning an unretained CGColorSpaceRef or null.
            let space: *const c_void = unsafe { msg_send![host, colorspace] };
            self.tag = Some(Tag::new((!space.is_null()).then_some(space)));
        }
        unanimated();
        {
            let root = self.root.get_or_insert_with(|| {
                let root = CALayer::new();
                root.setGeometryFlipped(true);
                root.setAnchorPoint(CGPoint::new(0., 0.));
                host.addSublayer(&root);
                root
            });
            root.setFrame(host.bounds());
            self.emptied = layers.is_empty() && !self.entries.is_empty();
            self.entries.retain(|id, e| {
                let keep = layers.iter().any(|l| l.id == *id);
                if !keep {
                    e.clip.removeFromSuperlayer();
                }
                keep
            });
            for l in layers {
                let e = self.entries.entry(l.id).or_insert_with(|| {
                    let clip = CALayer::new();
                    clip.setMasksToBounds(true);
                    clip.setAnchorPoint(CGPoint::new(0., 0.));
                    let layer = CALayer::new();
                    layer.setAnchorPoint(CGPoint::new(0., 0.));
                    clip.addSublayer(&layer);
                    root.addSublayer(&clip);
                    Entry { clip, layer, ring: Vec::new(), next: 0, size: (0, 0), covers: Vec::new() }
                });
                let size = (l.size.width.0, l.size.height.0);
                if e.size != size {
                    e.ring.clear();
                    e.next = 0;
                    e.size = size;
                    // SAFETY: clearing a layer's contents.
                    unsafe { e.layer.setContents(None) };
                }
                let (cx, cy) = (f64::from(l.clip.origin.x.0), f64::from(l.clip.origin.y.0));
                e.clip.setFrame(rect(cx / scale, cy / scale, f64::from(l.clip.size.width.0) / scale, f64::from(l.clip.size.height.0) / scale));
                e.layer.setFrame(rect(
                    (f64::from(l.bounds.origin.x.0) - cx) / scale,
                    (f64::from(l.bounds.origin.y.0) - cy) / scale,
                    f64::from(l.bounds.size.width.0) / scale,
                    f64::from(l.bounds.size.height.0) / scale,
                ));
                e.layer.setContentsRect(rect(
                    f64::from(l.source.origin.x),
                    f64::from(l.source.origin.y),
                    f64::from(l.source.size.width),
                    f64::from(l.source.size.height),
                ));
                let radius = f64::from(l.corner_radius) / scale;
                e.layer.setCornerRadius(radius);
                e.layer.setMasksToBounds(radius > 0.);
                e.layer.setOpacity(l.opacity);
                e.set_covers(l, scale, self.tag.as_ref());
            }
            // Stacked as drawn: pictures drawn over others sit above them.
            let order: Vec<u64> = layers.iter().map(|l| l.id).collect();
            if order != self.order {
                for (i, l) in layers.iter().enumerate() {
                    if let Some(e) = self.entries.get(&l.id) {
                        root.insertSublayer_atIndex(&e.clip, i as u32);
                    }
                }
                self.order = order;
            }
        }
    }

    /// Writes `bgra` into the layer's next surface and shows it.
    pub(crate) fn show(&mut self, id: u64, bgra: &[u8]) {
        let Some(e) = self.entries.get_mut(&id) else { return };
        let (w, h) = (e.size.0.max(0) as usize, e.size.1.max(0) as usize);
        if w == 0 || h == 0 || bgra.len() < w * h * 4 {
            return;
        }
        if e.ring.len() < RING {
            let Some(surface) = Surface::new(e.size.0, e.size.1) else { return };
            if let Some(tag) = &self.tag {
                tag.apply(&surface);
            }
            e.ring.push(surface);
            e.next = e.ring.len() - 1;
        }
        let surface = &e.ring[e.next];
        surface.write(bgra, w, h, true);
        // SAFETY: an IOSurfaceRef is a valid object for a layer's contents.
        let contents = unsafe { &*surface.0.cast::<AnyObject>() };
        // SAFETY: the surface outlives its use as contents: the ring holds it until the layer goes.
        quietly(|| unsafe { e.layer.setContents(Some(contents)) });
        e.next = (e.next + 1) % RING;
    }
}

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
    fn IOSurfaceGetAllocSize(surface: *mut c_void) -> usize;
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

/// Frames in flight per picture: the compositor may still read the one before the shown one.
const RING: usize = 3;

/// The picture, its fills' hash and its frame size: layers alike in all three show the same
/// pixels and share one ring of surfaces.
type RingKey = (u64, u64, i32, i32);

/// One picture's frames as written, shared by every layer that shows it with the same fills.
#[derive(Default)]
struct Ring {
    surfaces: Vec<Surface>,
    next: usize,
    /// The frame last written and the surface holding it.
    current: Option<(u64, usize)>,
}

fn covers_hash(covers: &[gpui::MediaCover]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for c in covers {
        (c.rect.origin.x.0, c.rect.origin.y.0, c.rect.size.width.0, c.rect.size.height.0).hash(&mut h);
        c.blend.iter().flatten().for_each(|v| v.to_bits().hash(&mut h));
    }
    h.finish()
}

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
    fn write(&self, bgra: &[u8], width: usize, height: usize) {
        self.write_frame(gpui::MediaFrame::Bgra(bgra), &[], width, height);
    }

    /// `frame` with `covers` blended in, premultiplied as the compositor reads it.
    fn write_frame(&self, frame: gpui::MediaFrame<'_>, covers: &[gpui::MediaCover], width: usize, height: usize) {
        // SAFETY: the surface is locked while written, within its `height` rows of `stride` bytes.
        unsafe {
            if IOSurfaceLock(self.0, 0, std::ptr::null_mut()) != 0 {
                return;
            }
            let base = IOSurfaceGetBaseAddress(self.0).cast::<u8>();
            let stride = IOSurfaceGetBytesPerRow(self.0);
            let dst = std::slice::from_raw_parts_mut(base, stride * (height - 1) + width * 4);
            frame.write_premultiplied(covers, width, height, dst, stride);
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

struct Entry {
    clip: Retained<CALayer>,
    layer: Retained<CALayer>,
    ring: Option<RingKey>,
    /// The frame and ring surface its contents show.
    shown: Option<(u64, usize)>,
    size: (i32, i32),
    /// Fills blended into each frame shown, and their hash.
    covers: Vec<gpui::MediaCover>,
    covers_hash: u64,
    mask: Option<Mask>,
    /// Clip frame, layer frame, contents rect and opacity last set: unchanged, none is set
    /// again, and the window's present need not wait on a transaction for them.
    placed: [f64; 13],
}

/// Rounded corners cut as the sprite shader cuts them: each corner's coverage at the window's
/// pixel centres, and opaque bands between, so its antialiasing matches the window's own.
struct Mask {
    root: Retained<CALayer>,
    /// What it was cut for: [`Mask::key`].
    key: [u32; 5],
    _surfaces: Vec<Surface>,
}

impl Mask {
    fn new(bounds: [f32; 4], radius: f32, scale: f64) -> Option<Self> {
        let [bx, by, bw, bh] = bounds;
        let r = radius.min(bw / 2.).min(bh / 2.).max(0.);
        // Whole window pixels each corner's antialiasing can touch.
        let (x0, y0) = (bx.floor(), by.floor());
        let (x1, y1) = ((bx + bw).ceil(), (by + bh).ceil());
        let k = ((r + 1.).ceil()).min(((x1 - x0) / 2.).floor()).min(((y1 - y0) / 2.).floor()).max(0.);
        let root = CALayer::new();
        root.setAnchorPoint(CGPoint::new(0., 0.));
        let mut surfaces = Vec::new();
        let at = |x: f32, y: f32, w: f32, h: f32| {
            rect(f64::from(x - bx) / scale, f64::from(y - by) / scale, f64::from(w) / scale, f64::from(h) / scale)
        };
        let mut add = |frame: CGRect, surface: Surface| {
            let layer = CALayer::new();
            layer.setAnchorPoint(CGPoint::new(0., 0.));
            layer.setFrame(frame);
            // SAFETY: an IOSurfaceRef is a valid object for a layer's contents, held in `_surfaces`.
            unsafe { layer.setContents(Some(&*surface.0.cast::<AnyObject>())) };
            root.addSublayer(&layer);
            surfaces.push(surface);
        };
        // The shader's `quad_sdf` for one radius, and the sprite's coverage from it.
        let (hw, hh) = (bw / 2., bh / 2.);
        let (cx, cy) = (bx + hw, by + hh);
        let coverage = |px: f32, py: f32| {
            let (dx, dy) = ((px - cx).abs() - hw + r, (py - cy).abs() - hh + r);
            let d = if r == 0. {
                dx.max(dy)
            } else {
                (dx.max(0.).powi(2) + dy.max(0.).powi(2)).sqrt() + dx.max(dy).min(0.) - r
            };
            (0.5 - d).clamp(0., 1.)
        };
        let n = k as usize;
        for (ox, oy) in [(x0, y0), (x1 - k, y0), (x0, y1 - k), (x1 - k, y1 - k)] {
            if n == 0 {
                break;
            }
            let mut px = Vec::with_capacity(n * n * 4);
            for j in 0..n {
                for i in 0..n {
                    let a = (coverage(ox + i as f32 + 0.5, oy + j as f32 + 0.5) * 255. + 0.5) as u8;
                    px.extend_from_slice(&[a, a, a, a]);
                }
            }
            let surface = Surface::new(n as i32, n as i32)?;
            surface.write(&px, n, n);
            add(at(ox, oy, k, k), surface);
        }
        // Between the corners every pixel is covered.
        let (w, h) = (x1 - x0, y1 - y0);
        for (x, y, bw2, bh2) in [(x0 + k, y0, w - 2. * k, h), (x0, y0 + k, k, h - 2. * k), (x1 - k, y0 + k, k, h - 2. * k)] {
            if bw2 <= 0. || bh2 <= 0. {
                continue;
            }
            let surface = Surface::new(1, 1)?;
            surface.write(&[255; 4], 1, 1);
            add(at(x, y, bw2, bh2), surface);
        }
        Some(Self { root, key: Self::key(bounds, radius), _surfaces: surfaces })
    }

    /// What the cut depends on: where the bounds sit within a pixel, their size and the radius.
    fn key([bx, by, bw, bh]: [f32; 4], radius: f32) -> [u32; 5] {
        [(bx - bx.floor()).to_bits(), (by - by.floor()).to_bits(), bw.to_bits(), bh.to_bits(), radius.to_bits()]
    }
}

/// The compositor layers over one window's Metal layer.
#[derive(Default)]
pub(crate) struct MediaLayers {
    root: Option<Retained<CALayer>>,
    entries: HashMap<u64, Entry>,
    rings: HashMap<RingKey, Ring>,
    tag: Option<Tag>,
    /// The layers' ids, lowest first.
    order: Vec<u64>,
    /// The last layers went: the next present still joins their removal.
    emptied: bool,
    /// A layer came, went or moved since the last present: it joins the transaction.
    moved: bool,
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> CGRect {
    CGRect::new(CGPoint::new(x, y), CGSize::new(w, h))
}

/// Turns implicit animations off in the transaction this run loop turn commits, which the
/// Metal present joins when it presents with transactions.
pub(crate) fn unanimated() {
    // SAFETY: a CATransaction class method, on the main thread like every layer change here.
    unsafe {
        let _: () = msg_send![class!(CATransaction), setDisableActions: true];
    }
}

impl MediaLayers {
    /// Whether the next present must join the transaction that changes the layers.
    pub(crate) fn joins_present(&mut self) -> bool {
        std::mem::take(&mut self.moved) | std::mem::take(&mut self.emptied)
    }

    /// The layer every picture's sits in over `host`, made on first use and kept to its size:
    /// the overlay layer goes in it too, between the window's pictures and the overlay's. True
    /// if it moved.
    fn root_in(&mut self, host: &CALayer) -> (Retained<CALayer>, bool) {
        let root = self.root.get_or_insert_with(|| {
            let root = CALayer::new();
            root.setGeometryFlipped(true);
            root.setAnchorPoint(CGPoint::new(0., 0.));
            host.addSublayer(&root);
            root
        });
        let bounds = host.bounds();
        let moved = root.frame() != bounds;
        if moved {
            root.setFrame(bounds);
        }
        (root.clone(), moved)
    }

    /// [`Self::root_in`] for the overlay layer, whose change joins the next present.
    pub(crate) fn overlay_parent(&mut self, host: &CALayer) -> Retained<CALayer> {
        unanimated();
        self.moved = true;
        self.root_in(host).0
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
            let (root, root_moved) = self.root_in(host);
            let root = &root;
            self.emptied |= layers.is_empty() && !self.entries.is_empty();
            let mut moved = root_moved;
            self.entries.retain(|id, e| {
                let keep = layers.iter().any(|l| l.id == *id);
                if !keep {
                    e.clip.removeFromSuperlayer();
                    moved = true;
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
                    Entry { clip, layer, ring: None, shown: None, size: (0, 0), covers: Vec::new(), covers_hash: covers_hash(&[]), mask: None, placed: [f64::NAN; 13] }
                });
                let size = (l.size.width.0, l.size.height.0);
                if e.size != size {
                    e.shown = None;
                    e.size = size;
                    // SAFETY: clearing a layer's contents.
                    unsafe { e.layer.setContents(None) };
                }
                let (cx, cy) = (f64::from(l.clip.origin.x.0), f64::from(l.clip.origin.y.0));
                let placed = [
                    cx / scale,
                    cy / scale,
                    f64::from(l.clip.size.width.0) / scale,
                    f64::from(l.clip.size.height.0) / scale,
                    (f64::from(l.bounds.origin.x.0) - cx) / scale,
                    (f64::from(l.bounds.origin.y.0) - cy) / scale,
                    f64::from(l.bounds.size.width.0) / scale,
                    f64::from(l.bounds.size.height.0) / scale,
                    f64::from(l.source.origin.x),
                    f64::from(l.source.origin.y),
                    f64::from(l.source.size.width),
                    f64::from(l.source.size.height),
                    f64::from(l.opacity),
                ];
                // The overlay's own pictures sit above the overlay layer (z 1).
                let z = if l.over_overlay { 2. } else { 0. };
                if e.clip.zPosition() != z {
                    e.clip.setZPosition(z);
                    moved = true;
                }
                if placed != e.placed {
                    let p = placed;
                    e.clip.setFrame(rect(p[0], p[1], p[2], p[3]));
                    e.layer.setFrame(rect(p[4], p[5], p[6], p[7]));
                    e.layer.setContentsRect(rect(p[8], p[9], p[10], p[11]));
                    e.layer.setOpacity(l.opacity);
                    e.placed = placed;
                    moved = true;
                }
                let b = [l.bounds.origin.x.0, l.bounds.origin.y.0, l.bounds.size.width.0, l.bounds.size.height.0];
                let key = Mask::key(b, l.corner_radius);
                if l.corner_radius <= 0. {
                    if e.mask.take().is_some() {
                        // SAFETY: removing the layer's mask.
                        unsafe { e.layer.setMask(None) };
                        moved = true;
                    }
                } else if e.mask.as_ref().is_none_or(|m| m.key != key) {
                    e.mask = Mask::new(b, l.corner_radius, scale);
                    // SAFETY: the mask layer is retained by `e.mask` for as long as it is set.
                    unsafe { e.layer.setMask(e.mask.as_ref().map(|m| &*m.root)) };
                    moved = true;
                }
                if e.covers != l.covers {
                    e.covers = l.covers.clone();
                    e.covers_hash = covers_hash(&e.covers);
                }
                let ring = Some((l.picture, e.covers_hash, size.0, size.1));
                if e.ring != ring {
                    e.ring = ring;
                    e.shown = None;
                }
            }
            let used: std::collections::HashSet<RingKey> = self.entries.values().filter_map(|e| e.ring).collect();
            self.rings.retain(|k, _| used.contains(k));
            // Stacked as drawn: pictures drawn over others sit above them.
            let order: Vec<u64> = layers.iter().map(|l| l.id).collect();
            if order != self.order {
                for (i, l) in layers.iter().enumerate() {
                    if let Some(e) = self.entries.get(&l.id) {
                        root.insertSublayer_atIndex(&e.clip, i as u32);
                    }
                }
                self.order = order;
                moved = true;
            }
            self.moved |= moved;
        }
        self.census();
    }

    /// The layers, their surfaces and those surfaces' bytes, for `GPUI_MEDIA_CENSUS`.
    fn census(&self) {
        if !gpui::redraw_census::on() {
            return;
        }
        let surfaces = self.rings.values().map(|r| r.surfaces.len()).sum();
        // SAFETY: each surface is a live IOSurfaceRef its ring holds.
        let bytes = self.rings.values().flat_map(|r| &r.surfaces).map(|s| unsafe { IOSurfaceGetAllocSize(s.0) }).sum();
        gpui::redraw_census::layers(self.entries.len(), surfaces, bytes);
    }

    /// Writes `frame` into the layer's next surface and shows it.
    pub(crate) fn show(&mut self, id: u64, key: Option<u64>, frame: gpui::MediaFrame<'_>) {
        let Some(e) = self.entries.get_mut(&id) else { return };
        let Some(ring_key) = e.ring else { return };
        let (w, h) = (e.size.0.max(0) as usize, e.size.1.max(0) as usize);
        let fits = match frame {
            gpui::MediaFrame::Bgra(bgra) => bgra.len() >= w * h * 4,
            gpui::MediaFrame::Indexed { indices, .. } => indices.len() >= w * h,
            gpui::MediaFrame::Bgr(bgr) => bgr.len() >= w * h * 3,
        };
        if w == 0 || h == 0 || !fits {
            return;
        }
        let ring = self.rings.entry(ring_key).or_default();
        let mut grew = false;
        // Another layer of this picture wrote this frame already: show its surface.
        let at = match (ring.current, key) {
            (Some((k, at)), Some(key)) if k == key => at,
            _ => {
                let at = if ring.surfaces.len() < RING {
                    let Some(surface) = Surface::new(e.size.0, e.size.1) else { return };
                    if let Some(tag) = &self.tag {
                        tag.apply(&surface);
                    }
                    ring.surfaces.push(surface);
                    grew = true;
                    ring.surfaces.len() - 1
                } else {
                    ring.next
                };
                let probe = gpui::draw_stats::probe_start();
                ring.surfaces[at].write_frame(frame, &e.covers, w, h);
                gpui::draw_stats::probe_since("surface_write", probe);
                ring.next = (at + 1) % RING;
                ring.current = key.map(|k| (k, at));
                at
            }
        };
        let shown = key.map(|k| (k, at));
        if shown.is_none() || e.shown != shown {
            // SAFETY: an IOSurfaceRef is a valid object for a layer's contents.
            let contents = unsafe { &*ring.surfaces[at].0.cast::<AnyObject>() };
            let probe = gpui::draw_stats::probe_start();
            // Every frame shown in this run loop turn goes out in its one implicit commit.
            unanimated();
            // SAFETY: the layer retains its contents; the ring keeps the surface for later frames.
            unsafe { e.layer.setContents(Some(contents)) };
            gpui::draw_stats::probe_since("set_contents", probe);
            e.shown = shown;
        }
        if grew {
            self.census();
        }
    }
}

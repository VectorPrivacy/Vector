//! The overlay layer's pixels: IOSurfaces the renderer draws into and a plain `CALayer` shows as
//! its contents. No drawable pool and no `nextDrawable` wait; the surface and the layer's frame
//! change together in the transaction the window's own present joins.

use std::ffi::c_void;

use objc2::encode::{Encode, Encoding, RefEncode};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::msg_send;
use objc2_foundation::{NSDictionary, NSNumber, NSString};
use objc2_metal::{MTLDevice, MTLPixelFormat, MTLStorageMode, MTLTexture, MTLTextureDescriptor, MTLTextureUsage};

#[link(name = "IOSurface", kind = "framework")]
unsafe extern "C" {
    fn IOSurfaceCreate(properties: *const c_void) -> *mut c_void;
    fn IOSurfaceIsInUse(surface: *mut c_void) -> bool;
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

/// An `IOSurfaceRef` as Metal's `newTextureWithDescriptor:iosurface:plane:` takes it.
#[repr(transparent)]
#[derive(Clone, Copy)]
struct SurfaceRef(*mut c_void);

// SAFETY: an IOSurfaceRef is a pointer to the opaque `__IOSurface` struct.
unsafe impl Encode for SurfaceRef {
    const ENCODING: Encoding = Encoding::Pointer(&Encoding::Struct("__IOSurface", &[]));
}
// SAFETY: as above, one level of indirection further.
unsafe impl RefEncode for SurfaceRef {
    const ENCODING_REF: Encoding = Encoding::Pointer(&<Self as Encode>::ENCODING);
}

/// A surface the overlay draws into, with the Metal texture over its pixels.
pub(crate) struct OverlaySurface {
    surface: *mut c_void,
    pub(crate) texture: Retained<ProtocolObject<dyn MTLTexture>>,
    pub(crate) size: (i32, i32),
}

impl OverlaySurface {
    /// `width`×`height` BGRA, tagged with `space` (the window layer's CGColorSpaceRef, or sRGB
    /// where it has none) so the compositor matches it as it matches the window's drawing.
    pub(crate) fn new(device: &ProtocolObject<dyn MTLDevice>, width: i32, height: i32, space: *const c_void) -> Option<Self> {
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
        if surface.is_null() {
            return None;
        }
        tag(surface, space);
        let descriptor = MTLTextureDescriptor::new();
        descriptor.setPixelFormat(MTLPixelFormat::BGRA8Unorm);
        // SAFETY: plain setters on a fresh descriptor.
        unsafe {
            descriptor.setWidth(width as usize);
            descriptor.setHeight(height as usize);
        }
        descriptor.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
        descriptor.setStorageMode(MTLStorageMode::Shared);
        // SAFETY: the device's `newTextureWithDescriptor:iosurface:plane:`, plane 0 of a
        // single-plane surface; returns a retained texture or nil.
        let texture: Option<Retained<ProtocolObject<dyn MTLTexture>>> =
            unsafe { msg_send![device, newTextureWithDescriptor: &*descriptor, iosurface: SurfaceRef(surface), plane: 0usize] };
        let Some(texture) = texture else {
            // SAFETY: created above, released once.
            unsafe { CFRelease(surface) };
            return None;
        };
        Some(Self { surface, texture, size: (width, height) })
    }

    /// Whether the compositor may still be reading it.
    pub(crate) fn in_use(&self) -> bool {
        // SAFETY: a live surface this owns.
        unsafe { IOSurfaceIsInUse(self.surface) }
    }

    /// The surface as a layer's `contents`.
    pub(crate) fn contents(&self) -> &AnyObject {
        // SAFETY: an IOSurfaceRef is a valid object for a layer's contents, alive while `self` is.
        unsafe { &*self.surface.cast::<AnyObject>() }
    }
}

impl Drop for OverlaySurface {
    fn drop(&mut self) {
        // SAFETY: created by IOSurfaceCreate and released once.
        unsafe { CFRelease(self.surface) }
    }
}

fn tag(surface: *mut c_void, space: *const c_void) {
    // SAFETY: CoreGraphics create/copy/release pairs; the property list is released after the
    // surface has retained it.
    unsafe {
        let srgb = space.is_null().then(|| CGColorSpaceCreateWithName(kCGColorSpaceSRGB));
        let space = srgb.map_or(space, |s| s.cast_const());
        if space.is_null() {
            return;
        }
        let list = CGColorSpaceCopyPropertyList(space);
        if let Some(s) = srgb {
            CGColorSpaceRelease(s);
        }
        if list.is_null() {
            return;
        }
        let key = NSString::from_str("IOSurfaceColorSpace");
        IOSurfaceSetValue(surface, Retained::as_ptr(&key).cast(), list);
        CFRelease(list);
    }
}

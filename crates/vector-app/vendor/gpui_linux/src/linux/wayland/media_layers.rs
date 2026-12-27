//! Animated pictures as subsurfaces below the window: the window's drawing punches each one's
//! hole (rounding, mask and anything drawn over it included), and a frame shows by committing
//! the subsurface alone, with no render or present of the window.

use std::collections::HashMap;
use std::os::fd::{AsFd, FromRawFd, OwnedFd};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{MediaFrame, MediaLayer};
use wayland_client::protocol::{wl_buffer, wl_shm, wl_shm_pool, wl_subcompositor, wl_subsurface, wl_surface};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, delegate_noop};
use wayland_protocols::wp::viewporter::client::wp_viewport;

use super::client::{Globals, WaylandClientStatePtr};

/// Frames written while the compositor still holds the last two wait for one it lets go.
const MAX_BUFFERS: usize = 3;

/// Whether pictures may play on subsurfaces: where the compositor has them, unless
/// `GPUI_MEDIA_LAYERS=0` has the window draw them all.
pub(crate) fn enabled(globals: &Globals) -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("GPUI_MEDIA_LAYERS").map_or(true, |v| v != "0"))
        && globals.subcompositor.is_some()
        && globals.viewporter.is_some()
}

struct Buffer {
    buffer: wl_buffer::WlBuffer,
    pool: wl_shm_pool::WlShmPool,
    map: *mut u8,
    len: usize,
    _fd: OwnedFd,
    /// Held by the compositor: attached and not yet released.
    busy: Arc<AtomicBool>,
}

impl Buffer {
    fn new(globals: &Globals, w: i32, h: i32) -> Option<Self> {
        let len = (w as usize) * (h as usize) * 4;
        // SAFETY: a fresh anonymous file sized and mapped here, unmapped in Drop.
        unsafe {
            let raw = libc::memfd_create(c"gpui-media".as_ptr(), libc::MFD_CLOEXEC);
            if raw < 0 {
                return None;
            }
            let fd = OwnedFd::from_raw_fd(raw);
            if libc::ftruncate(raw, len as libc::off_t) != 0 {
                return None;
            }
            let map = libc::mmap(std::ptr::null_mut(), len, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, raw, 0);
            if map == libc::MAP_FAILED {
                return None;
            }
            let pool = globals.shm.create_pool(fd.as_fd(), len as i32, &globals.qh, ());
            let busy = Arc::new(AtomicBool::new(false));
            let buffer = pool.create_buffer(0, w, h, w * 4, wl_shm::Format::Argb8888, &globals.qh, busy.clone());
            Some(Self { buffer, pool, map: map.cast(), len, _fd: fd, busy })
        }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.buffer.destroy();
        self.pool.destroy();
        // SAFETY: mapped in `new` with this length.
        unsafe { libc::munmap(self.map.cast(), self.len) };
    }
}

/// Where a layer's surface sits, in the window's surface coordinates, and the part of its
/// frame it shows, in frame pixels.
#[derive(Clone, Copy, PartialEq)]
struct Placement {
    at: (i32, i32, i32, i32),
    source: [f64; 4],
}

struct Layer {
    surface: wl_surface::WlSurface,
    sub: wl_subsurface::WlSubsurface,
    viewport: wp_viewport::WpViewport,
    size: (i32, i32),
    buffers: Vec<Buffer>,
    placed: Option<Placement>,
}

impl Drop for Layer {
    fn drop(&mut self) {
        self.viewport.destroy();
        self.sub.destroy();
        self.surface.destroy();
    }
}

#[derive(Default)]
pub(crate) struct MediaLayers {
    layers: HashMap<u64, Layer>,
    /// Moved with the window's next commit: synchronized until it is made.
    synced: Vec<u64>,
    /// Gone with the window's next commit, which closes their holes.
    gone: Vec<Layer>,
}

impl MediaLayers {
    /// Where the window shows a layer through, in its surface coordinates.
    pub(crate) fn holes(&self) -> impl Iterator<Item = (i32, i32, i32, i32)> + '_ {
        self.layers.values().filter_map(|l| l.placed.map(|p| p.at))
    }

    /// Replaces the shown layers with `layers`, returning whether the [`Self::holes`] changed.
    /// A layer that moves waits, synchronized, for the window's next commit, so it moves with the
    /// drawing around it.
    pub(crate) fn set(&mut self, globals: &Globals, parent: &wl_surface::WlSurface, scale: f32, layers: &[MediaLayer]) -> bool {
        let mut changed = false;
        for id in self.layers.keys().copied().filter(|id| !layers.iter().any(|l| l.id == *id)).collect::<Vec<_>>() {
            self.gone.extend(self.layers.remove(&id));
            changed = true;
        }
        self.synced.retain(|id| self.layers.contains_key(id));
        for l in layers {
            let layer = match self.layers.entry(l.id) {
                std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    let (Some(subcompositor), Some(viewporter)) = (&globals.subcompositor, &globals.viewporter) else {
                        return changed;
                    };
                    let surface = globals.compositor.create_surface(&globals.qh, ());
                    let sub = subcompositor.get_subsurface(&surface, parent, &globals.qh, ());
                    let viewport = viewporter.get_viewport(&surface, &globals.qh, ());
                    sub.place_below(parent);
                    let nothing = globals.compositor.create_region(&globals.qh, ());
                    surface.set_input_region(Some(&nothing));
                    nothing.destroy();
                    e.insert(Layer { surface, sub, viewport, size: (0, 0), buffers: Vec::new(), placed: None })
                }
            };
            let size = (l.size.width.0, l.size.height.0);
            if layer.size != size {
                layer.size = size;
                layer.buffers.clear();
            }
            let placed = placement(l, scale);
            if layer.placed == Some(placed) {
                continue;
            }
            changed |= layer.placed.map(|p| p.at) != Some(placed.at);
            layer.placed = Some(placed);
            let (x, y, w, h) = placed.at;
            let [sx, sy, sw, sh] = placed.source;
            if !self.synced.contains(&l.id) {
                layer.sub.set_sync();
                self.synced.push(l.id);
            }
            layer.sub.set_position(x, y);
            layer.viewport.set_source(sx, sy, sw, sh);
            layer.viewport.set_destination(w, h);
            layer.surface.commit();
        }
        changed
    }

    /// Writes `frame` into layer `id`'s surface and shows it, unless a frame of the window's
    /// is due to carry it.
    pub(crate) fn show(&mut self, globals: &Globals, id: u64, frame: MediaFrame<'_>) {
        let Some(layer) = self.layers.get_mut(&id) else { return };
        let (w, h) = layer.size;
        let fits = match frame {
            MediaFrame::Bgra(bgra) => bgra.len() >= (w * h * 4) as usize,
            MediaFrame::Indexed { indices, .. } => indices.len() >= (w * h) as usize,
            MediaFrame::Bgr(bgr) => bgr.len() >= (w * h * 3) as usize,
        };
        if w <= 0 || h <= 0 || !fits || layer.placed.is_none() {
            return;
        }
        let free = match layer.buffers.iter().position(|b| !b.busy.load(Ordering::Acquire)) {
            Some(i) => i,
            None if layer.buffers.len() < MAX_BUFFERS => match Buffer::new(globals, w, h) {
                Some(b) => {
                    layer.buffers.push(b);
                    layer.buffers.len() - 1
                }
                None => return,
            },
            // The compositor holds them all: this frame is skipped.
            None => return,
        };
        let b = &layer.buffers[free];
        // SAFETY: the mapping is `len` bytes, the frame's size, and the compositor has let go of it.
        let dst = unsafe { std::slice::from_raw_parts_mut(b.map, b.len) };
        frame.write_premultiplied(&[], w as usize, h as usize, dst, w as usize * 4);
        b.busy.store(true, Ordering::Release);
        layer.surface.attach(Some(&b.buffer), 0, 0);
        layer.surface.damage(0, 0, i32::MAX, i32::MAX);
        layer.surface.commit();
        if let Some(backend) = layer.surface.backend().upgrade() {
            backend.flush().ok();
        }
    }

    /// After the window's commit: the layers it moved run on their own again.
    pub(crate) fn presented(&mut self) {
        self.gone.clear();
        for id in self.synced.drain(..) {
            if let Some(layer) = self.layers.get(&id) {
                layer.sub.set_desync();
            }
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }
}

/// The surface covers the part of the picture shown, which GPUI only hands over when that
/// part lies on whole surface coordinates.
fn placement(l: &MediaLayer, scale: f32) -> Placement {
    let b = l.bounds;
    let v = b.intersect(&l.clip);
    let (bx, by, bw, bh) = (b.origin.x.0, b.origin.y.0, b.size.width.0.max(f32::EPSILON), b.size.height.0.max(f32::EPSILON));
    let (fw, fh) = (l.size.width.0 as f32, l.size.height.0 as f32);
    // Frame pixels per device pixel.
    let (kx, ky) = (l.source.size.width * fw / bw, l.source.size.height * fh / bh);
    let (sx0, sy0) = (l.source.origin.x * fw, l.source.origin.y * fh);
    let (vx, vy, vw, vh) = (v.origin.x.0, v.origin.y.0, v.size.width.0, v.size.height.0);
    // Rounding must not reach past the buffer, which the compositor treats as a fatal error.
    let (sx, sy) = ((sx0 + (vx - bx) * kx).clamp(0., fw), (sy0 + (vy - by) * ky).clamp(0., fh));
    let source = [sx as f64, sy as f64, (vw * kx).min(fw - sx).max(0.) as f64, (vh * ky).min(fh - sy).max(0.) as f64];
    let at = |p: f32| (p / scale).round() as i32;
    let (x, y) = (at(vx), at(vy));
    Placement { at: (x, y, (at(vx + vw) - x).max(1), (at(vy + vh) - y).max(1)), source }
}

impl Dispatch<wl_buffer::WlBuffer, Arc<AtomicBool>> for WaylandClientStatePtr {
    fn event(
        _: &mut Self,
        _: &wl_buffer::WlBuffer,
        event: wl_buffer::Event,
        busy: &Arc<AtomicBool>,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_buffer::Event::Release = event {
            busy.store(false, Ordering::Release);
        }
    }
}

delegate_noop!(WaylandClientStatePtr: ignore wl_subcompositor::WlSubcompositor);
delegate_noop!(WaylandClientStatePtr: ignore wl_subsurface::WlSubsurface);

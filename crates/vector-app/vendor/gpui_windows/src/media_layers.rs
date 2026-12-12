//! Animated pictures as DirectComposition visuals below the window's swap chain, through holes
//! its drawing punches (rounding, masks and whatever is drawn over them included): each frame
//! is written into the visual's surface, and DWM shows it with no render or present of our own.

use std::collections::HashMap;

use anyhow::Result;
use gpui::{MediaCover, MediaFrame, MediaLayer};
use windows::Win32::{
    Foundation::POINT,
    Graphics::{
        Direct3D11::{D3D11_BOX, ID3D11DeviceContext, ID3D11Texture2D},
        DirectComposition::*,
        Dxgi::Common::{DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM},
    },
};

/// Whether pictures may play on visuals: unless `GPUI_MEDIA_LAYERS=0`.
pub(crate) fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("GPUI_MEDIA_LAYERS").map_or(true, |v| v != "0"))
}

struct Entry {
    /// Clipped to the picture's mask.
    outer: IDCompositionVisual,
    outer_clip: IDCompositionRectangleClip,
    /// The frame, scaled and placed so its shown part fills the bounds.
    content: IDCompositionVisual,
    scale: IDCompositionScaleTransform,
    surface: Option<IDCompositionSurface>,
    size: (i32, i32),
    covers: Vec<MediaCover>,
}

#[derive(Default)]
pub(crate) struct MediaLayers {
    entries: HashMap<u64, Entry>,
    order: Vec<u64>,
    scratch: Vec<u8>,
    /// Changes wait for the next present, so pictures move with the drawing around them.
    pending: bool,
}

impl MediaLayers {
    /// Replaces the shown layers with `layers`, lowest first, all below `chain` (the swap
    /// chain's visual, a child of `root`); committed with the next present.
    pub(crate) fn set(
        &mut self,
        device: &IDCompositionDevice,
        root: &IDCompositionVisual,
        chain: &IDCompositionVisual,
        layers: &[MediaLayer],
    ) -> Result<()> {
        self.entries.retain(|id, e| {
            let keep = layers.iter().any(|l| l.id == *id);
            if !keep {
                // SAFETY: a child of `root`, removed once.
                unsafe { root.RemoveVisual(&e.outer) }.ok();
            }
            keep
        });
        for l in layers {
            if !self.entries.contains_key(&l.id) {
                let e = Self::entry(device)?;
                self.entries.insert(l.id, e);
            }
            let e = self.entries.get_mut(&l.id).expect("inserted above");
            place(e, l)?;
            if e.size != (l.size.width.0, l.size.height.0) {
                e.size = (l.size.width.0, l.size.height.0);
                e.surface = None;
            }
            e.covers = l.covers.clone();
        }
        let order: Vec<u64> = layers.iter().map(|l| l.id).collect();
        if order != self.order {
            // SAFETY: re-adds this module's own visuals under `root`, each once.
            unsafe {
                for id in &self.order {
                    if let Some(e) = self.entries.get(id) {
                        root.RemoveVisual(&e.outer).ok();
                    }
                }
                for id in &order {
                    // Just behind the swap chain: each one over those before it.
                    root.AddVisual(&self.entries[id].outer, false, chain)?;
                }
            }
            self.order = order;
        }
        self.pending = true;
        Ok(())
    }

    fn entry(device: &IDCompositionDevice) -> Result<Entry> {
        // SAFETY: plain DirectComposition object creation and wiring on the window's device.
        unsafe {
            let outer = device.CreateVisual()?;
            let outer_clip = device.CreateRectangleClip()?;
            let content = device.CreateVisual()?;
            let scale = device.CreateScaleTransform()?;
            outer.SetClip(&outer_clip)?;
            content.SetTransform(&scale)?;
            content.SetBitmapInterpolationMode(DCOMPOSITION_BITMAP_INTERPOLATION_MODE_LINEAR)?;
            content.SetBorderMode(DCOMPOSITION_BORDER_MODE_HARD)?;
            outer.AddVisual(&content, false, None::<&IDCompositionVisual>)?;
            Ok(Entry { outer, outer_clip, content, scale, surface: None, size: (0, 0), covers: Vec::new() })
        }
    }

    /// Writes `frame` into layer `id`'s surface; shown at once unless a present is due.
    pub(crate) fn show(&mut self, device: &IDCompositionDevice, context: &ID3D11DeviceContext, id: u64, frame: MediaFrame<'_>) -> Result<()> {
        let Some(e) = self.entries.get_mut(&id) else { return Ok(()) };
        let (w, h) = (e.size.0.max(0) as usize, e.size.1.max(0) as usize);
        let fits = match frame {
            MediaFrame::Bgra(bgra) => bgra.len() >= w * h * 4,
            MediaFrame::Indexed { indices, .. } => indices.len() >= w * h,
            MediaFrame::Bgr(bgr) => bgr.len() >= w * h * 3,
        };
        if w == 0 || h == 0 || !fits {
            return Ok(());
        }
        self.scratch.resize(w * h * 4, 0);
        frame.write_premultiplied(&e.covers, w, h, &mut self.scratch, w * 4);
        // SAFETY: the surface is drawn between BeginDraw and EndDraw, within the box it hands out.
        unsafe {
            if e.surface.is_none() {
                let surface = device.CreateSurface(w as u32, h as u32, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_ALPHA_MODE_PREMULTIPLIED)?;
                e.content.SetContent(&surface)?;
                e.surface = Some(surface);
            }
            let surface = e.surface.as_ref().expect("created above");
            let mut at = POINT::default();
            let texture: ID3D11Texture2D = surface.BeginDraw(None, &mut at)?;
            let (x, y) = (at.x as u32, at.y as u32);
            let area = D3D11_BOX { left: x, top: y, front: 0, right: x + w as u32, bottom: y + h as u32, back: 1 };
            context.UpdateSubresource(&texture, 0, Some(&area as *const D3D11_BOX), self.scratch.as_ptr().cast(), (w * 4) as u32, 0);
            surface.EndDraw()?;
            if !self.pending {
                device.Commit()?;
            }
        }
        Ok(())
    }

    /// After the swap chain's present: the layer changes made for it go out with it.
    pub(crate) fn presented(&mut self, device: &IDCompositionDevice) -> Result<()> {
        if std::mem::take(&mut self.pending) {
            // SAFETY: a commit on the window's device.
            unsafe { device.Commit()? };
        }
        Ok(())
    }

    /// The bottom picture's visual, if any shows.
    pub(crate) fn lowest(&self) -> Option<&IDCompositionVisual> {
        self.order.first().and_then(|id| self.entries.get(id)).map(|e| &e.outer)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The device went: its visuals with it. GPUI places them afresh.
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
        self.pending = false;
    }
}

fn place(e: &Entry, l: &MediaLayer) -> Result<()> {
    let b = l.bounds;
    let (bx, by, bw, bh) = (b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0);
    let (fw, fh) = (l.size.width.0.max(1) as f32, l.size.height.0.max(1) as f32);
    // Frame pixels per window pixel, and where the frame's origin lands.
    let kx = bw / (l.source.size.width * fw).max(f32::EPSILON);
    let ky = bh / (l.source.size.height * fh).max(f32::EPSILON);
    let (ox, oy) = (bx - l.source.origin.x * fw * kx, by - l.source.origin.y * fh * ky);
    // Rounding and opacity are the hole's: the visual shows whole within its bounds and mask.
    let c = l.clip.intersect(&b);
    // SAFETY: property sets on this layer's own objects.
    unsafe {
        e.outer_clip.SetLeft2(c.origin.x.0)?;
        e.outer_clip.SetTop2(c.origin.y.0)?;
        e.outer_clip.SetRight2(c.origin.x.0 + c.size.width.0)?;
        e.outer_clip.SetBottom2(c.origin.y.0 + c.size.height.0)?;
        e.scale.SetScaleX2(kx)?;
        e.scale.SetScaleY2(ky)?;
        e.content.SetOffsetX2(ox)?;
        e.content.SetOffsetY2(oy)?;
    }
    Ok(())
}

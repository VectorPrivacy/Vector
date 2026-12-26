//! Views the window composites below its drawing itself (WebView2 composition controllers):
//! each hosted in a visual under the swap chain's, showing through the hole its frame punches,
//! so whatever is drawn over the hole (rounding, menus) shows over the view. Presses in the hole
//! are forwarded to the view; the wheel stays the window's.

use std::{collections::HashMap, rc::Rc};

use anyhow::Result;
use gpui::{Bounds, CompositedView, NativeView, ScaledPixels};
use windows::{
    Win32::{
        Foundation::POINT,
        Graphics::{
            Direct3D11::{D3D11_BOX, ID3D11DeviceContext, ID3D11Texture2D},
            DirectComposition::*,
            Dxgi::Common::{DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM},
        },
    },
    core::Interface,
};

pub(crate) fn tracing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VECTOR_INLINE_TRACE").is_some_and(|v| v != "0"))
}

struct Entry {
    view: Rc<dyn CompositedView>,
    /// Clipped to the hole's part of the window.
    outer: Option<IDCompositionVisual>,
    clip: Option<IDCompositionRectangleClip>,
    /// The view's own target, at its bounds' origin.
    content: Option<IDCompositionVisual>,
    size: Option<(i32, i32)>,
}

#[derive(Default)]
pub(crate) struct NativeViews {
    entries: HashMap<u32, Entry>,
    shown: Vec<NativeView>,
    /// Views to hand (again) their visual: attached, or rebuilt after a device loss.
    connect: Vec<u32>,
    pending: bool,
    /// The view the pointer is over, told when it leaves.
    pub(crate) inside: Option<u32>,
    /// The view a held button belongs to: it gets every pointer message until the release.
    pub(crate) captured: Option<u32>,
}

/// Opaque black reaching past any window, for the clip above it to cut.
fn backdrop(device: &IDCompositionDevice, context: &ID3D11DeviceContext) -> Result<IDCompositionVisual> {
    const SIDE: u32 = 4;
    let black = [[0u8, 0, 0, 255]; (SIDE * SIDE) as usize];
    // SAFETY: DirectComposition objects on the window's device; the surface is written between
    // BeginDraw and EndDraw, within the box it hands out.
    unsafe {
        let surface = device.CreateSurface(SIDE, SIDE, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_ALPHA_MODE_PREMULTIPLIED)?;
        let mut at = POINT::default();
        let texture: ID3D11Texture2D = surface.BeginDraw(None, &mut at)?;
        let (x, y) = (at.x as u32, at.y as u32);
        let area = D3D11_BOX { left: x, top: y, front: 0, right: x + SIDE, bottom: y + SIDE, back: 1 };
        context.UpdateSubresource(&texture, 0, Some(&area as *const D3D11_BOX), black.as_ptr().cast(), SIDE * 4, 0);
        surface.EndDraw()?;
        let scale = device.CreateScaleTransform()?;
        scale.SetScaleX2(4096.)?;
        scale.SetScaleY2(4096.)?;
        let visual = device.CreateVisual()?;
        visual.SetContent(&surface)?;
        visual.SetTransform(&scale)?;
        visual.SetBitmapInterpolationMode(DCOMPOSITION_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR)?;
        Ok(visual)
    }
}

/// What to tell views once the renderer is free again: a view may call back into the window.
#[derive(Default)]
pub(crate) struct Calls {
    connect: Vec<(Rc<dyn CompositedView>, usize, IDCompositionDevice)>,
    place: Vec<(Rc<dyn CompositedView>, Option<(i32, i32)>)>,
}

impl Calls {
    pub(crate) fn run(self) {
        for (view, visual, device) in self.connect {
            // SAFETY: Commit on the window's own device.
            view.connect(visual as *mut std::ffi::c_void, Box::new(move || unsafe { device.Commit() }.unwrap_or(())));
        }
        for (view, size) in self.place {
            view.place(size);
        }
    }
}

impl NativeViews {
    pub(crate) fn attach(&mut self, id: u32, view: Rc<dyn CompositedView>) {
        self.detach_entry(None, id);
        self.entries.insert(id, Entry { view, outer: None, clip: None, content: None, size: None });
        self.connect.push(id);
    }

    pub(crate) fn detach(&mut self, root: Option<&IDCompositionVisual>, id: u32) {
        self.detach_entry(root, id);
        self.shown.retain(|v| v.id != id);
        self.pending = true;
    }

    fn detach_entry(&mut self, root: Option<&IDCompositionVisual>, id: u32) {
        if let Some(e) = self.entries.remove(&id)
            && let (Some(root), Some(outer)) = (root, &e.outer)
        {
            // SAFETY: a child of `root`, removed once.
            unsafe { root.RemoveVisual(outer) }.ok();
        }
        if self.inside == Some(id) {
            self.inside = None;
        }
        if self.captured == Some(id) {
            self.captured = None;
        }
    }

    /// Builds the visuals of views that have none yet, under every other child of `root`
    /// (`lowest`), and queues handing them over.
    pub(crate) fn build(
        &mut self,
        device: &IDCompositionDevice,
        context: &ID3D11DeviceContext,
        root: &IDCompositionVisual,
        lowest: &IDCompositionVisual,
        calls: &mut Calls,
    ) -> Result<()> {
        for id in std::mem::take(&mut self.connect) {
            let Some(e) = self.entries.get_mut(&id) else { continue };
            // SAFETY: plain DirectComposition object creation and wiring on the window's device.
            unsafe {
                if e.outer.is_none() {
                    let outer = device.CreateVisual()?;
                    let clip = device.CreateRectangleClip()?;
                    let content = device.CreateVisual()?;
                    for side in [IDCompositionRectangleClip::SetLeft2, IDCompositionRectangleClip::SetTop2, IDCompositionRectangleClip::SetRight2, IDCompositionRectangleClip::SetBottom2] {
                        side(&clip, 0.)?;
                    }
                    outer.SetClip(&clip)?;
                    outer.AddVisual(&content, false, None::<&IDCompositionVisual>)?;
                    // Without it the hole shows the desktop until the view's first frame.
                    outer.AddVisual(&backdrop(device, context)?, false, &content)?;
                    root.AddVisual(&outer, false, lowest)?;
                    e.outer = Some(outer);
                    e.clip = Some(clip);
                    e.content = Some(content);
                    e.size = None;
                }
            }
            let content = e.content.as_ref().expect("built above");
            if tracing() {
                eprintln!("[native] built view {id}: visual {:?}", content.as_raw());
            }
            calls.connect.push((e.view.clone(), content.as_raw() as usize, device.clone()));
            self.pending = true;
        }
        Ok(())
    }

    /// Moves each view to its hole and hides those with none.
    pub(crate) fn set(&mut self, views: &[NativeView], calls: &mut Calls) -> Result<()> {
        self.shown = views.iter().filter(|v| self.entries.contains_key(&v.id)).cloned().collect();
        for (id, e) in &mut self.entries {
            let v = self.shown.iter().find(|v| v.id == *id);
            let size = v.map(|v| (v.bounds.size.width.0.round() as i32, v.bounds.size.height.0.round() as i32));
            if let (Some(clip), Some(content)) = (&e.clip, &e.content) {
                let c = v.map_or(Bounds::default(), |v| v.clip);
                let o = v.map_or((0., 0.), |v| (v.bounds.origin.x.0.round(), v.bounds.origin.y.0.round()));
                // SAFETY: property sets on this view's own objects.
                unsafe {
                    clip.SetLeft2(c.origin.x.0)?;
                    clip.SetTop2(c.origin.y.0)?;
                    clip.SetRight2(c.origin.x.0 + c.size.width.0)?;
                    clip.SetBottom2(c.origin.y.0 + c.size.height.0)?;
                    content.SetOffsetX2(o.0)?;
                    content.SetOffsetY2(o.1)?;
                }
            }
            if e.size != size && tracing() {
                eprintln!("[native] view {id}: size {size:?} at {:?} clip {:?}", v.map(|v| v.bounds), v.map(|v| v.clip));
            }
            if e.size != size {
                e.size = size;
                calls.place.push((e.view.clone(), size));
            }
        }
        if self.inside.is_some_and(|id| !self.shown.iter().any(|v| v.id == id)) {
            self.inside = None;
        }
        self.pending = true;
        Ok(())
    }

    /// After the swap chain's present: the moves made for it go out with it.
    pub(crate) fn presented(&mut self, device: &IDCompositionDevice) -> Result<()> {
        if std::mem::take(&mut self.pending) {
            // SAFETY: a commit on the window's device.
            unsafe { device.Commit()? };
        }
        Ok(())
    }

    /// The device went, and its visuals with it: each view is handed new ones.
    pub(crate) fn lost(&mut self) {
        for (id, e) in &mut self.entries {
            e.outer = None;
            e.clip = None;
            e.content = None;
            e.size = None;
            self.connect.push(*id);
        }
        self.pending = false;
    }

    pub(crate) fn needs_build(&self) -> bool {
        !self.connect.is_empty()
    }

    /// The view a pointer message at `at` (device pixels from the client area's top left) goes
    /// to, with `at` in its own pixels: the captured one, else the one whose hole takes it.
    pub(crate) fn target(&self, at: (f32, f32)) -> Option<(u32, Rc<dyn CompositedView>, (i32, i32))> {
        let inside = |b: &Bounds<ScaledPixels>| {
            at.0 >= b.origin.x.0 && at.1 >= b.origin.y.0 && at.0 < b.origin.x.0 + b.size.width.0 && at.1 < b.origin.y.0 + b.size.height.0
        };
        let v = match self.captured {
            Some(id) => self.shown.iter().find(|v| v.id == id)?,
            None => self.shown.iter().find(|v| !v.covered && inside(&v.clip) && !v.over.iter().any(inside))?,
        };
        let e = self.entries.get(&v.id)?;
        let local = ((at.0 - v.bounds.origin.x.0.round()) as i32, (at.1 - v.bounds.origin.y.0.round()) as i32);
        Some((v.id, e.view.clone(), local))
    }

    /// The shown views and what covers them, for tracing.
    pub(crate) fn describe(&self, at: (f32, f32)) -> String {
        let views: Vec<String> = self
            .shown
            .iter()
            .map(|v| format!("view {} clip {:?} over {:?} covered {}", v.id, v.clip, v.over, v.covered))
            .collect();
        format!("target {:?}, captured {:?}, {}", self.target(at).map(|t| (t.0, t.2)), self.captured, views.join("; "))
    }

    pub(crate) fn view(&self, id: u32) -> Option<Rc<dyn CompositedView>> {
        self.entries.get(&id).map(|e| e.view.clone())
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

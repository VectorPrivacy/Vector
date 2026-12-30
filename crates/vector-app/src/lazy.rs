//! A fixed-size slot that lays out and draws what it holds only on or near the screen.

use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    Pixels, Point, Refineable as _, ScrollHandle, Style, StyleRefinement, Window, px, size,
};

/// How far past the window a slot still draws, so it is ready before it scrolls in.
const AHEAD: f32 = 160.;
/// How near a slot's child is built: past [`AHEAD`], so one that draws was built.
const NEAR: f32 = AHEAD + 160.;

thread_local! {
    /// A screen reader is on, so every slot is built for it.
    static READING: Cell<bool> = const { Cell::new(false) };
}

/// Where a slot stands in what `scroll` moves, kept from frame to frame.
#[derive(Clone, Default)]
pub struct Place(Rc<Stood>);

#[derive(Default)]
struct Stood {
    at: Cell<Option<(Pixels, Pixels)>>,
    /// How many frames it has stood there, up to more than any slot waits.
    frames: Cell<u8>,
    /// A [`LazyTall`]'s child has given it its height.
    measured: Cell<bool>,
}

/// A page opens over a few frames, while it fades in: the upper half of the window, the lower,
/// then what lies ahead. One frame of it all is a visible hitch on a slow phone.
const OPENING: f32 = 0.5;

impl Place {
    /// Whether the slot is close enough to the screen to need its child. Until it has been drawn,
    /// it stands no higher than `least` in the page.
    pub fn near(&self, scroll: &ScrollHandle, least: f32) -> bool {
        if READING.get() {
            return true;
        }
        let (at, view) = (scroll.offset().y, scroll.bounds());
        let Some((top, bottom)) = self.0.at.get() else {
            let tall = f32::from(view.size.height);
            return least + f32::from(at) < OPENING * if tall > 0. { tall } else { UNSEEN };
        };
        bottom + at > view.top() - px(NEAR) && top + at < view.bottom() + px(NEAR)
    }
}

impl Place {
    /// [`Self::near`] for a [`lazy_tall`] block, built first on the page's frame `turn`, which
    /// says how tall it is.
    pub fn near_tall(&self, scroll: &ScrollHandle, turn: u8) -> bool {
        let measured = self.0.measured.get();
        READING.get() || (measured && self.near(scroll, 0.)) || (!measured && self.0.frames.get() >= turn)
    }

    /// Notes where the slot stands, returning how many frames it had stood there.
    fn stand(&self, at: Pixels, bounds: &Bounds<Pixels>) -> u8 {
        self.0.at.set(Some((bounds.top() - at, bounds.bottom() - at)));
        self.0.frames.replace(self.0.frames.get().saturating_add(1))
    }

    /// Of `lines` of `pitch` each in the slot, those near the screen: with any it isn't known
    /// for, `unseen`'s worth.
    pub fn lines(&self, scroll: &ScrollHandle, lines: usize, pitch: f32, unseen: f32) -> std::ops::Range<usize> {
        if READING.get() {
            return 0..lines;
        }
        let (top, tall) = match self.0.at.get() {
            Some((top, _)) => (f32::from(scroll.bounds().top() - scroll.offset().y - top) - NEAR, f32::from(scroll.bounds().size.height) + 2. * NEAR),
            None => (0., unseen),
        };
        let line = |y: f32| (y.max(0.) / pitch) as usize;
        line(top).min(lines)..(line(top + tall) + 1).min(lines)
    }
}

/// How big a view is taken to be before its first frame.
pub const UNSEEN: f32 = 1000.;

/// Whether what spans `from` to `from + long` along a row scrolled by `scroll` needs building.
/// A row not drawn yet is taken to show `unseen` of itself and builds nothing past that.
pub fn near_across(scroll: &ScrollHandle, from: f32, long: f32, unseen: f32) -> bool {
    let wide = f32::from(scroll.bounds().size.width);
    let to = if wide > 0. { wide + NEAR } else { unseen };
    let from = from - f32::from(scroll.offset().x).abs();
    READING.get() || (from + long > -NEAR && from < to)
}

/// `style` alone sizes the slot. Not for inside a `gpui::keyed` subtree, whose replay would
/// move a drawing made with the slot empty.
pub fn lazy(style: StyleRefinement, child: AnyElement) -> Lazy {
    Lazy { style, child: Some(child), place: None }
}

/// [`lazy`] whose child is built only where `near` said so; shown without one, it asks for a
/// frame that builds it.
pub fn lazy_near(style: StyleRefinement, child: Option<AnyElement>, place: Option<(Place, ScrollHandle)>) -> Lazy {
    Lazy { style, child, place }
}

pub struct Lazy {
    style: StyleRefinement,
    child: Option<AnyElement>,
    place: Option<(Place, ScrollHandle)>,
}

impl Element for Lazy {
    type RequestLayoutState = ();
    /// Whether the child was drawn.
    type PrepaintState = bool;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.refine(&self.style);
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) -> bool {
        let view = Bounds { origin: Point::default(), size: window.viewport_size() };
        // A screen reader reads what is off screen too.
        let read = window.is_a11y_active();
        READING.set(read);
        let stood = self.place.as_ref().map_or(u8::MAX, |(place, scroll)| place.stand(scroll.offset().y, &bounds));
        if !view.dilate(px(AHEAD)).intersects(&bounds) && !read {
            return false;
        }
        let turn = if bounds.top() < view.size.height * OPENING { 0 } else { 1 + !view.intersects(&bounds) as u8 };
        let later = stood < turn && !read;
        let Some(child) = self.child.as_mut().filter(|_| !later) else {
            // Only what the scroller itself shows: `near` measures from there, so the next frame
            // is sure to build it.
            if !later && !read && !window.content_mask().bounds.intersects(&bounds) {
                return false;
            }
            let owner = window.current_view();
            window.on_next_frame(move |_, cx| cx.notify(owner));
            return false;
        };
        child.layout_as_root(size(AvailableSpace::Definite(bounds.size.width), AvailableSpace::Definite(bounds.size.height)), window, cx);
        child.prepaint_at(bounds.origin, window, cx);
        true
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), shown: &mut bool, window: &mut Window, cx: &mut App) {
        if let Some(child) = self.child.as_mut().filter(|_| *shown) {
            child.paint(window, cx);
        }
    }
}

/// `child`, of whatever height, built only near the screen: away from it, a gap as tall as it
/// last was. Ask [`Place::near_tall`] whether to build it.
pub fn lazy_tall(style: StyleRefinement, place: Place, scroll: ScrollHandle, child: Option<AnyElement>) -> LazyTall {
    LazyTall { style, place, scroll, child }
}

pub struct LazyTall {
    style: StyleRefinement,
    place: Place,
    scroll: ScrollHandle,
    child: Option<AnyElement>,
}

impl Element for LazyTall {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, window: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.refine(&self.style);
        let Some(child) = &mut self.child else {
            let (top, bottom) = self.place.0.at.get().unwrap_or_default();
            style.size.height = (bottom - top).into();
            return (window.request_layout(style, [], cx), ());
        };
        let child = child.request_layout(window, cx);
        (window.request_layout(style, [child], cx), ())
    }

    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, bounds: Bounds<Pixels>, _: &mut (), window: &mut Window, cx: &mut App) {
        let read = window.is_a11y_active();
        READING.set(read);
        self.place.stand(self.scroll.offset().y, &bounds);
        if let Some(child) = &mut self.child {
            self.place.0.measured.set(true);
            child.prepaint(window, cx);
        } else if read || !self.place.0.measured.get() || window.content_mask().bounds.intersects(&bounds) {
            let owner = window.current_view();
            window.on_next_frame(move |_, cx| cx.notify(owner));
        }
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut (), window: &mut Window, cx: &mut App) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

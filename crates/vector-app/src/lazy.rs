//! A fixed-size slot that lays out and draws what it holds only on or near the screen.

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    Pixels, Point, Refineable as _, Style, StyleRefinement, Window, px, size,
};

/// How far past the window a slot still draws, so it is ready before it scrolls in.
const AHEAD: f32 = 160.;

/// `style` alone sizes the slot. Not for inside a `gpui::keyed` subtree, whose replay would
/// move a drawing made with the slot empty.
pub fn lazy(style: StyleRefinement, child: AnyElement) -> Lazy {
    Lazy { style, child }
}

pub struct Lazy {
    style: StyleRefinement,
    child: AnyElement,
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
        let view = Bounds { origin: Point::default(), size: window.viewport_size() }.dilate(px(AHEAD));
        // A screen reader reads what is off screen too.
        let shown = view.intersects(&bounds) || window.is_a11y_active();
        if shown {
            self.child.layout_as_root(size(AvailableSpace::Definite(bounds.size.width), AvailableSpace::Definite(bounds.size.height)), window, cx);
            self.child.prepaint_at(bounds.origin, window, cx);
        }
        shown
    }

    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), shown: &mut bool, window: &mut Window, cx: &mut App) {
        if *shown {
            self.child.paint(window, cx);
        }
    }
}

use crate::{
    AnyElement, App, Bounds, Element, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, Point, Window, point,
};

/// Draws `child` scaled about a point of its box, as CSS `transform: scale()` does: layout and
/// hit testing keep the unscaled box.
pub fn zoom(child: impl IntoElement) -> Zoom {
    Zoom { child: child.into_any_element(), scale: 1., origin: point(0.5, 0.5), opacity: None, shift: Point::default(), shift_rel: point(0., 0.) }
}

/// See [`zoom`].
pub struct Zoom {
    child: AnyElement,
    scale: f32,
    origin: Point<f32>,
    opacity: Option<f32>,
    shift: Point<Pixels>,
    shift_rel: Point<f32>,
}

impl Zoom {
    /// The scale, 1 for none.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// The fixed point, as fractions of the box (`transform-origin`); the centre by default.
    pub fn origin(mut self, x: f32, y: f32) -> Self {
        self.origin = point(x, y);
        self
    }

    /// Moves the drawn subtree by this much (`translate`), its layout left where it is.
    pub fn shift(mut self, x: f32, y: f32) -> Self {
        self.shift = point(crate::px(x), crate::px(y));
        self
    }

    /// Moves the drawn subtree by these shares of its own box (`translate` in %).
    pub fn shift_rel(mut self, x: f32, y: f32) -> Self {
        self.shift_rel = point(x, y);
        self
    }

    /// Fades the whole subtree, as `opacity` would on a wrapping div.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = Some(opacity);
        self
    }

    fn offset(&self, bounds: Bounds<Pixels>) -> Point<Pixels> {
        point(
            self.shift.x + bounds.size.width * self.shift_rel.x,
            self.shift.y + bounds.size.height * self.shift_rel.y,
        )
    }

    /// The scale, shift and opacity to draw with. A spring's last frames differ from rest by less
    /// than shows, yet nothing in them would lie on whole pixels.
    fn drawn(&self, bounds: Bounds<Pixels>, window: &Window) -> (f32, Point<Pixels>, Option<f32>) {
        const UNSEEN: f32 = 1. / 32.;
        let shift = self.offset(bounds);
        let grown = f32::from(bounds.size.width.max(bounds.size.height)) * (self.scale - 1.).abs();
        let moved = f32::from(shift.x.abs().max(shift.y.abs()));
        let rests = (grown + moved) * window.scale_factor() < UNSEEN;
        let (scale, shift) = if rests { (1., Point::default()) } else { (self.scale, shift) };
        (scale, shift, self.opacity.filter(|o| *o < 1. - 1. / 512.))
    }

    fn pivot(&self, bounds: Bounds<Pixels>) -> Point<Pixels> {
        point(
            bounds.origin.x + bounds.size.width * self.origin.x,
            bounds.origin.y + bounds.size.height * self.origin.y,
        )
    }
}

impl Element for Zoom {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<crate::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let pivot = self.pivot(bounds);
        let (scale, shift, opacity) = self.drawn(bounds, window);
        window.with_element_transform(pivot, scale, shift, |window| {
            window.with_element_opacity(opacity, |window| self.child.prepaint(window, cx))
        });
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let pivot = self.pivot(bounds);
        let (scale, shift, opacity) = self.drawn(bounds, window);
        window.with_element_transform(pivot, scale, shift, |window| {
            window.with_element_opacity(opacity, |window| self.child.paint(window, cx))
        });
    }
}

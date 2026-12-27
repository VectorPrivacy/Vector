use std::{
    cell::{Cell, RefCell},
    ops::Range,
    rc::Rc,
    time::Duration,
};

use scheduler::Instant;

use collections::FxHashSet;

use refineable::Refineable;

use crate::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Element, ElementId, EntityId,
    GlobalElementId, InspectorElementId, LayoutId, PaintIndex, Pixels, Point,
    PrepaintStateIndex, Size, scene::Look, window::{Facts, Place}, Style, StyleRefinement, TextStyle, Window,
};

/// A subtree drawn by `build` only when `key` changes, the view drawing it is told its data
/// changed, or the window redraws everything. Otherwise the last drawing is replayed, moved to
/// where the subtree now sits, as a list row that scrolled does. Laid out at `style`, since its
/// contents are not built to measure.
///
/// Hit areas move with the drawing, so listeners must find themselves by hitbox, not by bounds
/// captured when built. A drawing made under the pointer, or with tooltips, deferred draws or
/// text input in it, is replayed only where it was drawn.
pub fn keyed(
    id: impl Into<ElementId>,
    key: u64,
    style: StyleRefinement,
    build: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static,
) -> Keyed {
    Keyed { id: id.into(), key, style, build: Some(Box::new(build)), measure: None, pure: false }
}

/// As [`keyed`], for a list item of any height at `width`: its height is measured when built
/// and kept while it replays. Laid out only as a list lays its items out, during prepaint.
pub fn keyed_measured(
    id: impl Into<ElementId>,
    key: u64,
    width: Pixels,
    build: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static,
) -> Keyed {
    let mut style = StyleRefinement::default();
    style.size.width = Some(width.into());
    Keyed { id: id.into(), key, style, build: Some(Box::new(build)), measure: Some(width), pure: false }
}

type KeyedBuild = Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>;

/// See [`keyed`].
pub struct Keyed {
    id: ElementId,
    key: u64,
    style: StyleRefinement,
    build: Option<KeyedBuild>,
    /// Measured at this width, the height its build lays out to.
    measure: Option<Pixels>,
    pure: bool,
}

impl Keyed {
    /// The key covers everything the build reads: a notify of the root or of a model does not
    /// rebuild it. `Window::refresh` and a notify of an enclosing view still do.
    pub fn pure(mut self) -> Self {
        self.pure = true;
        self
    }

    fn prepaint_kept(
        &self,
        id: &GlobalElementId,
        bounds: Bounds<Pixels>,
        prebuilt: Option<Prebuilt>,
        build: Option<KeyedBuild>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<KeyedDraw> {
        let key = self.key;
        let outer = window.keyed_clip();
        let text_style = window.text_style();
        let (look, input_muted) = (window.look, window.input_muted);
        let mouse = window.mouse_position();
        let may_replay = window.keyed_may_replay_if(self.pure);
        let scale = window.scale_factor();
        let now = cx.background_executor().now();
        window.with_element_state::<KeyedState, _>(id, |state, window| {
            let why = crate::hitch::counting().then(|| {
                state.as_ref().map_or("new", |s| {
                    let by = bounds.origin - s.bounds.origin;
                    if s.spot.drawn.get() + 1 != window.draw_count {
                        "new"
                    } else if !may_replay {
                        window.keyed_refused(self.pure)
                    } else if s.key != key {
                        "changed"
                    } else if s.bounds.size.width != bounds.size.width || (prebuilt.is_none() && s.bounds.size != bounds.size) {
                        "resized"
                    } else if s.text_style != text_style || s.input_muted != input_muted {
                        "style"
                    } else if s.until.is_some_and(|t| now >= t) {
                        "out of date"
                    } else if s.facts.meets(window.facts_changed) {
                        "focus, insets or kind of input"
                    } else if s.moving {
                        "moving"
                    } else if !s.pointer_allows(mouse, by) {
                        "pointer"
                    } else {
                        "part-pixel or pinned"
                    }
                })
            });
            if let Some(mut state) = state.filter(|_| prebuilt.is_none()) {
                let by = bounds.origin - state.bounds.origin;
                // Text sits on whole device pixels; a part-pixel move would blur it.
                let whole = |v: Pixels| ((v.0 * scale) - (v.0 * scale).round()).abs() < 1e-3;
                // From where the last frame has the drawing, which a view around it may have moved.
                let slid = by - state.spot.moved.get();
                let moved = slid != Point::default();
                if may_replay
                    && state.spot.drawn.get() + 1 == window.draw_count
                    && state.key == key
                    && state.bounds.size == bounds.size
                    && state.text_style == text_style
                    && state.input_muted == input_muted
                    // What draws on its own, later, was told how it looked.
                    && (state.look == look || !state.pinned)
                    && !state.moving
                    && !state.facts.meets(window.facts_changed)
                    && state.until.is_none_or(|t| now < t)
                    && state.pointer_allows(mouse, by)
                    && (!moved || (!state.pinned && whole(slid.x) && whole(slid.y)))
                {
                    let start = window.prepaint_index();
                    window.within_outer(outer, |window| {
                        let old = state.spot.prepaint.borrow().clone();
                        window.reuse_prepaint_shifted(old, slid, state.spot.depth.replace(window.keyed_outer.len()));
                        window.replay_places(&mut state.places, by);
                        if let Some(until) = state.until {
                            crate::keyed_for(until.saturating_duration_since(now));
                            window.redraw_when_due(until, cx);
                        }
                    });
                    state.spot.moved.take();
                    cx.entities.extend_accessed(state.accessed_entities.iter().copied());
                    *state.spot.prepaint.borrow_mut() = start..window.prepaint_index();
                    state.spot.drawn.set(window.draw_count);
                    window.next_frame.keyed_prepaint.push(state.spot.clone());
                    state.bounds = bounds;
                    state.extent.origin = state.extent.origin + by;
                    window.reads(state.facts);
                    crate::draw_stats::keyed(true);
                    return (Some(KeyedDraw::Replayed(slid)), state);
                }
            }
            crate::draw_stats::keyed(false);
            if let Some(why) = why {
                crate::hitch::keyed_why(why);
            }
            let start = window.prepaint_index();
            let places = window.places_index();
            let (asks, volatile) = (window.keyed_asks.get(), crate::keyed_volatile_count());
            let mut moving = prebuilt.as_ref().is_some_and(|p| p.moving);
            let held = prebuilt.as_ref().and_then(|p| p.holds);
            let mut facts = prebuilt.as_ref().map_or(Facts::default(), |p| p.facts);
            let read = window.facts_read.take();
            let mut accessed_entities = FxHashSet::default();
            let (prebuilt, build) = (prebuilt.map(|p| {
                accessed_entities = p.accessed;
                p.element
            }), build);
            let ((element, accessed), holds) = crate::holding(|| window.within_outer(outer, |window| window.keyed_root(|window| {
                cx.detect_accessed_entities(|cx| {
                    let mut element = match (prebuilt, build) {
                        (Some(element), _) => element,
                        (None, Some(build)) => {
                            let mut element = sized(build(window, cx), bounds.size.map(Some));
                            element.layout_as_root(Size::<AvailableSpace>::from(bounds.size), window, cx);
                            element
                        }
                        (None, None) => unreachable!("checked above"),
                    };
                    element.prepaint_at(bounds.origin, window, cx);
                    element
                })
            })));
            accessed_entities.extend(accessed);
            moving |= window.keyed_asks.get() != asks || crate::keyed_volatile_count() != volatile;
            facts = facts.and(window.facts_read.get());
            window.facts_read.set(read.and(facts));
            let end = window.prepaint_index();
            let pinned = window.prepaint_pins(&start, &end);
            let extent = window.prepaint_extent(bounds, &start, &end);
            let spot = Rc::new(KeyedSpot {
                drawn: Cell::new(window.draw_count),
                prepaint: RefCell::new(start..end),
                paint: RefCell::default(),
                moved: Cell::default(),
                depth: Cell::new(window.keyed_outer.len() + 1),
            });
            window.next_frame.keyed_prepaint.push(spot.clone());
            let until = held.into_iter().chain(holds).min().map(|time| now + time);
            if let Some(until) = until {
                window.redraw_when_due(until, cx);
            }
            let state = KeyedState {
                key,
                spot,
                bounds,
                text_style,
                look,
                input_muted,
                accessed_entities,
                hovered: extent.contains(&mouse),
                extent,
                pinned,
                moving,
                facts,
                until,
                places: window.places_since(places),
            };
            (Some(KeyedDraw::Built(element)), state)
        })
    }
}

/// Where a keyed subtree's records sit in the last frame that holds them. Shared with that
/// frame, so a cached view reused around it carries them along.
#[derive(Default)]
pub(crate) struct KeyedSpot {
    /// The draw whose frame the ranges are from.
    pub(crate) drawn: Cell<u64>,
    pub(crate) prepaint: RefCell<Range<PrepaintStateIndex>>,
    pub(crate) paint: RefCell<Range<PaintIndex>>,
    /// How far a reuse around it has moved the drawing since its [`KeyedState`] was written.
    pub(crate) moved: Cell<Point<Pixels>>,
    /// How many keyed subtrees hold the drawing, this one included: a view drawn alone sits
    /// outside those it was first drawn in.
    pub(crate) depth: Cell<usize>,
}

/// A measured build, made while laying out: drawn this frame, not replayed.
pub struct Prebuilt {
    element: AnyElement,
    accessed: FxHashSet<EntityId>,
    moving: bool,
    holds: Option<Duration>,
    facts: Facts,
}

struct KeyedState {
    key: u64,
    spot: Rc<KeyedSpot>,
    bounds: Bounds<Pixels>,
    text_style: TextStyle,
    look: Look,
    /// Recorded without its input.
    input_muted: bool,
    accessed_entities: FxHashSet<EntityId>,
    /// Drawn with the pointer over it, so its hover styles may be stale anywhere else.
    hovered: bool,
    /// `bounds` and every hit area drawn in it, where the pointer can hover it.
    extent: Bounds<Pixels>,
    /// Holds what cannot move: tooltips, deferred draws, text input.
    pinned: bool,
    /// Asked for another frame while drawn: it is animating, so it draws afresh.
    moving: bool,
    /// What it read of the window: a change of it draws it afresh.
    facts: Facts,
    /// When what it shows goes out of date: [`crate::keyed_for`].
    until: Option<Instant>,
    /// What it told of their place, and the place last told.
    places: Vec<Place>,
}

impl KeyedState {
    /// Whether the hover it was drawn with is right `by` further on.
    fn pointer_allows(&self, mouse: Point<Pixels>, by: Point<Pixels>) -> bool {
        !self.hovered && !self.extent.contains(&(mouse - by))
    }
}

/// `element` filling `size`, as it would in the slot it was laid out for: as a layout root of
/// its own, a box with no width shrinks to its content.
fn sized(element: AnyElement, size: Size<Option<Pixels>>) -> AnyElement {
    use crate::{IntoElement, ParentElement, Styled};
    let mut boxed = crate::div().flex().flex_col();
    if let Some(w) = size.width {
        boxed = boxed.w(w);
    }
    if let Some(h) = size.height {
        boxed = boxed.h(h);
    }
    boxed.child(element).into_any_element()
}

/// How this frame draws a keyed subtree.
pub enum KeyedDraw {
    /// Built afresh.
    Built(AnyElement),
    /// Replayed from the last frame, moved by this much.
    Replayed(Point<Pixels>),
    /// Drawn plainly, outside the cache, while the inspector picks.
    Plain(AnyElement),
}

impl Element for Keyed {
    type RequestLayoutState = Option<Prebuilt>;
    type PrepaintState = Option<KeyedDraw>;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Option<Prebuilt>) {
        let mut style = Style::default();
        style.refine(&self.style);
        let Some(width) = self.measure else {
            return (window.request_layout(style, None, cx), None);
        };
        let (key, draw_count, changed) = (self.key, window.draw_count, window.facts_changed);
        let now = cx.background_executor().now();
        let kept = window.keyed_may_replay_if(self.pure)
            && id
                .and_then(|id| {
                    window.peek_element_state::<KeyedState, _>(id, |s| {
                        (s.key == key && s.spot.drawn.get() + 1 == draw_count && !s.moving && !s.facts.meets(changed) && s.until.is_none_or(|t| now < t) && s.bounds.size.width == width)
                            .then_some(s.bounds.size.height)
                    })
                })
                .flatten()
                .is_some_and(|height| {
                    style.size.height = height.into();
                    true
                });
        if kept {
            return (window.request_layout(style, None, cx), None);
        }
        let Some(build) = self.build.take() else {
            return (window.request_layout(style, None, cx), None);
        };
        let (asks, volatile) = (window.keyed_asks.get(), crate::keyed_volatile_count());
        let read = window.facts_read.take();
        let (((element, size), accessed), holds) = crate::holding(|| window.keyed_root(|window| {
            cx.detect_accessed_entities(|cx| {
                let mut element = sized(build(window, cx), Size { width: Some(width), height: None });
                let space = Size { width: AvailableSpace::Definite(width), height: AvailableSpace::MinContent };
                let size = element.layout_as_root(space, window, cx);
                (element, size)
            })
        }));
        let moving = window.keyed_asks.get() != asks || crate::keyed_volatile_count() != volatile;
        let facts = window.facts_read.get();
        window.facts_read.set(read.and(facts));
        style.size.height = size.height.into();
        (window.request_layout(style, None, cx), Some(Prebuilt { element, accessed, moving, holds, facts }))
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        prebuilt: &mut Option<Prebuilt>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<KeyedDraw> {
        let prebuilt = prebuilt.take();
        let build = self.build.take();
        if prebuilt.is_none() && build.is_none() {
            return None;
        }
        if window.is_inspector_picking(cx) {
            let mut element = match (prebuilt, build) {
                (Some(p), _) => p.element,
                (None, Some(build)) => {
                    let mut element = sized(build(window, cx), bounds.size.map(Some));
                    element.layout_as_root(Size::<AvailableSpace>::from(bounds.size), window, cx);
                    element
                }
                (None, None) => return None,
            };
            element.prepaint_at(bounds.origin, window, cx);
            return Some(KeyedDraw::Plain(element));
        }
        // Recorded without the scale, shift and fade around it, and shown through them.
        window.with_look(|window, _| self.prepaint_kept(id.unwrap(), bounds, prebuilt, build, window, cx))
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Option<Prebuilt>,
        draw: &mut Option<KeyedDraw>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(draw) = draw.as_mut() else { return };
        if let KeyedDraw::Plain(element) = draw {
            element.paint(window, cx);
            return;
        }
        window.with_look(|window, shown| window.with_element_state::<KeyedState, _>(id.unwrap(), |state, window| {
            let mut state = state.expect("a keyed subtree prepaints before it paints");
            // This frame's clip as painted: a scroller's edge fade joins its mask only in paint.
            let outer = window.content_mask();
            window.keyed_paint(outer, shown, |window| {
                let start = window.paint_index();
                match draw {
                    KeyedDraw::Built(element) => {
                        let (asks, volatile) = (window.keyed_asks.get(), crate::keyed_volatile_count());
                        let read = window.facts_read.take();
                        let ((), accessed) = cx.detect_accessed_entities(|cx| element.paint(window, cx));
                        state.facts = state.facts.and(window.facts_read.get());
                        window.facts_read.set(read.and(state.facts));
                        state.accessed_entities.extend(accessed);
                        let end = window.paint_index();
                        state.pinned |= window.paint_pins(&start, &end);
                        state.moving |= window.keyed_asks.get() != asks || crate::keyed_volatile_count() != volatile;
                    }
                    KeyedDraw::Replayed(by) => {
                        let old = state.spot.paint.borrow().clone();
                        if *by == Point::default() {
                            window.reuse_paint(old);
                        } else {
                            window.reuse_paint_shifted(old, *by);
                        }
                    }
                    KeyedDraw::Plain(_) => {}
                }
                *state.spot.paint.borrow_mut() = start..window.paint_index();
                window.next_frame.keyed_paint.push(state.spot.clone());
            });
            ((), state)
        }))
    }
}

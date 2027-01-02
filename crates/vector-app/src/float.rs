//! The call pill's place: where it was dragged, brought inside the window on every layout. Its
//! width follows the call (the clock, the camera buttons), and the window can shrink under it.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, DispatchPhase, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, SharedString, Size, Style, TouchPhase, Window, div,
    point, prelude::*, px, relative,
};

/// Kept clear on every side.
const MARGIN: f32 = 8.;
/// Below the title strip until it is dragged somewhere.
const DEFAULT_TOP: f32 = 10.;
/// A press that travels less is a tap.
const SLOP: f32 = 4.;

#[derive(Clone, Copy)]
struct Drag {
    start: Point<Pixels>,
    origin: Point<Pixels>,
    moved: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Grab {
    Move(Point<Pixels>),
    Dropped,
    Tap,
}

pub type OnGrab = Rc<dyn Fn(Grab, &mut Window, &mut App)>;

/// One floating pill: its box as last laid out, the room it may move in, and the drag under way.
#[derive(Default)]
pub struct Float {
    pill: Cell<Bounds<Pixels>>,
    room: Cell<Bounds<Pixels>>,
    drag: Cell<Option<Drag>>,
}

/// `size` at `p` or as near as `room` allows; one too big for it keeps its top left in.
fn clamp(p: Point<Pixels>, size: Size<Pixels>, room: Bounds<Pixels>) -> Point<Pixels> {
    point(
        p.x.min(room.right() - size.width).max(room.left()),
        p.y.min(room.bottom() - size.height).max(room.top()),
    )
}

impl Float {
    /// A press on the part that drags.
    pub fn grip(self: &Rc<Self>) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        let float = self.clone();
        move |e, _, _| float.press(e.position)
    }

    /// The finger's half of [`Self::grip`], filling its parent: a touch never makes a mouse drag.
    /// It takes the whole touch, so keep it off the buttons.
    pub fn touch_grip(self: &Rc<Self>, key: impl Into<SharedString>, on: &OnGrab) -> impl IntoElement {
        let (float, on) = (self.clone(), on.clone());
        crate::kit::touch_claim(key, move |phase, at, w, cx| {
            let grab = match phase {
                TouchPhase::Started => {
                    float.press(at);
                    None
                }
                TouchPhase::Moved => float.drag_to(at),
                TouchPhase::Ended => float.release(),
                TouchPhase::Cancelled => float.release().filter(|g| *g != Grab::Tap),
            };
            if let Some(grab) = grab {
                on(grab, w, cx);
            }
        })
    }

    fn press(&self, at: Point<Pixels>) {
        self.drag.set(Some(Drag { start: at, origin: self.pill.get().origin, moved: false }));
    }

    fn drag_to(&self, at: Point<Pixels>) -> Option<Grab> {
        let mut g = self.drag.get()?;
        let delta = at - g.start;
        if !g.moved && f32::from(delta.x).hypot(f32::from(delta.y)) < SLOP {
            return None;
        }
        g.moved = true;
        self.drag.set(Some(g));
        Some(Grab::Move(clamp(g.origin + delta, self.pill.get().size, self.room.get())))
    }

    fn release(&self) -> Option<Grab> {
        self.drag.take().map(|g| if g.moved { Grab::Dropped } else { Grab::Tap })
    }

    /// `body` at `pos` (window coordinates), or centred under the title strip, never past an edge
    /// of its parent less the top `chrome`. It takes its own size up to that room.
    pub fn place(self: &Rc<Self>, pos: Option<Point<Pixels>>, chrome: f32, body: impl IntoElement, on: OnGrab) -> AnyElement {
        let child = div().absolute().flex().flex_col().max_w_full().max_h_full().p(px(MARGIN)).child(body).into_any_element();
        div()
            .absolute()
            .top(px(chrome))
            .left_0()
            .right_0()
            .bottom_0()
            .child(Placed { float: self.clone(), pos, child, on })
            .into_any_element()
    }

    fn moved(&self, e: &MouseMoveEvent) -> Option<Grab> {
        // Released where the window could not hear it.
        if e.pressed_button != Some(MouseButton::Left) {
            return self.release().filter(|g| *g == Grab::Dropped);
        }
        self.drag_to(e.position)
    }

    /// Always listening: a press lands between paints, and its release must still end it.
    fn listen(self: &Rc<Self>, on: &OnGrab, window: &mut Window) {
        let float = self.clone();
        window.on_mouse_event(move |_: &MouseDownEvent, phase, _, _| {
            // Before the grip's own press: one left over from a pill that went away mid-drag.
            if phase == DispatchPhase::Capture {
                float.drag.set(None);
            }
        });
        let (float, act) = (self.clone(), on.clone());
        window.on_hover_change(move |e: &MouseMoveEvent, phase, w, cx| {
            if phase == DispatchPhase::Bubble
                && let Some(grab) = float.moved(e)
            {
                act(grab, w, cx);
            }
        });
        let (float, act) = (self.clone(), on.clone());
        window.on_mouse_event(move |_: &MouseUpEvent, phase, w, cx| {
            if phase == DispatchPhase::Bubble
                && let Some(grab) = float.release()
            {
                act(grab, w, cx);
            }
        });
    }
}

struct Placed {
    float: Rc<Float>,
    pos: Option<Point<Pixels>>,
    child: AnyElement,
    on: OnGrab,
}

impl Element for Placed {
    type RequestLayoutState = LayoutId;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, LayoutId) {
        let child = self.child.request_layout(window, cx);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [child], cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (outer, margin) = (window.layout_bounds(*child), px(MARGIN));
        let room = bounds.inset(margin);
        let size = outer.inset(margin).size;
        let want = self
            .pos
            .unwrap_or_else(|| point(room.center().x - size.width / 2., bounds.top() + px(DEFAULT_TOP)));
        let at = clamp(want, size, room).map(|v| v.round());
        self.float.room.set(room);
        self.float.pill.set(Bounds::new(at, size));
        let offset = at - point(margin, margin) - outer.origin;
        window.with_element_offset(offset, |window| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut LayoutId,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.float.listen(&self.on, window);
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext, size};

    const CHROME: f32 = 32.;

    struct Root {
        float: Rc<Float>,
        pos: Option<Point<Pixels>>,
        size: Size<Pixels>,
        taps: usize,
        drops: usize,
    }

    impl Render for Root {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let app = cx.entity().downgrade();
            let on: OnGrab = Rc::new(move |g, _, cx| {
                app.update(cx, |root, cx| {
                    match g {
                        Grab::Move(p) => root.pos = Some(p),
                        Grab::Dropped => root.drops += 1,
                        Grab::Tap => root.taps += 1,
                    }
                    cx.notify();
                })
                .ok();
            });
            let body = div()
                .min_h_0()
                .max_w_full()
                .w(self.size.width)
                .h(self.size.height)
                .on_mouse_down(MouseButton::Left, self.float.grip())
                .child(div().relative().size_full().child(self.float.touch_grip("grip", &on)));
            div().relative().size_full().child(self.float.place(self.pos, CHROME, body, on))
        }
    }

    fn open(cx: &mut TestAppContext, w: f32, pos: Option<(f32, f32)>) -> (gpui::Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = cx.add_window_view(|_, _| Root {
            float: Rc::default(),
            pos: pos.map(|(x, y)| point(px(x), px(y))),
            size: size(px(w), px(48.)),
            taps: 0,
            drops: 0,
        });
        cx.simulate_resize(size(px(1000.), px(700.)));
        cx.run_until_parked();
        (root, cx)
    }

    fn at(root: &gpui::Entity<Root>, cx: &mut VisualTestContext) -> (f32, f32, f32, f32) {
        cx.run_until_parked();
        let b = root.read_with(cx, |r, _| r.float.pill.get());
        (b.left().into(), b.top().into(), b.right().into(), b.bottom().into())
    }

    #[gpui::test]
    fn a_shrunk_window_carries_it_in_and_a_grown_one_gives_its_place_back(cx: &mut TestAppContext) {
        let (root, cx) = open(cx, 420., Some((560., 600.)));
        assert_eq!(at(&root, cx), (560., 600., 980., 648.));
        cx.simulate_resize(size(px(700.), px(500.)));
        assert_eq!(at(&root, cx), (272., 444., 692., 492.));
        cx.simulate_resize(size(px(1000.), px(700.)));
        assert_eq!(at(&root, cx), (560., 600., 980., 648.));
    }

    #[gpui::test]
    fn one_that_grows_at_an_edge_grows_inwards(cx: &mut TestAppContext) {
        let (root, cx) = open(cx, 240., Some((752., 644.)));
        assert_eq!(at(&root, cx), (752., 644., 992., 692.));
        root.update(cx, |r, cx| {
            r.size = size(px(420.), px(400.));
            cx.notify();
        });
        assert_eq!(at(&root, cx), (572., 292., 992., 692.));
    }

    #[gpui::test]
    fn a_place_kept_from_another_screen_is_brought_in(cx: &mut TestAppContext) {
        let (root, cx) = open(cx, 420., Some((3000., 2000.)));
        assert_eq!(at(&root, cx), (572., 644., 992., 692.));
        root.update(cx, |r, cx| {
            r.pos = Some(point(px(-500.), px(-500.)));
            cx.notify();
        });
        assert_eq!(at(&root, cx), (8., CHROME + 8., 428., CHROME + 56.));
    }

    #[gpui::test]
    fn one_bigger_than_the_window_takes_the_room_there_is(cx: &mut TestAppContext) {
        let (root, cx) = open(cx, 420., None);
        assert_eq!(at(&root, cx), (290., CHROME + 10., 710., CHROME + 58.));
        root.update(cx, |r, _| r.size.height = px(900.));
        cx.simulate_resize(size(px(385.), px(575.)));
        assert_eq!(at(&root, cx), (8., CHROME + 8., 377., 567.));
    }

    #[gpui::test]
    fn right_to_left_keeps_the_same_place(cx: &mut TestAppContext) {
        gpui::set_layout_rtl(true);
        let (root, cx) = open(cx, 420., Some((100., 100.)));
        let kept = at(&root, cx);
        cx.simulate_resize(size(px(450.), px(700.)));
        let shrunk = at(&root, cx);
        gpui::set_layout_rtl(false);
        assert_eq!(kept, (100., 100., 520., 148.));
        assert_eq!(shrunk, (22., 100., 442., 148.));
    }

    #[gpui::test]
    fn a_drag_stops_at_the_edges_and_a_tap_moves_nothing(cx: &mut TestAppContext) {
        let (root, cx) = open(cx, 420., Some((100., 100.)));
        let (left, none) = (MouseButton::Left, Modifiers::default());
        let p = |x: f32, y: f32| point(px(x), px(y));
        cx.simulate_mouse_down(p(120., 120.), left, none);
        cx.simulate_mouse_up(p(121., 121.), left, none);
        assert_eq!(at(&root, cx), (100., 100., 520., 148.));
        // Picked up and put down where it was, it has not crept.
        for _ in 0..3 {
            cx.simulate_mouse_down(p(120., 120.), left, none);
            cx.simulate_mouse_move(p(150., 150.), left, none);
            cx.simulate_mouse_move(p(120., 120.), left, none);
            cx.simulate_mouse_up(p(120., 120.), left, none);
        }
        assert_eq!(at(&root, cx), (100., 100., 520., 148.));
        cx.simulate_mouse_down(p(120., 120.), left, none);
        cx.simulate_mouse_move(p(5000., 5000.), left, none);
        assert_eq!(at(&root, cx), (572., 644., 992., 692.));
        cx.simulate_mouse_move(p(-5000., -5000.), left, none);
        assert_eq!(at(&root, cx), (8., CHROME + 8., 428., CHROME + 56.));
        cx.simulate_mouse_up(p(-5000., -5000.), left, none);
        assert_eq!(root.read_with(cx, |r, _| (r.taps, r.drops)), (1, 4));
    }

    #[gpui::test]
    fn a_finger_drags_it_and_a_still_one_taps(cx: &mut TestAppContext) {
        use gpui::{TouchEvent, TouchId};
        let (root, cx) = open(cx, 420., Some((100., 100.)));
        let finger = |cx: &mut VisualTestContext, phase, x: f32, y: f32| {
            cx.simulate_event(TouchEvent { id: TouchId(1), phase, position: point(px(x), px(y)), ..Default::default() });
            cx.run_until_parked();
        };
        finger(cx, TouchPhase::Started, 120., 120.);
        finger(cx, TouchPhase::Ended, 121., 121.);
        assert_eq!(at(&root, cx), (100., 100., 520., 148.));
        finger(cx, TouchPhase::Started, 120., 120.);
        finger(cx, TouchPhase::Moved, 150., 220.);
        finger(cx, TouchPhase::Moved, 220., 320.);
        finger(cx, TouchPhase::Ended, 220., 320.);
        assert_eq!(at(&root, cx), (200., 300., 620., 348.));
        finger(cx, TouchPhase::Started, 220., 320.);
        finger(cx, TouchPhase::Cancelled, 220., 320.);
        assert_eq!(root.read_with(cx, |r, _| (r.taps, r.drops)), (1, 1));
    }

    #[gpui::test]
    fn a_release_it_never_heard_lets_go(cx: &mut TestAppContext) {
        let (root, cx) = open(cx, 420., Some((100., 100.)));
        let none = Modifiers::default();
        let p = |x: f32, y: f32| point(px(x), px(y));
        cx.simulate_mouse_down(p(120., 120.), MouseButton::Left, none);
        cx.simulate_mouse_move(p(220., 220.), MouseButton::Left, none);
        assert_eq!(at(&root, cx), (200., 200., 620., 248.));
        cx.simulate_mouse_move(p(400., 400.), None, none);
        cx.simulate_mouse_move(p(500., 500.), None, none);
        assert_eq!(at(&root, cx), (200., 200., 620., 248.));
        assert_eq!(root.read_with(cx, |r, _| (r.taps, r.drops)), (0, 1));
    }
}

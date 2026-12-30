//! A scrollbar over a scrolling list, in the chat bar's look: drag the thumb, or press the track
//! to jump. It is painted after the list has laid out, so it never trails a frame behind.

use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{App, Bounds, DispatchPhase, HitboxBehavior, MouseButton, Pixels, Point, ScrollHandle, SharedString, Window, div, point, px, size};

use crate::theme::*;

const MIN_THUMB: f32 = 32.;
/// The track's gap from the list's ends.
const INSET: f32 = 4.;
/// A finger's margin above and below the thumb.
const HANDLE_SLOP: f32 = 10.;

#[derive(Default)]
pub struct ListBar {
    /// While held: the pointer's offset into the thumb.
    grab: Cell<Option<f32>>,
    hover: Cell<bool>,
}

/// The thumb's height and place on a `track`, for a view `view` tall scrolled `at` of `max`.
fn thumb(track: f32, view: f32, max: f32, at: f32) -> Option<(f32, f32)> {
    if max <= 1. || track <= MIN_THUMB {
        return None;
    }
    let h = (track * view / (view + max)).max(MIN_THUMB);
    Some((h, (track - h) * (at / max).clamp(0., 1.)))
}

/// The scroll that puts the thumb's top at `top`.
fn scroll_for(track: f32, h: f32, max: f32, top: f32) -> f32 {
    (top / (track - h).max(1.)).clamp(0., 1.) * max
}

struct Geometry {
    track: Bounds<Pixels>,
    h: f32,
    top: f32,
    max: f32,
}

impl Geometry {
    fn of(handle: &ScrollHandle, track: Bounds<Pixels>) -> Option<Self> {
        let max = f32::from(handle.max_offset().y);
        let (h, top) = thumb(f32::from(track.size.height), f32::from(handle.bounds().size.height), max, -f32::from(handle.offset().y))?;
        Some(Self { track, h, top, max })
    }

    fn y(&self, at: Point<Pixels>) -> f32 {
        f32::from(at.y - self.track.top())
    }

    fn on_thumb(&self, y: f32) -> bool {
        y >= self.top && y <= self.top + self.h
    }

    fn scroll_to(&self, handle: &ScrollHandle, top: f32) {
        let y = scroll_for(f32::from(self.track.size.height), self.h, self.max, top);
        handle.set_offset(point(handle.offset().x, px(-y)));
    }
}

/// Lays over the right edge of `handle`'s list: place it in a `relative` box the size of the list,
/// after the list.
pub fn list_bar(id: &'static str, handle: &ScrollHandle, bar: &Rc<ListBar>) -> impl IntoElement {
    let (handle, bar) = (handle.clone(), bar.clone());
    let key = SharedString::from(id);
    div().absolute().top(px(INSET)).bottom(px(INSET)).right_0().w(px(22.)).child(
        gpui::canvas(
            {
                let (handle, bar) = (handle.clone(), bar.clone());
                move |b, window, _| {
                    let touch = cfg!(target_os = "android") || window.last_input_was_touch();
                    let g = Geometry::of(&handle, b);
                    let hitbox = g.as_ref().map(|g| {
                        if touch {
                            // A thumb scrolling the list often runs down its edge: only the handle takes a finger.
                            let w = px(36.);
                            let x = if window.mirrored() { b.left() } else { b.right() - w };
                            let at = point(x, b.top() + px(g.top - HANDLE_SLOP));
                            window.insert_hitbox(Bounds::new(at, size(w, px(g.h + HANDLE_SLOP * 2.))), HitboxBehavior::Normal)
                        } else {
                            // The wheel still reaches the list.
                            window.insert_hitbox(b, HitboxBehavior::BlockMouseExceptScroll)
                        }
                    });
                    if g.is_none() {
                        bar.grab.set(None);
                    }
                    (g, hitbox, touch)
                }
            },
            move |_, (g, hitbox, touch), window, _| {
                let Some(g) = g else { return };
                let lit = bar.hover.get() || bar.grab.get().is_some();
                let w = px(if lit { 8. } else { 6. });
                // Within the rows' 8px margin, clear of their highlight.
                let gap = px(if lit { 0. } else { 1. });
                let x = if window.mirrored() { g.track.left() + gap } else { g.track.right() - gap - w };
                let rect = Bounds::new(point(x, g.track.top() + px(g.top)), size(w, px(g.h)));
                window.paint_quad(gpui::fill(rect, white_a(if lit { 0.4 } else { 0.22 })).corner_radii(px(3.)));

                let view = window.current_view();
                let g = Rc::new(g);
                if touch {
                    let (handle, bar, g) = (handle.clone(), bar.clone(), g.clone());
                    let on = move |phase, at: Point<Pixels>, _: &mut Window, cx: &mut App| {
                        match phase {
                            gpui::TouchPhase::Started => bar.grab.set(Some(g.y(at) - g.top)),
                            gpui::TouchPhase::Moved => {
                                if let Some(grab) = bar.grab.get() {
                                    g.scroll_to(&handle, g.y(at) - grab);
                                }
                            }
                            gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled => bar.grab.set(None),
                        }
                        cx.notify(view);
                    };
                    crate::kit::hear_touch(key.clone(), hitbox, true, true, Rc::new(on), window);
                    return;
                }
                let Some(hitbox) = hitbox else { return };
                window.on_mouse_event({
                    let (handle, bar, g, hitbox) = (handle.clone(), bar.clone(), g.clone(), hitbox.clone());
                    move |e: &gpui::MouseDownEvent, phase, window, cx| {
                        if phase != DispatchPhase::Bubble || e.button != MouseButton::Left || !hitbox.is_hovered(window) {
                            return;
                        }
                        let y = g.y(e.position);
                        // On the thumb: held where it was taken. On the track: centred under the pointer.
                        let grab = if g.on_thumb(y) { y - g.top } else { g.h / 2. };
                        bar.grab.set(Some(grab));
                        g.scroll_to(&handle, y - grab);
                        window.prevent_default();
                        cx.stop_propagation();
                        cx.notify(view);
                    }
                });
                window.on_mouse_event({
                    let (handle, bar, g) = (handle.clone(), bar.clone(), g.clone());
                    move |e: &gpui::MouseMoveEvent, phase, window, cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        // A release the window never saw ends the drag too.
                        if bar.grab.get().is_some() && e.pressed_button != Some(MouseButton::Left) {
                            bar.grab.set(None);
                            cx.notify(view);
                        }
                        if let Some(grab) = bar.grab.get() {
                            g.scroll_to(&handle, g.y(e.position) - grab);
                            cx.notify(view);
                        }
                        let over = hitbox.is_hovered(window);
                        if bar.hover.replace(over) != over {
                            cx.notify(view);
                        }
                    }
                });
                window.on_mouse_event(move |e: &gpui::MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble && e.button == MouseButton::Left && bar.grab.take().is_some() {
                        cx.notify(view);
                    }
                });
            },
        )
        .size_full(),
    )
}

#[cfg(test)]
mod tests {
    use gpui::{Context, Modifiers, PlatformInput, Render, TestAppContext, TouchEvent, TouchId, TouchPhase, VisualTestContext};

    use super::*;

    struct Probe {
        scroll: ScrollHandle,
        bar: Rc<ListBar>,
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let rows = (0..100).map(|_| div().flex_shrink_0().h(px(40.)));
            div()
                .relative()
                .w(px(200.))
                .h(px(408.))
                .flex()
                .flex_col()
                .child(div().id("list").flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.scroll).flex().flex_col().children(rows))
                .child(list_bar("probe-bar", &self.scroll, &self.bar))
        }
    }

    fn probe(cx: &mut TestAppContext) -> (ScrollHandle, &mut VisualTestContext) {
        let scroll = ScrollHandle::new();
        let held = scroll.clone();
        let (_, cx) = cx.add_window_view(|_, _| Probe { scroll: held, bar: Default::default() });
        cx.run_until_parked();
        (scroll, cx)
    }

    fn at(scroll: &ScrollHandle) -> f32 {
        -f32::from(scroll.offset().y)
    }

    #[test]
    fn thumb_and_scroll_agree() {
        assert_eq!(thumb(400., 408., 0., 0.), None, "nothing to scroll, no bar");
        let (h, top) = thumb(400., 408., 3592., 1796.).unwrap();
        assert!((h - 40.8).abs() < 0.01);
        assert!((scroll_for(400., h, 3592., top) - 1796.).abs() < 0.01);
        assert_eq!(thumb(400., 408., 1_000_000., 0.).unwrap().0, MIN_THUMB);
        assert_eq!(scroll_for(400., h, 3592., 999.), 3592.);
        assert_eq!(scroll_for(400., h, 3592., -999.), 0.);
    }

    #[gpui::test]
    fn the_pointer_drags_the_list_and_jumps_on_the_track(cx: &mut TestAppContext) {
        let (scroll, cx) = probe(cx);
        let (x, none) = (px(190.), Modifiers::default());
        cx.simulate_mouse_down(point(x, px(14.)), MouseButton::Left, none);
        assert_eq!(at(&scroll), 0., "taking the thumb moves nothing");
        cx.simulate_mouse_move(point(x, px(194.)), MouseButton::Left, none);
        let dragged = at(&scroll);
        assert!(dragged > 1700. && dragged < 1900., "{dragged}");
        cx.simulate_mouse_up(point(x, px(194.)), MouseButton::Left, none);
        cx.simulate_mouse_move(point(x, px(300.)), None, none);
        assert_eq!(at(&scroll), dragged, "let go, the list stays");
        cx.simulate_mouse_down(point(x, px(403.)), MouseButton::Left, none);
        assert_eq!(at(&scroll), 3592.);
    }

    fn swipe(cx: &mut VisualTestContext, from: Point<Pixels>, down: f32) {
        let steps = [(TouchPhase::Started, 0.), (TouchPhase::Moved, down / 2.), (TouchPhase::Moved, down), (TouchPhase::Ended, down)];
        for (phase, by) in steps {
            cx.update(|window, cx| {
                let position = point(from.x, from.y + px(by));
                let touch = TouchEvent { id: TouchId(1), phase, position, predicted_position: None, force: None, time: None };
                window.dispatch_event(PlatformInput::Touch(touch), cx);
            });
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn a_finger_drags_only_by_the_handle(cx: &mut TestAppContext) {
        let (scroll, cx) = probe(cx);
        // The first touch turns the bar to its touch layout.
        swipe(cx, point(px(20.), px(200.)), 0.);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();

        scroll.set_offset(Point::default());
        swipe(cx, point(px(20.), px(14.)), 180.);
        assert_eq!(at(&scroll), 0., "a swipe off the handle is the list's");

        swipe(cx, point(px(190.), px(14.)), 180.);
        assert!(at(&scroll) > 1700., "{}", at(&scroll));
    }
}

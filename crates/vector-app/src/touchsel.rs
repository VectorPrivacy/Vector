//! A finger's way around a text selection: a handle under each end and a bar of what can be done
//! with it, drawn over whatever holds the text.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{App, AvailableSpace, Bounds, Corners, Pixels, Point, SharedString, TouchPhase, Window, canvas, div, point, prelude::*, px, size};

/// Whether selections are worked by finger: a pointer drags the text itself and has its keys.
pub(crate) fn touch() -> bool {
    #[cfg(test)]
    if FORCE.get() {
        return true;
    }
    #[cfg(feature = "devctl")]
    if std::env::var_os("VECTOR_TOUCH").is_some() {
        return true;
    }
    cfg!(target_os = "android")
}

#[cfg(test)]
thread_local!(static FORCE: Cell<bool> = const { Cell::new(false) });

#[cfg(test)]
pub(crate) fn force_touch() {
    FORCE.set(true);
}

const KNOB: f32 = 10.;
const REACH: f32 = 46.;
const GAP: f32 = 8.;

/// Where a selection is this frame, in window coordinates.
pub struct Ends {
    /// The bottom of the edge before the first selected character, if it is on screen.
    pub start: Option<Point<Pixels>>,
    /// The bottom of the edge after the last one.
    pub end: Option<Point<Pixels>>,
    /// The height of a line, to aim a dragged handle back at its text.
    pub line: Pixels,
    /// Everything selected that is on screen.
    pub area: Bounds<Pixels>,
    /// Where the text shows: handles outside it are not drawn.
    pub within: Bounds<Pixels>,
    /// Where the bar may sit.
    pub space: Bounds<Pixels>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Grip {
    Start,
    End,
}

pub type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// The bar's buttons, and the one that opens the style editor out of it.
pub struct Actions {
    pub plain: Vec<(SharedString, Act)>,
    pub style: Option<(SharedString, Act)>,
}

/// Where a bar sits, shown or not, and its labels' side padding.
#[derive(Clone, Copy)]
pub struct Spot {
    pub at: Bounds<Pixels>,
    pub pad: f32,
}

/// Label paddings, widest first: a language with long words gets a tighter bar.
const PADS: [f32; 4] = [14., 11., 8., 5.];

/// A handle's finger: which one, its phase, and the point of the text it now points at.
pub type Drag = Rc<dyn Fn(Grip, TouchPhase, Point<Pixels>, &mut Window, &mut App)>;

thread_local! {
    /// The finger's offset from the text its handle points at, while one is held.
    static HELD: Cell<Option<(&'static str, Point<Pixels>)>> = const { Cell::new(None) };
    static BARS: RefCell<Vec<(&'static str, Bounds<Pixels>)>> = const { RefCell::new(Vec::new()) };
    static SPOTS: RefCell<Vec<(&'static str, Spot)>> = const { RefCell::new(Vec::new()) };
}

/// Where the overlay `key` last placed its bar, drawn or held back.
pub fn spot(key: &str) -> Option<Spot> {
    SPOTS.with_borrow(|b| b.iter().find(|(k, _)| *k == key).map(|(_, s)| *s))
}

/// Whether `at` is on the bar the overlay `key` last drew.
pub fn covers(key: &str, at: Point<Pixels>) -> bool {
    BARS.with_borrow(|b| b.iter().any(|(k, r)| *k == key && r.contains(&at)))
}

fn claim_key(key: &str, grip: Grip) -> SharedString {
    let end = if grip == Grip::Start { "start" } else { "end" };
    format!("{key}-{end}").into()
}

fn finger(key: &'static str, grip: Grip, drag: Drag, tip: Point<Pixels>) -> impl Fn(TouchPhase, Point<Pixels>, &mut Window, &mut App) {
    move |phase, at, window, cx| {
        if phase == TouchPhase::Started {
            HELD.set(Some((key, tip - at)));
        }
        let Some((_, off)) = HELD.get().filter(|h| h.0 == key) else { return };
        if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            HELD.set(None);
            window.refresh();
        }
        drag(grip, phase, at + off, window, cx);
    }
}

/// The handles (when `drag` moves them) and the bar of `actions` for the selection `ends` finds.
/// Without `shown` the bar is placed but not drawn: something stands in for it.
/// `key` tells one overlay's fingers from another's, so it is one per place text is selected.
pub fn overlay(
    key: &'static str,
    ends: impl Fn(Bounds<Pixels>, &mut Window, &mut App) -> Option<Ends> + 'static,
    actions: Actions,
    shown: bool,
    drag: Option<Drag>,
) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let mut drawn = Vec::new();
            let mut knobs = Vec::new();
            BARS.with_borrow_mut(|b| b.retain(|(k, _)| *k != key));
            let found = ends(bounds, window, cx);
            let mut put = |mut el: gpui::AnyElement, at: Point<Pixels>, room: gpui::Size<AvailableSpace>, window: &mut Window, cx: &mut App| {
                el.layout_as_root(room, window, cx);
                el.prepaint_at(at, window, cx);
                drawn.push(el);
            };
            let square = |side: f32| size(AvailableSpace::Definite(px(side)), AvailableSpace::Definite(px(side)));
            if let Some(drag) = &drag {
                for grip in [Grip::Start, Grip::End] {
                    // Heard even once the handle has scrolled away from under the finger.
                    let held = found.as_ref().and_then(|e| if grip == Grip::Start { e.start } else { e.end });
                    let tip = held.map_or_else(Point::default, |p| p - point(px(0.), found.as_ref().map_or(px(0.), |e| e.line / 2.)));
                    let follow = crate::kit::touch_follow(claim_key(key, grip), finger(key, grip, drag.clone(), tip));
                    put(div().size_full().child(follow).into_any_element(), bounds.origin, square(0.), window, cx);
                    let (Some(p), Some(e)) = (held, found.as_ref()) else { continue };
                    let slack = e.within.dilate(px(1.));
                    if !slack.contains(&(p - point(px(0.), e.line / 2.))) {
                        continue;
                    }
                    let side = if grip == Grip::Start { -KNOB } else { KNOB };
                    let centre = p + point(px(side), px(KNOB));
                    knobs.push((grip, centre));
                    let claim = crate::kit::touch_claim(claim_key(key, grip), finger(key, grip, drag.clone(), tip));
                    let el = div().relative().size(px(REACH)).child(claim).into_any_element();
                    put(el, centre - point(px(REACH / 2.), px(REACH / 2.)), square(REACH), window, cx);
                }
            }
            if let Some(e) = found.filter(|e| HELD.get().is_none_or(|h| h.0 != key) && e.area.intersects(&e.within)) {
                let mut fit = |pad: f32| {
                    let mut bar = bar(&actions, pad).into_any_element();
                    let need = bar.layout_as_root(size(AvailableSpace::MaxContent, AvailableSpace::MaxContent), window, cx);
                    (bar, need, pad)
                };
                let room = e.space.size.width - px(GAP * 2.);
                let mut fitted = fit(PADS[0]);
                for pad in &PADS[1..] {
                    if fitted.1.width <= room {
                        break;
                    }
                    fitted = fit(*pad);
                }
                let (mut bar, need, pad) = fitted;
                let under = if drag.is_some() { px(KNOB * 2. + GAP) } else { px(GAP) };
                let at = place(e.area, need, e.space, under);
                let at = Bounds::new(at, need);
                SPOTS.with_borrow_mut(|b| {
                    b.retain(|(k, _)| *k != key);
                    b.push((key, Spot { at, pad }));
                });
                if shown {
                    bar.prepaint_at(at.origin, window, cx);
                    BARS.with_borrow_mut(|b| b.push((key, at)));
                    drawn.push(bar);
                }
            }
            (knobs, drawn)
        },
        move |_, (knobs, drawn), window, cx| {
            for (grip, centre) in knobs {
                // A round knob with its one square corner touching the text.
                let r = px(KNOB);
                let square = px(0.);
                let corners = Corners {
                    top_left: if grip == Grip::End { square } else { r },
                    top_right: if grip == Grip::Start { square } else { r },
                    bottom_right: r,
                    bottom_left: r,
                };
                let knob = Bounds::new(centre - point(r, r), size(r * 2., r * 2.));
                window.paint_quad(gpui::fill(knob, crate::theme::c(crate::theme::ACCENT)).corner_radii(corners));
            }
            for mut el in drawn {
                el.paint(window, cx);
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Centred over the selection, else under it, else held at the top of the space.
fn place(area: Bounds<Pixels>, need: gpui::Size<Pixels>, space: Bounds<Pixels>, under: Pixels) -> Point<Pixels> {
    let gap = px(GAP);
    let x = (area.center().x - need.width / 2.).min(space.right() - need.width - gap).max(space.left() + gap);
    let above = area.top() - need.height - gap;
    let below = area.bottom() + under;
    let y = if above >= space.top() + gap {
        above
    } else if below + need.height <= space.bottom() - gap {
        below
    } else {
        space.top() + gap
    };
    point(x, y)
}

fn bar(actions: &Actions, pad: f32) -> impl IntoElement {
    div()
        .id("selection-bar")
        .rounded(px(RADIUS))
        .bg(crate::theme::c(BG))
        .border_1()
        .border_color(crate::theme::c(EDGE))
        .shadow_lg()
        .occlude()
        .role(gpui::Role::Toolbar)
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(face(actions, pad))
}

pub const RADIUS: f32 = 12.;
pub const BG: u32 = 0x1e1e1e;
pub const EDGE: u32 = 0x393b3c;

/// The bar's buttons without its box.
pub fn face(actions: &Actions, pad: f32) -> impl IntoElement + use<> {
    let button = |i: usize, (label, act): &(SharedString, Act)| {
        let act = act.clone();
        div()
            .id(("selection-act", i))
            .px(px(pad))
            .h(px(36.))
            .flex()
            .items_center()
            .rounded(px(8.))
            .text_size(px(14.))
            .whitespace_nowrap()
            .text_color(crate::theme::c(0xffffff))
            .role(gpui::Role::Button)
            .aria_label(label.clone())
            .active(|d| d.bg(crate::theme::c(0x393b3c)))
            .on_click(move |_, window, cx| act(window, cx))
            .child(label.clone())
    };
    div()
        .flex()
        .items_center()
        .px(px(4.))
        .h(px(42.))
        .children(actions.plain.iter().enumerate().map(|(i, a)| button(i, a)))
        .children(actions.style.as_ref().map(|a| {
            button(actions.plain.len(), a)
                .ml(px(4.))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(crate::theme::c(crate::theme::ACCENT))
                .bg(crate::theme::ta(crate::theme::ACCENT, 0.14))
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    #[test]
    fn the_bar_sits_over_the_selection_and_inside_the_space() {
        let space = rect(0., 0., 360., 700.);
        let need = size(px(200.), px(44.));
        assert_eq!(place(rect(100., 300., 100., 20.), need, space, px(28.)), point(px(50.), px(248.)));
        // No room above: under the handles.
        assert_eq!(place(rect(100., 20., 100., 20.), need, space, px(28.)), point(px(50.), px(68.)));
        // At either edge it stays on screen.
        assert_eq!(place(rect(0., 300., 20., 20.), need, space, px(28.)).x, px(8.));
        assert_eq!(place(rect(340., 300., 20., 20.), need, space, px(28.)).x, px(152.));
        // A selection filling the screen.
        assert_eq!(place(rect(0., 10., 360., 690.), need, space, px(28.)).y, px(8.));
    }
}

/// Fingers on a real field: the recogniser, the handles and the bar, end to end.
#[cfg(test)]
mod field_tests {
    use super::*;
    use crate::composer::TextInput;
    use gpui::{Context, Entity, Focusable as _, PlatformInput, Render, TestAppContext, TouchEvent, TouchId, VisualTestContext};

    struct Root(Entity<TextInput>, Pixels);

    impl Render for Root {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().pt(self.1).px(px(40.)).text_size(px(16.)).child(self.0.clone())
        }
    }

    fn send(cx: &mut VisualTestContext, phase: TouchPhase, at: Point<Pixels>) {
        cx.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::Touch(TouchEvent { id: TouchId(1), phase, position: at, predicted_position: None, force: None, time: None }),
                cx,
            );
        });
        cx.run_until_parked();
    }

    fn tap(cx: &mut VisualTestContext, at: Point<Pixels>) {
        send(cx, TouchPhase::Started, at);
        send(cx, TouchPhase::Ended, at);
    }

    fn open(cx: &mut TestAppContext) -> (Entity<TextInput>, &mut VisualTestContext) {
        FORCE.set(true);
        cx.update(crate::composer::bind_keys);
        let (root, cx) = cx.add_window_view(|_, cx| Root(cx.new(|cx| TextInput::new("", cx)), px(300.)));
        cx.simulate_resize(size(px(400.), px(700.)));
        let input = root.read_with(cx, |r, _| r.0.clone());
        input.update(cx, |i, cx| i.set_text("hello brave new world", cx));
        cx.run_until_parked();
        (input, cx)
    }

    fn picked(input: &Entity<TextInput>, cx: &mut VisualTestContext) -> String {
        input.read_with(cx, |i, _| i.selection_for_test())
    }

    #[gpui::test]
    fn a_double_tap_then_a_dragged_handle_and_copy(cx: &mut TestAppContext) {
        let (input, cx) = open(cx);
        let on_brave = input.read_with(cx, |i, _| i.point_for_test(8));
        tap(cx, on_brave);
        tap(cx, on_brave);
        assert_eq!(picked(&input, cx), "brave");

        // The end handle hangs under the selection's last edge.
        let (end, line) = input.read_with(cx, |i, _| i.end_for_test());
        let knob = end + point(px(KNOB), px(KNOB));
        let far = input.read_with(cx, |i, _| i.point_for_test(21));
        send(cx, TouchPhase::Started, knob);
        for step in 1..=8 {
            let t = step as f32 / 8.;
            send(cx, TouchPhase::Moved, point(knob.x + (far.x + px(40.) - knob.x) * t, knob.y + px(4.) * t));
        }
        send(cx, TouchPhase::Ended, point(far.x + px(40.), knob.y + px(4.)));
        assert_eq!(picked(&input, cx), "brave new world", "line {line:?}");

        // Copy is on the bar over it.
        let bar = BARS.with_borrow(|b| b.iter().find(|(k, _)| *k == "field-sel").map(|(_, r)| *r)).expect("no bar");
        assert!(bar.bottom() < end.y, "the bar covers the text");
        let mut x = bar.left() + px(6.);
        while x < bar.right() && cx.read_from_clipboard().is_none() {
            tap(cx, point(x, bar.center().y));
            x += px(24.);
            if picked(&input, cx).is_empty() {
                break;
            }
        }
        // The first action is Cut.
        assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some("brave new world"));
    }

    #[gpui::test]
    fn cut_takes_the_selection_while_the_keyboard_composes_another_word(cx: &mut TestAppContext) {
        let (input, cx) = open(cx);
        cx.update(|window, cx| {
            input.update(cx, |i, cx| {
                gpui::EntityInputHandler::replace_and_mark_text_in_range(i, Some(16..21), "world", None, window, cx);
            })
        });
        cx.run_until_parked();
        let on_brave = input.read_with(cx, |i, _| i.point_for_test(8));
        tap(cx, on_brave);
        tap(cx, on_brave);
        let bar = BARS.with_borrow(|b| b.iter().find(|(k, _)| *k == "field-sel").map(|(_, r)| *r)).expect("no bar");
        tap(cx, point(bar.left() + px(20.), bar.center().y));
        assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some("brave"));
        assert_eq!(input.read_with(cx, |i, _| i.text().to_string()), "hello  new world");
        cx.update(|window, cx| assert!(input.read(cx).focus_handle(cx).is_focused(window)));

        // And Paste, over a selection made with a word composing.
        cx.update(|window, cx| {
            input.update(cx, |i, cx| {
                gpui::EntityInputHandler::replace_and_mark_text_in_range(i, Some(11..16), "world", None, window, cx);
            })
        });
        cx.run_until_parked();
        let on_hello = input.read_with(cx, |i, _| i.point_for_test(2));
        cx.executor().advance_clock(std::time::Duration::from_secs(1));
        tap(cx, on_hello);
        tap(cx, on_hello);
        assert_eq!(picked(&input, cx), "hello");
        let bar = BARS.with_borrow(|b| b.iter().find(|(k, _)| *k == "field-sel").map(|(_, r)| *r)).expect("no bar");
        let mut x = bar.left() + px(20.);
        // Cut, Copy, then Paste: walk the bar until the clipboard's word lands.
        while x < bar.right() && !input.read_with(cx, |i, _| i.text().starts_with("brave")) {
            if x > bar.left() + bar.size.width * 0.4 {
                tap(cx, point(x, bar.center().y));
            }
            x += px(12.);
        }
        assert_eq!(input.read_with(cx, |i, _| i.text().to_string()), "brave  new world");
        cx.update(|window, cx| assert!(input.read(cx).focus_handle(cx).is_focused(window)));
    }

    #[gpui::test]
    fn paste_from_the_held_menu_keeps_the_field(cx: &mut TestAppContext) {
        let (input, cx) = open(cx);
        input.update(cx, |i, cx| i.set_text("", cx));
        cx.run_until_parked();
        cx.write_to_clipboard(gpui::ClipboardItem::new_string("bravo".into()));
        let spot = point(px(100.), px(308.));
        tap(cx, spot);
        send(cx, TouchPhase::Started, spot);
        cx.executor().advance_clock(std::time::Duration::from_secs(1));
        cx.run_until_parked();
        send(cx, TouchPhase::Ended, spot);
        // Rows: Cut, Copy, Paste: walk down the menu until the word lands.
        for step in 1..20 {
            if !input.read_with(cx, |i, _| i.text().is_empty()) {
                break;
            }
            tap(cx, spot + point(px(30.), px(12. * step as f32)));
        }
        assert_eq!(input.read_with(cx, |i, _| i.text().to_string()), "bravo");
        cx.update(|window, cx| assert!(input.read(cx).focus_handle(cx).is_focused(window)));
    }

    #[gpui::test]
    fn the_start_handle_crosses_the_end_one(cx: &mut TestAppContext) {
        let (input, cx) = open(cx);
        let on_brave = input.read_with(cx, |i, _| i.point_for_test(8));
        tap(cx, on_brave);
        tap(cx, on_brave);
        let (start, _) = input.read_with(cx, |i, _| i.start_for_test());
        let knob = start + point(px(-KNOB), px(KNOB));
        let far = input.read_with(cx, |i, _| i.point_for_test(21));
        send(cx, TouchPhase::Started, knob);
        for step in 1..=12 {
            let t = step as f32 / 12.;
            send(cx, TouchPhase::Moved, point(knob.x + (far.x + px(40.) - knob.x) * t, knob.y));
        }
        send(cx, TouchPhase::Ended, point(far.x + px(40.), knob.y));
        // Past the other handle it carries on as the end.
        assert_eq!(picked(&input, cx), " new world");
    }

    /// A field with colours, `brave` picked by finger.
    fn styled(cx: &mut TestAppContext, wide: f32, tall: f32) -> (Entity<TextInput>, &mut VisualTestContext) {
        FORCE.set(true);
        cx.update(crate::composer::bind_keys);
        let (root, cx) = cx.add_window_view(|_, cx| Root(cx.new(|cx| TextInput::new("", cx).decorated().format_bar()), px(300.)));
        cx.simulate_resize(size(px(wide), px(tall)));
        let input = root.read_with(cx, |r, _| r.0.clone());
        input.update(cx, |i, cx| {
            i.set_colors(Some(true));
            i.set_text("hello brave new world", cx)
        });
        cx.run_until_parked();
        let on_brave = input.read_with(cx, |i, _| i.point_for_test(8));
        tap(cx, on_brave);
        tap(cx, on_brave);
        assert_eq!(picked(&input, cx), "brave");
        (input, cx)
    }

    /// Lets the morph run out.
    fn settle(input: &Entity<TextInput>, cx: &mut VisualTestContext) {
        for _ in 0..10 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            input.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
    }

    fn unfold(input: &Entity<TextInput>, cx: &mut VisualTestContext) -> Bounds<Pixels> {
        let bar = spot("field-sel").expect("no bar").at;
        tap(cx, point(bar.right() - px(20.), bar.center().y));
        settle(input, cx);
        input.read_with(cx, |i, _| i.fmt_stands_for_test()).expect("Style opened nothing")
    }

    fn text(input: &Entity<TextInput>, cx: &mut VisualTestContext) -> String {
        input.read_with(cx, |i, _| i.text().to_string())
    }

    #[gpui::test]
    fn style_opens_the_editor_and_a_finger_colours_with_it(cx: &mut TestAppContext) {
        let (input, cx) = styled(cx, 360., 700.);
        let card = unfold(&input, cx);
        assert!(card.left() >= px(0.) && card.right() <= px(360.) && card.top() >= px(0.), "{card:?}");
        assert!(!BARS.with_borrow(|b| b.iter().any(|(k, _)| *k == "field-sel")), "both bars at once");

        // The first swatch paints; the selection, its words and the keyboard stay.
        tap(cx, card.origin + point(px(28.), px(28.)));
        let painted = text(&input, cx);
        assert!(painted.starts_with("hello <color") && painted.ends_with("</color> new world"), "{painted}");
        assert_eq!(input.read_with(cx, |i, _| i.words_for_test()), "brave");
        cx.update(|window, cx| assert!(input.read(cx).focus_handle(cx).is_focused(window)));

        // Bold goes around the colour, and off again.
        let bold = point(card.left() + px(26.), card.bottom() - px(22.));
        tap(cx, bold);
        assert_eq!(text(&input, cx), painted.replace("<color", "**<color").replace("</color>", "</color>**"));
        tap(cx, bold);
        assert_eq!(text(&input, cx), painted);

        // Back folds the editor first, then drops the selection.
        let back = |cx: &mut VisualTestContext| cx.update(|w, cx| input.update(cx, |i, cx| i.collapse_selection(w, cx)));
        assert!(back(cx));
        settle(&input, cx);
        assert_eq!(input.read_with(cx, |i, _| i.words_for_test()), "brave");
        assert!(BARS.with_borrow(|b| b.iter().any(|(k, _)| *k == "field-sel")), "the bar never came back");
        assert!(back(cx));
        assert_eq!(picked(&input, cx), "");
        assert!(!back(cx));
    }

    #[gpui::test]
    fn the_editor_fits_a_small_phone_over_its_keyboard(cx: &mut TestAppContext) {
        for (wide, tall) in [(320., 480.), (360., 440.), (412., 900.)] {
            let (input, cx) = styled(cx, wide, tall);
            let card = unfold(&input, cx);
            let (top, _) = input.read_with(cx, |i, _| i.start_for_test());
            assert!(card.left() >= px(0.) && card.right() <= px(wide) && card.top() >= px(0.) && card.bottom() <= top.y, "{wide}x{tall}: {card:?}");
        }
    }

    #[gpui::test]
    fn the_editor_follows_the_field_when_the_keyboard_goes(cx: &mut TestAppContext) {
        let (input, cx) = styled(cx, 360., 900.);
        let before = unfold(&input, cx);
        cx.update(|window, cx| {
            let root = window.root::<Root>().flatten().expect("no root");
            root.update(cx, |r, cx| {
                r.1 = px(600.);
                cx.notify();
            });
        });
        cx.run_until_parked();
        assert!(input.read_with(cx, |i, _| i.fmt_strayed_for_test()), "nothing asks for the card to be placed again");
        settle(&input, cx);
        let after = input.read_with(cx, |i, _| i.fmt_stands_for_test()).expect("the card went");
        assert_eq!(after.bottom() - before.bottom(), px(300.));
        assert!(!input.read_with(cx, |i, _| i.fmt_strayed_for_test()));
    }

    #[gpui::test]
    fn the_keyboard_never_sees_a_colours_tags(cx: &mut TestAppContext) {
        use gpui::EntityInputHandler as _;
        let (input, cx) = styled(cx, 360., 700.);
        input.update(cx, |i, cx| i.set_text("say <color #ff0000>red</color> now", cx));
        cx.run_until_parked();
        let red = crate::theme::c(0xff0000);
        assert_eq!(input.read_with(cx, |i, _| i.drawn_for_test()), [(4, gpui::white()), (3, red), (4, gpui::white())]);
        cx.update(|window, cx| {
            input.update(cx, |i, cx| {
                let mut got = None;
                assert_eq!(i.text_for_range(0..usize::MAX, &mut got, window, cx).as_deref(), Some("say red now"));
                // A suggestion swaps the coloured word and keeps its colour.
                i.replace_text_in_range(Some(4..7), "crimson", window, cx);
                assert_eq!(i.text(), "say <color #ff0000>crimson</color> now");
                i.replace_text_in_range(Some(0..3), "said", window, cx);
                assert_eq!(i.text(), "said <color #ff0000>crimson</color> now");
                // Emptied, the colour goes with its last letter.
                i.replace_text_in_range(Some(5..12), "", window, cx);
                assert_eq!(i.text(), "said  now");
            })
        });
    }
}

/// Fingers on message text: two messages in a list-like column, as the timeline lays them.
#[cfg(test)]
mod message_tests {
    use super::*;
    use crate::inline::{Atom, Kind, Look, inline};
    use crate::select;
    use gpui::{Context, MouseButton, MouseDownEvent, PlatformInput, Render, TestAppContext, TouchEvent, TouchId, VisualTestContext};

    struct Root;

    impl Render for Root {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            select::next_pass();
            let look = Look::new("Rubik", 16., 24., gpui::white()); // i18n-exempt: font name
            let say = |at: u64, text: &'static str| {
                let key = select::Key { at, msg: at, path: [1, 0, 0, 0] };
                inline(vec![Atom::Text { text: text.into(), look: look.clone(), kind: Kind::Plain }], look.clone()).selectable(key)
            };
            let me = cx.entity();
            let changed = me.clone();
            div()
                .size_full()
                .relative()
                .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, window, cx| {
                    if select::press(e.position, e.click_count, window) == Some(true) {
                        me.update(cx, |_, cx| cx.notify());
                    }
                })
                .child(div().absolute().top(px(200.)).left(px(40.)).w(px(320.)).flex().flex_col().gap(px(40.)).child(say(1, "first message here")).child(say(2, "second one")))
                .child(select::fingers(move |cx| changed.update(cx, |_, cx| cx.notify()), |_| {}))
        }
    }

    fn send(cx: &mut VisualTestContext, phase: TouchPhase, at: Point<Pixels>) {
        cx.update(|window, cx| {
            window.dispatch_event(
                PlatformInput::Touch(TouchEvent { id: TouchId(1), phase, position: at, predicted_position: None, force: None, time: None }),
                cx,
            );
        });
        cx.run_until_parked();
    }

    fn tap(cx: &mut VisualTestContext, at: Point<Pixels>) {
        send(cx, TouchPhase::Started, at);
        send(cx, TouchPhase::Ended, at);
    }

    #[gpui::test]
    fn a_double_tap_then_a_handle_into_the_next_message_and_copy(cx: &mut TestAppContext) {
        FORCE.set(true);
        select::reset();
        let (_, cx) = cx.add_window_view(|_, _| Root);
        cx.simulate_resize(size(px(400.), px(700.)));
        cx.run_until_parked();
        let word = point(px(48.), px(212.));
        tap(cx, word);
        tap(cx, word);
        assert_eq!(select::text().as_deref(), Some("first"));

        let (_, end, line, _) = cx.update(|window, _| select::edges(window)).unwrap();
        let knob = end.unwrap() + point(px(KNOB), px(KNOB));
        // Down onto the second message, at its far end: the finger rides below the text it picks.
        let target = point(px(350.), px(200.) + line + px(40.) + line / 2.);
        let off = point(knob.x - end.unwrap().x, knob.y - (end.unwrap().y - line / 2.));
        send(cx, TouchPhase::Started, knob);
        for step in 1..=10 {
            let t = step as f32 / 10.;
            send(cx, TouchPhase::Moved, knob + point((target.x + off.x - knob.x) * t, (target.y + off.y - knob.y) * t));
        }
        send(cx, TouchPhase::Ended, target + off);
        assert_eq!(select::text().as_deref(), Some("first message here\n\nsecond one"));

        let bar = BARS.with_borrow(|b| b.iter().find(|(k, _)| *k == "message-sel").map(|(_, r)| *r)).expect("no bar");
        tap(cx, point(bar.left() + px(20.), bar.center().y));
        assert_eq!(cx.read_from_clipboard().and_then(|c| c.text()).as_deref(), Some("first message here\n\nsecond one"));
        assert!(!select::selected());
    }
}

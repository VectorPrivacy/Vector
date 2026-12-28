//! The controller part of the Keybinds page: the controller drawn with what each control does,
//! lit as it is held, and the buttons that can be set. Shown only while one is connected.

use gpui::{
    AnyElement, AnyView, App, AppContext, Bounds, Context, Entity, FontWeight, IntoElement, PathBuilder, Pixels, Point, Render,
    SharedString, Window, canvas, div, point, prelude::*, px,
};

use super::binds::{button_name, mask_name};
use super::pointer::{Pointer, Shared};
use super::*;
use crate::theme::{ACCENT, c, white_a};

struct Panel {
    pointer: Entity<Pointer>,
}

/// The one panel, redrawn as the controller changes.
pub fn panel(cx: &mut App) -> AnyView {
    let pointer = cursor(cx);
    if let Some(view) = cx.global::<Shared>().panel.clone() {
        return view;
    }
    let view: AnyView = cx
        .new(|cx| {
            cx.observe(&pointer, |_, _, cx| cx.notify()).detach();
            Panel { pointer: pointer.clone() }
        })
        .into();
    cx.global_mut::<Shared>().panel = Some(view.clone());
    view
}

const W: f32 = 560.;
const H: f32 = 272.;
/// Narrower windows list the buttons without the drawing.
const ROOM: f32 = 1100.;

/// A control's callout: its button, where the words go, and the way there.
struct Call {
    bit: u16,
    label: (f32, f32),
    path: &'static [(f32, f32)],
}

const fn call(bit: u16, label: (f32, f32), path: &'static [(f32, f32)]) -> Call {
    Call { bit, label, path }
}

/// The sticks have no button bit of their own here.
const LEFT_STICK: u16 = L3;
const RIGHT_STICK: u16 = R3;
const LT: u16 = 1 << 14;
const RT: u16 = 1 << 15;

const LEFT_COLUMN: f32 = 0.;
const RIGHT_COLUMN: f32 = 432.;

const CALLS: [Call; 13] = [
    call(LT, (LEFT_COLUMN, 30.), &[(132., 30.), (170., 30.), (188., 32.)]),
    call(LB, (LEFT_COLUMN, 62.), &[(132., 62.), (170., 58.), (184., 56.)]),
    call(LEFT_STICK, (LEFT_COLUMN, 112.), &[(132., 112.), (190., 112.)]),
    call(UP, (LEFT_COLUMN, 196.), &[(132., 196.), (180., 196.), (229., 164.)]),
    call(VIEW, (170., 8.), &[(220., 18.), (256., 94.)]),
    call(START, (290., 8.), &[(340., 18.), (304., 94.)]),
    call(RT, (RIGHT_COLUMN, 30.), &[(428., 30.), (390., 30.), (372., 32.)]),
    call(RB, (RIGHT_COLUMN, 62.), &[(428., 62.), (390., 58.), (376., 56.)]),
    call(X, (RIGHT_COLUMN, 94.), &[(428., 94.), (410., 76.), (330., 76.), (325., 99.)]),
    call(Y, (RIGHT_COLUMN, 120.), &[(428., 120.), (400., 90.), (356., 90.)]),
    call(B, (RIGHT_COLUMN, 148.), &[(428., 148.), (412., 112.), (379., 112.)]),
    call(A, (RIGHT_COLUMN, 178.), &[(428., 178.), (390., 134.), (357., 134.)]),
    call(RIGHT_STICK, (RIGHT_COLUMN, 208.), &[(428., 208.), (400., 182.), (330., 162.)]),
];

fn what(bit: u16, binds: &Binds) -> Option<SharedString> {
    match bit {
        A => Some(crate::t::keys_pad_click()),
        LEFT_STICK => Some(crate::t::keys_pad_move()),
        RIGHT_STICK => Some(crate::t::keys_pad_scroll()),
        LT => Some(crate::t::keys_pad_slow()),
        RT => Some(crate::t::keys_pad_fast()),
        UP => Some(crate::t::keys_pad_arrows()),
        _ => binds.single(bit).map(PadAction::label),
    }
}

fn line(window: &mut Window, o: Point<Pixels>, points: &[(f32, f32)], width: f32, color: gpui::Hsla) {
    let at = |p: (f32, f32)| o + point(px(p.0), px(p.1));
    let mut b = PathBuilder::stroke(px(width));
    b.move_to(at(points[0]));
    points[1..].iter().for_each(|&p| b.line_to(at(p)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

/// The controller's outline: flat across the top, a grip down each side.
fn body(window: &mut Window, o: Point<Pixels>, mut b: PathBuilder, color: gpui::Hsla) {
    let at = |x: f32, y: f32| o + point(px(x), px(y));
    // Each curve: where it ends, then its two controls.
    let curves = [
        ((370., 58.), (240., 46.), (320., 46.)),
        ((418., 138.), (400., 66.), (408., 98.)),
        ((408., 240.), (434., 200.), (438., 232.)),
        ((336., 196.), (382., 248.), (366., 196.)),
        ((224., 196.), (300., 196.), (260., 196.)),
        ((152., 240.), (194., 196.), (178., 248.)),
        ((142., 138.), (122., 232.), (126., 200.)),
        ((190., 58.), (152., 98.), (160., 66.)),
    ];
    b.move_to(at(190., 58.));
    for (to, a, z) in curves {
        b.cubic_bezier_to(at(to.0, to.1), at(a.0, a.1), at(z.0, z.1));
    }
    b.close();
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn piece(x: f32, y: f32, w: f32, h: f32, lit: bool) -> gpui::Div {
    div()
        .absolute()
        .left(px(x - w / 2.))
        .top(px(y - h / 2.))
        .w(px(w))
        .h(px(h))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(if lit { c(ACCENT) } else { white_a(0.22) })
        .bg(if lit { c(ACCENT) } else { c(0x202020) })
        .text_size(px(10.))
        .font_weight(FontWeight::BOLD)
        .text_color(if lit { c(0x000000) } else { white_a(0.8) })
}

fn drawing(pad: Pad, binds: &Binds) -> AnyElement {
    let held = |bit: u16| match bit {
        LT => pad.lt > 0.,
        RT => pad.rt > 0.,
        LEFT_STICK => pad.left != [0.; 2] || pad.buttons & L3 != 0,
        RIGHT_STICK => pad.right != [0.; 2] || pad.buttons & R3 != 0,
        UP => pad.buttons & (UP | DOWN | LEFT | RIGHT) != 0,
        _ => pad.buttons & bit != 0,
    };
    let lit: Vec<bool> = CALLS.iter().map(|call| held(call.bit)).collect();
    let shapes = lit.clone();
    let art = canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            let o = bounds.origin;
            body(window, o, PathBuilder::fill(), c(0x141414));
            body(window, o, PathBuilder::stroke(px(1.5)), white_a(0.18));
            for (call, lit) in CALLS.iter().zip(&shapes) {
                line(window, o, call.path, 1., if *lit { c(ACCENT) } else { white_a(0.16) });
            }
        },
    )
    .absolute()
    .size_full();
    let name = |bit: u16| button_name(bit, pad.kind);
    let stick = |x: f32, y: f32, tilt: [f32; 2], lit: bool| {
        [piece(x, y, 40., 40., false), piece(x + tilt[0] * 8., y + tilt[1] * 8., 24., 24., lit)]
    };
    let [trigger_l, trigger_r] = if matches!(pad.kind, Kind::PlayStation | Kind::Deck) { ["L2", "R2"] } else if pad.kind == Kind::Nintendo { ["ZL", "ZR"] } else { ["LT", "RT"] }; // i18n-exempt: names printed on controllers
    let cross = |x: f32, y: f32, w: f32, h: f32, lit: bool| piece(x, y, w, h, lit).rounded(px(3.));
    let mut el = div()
        .relative()
        .w(px(W))
        .h(px(H))
        .child(art)
        .child(piece(208., 30., 40., 18., pad.lt > 0.).child(trigger_l))
        .child(piece(352., 30., 40., 18., pad.rt > 0.).child(trigger_r))
        .child(piece(208., 56., 52., 14., held(LB)).child(name(LB)))
        .child(piece(352., 56., 52., 14., held(RB)).child(name(RB)))
        .child(piece(256., 98., 20., 11., held(VIEW)))
        .child(piece(304., 98., 20., 11., held(START)))
        .children(stick(214., 112., pad.left, held(LEFT_STICK)))
        .children(stick(314., 162., pad.right, held(RIGHT_STICK)))
        .child(cross(246., 162., 12., 36., false))
        .child(cross(246., 162., 36., 12., false))
        .child(cross(246., 150., 12., 12., held(UP) && pad.buttons & UP != 0))
        .child(cross(246., 174., 12., 12., pad.buttons & DOWN != 0))
        .child(cross(234., 162., 12., 12., pad.buttons & LEFT != 0))
        .child(cross(258., 162., 12., 12., pad.buttons & RIGHT != 0))
        .child(piece(346., 134., 22., 22., held(A)).child(name(A)))
        .child(piece(368., 112., 22., 22., held(B)).child(name(B)))
        .child(piece(324., 112., 22., 22., held(X)).child(name(X)))
        .child(piece(346., 90., 22., 22., held(Y)).child(name(Y)));
    for (call, lit) in CALLS.iter().zip(lit) {
        let Some(text) = what(call.bit, binds) else { continue };
        let (x, y) = call.label;
        let top = y == 8.;
        el = el.child(
            div()
                .absolute()
                .left(px(x))
                .top(px(y - 9.))
                .w(px(if top { 100. } else { 128. }))
                .h(px(18.))
                .flex()
                .items_center()
                .map(|d| if top { d.justify_center() } else if x == LEFT_COLUMN { d.justify_end() } else { d })
                .text_size(px(11.5))
                .whitespace_nowrap()
                .text_color(if lit { c(ACCENT) } else { white_a(0.75) })
                .child(text),
        );
    }
    div().flex().justify_center().child(el).into_any_element()
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (pad, binds, recording) = {
            let (pad, binds, recording) = self.pointer.read(cx).state();
            (pad, binds.clone(), recording)
        };
        if pad.kind == Kind::None {
            return div().into_any_element();
        }
        let pointer = self.pointer.clone();
        let change = move |f: fn(&mut Binds, PadAction), action: PadAction| {
            let pointer = pointer.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                cx.stop_propagation();
                pointer.update(cx, |p, cx| p.rebind(|b| f(b, action), cx));
            }
        };
        let small = |text: SharedString| {
            div().h(px(22.)).px(px(8.)).flex().items_center().rounded(px(5.)).border_1().border_color(white_a(0.3)).text_size(px(11.)).text_color(white_a(0.75)).child(text)
        };
        let mut col = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .mt(px(14.))
                    .mb(px(4.))
                    .flex()
                    .justify_between()
                    .items_center()
                    .child(div().text_size(px(12.)).font_weight(FontWeight::BOLD).text_color(white_a(0.4)).child(crate::t::keys_pad_title().to_uppercase()))
                    .when(binds != Binds::default(), |d| {
                        let pointer = self.pointer.clone();
                        d.child(
                            small(crate::t::keys_pad_reset())
                                .id("pad-reset")
                                .cursor_pointer()
                                .hover(|d| d.bg(white_a(0.06)))
                                .on_click(move |_, _, cx| pointer.update(cx, |p, cx| p.rebind(|b| *b = Binds::default(), cx))),
                        )
                    }),
            )
            .child(div().mb(px(6.)).text_size(px(13.)).text_color(white_a(0.4)).child(crate::t::keys_pad_hint()));
        if f32::from(window.viewport_size().width) >= ROOM {
            col = col.child(drawing(pad, &binds));
        }
        for (i, action) in PadAction::ALL.into_iter().enumerate() {
            let mask = binds.get(action);
            let group = SharedString::from(format!("pad-row-{i}"));
            let value: AnyElement = if recording == Some(action) {
                small(crate::t::keys_pad_press()).into_any_element()
            } else if mask == 0 {
                div().text_size(px(12.)).text_color(white_a(0.3)).child(crate::t::keys_pad_unbound()).into_any_element()
            } else {
                small(mask_name(mask, pad.kind).into()).into_any_element()
            };
            let record = self.pointer.clone();
            col = col.child(
                div()
                    .id(("pad-action", i))
                    .group(group.clone())
                    .min_h(px(44.))
                    .px(px(8.))
                    .mx(px(-8.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .rounded(px(8.))
                    .border_b_1()
                    .border_color(c(0x1c1c1c))
                    .cursor_pointer()
                    .hover(|d| d.bg(white_a(0.03)))
                    .on_click(move |_, _, cx| record.update(cx, |p, cx| p.record(action, cx)))
                    .child(div().min_w_0().text_size(px(15.)).text_color(c(0xffffff)).child(action.label()))
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .id(("pad-clear", i))
                                    .size(px(24.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(6.))
                                    .text_color(white_a(0.5))
                                    .opacity(0.)
                                    .when(mask != 0, |d| {
                                        d.group_hover(group.clone(), |d| d.opacity(1.))
                                            .hover(|d| d.bg(white_a(0.08)).text_color(c(0xffffff)))
                                            .on_click(change(Binds::clear, action))
                                    })
                                    // i18n-exempt: glyph
                                    .child("✕"),
                            )
                            .child(div().min_w(px(120.)).flex().justify_end().child(value)),
                    ),
            );
        }
        col.into_any_element()
    }
}

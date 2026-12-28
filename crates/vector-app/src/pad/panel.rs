//! The Controller tab of the Keybinds page: the controller itself over the buttons that can be
//! set. With none connected it shows what one would do.

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Div, Entity, FontWeight, HighlightStyle, IntoElement, Render, SharedString, StyledText,
    Window, div, prelude::*, px,
};

use super::binds::{bits, button_ink, button_name, mask_name};
use super::pointer::{Pointer, Shared, bound};
use super::*;
use crate::theme::{c, ca, white_a};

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

/// Narrower windows list the buttons without the drawing.
#[cfg(any(target_os = "linux", windows, target_os = "macos"))]
const ROOM: f32 = 1100.;

fn cap() -> Div {
    div().h(px(22.)).px(px(8.)).flex().items_center().rounded(px(5.)).border_1().border_color(white_a(0.3)).text_size(px(11.)).text_color(white_a(0.75))
}

/// The buttons that do `action`, and that they are held for it if so.
fn spoken(action: PadAction, mask: u32, kind: Kind) -> String {
    let name = mask_name(mask, kind);
    if action == PadAction::Clip { crate::t::keys_pad_hold(name).to_string() } else { name }
}

/// The buttons in `mask` for `action`, each letter in the colour its controller prints it.
fn keycap(action: PadAction, mask: u32, kind: Kind) -> Div {
    // The model's lights wash its letters out by this much; flat ones are lifted to match.
    let lift = |v: u8| v + (255 - v) / 8;
    let ink = |bit, a| button_ink(bit, kind).map(|[r, g, b]| ca(lift(r), lift(g), lift(b), a));
    let words = spoken(action, mask, kind);
    let mut at = words.find(&mask_name(mask, kind)).unwrap_or(0);
    let lit: Vec<_> = bits(mask)
        .filter_map(|bit| {
            let from = at;
            at += button_name(bit, kind).len() + " + ".len();
            let style = HighlightStyle { color: Some(ink(bit, 1.)?), font_weight: Some(FontWeight::BOLD), ..Default::default() };
            Some((from..from + button_name(bit, kind).len(), style))
        })
        .collect();
    cap()
        .when_some(ink(mask, 0.55), |d, edge| d.border_color(edge))
        .child(StyledText::new(words).with_highlights(lit))
}

/// The button bound to `action`, in its own colour, to stand where a key's name would.
pub fn badge(action: PadAction) -> Option<Div> {
    let (mask, kind) = bound(action)?;
    let ink = button_ink(mask, kind).map_or(c(0xb2b2b2), |[r, g, b]| c(u32::from_be_bytes([0, r, g, b])));
    Some(div().text_size(px(11.)).line_height(px(12.)).font_weight(FontWeight::BOLD).text_color(ink).child(mask_name(mask, kind)))
}

/// What to press for a capture on the controller in use.
pub fn capture_cap(action: PadAction) -> Option<SharedString> {
    bound(action).map(|(mask, kind)| spoken(action, mask, kind).into())
}

/// The button bound to `action` on the controller in use.
pub fn name(action: PadAction) -> Option<String> {
    bound(action).map(|(mask, kind)| mask_name(mask, kind))
}

/// `what`, with the button in use that does it.
pub fn named(what: SharedString, action: PadAction) -> SharedString {
    name(action).map_or(what.clone(), |button| crate::t::keys_pad_tip(button, what.to_string()))
}

/// What each button does, for the cheat sheet, while a controller is in use.
pub fn sheet() -> Option<Vec<(SharedString, Div)>> {
    super::in_use().then(|| PadAction::listed().filter_map(|a| bound(a).map(|(mask, kind)| (a.label(), keycap(a, mask, kind)))).collect())
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (pad, binds, recording) = {
            let (pad, binds, recording) = self.pointer.read(cx).state();
            (pad, binds.clone(), recording)
        };
        let connected = pad.kind != Kind::None;
        let kind = self.pointer.read(cx).face();
        let pointer = self.pointer.clone();
        let change = move |f: fn(&mut Binds, PadAction), action: PadAction| {
            let pointer = pointer.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                cx.stop_propagation();
                pointer.update(cx, |p, cx| p.rebind(|b| f(b, action), cx));
            }
        };
        let small = |text: SharedString| cap().child(text);
        let mut col = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .mb(px(6.))
                    .min_h(px(22.))
                    .flex()
                    .justify_between()
                    .items_center()
                    .gap(px(12.))
                    .child(div().min_w_0().text_size(px(13.)).text_color(white_a(if connected { 0.4 } else { 0.7 })).child(if connected {
                        crate::t::keys_pad_hint()
                    } else {
                        crate::t::keys_pad_missing()
                    }))
                    .when(!binds.is_default(), |d| {
                        let pointer = self.pointer.clone();
                        d.child(
                            small(crate::t::keys_pad_reset())
                                .id("pad-reset")
                                .flex_shrink_0()
                                .cursor_pointer()
                                .hover(|d| d.bg(white_a(0.06)))
                                .on_click(move |_, _, cx| pointer.update(cx, |p, cx| p.rebind(|b| *b = Binds::default(), cx))),
                        )
                    }),
            );
        // Held by the page's own element, so the model and its frames go when the page closes.
        #[cfg(any(target_os = "linux", windows, target_os = "macos"))]
        let stage = (f32::from(window.viewport_size().width) >= ROOM).then(|| {
            let (pointer, live) = (self.pointer.clone(), cx.global::<Shared>().live.clone());
            window.use_keyed_state("pad-stage", cx, |_, cx| super::figure::Stage::new(pointer, live, cx))
        });
        #[cfg(any(target_os = "linux", windows, target_os = "macos"))]
        {
            col = col.children(stage.clone());
        }
        for (i, action) in PadAction::listed().enumerate() {
            let mask = binds.get(action);
            let group = SharedString::from(format!("pad-row-{i}"));
            let value: AnyElement = if recording == Some(action) {
                small(crate::t::keys_pad_press()).into_any_element()
            } else if mask == 0 {
                div().text_size(px(12.)).text_color(white_a(0.3)).child(crate::t::keys_pad_unbound()).into_any_element()
            } else {
                keycap(action, mask, kind).into_any_element()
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
                    .hover(|d| d.bg(white_a(0.03)))
                    .when(connected, |d| d.cursor_pointer().on_click(move |_, _, cx| record.update(cx, |p, cx| p.record(action, cx))))
                    .map(|d| {
                        #[cfg(any(target_os = "linux", windows, target_os = "macos"))]
                        if let Some(stage) = stage.clone() {
                            return d.on_hover(move |over, _, cx| stage.update(cx, |s, cx| s.row(mask, *over, cx)));
                        }
                        d
                    })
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

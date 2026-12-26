//! The keycaps a shortcut is drawn with, and the cheat sheet that lists every shortcut.

use gpui::prelude::*;
use gpui::{AnyElement, FontWeight, SharedString, div, px};

use crate::keybinds::{Chord, DEFS, Group, Keymap};
use crate::t;
use crate::theme::*;

/// One key: a rounded cap, the way it sits on a keyboard.
fn cap(label: SharedString) -> gpui::Div {
    div()
        .min_w(px(22.))
        .h(px(22.))
        .px(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.))
        .bg(white_a(0.07))
        .border_b_2()
        .border_color(ca(0, 0, 0, 0.5))
        .text_size(px(11.))
        .line_height(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(white_a(0.85))
        .child(label)
}

/// A chord as its caps in a row.
pub fn caps_of(labels: Vec<SharedString>) -> gpui::Div {
    div().flex().items_center().gap(px(3.)).children(labels.into_iter().map(cap))
}

pub fn caps(chord: &Chord) -> gpui::Div {
    div().flex().items_center().gap(px(3.)).children(chord.caps().into_iter().map(cap))
}

/// The cheat sheet: every action with its keys as they are bound now. `close` runs on a click
/// outside the card.
pub fn sheet(
    km: &Keymap,
    close: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
    customise: impl Fn(&mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let mut body = div().flex().flex_col().gap(px(18.));
    for g in Group::ALL {
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(white_a(0.45))
                    .child(g.label().to_uppercase()),
            );
        for d in DEFS.iter().filter(|d| d.group == g) {
            let Some(chord) = km.chord(d.action) else { continue };
            col = col.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.))
                    .child(div().min_w_0().text_color(c(TEXT)).child((d.label)()))
                    .child(div().flex_shrink_0().child(caps(chord))),
            );
        }
        body = body.child(col);
    }
    let card = crate::kit::modal_card()
        .id("keys-sheet-card")
        .w(px(520.))
        .max_w_full()
        .max_h_full()
        .p(px(26.))
        .gap(px(18.))
        .font_family(INTER)
        .text_color(c(TEXT))
        // Keeps a click on the card from reaching the backdrop.
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex_shrink_0()
                .font_weight(FontWeight::BOLD)
                .text_size(px(22.))
                .line_height(px(26.))
                .child(t::keys_sheet_title()),
        )
        .child(div().id("keys-sheet-scroll").flex_1().min_h_0().overflow_y_scroll().child(body))
        .child(
            div()
                .id("keys-sheet-customise")
                .flex_shrink_0()
                .self_start()
                .cursor_pointer()
                .text_size(px(12.))
                .text_color(white_a(0.42))
                .hover(|s| s.text_color(white_a(0.85)))
                .on_click(move |_, w, cx| customise(w, cx))
                .child(t::keys_sheet_customise()),
        );
    gpui::deferred(
        div()
            .id("keys-sheet")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .bg(ca(0, 0, 0, 0.85))
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| close(w, cx))
            .child(card),
    )
    .with_priority(14)
    .into_any_element()
}

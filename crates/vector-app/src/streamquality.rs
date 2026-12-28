//! How much of our screen and camera to send: one sheet for 1:1 calls and voice Channels,
//! opened before a share or during it, in the window and over a game.

use std::rc::Rc;

use gpui::{AnyElement, App, FontWeight, SharedString, Window, div, prelude::*, px};
use vector_core::calls::rate::{CAMERA_CHOICES, CAMERA_LADDER, Rung, SCREEN_CHOICES, screen_ladder};
use vector_core::calls::settings::VideoChoice;

use crate::t;
use crate::theme::{ACCENT, INTER, TEXT, c, ca, white_a};

pub const CAMERA: usize = 0;
pub const SCREEN: usize = 1;

pub struct Sheet {
    pub tab: usize,
    pub choice: VideoChoice,
    /// Opened from the Game Overlay, which draws it in its own window.
    pub over_game: bool,
}

/// What one picture of ours is sending now.
#[derive(Clone, Copy, Default)]
pub struct Sending {
    pub viewers: u32,
    /// What each viewer is sent.
    pub kbps: u32,
    /// A relay holds the choice back.
    pub limited: bool,
}

#[derive(Clone, Copy)]
pub struct View {
    /// A voice Channel: every viewer is a copy of its own.
    pub voice: bool,
    pub can_screen: bool,
    pub sending: [Option<Sending>; 2],
}

#[derive(Clone)]
pub enum Act {
    Tab(usize),
    Choose(VideoChoice),
    Close,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

/// "1.5", or "4" where there is nothing after the point.
fn mbps(kbps: u32) -> f64 {
    f64::from((kbps + 50) / 100) / 10.
}

/// The size a picture is held to, as it's spoken of.
pub fn size_name(height: u32) -> SharedString {
    if height == 0 { t::call_stream_full_size() } else { SharedString::from(format!("{height}p")) } // i18n-exempt: video modes
}

/// What's going out, for the button that opens the sheet.
pub fn chip_label(height: u32, fps: u32) -> SharedString {
    t::call_stream_chip(fps, size_name(height).as_ref())
}

fn spec(r: Rung) -> SharedString {
    t::call_stream_spec(r.fps, mbps(r.kbps), size_name(r.height).as_ref())
}

fn segments(id: &'static str, items: [(SharedString, bool, Act); 2], on: &OnAct) -> AnyElement {
    let mut row = div().flex().gap(px(3.)).p(px(3.)).rounded(px(10.)).bg(white_a(0.05));
    for (i, (label, chosen, act)) in items.into_iter().enumerate() {
        let on = on.clone();
        let act = std::cell::Cell::new(Some(act));
        row = row.child(
            div()
                .id((id, i))
                .flex_1()
                .min_w_0()
                .py(px(6.))
                .px(px(8.))
                .rounded(px(8.))
                .text_center()
                .truncate()
                .text_size(px(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .map(|d| if chosen { d.bg(white_a(0.12)).text_color(c(0xffffff)) } else { d.text_color(white_a(0.55)).hover(|d| d.bg(white_a(0.05))) })
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    if let Some(act) = act.take() {
                        on(act, w, cx)
                    }
                })
                .child(label),
        );
    }
    row.into_any_element()
}

fn row(i: usize, name: SharedString, detail: SharedString, chosen: bool, choice: VideoChoice, on: &OnAct) -> AnyElement {
    let on = on.clone();
    let ring = div()
        .size(px(15.))
        .flex_shrink_0()
        .rounded_full()
        .border_1()
        .flex()
        .items_center()
        .justify_center()
        .border_color(if chosen { c(ACCENT) } else { white_a(0.25).into() })
        .when(chosen, |d| d.child(div().size(px(7.)).rounded_full().bg(c(ACCENT))));
    div()
        .id(("stream-level", i))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(7.))
        .rounded(px(10.))
        .cursor_pointer()
        .map(|d| if chosen { d.bg(white_a(0.07)) } else { d.hover(|d| d.bg(white_a(0.04))) })
        .on_click(move |_, w, cx| {
            cx.stop_propagation();
            on(Act::Choose(choice), w, cx)
        })
        .child(ring)
        .child(div().flex_shrink_0().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(name))
        .child(div().flex_1().min_w_0().truncate().text_right().text_size(px(12.)).text_color(white_a(0.5)).child(detail))
        .into_any_element()
}

fn note(text: SharedString, warn: bool) -> AnyElement {
    div()
        .px(px(4.))
        .text_size(px(11.5))
        .line_height(px(15.))
        .text_color(if warn { crate::call::Quality::Fair.color() } else { white_a(0.45).into() })
        .child(text)
        .into_any_element()
}

/// The sheet's contents, without a surface of its own.
pub fn body(sheet: &Sheet, view: &View, on: &OnAct) -> gpui::Div {
    let tab = if view.can_screen || view.sending[SCREEN].is_some() { sheet.tab } else { CAMERA };
    let choice = sheet.choice;
    let chosen = if tab == SCREEN { choice.screen } else { choice.camera };
    let with = |rung: Option<u8>| if tab == SCREEN { VideoChoice { screen: rung, ..choice } } else { VideoChoice { camera: rung, ..choice } };
    let names: [fn() -> SharedString; 5] = [t::call_rung_low, t::call_rung_medium, t::call_rung_high, t::call_rung_best, t::call_rung_ultra];
    let (choices, ladder): (&[usize], &[Rung]) = if tab == SCREEN { (&SCREEN_CHOICES, screen_ladder(choice.motion)) } else { (&CAMERA_CHOICES, &CAMERA_LADDER) };
    let levels = std::iter::once(row(0, t::call_adaptive(), t::call_stream_auto_note(), chosen.is_none(), with(None), on)).chain(choices.iter().enumerate().map(|(i, &rung)| {
        row(i + 1, names[i](), spec(ladder[rung]), chosen == Some(rung as u8), with(Some(rung as u8)), on)
    }));
    let sending = view.sending[tab];
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .when(view.can_screen || view.sending[SCREEN].is_some(), |d| {
            d.child(segments("stream-tab", [(t::call_stream_screen(), tab == SCREEN, Act::Tab(SCREEN)), (t::call_stream_camera(), tab == CAMERA, Act::Tab(CAMERA))], on))
        })
        .when(tab == SCREEN, |d| {
            d.child(segments(
                "stream-motion",
                [
                    (t::call_stream_sharp(), !choice.motion, Act::Choose(VideoChoice { motion: false, ..choice })),
                    (t::call_stream_smooth(), choice.motion, Act::Choose(VideoChoice { motion: true, ..choice })),
                ],
                on,
            ))
        })
        .child(div().flex().flex_col().gap(px(2.)).children(levels))
        .children(sending.filter(|s| s.limited).map(|s| note(t::call_stream_relay(mbps(s.kbps)), true)))
        .when(view.voice, |d| {
            d.child(note(
                match sending.filter(|s| s.viewers > 0) {
                    Some(s) => t::call_stream_watching(s.viewers, mbps(s.kbps * s.viewers)),
                    None => t::call_stream_copies(),
                },
                false,
            ))
        })
}

/// The sheet over the window.
pub fn render(sheet: &Sheet, view: &View, win: gpui::Size<gpui::Pixels>, on: &OnAct) -> AnyElement {
    let (close, done) = (on.clone(), on.clone());
    let card = crate::kit::modal_card()
        .id("stream-sheet")
        .gap(px(14.))
        .w(px((f32::from(win.width) - 20.).min(400.)))
        .max_h(px((f32::from(win.height) - 40.).max(240.)))
        .overflow_y_scroll()
        .p(px(18.))
        .font_family(INTER)
        .text_color(c(TEXT))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(div().flex_shrink_0().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).child(t::call_stream_quality()))
        .child(body(sheet, view, on).flex_shrink_0())
        .child(
            div().flex().flex_shrink_0().justify_end().child(crate::kit::dialog_button("stream-done", t::preview_done(), true).on_click(move |_, w, cx| done(Act::Close, w, cx))),
        );
    gpui::deferred(
        div()
            .id("stream-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(ca(0, 0, 0, 0.75))
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| close(Act::Close, w, cx))
            .child(card),
    )
    // Over the screen picker, which opens it too.
    .with_priority(17)
    .into_any_element()
}

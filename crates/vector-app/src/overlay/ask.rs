//! A game's permission request, drawn over the game by Vector, where its page can't press anything.

use std::cell::RefCell;
use std::collections::HashSet;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{AnyElement, App, Context, FontWeight, SharedString, Window, div, px};
use web_time::Instant;

use super::{Act, OnAct, Overlay};
use crate::miniapp::voice::Asked;
use crate::t;
use crate::theme::{ACCENT, TEXT, c, ca, ta, white_a};

/// How long Allow ignores presses: a request can appear under a button already being pressed.
const ARM: Duration = Duration::from_millis(600);

thread_local! {
    /// Games with a request up: they get an overlay even with it switched off.
    static WAITING: RefCell<HashSet<String>> = Default::default();
}

pub(super) struct Ask {
    asked: Asked,
    at: Instant,
    /// The overlay was shut when the game asked, and shuts again once answered.
    summoned: bool,
    /// The overlay is switched off for this game: only the request is drawn.
    pub(super) alone: bool,
}

pub(super) fn waiting(label: &str) -> bool {
    WAITING.with(|w| w.borrow().contains(label))
}

fn done(label: &str) {
    if WAITING.with(|w| w.borrow_mut().remove(label)) {
        super::host::changed();
    }
}

/// Ask over game `label` whether it may use Voice Chat. False where nothing can be drawn over it.
pub fn ask_voice(label: &str, cx: &mut App) -> bool {
    if !super::SUPPORTED {
        return false;
    }
    WAITING.with(|w| w.borrow_mut().insert(label.to_string()));
    super::host::sync(cx);
    let shown = super::over(label, cx)
        .is_some_and(|(window, overlay)| window.update(cx, |_, window, cx| overlay.update(cx, |o, cx| o.ask_voice(window, cx))).is_ok());
    if !shown {
        done(label);
    }
    shown
}

impl Overlay {
    fn ask_voice(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let alone = !super::saved().borrow().covers(&self.game.switch_keys());
        let summoned = !self.open;
        self.asking = Some(Ask { asked: Asked(Some(self.game.label.clone())), at: Instant::now(), summoned, alone });
        self.set_open(true, window, cx);
        // Keys meant for the game must not type into a chat.
        self.take_composer = false;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub(super) fn permit(&mut self, yes: bool, window: &mut Window, cx: &mut Context<Self>) {
        if yes && self.asking.as_ref().is_some_and(|a| a.at.elapsed() < ARM) {
            return;
        }
        let Some(ask) = self.asking.take() else { return };
        if yes {
            ask.asked.yes();
        }
        done(&self.game.label);
        // Allowed, the overlay stays on Voice, where the mute is; switched off, it goes again.
        if yes && !ask.alone {
            self.expect_party();
            self.pick_voice(cx);
        } else if ask.summoned {
            self.set_open(false, window, cx);
        }
        cx.notify();
    }

    /// Closing the overlay any other way is a no.
    pub(super) fn drop_ask(&mut self) {
        if self.asking.take().is_some() {
            done(&self.game.label);
        }
    }

    pub(super) fn ask_card(&self, on: &OnAct, window: &mut Window) -> Option<AnyElement> {
        let ask = self.asking.as_ref()?;
        let armed = ask.at.elapsed() >= ARM;
        if !armed {
            window.request_animation_frame();
        }
        let button = |id: &'static str, label: SharedString, yes: bool| {
            let on = on.clone();
            div()
                .id(id)
                .h(px(36.))
                .px(px(18.))
                .flex()
                .items_center()
                .rounded(px(10.))
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .when(yes, |d| d.bg(ta(ACCENT, if armed { 0.9 } else { 0.35 })).text_color(c(0x000000)))
                .when(yes && armed, |d| d.hover(|d| d.bg(ta(ACCENT, 1.))))
                .when(!yes, |d| d.bg(white_a(0.1)).text_color(c(TEXT)).hover(|d| d.bg(white_a(0.16))))
                .on_click(move |_, w, cx| on(Act::Permit(yes), w, cx))
                .child(label)
        };
        let card = super::glass(div(), 16.)
            .w(px(380.))
            .max_w(gpui::relative(0.92))
            .p(px(20.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(div().text_size(px(17.)).font_weight(FontWeight::BOLD).child(t::miniapp_voice_title(self.game.name.as_str())))
            .child(div().text_size(px(13.)).line_height(px(19.)).text_color(c(0xb4b4b4)).child(crate::miniapp::voice::ask_text(&self.game.label)))
            .child(
                div()
                    .mt(px(8.))
                    .flex()
                    .justify_end()
                    .gap(px(8.))
                    .child(button("overlay-ask-no", t::dialog_cancel().into(), false))
                    .child(button("overlay-ask-yes", t::miniapp_voice_confirm().into(), true)),
            );
        Some(div().id("overlay-ask").absolute().inset_0().flex().items_center().justify_center().bg(ca(0, 0, 0, 0.6)).occlude().child(card).into_any_element())
    }
}

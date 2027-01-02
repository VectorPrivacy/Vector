//! Voice Chat over the game: where we arrived muted, the Voice tab's Unmute, and the note that
//! someone is talking.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{AnyElement, Bounds, Context, FontWeight, Pixels, SharedString, Window, canvas, div, px, svg};
use web_time::Instant;

use super::{Act, OnAct, Overlay, Tab, Toast, ToastKind};
use crate::t;
use crate::theme::{ACCENT, c, ta, white_a};

/// How long a party just allowed may take to join before the tab stops waiting for it.
const JOINING: Duration = Duration::from_secs(20);

#[derive(Default)]
pub(super) struct Pick {
    /// Unmute is selected: Enter or A presses it.
    pub(super) selected: bool,
    /// A controller's pointer is yet to be put on it.
    warp: Rc<Cell<bool>>,
    joining: Option<Instant>,
    /// Where the host takes presses for us while the overlay is closed.
    area: Option<Bounds<Pixels>>,
}

/// Whether the game isn't holding the mouse and no controller has it, so a button can be pressed.
fn pointer_free() -> bool {
    !crate::pad::in_use() && !crate::miniapp::pointer_hidden()
}

impl Overlay {
    /// Lands on the Voice tab with Unmute selected.
    pub(super) fn pick_voice(&mut self, cx: &mut Context<Self>) {
        if self.tab != Tab::Voice {
            self.tab_from = Some((self.tab, Instant::now()));
            self.tab = Tab::Voice;
        }
        self.take_composer = false;
        self.voice_pick.selected = true;
        self.voice_pick.warp.set(true);
        cx.notify();
    }

    /// The party is on its way: the tab waits for it.
    pub(super) fn expect_party(&mut self) {
        self.voice_pick.joining = Some(Instant::now());
    }

    pub(crate) fn party_joining(&self) -> bool {
        self.voice_pick.joining.is_some_and(|at| at.elapsed() < JOINING)
    }

    pub(super) fn unpick_voice(&mut self) {
        self.voice_pick.selected = false;
        self.voice_pick.warp.set(false);
    }

    /// Whether Enter presses Unmute.
    pub(super) fn enter_picks(&self, window: &Window, cx: &gpui::App) -> bool {
        self.voice_pick.selected && self.tab == Tab::Voice && window.focused(cx).is_none_or(|f| f == self.focus)
    }

    /// "Nobody can hear you yet", and the button that changes it.
    pub(crate) fn voice_invite(&self, on: &OnAct) -> AnyElement {
        let on = on.clone();
        let selected = self.voice_pick.selected;
        let warp = self.voice_pick.warp.clone();
        let button = div()
            .id("overlay-unmute")
            .relative()
            .h(px(44.))
            .w_full()
            .max_w(px(260.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(12.))
            .border_2()
            .border_color(if selected { white_a(0.9) } else { white_a(0.) })
            .bg(ta(ACCENT, 0.9))
            .hover(|d| d.bg(ta(ACCENT, 1.)))
            .text_size(px(15.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c(0x000000))
            .cursor_pointer()
            .on_click(move |_, w, cx| on(Act::Voice(crate::voice::Act::Talk), w, cx))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        if warp.replace(false) && crate::pad::in_use() {
                            let window = window.window_handle();
                            cx.defer(move |cx| crate::pad::warp(bounds.center(), window, cx));
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
            .child(t::start_unmute());
        div()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(12.5))
                    .text_color(white_a(0.55))
                    .child(svg().path("icons/mic-off.svg").size(px(14.)).flex_shrink_0().text_color(white_a(0.55)))
                    .child(t::voice_nobody_hears_yet()),
            )
            .child(button)
            .into_any_element()
    }

    /// `name` started talking and we're muted: a note over the game, once the caller has decided.
    pub fn voice_talking(&mut self, name: SharedString, cx: &mut Context<Self>) {
        let toast = Toast {
            key: super::toast_key(),
            npub: None,
            title: t::voice_someone_talking(&*name).into(),
            body: t::voice_unmute_question(),
            chat: None,
            msg: None,
            direct: true,
            kind: ToastKind::Voice,
            at: Instant::now(),
            file: None,
        };
        self.push_toast(toast, cx);
    }

    /// The Unmute on the note itself, there while the mouse can reach it. Its place goes to the
    /// host, which lets presses there past the game while the overlay is closed.
    pub(super) fn toast_unmute(&self, key: u64, cx: &Context<Self>) -> Option<AnyElement> {
        if !pointer_free() {
            return None;
        }
        let me = cx.entity().downgrade();
        let here = cx.entity().downgrade();
        Some(
            div()
                .id("overlay-toast-unmute")
                .relative()
                .mt(px(6.))
                .h(px(28.))
                .px(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .bg(ta(ACCENT, 0.9))
                .hover(|d| d.bg(ta(ACCENT, 1.)))
                .text_size(px(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(0x000000))
                .cursor_pointer()
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    me.update(cx, |o, cx| o.talk_from_note(key, window, cx)).ok();
                })
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, cx| {
                            let (here, window) = (here.clone(), window.window_handle());
                            cx.defer(move |cx| {
                                let _ = window.update(cx, |_, window, cx| here.update(cx, |o, cx| o.take_presses(Some(bounds), window, cx)));
                            });
                        },
                    )
                    .absolute()
                    .size_full(),
                )
                .child(t::start_unmute())
                .into_any_element(),
        )
    }

    fn talk_from_note(&mut self, key: u64, window: &mut Window, cx: &mut Context<Self>) {
        self.toasts.retain(|t| t.key != key);
        let on = self.on_act(cx);
        window.defer(cx, move |window, cx| on(Act::Voice(crate::voice::Act::Talk), window, cx));
        // The press may have taken the keyboard from the game.
        if !self.open
            && let Some(host) = self.host.clone()
        {
            host.opened(false, window, cx);
        }
        cx.notify();
    }

    fn take_presses(&mut self, area: Option<Bounds<Pixels>>, window: &mut Window, cx: &mut Context<Self>) {
        // A late word from a note already gone must not take the game's presses.
        let area = area.filter(|_| !self.open && self.toasts.iter().any(|t| t.kind == ToastKind::Voice));
        if area != self.voice_pick.area {
            self.voice_pick.area = area;
            if let Some(host) = self.host.clone() {
                host.press_area(area, window, cx);
            }
        }
    }

    /// Gives the game its presses back once no note is asking for them.
    pub(super) fn release_presses(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let noted = !self.open && pointer_free() && self.toasts.iter().take(super::TOASTS_SHOWN).any(|t| t.kind == ToastKind::Voice);
        if !noted {
            self.take_presses(None, window, cx);
        }
    }
}

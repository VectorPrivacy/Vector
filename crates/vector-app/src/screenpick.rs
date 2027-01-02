//! What to share on a call: every screen and every window, each with a thumbnail of how it
//! looks now. The system's own picker stands here in the web client; this one wears Vector's
//! popup card.

use std::rc::Rc;
use std::sync::Arc;

use gpui::{AnyElement, App, FontWeight, SharedString, InteractiveElement, IntoElement, ObjectFit, ParentElement, RenderImage, StatefulInteractiveElement, Styled, StyledImage, Window, div, prelude::FluentBuilder, px};
use crate::pic::img;

use vector_core::calls::share::ShareSource;

use crate::callvideo::screen::{Source, Target};
use crate::theme::{INTER, TEXT, c, ca, white_a};

pub struct Choice {
    pub target: Target,
    pub name: String,
    pub thumb: Option<(Arc<RenderImage>, u32, u32)>,
    pub sound: ShareSource,
}

pub struct Picker {
    /// None while the sources are being looked for.
    pub choices: Option<Result<Vec<Choice>, String>>,
    pub selected: Option<usize>,
    /// A share is already running: the pick replaces its source.
    pub change: bool,
    /// Whether its sound goes with it; None where none can be sent.
    pub sound: Option<bool>,
}

impl Picker {
    pub fn new(change: bool, sound: Option<bool>) -> Self {
        Self { choices: None, selected: None, change, sound }
    }

    pub fn fill(&mut self, found: Result<Vec<Source>, String>) {
        self.choices = Some(found.map(|v| {
            v.into_iter()
                .map(|s| Choice {
                    target: s.target,
                    name: s.name,
                    sound: s.sound,
                    thumb: s.thumb.and_then(|(w, h, bgra)| {
                        let buf = image::RgbaImage::from_raw(w, h, bgra)?;
                        Some((Arc::new(RenderImage::new(vec![image::Frame::new(buf)])), w, h))
                    }),
                })
                .collect()
        }));
        self.selected = self.choices.as_ref().and_then(|c| c.as_ref().ok()).and_then(|c| (!c.is_empty()).then_some(0));
    }

    pub fn images(&self) -> Vec<Arc<RenderImage>> {
        self.choices
            .iter()
            .flatten()
            .flatten()
            .filter_map(|c| c.thumb.as_ref().map(|t| t.0.clone()))
            .collect()
    }

    pub fn chosen(&self) -> Option<&Choice> {
        let list = self.choices.as_ref()?.as_ref().ok()?;
        list.get(self.selected?)
    }

    /// The desktop asks what to share, so there is nothing to pick from here.
    pub fn asks(&self) -> bool {
        self.chosen().is_some_and(|c| c.target.asks())
    }
}

pub enum Act {
    Select(usize),
    Sound(bool),
    /// Open the stream quality sheet.
    Quality,
    Share,
    Cancel,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

fn tile(i: usize, ch: &Choice, selected: bool, on: &OnAct) -> AnyElement {
    let (pick, go) = (on.clone(), on.clone());
    div()
        .id(("screen-pick", i))
        .flex()
        .flex_col()
        .gap(px(6.))
        .w(px(176.))
        .p(px(6.))
        .rounded(px(8.))
        .border_1()
        .border_color(if selected { white_a(0.45) } else { gpui::transparent_black() })
        .bg(if selected { white_a(0.07) } else { gpui::transparent_black() })
        .hover(|d| d.bg(white_a(0.05)))
        .cursor_pointer()
        .on_click(move |e, w, cx| {
            pick(Act::Select(i), w, cx);
            if e.click_count() == 2 {
                go(Act::Share, w, cx);
            }
        })
        .child(
            div()
                .relative()
                .w_full()
                .h(px(102.))
                .rounded(px(6.))
                .bg(c(0x000000))
                .overflow_hidden()
                .children(ch.thumb.as_ref().map(|(image, _, _)| img(image.clone()).absolute().inset_0().size_full().object_fit(ObjectFit::Contain))),
        )
        .child(div().truncate().text_size(px(12.)).text_color(if selected { c(0xffffff) } else { c(0xb2b2b2) }).child(ch.name.clone()))
        .into_any_element()
}

fn button(id: &'static str, label: SharedString, primary: bool, enabled: bool, on: impl Fn(&mut Window, &mut App) + 'static) -> impl IntoElement {
    crate::kit::dialog_button(id, label, primary)
        .when(!enabled, |d| d.opacity(0.4).cursor_default())
        .when(enabled, |d| d.on_click(move |_, w, cx| on(w, cx)))
}

fn switch(on: bool) -> impl IntoElement {
    let track: gpui::Background = if on {
        gpui::linear_gradient(90., gpui::linear_color_stop(c(crate::theme::TOGGLE_FROM), 0.), gpui::linear_color_stop(c(crate::theme::TOGGLE_TO), 1.))
    } else {
        c(0x1a1a1a).into()
    };
    div()
        .relative()
        .flex_shrink_0()
        .w(px(40.))
        .h(px(19.2))
        .rounded(px(9.6))
        .bg(track)
        .child(div().absolute().top(px(1.6)).left(px(if on { 22.4 } else { 1.6 })).size(px(16.)).rounded_full().bg(c(if on { crate::theme::TOGGLE_KNOB } else { 0xffffff })))
}

pub fn render(p: &Picker, win: gpui::Size<gpui::Pixels>, on: &OnAct) -> AnyElement {
    let body: AnyElement = match &p.choices {
        None => div().py(px(40.)).text_center().text_color(c(0xb2b2b2)).child(crate::t::call_share_looking()).into_any_element(),
        Some(Err(e)) => div().py(px(40.)).text_center().text_color(c(0xb2b2b2)).child(e.clone()).into_any_element(),
        Some(Ok(_)) if p.asks() => div().py(px(40.)).text_center().text_color(c(0xb2b2b2)).child(crate::t::call_share_desktop_asks()).into_any_element(),
        Some(Ok(list)) => {
            let group = |title: SharedString, monitors: bool| {
                let tiles: Vec<AnyElement> = list
                    .iter()
                    .enumerate()
                    .filter(|(_, ch)| matches!(ch.target, Target::Monitor(_)) == monitors)
                    .map(|(i, ch)| crate::kit::lit(tile(i, ch, p.selected == Some(i), on)))
                    .collect();
                (!tiles.is_empty()).then(|| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .child(div().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(c(0x8b8b8b)).child(title.to_uppercase()))
                        .child(div().flex().flex_wrap().gap(px(8.)).children(tiles))
                })
            };
            div()
                .id("screen-pick-list")
                .flex()
                .flex_col()
                .gap(px(18.))
                .max_h(px((f32::from(win.height) - 220.).max(200.)))
                .overflow_y_scroll()
                .children(group(crate::t::call_share_screens(), true))
                .children(group(crate::t::call_share_windows(), false))
                .into_any_element()
        }
    };
    let (share, cancel, quality) = (on.clone(), on.clone(), on.clone());
    let can = p.chosen().is_some();
    let sound = p.sound.map(|wanted| {
        let window = p.chosen().is_some_and(|c| matches!(c.target, Target::Window(_)));
        let flip = on.clone();
        div()
            .id("screen-pick-sound")
            .flex()
            .items_center()
            .gap(px(10.))
            .cursor_pointer()
            .on_click(move |_, w, cx| flip(Act::Sound(!wanted), w, cx))
            .child(switch(wanted))
            .child(div().text_size(px(13.)).child(if window { crate::t::call_share_window_audio() } else { crate::t::call_share_system_audio() }))
    });
    let card = crate::kit::modal_card()
        .id("screen-pick")
        .gap(px(18.))
        .w(px(f32::from(win.width).min(620.) - 20.))
        .p(px(24.))
        .font_family(INTER)
        .text_color(c(TEXT))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(div().text_size(px(18.)).font_weight(FontWeight::SEMIBOLD).child(if p.change { crate::t::call_share_something_else() } else { crate::t::voice_screen_share() }))
        .child(body)
        .child(
            div()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(10.))
                .flex_wrap()
                .child(
                    div()
                        .mr_auto()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(14.))
                        .children(sound)
                        .child(
                            div()
                                .id("screen-pick-quality")
                                .cursor_pointer()
                                .text_size(px(13.))
                                .text_color(white_a(0.7))
                                .hover(|d| d.text_color(c(0xffffff)))
                                .on_click(move |_, w, cx| quality(Act::Quality, w, cx))
                                .child(crate::t::call_stream_quality()),
                        ),
                )
                .child(button("screen-pick-cancel", crate::t::dialog_cancel(), false, true, move |w, cx| cancel(Act::Cancel, w, cx)))
                .child(button("screen-pick-share", crate::t::call_share_button(), true, can, move |w, cx| share(Act::Share, w, cx))),
        );
    let dismiss = on.clone();
    gpui::deferred(
        div()
            .id("screen-pick-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(ca(0, 0, 0, 0.85))
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| dismiss(Act::Cancel, w, cx))
            .child(card),
    )
    .with_priority(16)
    .into_any_element()
}

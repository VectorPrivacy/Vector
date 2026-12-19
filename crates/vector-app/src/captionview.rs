//! What a video shows for its captions: the line over the picture, the CC and settings buttons,
//! and the settings panel. The cues themselves are `captions.rs`'s.

use std::sync::Arc;

use gpui::{AnyElement, SharedString, div, prelude::*, px, svg};

use crate::captions::{Ask, Background, Prefs, Size, Track, Worker};
use crate::theme::*;
use crate::video::{Act, OnAct};

/// A clip's captions: the worker hearing it, and the panel open over it.
#[derive(Default)]
pub struct Cc {
    pub worker: Option<Worker>,
    pub track: Option<Arc<Track>>,
    pub page: Option<Page>,
    /// The track's and the preferences' counters as last drawn, so a change shows at once.
    pub seen: (u32, u32),
    pub ask: Ask,
    /// The preferences' counter `ask` was made at.
    pub ask_at: Option<u32>,
    /// Every speech model this device could use fell behind on a video.
    pub slow: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    Translate,
    Spoken,
    Size,
    Background,
}

#[derive(Clone, Debug)]
pub enum CcAct {
    /// The CC button: captions on or off.
    Toggle,
    /// Sound effects in the captions, or not.
    Sounds,
    /// The settings button: the panel open or shut.
    Panel,
    Page(Page),
    Size(Size),
    Background(Background),
    /// Into this language, or (None) as spoken.
    Translate(Option<String>),
    /// Heard as this language, or (None) found out.
    Spoken(Option<String>),
    /// Try again where the device fell behind (Advanced Mode).
    Retry,
}

impl Cc {
    /// What is shown at `ms`, and what to say where nothing is.
    pub fn line(&self, ms: u64, prefs: &Prefs) -> Option<String> {
        if !prefs.on {
            return None;
        }
        self.track.as_ref()?.at(ms, prefs.translate)
    }

    /// The note over the video while captions aren't coming yet.
    pub fn status(&self, ms: u64, prefs: &Prefs, audio: bool) -> Option<Hold> {
        use crate::captions::Phase;
        if !prefs.on || !audio {
            return None;
        }
        if self.slow {
            return Some(Hold::Say(crate::t::captions_slow().into()));
        }
        let t = self.track.as_ref()?;
        match t.phase() {
            Phase::TooSlow => Some(Hold::Say(crate::t::captions_slow().into())),
            Phase::Model => Some(Hold::Say(crate::t::captions_model(crate::captions::model_percent()).into())),
            Phase::Fetching => Some(Hold::Say(crate::t::captions_fetching().into())),
            Phase::Failed(_) => Some(Hold::Say(crate::t::captions_unavailable().into())),
            Phase::Working if !t.covers(ms) => Some(Hold::Busy),
            _ => None,
        }
    }
}

/// What stands in for a caption that isn't there yet.
pub enum Hold {
    /// A line of words: a download, a failure.
    Say(SharedString),
    /// Still listening.
    Busy,
}

/// A small gray spinner where the caption will be.
pub fn busy(bottom: f32) -> AnyElement {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(bottom))
        .flex()
        .justify_center()
        .child(
            div()
                .p(px(6.))
                .rounded(px(14.))
                .bg(gpui::black().opacity(0.55))
                .child(crate::attachments::spinner(16., 2., 0.8, 0.25, white_a(0.15), white_a(0.7))),
        )
        .into_any_element()
}

/// The caption over the picture: `bottom` px up from its foot, in a clip `w` by `h`.
pub fn overlay(text: SharedString, w: f32, h: f32, bottom: f32, prefs: &Prefs) -> AnyElement {
    let size = crate::captions::text_size(h, prefs.size);
    let pad = (size * 0.3).round();
    let alpha = prefs.background.alpha();
    let line = move |color: gpui::Hsla| div().text_color(color).text_size(px(size)).line_height(px((size * 1.3).round())).text_center().child(text.clone());
    let body = if alpha > 0. {
        div()
            .max_w(px(w * 0.9))
            .px(px(pad * 1.4))
            .py(px(pad * 0.5))
            .rounded(px(pad * 0.9))
            .bg(gpui::black().opacity(alpha))
            .child(line(gpui::white()))
            .into_any_element()
    } else {
        // No box: the line lifts off any picture on a dark shadow of itself.
        div()
            .max_w(px(w * 0.9))
            .relative()
            .child(div().absolute().top(px(size * 0.06)).left(px(size * 0.06)).w_full().child(line(gpui::black().opacity(0.85))))
            .child(div().absolute().top(px(size * 0.08)).left(px(-size * 0.04)).w_full().child(line(gpui::black().opacity(0.6))))
            .child(line(gpui::white()))
            .into_any_element()
    };
    div().absolute().left_0().right_0().bottom(px(bottom)).flex().justify_center().px(px(w * 0.05)).child(body).into_any_element()
}

/// A small note in the caption's place: the model coming down, or nothing heard yet.
pub fn note(text: SharedString, bottom: f32) -> AnyElement {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(bottom))
        .flex()
        .justify_center()
        .child(
            div()
                .px(px(10.))
                .py(px(4.))
                .rounded(px(12.))
                .bg(gpui::black().opacity(0.55))
                .text_size(px(12.))
                .text_color(white_a(0.85))
                .child(text),
        )
        .into_any_element()
}

/// The CC button, lit while captions are on, and the settings button beside it.
pub fn buttons(id: &str, on_state: bool, panel_open: bool, slow: bool, small: bool, on: &OnAct) -> (AnyElement, AnyElement) {
    let make = |key: &'static str, icon: &'static str, label: SharedString, act: crate::captionview::CcAct, lit: bool| {
        let on = on.clone();
        div()
            .id(SharedString::from(format!("{key}-{id}")))
            .aria_label(label)
            .size(px(if small { 22. } else { 28. }))
            .flex_none()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(if small { 11. } else { 14. }))
            .cursor_pointer()
            .when(slow && key == "vcc", |d| d.opacity(0.4))
            .hover(|s| s.bg(white_a(0.12)))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(Act::Captions(act.clone()), w, cx)
            })
            .child(svg().path(icon).size(px(if small { 14. } else { 18. })).text_color(gpui::white()))
            // Out of flow so both glyphs sit on the button's centre.
            .child(div().absolute().bottom(px(if small { 1. } else { 3. })).h(px(2.)).w(px(14.)).rounded(px(1.)).bg(if lit { gpui::white() } else { gpui::transparent_black() }))
            .into_any_element()
    };
    (
        make("vcc", "ui/captions.svg", crate::t::captions_toggle(), CcAct::Toggle, on_state),
        make("vccset", "icons/settings.svg", crate::t::captions_settings(), CcAct::Panel, panel_open),
    )
}

/// The settings panel: a page of rows, each opening a page of choices.
pub fn panel(id: &str, page: Page, prefs: &Prefs, heard: Option<&str>, slow: bool, width: f32, max_h: f32, on: &OnAct) -> AnyElement {
    let compact = width < 210.;
    let row = |key: String, label: SharedString, value: Option<SharedString>, act: CcAct, checked: bool, more: bool| {
        let on = on.clone();
        let stacked = compact && value.is_some();
        div()
            .id(SharedString::from(key))
            .h(px(if stacked { 44. } else { 34. }))
            .px(px(12.))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .hover(|s| s.bg(white_a(0.12)))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(Act::Captions(act.clone()), w, cx)
            })
            .when(!stacked || checked, |d| d.child(div().w(px(14.)).flex_none().when(checked, |d| d.child(svg().path("icons/check.svg").size(px(14.)).text_color(gpui::white())))))
            .when(!stacked, |d| {
                d.child(div().when(value.is_none(), |d| d.flex_1().min_w_0().truncate()).when(value.is_some(), |d| d.flex_none()).child(label.clone()))
                    .when(value.is_some(), |d| d.child(div().flex_1()))
                    .children(value.clone().map(|v| div().min_w_0().truncate().text_color(white_a(0.6)).child(v)))
            })
            .when(stacked, |d| {
                d.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .justify_center()
                        .child(div().h(px(16.)).line_height(px(16.)).truncate().child(label.clone()))
                        .children(value.clone().map(|v| div().h(px(14.)).line_height(px(14.)).truncate().text_size(px(11.)).text_color(white_a(0.6)).child(v))),
                )
            })
            .when(more, |d| d.child(div().text_color(white_a(0.6)).child("›")))
    };
    let title = |label: SharedString| {
        let on = on.clone();
        div()
            .id(SharedString::from(format!("vccback-{id}")))
            .h(px(36.))
            .px(px(12.))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .border_b_1()
            .border_color(white_a(0.14))
            .hover(|s| s.bg(white_a(0.12)))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(Act::Captions(CcAct::Page(Page::Main)), w, cx)
            })
            .aria_label(crate::t::captions_back())
            .child(div().text_color(white_a(0.6)).child("‹"))
            .child(label)
    };
    let name = |l: &str| crate::backend::translate::name(l);
    let mut rows: Vec<AnyElement> = Vec::new();
    let heading;
    match page {
        Page::Main => {
            heading = None;
            let target = crate::backend::translate::target();
            let value = |on: bool, s: String| Some(SharedString::from(if on { s } else { crate::t::captions_translate_off().to_string() }));
            rows.push(switch_row(id, "on", crate::t::captions_toggle(), prefs.on, CcAct::Toggle, on));
            if slow && advanced() {
                rows.push(row(format!("vccp-retry-{id}"), crate::t::captions_retry(), None, CcAct::Retry, false, false).into_any_element());
            }
            rows.push(row(format!("vccp-tr-{id}"), crate::t::captions_translate(), value(prefs.translate, name(&target)), CcAct::Page(Page::Translate), false, true).into_any_element());
            let spoken = match (&prefs.spoken, heard) {
                (Some(l), _) => name(l),
                (None, Some(l)) => crate::t::captions_auto_heard(name(l)).to_string(),
                (None, None) => crate::t::captions_auto().to_string(),
            };
            rows.push(row(format!("vccp-sp-{id}"), crate::t::captions_spoken(), Some(spoken.into()), CcAct::Page(Page::Spoken), false, true).into_any_element());
            rows.push(row(format!("vccp-sz-{id}"), crate::t::captions_size(), Some(size_name(prefs.size).into()), CcAct::Page(Page::Size), false, true).into_any_element());
            rows.push(row(format!("vccp-bg-{id}"), crate::t::captions_background(), Some(bg_name(prefs.background).into()), CcAct::Page(Page::Background), false, true).into_any_element());
            if advanced() {
                rows.push(switch_row(id, "sounds", crate::t::captions_sounds(), prefs.sounds, CcAct::Sounds, on));
            }
        }
        Page::Translate => {
            heading = Some(crate::t::captions_translate());
            rows.push(row(format!("vcct-off-{id}"), crate::t::captions_translate_off(), None, CcAct::Translate(None), !prefs.translate, false).into_any_element());
            let target = crate::backend::translate::target();
            for l in crate::backend::translate::targets() {
                let on = prefs.translate && *l == target;
                rows.push(row(format!("vcct-{l}-{id}"), name(l).into(), None, CcAct::Translate(Some(l.to_string())), on, false).into_any_element());
            }
        }
        Page::Spoken => {
            heading = Some(crate::t::captions_spoken());
            rows.push(row(format!("vccs-auto-{id}"), crate::t::captions_auto(), None, CcAct::Spoken(None), prefs.spoken.is_none(), false).into_any_element());
            let mut langs: Vec<(String, &str)> = crate::captions::SPOKEN.iter().map(|l| (name(l), *l)).collect();
            langs.sort();
            for (n, l) in langs {
                let on = prefs.spoken.as_deref() == Some(l);
                rows.push(row(format!("vccs-{l}-{id}"), n.into(), None, CcAct::Spoken(Some(l.to_string())), on, false).into_any_element());
            }
        }
        Page::Size => {
            heading = Some(crate::t::captions_size());
            for s in Size::ALL {
                rows.push(row(format!("vccz-{s:?}-{id}"), size_name(s).into(), None, CcAct::Size(s), prefs.size == s, false).into_any_element());
            }
        }
        Page::Background => {
            heading = Some(crate::t::captions_background());
            for b in Background::ALL {
                rows.push(row(format!("vccb-{b:?}-{id}"), bg_name(b).into(), None, CcAct::Background(b), prefs.background == b, false).into_any_element());
            }
        }
    }
    div()
        .id(SharedString::from(format!("vccpanel-{id}")))
        .occlude()
        .w(px(width))
        .max_h(px(max_h))
        .flex()
        .flex_col()
        .rounded(px(10.))
        .overflow_hidden()
        .bg(gpui::black().opacity(0.86))
        .text_size(px(if compact { 12. } else { 13. }))
        .text_color(gpui::white())
        .on_click(|_, _, cx| cx.stop_propagation())
        .children(heading.map(title))
        .child(div().id(SharedString::from(format!("vccrows-{id}-{page:?}"))).flex().flex_col().min_h_0().overflow_y_scroll().children(rows))
        .into_any_element()
}

fn switch_row(id: &str, key: &str, label: SharedString, on: bool, what: CcAct, act: &OnAct) -> AnyElement {
    let act = act.clone();
    div()
        .id(SharedString::from(format!("vccp-{key}-{id}")))
        .h(px(34.))
        .px(px(12.))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .hover(|s| s.bg(white_a(0.12)))
        .on_click(move |_, w, cx| {
            cx.stop_propagation();
            act(Act::Captions(what.clone()), w, cx)
        })
        .child(div().flex_1().child(label))
        .child(
            div()
                .w(px(30.))
                .h(px(16.))
                .rounded(px(8.))
                .flex()
                .items_center()
                .px(px(2.))
                .bg(if on { white_a(0.9) } else { white_a(0.28) })
                .when(on, |d| d.justify_end())
                .child(div().size(px(12.)).rounded(px(6.)).bg(if on { gpui::black() } else { gpui::white() })),
        )
        .into_any_element()
}

fn size_name(s: Size) -> String {
    match s {
        Size::Small => crate::t::captions_size_small(),
        Size::Medium => crate::t::captions_size_medium(),
        Size::Large => crate::t::captions_size_large(),
        Size::Huge => crate::t::captions_size_huge(),
    }
    .to_string()
}

fn bg_name(b: Background) -> String {
    match b {
        Background::Clear => crate::t::captions_bg_clear(),
        Background::Shaded => crate::t::captions_bg_shaded(),
        Background::Solid => crate::t::captions_bg_solid(),
    }
    .to_string()
}

/// Advanced Mode, which keeps the options a regular reader has no use for.
fn advanced() -> bool {
    crate::backend::prefs::synced_settings().advanced || std::env::var_os("VECTOR_ADVANCED").is_some()
}

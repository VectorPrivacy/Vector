//! The Create Poll card: a question, two to eight answers, single or multiple choice, and how
//! long it stays open. Wire format and limits are Armada's (NIP-88, `vector_core::polls`).

use std::rc::Rc;

use gpui::prelude::*;
use crate::kit::Tipped as _;
use gpui::{App, Entity, FontWeight, SharedString, Window, div, px, svg};

use crate::composer::TextInput;
use crate::t;
use crate::theme::*;
use vector_core::polls::{MAX_LABEL_CHARS, MAX_OPTIONS};

/// The durations offered, in days; 0 never closes.
pub const DAYS: [u32; 4] = [1, 3, 7, 0];
pub const DEFAULT_DAYS: u32 = 7;
/// What a question may hold, in characters.
pub const MAX_QUESTION: usize = 300;

pub struct PollCompose {
    pub channel: String,
    pub question: Entity<TextInput>,
    /// For a new Forum post, whose title is the question.
    pub for_post: bool,
    pub answers: Vec<Entity<TextInput>>,
    pub multi: bool,
    pub days: u32,
    pub busy: bool,
    pub error: Option<String>,
}

/// A poll put on a new post, not posted yet.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub labels: Vec<String>,
    pub multi: bool,
    pub days: u32,
}

impl Draft {
    /// The poll to send, its time running from now.
    pub fn poll(&self) -> Option<vector_core::polls::Poll> {
        vector_core::polls::Poll::compose(&self.labels, self.multi, ends_at(self.days))
    }
}

/// When a poll open for `days` closes, in unix seconds; 0 never does.
pub fn ends_at(days: u32) -> Option<u64> {
    (days > 0).then(|| vector_core::clock::now_secs() + days as u64 * 86_400)
}

pub enum Act {
    Add,
    Remove(usize),
    Multi,
    Days(u32),
    Close,
    Submit,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

impl PollCompose {
    pub fn labels(&self, cx: &App) -> Vec<String> {
        self.answers.iter().map(|a| a.read(cx).text().trim().to_string()).collect()
    }

    pub fn valid(&self, cx: &App) -> bool {
        (self.for_post || !self.question.read(cx).text().trim().is_empty()) && self.labels(cx).iter().filter(|l| !l.is_empty()).count() >= 2
    }
}

pub fn answer_input(number: usize, cx: &mut gpui::Context<TextInput>) -> TextInput {
    TextInput::new(t::poll_answer_placeholder(number as i64), cx)
        .assisted()
        .with_look(crate::composer::Look { size: px(14.5), line_height: px(18.), ..crate::kit::field_look() })
        .keep_on_submit()
        .max_chars(MAX_LABEL_CHARS)
}

pub fn question_input(cx: &mut gpui::Context<TextInput>) -> TextInput {
    TextInput::localised(t::poll_question_placeholder, cx)
        .assisted()
        .with_look(crate::composer::Look { size: px(15.), line_height: px(18.), ..crate::kit::field_look() })
        .keep_on_submit()
        .max_chars(MAX_QUESTION)
}

fn label(text: &str) -> impl IntoElement {
    crate::kit::spaced(text.to_uppercase(), 1.1)
        .mb(px(8.))
        .font_weight(FontWeight::BOLD)
        .text_size(px(11.))
        .line_height(px(24.))
        .text_color(white_a(0.5))
}

fn field(input: &Entity<TextInput>) -> gpui::Div {
    div()
        .flex_shrink_0()
        .h(px(41.))
        .rounded(px(10.))
        .border_1()
        .border_color(c(0x2a2a2a))
        .bg(c(0x111111))
        .flex()
        .items_center()
        .px(px(13.))
        .child(div().flex_1().min_w_0().child(input.clone()))
}

fn answer_row(i: usize, input: &Entity<TextInput>, removable: bool, multi: bool, on: &OnAct) -> impl IntoElement {
    let on = on.clone();
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .size(px(14.))
                .flex_shrink_0()
                .when(multi, |d| d.rounded(px(3.)))
                .when(!multi, |d| d.rounded_full())
                .border_2()
                .border_color(c(0x555555)),
        )
        .child(field(input).flex_1().min_w_0())
        .child(
            div()
                .id(SharedString::from(format!("poll-rm-{i}")))
                .size(px(28.))
                .flex_shrink_0()
                .rounded(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(13.))
                .text_color(white_a(0.4))
                .when(!removable, |d| d.opacity(0.))
                .when(removable, |d| {
                    d.cursor_pointer()
                        .hover(|d| d.text_color(c(0xffffff)).bg(white_a(0.06)))
                        .tip(t::poll_remove_answer(i as i64 + 1))
                        .on_click(move |_, w, cx| on(Act::Remove(i), w, cx))
                })
                .child("✕"),
        )
}

fn day_chip(days: u32, selected: bool, on: &OnAct) -> impl IntoElement {
    let on = on.clone();
    div()
        .id(SharedString::from(format!("poll-days-{days}")))
        .h(px(30.))
        .px(px(12.))
        .rounded(px(8.))
        .border_1()
        .flex()
        .items_center()
        .cursor_pointer()
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .when(selected, |d| d.border_color(c(ACCENT).opacity(0.55)).bg(c(0x1b2621)).text_color(c(ACCENT)))
        .when(!selected, |d| {
            d.border_color(c(0x262626)).bg(c(0x161616)).text_color(c(0xcfcfcf)).hover(|d| d.bg(c(0x1b1b1b)))
        })
        .on_click(move |_, w, cx| on(Act::Days(days), w, cx))
        .child(if days == 0 { t::poll_no_end() } else { t::poll_days(days as i64) })
}

pub fn view(m: &PollCompose, on: &OnAct, cx: &App) -> impl IntoElement + use<> {
    let valid = m.valid(cx) && !m.busy;
    let removable = m.answers.len() > 2;
    let multi = on.clone();
    let card = div()
        .id("poll-card")
        .w_full()
        .max_w(px(440.))
        .max_h(gpui::relative(0.92))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .pt(px(18.))
        .pb(px(16.))
        .px(px(20.))
        .rounded(px(18.))
        .border_1()
        .border_color(c(0x2c2e2f))
        .bg(c(0x101010))
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.55),
            offset: gpui::point(px(0.), px(18.)),
            blur_radius: px(60.),
            spread_radius: px(0.),
            inset: false,
        }])
        .occlude()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .mb(px(18.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(svg().path("ui/poll.svg").size(px(18.)).text_color(c(ACCENT)))
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(19.))
                                .line_height(px(24.))
                                .text_color(c(0xffffff))
                                .child(t::poll_create()),
                        ),
                )
                .child({
                    let close = on.clone();
                    div()
                        .id("poll-close")
                        .px(px(6.))
                        .py(px(4.))
                        .cursor_pointer()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(14.))
                        .line_height(px(14.))
                        .text_color(white_a(0.4))
                        .hover(|d| d.text_color(c(0xffffff)))
                        .on_click(move |_, w, cx| close(Act::Close, w, cx))
                        .child("✕")
                }),
        )
        .when(m.for_post, |d| d.child(div().mb(px(18.)).text_size(px(13.5)).line_height(px(19.)).text_color(white_a(0.55)).child(t::poll_title_asks())))
        .when(!m.for_post, |d| d.child(label(&t::poll_question())).child(field(&m.question).mb(px(18.))))
        .child(label(&t::poll_answers()))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .children(m.answers.iter().enumerate().map(|(i, a)| answer_row(i, a, removable, m.multi, on))),
        )
        .when(m.answers.len() < MAX_OPTIONS, |d| {
            let add = on.clone();
            d.child(
                div()
                    .id("poll-add")
                    .mt(px(8.))
                    .ml(px(22.))
                    .mr(px(36.))
                    .flex_shrink_0()
                    .h(px(36.))
                    .rounded(px(10.))
                    .border_1()
                    .border_dashed()
                    .border_color(c(0x333333))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(6.))
                    .cursor_pointer()
                    .text_size(px(13.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(white_a(0.6))
                    .hover(|d| d.text_color(c(0xffffff)).border_color(c(0x4a4a4a)))
                    .on_click(move |_, w, cx| add(Act::Add, w, cx))
                    .child(svg().path("icons/plus.svg").size(px(14.)).text_color(white_a(0.6)))
                    .child(t::poll_add_answer()),
            )
        })
        .child(
            div()
                .mt(px(18.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().text_size(px(14.5)).line_height(px(22.)).text_color(white_a(0.8)).child(t::poll_multiple()))
                        .child(div().text_size(px(12.5)).line_height(px(17.5)).text_color(c(0x7a7a7a)).child(t::poll_multiple_desc())),
                )
                .child(crate::settings::toggle("poll-multi", m.multi, false, move |_, w, cx| multi(Act::Multi, w, cx))),
        )
        .child(div().mt(px(18.)).child(label(&t::poll_duration())))
        .child(div().flex().flex_wrap().gap(px(8.)).children(DAYS.iter().map(|&d| day_chip(d, m.days == d, on))))
        .child(
            div()
                .mt(px(16.))
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.5))
                .line_height(px(17.5))
                .text_color(c(0x8a8a8a))
                .child(svg().path("icons/eye.svg").size(px(13.)).flex_shrink_0().text_color(c(0x8a8a8a)))
                .child(t::poll_visible_note()),
        )
        .children(m.error.clone().map(|e| {
            div()
                .mt(px(12.))
                .text_size(px(12.5))
                .line_height(px(17.5))
                .text_color(c(crate::timeline::DANGER))
                .child(crate::coretext::say(&e).into_owned())
        }))
        .child(
            div()
                .mt(px(20.))
                .flex()
                .justify_end()
                .gap(px(8.))
                .child({
                    let cancel = on.clone();
                    div()
                        .id("poll-cancel")
                        .h(px(34.))
                        .px(px(14.))
                        .rounded(px(8.))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(14.))
                        .text_color(c(0xcfcfcf))
                        .hover(|d| d.text_color(c(0xffffff)).underline())
                        .on_click(move |_, w, cx| cancel(Act::Close, w, cx))
                        .child(t::dialog_cancel())
                })
                .child({
                    let submit = on.clone();
                    div()
                        .id("poll-post")
                        .h(px(34.))
                        .px(px(14.))
                        .rounded(px(8.))
                        .flex()
                        .items_center()
                        .bg(c(PRIMARY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(14.))
                        .text_color(c(0x000000))
                        .when(!valid, |d| d.opacity(0.45))
                        .when(valid, |d| d.cursor_pointer().on_click(move |_, w, cx| submit(Act::Submit, w, cx)))
                        .child(if m.for_post { t::poll_add_to_post() } else if m.busy { t::poll_posting() } else { t::poll_post() })
                }),
        );
    let close = on.clone();
    gpui::deferred(
        div()
            .id("poll-overlay")
            .absolute()
            .inset_0()
            .bg(ca(0, 0, 0, 0.72))
            .flex()
            .items_center()
            .justify_center()
            .p(px(16.))
            .occlude()
            .on_click(move |_, w, cx| close(Act::Close, w, cx))
            .child(crate::kit::pop("poll-pop", card, 160)),
    )
    .with_priority(13)
}

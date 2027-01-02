//! A channel's description: its line in the header, and the card that shows all of it.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnimationExt as _, AnyElement, App, Edges, FontWeight, ScrollHandle, SharedString, Window, div, px};

use crate::data::Store;
use crate::inline::{Inline, Look, OnClick, Target};
use crate::kit::Tipped as _;
use crate::media::Media;
use crate::theme::*;

/// The open card. It names its channel only, so an edit shows as it arrives.
pub struct View {
    pub channel: String,
    pub revealed: HashSet<u32>,
    scroll: ScrollHandle,
}

impl View {
    pub fn new(channel: String) -> View {
        View { channel, revealed: HashSet::new(), scroll: ScrollHandle::new() }
    }
}

/// `text` as a bio draws it: links clickable, Vector links as pills, npubs as mentions.
pub fn text(store: &Store, media: &RefCell<Media>, key: &str, text: &str, revealed: &HashSet<u32>, look: Look) -> Inline {
    let custom = crate::timeline::custom_emoji(store, media, &[]);
    let name_of = |npub: &str| store.name(npub);
    let go = |url: &str, look: &Look| crate::golinks::pill(store, url, None, look);
    let atoms = crate::markdown::cache::plain(
        key,
        text,
        &crate::markdown::Ctx {
            base: look.clone(),
            revealed,
            custom: custom.as_ref().map(|f| f as &dyn Fn(&str, f32) -> Option<crate::media::Custom>),
            now: store.now_ms() as f64 / 1000.,
            mention: Some(&name_of),
            tags: &[],
            mask: Some(&|t: &str| store.stream_mask(t)),
            colors: &[],
            go: Some(&go),
        },
    );
    crate::inline::inline(atoms, look)
}

pub fn render(
    view: &View,
    store: &Store,
    media: &RefCell<Media>,
    on_close: Rc<dyn Fn(&mut Window, &mut App)>,
    on_click: OnClick,
) -> Option<AnyElement> {
    let ch = store.community_of(&view.channel)?.channel(&view.channel)?;
    let topic = ch.topic.as_deref().filter(|t| !t.is_empty())?;
    let slim = is_slim();
    // A line break after a line break is no line of its own, so a blank one holds a space.
    let spaced = topic.split('\n').map(|l| if l.trim().is_empty() { " " } else { l }).collect::<Vec<_>>().join("\n");
    let body = text(store, media, &format!("topic-card-{}", view.channel), &spaced, &view.revealed, Look::new(INTER, 14.5, 22., white_a(0.85)))
        .id("channel-topic-text")
        .on_click(on_click)
        .selectable_alone(2, &view.channel);
    let close = on_close.clone();
    let head = div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(8.))
        .pl(px(20.))
        .pr(px(12.))
        .pt(px(14.))
        .pb(px(4.))
        .child(gpui::svg().path(crate::community::channel_glyph(ch)).size(px(18.)).flex_shrink_0().text_color(white_a(0.45)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_family(RUBIK)
                .font_weight(FontWeight::BOLD)
                .text_size(px(17.))
                .line_height(px(24.))
                .text_color(c(TEXT))
                .child(ch.name.clone()),
        )
        .child(
            div()
                .id("channel-topic-close")
                .tip(crate::t::dialog_close())
                .size(px(30.))
                .flex_shrink_0()
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.07)))
                .on_click(move |_, w, cx| close(w, cx))
                .child(gpui::svg().path("icons/x.svg").size(px(15.)).text_color(white_a(0.55))),
        );
    let card = crate::kit::modal_card()
        .id("channel-topic-card")
        .occlude()
        .w(px(560.))
        .max_w_full()
        .max_h_full()
        .overflow_hidden()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(head)
        .child(
            // The padding is the fades' room: at either end of the scroll they cover no text.
            div()
                .id("channel-topic-scroll")
                .track_scroll(&view.scroll)
                .min_h_0()
                .flex_shrink(1.)
                .overflow_y_scroll()
                .fade_out(Edges { top: px(14.), bottom: px(20.), ..Default::default() })
                .px(px(20.))
                .pt(px(14.))
                .pb(px(20.))
                .child(body),
        );
    Some(
        div()
            .id("channel-topic")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(px(if slim { 14. } else { 24. }))
            .pt(px(if slim { 14. } else { 24. } + crate::ui::CHROME_H))
            .bg(ca(0, 0, 0, 0.66))
            .font_family(INTER)
            .on_click(move |_, w, cx| on_close(w, cx))
            .child(card)
            .with_animation("channel-topic-in", gpui::Animation::new(std::time::Duration::from_millis(160)).with_easing(gpui::ease_out_quint()), |d, t| d.opacity(t))
            .into_any_element(),
    )
}

/// The header's one line of it. A link, mention or emoji takes its own click; anywhere else
/// on the line is left to the row around it.
pub fn line(store: &Store, media: &RefCell<Media>, channel: &str, topic: &str, look: Look, on: Rc<dyn Fn(Target, &mut Window, &mut App)>) -> Inline {
    let one = crate::kit::one_line(topic);
    text(store, media, &format!("topic-line-{channel}"), &one, &HashSet::new(), look)
        .id(SharedString::from("channel-topic-line"))
        .on_click(Rc::new(move |target, w, cx| {
            cx.stop_propagation();
            on(target, w, cx)
        }))
        .single_line()
}

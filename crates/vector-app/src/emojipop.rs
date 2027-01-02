//! The card an in-chat emoji opens: its picture large beside its name, then what it is — a
//! stock emoji's category, or whether a custom one's pack is among yours.

use std::rc::Rc;

use gpui::prelude::*;
use gpui::AnimationExt as _;
use gpui::{AnyElement, App, Bounds, Pixels, Point, SharedString, Size, Window, div, point, px};

use crate::kit::Tipped as _;
use crate::theme::*;

const WIDTH: f32 = 300.;
const MARGIN: f32 = 8.;
/// Clear of the emoji pressed, whose centre the pointer is near.
const GAP: f32 = 14.;
/// The card's height without and with its pack row, for choosing a side before it is measured.
const HEIGHT: f32 = 110.;
const HEIGHT_PACK: f32 = 160.;
/// The big picture's box, and the picture inside it.
const BOX: f32 = 64.;
pub const PIC: f32 = 52.;
/// A name this long is likely cut at the card's width, and carries the whole in a tooltip.
const LONG: usize = 20;

pub enum Kind {
    Stock {
        /// The twemoji asset.
        src: SharedString,
        group: SharedString,
        /// Its `:shortcode:`.
        code: Option<SharedString>,
    },
    Custom {
        /// Where its picture is read from, as the media cache keys it.
        source: String,
        /// The equipped pack holding it: (id, title).
        pack: Option<(String, SharedString)>,
    },
}

pub struct Pop {
    /// Its name as the card heads it: a stock emoji's, or a custom one's `:shortcode:`.
    pub name: SharedString,
    pub kind: Kind,
    /// Where it was pressed, in window coordinates.
    pub at: Bounds<Pixels>,
}

#[derive(Clone)]
pub enum Act {
    Close,
    ViewPack(String),
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

/// Below the press, else above it when the card would not fit; centred on it either way.
fn place(at: Bounds<Pixels>, window: Size<Pixels>, height: f32) -> (gpui::Anchor, Point<Pixels>) {
    let x = (f32::from(at.center().x) - WIDTH / 2.).min(f32::from(window.width) - WIDTH - MARGIN).max(MARGIN);
    if f32::from(at.bottom()) + GAP + height + MARGIN <= f32::from(window.height) {
        (gpui::Anchor::TopLeft, point(px(x), at.bottom() + px(GAP)))
    } else {
        (gpui::Anchor::BottomLeft, point(px(x), at.top() - px(GAP)))
    }
}

/// `big` is the emoji's picture at [`PIC`] points.
pub fn render(pop: &Pop, big: AnyElement, window: Size<Pixels>, on: &OnAct) -> AnyElement {
    let slim = is_slim();
    let width = WIDTH.min(f32::from(window.width) - 2. * MARGIN * 2.);
    let long = pop.name.chars().count() > LONG;
    let head = div()
        .flex()
        .items_center()
        .gap(px(14.))
        .child(
            div()
                .flex_none()
                .size(px(BOX))
                .rounded(px(10.))
                .bg(white_a(0.05))
                .flex()
                .items_center()
                .justify_center()
                .child(big),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .id("emojipop-name")
                        .min_w_0()
                        .truncate()
                        .text_size(px(16.))
                        .line_height(px(20.))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(c(0xffffff))
                        .when(long, |d| d.tip(pop.name.clone()))
                        .child(pop.name.clone()),
                )
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .text_color(white_a(0.5))
                        .child(match &pop.kind {
                            Kind::Stock { group, .. } => crate::t::emojipop_stock(&**group),
                            Kind::Custom { .. } => crate::t::emojipop_custom(),
                        }),
                )
                .children(match &pop.kind {
                    Kind::Stock { code: Some(code), .. } => Some(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .font_family(crate::markdown::MONO)
                            .text_color(white_a(0.4))
                            .child(code.clone()),
                    ),
                    _ => None,
                }),
        );
    let foot = match &pop.kind {
        Kind::Stock { .. } => None,
        Kind::Custom { pack, .. } => Some(
            div()
                .mt(px(12.))
                .pt(px(12.))
                .border_t_1()
                .border_color(white_a(0.08))
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(11.))
                                .line_height(px(14.))
                                .text_color(white_a(0.45))
                                .child(if pack.is_some() { crate::t::emojipop_pack_have() } else { crate::t::emojipop_pack_none() }),
                        )
                        .children(pack.as_ref().map(|(_, title)| {
                            div()
                                .id("emojipop-pack")
                                .min_w_0()
                                .truncate()
                                .text_size(px(13.))
                                .line_height(px(17.))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(white_a(0.9))
                                .when(title.chars().count() > LONG, |d| d.tip(title.clone()))
                                .child(title.clone())
                        })),
                )
                .children(pack.as_ref().map(|(id, _)| {
                    let (on, id) = (on.clone(), id.clone());
                    div()
                        .id("emojipop-view")
                        .flex_none()
                        .h(px(29.))
                        .px(px(12.))
                        .flex()
                        .items_center()
                        .rounded(px(7.))
                        .border_1()
                        .border_color(white_a(0.08))
                        .bg(white_a(0.04))
                        .text_size(px(12.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(c(0xffffff))
                        .cursor_pointer()
                        .hover(|d| d.bg(white_a(0.1)))
                        .on_click(move |_, w, cx| {
                            cx.stop_propagation();
                            on(Act::ViewPack(id.clone()), w, cx)
                        })
                        .child(crate::t::emojipop_view_pack())
                })),
        ),
    };
    let card = div()
        .id("emoji-card")
        .aria_label(crate::t::emojipop_aria())
        .relative()
        .w(px(width))
        .p(px(14.))
        .rounded(px(12.))
        .bg(c(0x1a1a1a))
        .border_1()
        .border_color(white_a(0.08))
        .font_family(INTER)
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.55),
            offset: point(px(0.), px(10.)),
            blur_radius: px(36.),
            spread_radius: px(0.),
            inset: false,
        }])
        .occlude()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(head)
        .children(foot);
    let placed = if slim {
        div().absolute().inset_0().flex().items_center().justify_center().child(card).into_any_element()
    } else {
        let (corner, at) = place(pop.at, window, if matches!(pop.kind, Kind::Custom { .. }) { HEIGHT_PACK } else { HEIGHT });
        gpui::anchored().anchor(corner).position(at).snap_to_window_with_margin(px(MARGIN)).child(card).into_any_element()
    };
    let close = on.clone();
    // `popupFadeIn`; a phone's card sits over a dimmed chat.
    let fade = gpui::Animation::new(std::time::Duration::from_millis(150)).with_easing(crate::kit::bezier(0., 0., 0.58, 1.));
    gpui::deferred(
        div()
            .absolute()
            .inset_0()
            .occlude()
            .when(slim, |d| d.bg(ca(0, 0, 0, 0.55)))
            .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| close(Act::Close, w, cx))
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .child(placed)
            .with_animation(SharedString::from(format!("emojipop-in-{}", pop.name)), fade, |d, t| d.opacity(t)),
    )
    .with_priority(12)
    .into_any_element()
}

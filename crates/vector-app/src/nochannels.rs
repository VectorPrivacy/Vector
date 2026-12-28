//! What a Community shows in place of channels when this account has none to open.

use gpui::{div, img, prelude::*, px, AnyElement, FontWeight};

use crate::community::{Act, OnAct};
use crate::data::NoChannels;
use crate::t;
use crate::theme::{c, white_a};

/// `manage`: this account may create channels, so an empty Community is its to fill.
pub fn view(why: NoChannels, manage: bool, on: &OnAct) -> AnyElement {
    let creates = manage && why == NoChannels::NoneMade;
    let (title, body) = match why {
        NoChannels::NoneMade if manage => (t::community_no_channels_title(), t::community_no_channels_create()),
        NoChannels::NoneMade => (t::community_no_channels_title(), t::community_no_channels_wait()),
        NoChannels::NoAccess => (t::community_no_access_title(), t::community_no_access_text()),
        NoChannels::AwaitingKeys => (t::community_keys_wait_title(), t::community_keys_wait_text()),
    };
    let art = match why {
        NoChannels::AwaitingKeys => div()
            .h(px(48.))
            .mb(px(14.))
            .flex()
            .items_center()
            .child(crate::attachments::spinner(32., 3., 1., 0.25, white_a(0.1), white_a(0.55)))
            .into_any_element(),
        _ => div()
            .relative()
            .flex_none()
            .w(px(172.))
            .h(px(179.))
            .mb(px(6.))
            .child(img("icons/login/aggroboi.svg").absolute().left(px(18.)).bottom_0().size(px(136.)))
            // Only a door shut in someone's face warrants the warning sign.
            .when(why == NoChannels::NoAccess, |d| {
                d.child(img("icons/login/warning.svg").absolute().right(px(-4.)).top(px(-4.)).w(px(79.)).h(px(70.)))
            })
            .into_any_element(),
    };
    div()
        .id("community-no-channels")
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .px(px(24.))
        .py(px(24.))
        .child(art)
        .child(div().max_w(px(320.)).text_center().text_size(px(20.)).line_height(px(26.)).font_weight(FontWeight::BOLD).text_color(c(0xffffff)).child(title))
        .child(div().max_w(px(320.)).mt(px(6.)).text_center().text_size(px(14.)).line_height(px(20.)).text_color(white_a(0.55)).child(body))
        .when(creates, |d| {
            let on = on.clone();
            d.child(
                crate::kit::dialog_button("community-first-channel", t::channel_create(), true)
                    .mt(px(18.))
                    .on_click(move |_, w, cx| on(Act::NewChannel, w, cx)),
            )
        })
        .into_any_element()
}

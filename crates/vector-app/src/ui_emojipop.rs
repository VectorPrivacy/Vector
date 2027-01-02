//! The card an in-chat emoji opens: resolving what was pressed, and drawing it large.

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnyElement, Bounds, Context, Window, px};

use super::VectorApp;
use crate::emojipop::{Act, Kind, Pop};
use crate::pic::img;
use crate::timeline;

impl VectorApp {
    /// `alt` is a custom emoji's `:shortcode:` or a stock emoji's character, from message `msg`.
    pub(super) fn show_emoji(&mut self, msg: String, alt: gpui::SharedString, window: &Window, cx: &mut Context<Self>) {
        let (name, kind) = if alt.len() > 2 && alt.starts_with(':') && alt.ends_with(':') {
            let code = &alt[1..alt.len() - 1];
            let Some(url) = self.message(&msg).and_then(|m| m.emoji_tags.iter().find(|t| t.shortcode == code).map(|t| t.url.clone())) else {
                return;
            };
            let source = timeline::emoji_source(&self.store.borrow(), &url);
            let pack = self.emoji_picker.read(cx).pack_with(&url);
            (alt.clone(), Kind::Custom { source, pack })
        } else {
            let Some(e) = crate::emoji::lookup(&alt) else { return };
            let Some(src) = crate::emoji::twemoji(&alt) else { return };
            (
                crate::emoji::display_name(e),
                Kind::Stock { src, group: crate::emoji::group_name(e), code: (!e.shortcode.is_empty()).then(|| format!(":{}:", e.shortcode).into()) },
            )
        };
        self.menu = None;
        self.emoji_pop = Some(Pop {
            name,
            kind,
            at: Bounds::new(window.mouse_position(), gpui::size(px(0.), px(0.))),
        });
        cx.notify();
    }

    pub(super) fn emoji_card(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let pop = self.emoji_pop.as_ref()?;
        let big = match &pop.kind {
            Kind::Stock { src, .. } => crate::kit::sharp_svg(src.clone(), crate::emojipop::PIC, window, cx).into_any_element(),
            Kind::Custom { source, .. } => match self.media.borrow_mut().custom_big(source, crate::emojipop::PIC) {
                crate::media::Custom::Ready(image) => img(gpui::ImageSource::Render(image))
                    .size(px(crate::emojipop::PIC))
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element(),
                crate::media::Custom::Pending => crate::kit::emoji_loading(crate::emojipop::PIC).into_any_element(),
                crate::media::Custom::Missing(_) => gpui::div().into_any_element(),
            },
        };
        if matches!(pop.kind, Kind::Custom { .. }) {
            crate::media::pump(&self.media, cx.entity().downgrade(), self.live, cx);
        }
        let app = cx.entity().downgrade();
        let on: crate::emojipop::OnAct = Rc::new(move |act, _, cx| {
            app.update(cx, |app, cx| match act {
                Act::Close => {
                    app.emoji_pop = None;
                    cx.notify();
                }
                Act::ViewPack(id) => {
                    app.emoji_pop = None;
                    app.open_pack_details(id, cx);
                }
            })
            .ok();
        });
        let pop = self.emoji_pop.as_ref()?;
        Some(crate::emojipop::render(pop, big, crate::kit::safe_size(window), &on))
    }
}

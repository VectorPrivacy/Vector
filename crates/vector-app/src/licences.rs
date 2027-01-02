//! The Open Source Licences window: every component Vector ships with, its licence and its text.
//! `scripts/licences.py` writes the list; it is unpacked when the window opens and goes with it.

use std::cell::Cell;
use std::ops::Range;

use gpui::prelude::*;
use gpui::{
    AnyElement, App, Bounds, Context, Entity, Focusable as _, FontWeight, ScrollHandle, SharedString, TitlebarOptions, UniformListScrollHandle, Window, WindowBounds, WindowHandle, WindowOptions, div, px, size,
    uniform_list,
};
use serde::Deserialize;

use crate::composer::{InputChanged, Nav, TextInput};
use crate::lang::LangFonts as _;
use crate::t;
use crate::theme::*;

static PACKED: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/licences.br"));

thread_local! {
    static OPEN: Cell<Option<WindowHandle<Licences>>> = const { Cell::new(None) };
}

#[derive(Deserialize)]
struct Item {
    #[cfg(test)]
    #[serde(rename = "crate", default)]
    krate: Option<String>,
    name: SharedString,
    #[serde(default)]
    version: Option<SharedString>,
    licence: SharedString,
    url: SharedString,
    #[serde(default)]
    credit: Option<SharedString>,
    #[serde(default)]
    texts: Vec<usize>,
    #[serde(default)]
    main: bool,
}

#[derive(Deserialize)]
struct Credits {
    items: Vec<Item>,
    texts: Vec<SharedString>,
}

impl Credits {
    fn load() -> Credits {
        let mut json = Vec::new();
        brotli_decompressor::BrotliDecompress(&mut &PACKED[..], &mut json).expect("packed by build.rs");
        serde_json::from_slice(&json).expect("written by scripts/licences.py")
    }

    /// The list as drawn: the items matching `query`, under the heading for their group.
    fn rows(&self, query: &str) -> Vec<Row> {
        let query = query.trim().to_lowercase();
        let mut rows = vec![];
        let mut group = None;
        for (i, item) in self.items.iter().enumerate() {
            if !item.name.to_lowercase().contains(&query) && !item.licence.to_lowercase().contains(&query) {
                continue;
            }
            if group.replace(item.main) != Some(item.main) {
                rows.push(Row::Heading(item.main));
            }
            rows.push(Row::Item(i));
        }
        rows
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Row {
    /// Over the main components, or over the rest.
    Heading(bool),
    Item(usize),
}

pub struct Licences {
    credits: Credits,
    rows: Vec<Row>,
    chosen: usize,
    search: Entity<TextInput>,
    list: UniformListScrollHandle,
    text: ScrollHandle,
}

/// Opens the window, or brings it to the front.
pub fn open(cx: &mut App) {
    if let Some(handle) = OPEN.get()
        && handle.update(cx, |_, window, _| window.activate_window()).is_ok()
    {
        return;
    }
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions { title: Some(t::menus_licences()), ..Default::default() }),
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(900.), px(620.)), cx))),
        window_min_size: Some(size(px(640.), px(400.))),
        app_id: Some("io.vectorapp".into()),
        ..Default::default()
    };
    match cx.open_window(options, |window, cx| cx.new(|cx| Licences::new(window, cx))) {
        Ok(handle) => {
            OPEN.set(Some(handle));
            handle.update(cx, |_, window, _| window.activate_window()).ok();
        }
        Err(e) => log::warn!("[licences] window: {e}"),
    }
}

impl Licences {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let credits = Credits::load();
        let rows = credits.rows("");
        let search = cx.new(|cx| {
            let mut input = TextInput::localised(t::licences_search, cx).with_look(crate::composer::Look {
                size: px(13.),
                line_height: px(17.),
                weight: FontWeight::NORMAL,
                ..crate::kit::field_look()
            });
            input.set_nav(true);
            input
        });
        cx.subscribe(&search, |this, input, _: &InputChanged, cx| {
            this.rows = this.credits.rows(input.read(cx).text());
            let first = this.rows.iter().find_map(|r| if let Row::Item(i) = r { Some(*i) } else { None });
            if !this.rows.contains(&Row::Item(this.chosen))
                && let Some(first) = first
            {
                this.choose(first, cx);
            }
            this.list.scroll_to_item(0, gpui::ScrollStrategy::Top);
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&search, window, |this, _, nav: &Nav, window, cx| match nav {
            Nav::Up => this.step(false, cx),
            Nav::Down => this.step(true, cx),
            Nav::Close => window.remove_window(),
            Nav::Pick => {}
        })
        .detach();
        window.focus(&search.focus_handle(cx), cx);
        cx.on_release(|_, _| OPEN.set(None)).detach();
        Licences { credits, rows, chosen: 0, search, list: UniformListScrollHandle::new(), text: ScrollHandle::new() }
    }

    fn choose(&mut self, item: usize, cx: &mut Context<Self>) {
        if self.chosen != item {
            self.chosen = item;
            self.text.set_offset(Default::default());
        }
        cx.notify();
    }

    fn step(&mut self, down: bool, cx: &mut Context<Self>) {
        let Some(at) = self.rows.iter().position(|r| *r == Row::Item(self.chosen)) else { return };
        let next = |i: &usize| matches!(self.rows[*i], Row::Item(_));
        let to = if down { (at + 1..self.rows.len()).find(next) } else { (0..at).rev().find(next) };
        if let Some(to) = to
            && let Row::Item(item) = self.rows[to]
        {
            self.choose(item, cx);
            self.list.scroll_to_item(to, gpui::ScrollStrategy::Nearest);
        }
    }

    fn row(&self, at: usize, cx: &mut Context<Self>) -> AnyElement {
        let base = div().w_full().h(px(28.)).px(px(10.)).flex().items_center();
        match self.rows[at] {
            Row::Heading(main) => base
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(white_a(0.45))
                .child(if main { t::licences_main() } else { t::licences_others() })
                .into_any_element(),
            Row::Item(i) => {
                let item = &self.credits.items[i];
                let on = i == self.chosen;
                base.id(i)
                    .gap(px(8.))
                    .rounded(px(6.))
                    .when(on, |d| d.bg(white_a(0.1)))
                    .when(!on, |d| d.hover(|d| d.bg(white_a(0.05))))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.choose(i, cx)))
                    .child(div().flex_1().min_w_0().truncate().child(item.name.clone()))
                    .child(div().flex_shrink_0().max_w(px(96.)).truncate().text_size(px(11.)).text_color(white_a(0.4)).child(item.licence.clone()))
                    .into_any_element()
            }
        }
    }

    fn detail(&self) -> AnyElement {
        let item = &self.credits.items[self.chosen];
        let about = match &item.version {
            Some(v) => t::licences_about(item.licence.as_ref(), v.as_ref()),
            None => item.licence.clone(),
        };
        let url = item.url.clone();
        // Licences are English whatever the app's language, so they read left to right.
        let paragraphs = |text: &str| text.split("\n\n").map(|p| div().child(SharedString::from(p.to_owned()))).collect::<Vec<_>>();
        let mut body = div().keep_ltr().w_full().flex().flex_col().gap(px(12.)).text_size(px(12.)).line_height(px(18.)).text_color(white_a(0.7));
        if let Some(credit) = &item.credit {
            body = body.child(div().flex().flex_col().gap(px(10.)).text_size(px(13.)).line_height(px(19.)).text_color(c(TEXT)).children(paragraphs(credit)));
        }
        for text in &item.texts {
            body = body.child(div().h(px(1.)).flex_shrink_0().bg(white_a(0.08))).children(paragraphs(&self.credits.texts[*text]));
        }
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(24.))
                    .pt(px(20.))
                    .pb(px(14.))
                    .flex()
                    .items_start()
                    .gap(px(16.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(div().text_size(px(18.)).line_height(px(24.)).font_weight(FontWeight::BOLD).child(item.name.clone()))
                            .child(div().mt(px(2.)).text_size(px(12.)).line_height(px(17.)).text_color(white_a(0.5)).child(about)),
                    )
                    .child(
                        div()
                            .id("licences-website")
                            .flex_shrink_0()
                            .px(px(12.))
                            .py(px(5.))
                            .rounded(px(6.))
                            .bg(white_a(0.08))
                            .hover(|d| d.bg(white_a(0.14)))
                            .text_size(px(12.))
                            .line_height(px(17.))
                            .cursor_pointer()
                            .on_click(move |_, _, cx| cx.open_url(&url))
                            .child(t::licences_website()),
                    ),
            )
            .child(div().id("licences-text").flex_1().min_h_0().overflow_y_scroll().track_scroll(&self.text).px(px(24.)).pb(px(24.)).child(body))
            .into_any_element()
    }
}

impl Render for Licences {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let list = if self.rows.is_empty() {
            div().p(px(10.)).text_color(white_a(0.45)).child(t::licences_none()).into_any_element()
        } else {
            uniform_list("licences-list", self.rows.len(), cx.processor(|this, range: Range<usize>, _, cx| range.map(|i| this.row(i, cx)).collect::<Vec<_>>()))
                .track_scroll(&self.list)
                .size_full()
                .into_any_element()
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(c(CHROME_BG))
            .font_family(INTER)
            .lang_fonts()
            .text_size(px(13.))
            .line_height(px(18.))
            .text_color(c(TEXT))
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(20.))
                    .py(px(12.))
                    .border_b_1()
                    .border_color(c(DIVIDER))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(div().flex_1().text_color(white_a(0.6)).child(t::licences_intro()))
                    // No title bar in Game Mode.
                    .when(crate::steam::game_mode(), |d| {
                        d.child(
                            div()
                                .id("licences-close")
                                .px(px(12.))
                                .py(px(8.))
                                .rounded(px(6.))
                                .bg(white_a(0.08))
                                .cursor_pointer()
                                .on_click(|_, window, _| window.remove_window())
                                .child(t::window_close()),
                        )
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(
                        div()
                            .w(px(290.))
                            .flex_shrink_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .border_r_1()
                            .border_color(c(DIVIDER))
                            .child(div().m(px(10.)).flex_shrink_0().px(px(10.)).py(px(7.)).rounded(px(7.)).bg(white_a(0.06)).child(self.search.clone()))
                            .child(div().flex_1().min_h_0().px(px(6.)).child(list)),
                    )
                    .child(self.detail()),
            )
            .children(crate::chrome::resize_handles(window))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_component_is_whole() {
        let credits = Credits::load();
        assert!(credits.items.len() > 500);
        for item in &credits.items {
            assert!(!item.name.is_empty() && !item.licence.is_empty(), "{}", item.name);
            assert!(item.url.starts_with("http"), "{}: {}", item.name, item.url);
            assert!(!item.texts.is_empty() || item.credit.is_some(), "{} carries no text", item.name);
            for t in &item.texts {
                assert!(credits.texts[*t].len() > 100, "{}", item.name);
            }
        }
    }

    /// Every crate this build links, less Vector's own; versions may trail until the next release.
    #[test]
    fn every_linked_crate_is_credited() {
        let credits = Credits::load();
        let credited: BTreeSet<&str> = credits.items.iter().filter_map(|i| i.krate.as_deref()).collect();
        let args = ["tree", "--locked", "--offline", "-e", "normal", "--prefix", "none", "-f", "{p}"];
        let out = std::process::Command::new(env!("CARGO")).args(args).current_dir(env!("CARGO_MANIFEST_DIR")).output().expect("cargo tree");
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let tree = String::from_utf8(out.stdout).unwrap();
        let missing: BTreeSet<&str> = tree
            .lines()
            .filter(|l| !l.contains("/crates/") || l.contains("/vend"))
            .filter_map(|l| l.split_whitespace().next())
            .filter(|name| !credited.contains(name))
            .collect();
        assert!(tree.lines().count() > 500);
        assert!(missing.is_empty(), "run scripts/licences.py: {missing:?}");
    }

    #[test]
    fn a_component_reads_its_version_then_its_licence() {
        assert_eq!(t::licences_about("MIT", "1.2.3").as_ref(), "Version 1.2.3 · MIT");
    }

    #[test]
    fn the_named_components_come_first() {
        let credits = Credits::load();
        let main: Vec<&str> = credits.items.iter().take_while(|i| i.main).map(|i| i.name.as_ref()).collect();
        for name in ["GPUI (Zed Industries)", "FFmpeg", "rav1d", "whisper.cpp and ggml", "Opus", "nostr-sdk", "iroh", "Twemoji"] {
            assert!(main.contains(&name), "{name}");
        }
        assert!(credits.items[main.len()..].iter().all(|i| !i.main));
    }

    #[test]
    fn search_keeps_headings_only_over_what_matches() {
        let credits = Credits::load();
        assert!(credits.rows("no such component").is_empty());
        let rows = credits.rows("ffmpeg");
        assert_eq!(rows[0], Row::Heading(true));
        assert_eq!(rows.iter().filter(|r| matches!(r, Row::Heading(_))).count(), 2);
        assert_eq!(credits.rows("").len(), credits.items.len() + 2);
    }
}

//! One function per screen, laid out as the mock lays them out.

use std::time::Duration;

use gpui::{
    Context, FontWeight, HighlightStyle, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, StyledText, Window, div,
    prelude::*, px, radians,
};

use super::kit::*;
use super::{Kind, Screen, Setup};
use vector_installer::engine::{Failure, Step};
use vector_installer::plan::Offer;
use vector_installer::strings::fill;
use vector_installer::sys::human_size;

const PAD_L: f32 = 44.;

fn footer() -> gpui::Div {
    div().flex_none().pl(px(PAD_L)).pr(px(30.)).pb(px(24.)).flex().items_center().gap(px(12.))
}

fn spacer() -> gpui::Div {
    div().flex_1()
}

fn sub_with_motto(this: &Setup) -> StyledText {
    let s = this.s();
    let text = format!("{}{}{}", s.sub, s.motto, s.sub_end);
    let start = s.sub.len();
    let end = start + s.motto.len();
    StyledText::new(text).with_highlights([(start..end, HighlightStyle { color: Some(c(ACCENT)), font_weight: Some(FontWeight::SEMIBOLD), ..Default::default() })])
}

fn feature(path: &'static str, head: &'static str, sub: &'static str) -> gpui::Div {
    div()
        .min_h(px(54.))
        .min_w_0()
        .flex()
        .items_center()
        .gap(px(14.))
        .child(div().size(px(34.)).flex_none().rounded(px(10.)).bg(c(0x121212)).border_1().border_color(c(LINE)).flex().items_center().justify_center().child(icon(path, 17., c(ACCENT))))
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(head))
                .child(div().mt(px(2.)).text_size(px(12.)).line_height(px(17.)).text_color(c(DIM)).child(sub)),
        )
}

fn toggle_row(id: &'static str, label: &'static str, t: f32, border: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .justify_between()
        .items_center()
        .py(px(9.))
        .text_size(px(13.))
        .text_color(c(0xd6d6d6))
        .cursor_pointer()
        .when(border, |d| d.border_t_1().border_color(c(LINE_SOFT)))
        .child(label)
        .child(switch(t))
}

pub fn welcome(this: &Setup, cx: &mut Context<Setup>) -> impl IntoElement {
    let s = this.s();
    let size_mb = this.survey.shown_size.or(this.manifest.as_ref().map(|m| m.exe_len)).unwrap_or(0) / (1024 * 1024);
    let left = div()
        .flex_1()
        .min_w_0()
        .pl(px(PAD_L))
        .pb(px(12.))
        .flex()
        .flex_col()
        .justify_center()
        .child(title(s.welcome, 36.).mb(px(10.)))
        .child(div().max_w(px(380.)).text_size(px(15.)).line_height(px(23.)).text_color(c(0xa8a8a8)).child(sub_with_motto(this)))
        .when(!this.custom, |d| {
            d.child(
                div()
                    .mt(px(22.))
                    .max_w(px(370.))
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(feature("lock.svg", s.f1, s.f1s))
                    .child(feature("phone-off.svg", s.f2, s.f2s))
                    .child(feature("gamepad.svg", s.f3, s.f3s)),
            )
        })
        .when(this.custom, |d| {
            d.child(
                div()
                    .mt(px(20.))
                    .max_w(px(380.))
                    .px(px(14.))
                    .py(px(6.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(c(LINE))
                    .bg(ca(0x0c0c0c, 0.85))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .items_center()
                            .gap(px(10.))
                            .py(px(9.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .child(div().text_size(px(13.)).text_color(c(0xd6d6d6)).child(s.folder))
                                    .child(div().mt(px(2.)).text_size(px(11.)).text_color(c(FAINT)).child(this.num(fill(s.space, &[&size_mb.max(1).to_string()])))),
                            )
                            .child(
                                div()
                                    .id("folder")
                                    .max_w(px(230.))
                                    .min_w_0()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .px(px(9.))
                                    .py(px(6.))
                                    .rounded(px(7.))
                                    .border_1()
                                    .border_color(c(0x242424))
                                    .bg(c(0x101010))
                                    .text_size(px(11.))
                                    .text_color(c(0xd6d6d6))
                                    .cursor_pointer()
                                    .hover(|st| st.bg(c(HOVER)))
                                    .on_click(cx.listener(|this, _, _, cx| this.pick_folder(cx)))
                                    .child(icon("folder.svg", 12., c(DIM)))
                                    .child(div().min_w_0().truncate().child(this.dir.display().to_string())),
                            ),
                    )
                    .child(toggle_row("desktop", s.desktop, this.desktop.now(), true).on_click(cx.listener(|this, _, _, cx| {
                        Setup::flip(&mut this.desktop);
                        cx.notify();
                    })))
                    .child(toggle_row("startup", s.startup, this.startup.now(), true).on_click(cx.listener(|this, _, _, cx| {
                        Setup::flip(&mut this.startup);
                        cx.notify();
                    }))),
            )
        });
    let logo = div()
        .w(px(250.))
        .flex_none()
        .pr(px(20.))
        .flex()
        .items_center()
        .justify_center()
        .relative()
        .child(div().absolute().left(px(115.)).top(gpui::relative(0.5)).child(glow(300., 0.30)))
        .child(gpui::img("logo-mark.svg").w(px(118.)).h(px(203.)));
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().flex_1().min_h_0().flex().child(left).child(logo))
        .child(
            footer()
                .child(div().flex_1().min_w_0().flex().items_center().gap(px(6.)).text_size(px(11.)).text_color(c(FAINT)).child(icon("user.svg", 13., c(FAINT))).child(div().min_w_0().child(s.per_user)))
                .child(ghost("customise", if this.custom { s.hide } else { s.customise }).on_click(cx.listener(|this, _, _, cx| {
                    this.custom = !this.custom;
                    cx.notify();
                })))
                .child(primary("install", s.install, ACCENT, true).on_click(cx.listener(|this, _, window, cx| this.begin(Kind::Install, window, cx)))),
        )
}

fn choice(id: &'static str, path: &'static str, head: &'static str, sub: &'static str, lead: bool, danger: bool) -> gpui::Stateful<gpui::Div> {
    let (bg, fg) = if lead {
        (c(ACCENT), c(INK))
    } else if danger {
        (c(0x1c1010), c(DANGER))
    } else {
        (c(LINE_SOFT), c(0xd6d6d6))
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(16.))
        .py(px(14.))
        .rounded(px(12.))
        .border_1()
        .border_color(if lead { c(ACCENT) } else { c(LINE) })
        .bg(ca(CARD, 0.9))
        .cursor_pointer()
        .hover(|st| st.bg(c(0x141414)))
        .child(badge(path, 36., 18., bg, fg))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child(head))
                .child(div().mt(px(2.)).text_size(px(12.)).text_color(c(0x9a9a9a)).child(sub)),
        )
}

pub fn existing(this: &Setup, cx: &mut Context<Setup>) -> impl IntoElement {
    let s = this.s();
    let have = this.existing.as_ref().map(|e| e.version.clone()).unwrap_or_default();
    let has_app = this.manifest.is_some();
    let newer = this.offer == Offer::Downgrade;
    let mut cards = div().mt(px(24.)).flex().flex_col().gap(px(10.));
    if has_app && this.offer == Offer::Update {
        cards = cards.child(
            choice("update", "arrow-up.svg", s.update, s.update_sub, true, false)
                .child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(c(ACCENT)).keep_ltr().child(format!("{have} \u{2192} {}", this.bundled_version())))
                .on_click(cx.listener(|this, _, window, cx| this.begin(Kind::Update, window, cx))),
        );
    }
    if has_app && this.offer == Offer::Reinstall {
        cards = cards.child(choice("reinstall", "refresh.svg", s.reinstall, s.reinstall_sub, true, false).on_click(cx.listener(|this, _, window, cx| this.begin(Kind::Update, window, cx))));
    }
    let msi = this.existing.as_ref().is_some_and(|e| e.msi.is_some());
    if !newer && !msi {
        cards = cards.child(choice("repair", "wrench.svg", s.repair, s.repair_sub, this.offer == Offer::Repair, false).on_click(cx.listener(|this, _, window, cx| {
            this.go(Screen::Repair, window, cx)
        })));
    }
    cards = cards.child(choice("uninstall", "bin.svg", s.uninstall, s.uninstall_sub, false, true).on_click(cx.listener(|this, _, window, cx| this.go(Screen::Uninstall, window, cx))));
    div()
        .size_full()
        .flex()
        .flex_col()
        .pt(px(12.))
        .px(px(PAD_L))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.))
                .child(app_mark(56.))
                .child(div().flex().flex_col().child(title(if newer { s.found_newer } else { s.found }, 24.)).child(line(fill(s.found_sub, &[&have]), 12., DIM).mt(px(4.)))),
        )
        .child(cards)
}

/// The chevron on a dark tile, lit from behind: the app as the installer shows it.
fn app_mark(size: f32) -> gpui::Div {
    div()
        .size(px(size))
        .flex_none()
        .rounded(px(size * 0.27))
        .bg(c(0x111111))
        .border_1()
        .border_color(c(LINE))
        .shadow(vec![gpui::BoxShadow { color: ca(ACCENT, 0.25 * GLOW), offset: gpui::point(px(0.), px(0.)), blur_radius: px(30.), spread_radius: px(0.), inset: false }])
        .flex()
        .items_center()
        .justify_center()
        .child(gpui::img("logo-mark-md.svg").w(px(16.8)).h(px(29.)))
}

fn back_footer(this: &Setup, cx: &mut Context<Setup>, go: impl IntoElement) -> gpui::Div {
    let s = this.s();
    let can_go_back = this.home == Screen::Existing && this.screen != this.home && this.manifest.is_some() || this.screen == Screen::Repair;
    div()
        .flex_none()
        .pt(px(14.))
        .pl(px(PAD_L))
        .pr(px(30.))
        .pb(px(22.))
        .flex()
        .items_center()
        .gap(px(12.))
        .when(can_go_back, |d| d.child(ghost("back", s.back).on_click(cx.listener(|this, _, window, cx| this.go(Screen::Existing, window, cx)))))
        .child(spacer())
        .child(go)
}

pub fn repair(this: &Setup, cx: &mut Context<Setup>) -> impl IntoElement {
    let s = this.s();
    let grid = div().flex().flex_wrap().gap(px(10.)).children(s.fixes.iter().map(|(t, d)| {
        div()
            .w(px((super::W - 2. * PAD_L - 10.) / 2.))
            .flex()
            .gap(px(10.))
            .items_start()
            .px(px(14.))
            .py(px(12.))
            .rounded(px(12.))
            .border_1()
            .border_color(c(LINE))
            .bg(ca(CARD, 0.9))
            .child(icon("check.svg", 16., c(ACCENT)).mt(px(1.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).child(*t))
                    .child(div().mt(px(2.)).text_size(px(11.)).line_height(px(16.)).text_color(c(DIM)).child(*d)),
            )
    }));
    let reset = div()
        .id("reset")
        .mt(px(12.))
        .flex()
        .justify_between()
        .items_center()
        .gap(px(12.))
        .px(px(14.))
        .py(px(12.))
        .rounded(px(12.))
        .border_1()
        .border_dashed()
        .border_color(c(0x262626))
        .cursor_pointer()
        .hover(|st| st.bg(c(0x101010)))
        .on_click(cx.listener(|this, _, _, cx| {
            Setup::flip(&mut this.clear_images);
            cx.notify();
        }))
        .child(
            div()
                .flex()
                .flex_col()
                .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(c(0xd6d6d6)).child(s.reset_caches))
                .child(div().mt(px(2.)).text_size(px(11.)).text_color(c(DIM)).child(s.reset_sub)),
        )
        .child(switch(this.clear_images.now()));
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_1()
                .min_h_0()
                .pt(px(12.))
                .px(px(PAD_L))
                .flex()
                .flex_col()
                .child(title(s.repair_title, 26.).mb(px(4.)))
                .child(line(s.repair_intro, 13., DIM).mb(px(16.)))
                .child(grid)
                .child(reset),
        )
        .child(back_footer(this, cx, primary("repair-go", s.repair_go, ACCENT, true).on_click(cx.listener(|this, _, window, cx| this.begin(Kind::Repair, window, cx)))))
}

pub fn uninstall(this: &Setup, cx: &mut Context<Setup>) -> impl IntoElement {
    let s = this.s();
    let keep_sub = match this.data_size {
        Some(n) if n > 0 => this.num(fill(s.keep_sub_sized, &[&human_size(n)])),
        _ => s.keep_sub.to_string(),
    };
    let half = (super::W - 2. * PAD_L - 12.) / 2.;
    let option = |id: &'static str, path: &'static str, head: &'static str, sub: SharedString, picked: bool, danger: bool| {
        let edge = if !picked {
            c(LINE)
        } else if danger {
            c(DANGER)
        } else {
            c(ACCENT)
        };
        div()
            .id(id)
            .w(px(half))
            .p(px(16.))
            .rounded(px(14.))
            .border_1()
            .border_color(edge)
            .bg(ca(CARD, 0.9))
            .cursor_pointer()
            .hover(|st| st.bg(c(0x141414)))
            .child(badge(path, 36., 18., if danger { c(0x1c1010) } else { c(0x151515) }, if danger { c(DANGER) } else { c(ACCENT) }).mb(px(12.)))
            .child(div().text_size(px(14.)).font_weight(FontWeight::BOLD).child(head))
            .child(div().mt(px(4.)).text_size(px(12.)).line_height(px(17.)).text_color(c(0x9a9a9a)).child(sub))
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_1()
                .min_h_0()
                .pt(px(12.))
                .px(px(PAD_L))
                .flex()
                .flex_col()
                .child(title(s.uninstall_title, 26.).mb(px(4.)))
                .child(line(s.remove_intro, 13., DIM).mb(px(16.)))
                .child(
                    div()
                        .flex()
                        .gap(px(12.))
                        .child(option("keep", "layers.svg", s.keep_data, keep_sub.into(), !this.wipe, false).on_click(cx.listener(|this, _, _, cx| {
                            this.wipe = false;
                            cx.notify();
                        })))
                        .child(option("wipe", "bin.svg", s.wipe_data, s.wipe_sub.into(), this.wipe, true).on_click(cx.listener(|this, _, _, cx| {
                            this.wipe = true;
                            cx.notify();
                        }))),
                )
                .when(this.wipe, |d| {
                    d.child(
                        div()
                            .mt(px(12.))
                            .flex()
                            .gap(px(10.))
                            .items_start()
                            .px(px(14.))
                            .py(px(11.))
                            .rounded(px(12.))
                            .border_1()
                            .border_color(c(0x3a1c1d))
                            .bg(c(0x140b0b))
                            .text_size(px(12.))
                            .line_height(px(17.))
                            .text_color(c(0xf0b4b5))
                            .child(icon("warning.svg", 16., c(DANGER)).mt(px(1.)))
                            .child(div().flex_1().min_w_0().child(s.wipe_warn)),
                    )
                }),
        )
        .child(back_footer(this, cx, primary("uninstall-go", s.uninstall, DANGER, false).on_click(cx.listener(|this, _, window, cx| this.begin(Kind::Uninstall, window, cx)))))
}

pub fn running(this: &Setup, kind: Kind, cx: &mut Context<Setup>) -> impl IntoElement {
    let s = this.s();
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_1()
                .px(px(PAD_L))
                .flex()
                .flex_col()
                .justify_center()
                .child(app_mark(56.).mb(px(20.)))
                .child(title(s.running_title, 26.).mb(px(6.)))
                .child(line(s.running_sub, 13., DIM)),
        )
        .child(
            footer()
                .child(spacer())
                .child(ghost("cancel", s.cancel).on_click(cx.listener(|this, _, window, cx| {
                    let home = this.home.clone();
                    this.go(home, window, cx)
                })))
                .child(primary("close-app", s.running_go, ACCENT, true).on_click(cx.listener(move |this, _, window, cx| this.begin(kind, window, cx)))),
        )
}

fn step_label(s: &'static vector_installer::strings::Strings, step: Step) -> &'static str {
    match step {
        Step::Verify => s.step_verify,
        Step::Close => s.step_close,
        Step::Copy => s.step_copy,
        Step::Shortcuts => s.step_shortcuts,
        Step::Links => s.step_links,
        Step::Notify => s.step_notify,
        Step::Images => s.step_images,
        Step::Unlink => s.step_unlink,
        Step::RemoveApp => s.step_remove_app,
        Step::RemoveData => s.step_remove_data,
    }
}

const TIP_W: f32 = 250.;
const TIP_PAD: f32 = 18.;
const TIP_ICONS: [&str; 5] = ["gamepad.svg", "users-multi.svg", "call.svg", "palette.svg", "shield-check.svg"];

/// How tall the tip's words stand at the card's width, so the card can fit them.
fn tip_height(window: &mut Window, head: &str, body: &str) -> f32 {
    let width = px(TIP_W - 2. - 2. * TIP_PAD);
    let lines = |text: &str, size: f32, weight: FontWeight| {
        let font = gpui::Font { family: "Inter".into(), weight, ..gpui::font("Inter") };
        let run = gpui::TextRun { len: text.len(), font, color: c(TEXT), background_color: None, underline: None, strikethrough: None };
        window
            .text_system()
            .shape_text(SharedString::from(text.to_string()), px(size), &[run], Some(width), None)
            .map(|ls| ls.iter().map(|l| l.wrap_boundaries().len() + 1).sum::<usize>())
            .unwrap_or(1) as f32
    };
    36. + 12. + lines(head, 14., FontWeight::SEMIBOLD) * 19. + 6. + lines(body, 12., FontWeight::NORMAL) * 18.
}

pub fn working(this: &mut Setup, window: &mut Window, cx: &mut Context<Setup>) -> impl IntoElement {
    let s = this.s();
    let Some(work) = this.work.as_ref() else { return div().into_any_element() };
    let kind = work.kind;
    let heading = match kind {
        Kind::Install => s.installing,
        Kind::Update => s.updating,
        Kind::Repair => s.repairing,
        Kind::Uninstall => s.removing,
    };
    let shown = this.survey.shown_size;
    let mb = |n: u64, total: u64| {
        let n = shown.map_or(n, |s| if total == 0 { 0 } else { (n as f64 / total as f64 * s as f64) as u64 });
        (n / (1024 * 1024)).to_string()
    };
    let (n, total) = work.copied;
    let size_line = if total > 0 && !matches!(kind, Kind::Uninstall) { this.num(fill(s.of_size, &[&mb(n, total), &mb(total, total)])) } else { String::new() };
    let spin = std::time::Instant::now().duration_since(this.entered).as_secs_f32() / 0.8 * std::f32::consts::TAU;
    let steps = work.steps.iter().enumerate().map(|(i, step)| {
        let done = work.finished || i < work.at;
        let active = !done && i == work.at;
        let mark = if done {
            icon("check.svg", 18., c(ACCENT)).into_any_element()
        } else if active {
            div()
                .size(px(16.))
                .relative()
                .child(icon("spin-ring.svg", 16., c(0x2a2a2a)).absolute())
                .child(icon("spin-arc.svg", 16., c(ACCENT)).absolute().with_transformation(gpui::Transformation::rotate(radians(spin))))
                .into_any_element()
        } else {
            div().size(px(6.)).rounded_full().bg(c(0x3a3a3a)).into_any_element()
        };
        div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(12.))
            .py(px(7.))
            .text_size(px(13.))
            .text_color(c(if done { 0xc8c8c8 } else if active { TEXT } else { 0x5f5f5f }))
            .child(div().size(px(20.)).flex_none().flex().items_center().justify_center().child(mark))
            .child(div().min_w_0().child(step_label(s, *step)))
    }).collect::<Vec<_>>();
    let verified = work.steps.contains(&Step::Verify);
    let pct = this.progress.now();
    let bar = div()
        .mt_auto()
        .mb(px(6.))
        .h(px(6.))
        .rounded(px(3.))
        .bg(c(LINE_SOFT))
        .child(div().h_full().w(gpui::relative(pct)).rounded(px(3.)).bg(c(ACCENT)).shadow(vec![gpui::BoxShadow {
            color: ca(ACCENT, 0.6 * GLOW),
            offset: gpui::point(px(0.), px(0.)),
            blur_radius: px(14.),
            spread_radius: px(0.),
            inset: false,
        }]));
    let left = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(title(heading, 26.).mb(px(4.)))
        .child(line(size_line, 13., DIM).mb(px(18.)).h(px(20.)))
        .children(steps)
        .child(bar);
    let tips = if matches!(kind, Kind::Install | Kind::Update) {
        let (head, body) = s.tips[this.tip];
        let h = tip_height(window, head, body);
        if this.tip_h.target() == 0. {
            this.tip_h = Tween::at(h);
        } else {
            this.tip_h.go(h, Duration::from_millis(500));
        }
        Some(tip_card(this, cx))
    } else {
        None
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().flex_1().min_h_0().pt(px(18.)).px(px(PAD_L)).flex().gap(px(36.)).child(left).children(tips))
        .child(
            div()
                .flex_none()
                .pt(px(14.))
                .px(px(PAD_L))
                .pb(px(22.))
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(px(11.))
                .text_color(c(0x7a7a7a))
                .when(verified, |d| d.child(icon("shield-check.svg", 13., c(ACCENT))).child(s.verified))
                .child(spacer())
                .child(format!("{}%", (pct * 100.).floor() as u32)),
        )
        .into_any_element()
}

fn tip_card(this: &Setup, cx: &mut Context<Setup>) -> impl IntoElement {
    let s = this.s();
    let slide = TIP_W - 2.;
    let x = this.tip_x.now() * slide;
    let arrow = |id: &'static str, path: &'static str| {
        div()
            .id(id)
            .size(px(26.))
            .rounded(px(7.))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|st| st.bg(c(HOVER)))
            .child(icon(path, 14., c(DIM)))
    };
    let current = this.tip;
    div()
        .w(px(TIP_W))
        .flex_none()
        .h(px(270.))
        .flex()
        .flex_col()
        .justify_end()
        .child(
            card()
                .id("tips")
                .pt(px(TIP_PAD))
                .pb(px(14.))
                .overflow_hidden()
                .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                    this.tip_held = *hovered;
                    cx.notify();
                }))
                .child(div().px(px(TIP_PAD)).text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(c(DIM)).child(s.tip_kicker))
                .child(
                    div().mt(px(12.)).h(px(this.tip_h.now())).overflow_hidden().relative().child(
                        div().absolute().top(px(0.)).left(px(-x)).flex().items_start().children(s.tips.iter().enumerate().map(|(i, (head, body))| {
                            div()
                                .w(px(slide))
                                .flex_none()
                                .px(px(TIP_PAD))
                                .child(badge(TIP_ICONS[i], 36., 18., c(0x151515), c(ACCENT)).mb(px(12.)))
                                .child(div().text_size(px(14.)).line_height(px(19.)).font_weight(FontWeight::SEMIBOLD).mb(px(6.)).child(*head))
                                .child(div().text_size(px(12.)).line_height(px(18.)).text_color(c(0x9a9a9a)).child(*body))
                        })),
                    ),
                )
                .child(
                    div()
                        .pt(px(6.))
                        .px(px(10.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(arrow("tip-prev", "chevron-left.svg").on_click(cx.listener(move |this, _, _, cx| {
                            let n = this.s().tips.len();
                            this.pick_tip(current + n - 1, cx)
                        })))
                        .child(div().flex().items_center().gap(px(6.)).children((0..s.tips.len()).map(|i| {
                            let on = i == current;
                            div()
                                .id(("tip-dot", i))
                                .h(px(6.))
                                .w(px(if on { 18. } else { 6. }))
                                .rounded(px(3.))
                                .bg(if on { c(ACCENT) } else { c(0x333333) })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| this.pick_tip(i, cx)))
                        })))
                        .child(arrow("tip-next", "chevron-right.svg").on_click(cx.listener(move |this, _, _, cx| this.pick_tip(current + 1, cx)))),
                ),
        )
}

pub fn done(this: &Setup, cx: &mut Context<Setup>) -> impl IntoElement {
    let s = this.s();
    let kind = this.work.as_ref().map_or(Kind::Install, |w| w.kind);
    let (head, sub) = match kind {
        Kind::Install => (s.done, s.done_sub),
        Kind::Update => (s.updated, s.done_sub),
        Kind::Repair => (s.repaired, s.done_sub),
        Kind::Uninstall => (s.removed, if this.wipe { s.removed_wipe } else { s.removed_keep }),
    };
    let pop = {
        let t = (this.entered.elapsed().as_secs_f32() / 0.5).min(1.);
        // Overshoots a little, then settles: the mock's pop.
        if t < 0.7 { 0.6 + 0.48 * (t / 0.7) } else { 1.08 - 0.08 * ((t - 0.7) / 0.3) }
    };
    let mark = 76. * pop;
    let left = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(
            div()
                .size(px(76.))
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .child(div().absolute().left(px(38.)).top(px(38.)).child(glow(170., 0.35)))
                .child(gpui::img("vector-check.svg").size(px(mark))),
        )
        .child(title(head, 30.).mt(px(22.)).mb(px(6.)))
        .child(line(sub, 13., DIM));
    let first_minute = (kind == Kind::Install).then(|| {
        let item = |n: &'static str, text: &'static str| {
            div()
                .w_full()
                .flex()
                .gap(px(10.))
                .child(
                    div()
                        .size(px(20.))
                        .flex_none()
                        .rounded(px(6.))
                        .bg(c(LINE_SOFT))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(11.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(ACCENT))
                        .child(n),
                )
                .child(div().flex_1().min_w_0().text_size(px(12.)).line_height(px(17.)).text_color(c(0xb8b8b8)).child(text))
        };
        card()
            .w(px(270.))
            .flex_none()
            .p(px(18.))
            .child(div().mb(px(12.)).text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(c(DIM)).child(s.first_steps))
            .child(div().flex().flex_col().gap(px(12.)).child(item("1", s.s1)).child(item("2", s.s2)).child(item("3", s.s3)))
    });
    let leaving = kind == Kind::Uninstall;
    let launch_on = this.launch.target() > 0.5;
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(div().flex_1().min_h_0().px(px(PAD_L)).flex().items_center().gap(px(40.)).child(left).children(first_minute))
        .child(
            footer()
                .when(!leaving, |d| {
                    d.child(
                        div()
                            .id("launch")
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .py(px(8.))
                            .text_size(px(13.))
                            .text_color(c(MUTED))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                Setup::flip(&mut this.launch);
                                cx.notify();
                            }))
                            .child(switch(this.launch.now()))
                            .child(s.launch),
                    )
                })
                .child(spacer())
                .child(primary("finish", if leaving { s.close } else if launch_on { s.open } else { s.finish }, ACCENT, true).on_click(cx.listener(|this, _, window, cx| this.finish(window, cx)))),
        )
}

pub fn failed(this: &Setup, failure: &Failure, cx: &mut Context<Setup>) -> impl IntoElement {
    let s = this.s();
    let tampered = matches!(failure, Failure::Tampered);
    let removing = this.work.as_ref().is_some_and(|w| w.kind == Kind::Uninstall);
    let detail = match failure {
        Failure::Other(why) => why.clone(),
        Failure::Tampered => String::new(),
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_1()
                .px(px(PAD_L))
                .flex()
                .flex_col()
                .justify_center()
                .child(badge("warning.svg", 56., 26., c(0x1c1010), c(DANGER)).rounded(px(15.)).mb(px(20.)))
                .child(title(if tampered { s.tampered } else { s.failed }, 26.).mb(px(6.)))
                // An uninstall stopped part way has already removed some of Vector: "nothing was lost" would mislead.
                .when(tampered || !removing, |d| d.child(line(if tampered { s.tampered_sub } else { s.failed_sub }, 13., DIM).max_w(px(520.))))
                .when(!detail.is_empty(), |d| d.child(div().mt(px(14.)).max_w(px(560.)).text_size(px(11.)).text_color(c(FAINT)).child(detail))),
        )
        .child(
            footer()
                .child(spacer())
                .child(ghost("close", s.close).on_click(cx.listener(|_, _, _, cx| cx.quit())))
                .when(tampered, |d| {
                    d.child(primary("site", s.download, ACCENT, true).on_click(cx.listener(|_, _, _, cx| {
                        cx.open_url("https://vectorapp.io");
                        cx.quit();
                    })))
                })
                .when(!tampered, |d| {
                    d.child(primary("retry", s.retry, ACCENT, true).on_click(cx.listener(|this, _, window, cx| {
                        if let (Some(job), Some(kind)) = (this.last_job.clone(), this.work.as_ref().map(|w| w.kind)) {
                            this.start(kind, job, window, cx);
                        }
                    })))
                }),
        )
}

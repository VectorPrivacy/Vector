//! The summoned hub: your profile in the middle, the tabs beside it, the open tab's panel below.

use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::Focusable;
use gpui::{AnyElement, App, ClickEvent, Context, FontWeight, Hsla, MouseButton, SharedString, Window, div, px, svg};

use super::layout::{self, Widget};
use super::posts::View;
use crate::data::Row;
use super::{Act, OnAct, Overlay, PHONE_GROUND, ReplayAct, Tab, Tier, ease, glass, keycap, phase};
use crate::t;
use crate::theme::*;

pub(crate) const QUICK: [&str; 8] = ["👍", "❤️", "😂", "😮", "😢", "🔥", "🎉", "👀"];

fn icon(path: &'static str, size: f32, color: Hsla) -> gpui::Svg {
    svg().path(path).size(px(size)).flex_shrink_0().text_color(color)
}

fn click(on: &OnAct, act: Act) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| {
        cx.stop_propagation();
        on(act.clone(), w, cx)
    }
}

/// A small switch, as Settings draws them.
pub(crate) fn switch(id: impl Into<SharedString>, on_: bool, act: Act, on: &OnAct) -> gpui::Stateful<gpui::Div> {
    let knob = div().size(px(16.)).rounded_full().bg(if on_ { c(0x000000) } else { white_a(0.85) });
    div()
        .id(id.into())
        .w(px(36.))
        .h(px(22.))
        .flex_shrink_0()
        .rounded_full()
        .p(px(3.))
        .flex()
        .when(on_, |d| d.justify_end().bg(c(ACCENT)))
        .when(!on_, |d| d.bg(white_a(0.16)))
        .cursor_pointer()
        .on_click(click(on, act))
        .child(knob)
}

/// A segmented choice: the picked one lit.
/// `fill` spreads the segments across the row, as a narrow panel needs.
fn segments(id: &'static str, items: Vec<(SharedString, bool, Act)>, fill: bool, on: &OnAct) -> AnyElement {
    div()
        .id(id)
        .when(fill, |d| d.w_full())
        .flex()
        .p(px(3.))
        .gap(px(2.))
        .rounded(px(10.))
        .bg(ca(0, 0, 0, 0.35))
        .border_1()
        .border_color(white_a(0.06))
        .children(items.into_iter().enumerate().map(|(i, (text, sel, act))| {
            let locked = matches!(act, Act::Lock(true));
            div()
                .id(i)
                .h(px(28.))
                .px(px(if fill { 4. } else { 10. }))
                .when(fill, |d| d.flex_1().justify_center())
                .flex()
                .items_center()
                .whitespace_nowrap()
                .rounded(px(8.))
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .when(sel, |d| d.bg(white_a(0.12)).text_color(c(0xffffff)))
                .when(!sel, |d| d.text_color(white_a(0.55)).hover(|d| d.text_color(white_a(0.85))))
                .on_click(click(on, act))
                .gap(px(5.))
                .child(text)
                .when(locked, |d| d.child(icon("icons/lock.svg", 11., white_a(0.5))))
        }))
        .into_any_element()
}

/// A rounded button in the panel's gray.
fn pill(id: impl Into<SharedString>, glyph: Option<&'static str>, text: Option<SharedString>, on: &OnAct, act: Act) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .h(px(34.))
        .px(px(if text.is_some() { 12. } else { 9. }))
        .flex()
        .items_center()
        .gap(px(7.))
        .rounded(px(12.))
        .bg(white_a(0.05))
        .border_1()
        .border_color(white_a(0.06))
        .text_size(px(13.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(white_a(0.82))
        .cursor_pointer()
        .occlude()
        .hover(|d| d.bg(white_a(0.09)).text_color(c(0xffffff)))
        .on_click(click(on, act))
        .children(glyph.map(|g| icon(g, 15., white_a(0.82))))
        .children(text)
}

/// The hub panel's width, in the tiers wide enough for it.
const PANEL_W: f32 = 880.;
/// The Voice tab's height while watching someone's picture.
const WATCH_H: f32 = 760.;

/// The phone rail's sizes, tightened on a short screen so nothing on it is squeezed.
struct PhoneRail {
    me: f32,
    item: f32,
    quit: f32,
    gap: f32,
}

impl PhoneRail {
    fn fit(h: f32, tabs: usize, quits: bool) -> Self {
        let roomy = Self { me: 48., item: 48., quit: 52., gap: 8. };
        if roomy.height(tabs, quits) <= h - 20. {
            return roomy;
        }
        Self { me: 40., item: 40., quit: 40., gap: 4. }
    }

    /// Ring, tabs and Quit with the gaps around them, inside the rail's border.
    fn height(&self, tabs: usize, quits: bool) -> f32 {
        // Quit sits after a spacer, which takes a gap of its own.
        let quit = if quits { self.quit + 2. * self.gap } else { 0. };
        self.me + 12. + tabs as f32 * (self.item + self.gap) + quit + 2. * self.gap + 2.
    }
}

impl Overlay {
    pub(super) fn hub(&mut self, tier: Tier, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return div().into_any_element() };
        let customs = app.read(cx).overlay_customs(cx);
        for input in [self.composer.clone(), self.status_input.clone()] {
            let customs = customs.clone();
            input.update(cx, |i, cx| i.set_customs(customs, cx));
        }
        let area = super::area(window);
        let (w, h) = (f32::from(area.width), f32::from(area.height));
        let e = self.since_open();
        let fade = self.closing().map_or(1., |k| 1. - ease(k, 0.4, 0., 1., 1.));
        let veil_a = phase(e, 0., 0.24) * fade;
        let veil = div()
            .id("overlay-veil")
            .absolute()
            .inset_0()
            .bg(veil_color(self.backdrop().veil() * veil_a))
            .on_mouse_down(MouseButton::Left, {
                let on = on.clone();
                move |_, w, cx| on(Act::Close, w, cx)
            });

        let quits = self.phone();
        let rail = PhoneRail::fit(h, self.tabs_shown(), quits);
        let me_size = match tier {
            Tier::Full => 92.,
            Tier::Compact => 64.,
            Tier::Mini => 48.,
            Tier::Phone => rail.me,
        };
        let (me_el, ring, manual, my_name) = app.read(cx).overlay_me(me_size);
        let avatar_v = ease(phase(e, 0., 0.5), 0.2, 1.5, 0.3, 1.);
        let me = self.me(me_el, ring, tier, me_size, avatar_v, on);
        let tabs = self.tabs(tier, rail.item, e, on, window, cx);

        self.watching = app.read(cx).overlay_watching();
        let panel_v = ease(phase(e, 0.09, 0.42), 0.2, 1., 0.3, 1.);
        let body = self.body(tier, on, window, cx);
        let footer_a = phase(e, 0.16, 0.3);

        let nav: AnyElement = match tier {
            Tier::Full | Tier::Compact => {
                let mut left = tabs;
                let right = left.split_off(2.min(left.len()));
                div()
                    .absolute()
                    .top(px(if tier == Tier::Full { 34. } else { 18. }))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .items_center()
                    .gap(px(if tier == Tier::Full { 14. } else { 10. }))
                    .children(left.into_iter().map(|(el, _)| el))
                    .child(div().mx(px(if tier == Tier::Full { 10. } else { 6. })).child(me))
                    .children(right.into_iter().map(|(el, _)| el))
                    .into_any_element()
            }
            Tier::Mini => div()
                .absolute()
                .top(px(12.))
                .left_0()
                .right_0()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .child(me)
                .child(glass(div(), 14.).flex().p(px(3.)).gap(px(2.)).children(tabs.into_iter().map(|(el, _)| el)))
                .into_any_element(),
            Tier::Phone => glass(div(), 20.)
                .absolute()
                .top(px(10.))
                .bottom(px(10.))
                .left(px(10.))
                .w(px(68.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(rail.gap))
                .py(px(rail.gap))
                .child(me)
                .children(tabs.into_iter().map(|(el, _)| el))
                .when(quits, |d| {
                    d.child(div().flex_1()).child(
                        div()
                            .id("overlay-quit")
                            .debug_selector(|| "overlay-quit".into())
                            .w(px(52.))
                            .h(px(rail.quit))
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(3.))
                            .rounded(px(14.))
                            .bg(white_a(0.06))
                            .text_size(px(10.5))
                            .text_color(white_a(0.85))
                            .occlude()
                            .on_click(click(on, Act::Quit))
                            .child(icon("icons/x.svg", 16., white_a(0.85)))
                            .child(t::overlay_quit()),
                    )
                })
                .into_any_element(),
        };

        let (top, pw, ph, left) = self.panel_box(tier, w, h);
        let panel = glass(div(), if tier == Tier::Full { 28. } else { 20. })
            .id("overlay-panel")
            .debug_selector(|| "overlay-panel".into())
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(body);
        let shown = phase(e, 0.09, 0.2);
        let panel = gpui::zoom(panel).origin(0.5, 0.).shift(0., -18. * (1. - panel_v)).scale(0.97 + 0.03 * panel_v).opacity(shown);
        let panel = div().absolute().top(px(top)).left(px(left)).w(px(pw)).h(px(ph.max(120.))).child(panel);

        let status = pop(&mut self.status_seen, self.status_open, window).map(|(k, open)| {
            let v = if open { ease(k, 0.2, 1.3, 0.4, 1.) } else { 1. - ease(k, 0.4, 0., 1., 1.) };
            let el = gpui::zoom(self.status_menu(tier, manual, my_name, on, cx)).origin(0.5, 0.).scale(0.92 + 0.08 * v).shift(0., -10. * (1. - v)).opacity(if open { (k * 2.5).min(1.) } else { v });
            gpui::pass_through(el, !open).into_any_element()
        });
        let lock = pop(&mut self.lock_seen, self.lock_open, window).map(|(k, open)| {
            let v = if open { ease(k, 0.2, 1.2, 0.4, 1.) } else { 1. - ease(k, 0.4, 0., 1., 1.) };
            let el = gpui::zoom(self.lock_card(w, on, window, cx)).scale(0.95 + 0.05 * v).opacity(if open { (k * 2.5).min(1.) } else { v });
            gpui::pass_through(el, !open).into_any_element()
        });
        let footer = (tier != Tier::Phone).then(|| self.footer(tier, on).opacity(footer_a));
        let flash = self.flash(window);
        let notice = self.notice(tier, on, window, cx);

        let hub = div()
            .id("overlay-hub")
            .absolute()
            .inset_0()
            .child(veil)
            .child(panel)
            .child(nav)
            .children(footer)
            .children(notice)
            .children(status)
            .children(lock)
            .children(self.staged_editor())
            .children(flash);
        match self.closing() {
            Some(_) => gpui::zoom(hub).scale(0.985 + 0.015 * fade).opacity(fade).into_any_element(),
            None => hub.into_any_element(),
        }
    }

    /// The hub panel's top, width, height and left edge in a `w` by `h` game.
    fn panel_box(&self, tier: Tier, w: f32, h: f32) -> (f32, f32, f32, f32) {
        match tier {
            Tier::Full => {
                let (pw, ph) = self.full_panel(w, h);
                (158., pw, ph, (w - pw) / 2.)
            }
            Tier::Compact => {
                let pw = PANEL_W.min(w - 32.);
                (112., pw, (h - 112. - 52.).max(200.), (w - pw) / 2.)
            }
            // The foot's hints and Edit layout sit under the panel, never over it.
            Tier::Mini => {
                let foot = if self.phone() { 72. } else { 52. };
                (128., w - 16., (h - 128. - foot).max(160.), 8.)
            }
            Tier::Phone => (10., w - 98., h - 20., 88.),
        }
    }

    /// The Full hub's panel. Chats grows with a big or fullscreen game, filling the height
    /// between the tabs and the foot and widening to a cap; Voice grows taller while there is a
    /// picture to watch; otherwise it keeps its base size.
    fn full_panel(&self, w: f32, h: f32) -> (f32, f32) {
        let grow = crate::kit::ease(format!("ov-panel-grow:{}", self.game.label).into(), if self.tab == Tab::Chats { 1. } else { 0. }, 0.3, crate::kit::bezier(0.33, 1., 0.68, 1.));
        let (bw, bh) = (PANEL_W, 440f32);
        let (gw, gh) = ((w * 0.7).clamp(bw, 1320.), (h - 158. - 74.).clamp(bh, 1100.));
        let watch = crate::kit::ease(format!("ov-panel-watch:{}", self.game.label).into(), if self.tab == Tab::Voice && self.watching { 1. } else { 0. }, 0.3, crate::kit::bezier(0.33, 1., 0.68, 1.));
        let tall = bh + (gh - bh) * grow + (gh.min(WATCH_H) - bh) * watch;
        ((bw + (gw - bw) * grow).min(w - 48.), tall.min(h - 158. - 58.))
    }

    /// The panel's width once a tab other than Chats has settled.
    fn rest_width(&self, tier: Tier, w: f32, h: f32) -> f32 {
        match tier {
            Tier::Full => PANEL_W.min(w - 48.),
            _ => self.panel_box(tier, w, h).1,
        }
    }

    /// The shutter: a white wash that fades as the screenshot is taken.
    fn flash(&mut self, window: &mut Window) -> Option<AnyElement> {
        let age = self.flash_at?.elapsed().as_secs_f32();
        if age >= 0.32 || crate::motion::reduced() {
            self.flash_at = None;
            return None;
        }
        window.request_animation_frame();
        let a = 0.3 * (1. - age / 0.32).powi(2);
        Some(div().absolute().inset_0().bg(ca(255, 255, 255, a)).into_any_element())
    }

    /// The newest capture result, over the hub's foot: the closed HUD's toasts are hidden while it is open.
    fn notice(&mut self, tier: Tier, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let toast = self.toasts.iter().find(|t| matches!(t.kind, super::ToastKind::Shot | super::ToastKind::Clip | super::ToastKind::Info | super::ToastKind::Saving))?.clone();
        let age = toast.at.elapsed().as_secs_f32();
        let left = toast.kind.lasts().as_secs_f32() - age;
        if left <= 0. {
            return None;
        }
        if age < 0.5 || left < 0.2 {
            window.request_animation_frame();
        } else {
            self.wake_in(Duration::from_secs_f32(left - 0.2), cx);
        }
        let v_in = ease((age / 0.5).min(1.), 0.2, 1., 0.3, 1.);
        let v_out = (left / 0.2).clamp(0., 1.);
        let card = self.toast_card(None, toast.title.clone(), toast.body.clone(), None, toast.kind, v_out, 0., None, cx);
        let (key, file) = (toast.key, toast.file.clone());
        let on = on.clone();
        let trim = toast.file.clone().filter(|_| toast.kind == super::ToastKind::Clip && crate::clipedit::AVAILABLE).map(|clip| {
            let on = on.clone();
            div()
                .id(("overlay-notice-trim", key as usize))
                .occlude()
                .ml(px(8.))
                .px(px(14.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(12.))
                .bg(ca(20, 20, 22, 0.94 * v_out))
                .border_1()
                .border_color(white_a(0.1))
                .cursor_pointer()
                .hover(|d| d.border_color(white_a(0.25)))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(click(&on, Act::Trim(clip)))
                .child(icon("ui/scissors.svg", 14., c(TEXT)))
                .child(div().text_size(px(13.)).text_color(c(TEXT)).child(t::trim_action()))
                .opacity(v_out)
        });
        let bottom = if tier == Tier::Phone { 20. } else { 64. };
        Some(
            div()
                .absolute()
                .bottom(px(bottom))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(
                    gpui::zoom(
                        div()
                            .id(("overlay-notice", key as usize))
                            .occlude()
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |_, w, cx| {
                                if let Some(file) = file.clone() {
                                    on(Act::Reveal(file), w, cx);
                                }
                                on(Act::Dismiss(key), w, cx)
                            })
                            .child(card),
                    )
                    .shift(0., 24. * (1. - v_in))
                    .opacity(v_in.min(1.)),
                )
                .children(trim)
                .into_any_element(),
        )
    }

    /// Your avatar, ringed in your status: the quick status editor's door.
    fn me(&self, avatar: AnyElement, ring: Hsla, tier: Tier, size: f32, v: f32, on: &OnAct) -> AnyElement {
        let band = if tier == Tier::Full { 6. } else { 4. };
        let gap = if tier == Tier::Full { 3. } else { 2. };
        let outer = size + 2. * (band + gap);
        let inner = div().size(px(size + 2. * gap)).rounded_full().bg(c(0x0b0b0b)).flex().items_center().justify_center().child(avatar);
        let ring_el = div()
            .id("overlay-me")
            .size(px(outer))
            .flex_shrink_0()
            .debug_selector(|| "overlay-me".into())
            .rounded_full()
            .bg(ring)
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .shadow(vec![gpui::BoxShadow {
                color: ring.opacity(0.38),
                offset: gpui::point(px(0.), px(0.)),
                blur_radius: px(if tier == Tier::Full { 34. } else { 20. }),
                spread_radius: px(0.),
                inset: false,
            }])
            .occlude()
            .hover(|d| d.opacity(0.94))
            .on_click(click(on, Act::StatusMenu))
            .tooltip(crate::kit::tooltip(t::overlay_set_status()))
            .child(inner);
        gpui::zoom(ring_el).scale(0.3 + 0.7 * v).opacity(v.min(1.)).into_any_element()
    }

    fn tabs_shown(&self) -> usize {
        if self.game.multiplayer || (self.game.steam.is_some() && crate::steam::sid().is_some()) { 4 } else { 3 }
    }

    /// The tabs: tiles in Full, icon tiles in Compact, a strip in Mini, a rail on a phone.
    fn tabs(&mut self, tier: Tier, rail_item: f32, e: f32, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> Vec<(AnyElement, Tab)> {
        let app = super::app().and_then(|a| a.upgrade());
        let (unread, in_call) = app.map_or((false, false), |a| {
            let a = a.read(cx);
            (a.overlay_unread(), a.overlay_roster().is_some())
        });
        let mut tabs = vec![Tab::Voice, Tab::Chats];
        if self.tabs_shown() == 4 {
            tabs.push(Tab::Invite);
        }
        tabs.push(Tab::Capture);
        // The selection line: grows out of its middle once the tile has landed, and on a switch
        // the old one shrinks away as the new one grows in.
        let switched = match self.tab_from {
            Some((from, at)) if !crate::motion::reduced() => {
                let s = at.elapsed().as_secs_f32();
                if s < 0.42 {
                    Some((from, s))
                } else {
                    self.tab_from = None;
                    None
                }
            }
            _ => None,
        };
        let grow = ease(phase(e, 0.24, 0.34), 0.3, 1.45, 0.5, 1.);
        // The small strips have no line to grow: their fill answers the tap on its own frame.
        let instant = matches!(tier, Tier::Mini | Tier::Phone);
        if !instant && (switched.is_some() || (grow < 1. && self.closing().is_none())) {
            window.request_animation_frame();
        }
        let level_of = |tab: Tab| -> f32 {
            match switched {
                _ if instant => (tab == self.tab) as u8 as f32,
                Some((from, s)) if from == tab => 1. - ease(phase(s, 0., 0.18), 0.4, 0., 1., 1.),
                Some((_, s)) if tab == self.tab => ease(phase(s, 0.08, 0.34), 0.3, 1.45, 0.5, 1.) * grow,
                _ if tab == self.tab => grow,
                _ => 0.,
            }
        };
        tabs.into_iter()
            .enumerate()
            .map(|(i, tab)| {
                let sel = self.tab == tab;
                let level = level_of(tab);
                let lit_k = level.clamp(0., 1.);
                let lit = match tab {
                    Tab::Chats => unread,
                    Tab::Voice => in_call,
                    _ => false,
                };
                let fg = if sel { c(0xffffff) } else { c(0xcfcfcf) };
                let line = |bottom: f32, mid: f32, full: f32, glow: bool| {
                    let w = (full * level).max(0.);
                    div()
                        .absolute()
                        .bottom(px(bottom))
                        .left(px(mid - w / 2.))
                        .w(px(w))
                        .h(px(3.))
                        .rounded_full()
                        .bg(c(ACCENT))
                        .opacity((level * 2.5).min(1.))
                        .when(glow, |d| d.shadow(vec![gpui::BoxShadow { color: ta(ACCENT, 0.6 * lit_k), offset: gpui::point(px(0.), px(0.)), blur_radius: px(10.), spread_radius: px(0.), inset: false }]))
                };
                let el: AnyElement = match tier {
                    Tier::Full => {
                        let bar = line(9., 59., 28., true);
                        glass(div(), 20.)
                            .id(SharedString::from(format!("overlay-tab-{i}")))
                            .relative()
                            .w(px(118.))
                            .h(px(84.))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(7.))
                            .cursor_pointer()
                            .when(lit_k > 0., |d| d.border_color(white_a(0.085 + 0.075 * lit_k)))
                            .hover(|d| d.border_color(white_a(0.14)))
                            .occlude()
                            .on_click(click(on, Act::Tab(tab)))
                            .child(icon(tab.icon(), 24., fg))
                            .child(div().text_size(px(13.)).font_weight(FontWeight::MEDIUM).text_color(fg).child(tab.label()))
                            .when(level > 0., |d| d.child(bar))
                            .when(lit && !sel, |d| d.child(div().absolute().top(px(12.)).right(px(14.)).size(px(8.)).rounded_full().bg(c(ACCENT))))
                            .into_any_element()
                    }
                    Tier::Compact => glass(div(), 16.)
                        .id(SharedString::from(format!("overlay-tab-{i}")))
                        .relative()
                        .size(px(56.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .when(lit_k > 0., |d| d.border_color(white_a(0.085 + 0.095 * lit_k)))
                        .occlude()
                        .on_click(click(on, Act::Tab(tab)))
                        .tooltip(crate::kit::tooltip(tab.label()))
                        .child(icon(tab.icon(), 22., fg))
                        .when(level > 0., |d| d.child(line(6., 28., 16., false)))
                        .when(lit && !sel, |d| d.child(div().absolute().top(px(8.)).right(px(8.)).size(px(7.)).rounded_full().bg(c(ACCENT))))
                        .into_any_element(),
                    Tier::Mini | Tier::Phone => {
                        let (bw, bh) = if tier == Tier::Phone { (48., rail_item) } else { (46., 36.) };
                        div()
                            .id(SharedString::from(format!("overlay-tab-{i}")))
                            .relative()
                            .w(px(bw))
                            .h(px(bh))
                            .flex_shrink_0()
                            .rounded(px(11.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .when(lit_k > 0., |d| d.bg(white_a(0.12 * lit_k)))
                            .when(!sel, |d| d.hover(|d| d.bg(white_a(0.06))).active(|d| d.bg(white_a(0.12))))
                            .occlude()
                            .on_click(click(on, Act::Tab(tab)))
                            .aria_label(tab.label())
                            .child(icon(tab.icon(), 19., fg))
                            .when(lit && !sel, |d| d.child(div().absolute().top(px(6.)).right(px(8.)).size(px(6.)).rounded_full().bg(c(ACCENT))))
                            .into_any_element()
                    }
                };
                // Tiles spring out from your avatar, nearest first.
                let near = if i < 2 { 1 - i as i32 } else { i as i32 - 2 };
                let v = ease(phase(e, 0.04 * near as f32, 0.46), 0.2, 1.35, 0.3, 1.);
                let dir = if i < 2 { 1. } else { -1. };
                let el = match tier {
                    Tier::Full | Tier::Compact => gpui::zoom(el).shift(dir * 46. * (1. - v), 0.).scale(0.5 + 0.5 * v).opacity((v * 2.).min(1.)).into_any_element(),
                    _ => gpui::zoom(el).opacity(phase(e, 0.03 * i as f32, 0.2)).into_any_element(),
                };
                (el, tab)
            })
            .collect()
    }

    /// The open tab: its title row and contents.
    fn body(&mut self, tier: Tier, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return div().into_any_element() };
        let pad = if tier == Tier::Full { 22. } else { 14. };
        let content = match self.tab {
            Tab::Voice => {
                let pin = self.pin_button(Widget::Roster, on);
                let content = app.read(cx).overlay_voice(self, tier, on, f32::from(super::area(window).height));
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .p(px(pad))
                    .child(self.title(Tab::Voice.label(), None, vec![pin]))
                    .child(content)
                    .into_any_element()
            }
            Tab::Chats => self.chats(tier, on, window, cx),
            Tab::Invite => self.invite(tier, on, cx),
            Tab::Capture => self.capture(tier, on, window, cx),
        };
        if self.tab == Tab::Chats {
            return content;
        }
        // Held at its resting width while the panel closes in from Chats, so nothing re-wraps.
        let (w, h) = (f32::from(self.area.width), f32::from(self.area.height));
        div().w(px(self.rest_width(tier, w, h) - 2.)).h_full().flex_shrink_0().self_center().child(content).into_any_element()
    }

    fn title(&self, title: SharedString, sub: Option<SharedString>, right: Vec<AnyElement>) -> AnyElement {
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .flex_shrink_0()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_baseline()
                    .gap(px(10.))
                    .child(div().text_size(px(19.)).font_family(RUBIK).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(title))
                    .children(sub.map(|s| div().truncate().text_size(px(13.)).text_color(c(0xa0a0a0)).child(s))),
            )
            .children(right)
            .into_any_element()
    }

    /// Pin: keeps a panel over the game once the overlay closes. Full Premium; the lock explains.
    fn pin_button(&self, w: Widget, on: &OnAct) -> AnyElement {
        // A phone's overlay closes onto the game alone: nothing stays over it to pin.
        if self.phone() {
            return div().into_any_element();
        }
        let premium = layout::premium();
        let pinned = self.layout().pinned(w, self.chat.as_deref(), premium);
        pill(
            SharedString::from(format!("overlay-pin-{w:?}")),
            Some(if premium { "icons/pin.svg" } else { "icons/lock.svg" }),
            Some(if pinned { t::overlay_pinned() } else { t::overlay_pin() }),
            on,
            Act::Pin(w),
        )
        .when(pinned, |d| d.bg(white_a(0.12)).text_color(c(0xffffff)))
        .tooltip(crate::kit::tooltip(t::overlay_pin_tip()))
        .into_any_element()
    }

    fn chats(&mut self, tier: Tier, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return div().into_any_element() };
        // The open chat follows the rail's space unless one is picked in it.
        let chat = self.chat.clone();
        if let Some(chat) = &chat {
            let chat = chat.clone();
            app.update(cx, |a, cx| a.overlay_load(chat, cx));
        }
        let folded = tier != Tier::Full;
        if self.sharing.is_some() {
            return self.share_mode(chat.as_deref(), folded, on, window, cx);
        }
        let conversation = self.conversation(chat.as_deref(), tier, on, window, cx);
        let a = app.read(cx);
        let row = div().flex_1().min_h_0().flex();
        let row = if folded {
            row.child(conversation)
        } else {
            let com_name: SharedString = if self.space.is_empty() {
                t::overlay_direct_messages()
            } else {
                a.store_ref().community(&self.space).map(|c| SharedString::from(c.name.clone())).unwrap_or_default()
            };
            let (spaces, folding) = crate::kit::scoped_easing(|| a.overlay_spaces(&self.space, 54., 8., on));
            if folding {
                window.request_animation_frame();
            }
            row.child(div().w(px(54.)).flex_shrink_0().pt(px(14.)).pb(px(10.)).flex().flex_col().child(spaces))
                .child(
                    div()
                        .w(px(if tier == Tier::Full { (214. + (self.full_panel(f32::from(self.area.width), f32::from(self.area.height)).0 - PANEL_W) * 0.25).min(300.) } else { 214. }))
                        .flex_shrink_0()
                        .flex()
                        .flex_col()
                        .border_r_1()
                        .border_color(white_a(0.06))
                        .child(div().h(px(50.)).px(px(14.)).flex().items_center().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(div().truncate().child(com_name)))
                        .child(a.overlay_chat_list(&self.space, chat.as_deref(), on)),
                )
                .child(conversation)
        };
        // Folded with nothing open, the picker is the panel; over a chat, the chat dims under it.
        let showing = folded && (self.picker || chat.is_none());
        let (dim, moving) = crate::kit::scoped_easing(|| ease_to(format!("ov-switcher-dim:{}", self.game.label), showing && chat.is_some(), 0.18));
        if moving {
            window.request_animation_frame();
        }
        let scrim = (dim > 0.).then(|| div().absolute().inset_0().rounded(px(14.)).bg(ca(0, 0, 0, 0.62 * dim)).id("overlay-switcher-scrim").occlude().on_click(click(on, Act::Picker(false))));
        let picker = showing.then(|| self.picker_sheet(on, window, cx));
        div().relative().size_full().flex().flex_col().child(row).children(scrim).children(picker).into_any_element()
    }

    /// Sharing a capture: the panel is the chat picker alone, the capture named on top. A click on
    /// a chat stages the file in its composer.
    fn share_mode(&self, chat: Option<&str>, folded: bool, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return div().into_any_element() };
        let name = self.sharing.as_ref().and_then(|f| f.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let a = app.read(cx);
        let (spaces, folding) = crate::kit::scoped_easing(|| a.overlay_spaces(&self.space, 55., 0., on));
        if folding {
            window.request_animation_frame();
        }
        let head = div()
            .flex_shrink_0()
            .h(px(if folded { 56. } else { 62. }))
            .px(px(14.))
            .flex()
            .items_center()
            .gap(px(12.))
            .border_b_1()
            .border_color(white_a(0.06))
            .child(div().size(px(34.)).flex_shrink_0().rounded(px(10.)).bg(ta(ACCENT, 0.14)).flex().items_center().justify_center().child(icon("icons/share.svg", 17., c(ACCENT))))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().truncate().text_size(px(14.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(t::overlay_share_pick()))
                    .child(div().truncate().text_size(px(12.5)).text_color(white_a(0.5)).child(name)),
            )
            .child(
                div()
                    .id("overlay-share-cancel")
                    .h(px(30.))
                    .px(px(12.))
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .rounded(px(9.))
                    .bg(white_a(0.08))
                    .hover(|d| d.bg(white_a(0.14)))
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(TEXT))
                    .cursor_pointer()
                    .on_click(click(on, Act::Share(None)))
                    .child(t::dialog_cancel()),
            );
        let list = div().flex_1().min_w_0().flex().flex_col().pt(px(8.)).child(a.overlay_chat_list(&self.space, chat, on));
        div()
            .id("overlay-share-mode")
            .size_full()
            .flex()
            .flex_col()
            .child(head)
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(div().w(px(56.)).flex_shrink_0().pt(px(12.)).flex().flex_col().border_r_1().border_color(white_a(0.06)).child(spaces))
                    .child(list),
            )
            .into_any_element()
    }

    /// The conversation: its header, the timeline's own rows, and the gray composer.
    fn conversation(&mut self, chat: Option<&str>, tier: Tier, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return div().into_any_element() };
        let Some(chat) = chat.map(str::to_string) else {
            return div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .text_color(white_a(0.5))
                .text_size(px(14.))
                .child(icon("icons/chats.svg", 32., white_a(0.3)))
                .child(t::overlay_pick_chat())
                .into_any_element();
        };
        let (glyph, name, sub, _) = app.read(cx).overlay_chat_head(&chat);
        self.show_posts(&chat, cx);
        self.follow_sent(&chat, window, cx);
        let slim = tier != Tier::Full;
        let mut view = self.view_of(&chat, cx);
        if let View::Post(post) = &view
            && app.read(cx).overlay_post_gone(&chat, post)
        {
            self.posts_back(window, cx);
            view = self.view_of(&chat, cx);
        }
        let post = match &view {
            View::Post(p) => Some(p.clone()),
            _ => None,
        };
        let timeline = matches!(view, View::Chat | View::Post(_));
        if let Some(post) = &post {
            self.unfold_sent(&chat, post, cx);
        }
        let built = if timeline { self.sync_chat_rows(&chat, post.as_deref(), slim, cx) } else { None };
        if let Some((rows, now, mut ctx)) = built {
            ctx.lit = self.rows_ctx.lit.clone();
            self.chat_rows = Rc::new(rows);
            self.rows_ctx = Rc::new(ctx);
            match self.chat_built {
                // History above, new messages below, a deletion between: only those rows change,
                // and the rows in view stay put.
                true => {
                    let old = &self.chat_ids;
                    let head = old.iter().zip(&now).take_while(|(a, b)| a == b).count();
                    let room = old.len().min(now.len()) - head;
                    let tail = old.iter().rev().zip(now.iter().rev()).take(room).take_while(|(a, b)| a == b).count();
                    self.chat_list.splice(head..old.len() - tail, now.len() - head - tail);
                }
                false => {
                    self.chat_built = true;
                    // A post reads from its top; a chat from its newest.
                    let from = if post.is_some() { gpui::ListAlignment::Top } else { gpui::ListAlignment::Bottom };
                    self.chat_list = gpui::ListState::new(now.len(), from, px(400.));
                    let (me, chat, paged) = (cx.entity().downgrade(), chat.clone(), post.is_none());
                    // Near the top, the next page of history loads in.
                    self.chat_list.set_scroll_handler(move |e, _, cx| {
                        if paged && e.visible_range.start < 4 && e.count > 0 {
                            let chat = chat.clone();
                            me.update(cx, |_, cx| {
                                if let Some(app) = super::app().and_then(|a| a.upgrade()) {
                                    app.update(cx, |a, cx| a.overlay_load_older(chat, cx));
                                }
                            })
                            .ok();
                        }
                        // What plays from a row now wholly out of view pauses; there is no floating player here.
                        let (me, chat, range) = (me.clone(), chat.clone(), e.visible_range.clone());
                        cx.defer(move |cx| {
                            let (Some(o), Some(app)) = (me.upgrade(), super::app().and_then(|a| a.upgrade())) else { return };
                            o.update(cx, |o, cx| {
                                o.note_seen(range.clone(), cx);
                                o.watch_seen(cx);
                            });
                            let playing = app.read(cx).overlay_playing(&chat);
                            if playing.is_empty() {
                                return;
                            }
                            let ids = &o.read(cx).chat_ids;
                            let shown = &ids[range.start.min(ids.len())..range.end.min(ids.len())];
                            let seen: Vec<(String, bool)> = playing.into_iter().map(|m| { let s = shown.contains(&m); (m, s) }).collect();
                            app.update(cx, |a, cx| seen.iter().for_each(|(m, s)| a.overlay_follow(&chat, m, *s, cx)));
                        });
                    });
                }
            }
            self.chat_ids = now;
        }
        if let Some(resume) = self.posts.land.take()
            && self.jump.is_none()
        {
            let (crate::forum::Resume::New(id) | crate::forum::Resume::Read(id)) = &resume;
            if let Some(ix) = self.chat_ids.iter().position(|i| i == id) {
                let height = self.chat_list.viewport_bounds().size.height;
                crate::forum::scroll_resume(&self.chat_list, &resume, ix, height, self.rows_ctx.root.is_some());
            }
        }
        if let Some(post) = &post {
            self.show_sent(&chat, post, cx);
        }
        if let Some((target, asked)) = self.jump.clone() {
            if let Some(ix) = self.chat_ids.iter().position(|i| *i == target) {
                self.jump = None;
                self.land(ix, target, cx);
            } else if asked.elapsed().as_secs_f32() > 8. {
                self.jump = None;
            }
        }
        // In view at its newest, under no switcher: read, as the main window reads an open chat.
        let in_view = self.open && self.tab == Tab::Chats && self.sharing.is_none() && !(tier != Tier::Full && self.picker);
        // A post is read as far as it has been seen; a chat once its newest is in view.
        if in_view && timeline && post.is_some() {
            self.watch_seen(cx);
        }
        let at_end = post.is_none() && self.chat_list.is_scrolled_to_end() != Some(false);
        if in_view && timeline && at_end && self.read_sent.as_ref() != self.chat_ids.last() {
            self.read_sent = self.chat_ids.last().cloned();
            app.update(cx, |a, cx| a.overlay_read(&chat, cx));
        }
        let folded = tier != Tier::Full;
        let head = div()
            .id("overlay-chat-head")
            .h(px(50.))
            .flex_shrink_0()
            .px(px(14.))
            .flex()
            .items_center()
            .gap(px(8.))
            .border_b_1()
            .border_color(white_a(0.06))
            .when(folded, |d| d.cursor_pointer().on_click(click(on, Act::Picker(!self.picker))))
            .children(glyph.map(|g| icon(g, 18., c(0x8a8a8a))))
            .when(glyph.is_none(), |d| d.child(app.read(cx).overlay_avatar(&chat, 24.)))
            .child(div().min_w_0().truncate().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(name))
            .when(!sub.is_empty() && folded, |d| d.child(div().truncate().text_size(px(13.)).text_color(c(0x8a8a8a)).child(SharedString::from(format!("· {sub}")))))
            .when(folded, |d| d.child(icon("icons/chevron-down.svg", 14., white_a(0.6))))
            .child(div().flex_1())
            .child(pill("overlay-open-in-vector", Some("icons/external.svg"), (tier == Tier::Full).then(t::overlay_open_in_vector), on, Act::OpenInVector))
            .child(self.pin_button(Widget::Chat, on));
        let me = cx.entity().downgrade();
        let row_on: crate::timeline::OnAct = {
            let me = me.clone();
            let chat = chat.clone();
            Rc::new(move |id: &str, act, w, cx| {
                let id = id.to_string();
                let chat = chat.clone();
                me.update(cx, |o, cx| o.row_act(chat, id, act, w, cx)).ok();
            })
        };
        let hovered = self.hovered.clone();
        let held = self.held;
        let touched = self.react_for.clone().filter(|_| self.react_touch);
        let replying = self.replying.clone();
        let jumped = self.jumped.as_ref().map(|(id, at)| (id.clone(), at.elapsed().as_secs_f32())).filter(|(_, t)| *t < 1.5);
        if jumped.is_some() {
            window.request_animation_frame();
        } else {
            self.jumped = None;
        }
        if app.read(cx).overlay_media().0.borrow_mut().audio.tick_over() {
            // The rows playing draw afresh; the rest replay.
            window.request_slide_frame();
        }
        // The reaction bar opens out of the row's own toolbar.
        let quick = self.react_for.clone().map(|id| {
            let k = if crate::motion::reduced() { 1. } else { self.react_at.map_or(1., |a| (a.elapsed().as_secs_f32() / 0.26).min(1.)) };
            if k < 1. {
                window.request_animation_frame();
            }
            (id, k)
        });
        let row_width = f32::from(self.chat_list.viewport_bounds().size.width);
        let width = row_width.max(260.);
        // A list not laid out yet has no width to keep a row's drawing at: draw plainly, then again.
        // A Forum's feed and New Post pane draw no list, so theirs never lays out.
        if row_width <= 0. && matches!(view, View::Chat | View::Post(_)) {
            window.request_animation_frame();
        }
        let scale = crate::scale::chat() as f32 / 100.;
        let (chat_rows, rows_ctx) = (self.chat_rows.clone(), self.rows_ctx.clone());
        let rows = gpui::list(self.chat_list.clone(), {
            let app = app.clone();
            let chat = chat.clone();
            let (rows_media, live) = app.read(cx).overlay_media();
            let ids: Rc<Vec<String>> = Rc::new(self.chat_ids.clone());
            move |ix, window, cx| {
                let (Some(row), Some(id)) = (chat_rows.get(ix), ids.get(ix)) else { return div().into_any_element() };
                let state = app.read(cx).overlay_row_state(&chat, row, &rows_ctx);
                // A scroll moves a row's last drawing; it is built again when what it shows changes.
                let lit = hovered.as_deref() == Some(id.as_str()) || replying.as_deref() == Some(id.as_str());
                let opening = quick.as_ref().filter(|(q, _)| q == id).map_or(0, |(_, k)| 1 + (k * 1000.) as u64);
                let landed = jumped.as_ref().filter(|(j, _)| j == id).map_or(0, |(_, t)| 1 + (t * 1000.) as u64);
                let key = state ^ (lit as u64) ^ (opening << 1) ^ (landed << 13) ^ (((hovered.as_deref() == Some(id.as_str())) as u64 * (1 + held as u64)) << 25);
                let (app, chat, row_on, hovered, replying, quick, jumped) = (app.clone(), chat.clone(), row_on.clone(), hovered.clone(), replying.clone(), quick.clone(), jumped.clone());
                let (media, me, chat_rows, rows_ctx) = (rows_media.clone(), me.clone(), chat_rows.clone(), rows_ctx.clone());
                let after_message = ix > 0 && matches!(chat_rows.get(ix - 1), Some(Row::Message { .. }));
                let keyed = SharedString::from(id.clone());
                let (touched, keyed_id) = (touched.clone(), id.clone());
                let row = move |_: &mut Window, cx: &mut App| {
                    let quick = quick.as_ref().map(|(id, k)| (id.as_str(), *k, QUICK.as_slice()));
                    let row = chat_rows
                        .get(ix)
                        .and_then(|row| app.read(cx).overlay_row(&chat, row, after_message, &rows_ctx, row_on.clone(), hovered.as_deref(), held || touched.as_ref() == Some(&keyed_id), replying.as_deref(), quick, jumped.as_ref().map(|(id, t)| (id.as_str(), *t)), scale, width))
                        .unwrap_or_else(|| div().into_any_element());
                    // The main window may not draw while the game covers it: what these rows ask for starts here.
                    crate::media::pump(&media, me.clone(), live, cx);
                    crate::ui::VectorApp::start_row_work(&media, &app.downgrade(), live, cx);
                    row
                };
                if row_width <= 0. {
                    let mut row = row;
                    return row(window, cx).into_any_element();
                }
                gpui::keyed_measured(keyed, key, px(row_width), row).into_any_element()
            }
        })
        .flex_1()
        .min_h_0();
        let forum_on = self.forum_on(cx);
        let lock = post.as_deref().and_then(|p| app.read(cx).overlay_comment_lock(&chat, p));
        let composer = match (&view, lock) {
            (View::Feed, _) => None,
            (_, Some(why)) => Some(div().flex_shrink_0().m(px(14.)).px(px(14.)).py(px(12.)).rounded(px(14.)).bg(white_a(0.05)).text_size(px(13.5)).text_color(white_a(0.55)).child(why).into_any_element()),
            _ => Some(self.composer_bar(&chat, on, window, cx)),
        };
        let body = match view {
            View::Feed => Some(self.feed(&chat, slim, window, cx)),
            View::Compose => Some(self.compose_pane(&chat, slim, cx)),
            View::Chat | View::Post(_) => Some(rows.into_any_element()),
        };
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(head)
            .children(post.as_deref().and_then(|p| app.read(cx).overlay_post_bar(&chat, p, slim, &forum_on)))
            .children(body)
            .children(composer)
            .children(self.remove_prompt(on, window))
            .children(self.poll_dialog(cx))
            .into_any_element()
    }

    /// The window's delete or hide question, over the conversation.
    fn remove_prompt(&self, on: &OnAct, window: &mut Window) -> Option<AnyElement> {
        use super::Removal;
        let (_, _, how, at) = self.removing.as_ref()?;
        let k = ease(phase(at.elapsed().as_secs_f32(), 0., 0.18), 0.2, 1., 0.3, 1.);
        if k < 1. {
            window.request_animation_frame();
        }
        let (title, text, go) = match *how {
            Removal::Hide => (t::msg_hide_title(), t::msg_hide_text(), t::msg_hide()),
            Removal::Delete { limited: true, attachments, .. } => (t::msg_delete_limited_title(), if attachments { t::msg_delete_limited_file() } else { t::msg_delete_limited_text() }, t::msg_delete()),
            Removal::Delete { .. } => (t::msg_delete_title(), t::msg_delete_text(), t::msg_delete()),
        };
        let button = |id: &'static str, label: SharedString, act: Act, danger: bool| {
            div()
                .id(id)
                .h(px(32.))
                .px(px(14.))
                .flex()
                .items_center()
                .rounded(px(9.))
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .when(danger, |d| d.bg(ta(DANGER, 0.9)).text_color(c(0xffffff)).hover(|d| d.bg(ta(DANGER, 1.))))
                .when(!danger, |d| d.bg(white_a(0.1)).text_color(c(TEXT)).hover(|d| d.bg(white_a(0.16))))
                .on_click(click(on, act))
                .child(label)
        };
        let card = super::glass(div(), 16.)
            .id("overlay-remove-card")
            .on_click(|_, _, cx| cx.stop_propagation())
            .w(px(340.))
            .max_w(gpui::relative(0.9))
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(title))
            .child(div().text_size(px(13.)).line_height(px(19.)).text_color(white_a(0.7)).child(crate::kit::rich(&text)))
            .child(div().pt(px(4.)).flex().justify_end().gap(px(8.)).child(button("overlay-remove-no", t::dialog_cancel(), Act::Remove(false), false)).child(button("overlay-remove-yes", go, Act::Remove(true), true)));
        Some(
            div()
                .id("overlay-remove")
                .absolute()
                .inset_0()
                .rounded(px(14.))
                .bg(ca(0, 0, 0, 0.5 * k))
                .occlude()
                .on_click(click(on, Act::Remove(false)))
                .flex()
                .items_center()
                .justify_center()
                .child(gpui::zoom(card).scale(0.94 + 0.06 * k).opacity(k))
                .into_any_element(),
        )
    }

    pub(super) fn row_act(&mut self, chat: String, id: String, act: crate::timeline::Act, window: &mut Window, cx: &mut Context<Self>) {
        use crate::timeline::Act as T;
        // The reactions a held bar opens into stay finger-sized.
        if matches!(act, T::React) {
            self.react_touch = self.held;
        }
        // A held bar has no pointer to leave it: using it or pressing elsewhere takes it off.
        if self.held && matches!(act, T::Reply | T::React | T::ReactWith(_) | T::Thread | T::Delete | T::PressAway) {
            self.held = false;
            self.hovered = None;
            cx.notify();
        }
        match act {
            T::PressAway => {}
            // An Android phone has no hover; a browser may be on either.
            T::Hover(_) if cfg!(target_os = "android") => {}
            T::Hover(false) if self.held => {}
            T::MessageMenu(_) | T::AttachmentMenu(..) | T::GifMenu(..) if self.phone() => {
                if let Some(app) = super::app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_row_act(&chat, id.clone(), T::Hover(true), window, cx));
                }
                self.hovered = Some(id);
                self.held = true;
                cx.notify();
            }
            T::Hover(on) => {
                let changed = if on { self.hovered.as_deref() != Some(id.as_str()) } else { self.hovered.as_deref() == Some(id.as_str()) };
                if on && changed && let Some(app) = super::app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_row_act(&chat, id.clone(), T::Hover(true), window, cx));
                }
                if changed {
                    self.hovered = on.then_some(id);
                    self.held = false;
                    cx.notify();
                }
            }
            // Asks first, as the window does; Shift skips the question.
            T::Delete => {
                let Some(how) = super::app().and_then(|a| a.upgrade()).and_then(|a| a.read(cx).overlay_removal(&chat, &id)) else { return };
                if window.modifiers().shift {
                    self.remove(chat, id, how, cx);
                } else {
                    self.removing = Some((chat, id, how, web_time::Instant::now()));
                }
                cx.notify();
            }
            T::Jump(target) => self.jump_to(chat, target, cx),
            T::Thread => self.open_post(id, window, cx),
            T::Branch(b) => self.on_branch(id, b, cx),
            T::Reply => {
                self.replying = Some(id);
                window.focus(&self.composer.focus_handle(cx), cx);
                cx.notify();
            }
            T::React => {
                self.react_for = if self.react_for.as_deref() == Some(id.as_str()) { None } else { Some(id) };
                self.react_at = Some(web_time::Instant::now());
                cx.notify();
            }
            // Pictures stay in the overlay: the viewer would open in the main window, behind the game.
            T::View(_) => {}
            T::Play(p) => {
                self.inline_here = Some(id.clone());
                if let Some(app) = super::app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_row_act(&chat, id, T::Play(p), window, cx));
                }
            }
            T::ReactWith(e) => {
                self.react_for = None;
                cx.notify();
                if let Some(app) = super::app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_row_act(&chat, id, T::ReactWith(e), window, cx));
                }
            }
            other => {
                if let Some(app) = super::app().and_then(|a| a.upgrade()) {
                    app.update(cx, |a, cx| a.overlay_row_act(&chat, id, other, window, cx));
                }
            }
        }
    }

    /// The main composer's reply bar, tucked into the top of the frame: it grows the frame open,
    /// and keeps the last reply while it folds away.
    fn reply_bar(&mut self, chat: &str, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> (Option<AnyElement>, f32) {
        if self.replying.is_some() {
            self.reply_last = self.replying.clone();
        }
        let replying = self.replying.is_some();
        let ((opened, shown), moving) = crate::kit::scoped_easing(|| {
            (
                crate::kit::ease(format!("ov-reply-bar:{}", self.game.label).into(), if replying { 1. } else { 0. }, 0.22, crate::kit::bezier(0.33, 1., 0.68, 1.)),
                crate::kit::ease(format!("ov-reply-bar-fade:{}", self.game.label).into(), if replying { 1. } else { 0. }, 0.18, crate::kit::css_ease()),
            )
        });
        if moving {
            window.request_animation_frame();
        }
        if opened <= 0. {
            self.reply_last = None;
            return (None, 0.);
        }
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return (None, 0.) };
        let Some((name, snippet, tags)) = self.reply_last.as_deref().and_then(|id| app.read(cx).overlay_reply_of(chat, id)) else { return (None, 0.) };
        let look = crate::inline::Look::new(crate::theme::INTER, 13., 18., white_a(0.45));
        let mut atoms = crate::preview::reply_atoms(&snippet, &look);
        if !tags.is_empty() {
            let (media, _) = app.read(cx).overlay_media();
            let custom = |code: &str, pt: f32| {
                let (_, url) = tags.iter().find(|(c, _)| c == code)?;
                Some(media.borrow_mut().custom_text(url, pt))
            };
            atoms = crate::preview::with_customs(atoms, &custom);
        }
        let bar = div()
            .absolute()
            .top(px(5.))
            .left(px(6.))
            .right(px(6.))
            .h(px(34. * opened))
            .overflow_hidden()
            .pl(px(12.))
            .pr(px(40.))
            .rounded(px(10.))
            .bg(white_a(0.05))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(div().w(px(3.)).h(px(16.)).rounded(px(2.)).bg(c(ACCENT)).flex_shrink_0().opacity(shown))
            .child(
                div()
                    .opacity(shown)
                    .flex_shrink_0()
                    // The name comes first: the quoted text takes what it leaves.
                    .max_w(gpui::relative(0.75))
                    .truncate()
                    .text_size(px(13.5))
                    .text_color(white_a(0.85))
                    .child(crate::kit::run_text(
                        &t::composer_replying_to(crate::kit::escape(&name)),
                        gpui::HighlightStyle { font_weight: Some(FontWeight::SEMIBOLD), color: Some(c(ACCENT)), ..Default::default() },
                    )),
            )
            .child(div().opacity(shown).flex_1().min_w_0().overflow_hidden().child(crate::inline::inline(atoms, look).single_line()))
            .child(
                div()
                    .id("overlay-reply-cancel")
                    .absolute()
                    .right(px(8.))
                    .top(px(5.))
                    .size(px(24.))
                    .p(px(3.))
                    .opacity(shown)
                    .cursor_pointer()
                    .on_click(click(on, Act::Reply(None)))
                    .child(icon("icons/cancel.svg", 18., c(crate::timeline::DANGER))),
            )
            .into_any_element();
        (Some(bar), 39. * opened)
    }

    /// The composer in the overlay's gray: the main one's field, icons and type, no gradient edge.
    /// Waiting files sit over the field as tiles; `/` lists commands above it; a command with
    /// arguments trades the field for its pills.
    fn composer_bar(&mut self, chat: &str, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if std::mem::take(&mut self.take_composer) {
            window.focus(&self.composer.focus_handle(cx), cx);
        }
        let (reply, reply_h) = self.reply_bar(chat, on, window, cx);
        let trayed = self.tray_open(window);
        let tray = self.staged_tray(window, cx).filter(|_| trayed > 0.);
        let popup = self.command_popup(window, cx).or_else(|| self.shortcode_popup(cx));
        let form = self.command_form(cx);
        let translating = crate::ui::translate_ops::Translating::find(&self.compose.translating, chat, self.composer.read(cx).text());
        let picker = self.picker_view(window, cx);
        self.commands_landed(cx);
        let emoji_on = on.clone();
        let (strip, form) = form.map_or((None, None), |(s, f)| (Some(s), Some(f)));
        let row = div()
            .flex()
            .items_end()
            .child(
                div()
                    .id("overlay-attach")
                    .w(px(40.))
                    .h(px(42.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(click(on, Act::Attach))
                    .tooltip(crate::kit::tooltip(t::composer_attach_file()))
                    .child(icon("icons/plus.svg", 20., c(ICON_MUTED))),
            )
            .child(match form {
                Some(form) => div().flex_1().min_w_0().child(form),
                None => div().flex_1().min_w_0().py(px(11.)).pr(px(6.)).child(self.composer.clone()),
            })
            .child(
                div()
                    .id("overlay-emoji")
                    .w(px(36.))
                    .h(px(42.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .aria_label(t::composer_emoji())
                    .on_click(move |_, w, cx| emoji_on(Act::QuickEmoji, w, cx))
                    .child(icon(if self.emoji_open { "icons/wink-face.svg" } else { "icons/smile-face.svg" }, 21., c(ICON_MUTED))),
            )
            .child(
                div()
                    .id("overlay-send")
                    .w(px(40.))
                    .h(px(42.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .map(|d| {
                        if let Some(fill) = translating {
                            d.aria_label(t::translate_working()).tooltip(crate::kit::tooltip(t::translate_working())).child(crate::ui::translate_ops::turning_ring(19., fill))
                        } else {
                            d.cursor_pointer().on_click(click(on, Act::Send)).child(icon("icons/send.svg", 19., c(PRIMARY)))
                        }
                    }),
            );
        let boxed = div()
            .relative()
            .min_h(px(44.))
            .rounded(px(14.))
            .bg(ca(0, 0, 0, 0.35))
            .border_1()
            .border_color(white_a(0.08))
            .flex()
            .flex_col()
            .pt(px(reply_h))
            .children(reply)
            .children(tray.map(|t| div().h(px((crate::staged::TRAY + 4.) * trayed)).overflow_hidden().px(px(6.)).pt(px(4.)).child(t)))
            .children(strip.map(|s| div().px(px(12.)).pt(px(8.)).flex().items_center().child(s)))
            .child(row)
            .children(popup.map(|p| gpui::deferred(div().absolute().bottom_full().left_0().right_0().mb(px(6.)).child(p)).with_priority(2)))
            .children(picker.map(|p| gpui::deferred(div().absolute().bottom_full().right_0().pb(px(10.)).child(p)).with_priority(3)));
        div().p(px(14.)).pt(px(8.)).child(boxed).into_any_element()
    }

    /// Compact and Mini: the rail and channels folded into one sheet under the header.
    fn picker_sheet(&self, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return div().into_any_element() };
        let a = app.read(cx);
        let (spaces, folding) = crate::kit::scoped_easing(|| a.overlay_spaces(&self.space, 55., 0., on));
        if folding {
            window.request_animation_frame();
        }
        // Frosted and nearly opaque: the open conversation sits right behind it.
        glass(div(), 16.)
            .map(|d| match super::alone() {
                true => d,
                false => d.bg(gpui::linear_gradient(180., gpui::linear_color_stop(ca(26, 26, 30, 0.9), 0.), gpui::linear_color_stop(ca(10, 10, 12, 0.95), 1.))).backdrop_blur(px(18.)),
            })
            .id("overlay-picker")
            .occlude()
            .absolute()
            .top(px(52.))
            .left(px(10.))
            .right(px(10.))
            .bottom(px(70.))
            .flex()
            .overflow_hidden()
            .child(div().w(px(56.)).flex_shrink_0().pt(px(12.)).flex().flex_col().border_r_1().border_color(white_a(0.06)).child(spaces))
            .child(div().flex_1().min_w_0().flex().flex_col().pt(px(8.)).child(a.overlay_chat_list(&self.space, self.chat.as_deref(), on)))
            .into_any_element()
    }

    fn invite(&mut self, tier: Tier, on: &OnAct, cx: &mut Context<Self>) -> AnyElement {
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return div().into_any_element() };
        let pad = if tier == Tier::Full { 22. } else { 14. };
        let query = self.friend_query.read(cx).text().to_string();
        let steam = self.game.steam;
        // A Steam game's lobbies are friends showing Join on Steam; their Join opens their profile.
        let (friends, lobbies, steam_join) = {
            let a = app.read(cx);
            let lobbies = match steam {
                Some(id) => a.overlay_steam_lobbies(id).into_iter().map(|(npub, name, link)| (npub, name, SharedString::from(self.game.name.clone()), None, Act::OpenLink(link))).collect(),
                None => a.overlay_lobbies().into_iter().map(|(npub, name, game, party)| (npub.clone(), name, game, party, Act::JoinLobby(npub))).collect::<Vec<_>>(),
            };
            (a.overlay_friends(&query), lobbies, a.overlay_steam_join())
        };
        let (sub, lit, flip) = match steam {
            Some(_) => (t::miniapp_steam_show_join(), steam_join, Act::SteamJoin(!steam_join)),
            None => (if self.public { t::overlay_public_on() } else { t::overlay_public_off() }, self.public, Act::Public(!self.public)),
        };
        let game = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .p(px(12.))
            .rounded(px(16.))
            .bg(white_a(0.04))
            .border_1()
            .border_color(white_a(0.06))
            .child(match self.game_icon.get_or_init(|| match steam {
                Some(id) => crate::presence::steam_icon(id),
                None => crate::miniapp::cached_icon(&self.game.app_id),
            }) {
                Some(p) => crate::pic::img_fit(p.clone(), 44.).size(px(44.)).flex_shrink_0().rounded(px(12.)).object_fit(gpui::ObjectFit::Cover).into_any_element(),
                None => div().size(px(44.)).flex_shrink_0().rounded(px(12.)).bg(ta(ACCENT, 0.15)).flex().items_center().justify_center().child(icon("icons/gamepad.svg", 22., c(ACCENT))).into_any_element(),
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().truncate().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(SharedString::from(self.game.name.clone())))
                    .child(div().truncate().text_size(px(12.5)).text_color(c(0x8a8a8a)).child(sub)),
            )
            .child(switch("overlay-public", lit, flip, on));
        let lobby_rows = lobbies.into_iter().map(|(npub, name, game, party, join)| {
            let avatar = app.read(cx).overlay_avatar(&npub, 32.);
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .py(px(6.))
                .child(avatar)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().truncate().text_size(px(14.)).text_color(c(TEXT)).child(name))
                        .child(
                            div()
                                .truncate()
                                .text_size(px(12.))
                                .text_color(c(0x8a8a8a))
                                .child(match party {
                                    Some([n, max]) => SharedString::from(format!("{game} · {n}/{max}")),
                                    None => game,
                                }),
                        ),
                )
                .child(pill(SharedString::from(format!("overlay-lobby-{npub}")), Some("icons/arrow-up.svg"), Some(t::overlay_join()), on, join))
                .into_any_element()
        });
        let lobby_rows: Vec<_> = lobby_rows.collect();
        let left = div()
            .w(px(if tier == Tier::Full { 300. } else { 260. }))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(game)
            .child(super::label(t::overlay_join_a_friend()))
            .when(lobby_rows.is_empty(), |d| d.child(div().text_size(px(13.)).text_color(white_a(0.45)).child(t::overlay_no_lobbies())))
            .children(lobby_rows);
        let friend_rows: Vec<AnyElement> = friends
            .into_iter()
            .map(|(npub, name, st, badge, line)| {
                let invited = self.invited.contains(&npub);
                let avatar = app.read(cx).overlay_avatar(&npub, 36.);
                // Fixed: a scrolled column shrinks what it can to fit.
                div()
                    .id(SharedString::from(format!("overlay-friend-{npub}")))
                    .h(px(52.))
                    .flex_shrink_0()
                    .px(px(8.))
                    .rounded(px(10.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .hover(|d| d.bg(white_a(0.035)))
                    .child(div().relative().child(avatar).child(div().absolute().right(px(-1.)).bottom(px(-1.)).child(crate::presence::dot(st, badge, 12., 0x121212))))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().truncate().text_size(px(14.)).font_weight(FontWeight::MEDIUM).text_color(c(TEXT)).child(name))
                            .child(div().truncate().text_size(px(12.)).text_color(c(0x8a8a8a)).child(line)),
                    )
                    .child(if invited {
                        div().h(px(34.)).px(px(12.)).flex().items_center().gap(px(6.)).text_size(px(13.)).text_color(white_a(0.5)).child(icon("icons/check.svg", 14., white_a(0.5))).child(t::overlay_invited()).into_any_element()
                    } else {
                        pill(SharedString::from(format!("overlay-invite-{npub}")), Some("icons/user-plus.svg"), Some(t::overlay_invite()), on, Act::Invite(npub.clone())).into_any_element()
                    })
                    .into_any_element()
            })
            .collect();
        let search = div()
            .h(px(38.))
            .px(px(12.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(12.))
            .bg(ca(0, 0, 0, 0.35))
            .border_1()
            .border_color(white_a(0.08))
            .child(icon("icons/search.svg", 15., white_a(0.5)))
            .child(div().flex_1().min_w_0().child(self.friend_query.clone()));
        let right = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(search)
            .child(div().id("overlay-friends").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap(px(4.)).children(friend_rows));
        let stacked = tier != Tier::Full;
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(pad))
            .child(self.title(Tab::Invite.label(), Some(SharedString::from(self.game.name.clone())), vec![]))
            .child(if stacked {
                div().id("overlay-invite-scroll").flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap(px(14.)).child(left.w_full()).child(right.min_h(px(240.))).into_any_element()
            } else {
                div().flex_1().min_h_0().flex().gap(px(22.)).child(left).child(right).into_any_element()
            })
            .into_any_element()
    }

    fn capture(&mut self, tier: Tier, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pad = if tier == Tier::Full { 22. } else { 14. };
        if !self.library_fresh {
            self.load_library(cx);
        }
        // Less the panel's border: a pixel over and the last column of tiles wraps.
        let inner = self.rest_width(tier, f32::from(self.area.width), f32::from(self.area.height)) - 2. - 2. * pad;
        let narrow = inner < 420.;
        let phone = self.phone();
        let (clips, shots) = super::library::folders();
        let where_ = t::overlay_clips_where(clips, shots);
        let replay = super::saved().borrow().replay.clone();
        let live = crate::capture::recording(&self.game.label);
        // What a clip would hold now: counts up from switching on, to the length chosen.
        let held = crate::capture::held(&self.game.label).map(|d| d.as_secs_f32());
        let shown = match held {
            Some(h) if replay.on => {
                if h < replay.secs as f32 {
                    self.wake_in(Duration::from_secs_f32(1. - h.fract()), cx);
                }
                (h as u32).clamp(1, replay.secs)
            }
            _ => replay.secs,
        };
        let caps = |keys: Vec<SharedString>| div().flex().flex_shrink_0().gap(px(4.)).children(keys.into_iter().map(keycap));
        // Side by side, the screenshot card takes about a third; too tight for both, each takes a row.
        let stacked = inner < 540.;
        // `live`: whether it takes a press now.
        let card = |id: &'static str, live: bool| {
            div()
                .id(id)
                .h(px(84.))
                .px(px(16.))
                .flex()
                .items_center()
                .gap(px(14.))
                .rounded(px(18.))
                .bg(white_a(0.05))
                .border_1()
                .border_color(white_a(0.08))
                .when(live, |d| d.cursor_pointer().hover(|d| d.bg(white_a(0.08))))
        };
        let words = |title: SharedString, sub: SharedString| {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(div().truncate().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(title))
                .child(div().truncate().text_size(px(12.5)).text_color(white_a(0.5)).child(sub))
        };
        let fill = match held {
            Some(h) if replay.on && live => (h / replay.secs as f32).min(1.),
            _ => 0.,
        };
        let premium = layout::premium();
        let records = replay.effective(premium);
        let quality = records.label();
        let saving = self.saving_clip;
        // The controller's buttons while it is in use, else the keyboard's.
        let press = |action, key| {
            if crate::pad::in_use() { crate::pad::capture_cap(action).into_iter().collect() } else { super::key_caps(key) }
        };
        let title = if saving { t::overlay_clip_saving() } else { t::overlay_clip_last(clip_len(shown).as_ref()) };
        let big = card("overlay-clip", !saving)
            .when(stacked, |d| d.w_full())
            .when(!stacked, |d| d.flex_1().min_w_0())
            .when(!replay.on || saving, |d| d.opacity(0.55))
            .when(!saving, |d| d.on_click(click(on, Act::Clip)))
            .child(if saving { saving_button().into_any_element() } else { record_button(fill, replay.on).into_any_element() })
            .child(words(title, if replay.on { t::overlay_clip_sub(&quality) } else { t::overlay_clip_off() }))
            .child(caps(press(crate::pad::PadAction::Clip, super::Key::Clip)));
        let alone = stacked || !crate::capture::REPLAY;
        let shot = card("overlay-shot", true)
            .when(alone, |d| d.w_full())
            .when(!alone, |d| d.w(px(((inner - 12.) * 0.36).clamp(240., 330.))).flex_shrink_0())
            .on_click(click(on, Act::Shot))
            .child(shutter_button())
            .child(words(t::overlay_screenshot(), t::overlay_shot_sub()))
            .when(!phone, |d| d.child(caps(press(crate::pad::PadAction::Shot, super::Key::Shot))));
        let lengths = layout::Replay::LENGTHS.iter().map(|&s| (clip_len(s), replay.secs == s, Act::Replay(ReplayAct::Secs(s)))).collect();
        let choose = |open: bool, pick: ReplayAct| if open { Act::Replay(pick) } else { Act::Lock(true) };
        let heights = layout::Replay::HEIGHTS.iter().map(|&h| (SharedString::from(format!("{h}p")), records.height == h, choose(premium || h <= layout::Replay::FREE.0, ReplayAct::Height(h)))).collect(); // i18n-exempt: video modes
        let rates = layout::Replay::RATES.iter().map(|&f| (SharedString::from(format!("{f} fps")), records.fps == f, choose(premium || f <= layout::Replay::FREE.1, ReplayAct::Fps(f)))).collect(); // i18n-exempt: video modes
        // Narrow, each control takes its own row under its label.
        let line = |label: SharedString, control: AnyElement| {
            div()
                .flex()
                .when(narrow, |d| d.flex_col().items_start().gap(px(6.)).pb(px(4.)))
                .when(!narrow, |d| d.items_center().justify_between().gap(px(12.)).min_h(px(36.)))
                .child(div().text_size(px(13.5)).text_color(white_a(0.8)).child(label))
                .child(control)
        };
        let settings = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .p(px(16.))
            .rounded(px(18.))
            .bg(white_a(0.03))
            .border_1()
            .border_color(white_a(0.06))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .child(div().flex_1().min_w_0().flex().flex_col().child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(t::overlay_instant_replay())).child(div().text_size(px(12.5)).line_height(px(17.)).text_color(white_a(0.5)).child(t::overlay_memory(records.megabytes()))))
                    .child(div().flex_shrink_0().child(switch("overlay-replay-on", replay.on, Act::Replay(ReplayAct::On(!replay.on)), on))),
            )
            .child(line(t::overlay_length(), segments("overlay-len", lengths, narrow, on)))
            .child(line(t::overlay_resolution(), segments("overlay-resolution", heights, narrow, on)))
            .child(line(t::overlay_framerate(), segments("overlay-framerate", rates, narrow, on)));
        div()
            .id("overlay-capture")
            .size_full()
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(pad))
            .overflow_y_scroll()
            .child(self.title(Tab::Capture.label(), (!phone).then_some(where_), vec![]))
            .child(div().flex().flex_wrap().gap(px(12.)).when(crate::capture::REPLAY, |d| d.child(big)).child(shot))
            .children(self.library(inner, on, window))
            .when(crate::capture::REPLAY, |d| d.child(settings))
            .into_any_element()
    }

    /// The newest clips and screenshots: a click opens one, its corner buttons send it to a chat,
    /// show it in its folder, or delete it after asking.
    /// None while there is nothing to show: the section appears with the first capture.
    fn library(&self, inner: f32, on: &OnAct, window: &mut Window) -> Option<AnyElement> {
        let items = self.library.as_deref().unwrap_or_default();
        if items.is_empty() {
            return None;
        }
        // As many columns as fit at about 156 px, never fewer than two, each stretched to fill.
        let cols = (((inner + 10.) / 166.).floor()).max(2.);
        let tile_w = ((inner - 10. * (cols - 1.)) / cols).floor().max(60.);
        let tile_h = (tile_w * 88. / 156.).round();
        let mut moving = false;
        // A finger has no hover: a phone's tiles always show their buttons.
        let phone = self.phone();
        let corner = |id: SharedString, glyph: &'static str, tip: SharedString, act: Act, danger: bool| {
            let on = on.clone();
            div()
                .id(id)
                .size(px(26.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .when(!danger, |d| d.bg(ca(0, 0, 0, 0.6)).border_1().border_color(white_a(0.12)).hover(|d| d.bg(ca(0, 0, 0, 0.8))))
                .when(danger, |d| d.bg(ta(DANGER, 0.85)).hover(|d| d.bg(ta(DANGER, 1.))))
                .cursor_pointer()
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    on(act.clone(), w, cx)
                })
                .tooltip(crate::kit::tooltip(tip))
                .child(icon(glyph, 13., c(if danger { 0xffffff } else { TEXT })))
        };
        let button = |id: SharedString, text: SharedString, act: Act, danger: bool| {
            let on = on.clone();
            div()
                .id(id)
                .h(px(24.))
                .px(px(10.))
                .flex()
                .items_center()
                .rounded(px(8.))
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .when(danger, |d| d.bg(ta(DANGER, 0.9)).text_color(c(0xffffff)).hover(|d| d.bg(ta(DANGER, 1.))))
                .when(!danger, |d| d.bg(white_a(0.12)).text_color(c(TEXT)).hover(|d| d.bg(white_a(0.18))))
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    on(act.clone(), w, cx)
                })
                .child(text)
        };
        let mut tiles = Vec::with_capacity(items.len());
        for (i, item) in items.iter().enumerate() {
            let group = SharedString::from(format!("ov-cap-{i}"));
            let picture = match &item.thumb {
                Some(Some(image)) => crate::pic::img(gpui::ImageSource::Render(image.clone())).absolute().inset_0().size_full().object_fit(gpui::ObjectFit::Cover).into_any_element(),
                _ => div().absolute().inset_0().flex().items_center().justify_center().child(icon(if item.video { "icons/video.svg" } else { "icons/image.svg" }, 22., white_a(0.3))).into_any_element(),
            };
            let path = item.path.clone();
            let trash = || corner(SharedString::from(format!("ov-cap-trash-{i}")), "icons/trash.svg", t::msg_delete(), Act::Trash(Some(path.clone())), true);
            // Deleted: the tile fades and folds away, closing the gap it leaves.
            let gone = self.cap_leaving.iter().find(|l| l.0 == path).map_or(0., |l| ease(phase(l.1.elapsed().as_secs_f32(), 0., 0.22), 0.4, 0., 0.2, 1.));
            let asking = self.cap_confirm.as_ref().filter(|c| c.0 == path).map(|c| ease(phase(c.1.elapsed().as_secs_f32(), 0., 0.18), 0.2, 1., 0.3, 1.));
            moving |= gone > 0. && gone < 1. || asking.is_some_and(|k| k < 1.);
            let prompt = asking.map(|k| {
                let question = if item.video { t::overlay_delete_clip() } else { t::overlay_delete_shot() };
                div()
                    .id(("overlay-capture-ask", i))
                    .absolute()
                    .inset_0()
                    .bg(ca(0, 0, 0, 0.74 * k))
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        gpui::zoom(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(8.))
                                .child(div().text_size(px(12.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(question))
                                .child(
                                    div()
                                        .flex()
                                        .gap(px(6.))
                                        .child(button(SharedString::from(format!("ov-cap-keep-{i}")), t::dialog_cancel(), Act::Trash(None), false))
                                        .child(button(SharedString::from(format!("ov-cap-delete-{i}")), t::msg_delete(), Act::TrashConfirm(path.clone()), true)),
                                ),
                        )
                        .scale(0.9 + 0.1 * k)
                        .opacity(k),
                    )
            });
            let tile = div()
                .id(("overlay-capture-item", i))
                .group(group.clone())
                .relative()
                .w(px(tile_w))
                .h(px(tile_h))
                .flex_shrink_0()
                .rounded(px(12.))
                .overflow_hidden()
                .bg(white_a(0.05))
                .border_1()
                .border_color(white_a(0.08))
                .cursor_pointer()
                .hover(|d| d.border_color(white_a(0.2)))
                .on_click(click(on, Act::OpenFile(path.clone())))
                .child(picture)
                .when(item.video, |d| {
                    d.child(
                        div()
                            .absolute()
                            .left(px(8.))
                            .bottom(px(8.))
                            .size(px(22.))
                            .rounded_full()
                            .bg(ca(0, 0, 0, 0.6))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("icons/play.svg", 11., c(TEXT))),
                    )
                })
                .when(asking.is_none() && gone == 0., |d| {
                    d.child(
                        div()
                            .absolute()
                            .top(px(6.))
                            .right(px(6.))
                            .flex()
                            .gap(px(5.))
                            .opacity(if phone { 1. } else { 0. })
                            .group_hover(group.clone(), |d| d.opacity(1.))
                            .when(item.video && crate::clipedit::AVAILABLE, |d| d.child(corner(SharedString::from(format!("ov-cap-trim-{i}")), "ui/scissors.svg", t::trim_action(), Act::Trim(path.clone()), false)))
                            .child(corner(SharedString::from(format!("ov-cap-share-{i}")), "icons/share.svg", t::msg_share(), Act::Share(Some(path.clone())), false))
                            .when(!phone, |d| d.child(corner(SharedString::from(format!("ov-cap-reveal-{i}")), "icons/folder.svg", t::model3d_show_in_folder(), Act::Reveal(path.clone()), false)))
                            .when(phone, |d| d.child(trash())),
                    )
                    .when(!phone, |d| d.child(
                        div()
                            .absolute()
                            .bottom(px(6.))
                            .right(px(6.))
                            .opacity(0.)
                            .group_hover(group.clone(), |d| d.opacity(1.))
                            .child(trash()),
                    ))
                })
                // Its age, bottom right; the delete button takes the corner on hover.
                .when(asking.is_none() && gone == 0. && !item.when.is_empty(), |d| {
                    d.child(
                        div()
                            .absolute()
                            .bottom(px(7.))
                            .right(px(7.))
                            .h(px(20.))
                            .px(px(7.))
                            .flex()
                            .items_center()
                            .rounded(px(6.))
                            .bg(ca(0, 0, 0, 0.62))
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(white_a(0.9))
                            .when(!phone, |d| d.group_hover(group, |d| d.opacity(0.)))
                            .child(item.when.clone()),
                    )
                })
                .children(prompt);
            tiles.push(if gone > 0. {
                div().w(px(tile_w * (1. - gone))).mr(px(-10. * gone)).h(px(tile_h)).flex_shrink_0().overflow_hidden().opacity(1. - gone).child(tile).into_any_element()
            } else {
                tile.into_any_element()
            });
        }
        if moving {
            window.request_animation_frame();
        }
        Some(div().flex().flex_col().gap(px(8.)).child(super::label(t::overlay_library())).child(div().flex().flex_wrap().gap(px(10.)).children(tiles)).into_any_element())
    }

    /// The quick status editor, under your avatar.
    fn status_menu(&self, tier: Tier, manual: vector_core::presence::Manual, name: SharedString, on: &OnAct, cx: &mut Context<Self>) -> AnyElement {
        use vector_core::presence::{Manual, St};
        let top = match tier {
            Tier::Full => 34. + 110. + 10.,
            Tier::Compact => 18. + 82. + 8.,
            Tier::Mini => 12. + 60. + 8.,
            Tier::Phone => 70.,
        };
        let rows = [
            (Manual::Auto, Some(St::Online), t::presence_online()),
            (Manual::Idle, Some(St::Idle), t::presence_idle()),
            (Manual::Dnd, Some(St::Dnd), t::presence_dnd()),
            (Manual::Invisible, None, t::presence_invisible()),
        ];
        let playing = self.playing_shown.unwrap_or(true);
        let _ = cx;
        // Opaque: it floats over the hub and the game, which would read through glass.
        let menu = glass(div(), 22.)
            .when(!super::alone(), |d| d.bg(gpui::linear_gradient(180., gpui::linear_color_stop(ca(30, 30, 34, 1.), 0.), gpui::linear_color_stop(ca(16, 16, 18, 1.), 1.))))
            .id("overlay-status")
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(px(300.))
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(div().px(px(6.)).pb(px(6.)).text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).truncate().child(name))
            .child(
                div()
                    .h(px(42.))
                    .px(px(12.))
                    .mb(px(6.))
                    .rounded(px(12.))
                    .bg(ca(0, 0, 0, 0.35))
                    .border_1()
                    .border_color(white_a(0.08))
                    .flex()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(self.status_input.clone())),
            )
            .children(rows.into_iter().map(|(m, st, label)| {
                let sel = manual == m || (m == Manual::Auto && !matches!(manual, Manual::Idle | Manual::Dnd | Manual::Invisible));
                let col = crate::presence::color(st);
                div()
                    .id(SharedString::from(format!("overlay-st-{m:?}")))
                    .h(px(38.))
                    .px(px(10.))
                    .rounded(px(10.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .cursor_pointer()
                    .when(sel, |d| d.bg(white_a(0.08)))
                    .when(!sel, |d| d.hover(|d| d.bg(white_a(0.05))))
                    .on_click(click(on, Act::Status(m)))
                    .child(div().size(px(12.)).rounded_full().bg(col).shadow(vec![gpui::BoxShadow { color: col.opacity(0.6), offset: gpui::point(px(0.), px(0.)), blur_radius: px(8.), spread_radius: px(0.), inset: false }]))
                    .child(div().flex_1().text_size(px(14.)).text_color(c(TEXT)).child(label))
                    .when(sel, |d| d.child(icon("icons/check.svg", 14., white_a(0.7))))
            }))
            .child(div().h(px(1.)).my(px(6.)).bg(white_a(0.08)))
            .child(
                div()
                    .px(px(10.))
                    .h(px(38.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(div().flex_1().text_size(px(14.)).text_color(c(TEXT)).child(t::overlay_show_playing()))
                    .child(switch("overlay-playing", playing, Act::ShowPlaying(!playing), on)),
            )
            // A game with no App Store page has its Voice Chat switch only here.
            .children(self.voice_chat.map(|allowed| {
                div()
                    .px(px(10.))
                    .h(px(38.))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(div().flex_1().text_size(px(14.)).text_color(c(TEXT)).child(t::core_permission_voice_chat()))
                    .child(switch("overlay-voice-chat", allowed, Act::VoiceChat(!allowed), on))
            }));
        div().absolute().top(px(top)).left_0().right_0().flex().justify_center().child(menu).into_any_element()
    }

    /// The Full Premium card: what Edit layout's extras need, and what stays free.
    fn lock_card(&self, w: f32, on: &OnAct, window: &Window, cx: &App) -> AnyElement {
        let badge = |path: &'static str, name: SharedString| {
            div().flex().items_center().gap(px(10.)).child(crate::kit::sharp_svg(path, 34., window, cx)).child(div().text_size(px(13.5)).text_color(c(TEXT)).child(name))
        };
        let card = glass(div(), 22.)
            .id("overlay-lock")
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(px(360f32.min(w - 24.)))
            .p(px(20.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(div().flex().items_center().gap(px(10.)).child(icon("icons/lock.svg", 18., c(ACCENT))).child(div().text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(t::overlay_premium_title())))
            .child(div().text_size(px(13.)).line_height(px(19.)).text_color(white_a(0.7)).child(t::overlay_premium_text()))
            .child(badge("icons/fawkes_mask.svg", t::overlay_badge_vfor()))
            .child(badge("icons/bughunter_3.svg", t::overlay_badge_bughunter()))
            .child(div().text_size(px(12.5)).line_height(px(18.)).text_color(white_a(0.5)).child(t::overlay_premium_free()))
            .child(div().flex().justify_end().child(pill("overlay-lock-ok", None, Some(t::overlay_got_it()), on, Act::Lock(false))));
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(ca(0, 0, 0, 0.3))
            .on_mouse_down(MouseButton::Left, {
                let on = on.clone();
                move |_, w, cx| {
                    cx.stop_propagation();
                    on(Act::Lock(false), w, cx)
                }
            })
            .child(card)
            .into_any_element()
    }

    fn footer(&self, tier: Tier, on: &OnAct) -> gpui::Div {
        let hint = |caps: Vec<AnyElement>, label: SharedString| div().flex().items_center().gap(px(6.)).children(caps).child(div().text_size(px(12.5)).text_color(white_a(0.6)).child(label));
        let premium = layout::premium();
        let edit = div()
            .id("overlay-edit")
            .h(px(32.))
            .px(px(12.))
            .flex()
            .items_center()
            .gap(px(7.))
            .rounded_full()
            .bg(white_a(0.06))
            .border_1()
            .border_color(white_a(0.08))
            .text_size(px(12.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(white_a(0.85))
            .cursor_pointer()
            .hover(|d| d.bg(white_a(0.1)))
            .occlude()
            .on_click(click(on, Act::Edit(true)))
            .child(icon("icons/overlay-layout.svg", 14., white_a(0.85)))
            .child(t::overlay_edit_layout())
            .when(!premium, |d| d.child(icon("icons/lock.svg", 12., white_a(0.5))));
        let phone = self.phone();
        let armed = self.quit_armed();
        let (label, other) = if armed { (t::overlay_quit_again(), t::overlay_quit()) } else { (t::overlay_quit(), t::overlay_quit_again()) };
        let face = |label: SharedString| div().flex().items_center().gap(px(if phone { 8. } else { 7. })).child(icon("icons/x.svg", 14., white_a(0.85))).child(label);
        let quit = div()
            .id("overlay-quit")
            .debug_selector(|| "overlay-quit".into())
            .h(px(if phone { 40. } else { 32. }))
            .px(px(if phone { 16. } else { 12. }))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(if armed { ca(220, 60, 60, 0.35) } else { white_a(0.06) })
            .border_1()
            .border_color(white_a(0.08))
            .text_size(px(if phone { 14. } else { 12.5 }))
            .font_weight(FontWeight::MEDIUM)
            .text_color(white_a(0.9))
            .when(!phone, |d| d.cursor_pointer().hover(|d| d.bg(if armed { ca(220, 60, 60, 0.45) } else { white_a(0.1) })))
            .occlude()
            .on_click(click(on, Act::Quit))
            // As wide as its longer label, so the second press lands where the first did.
            .child(face(label))
            .when(!phone, |d| d.child(div().h(px(0.)).overflow_hidden().child(face(other))));
        div()
            .absolute()
            .bottom(px(if tier == Tier::Full { 18. } else { 10. }))
            .left(px(20.))
            .right(px(20.))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(if tier == Tier::Mini { 10. } else { 22. }))
            .when(!phone, |d| d.child(hint(super::hotkey_caps(), t::overlay_close())))
            .when(!phone && tier != Tier::Mini, |d| d.child(div().w(px(1.)).h(px(18.)).bg(white_a(0.12))))
            .when(!phone, |d| d.child(edit))
            .child(quit)
    }
}

/// "30 s", "2 min": a clip length as the choices read.
/// The dim over the game. With no game behind, the same shade painted solid: one opaque fill
/// lets the renderer drop everything under it.
fn veil_color(dim: f32) -> Hsla {
    if !super::alone() {
        return ca(0, 0, 0, dim);
    }
    let under = |v: u32| (v as f32 * (1. - dim)).round() as u32;
    c(under(PHONE_GROUND >> 16) << 16 | under((PHONE_GROUND >> 8) & 0xff) << 8 | under(PHONE_GROUND & 0xff))
}

pub(crate) fn clip_len(secs: u32) -> SharedString {
    if secs < 60 { t::overlay_secs(secs) } else { t::overlay_mins(secs / 60) }
}

/// How far a popover's last open or close has run, and which it was; `None` once it is shut.
/// It notes each flip itself, so every way in or out animates.
fn pop(seen: &mut Option<(bool, web_time::Instant)>, open: bool, window: &mut Window) -> Option<(f32, bool)> {
    let now = web_time::Instant::now();
    let at = match *seen {
        Some((was, at)) if was == open => at,
        None if !open => {
            *seen = Some((false, now - Duration::from_secs(1)));
            return None;
        }
        _ => {
            *seen = Some((open, now));
            now
        }
    };
    let dur = if open { 0.24 } else { 0.14 };
    let k = if crate::motion::reduced() { 1. } else { (at.elapsed().as_secs_f32() / dur).min(1.) };
    if !open && k >= 1. {
        return None;
    }
    if k < 1. {
        window.request_animation_frame();
    }
    Some((k, open))
}

/// A keyed ease toward on or off, `secs` long.
fn ease_to(key: String, on: bool, secs: f32) -> f32 {
    crate::kit::ease(key.into(), if on { 1. } else { 0. }, secs, crate::kit::css_ease())
}

/// The record button's place while a clip is written.
fn saving_button() -> impl IntoElement {
    div().size(px(54.)).flex_shrink_0().child(crate::attachments::spinner(54., 3., 0.9, 0.25, white_a(0.12), c(TEXT)))
}

/// Instant replay's button: a red record disc in a ring that fills as the replay holds more of
/// the length chosen.
fn record_button(fill: f32, on: bool) -> impl IntoElement {
    let red = c(0xff3b4a);
    let ring = gpui::canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let (ox, oy) = (f32::from(b.origin.x) + 27., f32::from(b.origin.y) + 27.);
            let arc = |window: &mut Window, len: f32, width: f32, color: Hsla| {
                let steps = ((len * 96.).ceil() as usize).max(2);
                let mut path = gpui::PathBuilder::stroke(px(width));
                for i in 0..=steps {
                    let a = (len * i as f32 / steps as f32 - 0.25) * std::f32::consts::TAU;
                    let p = gpui::point(px(ox + 25. * a.cos()), px(oy + 25. * a.sin()));
                    if i == 0 { path.move_to(p) } else { path.line_to(p) }
                }
                if len >= 1. {
                    path.close();
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
                if len < 1. {
                    for t in [0., len] {
                        let a = (t - 0.25) * std::f32::consts::TAU;
                        let (x, y) = (ox + 25. * a.cos(), oy + 25. * a.sin());
                        let dot = gpui::Bounds::new(gpui::point(px(x - width / 2.), px(y - width / 2.)), gpui::size(px(width), px(width)));
                        window.paint_quad(gpui::fill(dot, color).corner_radii(px(width / 2.)));
                    }
                }
            };
            arc(window, 1., 3., white_a(0.12));
            if fill > 0. {
                arc(window, fill, 7., red.opacity(0.2));
                arc(window, fill, 3., red);
            }
        },
    )
    .absolute()
    .inset_0();
    let core = div().absolute().top(px(9.)).left(px(9.)).size(px(36.)).rounded_full();
    let core = if on {
        core.bg(gpui::linear_gradient(180., gpui::linear_color_stop(ca(255, 106, 117, 1.), 0.), gpui::linear_color_stop(ca(214, 31, 48, 1.), 1.)))
            .shadow(vec![gpui::BoxShadow { color: ca(255, 59, 74, 0.5), offset: gpui::point(px(0.), px(0.)), blur_radius: px(16.), spread_radius: px(0.), inset: false }])
    } else {
        core.bg(white_a(0.16))
    };
    div().relative().size(px(54.)).flex_shrink_0().child(ring).child(core)
}

/// The screenshot card's shutter: a white disc in a white ring.
fn shutter_button() -> impl IntoElement {
    div()
        .size(px(54.))
        .flex_shrink_0()
        .rounded_full()
        .border_2()
        .border_color(white_a(0.9))
        .flex()
        .items_center()
        .justify_center()
        .child(div().size(px(40.)).rounded_full().bg(gpui::linear_gradient(180., gpui::linear_color_stop(ca(255, 255, 255, 1.), 0.), gpui::linear_color_stop(ca(214, 214, 219, 1.), 1.))))
}

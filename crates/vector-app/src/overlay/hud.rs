//! What stays over the game: the call roster, toasts and a pinned chat, each in its spot; the
//! summon-key hint; and Edit layout, where those are placed.

use std::time::Duration;

use gpui::prelude::*;
use gpui::{AnyElement, App, Context, FontWeight, MouseButton, Pixels, Point, SharedString, Window, div, point, px, svg};
use web_time::Instant;

use super::layout::{self, Cfg, Orient, Place, Spot, Widget};
use super::{Act, OnAct, Overlay, TOASTS_SHOWN, Tab, Tier, ToastKind, ease, glass};
use crate::t;
use crate::theme::*;

/// When the summon-key hint shows, and for how long.
const HINT_AT: f32 = 1.2;
const HINT_FOR: f32 = 8.;
const TOAST_W: f32 = 320.;
const CHAT_W: f32 = 300.;

fn toast_look() -> crate::inline::Look {
    crate::inline::Look::new(RUBIK, 13., 17., white_a(0.72))
}

fn face(size: u8) -> f32 {
    match size {
        0 => 28.,
        2 => 44.,
        _ => 36.,
    }
}

impl Overlay {
    /// The widgets' sizes as they'd lay out now: what `arrange` needs before drawing them.
    /// `head_w`: the roster's header (its channel's name) on one line, which the roster keeps room for.
    fn sizes(&self, layout: &layout::Layout, roster: usize, head_w: f32, toasts: usize, editing: bool, cx: &App) -> Vec<(Widget, (f32, f32))> {
        let _ = cx;
        let mut out = Vec::new();
        for w in Widget::ALL {
            let cfg = layout.get(w);
            if !cfg.on && !editing {
                continue;
            }
            let size = match w {
                Widget::Roster => {
                    let n = if editing { roster.max(3) } else { roster };
                    if n == 0 {
                        continue;
                    }
                    let f = face(cfg.size);
                    let shown = n.min(8) as f32;
                    let (w, h) = if cfg.vertical() {
                        (f + 20. + if cfg.names { 120. } else { 0. }, shown * (f + 8.) + 32.)
                    } else {
                        (shown * (f + 8.) + 20., f + 46. + if cfg.names { 16. } else { 0. })
                    };
                    (w.max(head_w), h)
                }
                Widget::Toasts => {
                    let n = if editing { toasts.max(1) } else { toasts.min(TOASTS_SHOWN) };
                    if n == 0 {
                        continue;
                    }
                    (TOAST_W, n as f32 * 70. + if toasts > TOASTS_SHOWN { 26. } else { 0. })
                }
                Widget::Chat => {
                    if !editing && layout.chat.is_none() {
                        continue;
                    }
                    (CHAT_W, 190.)
                }
            };
            out.push((w, size));
        }
        out
    }

    pub(super) fn hud(&mut self, tier: Tier, on: &OnAct, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let area = super::area(window);
        let (aw, ah) = (f32::from(area.width), f32::from(area.height));
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return div().into_any_element() };
        let premium = layout::premium();
        let layout = self.layout().effective(premium, tier.corners_only());
        let roster = app.read(cx).overlay_roster();
        self.toasts.retain(|t| t.at.elapsed() < t.kind.lasts());
        let toasts_live = if self.open || self.staging() { 0 } else { self.toasts.len() };
        let head = match &roster {
            Some((name, _)) => Some(name.clone()).filter(|n| !n.is_empty()),
            None => self.staging().then(t::overlay_voice),
        };
        let head_w = head.map_or(0., |n| {
            let style = window.text_style();
            let text = f32::from(window.text_system().shape_line(n.clone(), px(11.5), &[style.to_run(n.len())], None).width);
            // Padding, the speaker glyph and its gap; a long name still truncates past this.
            (text.ceil() + 20. + 12. + 6. + 2.).min(260.)
        });
        let sizes = self.sizes(&layout, roster.as_ref().map_or(0, |r| r.1.len()), head_w, toasts_live, self.staging(), cx);
        let placed = layout::arrange(&layout, &sizes, (aw, ah));
        self.track_snap(&layout, &sizes, (aw, ah), tier);
        let mut root = div().absolute().inset_0();
        // Editing: the spots under the widgets, the panel over them.
        let mut edit_panel = None;
        if self.staging() {
            let (backdrop, panel) = self.edit_panel(tier, &layout, premium, on, cx);
            root = root.child(backdrop);
            edit_panel = Some(panel);
        }
        if let Some(s) = self.snap.as_ref() {
            let since = s.at.elapsed().as_secs_f32();
            if since < RIPPLE_FOR {
                window.request_animation_frame();
            }
            if let Some((gx, gy)) = s.pos() {
                let a = if s.from.is_none() { ease((since / 0.12).min(1.), 0.2, 1., 0.3, 1.) } else { 1. };
                root = root.child(
                    div()
                        .absolute()
                        .left(px(gx))
                        .top(px(gy))
                        .w(px(s.size.0))
                        .h(px(s.size.1))
                        .rounded(px(14.))
                        .border_2()
                        .border_color(ta(ACCENT, 0.75))
                        .bg(ta(ACCENT, 0.08))
                        .shadow(vec![gpui::BoxShadow { color: ta(ACCENT, 0.35), offset: point(px(0.), px(0.)), blur_radius: px(22.), spread_radius: px(0.), inset: false }])
                        .opacity(a),
                );
            }
        }
        let mut next_wake: Option<Duration> = None;
        let mut wake = |d: Duration| next_wake = Some(next_wake.map_or(d, |n: Duration| n.min(d)));

        // Sharing a capture: only the chat picker shows.
        let placed = if self.sharing.is_some() { Vec::new() } else { placed };
        for (w, (x, y)) in placed {
            let cfg = layout.get(w);
            let size = sizes.iter().find(|s| s.0 == w).map(|s| s.1).unwrap_or_default();
            let (x, y) = match self.drag {
                Some((dw, grab, at)) if dw == w => (f32::from(at.x - grab.x), f32::from(at.y - grab.y)),
                _ => (x, y),
            };
            let el: Option<AnyElement> = match w {
                Widget::Roster => self.roster_widget(&cfg, roster.as_ref(), size, on, cx),
                Widget::Toasts => self.toast_widget(&cfg, &layout, on, &mut wake, cx),
                Widget::Chat => self.chat_widget(&layout, cx),
            };
            let Some(el) = el else { continue };
            // A widget shown only for the editor comes and goes with it.
            let edit_only = !cfg.on
                || match w {
                    Widget::Roster => roster.is_none(),
                    Widget::Toasts => true,
                    Widget::Chat => layout.chat.is_none(),
                };
            let k = if self.staging() && edit_only { self.edit_k } else { 1. };
            let faded = k * if !cfg.on { 0.35 } else { f32::from(cfg.opacity) / 100. };
            let holder = div().absolute().left(px(x)).top(px(y)).w(px(size.0)).opacity(faded).child(el);
            let holder: AnyElement = if self.staging() {
                let sel = self.selected == Some(w);
                let frame = self.edit_k;
                holder
                    .id(SharedString::from(format!("overlay-widget-{w:?}")))
                    .rounded(px(14.))
                    .border_2()
                    .border_dashed()
                    .border_color(if sel { ta(ACCENT, 0.9 * frame) } else { white_a(0.3 * frame) })
                    .when(self.editing, |d| d.occlude().cursor_grab())
                    .when(self.editing, |d| d.on_mouse_down(MouseButton::Left, {
                        let me = cx.entity().downgrade();
                        move |e, _, cx| {
                            cx.stop_propagation();
                            let grab = point(e.position.x - px(x), e.position.y - px(y));
                            me.update(cx, |o, cx| {
                                o.selected = Some(w);
                                o.drag = Some((w, grab, e.position));
                                cx.notify();
                            })
                            .ok();
                        }
                    }))
                    .into_any_element()
            } else {
                holder.into_any_element()
            };
            root = root.child(holder);
        }

        if let Some(panel) = edit_panel {
            root = root.child(panel);
        }
        // Custom emoji the toasts and pinned chat asked for load here: the main window may not draw.
        let (media, live) = app.read(cx).overlay_media();
        crate::media::pump(&media, cx.entity().downgrade(), live, cx);
        // Mid-drag, one layer over everything takes the pointer, wherever it goes.
        if self.drag.is_some() {
            let me = cx.entity().downgrade();
            let me_up = me.clone();
            root = root.child(
                div()
                    .id("overlay-drag")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .cursor_grabbing()
                    .on_mouse_move(move |e, _, cx| {
                        me.update(cx, |o, cx| {
                            if let Some((_, _, at)) = o.drag.as_mut() {
                                *at = e.position;
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .on_mouse_up(MouseButton::Left, move |e, _, cx| {
                        me_up.update(cx, |o, cx| o.drop_widget(e.position, tier, cx)).ok();
                    }),
            );
        }
        if let Some(hint) = self.hint.filter(|_| !self.open && !self.editing && super::summon_works()) {
            let at = hint.elapsed().as_secs_f32();
            if at < HINT_AT {
                wake(Duration::from_secs_f32(HINT_AT - at));
            } else if at < HINT_AT + HINT_FOR {
                let a = ((at - HINT_AT) / 0.3).min(1.) * ((HINT_AT + HINT_FOR - at) / 0.3).min(1.);
                if a < 1. {
                    window.request_animation_frame();
                } else {
                    wake(Duration::from_secs_f32(HINT_AT + HINT_FOR - 0.3 - at));
                }
                let v = ease(((at - HINT_AT) / 0.5).min(1.), 0.2, 1., 0.3, 1.);
                root = root.child(
                    div().absolute().bottom(px(28.)).left_0().right_0().flex().justify_center().child(
                        gpui::zoom(
                            glass(div(), 999.)
                                .id("overlay-hint")
                                .h(px(40.))
                                .px(px(14.))
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .cursor_pointer()
                                .on_click({
                                    let on = on.clone();
                                    move |_, w, cx| on(Act::Toggle, w, cx)
                                })
                                .children(super::hotkey_caps())
                                .child(div().text_size(px(13.5)).text_color(c(TEXT)).child(t::overlay_hint())),
                        )
                        .shift(0., 16. * (1. - v))
                        .opacity(a),
                    ),
                );
            }
        }
        match next_wake {
            Some(d) if d.is_zero() => window.request_animation_frame(),
            Some(d) => self.wake_in(d, cx),
            None => {}
        }
        if roster.is_some() && !self.glows_armed.get() {
            self.arm_glows(window, cx);
        }
        root.into_any_element()
    }

    /// One repaint after `d`, for the next step of something timed: nothing draws in between.
    pub(super) fn wake_in(&mut self, d: Duration, cx: &mut Context<Self>) {
        let at = Instant::now() + d;
        if self.wake.is_some_and(|w| w <= at) {
            return;
        }
        self.wake = Some(at);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(d + Duration::from_millis(4)).await;
            this.update(cx, |o, cx| {
                if o.wake.is_some_and(|w| w <= Instant::now()) {
                    o.wake = None;
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Speaking glows over the game step in the presented frame while lit, as the main window's do.
    fn arm_glows(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.glows_armed.replace(true) {
            return;
        }
        let me = cx.entity().downgrade();
        window.on_next_frame(move |window, cx| {
            let Some(o) = me.upgrade() else { return };
            o.read(cx).glows_armed.set(false);
            let lit = super::app().and_then(|a| a.upgrade()).is_some_and(|a| a.read(cx).overlay_tick_glow());
            window.present_live();
            if lit && !gpui::animations_asleep() {
                o.update(cx, |o, cx| o.arm_glows(window, cx));
            }
        });
    }

    fn roster_widget(&self, cfg: &Cfg, roster: Option<&(SharedString, Vec<crate::ui::RosterFace>)>, size: (f32, f32), on: &OnAct, cx: &mut Context<Self>) -> Option<AnyElement> {
        let app = super::app().and_then(|a| a.upgrade())?;
        let preview;
        let (name, people) = match roster {
            Some((n, p)) => (n.clone(), p.as_slice()),
            None if self.staging() => {
                let me = app.read(cx).store_ref().my_npub.clone();
                preview = vec![(me, std::rc::Rc::new(std::cell::Cell::new(0.)), false, false, None)];
                (t::overlay_voice(), preview.as_slice())
            }
            None => return None,
        };
        let f = face(cfg.size);
        let glyph = if app.read(cx).overlay_direct_call() { "ui/call.svg" } else { "icons/volume-max.svg" };
        let vertical = cfg.vertical();
        let a = app.read(cx);
        let faces = people.iter().take(8).map(|(npub, glow, muted, deaf, weak)| {
            let avatar = div()
                .relative()
                .size(px(f))
                .flex_shrink_0()
                .rounded_full()
                .child(crate::voice::glow_layer(glow.clone(), 2.5, None, npub))
                .child(a.overlay_avatar(npub, f))
                .when(*muted || *deaf, |d| {
                    d.child(
                        div()
                            .absolute()
                            .right(px(-3.))
                            .map(|d| if weak.is_some() { d.top(px(-3.)) } else { d.bottom(px(-3.)) })
                            .size(px(16.))
                            .rounded_full()
                            .bg(c(0x262626))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(svg().path(if *deaf { "icons/headphones-off.svg" } else { "icons/mic-off.svg" }).size(px(10.)).text_color(c(DANGER))),
                    )
                })
                .children(weak.clone().map(|tip| crate::ui::weak_dot(SharedString::from(format!("overlay-weak-{npub}")), tip, 11.)));
            let name = a.overlay_name(npub);
            if vertical {
                div().flex().items_center().gap(px(10.)).child(avatar).when(cfg.names, |d| d.child(div().min_w_0().truncate().text_size(px(13.)).font_weight(FontWeight::MEDIUM).text_color(c(TEXT)).child(name))).into_any_element()
            } else {
                div().flex().flex_col().items_center().gap(px(4.)).w(px(f + 6.)).child(avatar).when(cfg.names, |d| d.child(div().w_full().truncate().text_center().text_size(px(10.5)).text_color(white_a(0.75)).child(name))).into_any_element()
            }
        });
        let more = people.len().saturating_sub(8);
        let head = div()
            .id("overlay-roster-head")
            .flex()
            .items_center()
            .gap(px(6.))
            .h(px(18.))
            .text_size(px(11.5))
            .text_color(white_a(0.6))
            .cursor_pointer()
            .on_click({
                let on = on.clone();
                move |_, w, cx| {
                    on(Act::Tab(Tab::Voice), w, cx);
                    on(Act::Toggle, w, cx);
                }
            })
            .child(svg().path(glyph).size(px(12.)).text_color(c(ACCENT)))
            .child(div().truncate().child(name));
        let body = if vertical { div().flex().flex_col().gap(px(8.)) } else { div().flex().gap(px(2.)) };
        Some(
            glass(div(), 16.)
                .w(px(size.0))
                .p(px(10.))
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(head)
                .child(body.children(faces).when(more > 0, |d| d.child(div().text_size(px(12.)).text_color(white_a(0.6)).child(SharedString::from(format!("+{more}"))))))
                .into_any_element(),
        )
    }

    fn toast_widget(&self, cfg: &Cfg, _: &layout::Layout, on: &OnAct, wake: &mut impl FnMut(Duration), cx: &mut Context<Self>) -> Option<AnyElement> {
        let app = super::app().and_then(|a| a.upgrade())?;
        let from_right = matches!(cfg.place, Place::Spot(s) if s.at().0 >= 1.) || matches!(cfg.place, Place::Free(x, _) if x > 0.5);
        if self.staging() {
            return Some(self.toast_card(None, t::overlay_toast_sample_title(), t::overlay_toast_sample(), None, ToastKind::Info, 1., 0., None, cx).into_any_element());
        }
        if self.open || self.toasts.is_empty() {
            return None;
        }
        let (avatars, rich): (Vec<Option<AnyElement>>, Vec<_>) = {
            let a = app.read(cx);
            let look = toast_look();
            self.toasts
                .iter()
                .take(TOASTS_SHOWN)
                .map(|t| {
                    let rich = t.chat.as_deref().zip(t.msg.as_deref()).filter(|_| t.body.contains(':')).and_then(|(chat, msg)| a.overlay_rich(chat, msg, &t.body, &look));
                    (t.npub.as_ref().map(|n| a.overlay_avatar(n, 32.)), rich)
                })
                .unzip()
        };
        let mut col = div().flex().flex_col().gap(px(8.));
        for ((toast, avatar), rich) in self.toasts.iter().take(TOASTS_SHOWN).zip(avatars).zip(rich) {
            let age = toast.at.elapsed().as_secs_f32();
            let left = toast.kind.lasts().as_secs_f32() - age;
            let v_in = ease((age / 0.5).min(1.), 0.2, 1., 0.3, 1.);
            let v_out = (left / 0.2).clamp(0., 1.);
            if age < 0.5 || left < 0.2 {
                wake(Duration::ZERO);
            } else {
                wake(Duration::from_secs_f32((left - 0.2).max(0.)));
            }
            let act = (toast.kind == ToastKind::Voice).then(|| self.toast_unmute(toast.key, cx)).flatten();
            let card = self.toast_card(avatar, toast.title.clone(), toast.body.clone(), rich, toast.kind, v_out, (1. - v_in) * if from_right { 40. } else { -40. }, act, cx);
            let open = toast.chat.clone();
            let (key, file, kind) = (toast.key, toast.file.clone(), toast.kind);
            let on = on.clone();
            col = col.child(
                div()
                    .id(("overlay-toast", key as usize))
                    .cursor_pointer()
                    .on_click(move |_, w, cx| {
                        if kind == ToastKind::Voice {
                            on(Act::Toggle, w, cx);
                            return;
                        }
                        if let Some(file) = file.clone() {
                            on(Act::Reveal(file), w, cx);
                        }
                        if let Some(chat) = open.clone() {
                            on(Act::Tab(Tab::Chats), w, cx);
                            on(Act::Chat(chat), w, cx);
                            on(Act::Toggle, w, cx);
                        }
                        on(Act::Dismiss(key), w, cx);
                    })
                    .child(card),
            );
        }
        let more = self.toasts.len().saturating_sub(TOASTS_SHOWN);
        if more > 0 {
            col = col.child(div().h(px(18.)).px(px(10.)).text_size(px(12.)).text_color(white_a(0.65)).when(from_right, |d| d.flex().justify_end()).child(t::overlay_more_toasts(more as u32)));
        }
        Some(col.into_any_element())
    }

    #[allow(clippy::too_many_arguments)]
    /// `rich`: the body as inline atoms, when it draws custom emoji.
    pub(super) fn toast_card(&self, avatar: Option<AnyElement>, title: SharedString, body: SharedString, rich: Option<Vec<crate::inline::Atom>>, kind: ToastKind, alpha: f32, dx: f32, act: Option<AnyElement>, _: &mut Context<Self>) -> AnyElement {
        let glyph = match kind {
            ToastKind::Message => None,
            ToastKind::Invite => Some("icons/gamepad.svg"),
            ToastKind::Clip => Some("icons/video.svg"),
            ToastKind::Shot => Some("icons/overlay-capture.svg"),
            ToastKind::Info => Some("icons/info.svg"),
            ToastKind::Saving => None,
            ToastKind::Voice => Some("icons/mic-off.svg"),
        };
        let lead = avatar.unwrap_or_else(|| {
            div()
                .size(px(32.))
                .rounded(px(10.))
                .bg(white_a(0.08))
                .flex()
                .items_center()
                .justify_center()
                .children(glyph.map(|g| svg().path(g).size(px(16.)).text_color(c(TEXT))))
                .when(kind == ToastKind::Saving, |d| d.child(crate::attachments::spinner(18., 2.4, 0.9, 0.25, white_a(0.15), c(TEXT))))
                .into_any_element()
        });
        let hint = match kind {
            ToastKind::Message => Some(t::overlay_to_reply()),
            ToastKind::Invite => Some(t::overlay_to_view()),
            ToastKind::Voice => Some(t::voice_to_unmute()),
            _ => None,
        };
        let reply = hint.filter(|_| super::summon_works()).map(|h| div().flex().items_center().gap(px(4.)).mt(px(3.)).children(super::hotkey_caps()).child(div().text_size(px(11.)).text_color(white_a(0.5)).child(h)));
        gpui::zoom(
            glass(div(), 14.)
                .w(px(TOAST_W))
                .min_h(px(62.))
                .px(px(12.))
                .py(px(10.))
                .flex()
                .items_start()
                .gap(px(10.))
                .child(lead)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(div().truncate().text_size(px(13.5)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(title))
                        // Nothing to say under "Saving clip…": the title sits beside the spinner.
                        .when(kind == ToastKind::Saving, |d| d.min_h(px(32.)).justify_center())
                        .when(kind != ToastKind::Saving, |d| d.child(match rich {
                            Some(atoms) => crate::inline::inline(atoms, toast_look()).clamp(2).into_any_element(),
                            // A capture's body is its file's name: one line.
                            None if matches!(kind, ToastKind::Clip | ToastKind::Shot) => div().truncate().text_size(px(13.)).line_height(px(17.)).text_color(white_a(0.72)).child(body).into_any_element(),
                            None => div().text_size(px(13.)).line_height(px(17.)).text_color(white_a(0.72)).line_clamp(2).child(body).into_any_element(),
                        }))
                        .children(act.map(|a| div().flex().child(a)))
                        .children(reply),
                ),
        )
        .shift(dx, 0.)
        .opacity(alpha)
        .into_any_element()
    }

    /// The pinned chat: its last few lines, read-only; Shift ` answers.
    fn chat_widget(&self, layout: &layout::Layout, cx: &mut Context<Self>) -> Option<AnyElement> {
        let app = super::app().and_then(|a| a.upgrade())?;
        let a = app.read(cx);
        let chat = layout.chat.clone().or_else(|| self.staging().then(|| self.chat.clone()).flatten());
        let look = crate::inline::Look::new(RUBIK, 12.5, 17., white_a(0.85));
        let (title, lines) = match &chat {
            Some(chat) => {
                let (_, name, _, _) = a.overlay_chat_head(chat);
                (name, a.overlay_tail(chat, 4, &look))
            }
            None => (t::overlay_chats(), Vec::new()),
        };
        let rows = lines.into_iter().map(|(who, atoms)| {
            let name = crate::inline::Atom::Text { text: SharedString::from(format!("{}: ", a.overlay_name(&who))), look: look.clone(), kind: crate::inline::Kind::Plain };
            div()
                .flex()
                .items_start()
                .gap(px(8.))
                .child(a.overlay_avatar(&who, 20.))
                .child(div().flex_1().min_w_0().child(crate::inline::inline(std::iter::once(name).chain(atoms).collect::<Vec<_>>(), look.clone()).clamp(2)))
        });
        Some(
            glass(div(), 16.)
                .w(px(CHAT_W))
                .h(px(190.))
                .p(px(12.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .overflow_hidden()
                .child(div().flex().items_center().gap(px(6.)).text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(white_a(0.7)).child(svg().path("icons/chats.svg").size(px(13.)).text_color(white_a(0.7))).child(div().truncate().child(title)))
                .child(div().flex_1().min_h_0().flex().flex_col().justify_end().gap(px(6.)).children(rows))
                .into_any_element(),
        )
    }

    /// Edit layout: the twelve spots (drawn under the widgets), and the panel over them with each
    /// widget's switch and (Full Premium) its look.
    fn edit_panel(&self, tier: Tier, layout: &layout::Layout, premium: bool, on: &OnAct, cx: &mut Context<Self>) -> (AnyElement, AnyElement) {
        let _ = cx;
        let area = self.area;
        let (aw, ah) = (f32::from(area.width), f32::from(area.height));
        let target = self.snap.as_ref().filter(|s| s.to.is_some()).map(|s| (s.spot, s.at.elapsed().as_secs_f32()));
        let big = self.drag.is_some_and(|(w, ..)| w.big());
        let spots = Spot::all().filter(|s| !tier.corners_only() || s.is_corner()).map(|s| {
            let (fx, fy) = s.at();
            let (x, y) = (layout::MARGIN + fx * (aw - 2. * layout::MARGIN), layout::MARGIN + fy * (ah - 2. * layout::MARGIN));
            let dot = div().absolute().left(px(x - 9.)).top(px(y - 9.)).size(px(18.)).rounded_full().border_2();
            match target.filter(|(t, _)| *t == s) {
                Some((_, since)) => {
                    let k = (since / RIPPLE_FOR).min(1.);
                    let r = 9. + 18. * ease(k, 0.2, 1., 0.3, 1.);
                    dot.border_color(ta(ACCENT, 1.))
                        .bg(ta(ACCENT, 0.9))
                        .shadow(vec![gpui::BoxShadow { color: ta(ACCENT, 0.7), offset: point(px(0.), px(0.)), blur_radius: px(14.), spread_radius: px(0.), inset: false }])
                        .child(div().absolute().left(px(7. - r)).top(px(7. - r)).size(px(2. * r)).rounded_full().border_2().border_color(ta(ACCENT, 0.8)).opacity(1. - k))
                }
                None => dot.border_dashed().border_color(white_a(if big && !s.is_corner() { 0.15 } else { 0.45 })),
            }
        });
        let row = |w: Widget, label: SharedString| {
            let cfg = layout.get(w);
            let locked = w.pinned_only() && !premium;
            let sel = self.selected == Some(w);
            div()
                .id(SharedString::from(format!("overlay-el-{w:?}")))
                .h(px(40.))
                .px(px(10.))
                .rounded(px(10.))
                .flex()
                .items_center()
                .gap(px(10.))
                .cursor_pointer()
                .when(sel, |d| d.bg(white_a(0.08)))
                .on_click({
                    let on = on.clone();
                    move |_, w_, cx| on(Act::Select(Some(w)), w_, cx)
                })
                .child(div().flex_1().text_size(px(14.)).text_color(c(TEXT)).child(label))
                .child(if locked {
                    div()
                        .id(SharedString::from(format!("overlay-el-lock-{w:?}")))
                        .cursor_pointer()
                        .on_click({
                            let on = on.clone();
                            move |_, w_, cx| on(Act::Lock(true), w_, cx)
                        })
                        .child(svg().path("icons/lock.svg").size(px(14.)).text_color(white_a(0.5)))
                        .into_any_element()
                } else {
                    super::hub::switch(SharedString::from(format!("overlay-el-on-{w:?}")), cfg.on, Act::Show(w), on).into_any_element()
                })
        };
        let scope_own = self.own_layout();
        let scope = div()
            .flex()
            .p(px(3.))
            .gap(px(2.))
            .rounded(px(10.))
            .bg(ca(0, 0, 0, 0.35))
            .children([(false, t::overlay_all_games()), (true, t::overlay_this_game())].into_iter().map(|(own, label)| {
                let sel = own == scope_own;
                let on = on.clone();
                div()
                    .id(SharedString::from(format!("overlay-scope-{own}")))
                    .flex_1()
                    .h(px(28.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.))
                    .text_size(px(12.5))
                    .cursor_pointer()
                    .when(sel, |d| d.bg(white_a(0.12)).text_color(c(0xffffff)))
                    .when(!sel, |d| d.text_color(white_a(0.55)))
                    .on_click(move |_, w, cx| on(Act::Scope(own), w, cx))
                    .child(label)
            }));
        let inspector = self.selected.map(|w| {
            let cfg = layout.get(w);
            if !premium {
                return div()
                    .id("overlay-inspector-lock")
                    .p(px(10.))
                    .rounded(px(12.))
                    .bg(white_a(0.04))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .cursor_pointer()
                    .on_click({
                        let on = on.clone();
                        move |_, w_, cx| on(Act::Lock(true), w_, cx)
                    })
                    .child(svg().path("icons/lock.svg").size(px(14.)).text_color(c(ACCENT)))
                    .child(div().flex_1().text_size(px(12.5)).line_height(px(17.)).text_color(white_a(0.7)).child(t::overlay_inspector_locked()))
                    .into_any_element();
            }
            let seg = |id: &'static str, items: Vec<(SharedString, bool, Cfg)>| {
                div().flex().p(px(3.)).gap(px(2.)).rounded(px(10.)).bg(ca(0, 0, 0, 0.35)).children(items.into_iter().enumerate().map(move |(i, (label, sel, next))| {
                    let on = on.clone();
                    div()
                        .id((id, i))
                        .flex_1()
                        .h(px(26.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(8.))
                        .text_size(px(12.))
                        .cursor_pointer()
                        .when(sel, |d| d.bg(white_a(0.12)).text_color(c(0xffffff)))
                        .when(!sel, |d| d.text_color(white_a(0.55)))
                        .on_click(move |_, win, cx| on(Act::Set(w, next), win, cx))
                        .child(label)
                }))
            };
            let mut col = div().flex().flex_col().gap(px(8.));
            if w == Widget::Roster {
                col = col.child(seg(
                    "overlay-orient",
                    vec![
                        (t::overlay_auto(), cfg.orient == Orient::Auto, Cfg { orient: Orient::Auto, ..cfg }),
                        (t::overlay_vertical(), cfg.orient == Orient::Vertical, Cfg { orient: Orient::Vertical, ..cfg }),
                        (t::overlay_horizontal(), cfg.orient == Orient::Horizontal, Cfg { orient: Orient::Horizontal, ..cfg }),
                    ],
                ));
                col = col.child(seg("overlay-size", (0..3u8).map(|s| (SharedString::from(["S", "M", "L"][s as usize]), cfg.size == s, Cfg { size: s, ..cfg })).collect()));
                col = col.child(seg("overlay-names", vec![(t::overlay_names_on(), cfg.names, Cfg { names: true, ..cfg }), (t::overlay_names_off(), !cfg.names, Cfg { names: false, ..cfg })]));
            }
            col = col.child(seg("overlay-opacity", [100u8, 80, 60, 40].into_iter().map(|o| (SharedString::from(format!("{o}%")), cfg.opacity == o, Cfg { opacity: o, ..cfg })).collect()));
            col.into_any_element()
        });
        // A narrow game gets a sheet along its bottom edge that folds to its header, so the
        // widgets it would cover stay in reach.
        let sheet = tier.corners_only();
        let folded = sheet && (self.edit_folded || self.drag.is_some());
        let fold = crate::kit::ease(format!("ov-edit-fold:{}", self.game.label).into(), if folded { 0. } else { 1. }, 0.22, crate::kit::css_ease());
        let done = {
            let on = on.clone();
            div()
                .id("overlay-edit-done")
                .h(px(30.))
                .px(px(12.))
                .flex()
                .items_center()
                .rounded(px(9.))
                .bg(c(ACCENT))
                .text_color(c(0x000000))
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .cursor_pointer()
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    on(Act::Edit(false), w, cx)
                })
                .child(t::overlay_done())
        };
        let title = div()
            .id("overlay-edit-head")
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(div().text_size(px(16.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(t::overlay_edit_layout()))
            .when(sheet, |d| {
                let on = on.clone();
                let unfolded = !self.edit_folded;
                d.cursor_pointer()
                    .on_click(move |_, w, cx| on(Act::EditFold(unfolded), w, cx))
                    .child(svg().path("icons/chevron-down.svg").size(px(14.)).text_color(white_a(0.6)).with_transformation(gpui::Transformation::rotate(gpui::radians(std::f32::consts::PI * (1. - fold)))))
            });
        let body = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(scope)
            .child(super::label(t::overlay_elements()))
            .child(row(Widget::Roster, t::overlay_voice()))
            .child(row(Widget::Toasts, t::overlay_notifications()))
            .child(row(Widget::Chat, t::overlay_pinned_chat()))
            .children(inspector)
            .child(super::label(t::overlay_background()))
            .child(backdrop_slider(true, self.backdrop().blur, self.bg_drag.clone(), on))
            .child(backdrop_slider(false, self.backdrop().opacity, self.bg_drag.clone(), on))
            .child(div().pt(px(4.)).text_size(px(12.)).line_height(px(16.)).text_color(white_a(0.45)).child(if premium { t::overlay_drag_free() } else { t::overlay_drag_spots() }));
        let body = if sheet {
            div().max_h(px((ah * 0.6) * fold)).overflow_hidden().opacity(fold).child(div().id("overlay-edit-body").max_h(px(ah * 0.6)).overflow_y_scroll().child(body)).into_any_element()
        } else {
            body.into_any_element()
        };
        let panel = glass(div(), 20.)
            .id("overlay-edit-panel")
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .w(px(if sheet { (aw - 24.).min(380.) } else { 280. }))
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(8. * if sheet { fold } else { 1. }))
            .child(div().flex().items_center().gap(px(10.)).child(title).child(done))
            .child(body);
        let k = self.edit_k;
        let a = self.backdrop().veil();
        // With the hub's veil fading the other way, the two together hold the shade steady.
        let veil = if self.open || self.closing().is_some() { 1. - (1. - a) / (1. - a * (1. - k)).max(1e-3) } else { a * k };
        let backdrop = div()
            .id("overlay-edit")
            .absolute()
            .inset_0()
            .bg(ca(0, 0, 0, veil.clamp(0., 1.)))
            .when(self.editing, |d| {
                let on = on.clone();
                d.occlude().on_mouse_down(MouseButton::Left, move |_, w, cx| on(Act::Select(None), w, cx))
            })
            .child(div().absolute().inset_0().opacity(k).children(spots))
            .into_any_element();
        let edge = if sheet { 1. } else { -1. };
        let panel = gpui::zoom(panel).origin(0.5, if sheet { 1. } else { 0. }).scale(0.94 + 0.06 * k).shift(0., edge * 12. * (1. - k)).opacity(k);
        let panel = div().absolute().left_0().right_0().flex().justify_center().map(|d| if sheet { d.bottom(px(12.)) } else { d.top(px(16.)) }).child(panel).into_any_element();
        (backdrop, panel)
    }

    /// Keeps `snap` on the dragged widget's landing place, gliding between spots.
    fn track_snap(&mut self, layout: &layout::Layout, sizes: &[(Widget, (f32, f32))], area: (f32, f32), tier: Tier) {
        let Some((w, grab, at)) = self.drag else {
            self.snap = None;
            return;
        };
        let size = sizes.iter().find(|s| s.0 == w).map_or((200., 120.), |s| s.1);
        let origin = (f32::from(at.x - grab.x), f32::from(at.y - grab.y));
        let (spot, snaps) = snap_for(w, origin, size, area, tier);
        // Arranged with the others, so a shared spot shows where the stack puts it.
        let to = snaps.then(|| {
            let mut moved = layout.clone();
            let mut cfg = moved.get(w);
            cfg.place = Place::Spot(spot);
            moved.set(w, cfg);
            layout::arrange(&moved, sizes, area).into_iter().find(|p| p.0 == w).map_or_else(|| layout::place_one(spot, size, area), |p| p.1)
        });
        if self.snap.as_ref().is_some_and(|s| s.to == to && (to.is_none() || s.spot == spot)) {
            return;
        }
        let from = self.snap.as_ref().and_then(Snap::pos);
        self.snap = Some(Snap { spot, to, from, size, at: Instant::now() });
    }

    /// A dragged widget let go: free accounts land on the nearest spot, Full Premium anywhere,
    /// still snapping when it ends near one.
    fn drop_widget(&mut self, at: Point<Pixels>, tier: Tier, cx: &mut Context<Self>) {
        let Some((w, grab, _)) = self.drag.take() else { return };
        let area = (f32::from(self.area.width), f32::from(self.area.height));
        let size = match self.snap.take() {
            Some(s) => s.size,
            None => {
                let layout = self.layout().effective(layout::premium(), tier.corners_only());
                self.sizes(&layout, 3, 0., 1, true, cx).iter().find(|s| s.0 == w).map_or((200., 120.), |s| s.1)
            }
        };
        let origin = (f32::from(at.x - grab.x), f32::from(at.y - grab.y));
        let (spot, snaps) = snap_for(w, origin, size, area, tier);
        let mut cfg = self.layout().get(w);
        cfg.place = if snaps {
            Place::Spot(spot)
        } else {
            let (x, y) = layout::clamp(origin, size, area);
            Place::Free(x / area.0, y / area.1)
        };
        self.set_cfg(w, cfg);
        cx.notify();
    }
}

/// How close to a spot a Full Premium drop still snaps to it.
const SNAP_NEAR: f32 = 48.;
/// The landing preview's glide from one spot to the next.
const GHOST_GLIDE: f32 = 0.16;
/// The lit spot's ripple.
const RIPPLE_FOR: f32 = 0.45;

/// Where a dragged widget will land: shown before the drop, so a snap is never a surprise.
pub(crate) struct Snap {
    spot: Spot,
    /// Its top left once dropped; None when it stays where it is let go (Full Premium, off a spot).
    to: Option<(f32, f32)>,
    /// Where the preview was when the target last moved, to glide from.
    from: Option<(f32, f32)>,
    size: (f32, f32),
    at: Instant,
}

impl Snap {
    fn pos(&self) -> Option<(f32, f32)> {
        let to = self.to?;
        let Some(from) = self.from else { return Some(to) };
        let e = ease((self.at.elapsed().as_secs_f32() / GHOST_GLIDE).min(1.), 0.2, 1., 0.3, 1.);
        Some((from.0 + (to.0 - from.0) * e, from.1 + (to.1 - from.1) * e))
    }
}

/// The spot `w` dragged to `origin` goes to, and whether it snaps there: free accounts always do,
/// Full Premium only near it.
fn snap_for(w: Widget, origin: (f32, f32), size: (f32, f32), area: (f32, f32), tier: Tier) -> (Spot, bool) {
    let spot = Spot::nearest(origin, size, area, tier.corners_only() || w.big());
    let at = layout::place_one(spot, size, area);
    (spot, !layout::premium() || (at.0 - origin.0).hypot(at.1 - origin.1) < SNAP_NEAR)
}

/// A Background slider in Edit layout: the game's blur in px, or its opacity in percent. The
/// game follows while it moves; the value is kept once it's let go.
fn backdrop_slider(blur: bool, value: u8, dragging: std::rc::Rc<std::cell::Cell<Option<bool>>>, on: &OnAct) -> AnyElement {
    use crate::kit::Tipped as _;
    use gpui::{Bounds, Corners, MouseDownEvent, MouseMoveEvent, MouseUpEvent, canvas, fill, size};
    let (lo, hi) = if blur { layout::Backdrop::BLUR } else { layout::Backdrop::OPACITY };
    let pct = (value.saturating_sub(lo) as f32 / (hi - lo) as f32).clamp(0., 1.);
    let label = if blur { t::wallpaper_blur() } else { t::overlay_game_opacity() };
    let shown = if blur { format!("{value} px") } else { format!("{value}%") }; // i18n-exempt: units
    let keys = on.clone();
    let on = on.clone();
    div()
        .id(if blur { "overlay-bg-blur" } else { "overlay-bg-opacity" })
        .as_slider(label.clone(), shown.clone(), pct)
        .slider_keys(pct, if blur { 1. } else { 5. } / (hi - lo) as f32, move |f, w, cx| {
            keys(Act::Backdrop(blur, (lo as f32 + f * (hi - lo) as f32).round() as u8), w, cx);
            keys(Act::BackdropSave, w, cx);
        })
        .h(px(36.))
        .px(px(10.))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(div().w(px(64.)).flex_shrink_0().text_size(px(13.5)).text_color(white_a(0.8)).child(label))
        .child(
            canvas(
                move |b, window, _| window.insert_hitbox(b, gpui::HitboxBehavior::Normal),
                move |b: Bounds<Pixels>, hitbox, window, _| {
                    let (x, w) = (f32::from(b.origin.x), f32::from(b.size.width));
                    let mid = f32::from(b.origin.y) + f32::from(b.size.height) / 2.;
                    let rtl = gpui::layout_rtl();
                    let track = Bounds::new(point(px(x), px(mid - 3.)), size(px(w), px(6.)));
                    window.paint_quad(fill(track, white_a(0.1)).corner_radii(Corners::all(px(3.))));
                    if pct > 0. {
                        let lit_x = if rtl { x + w * (1. - pct) } else { x };
                        window.paint_quad(fill(Bounds::new(point(px(lit_x), track.origin.y), size(px(w * pct), px(6.))), c(PRIMARY)).corner_radii(Corners::all(px(3.))));
                    }
                    let along = if rtl { 1. - pct } else { pct };
                    let at = x + 7. + along * (w - 14.);
                    window.paint_quad(fill(Bounds::new(point(px(at - 7.), px(mid - 7.)), size(px(14.), px(14.))), gpui::white()).corner_radii(Corners::all(px(7.))));
                    window.set_cursor_style(gpui::CursorStyle::PointingHand, &hitbox);
                    let value_at = move |px_x: Pixels| (lo as f32 + crate::kit::track_frac(b, px_x, px(7.)) * (hi - lo) as f32).round() as u8;
                    {
                        let (on, dragging, hitbox) = (on.clone(), dragging.clone(), hitbox.clone());
                        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                            if phase.bubble() && e.button == MouseButton::Left && hitbox.is_hovered(window) {
                                dragging.set(Some(blur));
                                cx.stop_propagation();
                                on(Act::Backdrop(blur, value_at(e.position.x)), window, cx);
                            }
                        });
                    }
                    {
                        let (on, dragging) = (on.clone(), dragging.clone());
                        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                            if phase.bubble() && dragging.get() == Some(blur) && e.dragging() {
                                on(Act::Backdrop(blur, value_at(e.position.x)), window, cx);
                            }
                        });
                    }
                    let (on, dragging) = (on.clone(), dragging.clone());
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                        if phase.bubble() && dragging.get() == Some(blur) {
                            dragging.set(None);
                            on(Act::BackdropSave, window, cx);
                        }
                    });
                },
            )
            .flex_1()
            .h(px(18.)),
        )
        .child(div().w(px(44.)).flex_shrink_0().text_size(px(12.5)).text_color(white_a(0.55)).flex().justify_end().child(shown))
        .into_any_element()
}

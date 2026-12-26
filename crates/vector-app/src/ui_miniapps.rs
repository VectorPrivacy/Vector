//! The composer's Mini Apps view (`AttachmentPanel` + `MiniAppsGrid`) and the launch dialog.

use std::path::PathBuf;

use gpui::{Focusable, AnyElement, Context, Entity, FontWeight, ObjectFit, SharedString, Window, div, prelude::*, px, svg};
use crate::kit::Tipped as _;
use crate::pic::img;

use super::{VectorApp, backend};
use crate::composer::{CancelInput, InputChanged, TextInput};
use crate::t;
use crate::theme::*;

/// An app in the grid, as history keeps it.
#[derive(Clone, PartialEq)]
pub(super) struct GridApp {
    pub name: String,
    pub src: String,
    pub icon: Option<PathBuf>,
    pub categories: String,
    pub last: i64,
    /// Its App Store id, which keys its permission prompt.
    pub market: Option<String>,
}

impl GridApp {
    /// `isMiniAppGame`: untagged counts as a game.
    fn game(&self) -> bool {
        let cats: Vec<String> = self
            .categories
            .split(',')
            .map(|c| c.trim().to_lowercase())
            .filter(|c| !c.is_empty())
            .collect();
        cats.is_empty() || cats.iter().any(|c| c == "game") || !cats.iter().any(|c| c == "app")
    }
}

pub(super) struct MiniPanel {
    search: Entity<TextInput>,
    apps: Vec<GridApp>,
    loaded: bool,
    pub(super) opened: web_time::Instant,
    /// `editMode`: the grid wobbles and each app grows a delete badge.
    edit: Option<web_time::Instant>,
    /// The click that ends the hold which started edit mode.
    just: bool,
    hold: Option<gpui::Task<()>>,
    pub(super) pivx_hidden: bool,
}

const PIVX_HIDDEN: &str = "pivx_hidden";

pub(super) struct Launch {
    pub app: GridApp,
}

const GAP: f32 = 12.;

impl VectorApp {
    /// `showAttachmentPanelMiniApps`.
    pub(super) fn show_miniapps(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let search = cx.new(|cx| {
            TextInput::localised(t::search, cx).with_look(crate::composer::Look {
                family: INTER,
                size: px(13.),
                line_height: px(16.),
                weight: FontWeight::NORMAL,
                color: white_a(0.9),
                placeholder: white_a(0.5),
                ..Default::default()
            })
        });
        cx.subscribe(&search, |_, _, _: &InputChanged, cx| cx.notify()).detach();
        cx.subscribe(&search, |app, _, _: &CancelInput, cx| {
            app.mini = None;
            cx.notify();
        })
        .detach();
        window.focus(&search.read(cx).focus_handle(cx), cx);
        // The history is one query once icons are known: wait for it so the grid opens whole.
        let mut read = self.live.then(|| backend::run(read_grid()));
        let landed = read.as_mut().and_then(|rx| crate::kit::recv_until(rx, web_time::Instant::now() + super::OPEN_HOLD));
        let late = landed.is_none();
        let (apps, pivx_hidden, loaded) = match landed {
            Some((apps, hidden)) => (apps, hidden, true),
            None => match grid_memo().last.lock().unwrap_or_else(|e| e.into_inner()).clone() {
                Some((apps, hidden)) => (apps, hidden, true),
                None => (Vec::new(), false, !self.live),
            },
        };
        self.mini = Some(MiniPanel {
            search,
            apps,
            loaded,
            opened: web_time::Instant::now(),
            edit: None,
            just: false,
            hold: None,
            pivx_hidden,
        });
        // Icon decodes land in the first frame.
        cx.hold_next_frame(super::OPEN_HOLD);
        if let Some(rx) = read.filter(|_| late) {
            self.await_grid(rx, cx);
        }
        cx.notify();
    }

    /// A read the open didn't wait out: it replaces the grid only if it differs.
    fn await_grid(&mut self, rx: futures::channel::oneshot::Receiver<(Vec<GridApp>, bool)>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let Ok((apps, hidden)) = rx.await else { return };
            this.update(cx, |this, cx| {
                if let Some(m) = this.mini.as_mut() {
                    if !m.loaded || m.apps != apps || m.pivx_hidden != hidden {
                        m.apps = apps;
                        m.pivx_hidden = hidden;
                        m.loaded = true;
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// The grid's icons resolved after login settles, so the first open is one query.
    pub(super) fn prefetch_mini_grid(&mut self, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        cx.spawn(async move |_, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(4)).await;
            let _ = backend::run(read_grid()).await;
        })
        .detach();
    }
    fn mini_animating(&self) -> bool {
        self.mini.as_ref().is_some_and(|m| m.edit.is_some() || m.opened.elapsed().as_secs_f32() < 0.3 + (m.apps.len() + 2) as f32 * stagger_step(m.apps.len() + 2))
    }

    /// A removable tile: hold for edit mode, then a delete badge.
    fn editable(
        &self,
        tile: gpui::Stateful<gpui::Div>,
        name: String,
        pivx: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let editing = self.mini.as_ref().is_some_and(|m| m.edit.is_some());
        // A touch screen never presses a button down while held: its hold arrives as a right click.
        tile.on_mouse_down(gpui::MouseButton::Right, cx.listener(|app, _, _, cx| app.start_grid_edit(false, cx)))
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(|app, _, _, cx| {
                let Some(m) = app.mini.as_mut() else { return };
                if m.edit.is_some() {
                    return;
                }
                m.hold = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
                    this.update(cx, |app, cx| app.start_grid_edit(true, cx)).ok();
                }));
            }),
        )
        // Capture phase: the tile's own click stops propagation before a bubble-phase mouse up runs.
        .capture_any_mouse_up(cx.listener(|app, _, _, _| app.cancel_hold()))
        .on_mouse_up_out(gpui::MouseButton::Left, cx.listener(|app, _, _, _| app.cancel_hold()))
        .on_scroll_wheel(cx.listener(|app, _, _, _| app.cancel_hold()))
        .when(editing, |d| {
            d.child(
                div()
                    .id(SharedString::from(format!("mini-del-{name}")))
                    .absolute()
                    .top(px(-6.))
                    .right(px(-6.))
                    .size(px(20.))
                    .rounded_full()
                    .bg(c(0xe53935))
                    .hover(|s| s.bg(c(0xc62828)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .child(svg().path("icons/x.svg").size(px(12.)).text_color(c(0xffffff)))
                    .on_click(cx.listener(move |app, _, window, cx| {
                        cx.stop_propagation();
                        if let Some(m) = app.mini.as_mut() {
                            m.just = false;
                        }
                        let mut p = crate::kit::Popup::notice(t::miniapp_remove_title());
                        p.text = Some(
                            t::miniapp_remove_text(name.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")),
                        );
                        p.confirm = t::dialog_confirm();
                        p.cancel = Some(t::dialog_cancel());
                        app.ask(p, super::PopupAct::RemoveMiniApp { name: name.clone(), pivx }, window, cx);
                    })),
            )
        })
    }

    /// A click in the grid while editing ends edit mode, except the hold's own release.
    fn edit_click(&mut self, cx: &mut Context<Self>) -> bool {
        self.cancel_hold();
        let Some(m) = self.mini.as_mut() else { return false };
        if m.edit.is_none() {
            return false;
        }
        if std::mem::take(&mut m.just) {
            return true;
        }
        self.end_edit(cx);
        true
    }

    /// `held`: a button is still down, and its release must not end edit mode.
    fn start_grid_edit(&mut self, held: bool, cx: &mut Context<Self>) {
        let covered = self.launch.is_some() || self.popup.is_some();
        if let Some(m) = self.mini.as_mut().filter(|m| !covered && m.edit.is_none()) {
            m.hold = None;
            m.edit = Some(web_time::Instant::now());
            m.just = held;
            cx.notify();
        }
    }

    fn cancel_hold(&mut self) {
        if let Some(m) = self.mini.as_mut() {
            m.hold = None;
        }
    }

    fn end_edit(&mut self, cx: &mut Context<Self>) {
        if let Some(m) = self.mini.as_mut() {
            m.edit = None;
            m.just = false;
            cx.notify();
        }
    }

    fn set_pivx_hidden(&mut self, hidden: bool, cx: &mut Context<Self>) {
        if let Some(m) = self.mini.as_mut() {
            m.pivx_hidden = hidden;
        }
        backend::device::set(PIVX_HIDDEN, hidden.to_string());
        cx.notify();
    }

    /// `removeGridApp`, once confirmed. `keep_edit` (Shift held) leaves edit mode open for the next.
    pub(super) fn remove_miniapp(&mut self, name: String, pivx: bool, keep_edit: bool, cx: &mut Context<Self>) {
        if !keep_edit {
            self.end_edit(cx);
        }
        if pivx {
            self.set_pivx_hidden(true, cx);
            return;
        }
        if let Some(m) = self.mini.as_mut() {
            m.apps.retain(|a| a.name != name);
        }
        if let Some((apps, _)) = grid_memo().last.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            apps.retain(|a| a.name != name);
        }
        if self.live {
            let _ = backend::run(async move { vector_core::db::miniapps::remove_miniapp_from_history(&name) });
        }
    }

    /// `#attachment-panel-miniapps-view`: Back and search over the grid.
    pub(super) fn miniapps_view(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let m = self.mini.as_ref()?;
        // Asked by the view that draws the grid: a frame asked by the root replays this pane unmoved.
        if self.mini_animating() {
            window.request_slide_frame();
        }
        let query = m.search.read(cx).text().trim().to_lowercase();
        let searching = !query.is_empty();
        let step = stagger_step(m.apps.len() + 2);
        let t = |i: usize| ((m.opened.elapsed().as_secs_f32() - i as f32 * step) / 0.3).clamp(0., 1.);
        let tile = |i: usize, id: SharedString, face: AnyElement, label: SharedString, store: bool| {
            let it = t(i);
            let pivx = id.as_ref() == "mini-pivx";
            let wob = m.edit.filter(|_| !store).map_or(0., |at| {
                let ph = (at.elapsed().as_secs_f32() / 0.12 + (i % 2) as f32 * 0.5) % 2.;
                if ph < 1. { ph * 2. - 1. } else { 3. - ph * 2. }
            });
            div()
                .id(id.clone())
                .relative()
                .left(px(-10. * (1. - it) + wob))
                .top(px(-0.5 * wob))
                .opacity(it)
                .w(px(64.))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(4.))
                .cursor_pointer()
                .group(id.clone())
                .child(
                    div()
                        .size(px(58.))
                        .rounded(px(12.))
                        .overflow_hidden()
                        .map(|d| match (store, pivx) {
                            (true, _) => d.bg(c(0x131313)),
                            (_, true) => d.bg(gpui::linear_gradient(
                                180.,
                                gpui::linear_color_stop(c(0x452568), 0.),
                                gpui::linear_color_stop(c(0x110b1b), 1.),
                            )),
                            _ => d.bg(white_a(0.1)),
                        })
                        .border_1()
                        .border_color(if store { c(crate::theme::ACCENT) } else { gpui::transparent_black() })
                        .group_hover(id, |s| s.bg(white_a(0.18)).border_color(c(PRIMARY)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(face),
                )
                .child(
                    div()
                        .max_w(px(64.))
                        .text_size(px(11.))
                        .line_height(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(white_a(0.7))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_ellipsis()
                        .child(label),
                )
        };
        let glyph = |path: &'static str, size: f32| svg().path(path).size(px(size)).text_color(white_a(0.7)).into_any_element();
        let mut tiles: Vec<AnyElement> = Vec::new();
        if !searching {
            tiles.push(
                tile(0, "mini-nexus".into(), svg().path("icons/nexus.svg").size(px(26.)).text_color(c(PRIMARY)).into_any_element(), t::store_title(), true)
                    .on_click(cx.listener(|app, _, window, cx| app.show_nexus(Some(crate::nexus::View::Discover), window, cx)))
                    .into_any_element(),
            );
        }
        let shown: Vec<GridApp> = m
            .apps
            .iter()
            .filter(|a| !searching || a.name.to_lowercase().contains(&query))
            .cloned()
            .collect();
        for (k, a) in shown.iter().enumerate() {
            let face = match &a.icon {
                Some(p) => crate::pic::img_face(p.clone(), 58.).size_full().rounded(px(12.)).object_fit(ObjectFit::Cover).into_any_element(),
                None => glyph("icons/play.svg", 22.),
            };
            let app = a.clone();
            let t = tile(k + 1, SharedString::from(format!("mini-app-{k}")), face, a.name.clone().into(), false);
            tiles.push(
                self.editable(t, a.name.clone(), false, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if this.edit_click(cx) {
                            return;
                        }
                        this.launch = Some(Launch { app: app.clone() });
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        // i18n-exempt: English search alias, alongside the translated name
        let pivx_match = "pivx".contains(&query) || "pivx keys".contains(&query) || t::oldwallet_tile().to_lowercase().contains(&query);
        if self.store.borrow().old_wallet && if m.pivx_hidden { searching && pivx_match } else { !searching || pivx_match } {
            let i = tiles.len();
            let t = tile(i, "mini-pivx".into(), img("icons/pivx.svg").size(px(38.)).into_any_element(), "PIVX".into(), false);
            let t = if m.pivx_hidden { t } else { self.editable(t, t::oldwallet_tile().into(), true, cx) };
            tiles.push(
                t.on_click(cx.listener(|app, _, _, cx| {
                    cx.stop_propagation();
                    if app.edit_click(cx) {
                        return;
                    }
                    if app.mini.as_ref().is_some_and(|m| m.pivx_hidden) {
                        app.set_pivx_hidden(false, cx);
                        let mut p = crate::kit::Popup::notice(t::oldwallet_restored());
                        p.text = Some(t::oldwallet_restored_text());
                        p.icon = None;
                        app.popup = Some((p, super::PopupAct::Notice));
                        cx.notify();
                        return;
                    }
                    app.show_old_wallet(cx)
                }))
                .into_any_element(),
            );
        }
        let empty = m.loaded && m.apps.is_empty() && !searching;
        let none_found = searching && shown.is_empty();
        let topbar = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .w_full()
            .child(
                div()
                    .id("mini-back")
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(4.))
                    .pl(px(10.))
                    .pr(px(14.))
                    .py(px(6.))
                    .rounded(px(20.))
                    .bg(c(PRIMARY))
                    .cursor_pointer()
                    .on_click(cx.listener(|app, _, _, cx| {
                        app.mini = None;
                        cx.notify();
                    }))
                    .child(svg().path("icons/chevron-double-left.svg").size(px(20.)).text_color(c(0x000000)))
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(0x000000))
                            .child(t::miniapp_back()),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(12.))
                    .py(px(6.))
                    .rounded(px(20.))
                    .bg(white_a(0.08))
                    .border_1()
                    .border_color(white_a(0.1))
                    .child(svg().path("icons/search.svg").size(px(16.)).text_color(c(PRIMARY)))
                    .child(div().flex_1().child(m.search.clone())),
            );
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .w_full()
                .child(topbar)
                .child(
                    div()
                        .id("miniapps-grid")
                        .on_click(cx.listener(|app, _, _, cx| {
                            app.edit_click(cx);
                        }))
                        .on_mouse_down_out(cx.listener(|app, _, _, cx| {
                            if app.popup.is_none() && app.mini.as_ref().is_some_and(|m| m.edit.is_some() && !m.just) {
                                app.end_edit(cx);
                            }
                        }))
                        .max_h(px(195.))
                        .overflow_y_scroll()
                        .pt(px(6.))
                        .pr(px(6.))
                        .pl(px(1.))
                        .pb(px(1.))
                        .flex()
                        .flex_wrap()
                        .gap(px(GAP))
                        .children(tiles)
                        .when(empty, |d| {
                            d.child(
                                div()
                                    .w_full()
                                    .p(px(16.))
                                    .flex()
                                    .justify_center()
                                    .text_size(px(12.))
                                    .text_color(white_a(0.5))
                                    .child(t::miniapp_no_recent()),
                            )
                        })
                        .when(none_found, |d| {
                            d.child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap(px(4.))
                                    .py(px(12.))
                                    .text_size(px(13.))
                                    .text_color(white_a(0.6))
                                    .child(t::miniapp_none_found())
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(white_a(0.4))
                                            .child(t::miniapp_none_found_hint()),
                                    ),
                            )
                        }),
                )
                .into_any_element(),
        )
    }

    /// `LaunchDialog`: play and invite the open chat, or play alone.
    pub(super) fn launch_view(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let l = self.launch.as_ref()?;
        let game = l.app.game();
        let initial = l
            .app
            .name
            .chars()
            .find(|c| c.is_alphanumeric())
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".into());
        let me = cx.entity().downgrade();
        let close = {
            let me = me.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                me.update(cx, |a, cx| {
                    a.launch = None;
                    cx.notify();
                })
                .ok();
            }
        };
        let solo = {
            let me = me.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
                me.update(cx, |a, cx| a.launch_choice(false, cx)).ok();
            }
        };
        let invite = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
            me.update(cx, |a, cx| a.launch_choice(true, cx)).ok();
        };
        let icon = div()
            .size(px(48.))
            .flex_shrink_0()
            .rounded(px(11.))
            .overflow_hidden()
            .bg(gpui::linear_gradient(
                150.,
                gpui::linear_color_stop(c(0x262626), 0.),
                gpui::linear_color_stop(c(0x121212), 1.),
            ))
            .border_1()
            .border_color(white_a(0.07))
            .flex()
            .items_center()
            .justify_center()
            .child(match &l.app.icon {
                Some(p) => crate::pic::img_face(p.clone(), 48.).size_full().object_fit(ObjectFit::Cover).into_any_element(),
                None => div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(c(0x707070))
                    .child(initial)
                    .into_any_element(),
            });
        let head = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(18.))
                            .line_height(px(22.))
                            .font_weight(FontWeight::BOLD)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(l.app.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(px(19.5))
                            .text_color(white_a(0.55))
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(t::miniapp_launch_hint()),
                    ),
            )
            .child(
                div()
                    .id("ma-launch-x")
                    .group("ma-launch-x")
                    .self_start()
                    .w(px(23.7))
                    .h(px(22.))
                    .flex()
                    .justify_center()
                    .pt(px(6.))
                    .cursor_pointer()
                    .on_click(close)
                    .child(
                        svg()
                            .path("ui/x-mark.svg")
                            .size(px(9.))
                            .text_color(white_a(0.4))
                            .group_hover("ma-launch-x", |d| d.text_color(c(0xffffff))),
                    ),
            );
        let card = crate::security::card("ma-launch")
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(head)
            .child(
                crate::security::actions()
                    .child(crate::security::button("ma-invite", if game { t::miniapp_play_invite() } else { t::miniapp_open_invite() }, false, true, invite))
                    .child(crate::security::button("ma-solo", if game { t::miniapp_play_alone() } else { t::miniapp_open_alone() }, true, true, solo)),
            );
        let backdrop = cx.listener(|a, _: &gpui::MouseDownEvent, _, cx| {
            a.launch = None;
            cx.notify();
        });
        Some(
            gpui::deferred(
                div()
                    .id("miniapp-launch-overlay")
                    .absolute()
                    .inset_0()
                    .bg(ca(0, 0, 0, 0.88))
                    .occlude()
                    .on_mouse_down(gpui::MouseButton::Left, backdrop)
                    .child(crate::kit::stage("miniapp-launch-stage", 16., card)),
            )
            .with_priority(9)
            .into_any_element(),
        )
    }

    /// `playMiniAppSolo` / `playMiniAppAndInvite`.
    fn launch_choice(&mut self, invite: bool, cx: &mut Context<Self>) {
        let Some(Launch { app }) = self.launch.take() else {
            return;
        };
        self.mini = None;
        self.attach = None;
        cx.notify();
        let chat = self.open.as_ref().map(|s| s.to_string());
        match chat.filter(|_| invite) {
            Some(chat) => self.gated_invite(app, chat, cx),
            None => {
                let Some(id) = app.market.clone() else {
                    return self.realtime_gate(app.src.clone(), move |this, cx| this.play_solo(app.src, cx), cx);
                };
                self.app_perm_gate(
                    backend::market::Ask::App(id),
                    move |this, cx| this.realtime_gate(app.src.clone(), move |this, cx| this.play_solo(app.src, cx), cx),
                    cx,
                );
            }
        }
    }

    /// A first launch's permission prompt, then `then`.
    pub(super) fn app_perm_gate(
        &mut self,
        ask: backend::market::Ask,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.perm_gate(ask, then, cx)
    }

    /// `inviteMiniAppToChat`'s consents: permissions, then the network, before anything is sent.
    pub(super) fn gated_invite(&mut self, app: GridApp, chat: String, cx: &mut Context<Self>) {
        let market = app.market.clone();
        let go = move |this: &mut Self, cx: &mut Context<Self>| {
            this.realtime_gate(app.src.clone(), move |this, cx| this.invite_miniapp(app, chat, cx), cx)
        };
        match market {
            Some(id) => self.app_perm_gate(backend::market::Ask::App(id), go, cx),
            None => go(self, cx),
        }
    }

    /// `confirmMiniAppNetwork`: off Clearnet, a multiplayer app connects only once the account agrees.
    pub(super) fn realtime_gate(
        &mut self,
        src: String,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        use vector_core::transport::realtime;
        if !self.live || !realtime::check().is_err_and(|e| e == realtime::CONSENT_REQUIRED) {
            return then(self, cx);
        }
        let rx = backend::run(async move { crate::miniapp::info(src).await.map_or(true, |i| i.uses_realtime) });
        cx.spawn(async move |this, cx| {
            let realtime = rx.await.unwrap_or(true);
            this.update(cx, |this, cx| {
                if !realtime {
                    return then(this, cx);
                }
                this.popup = Some((super::realtime_popup(), super::PopupAct::RealtimeThen(Box::new(then))));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn play_solo(&mut self, src: String, cx: &mut Context<Self>) {
        let id = format!("solo_{}", now_ms());
        let rx = backend::run(crate::miniapp::open(src, "solo".into(), id, None, None));
        cx.spawn(async move |this, cx| {
            if let Ok(Err(e)) = rx.await {
                this.update(cx, |this, cx| this.show_toast(&e, cx)).ok();
            }
        })
        .detach();
    }

    /// `inviteMiniAppToChat`: send the package, then open it from the message the send surfaces.
    pub(super) fn invite_miniapp(&mut self, app: GridApp, chat: String, cx: &mut Context<Self>) {
        use vector_core::media::MediaRef;
        let Some(src) = MediaRef::parse(&app.src) else {
            self.play_solo(app.src, cx);
            return;
        };
        let prior = self.newest_own_xdc(&chat).map(|x| x.id);
        let receiver = chat.clone();
        // Shared from inside a thread or a post, it stays there.
        let thread = (self.open.as_deref() == Some(chat.as_str()))
            .then(|| self.thread_target(cx))
            .flatten()
            .filter(|t| matches!(t, backend::community::Thread::Comment { .. }));
        let send = match src {
            MediaRef::File(path) => backend::run(backend::messaging::send_file(
                receiver,
                String::new(),
                PathBuf::from(path),
                String::new(),
                false,
                false,
                None,
                thread,
            )),
            // A kept app has no file name of its own: it goes out under the app's.
            MediaRef::Held(hash) => {
                let name = format!("{}.xdc", if app.name.is_empty() { "app" } else { app.name.as_str() }); // i18n-exempt: a file name
                backend::run(backend::messaging::send_held(receiver, hash, name, thread))
            }
        };
        let chat2 = chat.clone();
        cx.spawn(async move |this, cx| {
            // Play from the sent message, not its pending bubble: the send swaps the id (and a
            // reused blob its key), which the window, its state log and its invites key on.
            const TICKS: u32 = 600;
            let mut seen = false;
            for tick in 1..=TICKS {
                cx.background_executor().timer(std::time::Duration::from_millis(100)).await;
                let found = this
                    .update(cx, |this, _| this.newest_own_xdc(&chat2).filter(|x| Some(&x.id) != prior.as_ref()))
                    .ok()
                    .flatten();
                let Some(x) = found else {
                    if !seen && tick >= 50 {
                        break;
                    }
                    continue;
                };
                seen = true;
                if x.failed {
                    return;
                }
                if x.pending && tick < TICKS {
                    continue;
                }
                let rx = backend::run(crate::miniapp::open(x.file, chat2.clone(), x.id, None, x.topic));
                if let Ok(Err(e)) = rx.await {
                    this.update(cx, |this, cx| this.show_toast(&e, cx)).ok();
                }
                return;
            }
            this.update(cx, |this, cx| this.play_solo(app.src.clone(), cx)).ok();
        })
        .detach();
        cx.spawn(async move |this, cx| {
            if let Ok(Err(e)) = send.await {
                this.update(cx, |this, cx| this.notice(&t::miniapp_upload_failed(), e, cx)).ok();
            }
        })
        .detach();
    }

    /// The newest message of ours in `chat` carrying a Mini App: (id, package, topic).
    fn newest_own_xdc(&self, chat: &str) -> Option<OwnXdc> {
        let store = self.store.borrow();
        let c = store.chat(chat)?;
        c.messages.iter().rev().filter(|m| m.mine).find_map(|m| {
            let att = m.attachments.iter().find(|a| a.extension.eq_ignore_ascii_case("xdc"))?;
            Some(OwnXdc {
                id: m.id.clone(),
                file: xdc_src(&store.media_root, att)?,
                topic: att.webxdc_topic.clone(),
                pending: m.pending,
                failed: m.failed,
            })
        })
    }
}

struct OwnXdc {
    id: String,
    file: String,
    topic: Option<String>,
    pending: bool,
    failed: bool,
}

/// The grid's fade-in delay between tiles: 80 ms apiece, the whole cascade at most 240 ms.
/// Per account: icons already resolved, by source and the file's size and age, and the grid as
/// last read.
#[derive(Default)]
struct GridMemo {
    icons: std::sync::Mutex<std::collections::HashMap<(String, (u64, i64)), Option<PathBuf>>>,
    last: std::sync::Mutex<Option<(Vec<GridApp>, bool)>>,
}

fn grid_memo() -> std::sync::Arc<GridMemo> {
    vector_core::db::current_session().scoped::<GridMemo, _>()
}

/// A package file's size and age; a held ref is named by its content.
fn src_stamp(src: &str) -> (u64, i64) {
    if src.starts_with(vector_core::media::MediaRef::SCHEME) {
        return (0, 0);
    }
    std::fs::metadata(src).map_or((0, 0), |m| {
        let age = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        (m.len(), age.map_or(0, |d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX)))
    })
}

/// The history with every icon, resolved side by side; known icons cost nothing.
async fn read_grid() -> (Vec<GridApp>, bool) {
    let began = web_time::Instant::now();
    let history = vector_core::db::miniapps::get_miniapps_history(None).unwrap_or_default();
    let memo = grid_memo();
    let icons = futures::future::join_all(history.iter().map(|h| {
        let key = (h.src_url.clone(), src_stamp(&h.src_url));
        let known = memo.icons.lock().unwrap_or_else(|e| e.into_inner()).get(&key).cloned();
        let memo = memo.clone();
        async move {
            if let Some(icon) = known {
                return icon;
            }
            match crate::miniapp::grid_icon(key.0.clone()).await {
                Some(icon) => {
                    memo.icons.lock().unwrap_or_else(|e| e.into_inner()).insert(key, icon.clone());
                    icon
                }
                None => None,
            }
        }
    }))
    .await;
    let mut apps: Vec<GridApp> = history
        .into_iter()
        .zip(icons)
        .map(|(h, icon)| GridApp {
            name: crate::kit::one_line(&h.name).into_owned(),
            src: h.src_url,
            icon,
            categories: h.categories,
            last: h.last_opened_at,
            market: h.marketplace_id,
        })
        .collect();
    apps.sort_by(|a, b| b.last.cmp(&a.last));
    log::debug!("[miniapps] grid of {} read in {:?}", apps.len(), began.elapsed());
    let grid = (apps, backend::device::get(PIVX_HIDDEN).as_deref() == Some("true"));
    *memo.last.lock().unwrap_or_else(|e| e.into_inner()) = Some(grid.clone());
    grid
}

fn stagger_step(tiles: usize) -> f32 {
    (0.24 / tiles.max(1) as f32).min(0.08)
}

/// Where a Mini App attachment's package is: its file, or the held copy.
fn xdc_src(media_root: &std::path::Path, att: &vector_core::Attachment) -> Option<String> {
    if !att.path.is_empty() {
        let p = PathBuf::from(&att.path);
        return Some(if p.is_absolute() { p } else { media_root.join(p) }.to_string_lossy().into_owned());
    }
    Some(vector_core::media::MediaRef::held(&vector_core::simd::hex::hex_to_bytes_32_checked(&att.id)?))
}

fn now_ms() -> u128 {
    // device-clock: an id, never compared with a time.
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}

impl VectorApp {
    /// A profile's Join: the instance their game runs in, opened here as if from its message.
    pub(super) fn join_game(&mut self, npub: &str, window: &mut Window, cx: &mut Context<Self>) {
        if !self.live {
            return;
        }
        // Looked up on the backend; the Mini App opens when it answers.
        let n = npub.to_string();
        let rx = crate::presence::ask("join_target", move || Ok(vector_core::presence::join_target(&n)));
        let (join, game) = self.store.borrow().presence.get(npub).and_then(|v| {
            v.act.iter().find_map(|a| match a {
                vector_core::presence::Activity::Playing { name, join: Some(j), .. } => Some((j.clone(), name.clone())),
                _ => None,
            })
        }).unwrap_or_default();
        let public = join == "public";
        let npub = npub.to_string();
        cx.spawn_in(window, async move |this, cx| {
            let target = rx.await.ok().and_then(Result::ok).flatten();
            this.update_in(cx, |this, window, cx| {
                if target.is_none() && public {
                    this.join_lobby(npub, cx);
                } else if target.is_none() && !game.is_empty() && join == "members" {
                    this.ask_to_join(npub, game, window, cx);
                } else {
                    this.join_game_at(npub, game, target, true, window, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// A private game this account isn't in: ask its player in a DM, where they can invite us.
    fn ask_to_join(&mut self, npub: String, game: String, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.store.borrow().name(&npub);
        self.open_chat(npub.clone().into(), window, cx);
        let rx = backend::run(backend::messaging::send(npub, t::miniapp_ask_to_join(game).to_string(), String::new(), None, None));
        cx.spawn(async move |this, cx| {
            let sent = rx.await.unwrap_or_else(|_| Err(String::new()));
            this.update(cx, |this, cx| match sent {
                Ok(()) => this.show_toast(&t::miniapp_asked_to_join(name), cx),
                Err(e) => this.show_toast(&e, cx),
            })
            .ok();
        })
        .detach();
    }

    /// Join a stranger's Public game from their profile's lobby.
    pub(crate) fn join_lobby(&mut self, npub: String, cx: &mut Context<Self>) {
        #[cfg(target_family = "wasm")]
        {
            let _ = npub;
            self.show_toast(&t::miniapp_unsupported(), cx);
        }
        #[cfg(not(target_family = "wasm"))]
        {
            let rx = backend::run(backend::gameinvite::join_lobby(npub));
            cx.spawn(async move |this, cx| {
                let seat = rx.await.unwrap_or_else(|_| Err(t::miniapp_gone().to_string()));
                this.update(cx, |this, cx| match seat {
                    Ok((src, seat)) => this.play_seat(src, seat, cx),
                    Err(e) => this.show_toast(&e, cx),
                })
                .ok();
            })
            .detach();
        }
    }

    /// Boot a joined game, past the app's permission and network prompts.
    fn play_seat(&mut self, src: String, seat: backend::gameinvite::Seat, cx: &mut Context<Self>) {
        self.app_perm_gate(
            backend::market::Ask::File(src.clone()),
            move |this, cx| {
                this.realtime_gate(
                    src.clone(),
                    move |_, cx| {
                        let rx = backend::run(crate::miniapp::open(src, seat.chat_id, seat.message_id, None, Some(seat.topic)));
                        cx.spawn(async move |this, cx| {
                            if let Ok(Err(e)) = rx.await {
                                this.update(cx, |this, cx| this.show_toast(&e, cx)).ok();
                            }
                        })
                        .detach();
                    },
                    cx,
                )
            },
            cx,
        );
    }

    /// Boot `target`'s instance and seat us in it. A package not on this device yet is fetched
    /// from its message first, once.
    fn join_game_at(
        &mut self,
        npub: String,
        game: String,
        target: Option<vector_core::presence::JoinTarget>,
        fetch: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(target) = target else {
            return self.show_toast(&t::miniapp_gone(), cx);
        };
        let guest = vector_core::xdc_state::invite::guest_topic(&target.chat_id).is_some();
        if !guest && fetch {
            self.open_chat(target.chat_id.clone().into(), window, cx);
        }
        let held = vector_core::simd::hex::hex_to_bytes_32_checked(&target.hash).filter(vector_core::media::resident);
        let src = match (target.path.clone(), held) {
            (Some(path), _) => {
                let p = std::path::PathBuf::from(&path);
                if p.is_absolute() { path } else { self.store.borrow().media_root.join(p).to_string_lossy().into_owned() }
            }
            (None, Some(h)) => vector_core::media::MediaRef::held(&h),
            (None, None) => {
                let Some(chat) = target.shown_in.clone().filter(|_| fetch) else {
                    return self.show_toast(&t::miniapp_gone(), cx);
                };
                return self.fetch_and_join(npub, game, chat, target, window, cx);
            }
        };
        let (chat, msg, topic) = (target.chat_id, target.message_id, target.topic);
        self.app_perm_gate(
            backend::market::Ask::File(src.clone()),
            move |this, cx| {
                this.realtime_gate(
                    src.clone(),
                    move |_, cx| {
                        let rx = backend::run(crate::miniapp::open(src, chat, msg, None, Some(topic)));
                        cx.spawn(async move |this, cx| {
                            if let Ok(Err(e)) = rx.await {
                                this.update(cx, |this, cx| this.show_toast(&e, cx)).ok();
                            }
                        })
                        .detach();
                    },
                    cx,
                )
            },
            cx,
        );
    }

    /// Download the game from the message that shared it, then join as if it had been here.
    fn fetch_and_join(
        &mut self,
        npub: String,
        game: String,
        chat: String,
        target: vector_core::presence::JoinTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !game.is_empty() {
            self.show_toast(&t::miniapp_join_downloading(game.clone()), cx);
        }
        let rx = backend::run(backend::attachments::download(chat, target.message_id, target.hash, false));
        cx.spawn_in(window, async move |this, cx| {
            if !rx.await.unwrap_or(false) {
                this.update(cx, |this, cx| this.show_toast(&t::miniapp_gone(), cx)).ok();
                return;
            }
            let n = npub.clone();
            let again = crate::presence::ask("join_target", move || Ok(vector_core::presence::join_target(&n)));
            let target = again.await.ok().and_then(Result::ok).flatten();
            this.update_in(cx, |this, window, cx| this.join_game_at(npub, game, target, false, window, cx)).ok();
        })
        .detach();
    }

    /// Look up, in the background, whether we hold the instance `npub` is playing: their profile
    /// then offers Join Game, and View Game for a game the App Store doesn't list.
    pub(crate) fn resolve_held_game(&mut self, npub: &str, view: &vector_core::presence::View, cx: &mut Context<Self>) {
        if !self.live || npub == self.store.borrow().my_npub {
            return;
        }
        let Some(loc) = crate::presence::held_lookup_due(npub, view) else { return };
        let n = npub.to_string();
        let rx = crate::presence::ask("held_game", move || Ok(vector_core::presence::join_target(&n)));
        let npub = npub.to_string();
        cx.spawn(async move |this, cx| {
            let Ok(Ok(target)) = rx.await else { return };
            this.update(cx, |this, cx| {
                let game = target.map(|t| crate::presence::HeldGame { msg: t.message_id, chat: t.shown_in });
                crate::presence::set_held_game(&npub, &loc, game);
                for pane in [&this.panes.side, &this.panes.chat, &this.panes.members] {
                    crate::pane::notify(pane, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

impl VectorApp {
    /// Open multiplayer games the chat on screen isn't already in.
    pub(super) fn invitable_games(&self) -> Vec<crate::miniapp::presence::Game> {
        let Some(open) = self.open.as_deref() else { return Vec::new() };
        crate::miniapp::presence::games().into_iter().filter(|g| g.chat_id != open).collect()
    }

    /// The controller beside the Action Button while a multiplayer game is open, and the invite
    /// prompt it floats out.
    pub(super) fn game_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.live {
            return None;
        }
        let chat = self.open.clone()?;
        let games = self.invitable_games();
        // Mini Apps outrank Steam, as on the status.
        let steam = if games.is_empty() { self.steam_invitable() } else { None };
        if games.is_empty() && steam.is_none() {
            return None;
        }
        let out = self.game_prompt.as_ref() == Some(&chat);
        let k = crate::kit::ease("game-prompt".into(), if out { 1. } else { 0. }, 0.2, crate::kit::bezier(0.34, 1.56, 0.64, 1.));
        let button = div()
            .id("composer-game")
            .relative()
            .w(px(38.))
            .h(px(45.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .aria_label(t::miniapp_game_invite_button())
            .tip(t::miniapp_game_invite_button())
            .on_click(cx.listener(|app, _, _, cx| {
                cx.stop_propagation();
                if app.game_prompt_dismissed.take().is_some_and(|t| t.elapsed().as_millis() < 600) {
                    return;
                }
                app.game_prompt = if app.game_prompt.is_some() { None } else { app.open.clone() };
                cx.notify();
            }))
            .child(svg().path("icons/gamepad.svg").size(px(23.)).text_color(c(ACCENT)));
        if k <= 0.01 {
            return Some(button.into_any_element());
        }
        let store = self.store.borrow();
        let dm = store.chat(&chat).is_some_and(|c| c.chat_type == vector_core::ChatType::DirectMessage);
        let who = if dm {
            store.name(&chat)
        } else {
            store
                .community_of(&chat)
                .and_then(|c| c.channel(&chat))
                .map(|ch| ch.name.clone())
                .unwrap_or_default()
        };
        let strong = gpui::HighlightStyle { font_weight: Some(FontWeight::SEMIBOLD), color: Some(c(0xffffff)), ..Default::default() };
        let who = crate::kit::escape(&cap_graphemes(&who, 32));
        let app = match (&steam, games.first()) {
            (Some((_, name)), _) => name.clone(),
            (None, Some(g)) => g.name.clone(),
            (None, None) => String::new(),
        };
        let app = crate::kit::escape(&cap_graphemes(&app, 32));
        let line = match (steam.is_some(), games.len(), dm) {
            (true, _, true) => t::miniapp_steam_invite_dm(app, who),
            (true, _, false) => t::miniapp_steam_invite_channel(app, who),
            (false, 1, true) => t::miniapp_game_invite_dm(app, who),
            (false, 1, false) => t::miniapp_game_invite_channel(app, who),
            _ => t::miniapp_game_invite_which(if dm { who } else { format!("#{who}") }),
        };
        let pill = |id: SharedString, label: SharedString, primary: bool| {
            div()
                .id(id)
                .h(px(32.))
                .px(px(14.))
                .rounded(px(8.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_size(px(13.5))
                .font_weight(FontWeight::SEMIBOLD)
                .map(|d| if primary {
                    d.bg(c(ACCENT)).text_color(c(0x000000))
                } else {
                    d.bg(white_a(0.08)).text_color(white_a(0.85)).hover(|d| d.bg(white_a(0.12)))
                })
                .child(label)
        };
        let mut actions = div().flex().flex_wrap().gap(px(8.)).justify_center();
        if let Some((_, name)) = steam.clone() {
            let to = chat.to_string();
            actions = actions.child(pill("steam-invite".into(), t::miniapp_game_invite(), true).on_click(cx.listener(move |app, _, _, cx| {
                cx.stop_propagation();
                app.send_steam_invite(name.clone(), to.clone(), cx);
            })));
        }
        for g in &games {
            let label = if games.len() == 1 { t::miniapp_game_invite() } else { SharedString::from(cap_graphemes(&g.name, 24)) };
            let (game, to) = (g.clone(), chat.to_string());
            actions = actions.child(
                pill(SharedString::from(format!("game-invite-{}", g.label)), label, true).on_click(cx.listener(move |app, _, _, cx| {
                    cx.stop_propagation();
                    app.send_game_invite(game.clone(), to.clone(), cx);
                })),
            );
        }
        actions = actions.child(pill("game-invite-later".into(), t::miniapp_game_not_now(), false).on_click(cx.listener(|app, _, _, cx| {
            cx.stop_propagation();
            app.game_prompt = None;
            cx.notify();
        })));
        let card = div()
            .id("game-prompt")
            .w(px(280.))
            .p(px(12.))
            .rounded(px(14.))
            .bg(c(crate::kit::MODAL_BG))
            .border_1()
            .border_color(c(crate::kit::MODAL_BORDER))
            .shadow_lg()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when(out, |d| {
                d.on_mouse_down_out(cx.listener(|app, _, _, cx| {
                    if app.game_prompt.take().is_some() {
                        app.game_prompt_dismissed = Some(web_time::Instant::now());
                        cx.notify();
                    }
                }))
            })
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .when(dm, |d| d.child(div().size(px(28.)).flex_shrink_0().child(super::avatar(&store, &chat, 28.))))
                    .child(
                        div()
                            .min_w_0()
                            .flex_shrink(1.)
                            .text_center()
                            .line_clamp(3)
                            .text_ellipsis()
                            .text_size(px(14.))
                            .line_height(px(19.))
                            .text_color(white_a(0.8))
                            .child(crate::kit::run_text(&line, strong)),
                    ),
            )
            .when(steam.is_some(), |d| {
                d.child(div().text_center().text_size(px(12.)).line_height(px(16.)).text_color(white_a(0.55)).child(t::miniapp_steam_invite_sub()))
            })
            .child(actions)
            .when(steam.is_some(), |d| d.child(self.steam_join_switch(cx)));
        Some(
            button
                .child(
                    gpui::deferred(
                        div()
                            .absolute()
                            .bottom(px(45. + 10. * k))
                            .left(px(-4.))
                            .opacity(k.clamp(0., 1.))
                            .occlude()
                            .child(card),
                    )
                    .with_priority(3),
                )
                .into_any_element(),
        )
    }

    /// The Steam game on our own status, when Steam names who's playing: what the controller
    /// invites to when no Mini App is open.
    pub(super) fn steam_invitable(&self) -> Option<(u32, String)> {
        let store = self.store.borrow();
        let game = crate::presence::steam_game(store.presence.get(&store.my_npub)?)?;
        crate::steam::sid()?;
        Some((game.app, game.name))
    }

    /// "Show Join on Steam on my status": everyone who sees the status gets the profile link.
    fn steam_join_switch(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = self.store.borrow().my_presence.as_ref().is_some_and(|c| c.steam_profile);
        div()
            .w_full()
            .pt(px(10.))
            .border_t_1()
            .border_color(white_a(0.06))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .child(div().flex_1().min_w_0().truncate().text_size(px(13.)).line_height(px(18.)).text_color(white_a(0.7)).child(t::miniapp_steam_show_join()))
            .child(crate::settings::toggle(
                "steam-join",
                on,
                true,
                cx.listener(move |app, _, _, cx| {
                    cx.stop_propagation();
                    app.set_steam_join(!on, cx);
                }),
            ))
            .into_any_element()
    }

    pub(super) fn set_steam_join(&mut self, on: bool, cx: &mut Context<Self>) {
        if let Some(c) = self.store.borrow_mut().my_presence.as_mut() {
            c.steam_profile = on;
        }
        cx.notify();
        crate::presence::send("steam_profile", move || {
            let _ = vector_core::presence::edit(|c| c.steam_profile = on);
        });
    }

    pub(super) fn send_steam_invite(&mut self, name: String, to: String, cx: &mut Context<Self>) {
        self.game_prompt = None;
        cx.notify();
        let Some(link) = crate::steam::sid().and_then(|s| vector_core::presence::steam::profile_url(&s)) else {
            return self.notice(&t::miniapp_game_invite_failed(), String::new(), cx);
        };
        let text = t::miniapp_steam_message(name, link).to_string();
        let rx = backend::run(backend::outbox::send(to, text, String::new(), Vec::new(), None));
        cx.spawn(async move |this, cx| {
            if let Ok(Err(e)) = rx.await {
                this.update(cx, |this, cx| this.notice(&t::miniapp_game_invite_failed(), e, cx)).ok();
            }
        })
        .detach();
    }

    fn send_game_invite(&mut self, game: crate::miniapp::presence::Game, to: String, cx: &mut Context<Self>) {
        self.game_prompt = None;
        cx.notify();
        let rx = backend::run(backend::gameinvite::send(game.label, game.chat_id, game.message_id, game.topic, game.name, game.store, to));
        cx.spawn(async move |this, cx| {
            if let Ok(Err(e)) = rx.await {
                this.update(cx, |this, cx| this.notice(&t::miniapp_game_invite_failed(), e, cx)).ok();
            }
        })
        .detach();
    }

    /// A game invite's Join: the app downloads if needed, then boots straight into the game.
    pub(super) fn join_invite(&mut self, msg: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(chat) = self.open.as_deref().map(str::to_string) else { return };
        if !self.game_joining.insert(msg.clone()) {
            return;
        }
        self.refresh_rows(false);
        let rx = backend::run(backend::gameinvite::join(chat, msg.clone()));
        cx.spawn_in(window, async move |this, cx| {
            let seat = rx.await.unwrap_or_else(|_| Err(t::miniapp_gone().to_string()));
            this.update_in(cx, |this, _, cx| {
                this.game_joining.remove(&msg);
                this.refresh_rows(false);
                let seat = match seat {
                    Ok(s) => s,
                    Err(e) => return this.show_toast(&e, cx),
                };
                let Some(src) = xdc_src(&this.store.borrow().media_root, &seat.attachment) else {
                    return this.show_toast(&t::miniapp_gone(), cx);
                };
                this.play_seat(src, seat, cx);
            })
            .ok();
        })
        .detach();
    }
}

/// At most `max` graphemes, ending in "…" when cut.
fn cap_graphemes(text: &str, max: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    match text.grapheme_indices(true).nth(max) {
        Some((at, _)) => format!("{}…", text[..at].trim_end()),
        None => text.to_string(),
    }
}

//! The Network section's dialogs (`settings/network/`): Add Relay, one relay's settings and
//! activity, and one media server.

use crate::kit::Tipped as _;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnyElement, App, Entity, FontWeight, SharedString, Window, div, px, svg};

use crate::backend::network::{RelayLog, RelayMetrics, RelayRow};
use crate::composer::TextInput;
use crate::t;
use crate::theme::*;
use crate::timeline::DANGER;

pub enum NetDialog {
    AddRelay {
        input: Entity<TextInput>,
        mode: &'static str,
    },
    Relay {
        row: RelayRow,
        metrics: RelayMetrics,
        logs: Vec<RelayLog>,
        mode_open: bool,
        copied: bool,
        alias: Option<crate::routes::Alias>,
        circuit: Option<Vec<serde_json::Value>>,
    },
    Server {
        info: vector_core::blossom_servers::BlossomServerInfo,
        stats: Option<serde_json::Value>,
        doc: crate::serverinfo::Load<Option<serde_json::Value>>,
        caps: crate::serverinfo::Load<Vec<serde_json::Value>>,
        chart: crate::serverinfo::Chart,
        alias: Option<crate::routes::Alias>,
        circuit: Option<Vec<serde_json::Value>>,
    },
}

impl NetDialog {
    pub fn alias(&mut self) -> Option<&mut crate::routes::Alias> {
        match self {
            NetDialog::Relay { alias, .. } | NetDialog::Server { alias, .. } => alias.as_mut(),
            NetDialog::AddRelay { .. } => None,
        }
    }

    pub fn alias_ref(&self) -> Option<&crate::routes::Alias> {
        match self {
            NetDialog::Relay { alias, .. } | NetDialog::Server { alias, .. } => alias.as_ref(),
            NetDialog::AddRelay { .. } => None,
        }
    }

    pub fn url(&self) -> Option<&str> {
        match self {
            NetDialog::Relay { row, .. } => Some(&row.url),
            NetDialog::Server { info, .. } => Some(&info.url),
            NetDialog::AddRelay { .. } => None,
        }
    }
}

pub enum Act {
    Close,
    /// Add Relay: the mode chosen, then Add.
    Mode(&'static str),
    Add,
    /// The relay dialog: its mode list, a mode, Disable/Enable/Remove, copy the log.
    ToggleModeList,
    RelayMode(&'static str),
    RelayAction,
    CopyLogs,
    ServerAction,
    /// The upload under the pointer on the media server's speed chart.
    ChartHover(Option<usize>),
    Alias(crate::routes::AliasAct),
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

const ADD_MODES: [(&str, fn() -> SharedString); 3] = [
    ("both", t::relay_mode_both),
    ("read", t::relay_mode_read),
    ("write", t::relay_mode_write),
];
const RELAY_MODES: [(&str, fn() -> SharedString); 3] = [
    ("both", t::relay_mode_both),
    ("read", t::relay_mode_read_only),
    ("write", t::relay_mode_write_only),
];

/// A relay's state in its pill.
fn state_word(status: &str) -> SharedString {
    if status == "disconnected" { t::relay_disconnected() } else { crate::settings::said(status) }
}

fn click(
    on: &OnAct,
    act: impl Fn() -> Act + 'static,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| on(act(), w, cx)
}

/// `.relay-status.relay-status-small`: the socket state as a pill.
fn pill(status: &str) -> AnyElement {
    let (fg, bg, border) = match status {
        "connected" => (c(crate::theme::ACCENT), crate::theme::ta(crate::theme::ACCENT, 0.1), crate::theme::ta(crate::theme::ACCENT, 0.5)),
        "connecting" => (c(0xffc107), ca(255, 193, 7, 0.2), ca(255, 193, 7, 0.3)),
        "disconnected" => (c(0xff5252), ca(255, 82, 82, 0.2), ca(255, 82, 82, 0.3)),
        "pending" => (c(0x9c27b0), ca(156, 39, 176, 0.2), ca(156, 39, 176, 0.3)),
        "sleeping" => (c(0x6495ed), ca(100, 149, 237, 0.2), ca(100, 149, 237, 0.3)),
        "disabled" => (c(0x666666), ca(128, 128, 128, 0.15), ca(128, 128, 128, 0.2)),
        _ => (c(0x808080), ca(128, 128, 128, 0.2), ca(128, 128, 128, 0.3)),
    };
    div()
        .flex_shrink_0()
        .h(px(30.))
        .px(px(8.))
        .flex()
        .items_center()
        .rounded(px(20.))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_size(px(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg)
        .child(crate::kit::spaced(state_word(status).to_uppercase(), 0.5))
        .into_any_element()
}

/// `.relay-dialog-buttons .btn`.
fn button(id: &'static str, h: f32) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_1()
        .h(px(h))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .rounded(px(8.))
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(0xffffff))
        .cursor_pointer()
}

fn card(id: &'static str, body: impl IntoElement, vh: f32, on: &OnAct) -> AnyElement {
    let close = on.clone();
    gpui::deferred(
        div()
            .id("net-dialog-overlay")
            .absolute()
            .inset_0()
            .px(px(19.))
            .flex()
            .items_center()
            .justify_center()
            .bg(ca(0, 0, 0, 0.85))
            .occlude()
            .on_click(move |_, w, cx| close(Act::Close, w, cx))
            .child(crate::kit::pop(
                "pop-dialog",
                div()
                    .id(id)
                    .w_full()
                    .max_w(px(422.))
                    .max_h(px((vh - 32.).max(120.)))
                    .flex()
                    .flex_col()
                    .rounded(px(16.))
                    .border_1()
                    .border_color(c(0x262626))
                    .bg(ca(20, 20, 20, 0.95))
                    .overflow_hidden()
                    .font_family(INTER)
                    .shadow(vec![gpui::BoxShadow {
                        color: ca(0, 0, 0, 0.4),
                        offset: gpui::point(px(0.), px(8.)),
                        blur_radius: px(32.),
                        spread_radius: px(0.),
                        inset: false,
                    }])
                    // A click on the card stays in it.
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(
                        div()
                            .id(SharedString::from(format!("{id}-scroll")))
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .edge_fade(px(24.))
                            .child(body),
                    ),
                160,
            )),
    )
    .with_priority(9)
    .into_any_element()
}

fn add_relay(input: &Entity<TextInput>, mode: &'static str, vh: f32, on: &OnAct, cx: &App) -> AnyElement {
    let host = input.read(cx).text().trim().to_lowercase();
    let host = host
        .trim_start_matches("wss://")
        .trim_start_matches("ws://")
        .split(['/', ':', '?', '#'])
        .next()
        .unwrap_or("")
        .to_string();
    let inside = if host.ends_with(".i2p") {
        Some("I2P") // i18n-exempt: a name
    } else if host.ends_with(".onion") {
        Some("Tor") // i18n-exempt: a name
    } else {
        None
    };
    let header = div()
        .h(px(63.))
        .px(px(20.))
        .flex()
        .items_center()
        .justify_between()
        .bg(c(0x262626))
        .border_b_1()
        .border_color(c(0x333333))
        .child(
            div()
                .text_size(px(18.))
                .line_height(px(24.))
                .font_weight(FontWeight::BOLD)
                .text_color(c(0xffffff))
                .child(t::relay_add_title()),
        )
        .child(
            div()
                .id("add-relay-close")
                .size(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .text_size(px(24.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(white_a(0.6))
                .hover(|d| d.bg(white_a(0.1)).text_color(c(0xffffff)))
                .cursor_pointer()
                .on_click(click(on, || Act::Close))
                .child("×"),
        );
    let modes = div()
        .flex()
        .p(px(3.))
        .gap(px(3.))
        .rounded(px(10.))
        .bg(white_a(0.05))
        .children(ADD_MODES.iter().map(|(value, label)| {
            let on_it = *value == mode;
            let v = *value;
            div()
                .id(SharedString::from(format!("add-mode-{value}")))
                .flex_1()
                .h(px(40.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .text_size(px(13.))
                .when(on_it, |d| d.bg(white_a(0.12)).text_color(c(0xffffff)))
                .when(!on_it, |d| d.text_color(white_a(0.6)))
                .cursor_pointer()
                .on_click(click(on, move || Act::Mode(v)))
                .child(label())
        }));
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .pt(px(18.))
        .px(px(20.))
        .pb(px(20.))
        .child(
            div()
                .h(px(42.))
                .px(px(12.))
                .flex()
                .items_center()
                .rounded(px(8.))
                .border_1()
                .border_color(c(0x262626))
                .bg(ca(0, 0, 0, 0.3))
                .child(input.clone()),
        );
    if let Some(net) = inside {
        body = body.child(
            div()
                .text_size(px(12.))
                .text_color(white_a(0.5))
                .child(t::relay_add_inside(net)),
        );
    }
    body = body.child(modes).child(
        div()
            .mt(px(4.))
            .flex()
            .gap(px(10.))
            .child(
                button("add-relay-cancel", 42.)
                    .border_1()
                    .border_color(white_a(0.2))
                    .hover(|d| d.opacity(0.75))
                    .on_click(click(on, || Act::Close))
                    .child(t::dialog_cancel()),
            )
            .child(
                button("add-relay-confirm", 42.)
                    .bg(c(crate::theme::ACCENT))
                    .text_color(c(0x000000))
                    .hover(|d| d.opacity(0.75))
                    .on_click(click(on, || Act::Add))
                    .child(t::relay_add()),
            ),
    );
    card("add-relay", div().child(header).child(body), vh, on)
}

/// `.relay-form-select`: a native select's look, with its list under it.
fn native_select(value: &str, disabled: bool, open: bool, on: &OnAct) -> AnyElement {
    let label = RELAY_MODES
        .iter()
        .find(|m| m.0 == value)
        .map(|m| (m.1)())
        .unwrap_or_default();
    let chevron = svg()
        .path("icons/chevron-down.svg")
        .size(px(12.))
        .text_color(white_a(0.6));
    let mut field = div()
        .id("relay-info-mode")
        .relative()
        .w(px(160.))
        .h(px(29.))
        .pl(px(14.))
        .pr(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .rounded(px(8.))
        .border_1()
        .border_color(if open { c(PRIMARY) } else { c(0x262626) })
        .bg(ca(0, 0, 0, 0.3))
        .text_size(px(13.))
        .text_color(c(0xffffff))
        .child(label)
        .child(chevron);
    if disabled {
        return field.opacity(0.5).into_any_element();
    }
    field = field
        .cursor_pointer()
        .on_click(click(on, || Act::ToggleModeList));
    if open {
        field = field.child(
            gpui::deferred(
                div()
                    .absolute()
                    .top(px(31.))
                    .left_0()
                    .w(px(160.))
                    .p(px(4.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(c(0x2a2a2a))
                    .bg(c(0x111111))
                    .occlude()
                    .map(|d| crate::kit::close_on_outside(d, { let on = on.clone(); move |w, cx| on(Act::ToggleModeList, w, cx) }))
                    .children(RELAY_MODES.iter().map(|m| {
                        let v = m.0;
                        let on_it = v == value;
                        div()
                            .id(SharedString::from(format!("mode-{v}")))
                            .h(px(28.))
                            .px(px(10.))
                            .flex()
                            .items_center()
                            .rounded(px(6.))
                            .text_size(px(13.))
                            .text_color(if on_it { c(0xffffff) } else { c(0xcfcfcf) })
                            .when(on_it, |d| d.bg(c(0x1f1f1f)))
                            .hover(|d| d.bg(c(0x1f1f1f)))
                            .cursor_pointer()
                            .on_click(click(on, move || Act::RelayMode(v)))
                            .child((m.1)())
                    })),
            )
            .with_priority(11),
        );
    }
    field.into_any_element()
}

fn ago(secs: u64) -> String {
    let now = vector_core::clock::now_secs();
    let diff = now.saturating_sub(secs);
    if diff < 60 {
        t::relay_seconds_ago(diff).into()
    } else if diff < 3600 {
        t::relay_minutes_ago(diff / 60).into()
    } else {
        crate::dates::at_secs(secs as i64).map(|t| crate::dates::time(&t, crate::dates::Clock::SECONDS)).unwrap_or_default()
    }
}

#[allow(clippy::too_many_arguments)]
fn relay(
    row: &RelayRow,
    metrics: &RelayMetrics,
    logs: &[RelayLog],
    mode_open: bool,
    copied: bool,
    net: (&crate::routes::RouteBook, Option<&crate::routes::Alias>, Option<&[serde_json::Value]>),
    vh: f32,
    on: &OnAct,
    cx: &App,
) -> AnyElement {
    let (book, alias, circuit) = net;
    let status = if row.enabled { row.status } else { "disabled" };
    // The header says what the list says: the network's word for a relay it holds back.
    let tag = book.tag(&row.url).filter(|_| row.enabled);
    // A relay the network holds back has no live ping: an old reading would say it answers.
    let held = book.route_of(&row.url).is_some_and(|r| r["class"] == "refused" || r["class"] == "blocked");
    let ping_color = match metrics.ping_ms {
        None => c(crate::theme::ACCENT),
        Some(ms) if ms < 200 => c(crate::theme::ACCENT),
        Some(ms) if ms < 500 => c(0xfce459),
        Some(ms) if ms < 1000 => c(0xfca559),
        Some(_) => c(DANGER),
    };
    let ping = metrics
        .ping_ms
        .filter(|_| !held)
        .map(|ms| format!("{ms}ms"))
        .unwrap_or_else(|| "--".into());
    let checked = metrics.last_check.filter(|_| !held).map(ago).unwrap_or_else(|| "--".into());
    let ping_color = if held { c(crate::theme::ACCENT) } else { ping_color };
    let metric_label = |text: SharedString| {
        div()
            .text_size(px(11.))
            .line_height(px(24.))
            .text_color(white_a(0.5))
            .child(crate::kit::spaced(text.to_uppercase(), 0.5))
    };
    let metric_value = |t: String, color| {
        div()
            .text_size(px(13.))
            .line_height(px(24.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(color)
            .child(t)
    };
    let mode = native_select(&row.mode, row.is_default, mode_open, on);
    let log_list: AnyElement = if logs.is_empty() {
        div()
            .py(px(10.))
            .text_center()
            .text_size(px(12.))
            .line_height(px(24.))
            .italic()
            .text_color(white_a(0.7))
            .child(t::relay_no_activity())
            .into_any_element()
    } else {
        div()
            .id("relay-logs")
            .max_h(px(150.))
            .overflow_y_scroll()
            .children(logs.iter().enumerate().map(|(i, l)| {
                let color = match l.level.as_str() {
                    "warn" => c(0xffc107),
                    "error" => c(0xff5252),
                    _ => white_a(0.7),
                };
                let at = crate::dates::at_secs(l.timestamp as i64)
                    .map(|t| crate::dates::time(&t, crate::dates::Clock::SECONDS))
                    .unwrap_or_default();
                div()
                    .px(px(12.))
                    .py(px(6.))
                    .when(i + 1 < logs.len(), |d| {
                        d.border_b_1().border_color(white_a(0.05))
                    })
                    .text_size(px(12.))
                    .child(
                        div()
                            .flex()
                            .child(
                                div()
                                    .mr(px(8.))
                                    .text_size(px(10.))
                                    .text_color(white_a(0.4))
                                    .child(at),
                            )
                            .child(div().text_color(color).child(l.message.clone())),
                    )
            }))
            .into_any_element()
    };
    let action = if row.is_default && !row.enabled {
        t::relay_enable()
    } else {
        t::relay_disable()
    };
    let body = div()
        .p(px(20.))
        .flex()
        .flex_col()
        .gap(px(15.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .children(crate::relayinfo::get(&row.url).and_then(|m| m.name).map(|n| {
                            div()
                                .truncate()
                                .text_size(px(16.))
                                .line_height(px(24.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c(0xffffff))
                                .child(n)
                        }))
                        .child(
                            div()
                                .id("relay-info-url")
                                .tip(row.url.clone())
                                .min_w_0()
                                .truncate()
                                .text_size(px(13.))
                                .line_height(px(24.))
                                .text_color(white_a(0.5))
                                .child(crate::settings::host(&row.url)),
                        ),
                )
                .child(match &tag {
                    Some(t) => tag_pill(t),
                    None => pill(status),
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(metric_label(t::relay_ping()))
                .child(metric_value(ping, ping_color))
                .child(div().flex_1())
                .child(metric_label(t::relay_last_check()))
                .child(metric_value(checked, c(crate::theme::ACCENT))),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(white_a(0.8))
                        .child(t::relay_mode()),
                )
                .child(mode),
        )
        .children(crate::routes::connection(book, &row.url, circuit))
        .children(alias.and_then(|a| alias_field(a, book, on, cx)))
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(13.))
                                .line_height(px(24.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(white_a(0.7))
                                .child(t::relay_activity()),
                        )
                        .child(
                            div()
                                .id("relay-logs-copy")
                                .tip(t::relay_copy_logs())
                                .size(px(24.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(4.))
                                .hover(|d| d.bg(white_a(0.1)))
                                .cursor_pointer()
                                .on_click(click(on, || Act::CopyLogs))
                                .child(
                                    svg()
                                        .path(if copied {
                                            "icons/check.svg"
                                        } else {
                                            "icons/copy.svg"
                                        })
                                        .size(px(14.))
                                        .text_color(white_a(0.5)),
                                ),
                        ),
                )
                .child(
                    div()
                        .mt(px(10.))
                        .rounded(px(8.))
                        .bg(ca(0, 0, 0, 0.3))
                        .child(log_list),
                ),
        )
        .child(
            div()
                .mt(px(10.))
                .flex()
                .gap(px(10.))
                .child(
                    button("relay-action", 44.)
                        .pt(px(2.))
                        .border_1()
                        .border_color(c(DANGER))
                        .hover(|d| d.opacity(0.75))
                        .on_click(click(on, || Act::RelayAction))
                        .child(
                            svg()
                                .path("icons/disable.svg")
                                .size(px(16.))
                                .mt(px(-2.))
                                .text_color(c(DANGER)),
                        )
                        .child(action),
                )
                .child(
                    button("relay-info-done", 44.)
                        .border_2()
                        .border_color(c(0x474747))
                        .hover(|d| d.opacity(0.75))
                        .on_click(click(on, || Act::Close))
                        .child(t::dialog_close()),
                ),
        );
    card("relay-info", body, vh, on)
}

#[allow(clippy::too_many_arguments)]
fn server(
    info: &vector_core::blossom_servers::BlossomServerInfo,
    stats: Option<&serde_json::Value>,
    doc: &crate::serverinfo::Load<Option<serde_json::Value>>,
    caps: &crate::serverinfo::Load<Vec<serde_json::Value>>,
    chart: &crate::serverinfo::Chart,
    net: (&crate::routes::RouteBook, Option<&crate::routes::Alias>, Option<&[serde_json::Value]>),
    window: &mut Window,
    on: &OnAct,
    cx: &App,
) -> AnyElement {
    let (book, alias, circuit) = net;
    let vh = f32::from(window.viewport_size().height);
    use crate::serverinfo::{self as si, Load};
    let state = if info.enabled {
        info.status.state
    } else {
        "disabled"
    };
    let notice = match state {
        "offline" => Some(t::server_notice_offline()),
        "maxed" => Some(t::server_notice_maxed()),
        "no_access" => Some(t::server_notice_no_access()),
        "disabled" => Some(t::server_notice_disabled()),
        _ => None,
    };
    let action = if info.is_custom {
        t::server_remove()
    } else if info.enabled {
        t::server_disable()
    } else {
        t::server_enable()
    };
    let host = crate::settings::host(&info.url);
    let bare = host.to_string();
    let mut body = div().pt(px(16.)).px(px(20.)).pb(px(20.)).flex().flex_col().gap(px(10.)).child(
        div()
            .id("server-info-url")
            .tip(info.url.clone())
            .truncate()
            .text_size(px(13.))
            .line_height(px(24.))
            .text_color(white_a(0.5))
            .child(host),
    );
    if let Some(text) = notice {
        let tone = if info.enabled {
            info.status.tone
        } else {
            "disabled"
        };
        let (edge, fill) = match tone {
            "connecting" => (ca(255, 193, 7, 0.35), ca(255, 193, 7, 0.06)),
            "disconnected" => (ca(255, 82, 82, 0.35), ca(255, 82, 82, 0.06)),
            _ => (white_a(0.08), white_a(0.03)),
        };
        body = body.child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(12.))
                .py(px(10.))
                .rounded(px(10.))
                .border_1()
                .border_color(edge)
                .bg(fill)
                .child(pill(if tone == "connected" {
                    "connected"
                } else {
                    tone
                }))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(white_a(0.75))
                        .child(text),
                ),
        );
    }
    let hover_on = on.clone();
    body = body.children(stats.and_then(|st| {
        si::performance(st, chart, window, Rc::new(move |i, w, cx| hover_on(Act::ChartHover(i), w, cx)))
    }));
    let personal = matches!(doc, Load::Ok(Some(d)) if d["caller"].is_object());
    body = match doc {
        Load::Loading => body.child(si::skeleton()),
        _ if personal => body.children(match doc {
            Load::Ok(Some(d)) => si::account(d, &bare),
            _ => None,
        }),
        _ => body
            .children(match doc {
                Load::Ok(Some(d)) => si::account(d, &bare),
                _ => None,
            })
            .child(si::learned(caps)),
    };
    body = body
        .children(crate::routes::connection(book, &info.url, circuit))
        .children(alias.and_then(|a| alias_field(a, book, on, cx)));
    body = body.child(
        div()
            .mt(px(10.))
            .flex()
            .gap(px(10.))
            .child(
                button("server-action", 44.)
                    .pt(px(2.))
                    .border_1()
                    .border_color(c(DANGER))
                    .hover(|d| d.opacity(0.75))
                    .on_click(click(on, || Act::ServerAction))
                    .child(action),
            )
            .child(
                button("server-done", 44.)
                    .border_1()
                    .border_color(white_a(0.2))
                    .hover(|d| d.opacity(0.75))
                    .on_click(click(on, || Act::Close))
                    .child(t::dialog_close()),
            ),
    );
    card("server-info", body, vh, on)
}

pub fn view(d: &NetDialog, book: &crate::routes::RouteBook, on: &OnAct, window: &mut Window, cx: &App) -> AnyElement {
    let vh = f32::from(window.viewport_size().height);
    match d {
        NetDialog::AddRelay { input, mode } => add_relay(input, mode, vh, on, cx),
        NetDialog::Relay {
            row,
            metrics,
            logs,
            mode_open,
            copied,
            alias,
            circuit,
        } => relay(row, metrics, logs, *mode_open, *copied, (book, alias.as_ref(), circuit.as_deref()), vh, on, cx),
        NetDialog::Server { info, stats, doc, caps, chart, alias, circuit } => {
            server(info, stats.as_ref(), doc, caps, chart, (book, alias.as_ref(), circuit.as_deref()), window, on, cx)
        }
    }
}

fn alias_field(a: &crate::routes::Alias, book: &crate::routes::RouteBook, on: &OnAct, cx: &App) -> Option<AnyElement> {
    let on = on.clone();
    crate::routes::alias_field(a, book, move |act, w, cx| on(Act::Alias(act), w, cx), cx)
}

/// `.relay-status-small` in a held route's tone.
fn tag_pill(t: &crate::routes::Tag) -> AnyElement {
    let (fg, bg, border) = crate::routes::tag_colors(t.cls);
    div()
        .id("relay-tag")
        .flex_shrink_0()
        .h(px(30.))
        .px(px(8.))
        .flex()
        .items_center()
        .rounded(px(20.))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_size(px(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg)
        .tip(t.title.clone())
        .child(crate::kit::spaced(t.text.to_uppercase(), 0.5))
        .into_any_element()
}

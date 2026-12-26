//! The Community Moderation console (`moderation/ModConsole.svelte`): raid triage and the two
//! containment verbs, a banlist edition and a key rotation. Ticked is kept; the unticked set is
//! what a rotation cuts.

use crate::kit::Tipped as _;
use std::collections::HashSet;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnyElement, App, Entity, FontWeight, ScrollHandle, SharedString, Window, div, px, svg};
use serde_json::Value;

use crate::composer::TextInput;
use crate::data::Store;
use crate::t;
use crate::theme::*;

const RED: u32 = 0xfc595c;
const GOLD: u32 = 0xfce459;
const AMBER: u32 = 0xfca559;

#[derive(Clone, Copy, PartialEq)]
pub enum Tab {
    Members,
    Policies,
}

pub struct Moderation {
    pub community: String,
    pub intel: Option<Value>,
    pub loading: bool,
    pub error: Option<String>,
    pub keep: HashSet<String>,
    pub filter: &'static str,
    pub query: Entity<TextInput>,
    pub busy: Option<(String, String)>,
    pub tab: Tab,
    pub scroll: ScrollHandle,
    pub policies: crate::policies::Policies,
}

pub enum Act {
    Close,
    Tab(Tab),
    Filter(&'static str),
    Keep(String),
    Revoke,
    Rotate,
    BanRotate,
    Policy(crate::policies::Act),
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

fn click(
    on: &OnAct,
    act: impl Fn() -> Act + 'static,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| on(act(), w, cx)
}

impl Moderation {
    pub fn members(&self) -> &[Value] {
        self.intel
            .as_ref()
            .and_then(|i| i["report"]["members"].as_array())
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn cut(&self) -> Vec<String> {
        self.members()
            .iter()
            .filter_map(|m| m["npub"].as_str())
            .filter(|n| !self.keep.contains(*n))
            .map(String::from)
            .collect()
    }

    pub fn invites(&self) -> usize {
        self.intel
            .as_ref()
            .and_then(|i| i["invites"].as_array())
            .map(Vec::len)
            .unwrap_or(0)
    }

    /// Protected and trusted start ticked, convicted start clear; `prev` keeps every tick the
    /// operator already gave.
    pub fn set_intel(&mut self, intel: Value, refresh: bool) {
        let seen: HashSet<String> = if refresh {
            self.members()
                .iter()
                .filter_map(|m| m["npub"].as_str().map(String::from))
                .collect()
        } else {
            HashSet::new()
        };
        let keep = intel["report"]["members"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| {
                let n = m["npub"].as_str().unwrap_or("");
                if seen.contains(n) {
                    self.keep.contains(n)
                } else {
                    m["verdict"].as_str() != Some("suspect")
                }
            })
            .filter_map(|m| m["npub"].as_str().map(String::from))
            .collect();
        self.keep = keep;
        self.intel = Some(intel);
        self.loading = false;
        self.error = None;
    }
}

/// `modAgo`: relative time that stays readable at raid speed.
pub fn ago(secs: u64) -> String {
    match secs {
        0 => t::moderation_ago_unknown(),
        s if s < 60 => t::moderation_ago_seconds(s),
        s if s < 3600 => t::moderation_ago_minutes(s / 60),
        s if s < 86400 => t::moderation_ago_hours(s / 3600),
        s if s < 86400 * 365 => t::moderation_ago_days(s / 86400),
        s => t::moderation_ago_years(s as f64 / (86400. * 365.)),
    }
    .into()
}

/// `modDisplayName`: your nickname for them, theirs here, their name, or a short key.
fn display_name(store: &Store, cid: &str, npub: &str) -> String {
    let p = store.profiles.get(npub);
    let nick = store
        .nicknames
        .get(cid)
        .and_then(|n| n.get(npub))
        .filter(|n| !n.is_empty());
    match p {
        Some(p) if !p.nickname.is_empty() => p.nickname.to_string(),
        _ if nick.is_some() => nick.cloned().unwrap_or_default(),
        Some(p) if !p.name.is_empty() => p.name.to_string(),
        Some(p) if !p.display_name.is_empty() => p.display_name.to_string(),
        _ if npub.len() > 14 => format!("{}…{}", &npub[..10], &npub[npub.len() - 4..]),
        _ => npub.to_string(),
    }
}

fn head(m: &Moderation, on: &OnAct) -> impl IntoElement {
    let name = m
        .intel
        .as_ref()
        .map(|i| {
            i["name"]
                .as_str()
                .filter(|n| !n.is_empty())
                .map_or_else(|| t::moderation_unnamed().into(), str::to_string)
        })
        .unwrap_or_default();
    let epoch = m
        .intel
        .as_ref()
        .map(|i| t::moderation_epoch(i["epoch"].as_u64().unwrap_or(0)));
    div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(18.))
        .py(px(16.))
        .border_b_1()
        .border_color(ca(57, 57, 57, 0.5))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    crate::kit::spaced(t::moderation_title().to_uppercase(), 1.6)
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(10.))
                        .line_height(px(24.))
                        .text_color(c(crate::timeline::DANGER)),
                )
                .child(
                    div()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(17.))
                        .line_height(px(22.))
                        .text_color(c(0xf6f6f6))
                        .child(name),
                ),
        )
        .children(epoch.map(|e| {
            div()
                .px(px(10.))
                .py(px(3.))
                .rounded_full()
                .border_1()
                .border_color(white_a(0.12))
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(white_a(0.45))
                .child(e)
        }))
        .child(
            div()
                .id("mod-x")
                .aria_label(t::moderation_close())
                .px(px(6.))
                .py(px(4.))
                .text_size(px(15.))
                .line_height(px(18.))
                .text_color(white_a(0.5))
                .when(m.busy.is_none(), |d| {
                    d.cursor_pointer()
                        .hover(|d| d.text_color(c(0xffffff)))
                        .on_click(click(on, || Act::Close))
                })
                .child("✕"),
        )
}

fn alert(m: &Moderation) -> Option<impl IntoElement> {
    let (title, body, working) = if let Some((t, b)) = &m.busy {
        (t.clone(), b.clone(), true)
    } else {
        let r = &m.intel.as_ref()?["report"];
        if !r["raid_detected"].as_bool().unwrap_or(false) {
            return None;
        }
        let biggest = r["cohorts"].get(0);
        let (size, from, to) = (
            r["burst_size"].as_u64().unwrap_or(0),
            r["burst_from_ms"].as_u64().unwrap_or(0),
            r["burst_to_ms"].as_u64().unwrap_or(0),
        );
        let burst = (size >= 2 && to > from)
            .then(|| t::moderation_raid_burst(size, ago(((to - from) as f64 / 1000.).round() as u64)));
        let cohort = biggest.map(|b| {
            let sample: String = b["sample"].as_str().unwrap_or("").chars().take(40).collect();
            t::moderation_raid_cohort(b["size"].as_u64().unwrap_or(0), sample)
        });
        let body: Vec<SharedString> = cohort.into_iter().chain(burst).chain([t::moderation_raid_unticked()]).collect();
        (t::moderation_raid(r["suspects"].as_u64().unwrap_or(0)).to_string(), body.join(" "), false)
    };
    let tone = c(crate::timeline::DANGER);
    let mut text = title.clone();
    text.push(' ');
    let bold = 0..title.len();
    text.push_str(body.trim_start());
    Some(
        div()
            .mx(px(18.))
            .mt(px(12.))
            .px(px(13.))
            .py(px(11.))
            .flex()
            .items_start()
            .gap(px(10.))
            .rounded(px(10.))
            .border_1()
            .when(working, |d| d.bg(white_a(0.05)).border_color(white_a(0.14)))
            .when(!working, |d| {
                d.bg(tone.opacity(0.12)).border_color(tone.opacity(0.38))
            })
            .child(
                svg()
                    .path("icons/vector_warning.svg")
                    .mt(px(2.))
                    .size(px(16.))
                    .flex_shrink_0()
                    .text_color(if working { white_a(0.6) } else { tone }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(px(13.))
                    .line_height(px(19.))
                    .text_color(white_a(0.72))
                    .child(gpui::StyledText::new(text).with_highlights([(
                        bold,
                        gpui::HighlightStyle {
                            color: Some(c(0xf6f6f6)),
                            font_weight: Some(FontWeight::BOLD),
                            ..Default::default()
                        },
                    )])),
            ),
    )
}

fn tabs(m: &Moderation, on: &OnAct) -> impl IntoElement {
    let tab = |id: &'static str, label: SharedString, which: Tab| {
        let active = m.tab == which;
        div()
            .id(id)
            .px(px(2.))
            .py(px(11.))
            .mb(px(-1.))
            .border_b_2()
            .border_color(if active {
                c(ACCENT)
            } else {
                gpui::transparent_black()
            })
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(14.))
            .line_height(px(17.))
            .text_color(if active { c(0xffffff) } else { white_a(0.42) })
            .cursor_pointer()
            .when(!active, |d| d.hover(|d| d.text_color(white_a(0.72))))
            .on_click(click(on, move || Act::Tab(which)))
            .child(label)
    };
    div()
        .flex_shrink_0()
        .px(px(18.))
        .flex()
        .gap(px(22.))
        .border_b_1()
        .border_color(white_a(0.08))
        .child(tab("mod-tab-members", t::moderation_tab_members(), Tab::Members))
        .child(tab("mod-tab-policies", t::moderation_tab_policies(), Tab::Policies))
}

fn stats(m: &Moderation) -> impl IntoElement {
    let cells: Vec<(u64, SharedString, gpui::Hsla)> = match &m.intel {
        None => Vec::new(),
        Some(i) => {
            let r = &i["report"];
            let unlisted: HashSet<&str> = i["unlisted"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let members = m.members();
            let flagged = members
                .iter()
                .filter(|x| x["verdict"].as_str() == Some("suspect"))
                .count() as u64;
            vec![
                (
                    members
                        .iter()
                        .filter(|x| !unlisted.contains(x["npub"].as_str().unwrap_or("")))
                        .count() as u64,
                    t::moderation_stat_members(),
                    white_a(0.92),
                ),
                (r["trusted"].as_u64().unwrap_or(0), t::moderation_stat_trusted(), c(ACCENT)),
                (r["protected"].as_u64().unwrap_or(0), t::moderation_stat_staff(), c(GOLD)),
                (
                    flagged,
                    t::moderation_stat_flagged(),
                    if flagged > 0 { c(RED) } else { white_a(0.92) },
                ),
            ]
        }
    };
    div()
        .flex_shrink_0()
        .mx(px(18.))
        .mt(px(14.))
        .flex()
        .rounded(px(12.))
        .overflow_hidden()
        .bg(white_a(0.028))
        .border_1()
        .border_color(white_a(0.06))
        .children(cells.into_iter().enumerate().map(|(i, (n, label, tone))| {
            div()
                .flex_grow(1.)
                .min_w_0()
                .relative()
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(4.))
                .px(px(14.))
                .py(px(12.))
                .when(i > 0, |d| {
                    d.child(
                        div()
                            .absolute()
                            .left_0()
                            .top(gpui::relative(0.22))
                            .bottom(gpui::relative(0.22))
                            .w(px(1.))
                            .bg(white_a(0.07)),
                    )
                })
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(21.))
                        .line_height(px(22.))
                        .text_color(tone)
                        .child(crate::lang::num(n)),
                )
                .child(
                    crate::kit::spaced_cut(label.to_uppercase(), 0.95)
                        .text_size(px(10.5))
                        .line_height(px(11.5))
                        .text_color(white_a(0.4)),
                )
        }))
}

fn chips(m: &Moderation, on: &OnAct) -> impl IntoElement {
    let all = m.members().len();
    let cut = m.cut().len();
    let counts = [
        ("all", t::moderation_filter_all(), all),
        ("cut", t::moderation_filter_removing(), cut),
        ("keep", t::moderation_filter_staying(), all - cut),
    ];
    div()
        .flex()
        .gap(px(6.))
        .children(counts.into_iter().map(|(id, label, n)| {
            let active = m.filter == id;
            div()
                .id(SharedString::from(format!("mod-chip-{id}")))
                .px(px(11.))
                .py(px(7.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(9.))
                .border_1()
                .border_color(if active {
                    white_a(0.22)
                } else {
                    ca(57, 57, 57, 0.6)
                })
                .bg(if active { white_a(0.09) } else { white_a(0.03) })
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(if active { c(0xffffff) } else { white_a(0.6) })
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.07)).text_color(c(0xffffff)))
                .on_click(click(on, move || Act::Filter(id)))
                .child(label)
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(if active { white_a(0.75) } else { white_a(0.4) })
                        .child(crate::lang::num(n)),
                )
        }))
}

/// The reasons a row spells out on a line of its own.
fn why_of<'a>(reasons: &[&'a str]) -> Vec<&'a str> {
    reasons
        .iter()
        .copied()
        .filter(|r| {
            // i18n-exempt: needles in core's English reasons
            !matches!(*r, "Long-standing member" | "Holds a role" | "Community owner")
        })
        .collect()
}

/// A row's height: its padding and two lines, or three with its reasons. Fixed, so only the rows
/// in view are built.
fn row_h(x: &Value) -> f32 {
    let reasons: Vec<&str> = x["reasons"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    if why_of(&reasons).is_empty() { ROW_H } else { ROW_H + 17. }
}

const ROW_H: f32 = 46.;

fn row(m: &Moderation, store: &Store, x: &Value, on: &OnAct) -> impl IntoElement {
    let npub = x["npub"].as_str().unwrap_or("").to_string();
    let kept = m.keep.contains(&npub);
    let verdict = x["verdict"].as_str().unwrap_or("");
    let locked = verdict == "protected";
    let reasons: Vec<&str> = x["reasons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let why = why_of(&reasons);
    let flag = |k: &str| x[k].as_bool().unwrap_or(false);
    let badge = if flag("is_owner") {
        Some(t::moderation_badge_owner())
    } else if flag("is_me") {
        Some(t::moderation_badge_you())
    } else if flag("is_admin") {
        Some(t::moderation_badge_staff())
    } else if verdict == "trusted" {
        Some(t::moderation_badge_regular())
    } else if verdict == "neutral" && !reasons.is_empty() {
        Some(t::moderation_badge_check())
    } else {
        None
    }
    .map(|b| b.to_uppercase());
    let badge_tone = match verdict {
        "trusted" => Some(c(ACCENT)),
        "protected" => Some(c(GOLD)),
        "neutral" => Some(c(AMBER)),
        _ => None,
    };
    let rail = if !kept {
        Some(c(RED))
    } else {
        match verdict {
            "protected" => Some(c(GOLD)),
            "trusted" => Some(c(ACCENT).opacity(0.55)),
            "suspect" => Some(c(RED)),
            _ => None,
        }
    };
    #[derive(Clone, Copy)]
    enum Look {
        Plain,
        Strong,
        Dot,
        Unknown,
    }
    let mut meta: Vec<(String, Look)> = Vec::new();
    let add = |meta: &mut Vec<(String, Look)>, html: SharedString| {
        meta.extend(crate::kit::runs(&html).into_iter().map(|(t, b)| (t, if b { Look::Strong } else { Look::Plain })))
    };
    let tenure = x["tenure_secs"].as_u64().unwrap_or(0);
    let dot = || ("  ·  ".to_string(), Look::Dot);
    if tenure > 0 {
        add(&mut meta, t::moderation_meta_here(ago(tenure)));
    } else {
        meta.push((t::moderation_meta_age_unknown().into(), Look::Unknown));
    }
    meta.push(dot());
    add(&mut meta, t::moderation_meta_messages(x["messages"].as_u64().unwrap_or(0)));
    let distinct = x["distinct"].as_u64().unwrap_or(0);
    if distinct > 0 {
        meta.push(dot());
        add(&mut meta, t::moderation_meta_distinct(distinct));
    }
    if let Some(label) = x["invite_label"].as_str() {
        meta.push(dot());
        add(&mut meta, t::moderation_meta_via(crate::kit::escape(label)));
    }
    let mut text = String::new();
    let mut highlights = Vec::new();
    for (t, look) in meta {
        let style = match look {
            Look::Strong => Some(gpui::HighlightStyle { color: Some(white_a(0.62)), ..Default::default() }),
            Look::Dot => Some(gpui::HighlightStyle { color: Some(white_a(0.22)), ..Default::default() }),
            Look::Unknown => Some(gpui::HighlightStyle {
                color: Some(white_a(0.34)),
                font_style: Some(gpui::FontStyle::Italic),
                ..Default::default()
            }),
            Look::Plain => None,
        };
        if let Some(st) = style {
            highlights.push((text.len()..text.len() + t.len(), st));
        }
        text.push_str(&t);
    }
    let busy = m.busy.is_some();
    let key = npub.clone();
    let group = SharedString::from(format!("mod-row-{npub}"));
    div()
        .id(group.clone())
        .when(locked, |d| d.tip(reasons.first().map_or_else(t::moderation_protected, |r| SharedString::from(crate::coretext::say(r).into_owned()))))
        .group(group.clone())
        .relative()
        .h(px(row_h(x)))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(11.))
        .pl(px(14.))
        .pr(px(10.))
        .py(px(6.))
        .rounded(px(10.))
        .when(!kept, |d| d.bg(c(RED).opacity(0.07)))
        .hover(|d| d.bg(white_a(0.045)))
        .when(!locked && !busy, |d| {
            d.cursor_pointer()
                .on_click(click(on, move || Act::Keep(key.clone())))
        })
        .children(rail.map(|r| {
            div()
                .absolute()
                .left(px(3.))
                .top(px(8.))
                .bottom(px(8.))
                .w(px(2.))
                .rounded(px(2.))
                .bg(r)
        }))
        .child(
            div()
                .size(px(19.))
                .flex_shrink_0()
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .when(locked, |d| d.opacity(0.4))
                .when(kept, |d| {
                    d.bg(c(ACCENT).opacity(0.42))
                        .group_hover(group.clone(), |d| d.bg(c(ACCENT)))
                        .child(
                            svg()
                                .path("icons/check.svg")
                                .size(px(13.))
                                .text_color(ca(6, 18, 13, 0.82)),
                        )
                })
                .when(!kept, |d| {
                    d.border(px(1.5)).border_color(c(RED).opacity(0.55))
                }),
        )
        .child(
            div()
                .size(px(30.))
                .flex_shrink_0()
                .when(!kept, |d| d.opacity(0.55))
                .child(crate::ui::avatar(store, &npub, 30.)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(13.5))
                                .line_height(px(18.))
                                .text_color(c(0xf6f6f6))
                                .when(!kept, |d| d.opacity(0.72))
                                .child(display_name(store, &m.community, &npub)),
                        )
                        .children(badge.map(|b| {
                            let tone = badge_tone.unwrap_or(white_a(0.6));
                            crate::kit::spaced(b, 0.72)
                                .flex_shrink_0()
                                .px(px(6.))
                                .py(px(2.))
                                .rounded(px(5.))
                                .bg(tone.opacity(0.14))
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(9.))
                                .line_height(px(13.))
                                .text_color(tone)
                        })),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(11.))
                        .line_height(px(15.))
                        .text_color(white_a(0.42))
                        .child(gpui::StyledText::new(text).with_highlights(highlights)),
                )
                .when(!why.is_empty(), |d| {
                    d.child(
                        div()
                            .truncate()
                            .text_size(px(11.5))
                            .line_height(px(16.))
                            .text_color(white_a(0.5))
                            .child(why.iter().map(|r| crate::coretext::say(r)).collect::<Vec<_>>().join(" · ")),
                    )
                }),
        )
}

fn list(m: &Moderation, store: &Store, on: &OnAct, cx: &App) -> AnyElement {
    let empty = |text: String| {
        div()
            .h(px(140.))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(13.))
            .text_color(white_a(0.4))
            .child(text)
            .into_any_element()
    };
    if m.loading {
        return div()
            .h(px(140.))
            .flex()
            .items_center()
            .justify_center()
            .child(
                svg()
                    .path("icons/loading.svg")
                    .size(px(22.))
                    .text_color(white_a(0.4)),
            )
            .into_any_element();
    }
    if let Some(e) = &m.error {
        return empty(crate::coretext::say(e).into_owned());
    }
    let q = m.query.read(cx).text().trim().to_lowercase();
    let rows: Vec<&Value> = m
        .members()
        .iter()
        .filter(|x| {
            let n = x["npub"].as_str().unwrap_or("");
            match m.filter {
                "cut" if m.keep.contains(n) => return false,
                "keep" if !m.keep.contains(n) => return false,
                _ => {}
            }
            q.is_empty()
                || format!(
                    "{} {} {n}",
                    display_name(store, &m.community, n),
                    store.name(n)
                )
                .to_lowercase()
                .contains(&q)
        })
        .collect();
    if rows.is_empty() {
        return empty(t::moderation_no_match().into());
    }
    // Only the rows in view (and a few either side) are built; spacers keep the list's height.
    let top = -f32::from(m.scroll.offset().y);
    let seen = f32::from(m.scroll.bounds().size.height).max(800.);
    let (from, to) = (top - 400., top + seen + 400.);
    let (mut above, mut below, mut y) = (0f32, 0f32, 0f32);
    let mut shown = Vec::new();
    for x in rows {
        let h = row_h(x);
        if y + h < from {
            above += h;
        } else if y > to {
            below += h;
        } else {
            shown.push(x);
        }
        y += h;
    }
    div()
        .flex()
        .flex_col()
        .child(div().h(px(above)))
        .children(shown.into_iter().map(|x| row(m, store, x, on)))
        .child(div().h(px(below)))
        .into_any_element()
}

fn mod_btn(
    id: &'static str,
    icon: &'static str,
    label: SharedString,
    danger: bool,
    live: bool,
    on: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    narrow: bool,
) -> gpui::Stateful<gpui::Div> {
    let red = c(crate::timeline::DANGER);
    let (line, cut) = crate::kit::fit_line(label.clone());
    div()
        .id(id)
        .when(narrow, |d| d.flex_grow(1.).min_w_0().justify_center())
        .px(px(14.))
        .py(px(9.))
        .flex()
        .items_center()
        .gap(px(7.))
        .rounded(px(10.))
        .border_1()
        .when(danger, |d| {
            d.bg(red.opacity(0.16)).border_color(red.opacity(0.45))
        })
        .when(!danger, |d| d.bg(white_a(0.05)).border_color(white_a(0.12)))
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(13.))
        .line_height(px(16.))
        .text_color(c(0xf6f6f6))
        .when(!live, |d| d.opacity(0.38))
        .when(live, |d| {
            d.cursor_pointer()
                .when(danger, |d| {
                    d.hover(|d| d.bg(red.opacity(0.26)).border_color(red.opacity(0.65)))
                })
                .when(!danger, |d| {
                    d.hover(|d| d.bg(white_a(0.1)).border_color(white_a(0.24)))
                })
                .on_click(on)
        })
        .child(
            svg()
                .path(icon)
                .size(px(15.))
                .flex_shrink_0()
                .text_color(if danger { red } else { white_a(0.75) }),
        )
        .child(line)
        .tooltip(crate::kit::cut_tip(cut, label))
}

fn foot(m: &Moderation, narrow: bool, on: &OnAct) -> impl IntoElement {
    let total = m.members().len();
    let cut = m.cut().len();
    let invites = m.invites();
    let (count, max) = m
        .intel
        .as_ref()
        .map(|i| {
            (
                i["banlist_count"].as_u64().unwrap_or(0) as usize,
                i["banlist_max"].as_u64().unwrap_or(500) as usize,
            )
        })
        .unwrap_or((0, 500));
    let over = cut > max.saturating_sub(count);
    let idle = m.busy.is_none() && m.intel.is_some();
    let n = |html: SharedString, tone: gpui::Hsla| {
        div().flex().items_baseline().gap(px(4.)).keep_ltr().children(
            crate::kit::visual(crate::kit::runs(&html)).into_iter().filter(|(t, _)| !t.trim().is_empty()).map(move |(t, b)| {
                let d = div().child(t.trim().to_string());
                if b { d.font_weight(FontWeight::SEMIBOLD).text_size(px(13.5)).text_color(tone) } else { d }
            }),
        )
    };
    div()
        .flex_shrink_0()
        .relative()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(18.))
        .py(px(13.))
        .mt(px(4.))
        .bg(c(0x101010))
        .border_t_1()
        .border_color(ca(57, 57, 57, 0.5))
        .when(narrow, |d| d.flex_wrap())
        .child(
            div()
                .when(narrow, |d| d.w_full().justify_center())
                .when(!narrow, |d| d.flex_1())
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(14.))
                .text_size(px(12.))
                .text_color(white_a(0.42))
                .child(n(t::moderation_staying(total - cut), c(ACCENT)))
                .when(cut > 0, |d| d.child(n(t::moderation_removing(cut), c(crate::timeline::DANGER))))
                .child(
                    div()
                        .ml_auto()
                        .pr(px(6.))
                        .text_color(white_a(0.3))
                        .children(m.intel.as_ref().map(|_| t::moderation_banlist(count, max))),
                ),
        )
        .child(
            div()
                .flex()
                .gap(px(8.))
                .when(narrow, |d| d.w_full().flex_wrap())
                .child(mod_btn(
                    "mod-revoke",
                    "icons/locked.svg",
                    if invites > 0 { t::moderation_revoke(invites) } else { t::moderation_no_invites() },
                    false,
                    idle && invites > 0,
                    click(on, || Act::Revoke),
                    narrow,
                ))
                .child(mod_btn(
                    "mod-rotate",
                    "icons/refresh.svg",
                    if cut > 0 { t::moderation_remove_rotate(cut) } else { t::moderation_rotate() },
                    false,
                    idle,
                    click(on, || Act::Rotate),
                    narrow,
                ))
                .child(mod_btn(
                    "mod-ban",
                    "icons/x-user.svg",
                    if cut > 0 { t::moderation_ban_rotate_count(cut) } else { t::moderation_ban_rotate() },
                    true,
                    idle && cut > 0 && !over,
                    click(on, || Act::BanRotate),
                    narrow,
                )
                .when(over && m.intel.is_some(), |d| {
                    let room = max.saturating_sub(count);
                    d.tip(t::moderation_banlist_full(max, room))
                })),
        )
}

pub fn view(
    m: &Moderation,
    store: &Store,
    viewport: f32,
    on: &OnAct,
    cx: &App,
) -> impl IntoElement + use<> {
    let members = m.tab == Tab::Members;
    let narrow = viewport <= 620.;
    let body = if members {
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(stats(m))
            .child(div().flex_shrink_0().mx(px(18.)).mt(px(12.)).text_size(px(12.)).line_height(px(18.)).text_color(white_a(0.44)).child(t::moderation_kept_note()))
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(18.))
                    .py(px(12.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(220.))
                            .h(px(36.))
                            .relative()
                            .flex()
                            .items_center()
                            .pl(px(36.))
                            .pr(px(12.))
                            .rounded(px(9.))
                            .border_1()
                            .border_color(ca(57, 57, 57, 0.6))
                            .bg(white_a(0.03))
                            .overflow_hidden()
                            .child(svg().path("icons/search.svg").absolute().left(px(12.)).top(px(10.)).size(px(15.)).text_color(white_a(0.35)))
                            .child(div().flex_1().min_w_0().child(m.query.clone())),
                    )
                    .child(chips(m, on)),
            )
            .child(div().id("mod-list").flex_1().min_h_0().overflow_y_scroll().track_scroll(&m.scroll).px(px(12.)).pb(px(10.)).child(list(m, store, on, cx)))
            .child(foot(m, narrow, on))
            .into_any_element()
    } else {
        crate::policies::view(
            &m.policies,
            m,
            store,
            (if narrow { viewport } else { (viewport - 52.).min(1040.) }) - 38.,
            on,
            cx,
        )
    };
    let close = on.clone();
    gpui::deferred(
        div()
            .id("mod-overlay")
            .absolute()
            .inset_0()
            .bg(ca(0, 0, 0, 0.88))
            .flex()
            .items_center()
            .justify_center()
            .when(!narrow, |d| d.p(px(26.)))
            .occlude()
            .on_click(move |_, w, cx| close(Act::Close, w, cx))
            .child(crate::kit::pop(
                "mod-pop",
                div()
                    .id("mod-card")
                    .w_full()
                    .max_h_full()
                    .min_h(px(300.))
                    .flex()
                    .flex_col()
                    .when(narrow, |d| d.h_full())
                    .when(!narrow, |d| d.max_w(px(1040.)).rounded(px(18.)).border_1().border_color(c(0x2c2e2f)))
                    .bg(c(0x101010))
                    .overflow_hidden()
                    .font_family(INTER)
                    .occlude()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(head(m, on))
                    .children(alert(m))
                    .child(tabs(m, on))
                    .child(body),
                160,
            )),
    )
    .with_priority(12)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages() {
        assert_eq!(ago(40), "40s");
        assert_eq!(ago(240), "4m");
        assert_eq!(ago(86400 * 2), "2d");
    }
}

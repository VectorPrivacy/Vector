//! Community Settings (`community/CommunitySettings.svelte`): the settings layout in a card over
//! the app. Overview, Relays and Bans edit a draft behind one save bar; closing with unsaved
//! changes is refused, and the bar says why.

use crate::kit::Tipped as _;
use std::collections::HashSet;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnimationExt as _, AnyElement, App, Entity, FontWeight, ScrollHandle, SharedString, Window, div, px, svg};
use crate::pic::img;

use crate::composer::TextInput;
use crate::data::Store;
use crate::t;
use crate::settings::{Anchor, Category, NavOn, anchor};
use crate::theme::*;

pub const NAME_MAX: usize = 32;
pub const DESCRIPTION_MAX: usize = 500;
pub const RELAYS_MAX: usize = 5;
pub const VOICE_RELAYS_MAX: usize = 8;
pub const BANS_MAX: usize = 500;
/// A dropdown's list draws over the card, which is itself deferred at 12.
pub const LIST_PRIORITY: usize = 13;

pub struct Saved {
    pub name: String,
    pub description: String,
    pub relays: Vec<String>,
    pub voice: Vec<String>,
    /// The chat channel Join/Leave lines go to, `None` while they're off.
    pub lines: Option<String>,
    /// The channel new members open first, `None` for the default.
    pub landing: Option<String>,
}

/// A channel the System Messages and Landing Channel pickers offer.
pub struct PickChannel {
    pub id: &'static str,
    pub name: &'static str,
    pub private: bool,
    pub chat: bool,
}

#[derive(Default)]
pub struct Audit {
    pub loaded: bool,
    pub loading: bool,
    pub error: Option<String>,
    pub entries: Vec<serde_json::Value>,
    pub compacted: bool,
    pub action: &'static str,
    pub open: HashSet<String>,
    pub shown: usize,
    pub filter_open: bool,
}

pub const AUDIT_PAGE: usize = 50;

/// The Sync Report: how this device reads the community's control plane.
#[derive(Default)]
pub struct Report {
    pub loading: bool,
    pub error: Option<String>,
    pub data: Option<serde_json::Value>,
    pub text: SharedString,
}

/// A picked image awaiting Save: the file, the part to upload, and what shows meanwhile.
pub struct Pick {
    pub path: std::path::PathBuf,
    pub crop: Option<vector_core::image_crop::CropRect>,
    pub preview: std::sync::Arc<gpui::RenderImage>,
    pub natural: (u32, u32),
    /// The crop cut out of `preview`, so corners can round it.
    pub cut: Option<std::sync::Arc<gpui::RenderImage>>,
}

impl Pick {
    pub fn set_crop(&mut self, crop: vector_core::image_crop::CropRect) {
        self.cut = cut_out(&self.preview, self.natural, &crop);
        self.crop = Some(crop);
    }
}

fn cut_out(
    image: &gpui::RenderImage,
    natural: (u32, u32),
    r: &vector_core::image_crop::CropRect,
) -> Option<std::sync::Arc<gpui::RenderImage>> {
    let size = image.size(0);
    let (pw, ph) = (size.width.0 as u32, size.height.0 as u32);
    let k = pw as f32 / natural.0.max(1) as f32;
    let x = ((r.x as f32 * k) as u32).min(pw.saturating_sub(1));
    let y = ((r.y as f32 * k) as u32).min(ph.saturating_sub(1));
    let w = ((r.w as f32 * k).round() as u32).clamp(1, pw - x);
    let h = ((r.h as f32 * k).round() as u32).clamp(1, ph - y);
    let src = image.as_bytes(0)?;
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for row in y..y + h {
        let at = ((row * pw + x) * 4) as usize;
        out.extend_from_slice(src.get(at..at + (w * 4) as usize)?);
    }
    let buf = image::RgbaImage::from_raw(w, h, out)?;
    Some(std::sync::Arc::new(gpui::RenderImage::new(vec![image::Frame::new(buf)])))
}

pub struct CommSettings {
    pub community: String,
    pub section: &'static str,
    pub anchor: Option<&'static str>,
    pub search: Entity<TextInput>,
    pub scroll: ScrollHandle,
    pub caps: HashSet<String>,
    pub saved: Saved,
    pub name: Entity<TextInput>,
    pub description: Entity<TextInput>,
    pub relays: Vec<String>,
    pub voice: Vec<String>,
    pub lines: Option<String>,
    pub landing: Option<String>,
    pub pick: Vec<PickChannel>,
    /// The picker open, by name.
    pub open_select: Option<&'static str>,
    pub relay_input: Entity<TextInput>,
    pub voice_input: Entity<TextInput>,
    pub relay_edit: Option<(usize, Entity<TextInput>)>,
    pub relay_error: Option<String>,
    pub voice_error: Option<String>,
    pub bans: Vec<String>,
    pub ban_query: Entity<TextInput>,
    pub ban_sel: HashSet<String>,
    pub unbanning: bool,
    pub audit: Audit,
    pub advanced: bool,
    pub report: Option<Report>,
    pub roles: crate::roles::Roles,
    pub role_name: Entity<TextInput>,
    pub role_query: Entity<TextInput>,
    pub role_hex: Option<Entity<TextInput>>,
    pub audit_query: Entity<TextInput>,
    pub saving: bool,
    /// Upload percent while an image saves.
    pub progress: Option<u8>,
    pub icon_pick: Option<Pick>,
    pub icon_removed: bool,
    pub banner_pick: Option<Pick>,
    pub banner_removed: bool,
    /// A refused close: the bar says why until this passes.
    pub warn_until: Option<web_time::Instant>,
}

pub enum Act {
    ExplainAuth,
    PickIcon,
    PickBanner,
    RemoveIcon,
    RemoveBanner,
    Close,
    Section(&'static str),
    Anchor(&'static str, &'static str),
    /// The wheel moved on from an anchor jumped to.
    Scrolled,
    ClearSearch,
    AddRelay,
    RemoveRelay(usize),
    EditRelay(usize),
    CommitEdit,
    CancelEdit,
    AddVoice,
    RemoveVoice(usize),
    Select(&'static str),
    Lines(&'static str),
    Landing(&'static str),
    Ban(String),
    BanAll,
    ClearBans,
    Unban,
    Reset,
    Save,
    Learn,
    AuditRefresh,
    AuditToggle(String),
    AuditMore,
    AuditFilter,
    AuditPick(&'static str),
    SyncReport,
    ReportClose,
    ReportCopy,
    Role(crate::roles::Act),
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

pub(crate) fn click(
    on: &OnAct,
    act: impl Fn() -> Act + 'static,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| on(act(), w, cx)
}

impl CommSettings {
    pub fn can(&self, cap: &str) -> bool {
        self.caps.contains(cap)
    }

    pub fn overview_dirty(&self, cx: &App) -> bool {
        self.name.read(cx).text() != self.saved.name
            || self.description.read(cx).text() != self.saved.description
            || self.icon_pick.is_some()
            || self.banner_pick.is_some()
            || self.icon_removed
            || self.banner_removed
            || self.lines != self.saved.lines
            || self.landing != self.saved.landing
    }

    pub fn roles_dirty(&self, cx: &App) -> bool {
        self.roles.order.is_some() || self.roles.edit_dirty(self.role_name.read(cx).text())
    }

    pub fn dirty(&self, cx: &App) -> bool {
        self.overview_dirty(cx)
            || self.relays != self.saved.relays
            || self.voice != self.saved.voice
            || self.roles_dirty(cx)
    }

    pub fn warn(&self) -> bool {
        self.warn_until
            .is_some_and(|t| web_time::Instant::now() < t)
    }

    pub fn sections(&self) -> Vec<Category> {
        let section = |id, label, icon, anchors: Vec<Anchor>| Category {
            id,
            label,
            icon,
            danger: false,
            anchors,
        };
        let mut out = vec![
            section(
"overview", t::community_settings_page_overview, "info",
                vec![
                    anchor("identity", t::community_settings_section_identity, t::community_settings_section_identity_keys),
                    anchor("banner", t::community_settings_section_banner, t::community_settings_section_banner_keys),
                    anchor("description", t::community_settings_section_description, t::community_settings_section_description_keys),
                    anchor("system-messages", t::community_settings_section_system_messages, t::community_settings_section_system_messages_keys),
                    anchor("landing-channel", t::community_settings_section_landing_channel, t::community_settings_section_landing_channel_keys),
                ],
            ),
            section(
"relays", t::community_settings_page_relays, "globe",
                vec![
                    anchor("relay-list", t::community_settings_section_relay_list, t::community_settings_section_relay_list_keys),
                    anchor("voice-relays", t::community_settings_section_voice_relays, t::community_settings_section_voice_relays_keys),
                ],
            ),
        ];
        if self.can("manage_roles") {
            out.push(section(
"roles", t::community_settings_page_roles, "shield-filled",
                crate::roles::anchors(&self.roles),
            ));
        }
        if self.can("ban") {
            out.push(section(
"bans", t::community_settings_page_bans, "x-user",
                vec![anchor("ban-list", t::community_settings_section_ban_list, t::community_settings_section_ban_list_keys)],
            ));
        }
        if self.can("view_audit_log") {
            out.push(section(
"audit", t::community_settings_page_audit, "clock",
                vec![anchor("audit-list", t::community_settings_section_audit_list, t::community_settings_section_audit_list_keys)],
            ));
        }
        out
    }
}

/// `relayAddress`: `raw` as a relay the list can hold, or why not.
pub fn relay_address(raw: &str, list: &[String], except: Option<usize>) -> Result<String, String> {
    let mut text = raw.trim().to_string();
    if text.is_empty() {
        return Err(String::new());
    }
    if !text.contains("://") {
        text = format!("wss://{text}");
    }
    let (scheme, rest) = text.split_once("://").unwrap_or(("", ""));
    let host = rest
        .split(['/', ':', '?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if host.is_empty() || host.contains(char::is_whitespace) {
        return Err(t::community_settings_relay_invalid().into());
    }
    let native = host.ends_with(".onion") || host.ends_with(".i2p");
    let scheme = scheme.to_ascii_lowercase();
    if !(scheme == "wss" || (scheme == "ws" && native)) {
        return Err(t::community_settings_relay_scheme().into());
    }
    let address = text.trim_end_matches('/').to_string();
    let same = |a: &String| a.trim_end_matches('/').eq_ignore_ascii_case(&address);
    if list
        .iter()
        .enumerate()
        .any(|(i, r)| Some(i) != except && same(r))
    {
        return Err(t::community_settings_relay_listed().into());
    }
    Ok(address)
}

/// A voice relay as the list holds it (`https://host/`), or why not.
pub fn voice_address(raw: &str, list: &[String]) -> Result<String, String> {
    let mut text = raw.trim().to_string();
    if text.is_empty() {
        return Err(String::new());
    }
    if !text.contains("://") {
        text = format!("https://{text}");
    }
    let (scheme, rest) = text.split_once("://").unwrap_or(("", ""));
    if !scheme.eq_ignore_ascii_case("https") {
        return Err(t::community_settings_voice_relay_scheme().into());
    }
    if rest.split(['/', '?', '#']).next().unwrap_or("").is_empty() {
        return Err(t::community_settings_relay_invalid().into());
    }
    let normal = format!("{}/", text.trim_end_matches('/'));
    if list.contains(&normal) {
        return Err(t::community_settings_relay_listed().into());
    }
    if list.len() >= VOICE_RELAYS_MAX {
        return Err(t::community_settings_voice_relays_max(VOICE_RELAYS_MAX).into());
    }
    Ok(normal)
}

pub(crate) fn heading(text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .mb(px(20.))
        .text_size(px(24.))
        .line_height(px(28.))
        .font_weight(FontWeight::BOLD)
        .text_color(c(0xffffff))
        .child(text.into())
}

pub(crate) fn lede(text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .mt(px(-8.))
        .mb(px(18.))
        .text_size(px(14.))
        .line_height(px(21.))
        .text_color(c(0x9a9a9a))
        .child(text.into())
}

pub(crate) fn hint(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .text_size(px(12.5))
        .line_height(px(18.125))
        .text_color(c(0x7a7a7a))
        .child(text.into())
}

thread_local! {
    /// While Community Settings builds, its scroll: each block notes where it sits in it.
    static SCROLL: std::cell::RefCell<Option<ScrollHandle>> = const { std::cell::RefCell::new(None) };
    /// Each block's top in the scrolled content, in order, as last laid out.
    static TOPS: std::cell::RefCell<Vec<gpui::Pixels>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Where the `ix`th block of the open section starts in its scroll.
pub fn block_top(ix: usize) -> Option<gpui::Pixels> {
    TOPS.with(|t| t.borrow().get(ix).copied())
}

pub(crate) fn block(first: bool, body: impl IntoElement) -> impl IntoElement {
    let mark = SCROLL.with(|s| s.borrow().clone()).map(|h| {
        gpui::canvas(
            move |b, _, _| TOPS.with(|t| t.borrow_mut().push(b.origin.y - h.bounds().top() - h.offset().y)),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_0()
    });
    div()
        .relative()
        .pt(px(30.))
        .pb(px(34.))
        .when(!first, |d| d.border_t_1().border_color(c(0x262626)))
        .child(body)
        .children(mark)
}

pub(crate) fn field_head(
    label: impl Into<SharedString>,
    count: Option<(usize, usize, bool)>,
) -> impl IntoElement {
    div()
        .mb(px(8.))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(13.))
                .line_height(px(24.))
                .text_color(c(0xcfcfcf))
                .child(label.into()),
        )
        .children(count.map(|(n, max, warn)| {
            div()
                .text_size(px(12.))
                .line_height(px(24.))
                .text_color(if warn {
                    c(crate::timeline::DANGER)
                } else {
                    c(0x6f6f6f)
                })
                .child(format!("{n}/{max}"))
        }))
}

pub(crate) fn input_box(input: &Entity<TextInput>, h: f32, editable: bool) -> gpui::Div {
    div()
        .h(px(h))
        .px(px(13.))
        .rounded(px(10.))
        .border_1()
        .border_color(c(0x2c2c2c))
        .bg(c(0x111111))
        .flex()
        .items_center()
        .overflow_hidden()
        .when(!editable, |d| d.opacity(0.6))
        .child(div().flex_1().min_w_0().child(input.clone()))
}

pub(crate) fn save_btn(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    live: bool,
    on: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id.into())
        .h(px(34.))
        .px(px(14.))
        .flex_shrink_0()
        .rounded(px(8.))
        .bg(c(PRIMARY))
        .flex()
        .items_center()
        .justify_center()
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(14.))
        .text_color(c(0x000000))
        .when(!live, |d| d.opacity(0.45))
        .when(live, |d| {
            d.cursor_pointer().hover(|d| d.opacity(0.9)).on_click(on)
        })
        .child(label.into())
}

fn edit_veil() -> gpui::Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(ca(0, 0, 0, 0.55))
        .invisible()
        .child(
            svg()
                .path("icons/edit.svg")
                .size(px(22.))
                .text_color(c(0xffffff)),
        )
}

fn new_tag() -> gpui::Div {
    div()
        .absolute()
        .right(px(6.))
        .bottom(px(6.))
        .px(px(7.))
        .py(px(1.))
        .rounded(px(8.))
        .bg(c(PRIMARY))
        .text_color(c(0x000000))
        .font_weight(FontWeight::BOLD)
        .text_size(px(10.))
        .line_height(px(16.))
        .child(t::community_settings_new())
}

fn remove_btn(
    id: &'static str,
    label: SharedString,
    on: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(6.))
        .py(px(2.))
        .text_size(px(12.5))
        .line_height(px(24.))
        .text_color(c(0x8a8a8a))
        .cursor_pointer()
        .hover(|d| d.text_color(c(crate::timeline::DANGER)))
        .on_click(on)
        .child(label)
}

/// A pick's crop, drawn at `width` like `.banner-art` with a rect.
pub fn cut(p: &Pick, width: f32, height: f32, radius: f32) -> AnyElement {
    if let Some(cut) = &p.cut {
        return img(cut.clone())
            .w(px(width))
            .h(px(height))
            .rounded(px(radius))
            .object_fit(gpui::ObjectFit::Cover)
            .into_any_element();
    }
    let (nw, nh) = (p.natural.0.max(1) as f32, p.natural.1.max(1) as f32);
    let (x, y, w) = match p.crop {
        Some(r) => (r.x as f32, r.y as f32, r.w.max(1) as f32),
        None => {
            let w = nw.min(nh * width / height);
            ((nw - w) / 2., (nh - w * height / width) / 2., w)
        }
    };
    let k = width / w;
    div()
        .relative()
        .w(px(width))
        .h(px(height))
        .overflow_hidden()
        .rounded(px(radius))
        .when(!p.preview.is_cut_out(), |d| d.bg(c(0x484848)))
        .child(
            img(p.preview.clone())
                .absolute()
                .left(px(-x * k))
                .top(px(-y * k))
                .w(px(nw * k))
                .h(px(nh * k)),
        )
        .into_any_element()
}

fn overview(m: &CommSettings, store: &Store, compact: bool, on: &OnAct, cx: &App) -> AnyElement {
    let editable = m.can("manage_metadata");
    let name_len = m.name.read(cx).text().chars().count();
    let desc_len = m.description.read(cx).text().chars().count();
    let saved_icon = (!m.icon_removed)
        .then(|| store.icon(&m.community))
        .flatten();
    let has_icon = m.icon_pick.is_some() || saved_icon.is_some();
    let tiled = match &m.icon_pick {
        Some(p) => !p.preview.is_cut_out(),
        None => saved_icon.is_none(),
    };
    let icon: AnyElement = match (&m.icon_pick, saved_icon) {
        (Some(p), _) => cut(p, 88., 88., 24.),
        (None, Some(path)) => img(path)
            .size_full()
            .rounded(px(24.))
            .object_fit(gpui::ObjectFit::Cover)
            .plate(gpui::Plate { fill: c(0x161616), ..Default::default() })
            .into_any_element(),
        (None, None) => img(crate::theme::group_face())
            .size_full()
            .rounded(px(24.))
            .into_any_element(),
    };
    let saved_banner = (!m.banner_removed)
        .then(|| store.banner(&m.community))
        .flatten();
    let has_banner = m.banner_pick.is_some() || saved_banner.is_some();
    let banner: AnyElement = match (&m.banner_pick, saved_banner) {
        (Some(p), _) => cut(p, 238., 70., 12.),
        (None, Some(path)) => crate::community::banner_art(path, 238.)
            .rounded(px(12.))
            .into_any_element(),
        (None, None) => div()
            .w(px(238.))
            .h(px(70.))
            .rounded(px(12.))
            .border_1()
            .border_dashed()
            .border_color(c(0x333333))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .text_color(white_a(0.45))
            .when(editable, |d| {
                d.group_hover("cs-banner", |d| {
                    d.border_color(c(0x555555)).text_color(white_a(0.7))
                })
            })
            .child(
                svg()
                    .path("icons/image.svg")
                    .size(px(24.))
                    .text_color(white_a(0.45)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .line_height(px(15.))
                            .child(if editable { t::community_settings_add_banner() } else { t::community_settings_no_banner() }),
                    )
                    .when(editable, |d| {
                        d.child(
                            div()
                                .text_size(px(11.))
                                .line_height(px(13.2))
                                .opacity(0.7)
                                .child("(952 × 280)"),
                        )
                    }),
            )
            .into_any_element(),
    };
    div()
        .child(block(
            true,
            div().child(heading(t::community_settings_section_identity())).child(
                div()
                    .flex()
                    .when(compact, |d| d.flex_col())
                    .items_start()
                    .gap(px(22.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(6.))
                            .flex_shrink_0()
                            .child(
                                div()
                                    .id("cs-icon")
                                    .when(editable, |d| d.tip(t::community_settings_change_icon()))
                                    .group("cs-icon")
                                    .relative()
                                    .size(px(88.))
                                    .rounded(px(24.))
                                    .overflow_hidden()
                                    .when(tiled, |d| d.bg(c(0x161616)))
                                    .child(icon)
                                    .when(editable, |d| d.cursor_pointer().on_click(click(on, || Act::PickIcon)).child(crate::kit::lit(edit_veil().group_hover("cs-icon", |d| d.visible()))))
                                    .when(m.icon_pick.is_some(), |d| d.child(new_tag())),
                            )
                            .when(editable && has_icon, |d| d.child(remove_btn("cs-icon-x", t::community_settings_remove(), click(on, || Act::RemoveIcon)))),
                    )
                    .child(
                        div()
                            .when(compact, |d| d.w_full().max_w(px(442.)))
                            .when(!compact, |d| d.flex_1())
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(field_head(t::community_settings_name(), Some((name_len, NAME_MAX, name_len == 0))))
                            .child(input_box(&m.name, 42., editable))
                            .child(hint(t::community_settings_icon_hint()).mt(px(10.))),
                    ),
            ),
        ))
        .child(block(
            false,
            div().child(heading(t::community_settings_section_banner())).child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(10.))
                    .child(
                        div()
                            .id("cs-banner")
                            .when(editable, |d| d.tip(if has_banner { t::community_settings_change_banner() } else { t::community_settings_add_banner() }))
                            .group("cs-banner")
                            .relative()
                            .w(px(238.))
                            .rounded(px(12.))
                            .overflow_hidden()
                            .bg(c(0x161616))
                            .child(banner)
                            .when(editable, |d| d.cursor_pointer().on_click(click(on, || Act::PickBanner)))
                            .when(editable && has_banner, |d| d.child(crate::kit::lit(edit_veil().group_hover("cs-banner", |d| d.visible()))))
                            .when(m.banner_pick.is_some(), |d| d.child(new_tag())),
                    )
                    .when(editable && has_banner, |d| d.child(remove_btn("cs-banner-x", t::community_settings_remove_banner(), click(on, || Act::RemoveBanner)))),
            ),
        ))
        .child(block(
            false,
            div()
                .child(heading(t::community_settings_section_description()))
                .child(field_head(t::community_settings_description_hint(), Some((desc_len, DESCRIPTION_MAX, false))))
                .child(
                    div()
                        .h(px(136.5))
                        .px(px(13.))
                        .py(px(11.))
                        .rounded(px(10.))
                        .border_1()
                        .border_color(c(0x2c2c2c))
                        .bg(c(0x111111))
                        .overflow_hidden()
                        .when(!editable, |d| d.opacity(0.6))
                        .child(m.description.clone()),
                ),
        ))
        .child(block(
            false,
            div().child(heading(t::community_settings_section_system_messages())).child(channel_select(
                m,
                "cs-lines",
                t::community_settings_system_messages(),
                t::community_settings_system_messages_hint(),
                on,
            )),
        ))
        .child(block(
            false,
            div().child(heading(t::community_settings_section_landing_channel())).child(channel_select(
                m,
                "cs-landing",
                t::community_settings_landing(),
                t::community_settings_landing_hint(),
                on,
            )),
        ))
        .into_any_element()
}

/// The System Messages or Landing Channel picker: its label, the `.vselect-fill`, a hint.
fn channel_select(m: &CommSettings, id: &'static str, label: SharedString, help: SharedString, on: &OnAct) -> AnyElement {
    let editable = m.can("manage_metadata");
    let lines = id == "cs-lines";
    let mut choices = Vec::with_capacity(m.pick.len() + 1);
    let mut marks: Vec<(&'static str, &'static str)> = Vec::with_capacity(m.pick.len() + 1);
    if !lines {
        choices.push(crate::kit::Choice { value: "", label: crate::kit::interned(&t::community_settings_landing_first()) });
        marks.push(("", "icons/list.svg"));
    }
    // A joiner holds no private channel's key on arrival.
    for ch in m.pick.iter().filter(|ch| if lines { ch.chat } else { !ch.private }) {
        choices.push(crate::kit::Choice { value: ch.id, label: ch.name });
        marks.push((ch.id, if ch.private { "icons/locked.svg" } else { "icons/channel-hash.svg" }));
    }
    if lines {
        choices.push(crate::kit::Choice { value: "", label: crate::kit::interned(&t::community_settings_system_messages_off()) });
        marks.push(("", "icons/eye-off.svg"));
    }
    let lead = move |v: &'static str| {
        let icon: &'static str = marks.iter().find(|(id, _)| *id == v).map_or("icons/channel-hash.svg", |(_, i)| *i);
        div()
            .size(px(18.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(svg().path(icon).size(px(18.)).text_color(c(0xb2b2b2)))
            .into_any_element()
    };
    let value = if lines { m.lines.as_deref() } else { m.landing.as_deref() }.unwrap_or("");
    let (toggle, pick) = (on.clone(), on.clone());
    let select = crate::kit::select_look(
        id,
        f32::INFINITY,
        14.,
        &choices,
        &[],
        value,
        editable && m.open_select == Some(id),
        crate::kit::SelectLook { lead: Some(Rc::new(lead)), priority: LIST_PRIORITY, ..Default::default() },
        move |w, cx| {
            if editable {
                toggle(Act::Select(id), w, cx)
            }
        },
        move |v, w, cx| pick(if lines { Act::Lines(v) } else { Act::Landing(v) }, w, cx),
    );
    div()
        .flex()
        .flex_col()
        .child(div().font_weight(FontWeight::MEDIUM).text_size(px(13.)).line_height(px(15.4)).text_color(c(0xcfcfcf)).child(label))
        .child(div().when(!editable, |d| d.opacity(0.45)).child(select))
        .child(hint(help).mt(px(10.)))
        .into_any_element()
}

fn relay_row(
    first: bool,
    icon: &'static str,
    url: &str,
    editing: Option<&Entity<TextInput>>,
    actions: Vec<AnyElement>,
    info: Option<(crate::relayinfo::Meta, &OnAct)>,
) -> impl IntoElement {
    let name = info.as_ref().and_then(|(m, _)| m.name.clone());
    let auth = info.as_ref().filter(|(m, _)| m.auth).map(|(_, on)| (*on).clone());
    let pic = info.as_ref().and_then(|(m, _)| m.icon.clone());
    let (scheme, rest) = match url.find("://") {
        Some(i) => (&url[..i + 3], url[i + 3..].trim_end_matches('/')),
        None => ("", url),
    };
    div()
        .h(px(if first { 46. } else { 47. }))
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(12.))
        .bg(c(0x0c0c0c))
        .when(!first, |d| d.border_t_1().border_color(c(0x1e1e1e)))
        .child(match pic {
            Some(pic) => crate::pic::img(pic)
                .size(px(22.))
                .mx(px(-3.))
                .flex_shrink_0()
                .rounded(px(5.))
                .object_fit(gpui::ObjectFit::Cover)
                .into_any_element(),
            None => svg()
                .path(icon)
                .size(px(16.))
                .flex_shrink_0()
                .text_color(c(0x7a7a7a))
                .into_any_element(),
        })
        .when_some(editing, |d, input| {
            d.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h(px(30.))
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .border_1()
                    .border_color(c(ACCENT))
                    .bg(c(0x050505))
                    .overflow_hidden()
                    .child(input.clone()),
            )
        })
        .when(editing.is_none(), |d| {
            let sub = name.is_some();
            d.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .children(name.map(|n| {
                        div()
                            .truncate()
                            .text_size(px(14.))
                            .line_height(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(0xe8e8e8))
                            .child(n)
                    }))
                    .child(
                        div()
                            .truncate()
                            .text_size(px(if sub { 12. } else { 14. }))
                            .line_height(px(if sub { 16. } else { 24. }))
                            .text_color(c(if sub { 0x9a9a9a } else { 0xe8e8e8 }))
                            .child(
                                gpui::StyledText::new(format!("{scheme}{rest}")).with_highlights([(
                                    0..scheme.len(),
                                    gpui::HighlightStyle {
                                        color: Some(c(0x6a6a6a)),
                                        ..Default::default()
                                    },
                                )]),
                            ),
                    ),
            )
            .when_some(auth, |d, on| {
                d.child(
                    div()
                        .id("cs-relay-auth")
                        .tip(t::community_settings_auth_tip())
                        .h(px(22.))
                        .px(px(8.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .rounded(px(11.))
                        .border_1()
                        .border_color(ca(242, 184, 75, 0.35))
                        .bg(ca(242, 184, 75, 0.1))
                        .hover(|d| d.bg(ca(242, 184, 75, 0.18)))
                        .cursor_pointer()
                        .text_size(px(11.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(0xf2b84b))
                        .on_click(click(&on, || Act::ExplainAuth))
                        .child(svg().path("icons/locked.svg").size(px(11.)).text_color(c(0xf2b84b)))
                        .child(crate::kit::spaced(crate::t::community_settings_relay_auth().to_uppercase(), 0.44)),
                )
            })
        })
        .children(actions)
}

fn relay_action(
    id: SharedString,
    icon: &'static str,
    on: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .size(px(26.))
        .flex_shrink_0()
        .rounded(px(6.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.06)))
        .on_click(on)
        .child(svg().path(icon).size(px(14.)).text_color(c(0x7a7a7a)))
        .into_any_element()
}

fn add_row(
    id: &'static str,
    input: &Entity<TextInput>,
    full: bool,
    live: bool,
    on: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .mt(px(12.))
        .flex()
        .gap(px(8.))
        .child(input_box(input, 35., !full).px(px(12.)).flex_1())
        .child(save_btn(id, t::community_settings_add(), live && !full, on).into_any_element())
}

fn relays(m: &CommSettings, on: &OnAct, cx: &App) -> AnyElement {
    let editable = m.can("manage_metadata");
    let many = m.relays.len() > 1;
    let list = div()
        .rounded(px(12.))
        .border_1()
        .border_color(c(0x262626))
        .overflow_hidden()
        .children(m.relays.iter().enumerate().map(|(i, url)| {
            let editing = m
                .relay_edit
                .as_ref()
                .filter(|(at, _)| *at == i)
                .map(|(_, input)| input);
            let mut actions = Vec::new();
            if editable && editing.is_none() {
                actions.push(relay_action(
                    SharedString::from(format!("cs-relay-e-{i}")),
                    "icons/edit.svg",
                    click(on, move || Act::EditRelay(i)),
                ));
                if many {
                    actions.push(relay_action(
                        SharedString::from(format!("cs-relay-x-{i}")),
                        "icons/x.svg",
                        click(on, move || Act::RemoveRelay(i)),
                    ));
                }
            }
            let info = crate::relayinfo::get(url).map(|m| (m, on));
            relay_row(i == 0, "icons/globe.svg", url, editing, actions, info)
        }))
        .when(m.relays.is_empty(), |d| {
            d.child(hint(t::community_settings_no_relays()).mx(px(16.)).my(px(14.)))
        });
    let voice = div()
        .rounded(px(12.))
        .border_1()
        .border_color(c(0x262626))
        .overflow_hidden()
        .map(|d| {
            if m.voice.is_empty() {
                d.child(
                    div()
                        .mx(px(16.))
                        .my(px(14.))
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(hint(t::community_settings_iroh_relays()))
                        .child(
                            div()
                                .id("cs-iroh")
                                .cursor_pointer()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(12.5))
                                .line_height(px(18.125))
                                .text_color(c(ACCENT))
                                .hover(|d| d.underline())
                                .on_click(click(on, || Act::Learn))
                                .child(t::community_settings_learn_more()),
                        ),
                )
            } else {
                d.children(m.voice.iter().enumerate().map(|(i, url)| {
                    let actions = if editable {
                        vec![relay_action(
                            SharedString::from(format!("cs-voice-x-{i}")),
                            "icons/x.svg",
                            click(on, move || Act::RemoveVoice(i)),
                        )]
                    } else {
                        Vec::new()
                    };
                    relay_row(i == 0, "icons/volume-max.svg", url, None, actions, None)
                }))
            }
        });
    let relay_text = !m.relay_input.read(cx).text().trim().is_empty();
    let voice_text = !m.voice_input.read(cx).text().trim().is_empty();
    div()
        .child(block(
            true,
            div()
                .child(heading(t::community_settings_section_relay_list()))
                .child(lede(t::community_settings_relays_lede()))
                .child(list)
                .when(editable, |d| {
                    d.child(add_row("cs-relay-add", &m.relay_input, m.relays.len() >= RELAYS_MAX, relay_text, click(on, || Act::AddRelay)))
                        .children(m.relay_error.as_deref().map(|e| hint(crate::coretext::say(e).into_owned()).mt(px(10.)).text_color(c(crate::timeline::DANGER))))
                        .child(hint(t::community_settings_relays_hint()).mt(px(10.)))
                }),
        ))
        .child(block(
            false,
            div()
                .child(heading(t::community_settings_section_voice_relays()))
                .child(lede(t::community_settings_voice_relays_lede()))
                .child(voice)
                .when(editable, |d| {
                    d.child(add_row("cs-voice-add", &m.voice_input, m.voice.len() >= VOICE_RELAYS_MAX, voice_text, click(on, || Act::AddVoice)))
                        .children(m.voice_error.as_deref().map(|e| hint(crate::coretext::say(e).into_owned()).mt(px(10.)).text_color(c(crate::timeline::DANGER))))
                }),
        ))
        .into_any_element()
}

/// `MemberRow`: avatar, name and key hint, with `trailing` at the end.
pub(crate) fn member_row(
    store: &Store,
    npub: &str,
    prefix: &str,
    trailing: AnyElement,
    on_click: Option<Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>>,
) -> gpui::Stateful<gpui::Div> {
    let named = store.profiles.get(npub).is_some_and(|p| {
        !p.name.is_empty() || !p.display_name.is_empty() || !p.nickname.is_empty()
    });
    let name = if named {
        store.name(npub)
    } else {
        short_npub(npub)
    };
    div()
        .id(SharedString::from(format!("{prefix}-{npub}")))
        .group(SharedString::from(format!("{prefix}-{npub}")))
        .h(px(35.))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(px(6.))
        .hover(|d| d.bg(ca(255, 255, 255, 0.085)))
        .when_some(on_click, |d, f| d.cursor_pointer().on_click(f))
        .child(div().mr(px(10.)).child(crate::ui::avatar(store, npub, 25.)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .truncate()
                        .text_size(px(14.))
                        .line_height(px(24.))
                        .text_color(c(0xf7f4f4))
                        .child(name),
                )
                .when(named, |d| {
                    d.child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(11.5))
                            .line_height(px(24.))
                            .text_color(c(0x6a6a6a))
                            .child(short_npub(npub)),
                    )
                }),
        )
        .child(trailing)
}

pub(crate) fn short_npub(npub: &str) -> String {
    if npub.len() < 20 || !npub.is_ascii() {
        return npub.to_string();
    }
    format!("{}…{}", &npub[..12], &npub[npub.len() - 6..])
}

pub(crate) fn indicator(on: bool) -> impl IntoElement {
    div()
        .size(px(22.))
        .flex_shrink_0()
        .rounded(px(4.))
        .border_2()
        .border_color(if on { c(PRIMARY) } else { white_a(0.28) })
        .when(on, |d| {
            d.bg(c(PRIMARY))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path("icons/check.svg")
                        .size(px(14.))
                        .text_color(c(0x000000)),
                )
        })
}

pub fn ban_rows(m: &CommSettings, store: &Store, cx: &App) -> Vec<String> {
    let q = m.ban_query.read(cx).text().trim().to_lowercase();
    m.bans
        .iter()
        .filter(|n| {
            q.is_empty()
                || format!("{} {}", store.name(n), n)
                    .to_lowercase()
                    .contains(&q)
        })
        .cloned()
        .collect()
}

fn bans(m: &CommSettings, store: &Store, on: &OnAct, cx: &App) -> AnyElement {
    let rows = ban_rows(m, store, cx);
    let shown_sel = rows.iter().filter(|n| m.ban_sel.contains(*n)).count();
    let all = !rows.is_empty() && shown_sel == rows.len();
    let querying = !m.ban_query.read(cx).text().trim().is_empty();
    let list = if rows.is_empty() {
        div()
            .py(px(4.))
            .text_center()
            .text_size(px(12.5))
            .line_height(px(18.))
            .text_color(white_a(0.4))
            .child(if querying { t::community_settings_no_matches() } else { t::community_settings_no_bans() })
            .into_any_element()
    } else {
        div()
            .child(
                div()
                    .id("cs-bans-all")
                    .h(px(34.))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|d| d.bg(ca(255, 255, 255, 0.085)))
                    .on_click(click(on, || Act::BanAll))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.))
                            .line_height(px(24.))
                            .text_color(c(0x9a9a9a))
                            .child(match (all, querying) {
                                (false, false) => t::community_settings_select_all(rows.len()),
                                (true, false) => t::community_settings_deselect_all(rows.len()),
                                (false, true) => t::community_settings_select_matches(rows.len()),
                                (true, true) => t::community_settings_deselect_matches(rows.len()),
                            }),
                    )
                    .child(indicator(all)),
            )
            .child(crate::nearview::rows("cs-bans", &m.scroll, rows.len(), 35., |i| {
                let npub = &rows[i];
                let picked = m.ban_sel.contains(npub);
                let id = npub.clone();
                member_row(
                    store,
                    npub,
                    "cs-ban",
                    indicator(picked).into_any_element(),
                    Some(Box::new(click(on, move || Act::Ban(id.clone())))),
                )
                .into_any_element()
            }))
            .into_any_element()
    };
    block(
        true,
        div()
            .child(heading(t::community_settings_section_ban_list()))
            .child(lede(t::community_settings_bans_lede()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .child(search_box(&m.ban_query))
                    .child(div().text_size(px(12.)).line_height(px(24.)).text_color(if m.bans.len() >= BANS_MAX { c(crate::timeline::DANGER) } else { c(0x6f6f6f) }).child(t::community_settings_bans_count(m.bans.len(), BANS_MAX))),
            )
            .child(div().mt(px(8.)).when(m.unbanning, |d| d.opacity(0.5)).child(list)),
    )
    .into_any_element()
}

fn audit_member(store: &Store) -> impl Fn(Option<&str>) -> String + '_ {
    move |npub| match npub {
        None => "someone".into(),
        Some(n) if store.profiles.contains_key(n) => store.name(n),
        Some(n) => short_npub(n),
    }
}

pub fn audit_rows<'a>(m: &'a CommSettings, store: &Store, cx: &App) -> Vec<&'a serde_json::Value> {
    let q = m.audit_query.read(cx).text().trim().to_lowercase();
    let member = audit_member(store);
    m.audit
        .entries
        .iter()
        .filter(|e| {
            m.audit.action == "all"
                || crate::audit::family_of(e["action"].as_str().unwrap_or("")) == m.audit.action
        })
        .filter(|e| {
            q.is_empty()
                || crate::audit::plain_text(e, &member)
                    .to_lowercase()
                    .contains(&q)
        })
        .collect()
}

fn audit(m: &CommSettings, store: &Store, on: &OnAct, cx: &App) -> AnyElement {
    use crate::audit::{Tone, details, sentence, tone_of, when};
    let a = &m.audit;
    let member = audit_member(store);
    let rows = audit_rows(m, store, cx);
    let querying = !m.audit_query.read(cx).text().trim().is_empty() || a.action != "all";
    let now = store.now_ms();
    let pick = on.clone();
    let toggle = on.clone();
    let list: AnyElement = if a.loading && a.entries.is_empty() {
        audit_empty(t::community_settings_audit_reading()).into_any_element()
    } else if let Some(e) = a.error.as_deref().filter(|_| a.entries.is_empty()) {
        hint(crate::coretext::say(e).into_owned())
            .my(px(18.))
            .text_center()
            .text_color(c(crate::timeline::DANGER))
            .into_any_element()
    } else {
        let mut list = div()
            .mt(px(6.))
            .mb(px(12.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .when(a.loading, |d| d.opacity(0.55));
        if rows.is_empty() {
            list = list.child(audit_empty(if querying { t::community_settings_no_matches() } else { t::community_settings_audit_empty() }));
        }
        for e in rows.iter().take(a.shown) {
            let id = e["id"].as_str().unwrap_or("").to_string();
            let lines = details(e, &member);
            let open = a.open.contains(&id);
            let badge = match tone_of(e["action"].as_str().unwrap_or("")) {
                Tone::Add => c(ACCENT),
                Tone::Remove => c(crate::timeline::DANGER),
                Tone::Change => c(0xfbbf24),
            };
            let actor = e["actor"].as_str();
            let mut text = String::new();
            let mut bold = Vec::new();
            for (part, b) in sentence(e, &member) {
                if b {
                    bold.push((
                        text.len()..text.len() + part.len(),
                        gpui::HighlightStyle {
                            color: Some(c(0xffffff)),
                            font_weight: Some(FontWeight::SEMIBOLD),
                            ..Default::default()
                        },
                    ));
                }
                text.push_str(&part);
            }
            let openable = !lines.is_empty();
            let on = on.clone();
            let key = id.clone();
            list = list.child(
                div()
                    .id(SharedString::from(format!("audit-{id}")))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .px(px(12.))
                    .py(px(10.))
                    .rounded(px(8.))
                    .when(open, |d| d.bg(white_a(0.04)))
                    .when(openable, |d| {
                        d.cursor_pointer()
                            .hover(|d| d.bg(white_a(0.04)))
                            .on_click(move |_, w, cx| on(Act::AuditToggle(key.clone()), w, cx))
                    })
                    .child(
                        div()
                            .relative()
                            .size(px(32.))
                            .flex_shrink_0()
                            .child(match actor {
                                Some(n) => crate::ui::avatar(store, n, 32.),
                                None => img(crate::theme::group_face())
                                    .size(px(32.))
                                    .rounded_full()
                                    .into_any_element(),
                            })
                            .child(
                                div()
                                    .absolute()
                                    .right(px(-2.))
                                    .bottom(px(-2.))
                                    .size(px(14.))
                                    .rounded_full()
                                    .border_2()
                                    .border_color(c(0x050505))
                                    .bg(badge),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .line_height(px(19.6))
                                    .text_color(white_a(0.7))
                                    .child(gpui::StyledText::new(text).with_highlights(bold)),
                            )
                            .child(
                                div()
                                    .id("audit-when")
                                    .tip(crate::audit::when_full(e["at"].as_u64().unwrap_or(0)))
                                    .mt(px(2.))
                                    .text_size(px(12.))
                                    .line_height(px(24.))
                                    .text_color(white_a(0.38))
                                    .child(when(e["at"].as_u64().unwrap_or(0), now)),
                            ),
                    )
                    .when(openable, |d| {
                        d.child(
                            div()
                                .size(px(18.))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    svg()
                                        .path("icons/chevron-down.svg")
                                        .size(px(10.))
                                        .text_color(white_a(0.38))
                                        .with_transformation(crate::kit::turn(
                                            format!("audit-caret-{id}"),
                                            open,
                                            std::f32::consts::PI,
                                            0.15,
                                            crate::kit::css_ease(),
                                        )),
                                ),
                        )
                    }),
            );
            if open && openable {
                list = list.child(
                    div()
                        .ml(px(56.))
                        .mb(px(6.))
                        .pt(px(2.))
                        .pr(px(12.))
                        .pb(px(8.))
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .text_size(px(13.))
                        .line_height(px(18.2))
                        .text_color(white_a(0.6))
                        .children(lines.into_iter().map(|l| div().child(l))),
                );
            }
        }
        let more = rows.len() > a.shown;
        div()
            .child(list)
            .when(more, |d| d.child(div().flex().justify_center().mb(px(12.)).child(text_btn("audit-more", t::community_settings_show_more(), true, click(on, || Act::AuditMore)))))
            .when(a.compacted, |d| d.child(hint(t::community_settings_audit_compacted())))
            .into_any_element()
    };
    let filter = crate::kit::select_look(
        "audit-filter",
        170.,
        14.,
        crate::audit::families(),
        &[],
        a.action,
        a.filter_open,
        crate::kit::SelectLook { priority: LIST_PRIORITY, ..Default::default() },
        move |w, cx| toggle(Act::AuditFilter, w, cx),
        move |v, w, cx| pick(Act::AuditPick(v), w, cx),
    );
    block(
        true,
        div()
            .child(
                div()
                    .mb(px(20.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .child(
                        div()
                            .text_size(px(24.))
                            .line_height(px(28.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c(0xffffff))
                            .child(t::community_settings_section_audit_list()),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(4.))
                            .when(m.advanced, |d| {
                                d.child(text_btn(
                                    "audit-report",
                                    t::community_settings_sync_report(),
                                    !m.report.as_ref().is_some_and(|r| r.loading),
                                    click(on, || Act::SyncReport),
                                ))
                            })
                            .child(text_btn(
                                "audit-refresh",
                                t::community_settings_refresh(),
                                !a.loading,
                                click(on, || Act::AuditRefresh),
                            )),
                    ),
            )
            .child(lede(t::community_settings_audit_lede()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .child(search_box(&m.audit_query))
                    .child(div().w(px(170.)).flex_shrink_0().child(filter)),
            )
            .child(div().mt(px(8.)).child(list)),
    )
    .into_any_element()
}

fn audit_empty(text: SharedString) -> impl IntoElement {
    div()
        .my(px(18.))
        .text_center()
        .text_size(px(12.5))
        .line_height(px(18.))
        .text_color(white_a(0.4))
        .child(text)
}

pub(crate) fn search_box(input: &Entity<TextInput>) -> impl IntoElement {
    div()
        .flex_1()
        .h(px(41.))
        .relative()
        .flex()
        .items_center()
        .pl(px(44.))
        .pr(px(12.))
        .rounded(px(8.))
        .border_1()
        .border_color(ca(57, 57, 57, 0.5))
        .overflow_hidden()
        .child(
            svg()
                .path("icons/search.svg")
                .absolute()
                .left(px(12.))
                .top(px(8.))
                .size(px(24.))
                .text_color(white_a(0.4)),
        )
        .child(div().flex_1().min_w_0().child(input.clone()))
}

fn save_bar(m: &CommSettings, on: &OnAct, cx: &App) -> Option<AnyElement> {
    let dirty = m.dirty(cx);
    let warn = m.warn() && dirty;
    let unban = !warn && m.section == "bans" && !m.ban_sel.is_empty();
    if !unban && !dirty {
        return None;
    }
    let n = m.ban_sel.len();
    let (text, actions): (SharedString, Vec<AnyElement>) = if unban {
        let label = if n == m.bans.len() && n > 1 { t::community_settings_unban_all() } else { t::community_settings_unban(n) };
        (
            if m.unbanning { t::community_settings_unbanning(n) } else { t::community_settings_selected(n) },
            vec![
                text_btn(
                    "cs-clear-bans",
                    t::community_settings_clear(),
                    !m.unbanning,
                    click(on, || Act::ClearBans),
                ),
                save_btn("cs-unban", label, !m.unbanning, click(on, || Act::Unban))
                    .into_any_element(),
            ],
        )
    } else {
        let name_empty = m.name.read(cx).text().trim().is_empty();
        (
            if m.saving {
                m.progress.map(t::community_settings_saving_progress).unwrap_or_else(t::community_settings_saving)
            } else if warn {
                t::community_settings_save_before_closing()
            } else {
                t::community_settings_unsaved()
            },
            vec![
                text_btn("cs-reset", t::community_settings_reset(), !m.saving, click(on, || Act::Reset)),
                save_btn(
                    "cs-save",
                    t::community_settings_save(),
                    !m.saving && !name_empty,
                    click(on, || Act::Save),
                )
                .into_any_element(),
            ],
        )
    };
    // `cs-shake`, from the refusal that lit the warning.
    let shaken = m.warn_until.filter(|_| warn).map(|t| {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        t.hash(&mut h);
        let key = h.finish();
        (SharedString::from(format!("cs-shake-{key}")), t)
    });
    Some(
        div()
            .absolute()
            .bottom(px(22.))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .px(px(22.))
            .child(
                div()
                    .relative()
                    .w_full()
                    .max_w(px(600.))
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .pl(px(18.))
                    .pr(px(10.))
                    .py(px(10.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(if warn {
                        c(crate::timeline::DANGER)
                    } else {
                        c(0x2c2c2c)
                    })
                    .bg(c(0x151515))
                    .shadow(vec![gpui::BoxShadow {
                        color: ca(0, 0, 0, 0.55),
                        offset: gpui::point(px(0.), px(10.)),
                        blur_radius: px(30.),
                        spread_radius: px(0.),
                        inset: false,
                    }])
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(14.))
                            .line_height(px(24.))
                            .text_color(if warn {
                                c(crate::timeline::DANGER)
                            } else {
                                c(0xe6e6e6)
                            })
                            .child(text),
                    )
                    .child(div().flex().gap(px(6.)).children(actions))
                    .map(|bar| match shaken {
                        Some((id, _)) => bar
                            .with_animation(id, gpui::Animation::new(std::time::Duration::from_millis(420)), |d, t| {
                                d.left(px(shake(t)))
                            })
                            .into_any_element(),
                        None => bar.into_any_element(),
                    }),
            )
            // `.cs-savebar.visible`: up from below its own height, the fade quicker than the rise.
            .with_animation("cs-bar-in", gpui::Animation::new(std::time::Duration::from_millis(320)), |d, t| {
                let rise = crate::kit::bezier(0.22, 1., 0.36, 1.)(t);
                let fade = crate::kit::bezier(0.25, 0.1, 0.25, 1.)((t * 1.6).min(1.));
                d.relative().top(px(78. * (1. - rise))).opacity(fade)
            })
            .into_any_element(),
    )
}

/// `cs-shake`'s offset at `t` of its run, each step eased on its own as CSS keyframes are.
fn shake(t: f32) -> f32 {
    const STOPS: [f32; 11] = [0., -1., 3., -5., 5., -5., 5., -5., 3., -1., 0.];
    let at = (t * 10.).min(9.999);
    let i = at as usize;
    let k = crate::kit::bezier(0.36, 0.07, 0.19, 0.97)(at - i as f32);
    STOPS[i] + (STOPS[i + 1] - STOPS[i]) * k
}

pub(crate) fn text_btn(
    id: &'static str,
    label: impl Into<SharedString>,
    live: bool,
    on: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .h(px(34.))
        .px(px(14.))
        .rounded(px(8.))
        .flex()
        .items_center()
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(14.))
        .text_color(c(0xcfcfcf))
        .when(!live, |d| d.opacity(0.45))
        .when(live, |d| {
            d.cursor_pointer()
                .hover(|d| d.bg(white_a(0.06)).text_color(c(0xffffff)))
                .on_click(on)
        })
        .child(label.into())
        .into_any_element()
}

/// `compact` is the phone sheet (760px or less): full window, the sections a strip of tabs.
pub fn view(m: &CommSettings, store: &Store, compact: bool, on: &OnAct, cx: &App) -> impl IntoElement + use<> {
    let sections = m.sections();
    let section = sections
        .iter()
        .find(|s| s.id == m.section)
        .unwrap_or(&sections[0]);
    // The anchor jumped to, until a wheel moves on; else the block crossing the middle, or
    // the last once the bottom is reached.
    let active = m.anchor.filter(|a| section.anchors.iter().any(|x| x.id == *a)).unwrap_or_else(|| {
        let last = section.anchors.len().saturating_sub(1);
        let h = &m.scroll;
        let (view, y) = (h.bounds(), -h.offset().y);
        let mid = y + view.size.height / 2.;
        let mut at = (0..=last).take_while(|&i| block_top(i).is_some_and(|t| t <= mid)).last().unwrap_or(0);
        let max = h.max_offset().y;
        if max > px(0.) && y >= max - px(2.) {
            at = last;
        }
        section.anchors[at].id
    });
    let name = store
        .community(&m.community)
        .map(|c| c.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| t::community_settings_unnamed().into());
    let head = div()
        .mx(px(10.))
        .mb(px(17.))
        .pb(px(16.))
        .border_b_1()
        .border_color(c(0x262626))
        .flex()
        .items_center()
        .gap(px(8.))
        .child(crate::community::logo(store, &m.community, 28., 8.))
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::BOLD)
                .text_size(px(14.))
                .line_height(px(17.))
                .text_color(c(0xffffff))
                .child(name),
        )
        .into_any_element();
    let (a, b, d) = (on.clone(), on.clone(), on.clone());
    let nav_on = NavOn {
        section: Rc::new(move |id, w, cx| a(Act::Section(id), w, cx)),
        anchor: Rc::new(move |(s, x), w, cx| b(Act::Anchor(s, x), w, cx)),
        clear: Rc::new(move |_, w, cx| d(Act::ClearSearch, w, cx)),
    };
    let nav = if compact {
        let pick = on.clone();
        tab_strip(&sections, section.id, Rc::new(move |id, w, cx| pick(Act::Section(id), w, cx)), None)
    } else {
        crate::settings::section_nav(
        &sections,
        section.id,
        &[],
        active,
        &m.search,
        head,
        None,
        249.,
        0x0b0b0b,
        &nav_on,
        cx,
    )
    };
    TOPS.with(|t| t.borrow_mut().clear());
    SCROLL.with(|s| *s.borrow_mut() = Some(m.scroll.clone()));
    let body = match section.id {
        "overview" => overview(m, store, compact, on, cx),
        "relays" => relays(m, on, cx),
        "bans" => bans(m, store, on, cx),
        "roles" => crate::roles::view(m, store, on, cx),
        _ => audit(m, store, on, cx),
    };
    SCROLL.with(|s| *s.borrow_mut() = None);
    let wheel = on.clone();
    let close = on.clone();
    let main = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .relative()
        .flex()
        .flex_col()
        .child(
            div()
                .h(px(50.))
                .flex_shrink_0()
                .pl(px(28.))
                .pr(px(18.))
                .flex()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(c(0x171717))
                .child(
                    div()
                        .text_size(px(16.))
                        .line_height(px(19.))
                        .text_color(c(0xffffff))
                        .child((section.label)()),
                )
                .child(
                    div()
                        .id("cs-close")
                        .mt(px(2.))
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(2.))
                        .cursor_pointer()
                        .group("cs-close")
                        .on_click(move |_, w, cx| close(Act::Close, w, cx))
                        .child(
                            div()
                                .size(px(32.))
                                .rounded_full()
                                .border_1()
                                .border_color(c(0x4a4a4a))
                                .flex()
                                .items_center()
                                .justify_center()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(12.))
                                .text_color(c(0x9a9a9a))
                                .group_hover("cs-close", |d| {
                                    d.text_color(c(0xffffff)).border_color(c(0x6a6a6a))
                                })
                                .child("✕"),
                        )
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(9.))
                                .line_height(px(10.))
                                .text_color(c(0x9a9a9a))
                                .child("ESC"), // i18n-exempt: key name
                        ),
                ),
        )
        .child(
            div()
                .id(SharedString::from(format!("cs-scroll-{}", section.id)))
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&m.scroll)
                .when(m.anchor.is_some(), |d| d.on_scroll(move |_, w, cx| wheel(Act::Scrolled, w, cx)))
                .child(
                    div()
                        .w_full()
                        .when(!compact, |d| d.max_w(px(720.)).mx_auto().px(px(62.)).pt(px(12.)))
                        .when(compact, |d| d.px(px(18.)).pt(px(4.)))
                        .pb(px(140.))
                        .child(crate::kit::rise("cs-content-in", body, 300, (0., 8., 1.), crate::kit::bezier(0.22, 1., 0.36, 1.))),
                ),
        )
        .children(save_bar(m, on, cx));
    let card = div()
        .id("cs-card")
        .w_full()
        .h_full()
        .flex()
        .when(compact, |d| d.flex_col())
        .when(!compact, |d| d.max_w(px(1182.)).max_h(px(862.)).rounded(px(18.)).border_1().border_color(c(0x2c2e2f)))
        .bg(c(0x050505))
        .overflow_hidden()
        .font_family(RUBIK)
        .occlude()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(nav)
        .child(main);
    let report = m.report.as_ref().map(|r| sync_report(r, on));
    let dismiss = on.clone();
    gpui::deferred(
        div()
            .id("cs-overlay")
            .absolute()
            .inset_0()
            .bg(ca(0, 0, 0, 0.85))
            .flex()
            .items_center()
            .justify_center()
            .when(!compact, |d| d.p(px(25.)))
            .occlude()
            .on_click(move |_, w, cx| dismiss(Act::Close, w, cx))
            .child(crate::kit::pop("cs-pop", card, 160))
            .children(report),
    )
    .with_priority(12)
}

/// `.cs-nav` on a phone: the sections side by side in a strip that scrolls.
pub(crate) fn tab_strip(
    sections: &[Category],
    current: &str,
    pick: Rc<dyn Fn(&'static str, &mut Window, &mut App)>,
    tail: Option<AnyElement>,
) -> AnyElement {
    let mut strip = div()
        .id("cs-tabs")
        .flex()
        .gap(px(6.))
        .py(px(10.))
        .px(px(12.))
        .overflow_x_scroll();
    for s in sections {
        let here = s.id == current;
        let id = s.id;
        let pick = pick.clone();
        strip = strip.child(
            div()
                .id(SharedString::from(format!("cs-tab-{id}")))
                .flex_shrink_0()
                .h(px(38.))
                .px(px(11.))
                .flex()
                .items_center()
                .gap(px(12.))
                .rounded(px(8.))
                .text_size(px(15.))
                .line_height(px(18.))
                .whitespace_nowrap()
                .cursor_pointer()
                .when(here, |d| d.bg(c(0x1b1b1b)).text_color(c(0xffffff)))
                .when(!here, |d| d.text_color(c(0xb2b2b2)).hover(|d| d.bg(c(0x141414))))
                .on_click(move |_, w, cx| pick(id, w, cx))
                .child(
                    svg()
                        .path(SharedString::from(format!("icons/{}.svg", s.icon)))
                        .size(px(17.))
                        .flex_shrink_0()
                        .text_color(if here { white_a(0.5) } else { c(0x5b6060) }),
                )
                .child((s.label)()),
        );
    }
    div()
        .flex_shrink_0()
        .bg(c(0x0b0b0b))
        .border_b_1()
        .border_color(c(0x262626))
        .child(strip.children(tail.map(|t| div().ml_auto().flex_shrink_0().child(t))))
        .into_any_element()
}

// i18n-exempt: Sync Report findings stay in the copied report's English
const REPORT_KINDS: &[(u64, &str)] = &[
    (0, "community"),
    (1, "role"),
    (2, "channel"),
    (3, "grant"),
    (4, "banlist"),
    (8, "invite links"), // i18n-exempt: report English
    (10, "dissolved"),
    (11, "pins"),
    (13, "role"),
    (14, "permissions"),
    (15, "category"),
    (16, "tenure"),
    (17, "channel sync"), // i18n-exempt: report English
    (18, "writers"),
];

fn kind_name(k: &serde_json::Value) -> String {
    let n = k.as_u64().unwrap_or(u64::MAX);
    REPORT_KINDS.iter().find(|(id, _)| *id == n).map(|(_, s)| s.to_string()).unwrap_or_else(|| format!("kind {k}")) // i18n-exempt: report English
}

fn truthy(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        serde_json::Value::String(s) => !s.is_empty(),
        _ => true,
    }
}

/// Refused, held back, or not this device's newest.
pub fn report_flagged(data: &serde_json::Value) -> Vec<&serde_json::Value> {
    let ver = |v: &serde_json::Value| v["version"].as_f64();
    data["control"]["entities"]
        .as_array()
        .map(|ents| {
            ents.iter()
                .filter(|e| {
                    let newest = &e["newest"];
                    let has = truthy(newest);
                    truthy(&e["refused"])
                        || truthy(&e["carried"])
                        || truthy(&e["kept"])
                        || truthy(&e["mine"])
                        || (has && !truthy(&newest["admitted"]))
                        || (has
                            && truthy(&e["floor"])
                            && ver(newest) > ver(&e["floor"])
                            && !(truthy(&e["folds_to"]) && ver(&e["folds_to"]) >= ver(newest)))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn report_row(e: &serde_json::Value) -> String {
    let v = |x: &serde_json::Value| x["version"].as_u64().map(|n| n.to_string()).unwrap_or_else(|| "–".into());
    let shown = |x: &serde_json::Value| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string());
    let mut out = format!(
        // i18n-exempt: report English
        " {}{} · held v{} · newest v{}",
        shown(&e["entity"]),
        if truthy(&e["mine"]) { " (yours)" } else { "" }, // i18n-exempt: report English
        v(&e["floor"]),
        v(&e["newest"]),
    );
    if truthy(&e["newest"]) {
        out += &format!(" by {}", shown(&e["newest"]["author"])); // i18n-exempt: report English
    }
    if truthy(&e["refused"]) {
        out += &format!(" · refused: {}", shown(&e["refused"])); // i18n-exempt: report English
    }
    if truthy(&e["carried"]) {
        out += "· kept, refused"; // i18n-exempt: report English
    }
    if truthy(&e["kept"]) {
        out += "· kept"; // i18n-exempt: report English
    }
    if truthy(&e["newest"]) && !truthy(&e["newest"]["admitted"]) {
        out += "· not admitted"; // i18n-exempt: report English
    }
    out
}

fn report_chip(text: impl Into<SharedString>, bad: bool) -> impl IntoElement {
    let tone = if bad { c(crate::timeline::DANGER) } else { white_a(0.14) };
    div()
        .px(px(10.))
        .py(px(4.))
        .rounded_full()
        .border_1()
        .border_color(tone)
        .text_size(px(12.))
        .line_height(px(24.))
        .text_color(if bad { tone } else { white_a(0.8) })
        .child(text.into())
}

fn report_label(text: SharedString) -> impl IntoElement {
    div()
        .mt(px(16.))
        .mb(px(6.))
        .text_size(px(11.))
        .line_height(px(24.))
        .font_weight(FontWeight::BOLD)
        .text_color(white_a(0.45))
        .child(crate::kit::spaced(text.to_uppercase(), 11. * 0.12))
}

fn sync_report(r: &Report, on: &OnAct) -> AnyElement {
    let shown = |x: &serde_json::Value| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string());
    let mut body = div()
        .id("sr-body")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px(px(18.))
        .py(px(14.));
    if r.loading {
        body = body.child(div().p(px(2.)).mb(px(11.)).text_size(px(12.5)).line_height(px(18.)).text_color(white_a(0.4)).child(t::community_settings_report_reading()));
    } else if let Some(err) = &r.error {
        body = body.child(div().text_size(px(13.)).text_color(c(crate::timeline::DANGER)).child(crate::coretext::say(err).into_owned()));
    } else if let Some(d) = &r.data {
        let ctl = &d["control"];
        let ep = &d["epoch"];
        let mut chips = div().flex().flex_wrap().gap(px(6.)).child(report_chip(
            format!("{} {}", shown(&d["client"]), shown(&d["version"])),
            false,
        ));
        if truthy(ctl) && !truthy(&ctl["error"]) {
            let settled = truthy(&ctl["converged"]);
            let cut = truthy(&ctl["truncated"]);
            chips = chips
                .child(report_chip(format!("Epoch {}", shown(&ctl["root_epoch"])), false)) // i18n-exempt: report English
                .child(report_chip(if settled { "Authority settled" } else { "Authority unsettled" }, !settled)) // i18n-exempt: report English
                .child(report_chip(if cut { "Read cut short" } else { "Read whole" }, cut)) // i18n-exempt: report English
                .child(report_chip(
                    // i18n-exempt: report English
                    format!("{} edits, {} pages", shown(&ctl["editions"]), shown(&ctl["pages_read"])),
                    false,
                ))
                .when(truthy(&ctl["would_update"]), |d| d.child(report_chip("Unsaved changes", true))); // i18n-exempt: report English
        } else if truthy(&ctl["error"]) {
            chips = chips.child(report_chip(format!("Control: {}", shown(&ctl["error"])), true)); // i18n-exempt: report English
        }
        if truthy(&ep["error"]) {
            chips = chips.child(report_chip(format!("Epoch: {}", shown(&ep["error"])), true)); // i18n-exempt: report English
        }
        body = body.child(chips);
        let flagged = report_flagged(d);
        if !flagged.is_empty() {
            body = body.child(report_label(t::community_settings_report_flagged())).child(
                div().pl(px(18.)).flex().flex_col().children(flagged.into_iter().map(|e| {
                    div()
                        .relative()
                        .text_size(px(13.))
                        .line_height(px(22.))
                        .text_color(white_a(0.85))
                        .child(div().absolute().left(px(-12.)).child("•"))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .child(div().font_weight(FontWeight::BOLD).child(kind_name(&e["kind"])))
                                .child(report_row(e)),
                        )
                })),
            );
        }
        body = body.child(report_label(t::community_settings_report_full())).child(
            div()
                .id("sr-pre")
                .max_h(px(342.))
                .overflow_scroll()
                .px(px(12.))
                .py(px(10.))
                .rounded(px(10.))
                .border_1()
                .border_color(white_a(0.08))
                .bg(c(0x070707))
                .font_family(MONO)
                .text_size(px(11.))
                .line_height(px(16.))
                .text_color(c(0xf6f6f6))
                .whitespace_nowrap()
                .child(r.text.clone()),
        );
    }
    let close = on.clone();
    let card = div()
        .id("sr-card")
        .w_full()
        .max_w(px(720.))
        .max_h_full()
        .flex()
        .flex_col()
        .rounded(px(18.))
        .border_1()
        .border_color(c(0x2c2e2f))
        .bg(c(0x101010))
        .overflow_hidden()
        .occlude()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.))
                .pt(px(16.))
                .px(px(18.))
                .pb(px(12.))
                .border_b_1()
                .border_color(ca(57, 57, 57, 0.5))
                .child(
                    div()
                        .child(div().text_size(px(17.)).line_height(px(24.)).font_weight(FontWeight::SEMIBOLD).text_color(c(0xf6f6f6)).child(t::community_settings_sync_report()))
                        .child(
                            div()
                                .mt(px(4.))
                                .text_size(px(13.))
                                .line_height(px(24.))
                                .text_color(white_a(0.55))
                                .child(t::community_settings_report_lede()),
                        ),
                )
                .child(
                    div()
                        .id("sr-close")
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(2.))
                        .cursor_pointer()
                        .group("sr-close")
                        .on_click(move |_, w, cx| close(Act::ReportClose, w, cx))
                        .child(
                            div()
                                .size(px(30.))
                                .rounded_full()
                                .border(px(1.5))
                                .border_color(c(0x4a4a4a))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(12.))
                                .text_color(c(0x9a9a9a))
                                .group_hover("sr-close", |d| d.text_color(c(0xffffff)).border_color(c(0x9a9a9a)))
                                .child("✕"),
                        ),
                ),
        )
        .child(body)
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(8.))
                .px(px(18.))
                .py(px(12.))
                .border_t_1()
                .border_color(ca(57, 57, 57, 0.5))
                .child(text_btn("sr-done", t::community_settings_report_close(), true, click(on, || Act::ReportClose)))
                .child(save_btn("sr-copy", t::community_settings_report_copy(), !r.text.is_empty(), click(on, || Act::ReportCopy))),
        );
    let dismiss = on.clone();
    div()
        .id("sr-overlay")
        .absolute()
        .inset_0()
        .bg(ca(0, 0, 0, 0.7))
        .flex()
        .items_center()
        .justify_center()
        .p(px(16.))
        .occlude()
        .on_click(move |_, w, cx| {
            cx.stop_propagation();
            dismiss(Act::ReportClose, w, cx)
        })
        .child(card)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relay_addresses() {
        let list = vec!["wss://a.example".to_string()];
        assert_eq!(
            relay_address("relay.example.com/", &list, None).as_deref(),
            Ok("wss://relay.example.com")
        );
        assert!(relay_address("ws://plain.example", &list, None).is_err());
        assert_eq!(
            relay_address("ws://abc.onion", &list, None).as_deref(),
            Ok("ws://abc.onion")
        );
        assert_eq!(
            relay_address("WSS://A.example/", &list, None),
            Err("That relay is already listed.".into())
        );
        assert_eq!(
            voice_address("relay.example.com", &[]).as_deref(),
            Ok("https://relay.example.com/")
        );
        assert!(voice_address("http://relay.example.com", &[]).is_err());
    }
}

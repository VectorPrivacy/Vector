//! `ProfileScreen`: the expanded profile, ours or a contact's. Header, banner and avatar,
//! names and status, the contact options, description and npub.

use crate::kit::Tipped as _;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnyElement, App, FontWeight, Hsla, MouseButton, ObjectFit, SharedString, Window, div, px, svg};
use crate::pic::img;

use crate::data::Store;
use crate::t;
use crate::theme::*;
use crate::timeline::DANGER;

/// What the screen asks the app to do.
#[derive(Clone, PartialEq)]
pub enum Act {
    Back,
    Message,
    ToggleMute,
    Share,
    CopyNpub,
    Qr,
    More,
    CloseMore,
    Nickname,
    Block,
    /// Hide (or show again) this account's status from them.
    HidePresence(bool),
    /// Inline code, clicked.
    CopyCode(String),
    /// A custom emoji that didn't draw: why, or empty.
    EmojiMissing(String),
    Edit,
    SetStatus,
    Switcher,
    /// The open switcher's delete mode.
    SwitcherEdit,
    /// Leave Edit Mode: save, or (true) cancel.
    ExitEdit(bool),
    RemoveBanner,
    /// Pick a new picture: the banner, or (false) the avatar.
    Pick(bool),
    /// Open a badge's card.
    Badge(Badge),
    /// A mention in the bio: that person's mini profile.
    Mention(String),
    /// A link in the bio.
    Link(String),
    /// A translation pill: after the bio, or the status.
    Translate(crate::translation::Field, crate::translation::Act),
    /// Our own dot: open or close the quick status picker.
    QuickStatus,
    CloseQuick,
    PickStatus(vector_core::presence::Manual),
    /// Join their game.
    JoinGame,
    /// A Steam link built here from their AppID or SteamID: the client, or the store's page.
    Steam(String),
    /// An App Store game's page.
    OpenStore(String),
    /// The message we hold their track or game in: (message, chat).
    ShowMessage(String, String),
    /// Join the voice channel they're in: (community, channel).
    JoinVoice(String, String),
}

#[derive(Clone, Copy, PartialEq)]
pub enum Badge {
    Inviter,
    Fawkes,
    BugHunter,
    V2026,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

/// The open profile and its transient UI.
pub struct Screen {
    pub npub: String,
    /// The chat to return to.
    pub back: Option<SharedString>,
    pub more_open: bool,
    /// The quick status picker under our own dot: when it opened, or when it closed (it fades).
    pub quick: Option<web_time::Instant>,
    pub quick_closed: Option<web_time::Instant>,
    /// When a press outside last closed it, so the same press on its button doesn't reopen it.
    pub more_closed: Option<web_time::Instant>,
    /// Copy feedback: (which, when).
    pub copied: Option<(Act, web_time::Instant)>,
    pub edit: Option<Edit>,
    /// The account switcher hung from this header: open, and whether in delete mode.
    pub switcher: Option<bool>,
    pub badges: crate::backend::badges::Badges,
}

/// Edit Mode's draft of our own profile.
pub struct Edit {
    pub name: gpui::Entity<crate::composer::TextInput>,
    pub bio: gpui::Entity<crate::composer::TextInput>,
    pub removed_banner: bool,
    pub snap_name: String,
    pub snap_about: String,
    pub avatar: Option<Pick>,
    pub banner: Option<Pick>,
}

/// A picture picked in Edit Mode, shown in place until it uploads on save.
pub struct Pick {
    pub path: std::path::PathBuf,
    pub crop: Option<vector_core::image_crop::CropRect>,
    pub preview: std::sync::Arc<gpui::RenderImage>,
}

impl Edit {
    pub fn dirty(&self, cx: &App) -> bool {
        self.removed_banner
            || self.avatar.is_some()
            || self.banner.is_some()
            || self.name.read(cx).text().trim() != self.snap_name
            || self.bio.read(cx).text().trim() != self.snap_about
    }
}

impl Screen {
    pub fn new(npub: String, back: Option<SharedString>) -> Self {
        Self {
            npub,
            back,
            more_open: false,
            quick: None,
            quick_closed: None,
            more_closed: None,
            copied: None,
            edit: None,
            switcher: None,
            badges: Default::default(),
        }
    }

    fn copied(&self, which: Act) -> bool {
        self.copied
            .as_ref()
            .is_some_and(|(w, t)| *w == which && t.elapsed().as_millis() < 2000)
    }
}

/// `#profile .profile-header`'s fill over the app background: rgba(22,22,22,.85).
const HEADER_BG: u32 = 0x131313;
const OPTION_BORDER: u32 = 0x393b3c;
const OPTION_TEXT: u32 = 0xb2b2b2;

fn click(on: &OnAct, a: Act) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| {
        cx.stop_propagation();
        on(a.clone(), w, cx)
    }
}

/// `.profile-option`: a 74×70 tile, icon over label.
fn option(
    id: &'static str,
    icon: &'static str,
    icon_size: f32,
    tint: u32,
    label: SharedString,
    active: bool,
) -> gpui::Stateful<gpui::Div> {
    let inset = (30. - icon_size) / 2.;
    div()
        .id(id)
        .relative()
        .mx(px(6.))
        .w(px(74.))
        .h(px(70.))
        .flex_shrink_0()
        .rounded(px(12.))
        .border_2()
        .border_color(c(if active { 0x959899 } else { OPTION_BORDER }))
        .bg(c(if active { 0x171717 } else { APP_BG }))
        .text_color(c(if active { 0xffffff } else { OPTION_TEXT }))
        .cursor_pointer()
        .hover(|s| {
            s.bg(c(0x171717))
                .border_color(c(0x959899))
                .text_color(c(0xffffff))
        })
        .flex()
        .flex_col()
        .items_center()
        .pt(px(8. + inset))
        .child(
            svg()
                .path(icon)
                .size(px(icon_size))
                .text_color(c(tint))
                .flex_shrink_0(),
        )
        .child(
            div()
                .mt(px(-2. + inset))
                .w_full()
                .text_size(px(12.))
                .line_height(px(24.))
                .text_center()
                .whitespace_nowrap()
                .child(label),
        )
}

/// `.profile-share-btn`: an option tile at three quarters size, pinned to the banner.
fn small_option(
    id: &'static str,
    icon: &'static str,
    label: Option<SharedString>,
    edit: bool,
) -> gpui::Stateful<gpui::Div> {
    let d = div()
        .id(id)
        .absolute()
        .top(px(10.))
        .rounded(px(9.))
        .border(px(1.5))
        .border_color(c(OPTION_BORDER))
        .bg(c(APP_BG))
        .text_color(c(OPTION_TEXT))
        .cursor_pointer()
        .hover(|s| {
            s.bg(c(0x171717))
                .border_color(c(0x959899))
                .text_color(c(0xffffff))
        })
        .flex()
        .flex_col()
        .items_center()
        .w(px(55.5));
    match label {
        Some(label) => {
            let (line, cut) = crate::kit::fit_line(label.clone());
            d.tooltip(crate::kit::cut_tip(cut, label))
            .h(px(52.5))
            .pt(px(if edit { 8.3 } else { 6. }))
            .child(
                svg()
                    .path(icon)
                    .size(px(22.5))
                    .text_color(c(PRIMARY))
                    .flex_shrink_0(),
            )
            .child(
                line
                    .mt(px(-1.5))
                    .px(px(3.))
                    .w_full()
                    .text_size(px(9.))
                    .line_height(px(18.)),
            )
        }
        None => d
            .h(px(55.5))
            .pt(px(7.5))
            .child(svg().path(icon).size(px(37.5)).text_color(c(0xffffff))),
    }
}

/// A status as the desktop shows it: white space, line breaks too, runs as one space.
/// The quick status picker that grows out of our own dot on the profile: four rows, small
/// enough to sit the same on a phone or a desktop, eased in and faded out.
fn quick_picker(store: &Store, s: &Screen, on: &OnAct, window: &Window) -> Option<AnyElement> {
    use vector_core::presence::{Manual, St};
    const IN_MS: f32 = 170.;
    const OUT_MS: f32 = 120.;
    let ease = crate::kit::bezier(0.22, 1., 0.36, 1.);
    let (opacity, scale) = if let Some(at) = s.quick {
        let t = (at.elapsed().as_secs_f32() * 1000. / IN_MS).min(1.);
        if t < 1. {
            window.request_animation_frame();
        }
        let e = ease(t);
        (e, 0.86 + 0.14 * e)
    } else {
        let t = s.quick_closed?.elapsed().as_secs_f32() * 1000. / OUT_MS;
        if t >= 1. {
            return None;
        }
        window.request_animation_frame();
        (1. - t, 1. - 0.06 * t)
    };
    let now = crate::presence::my_manual(store);
    let row = |id: &'static str, label: SharedString, st: Option<St>, m: Manual| {
        let on_it = now == m;
        div()
            .id(id)
            .h(px(32.))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(9.))
            .rounded(px(8.))
            .text_size(px(13.))
            .font_weight(if on_it { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
            .text_color(if on_it { c(0xffffff) } else { crate::theme::white_a(0.72) })
            .when(on_it, |d| d.bg(crate::theme::white_a(0.06)))
            .hover(|d| d.bg(crate::theme::white_a(0.08)).text_color(c(0xffffff)))
            .cursor_pointer()
            .on_click(click(on, Act::PickStatus(m)))
            .child(div().size(px(10.)).flex_shrink_0().rounded_full().bg(crate::presence::color(st)))
            .child(div().flex_1().child(label))
            .children(on_it.then(|| svg().path("icons/check.svg").size(px(13.)).text_color(c(ACCENT))))
    };
    let close = on.clone();
    let card = div()
        .id("profile-quick-status")
        .w(px(168.))
        .p(px(4.))
        .flex()
        .flex_col()
        .gap(px(2.))
        .rounded(px(12.))
        .border_1()
        .border_color(c(OPTION_BORDER))
        .bg(c(0x1a1a1a))
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.45),
            offset: gpui::point(px(0.), px(8.)),
            blur_radius: px(24.),
            spread_radius: px(0.),
            inset: false,
        }])
        .on_mouse_down_out(move |_, w, cx| close(Act::CloseQuick, w, cx))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(row("quick-online", crate::t::presence_online(), Some(St::Online), Manual::Auto))
        .child(row("quick-idle", crate::t::presence_idle(), Some(St::Idle), Manual::Idle))
        .child(row("quick-dnd", crate::t::presence_dnd(), Some(St::Dnd), Manual::Dnd))
        .child(row("quick-invisible", crate::t::presence_invisible(), None, Manual::Invisible));
    // Hangs from the dot (bottom right of the avatar), growing from its top right corner.
    Some(
        gpui::deferred(div().absolute().top(px(191. - 8.)).right(px(-40.)).child(gpui::zoom(card).scale(scale).opacity(opacity)))
            .with_priority(1)
            .into_any_element(),
    )
}

pub(crate) fn status_title(p: &crate::data::UiProfile) -> String {
    // Three lines show a few hundred characters; more would only cost layout time each frame.
    const SHOWN: usize = 4096;
    let title = &p.status().title;
    let mut end = title.len().min(SHOWN * 2);
    while !title.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = crate::kit::one_line(&title[..end]).into_owned();
    if out.len() > SHOWN {
        let mut end = SHOWN;
        while !out.is_char_boundary(end) {
            end -= 1;
        }
        out.truncate(end);
    }
    out
}

/// Whether `npub`'s status carries `:shortcode:`s that [`status`] draws.
pub(crate) fn status_has_emoji(store: &Store, npub: &str) -> bool {
    store.profiles.get(npub).is_some_and(|p| !p.status().emoji_tags.is_empty())
}

/// A status line with the profile's own `:shortcode:`s.
pub(crate) fn status(store: &Store, npub: &str, look: crate::inline::Look) -> crate::inline::Inline {
    let media = crate::media::shared();
    let p = store.profiles.get(npub).map(|p| &**p);
    let text = p.map(status_title).unwrap_or_default();
    let tags = p.map(|p| p.status().emoji_tags.as_slice()).unwrap_or_default();
    rich(store, Some(&media), &text, tags, look, false).single_line()
}

/// Status or bio text as the desktop client draws it: emoji, the profile's `:shortcode:`s, and
/// (`mentions`) npubs as pills.
pub(crate) fn rich(
    store: &Store,
    media: Option<&std::cell::RefCell<crate::media::Media>>,
    text: &str,
    tags: &[vector_core::types::EmojiTag],
    look: crate::inline::Look,
    mentions: bool,
) -> crate::inline::Inline {
    rich_tr(store, media, text, tags, (None, None), look, mentions)
}

/// [`rich`] with its translation in its place when one shows (`tr`), and the translation's pill
/// after it.
pub(crate) fn rich_tr(
    store: &Store,
    media: Option<&std::cell::RefCell<crate::media::Media>>,
    text: &str,
    tags: &[vector_core::types::EmojiTag],
    tr: (Option<&str>, Option<crate::inline::Atom>),
    look: crate::inline::Look,
    mentions: bool,
) -> crate::inline::Inline {
    let text = tr.0.unwrap_or(text);
    let revealed = std::collections::HashSet::new();
    let custom = media.and_then(|media| crate::timeline::custom_emoji(store, media, tags));
    let name_of = |npub: &str| store.name(npub);
    let atoms = crate::markdown::plain(
        text,
        &crate::markdown::Ctx {
            base: look.clone(),
            revealed: &revealed,
            custom: custom.as_ref().map(|f| f as &dyn Fn(&str, f32) -> Option<crate::media::Custom>),
            now: store.now_ms() as f64 / 1000.,
            mention: if mentions { Some(&name_of) } else { None },
            tags: &[],
            mask: Some(&|t: &str| store.stream_mask(t)),
            colors: &[],
            go: None,
        },
    );
    tagged(atoms, tr.1, look)
}

/// `atoms` with a translation's pill after them, a space apart.
fn tagged(atoms: impl Into<std::rc::Rc<[crate::inline::Atom]>>, tag: Option<crate::inline::Atom>, look: crate::inline::Look) -> crate::inline::Inline {
    let atoms = atoms.into();
    match tag {
        Some(tag) => {
            let mut v: Vec<crate::inline::Atom> = atoms.iter().cloned().collect();
            let space = crate::inline::Atom::Text { text: " ".into(), look: look.clone(), kind: crate::inline::Kind::Plain };
            v.extend([space, crate::inline::Atom::Gap(6.), tag]);
            crate::inline::inline(v, look)
        }
        None => crate::inline::inline(atoms, look),
    }
}

/// A bio as messages draw it: links clickable, Vector links as pills, npubs as mentions; its
/// translation in its place when one shows (`tr`), with the translation's pill after it.
pub(crate) fn bio(
    store: &Store,
    media: Option<&std::cell::RefCell<crate::media::Media>>,
    npub: &str,
    about: &str,
    tr: (Option<&str>, Option<crate::inline::Atom>),
    look: crate::inline::Look,
) -> crate::inline::Inline {
    let (shown, tag) = tr;
    let key = if shown.is_some() { crate::translation::Field::Bio.key(npub) } else { npub.to_string() };
    let about = shown.unwrap_or(about);
    let revealed = std::collections::HashSet::new();
    let custom = media.and_then(|media| crate::timeline::custom_emoji(store, media, &[]));
    let name_of = |npub: &str| store.name(npub);
    let go = |url: &str, look: &crate::inline::Look| crate::golinks::pill(store, url, None, look);
    let atoms = crate::markdown::cache::plain(
        &key,
        about,
        &crate::markdown::Ctx {
            base: look.clone(),
            revealed: &revealed,
            custom: custom.as_ref().map(|f| f as &dyn Fn(&str, f32) -> Option<crate::media::Custom>),
            now: store.now_ms() as f64 / 1000.,
            mention: Some(&name_of),
            tags: &[],
            mask: Some(&|t: &str| store.stream_mask(t)),
            colors: &[],
            go: Some(&go),
        },
    );
    tagged(atoms, tag, look)
}

pub fn pane(
    store: &Store,
    media: &std::cell::RefCell<crate::media::Media>,
    s: &Screen,
    on: &OnAct,
    tr: Option<&crate::translation::Translations>,
    window: &Window,
    cx: &App,
) -> AnyElement {
    // Someone who never published a profile still gets the page: their npub and actions.
    let blank;
    let p = match store.profiles.get(&s.npub) {
        Some(p) => p,
        None => {
            blank = Box::new(crate::data::UiProfile::blank(s.npub == store.my_npub));
            &blank
        }
    };
    let mine = p.mine;
    let name = store.name(&s.npub);
    let status = status_title(p);
    let (status_shown, status_tag) = crate::translation::offered(tr, crate::translation::Field::Status, &s.npub, &status, mine);
    let status_text = if status.is_empty() && mine {
        t::profile_set_status().to_string()
    } else {
        status.clone()
    };
    let known = [&p.nickname, &p.name, &p.display_name].into_iter().find(|n| !n.is_empty()).map(|n| n.to_string());
    let named = known.is_some();
    let secondary = known
        .unwrap_or_else(|| {
            if mine {
                t::profile_anonymous().into()
            } else {
                format!("{}…", &s.npub[..s.npub.len().min(10)])
            }
        });
    let muted = store.chat(&s.npub).is_some_and(|c| c.muted);
    let editing = s.edit.as_ref().filter(|_| mine);
    let detail = crate::data::details::get(&s.npub);
    let banner = (!detail.banner_cached.is_empty()
        && !store.pictures_held(&s.npub)
        && !editing.is_some_and(|e| e.removed_banner))
    .then(|| store.media_root.join(&*detail.banner_cached));
    let dark = mine || !detail.banner.is_empty();
    let banner_h = if dark { 200. } else { 115. };

    // ── header ──
    let header = {
        let info = if mine {
            div()
                .id("my-profile-switcher")
                .mt(px(5.))
                .px(px(8.))
                .py(px(4.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .gap(px(6.))
                .cursor_pointer()
                .hover(|s| s.bg(white_a(0.05)))
                .on_click(click(on, Act::Switcher))
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(18.))
                        .line_height(px(24.))
                        .text_color(c(0xf7f4f4))
                        .child(t::profile_mine()),
                )
                .child(
                    svg()
                        .path("ui/switcher-chevron.svg")
                        .size(px(14.))
                        .text_color(white_a(0.7))
                        .with_transformation(crate::kit::turn(
                            "profile-switcher-chevron",
                            s.switcher.is_some(),
                            std::f32::consts::PI,
                            0.16,
                            crate::kit::css_ease(),
                        )),
                )
                .into_any_element()
        } else {
            div()
                .max_w(gpui::relative(0.6))
                .min_w_0()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .mt(px(5.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .min_w_0()
                        .max_w_full()
                        .child(crate::ui::avatar(store, &s.npub, 22.))
                        .child(div().min_w_0().child(name_line(&name, RUBIK, c(TEXT), named.then_some((8, &*s.npub))).single_line())),
                )
                .when(!status.is_empty(), |d| {
                    d.child(div().w_full().flex().justify_center().opacity(0.8).child(
                        rich(store, Some(media), status_shown.unwrap_or(&status), &p.status().emoji_tags, crate::inline::Look::new(INTER, 14., 21., c(TEXT)), false)
                            .single_line(),
                    ))
                })
                .into_any_element()
        };
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(60.))
            .bg(c(HEADER_BG))
            .flex()
            .items_center()
            .justify_center()
            .when(!mine, |d| {
                d.child(
                    div()
                        .id("profile-back")
                        .absolute()
                        .top(px(10.))
                        .left(px(5.))
                        .p(px(5.))
                        .cursor_pointer()
                        .on_click(click(on, Act::Back))
                        .child(
                            svg()
                                .path("icons/chevron-double-left.svg")
                                .size(px(30.))
                                .text_color(c(ACCENT)),
                        ),
                )
            })
            .when_some(s.switcher, |d, deleting| {
                // .profile-switcher-trash-toggle
                d.child(
                    div()
                        .id("profile-switcher-trash-toggle")
                        .absolute()
                        .left(px(10.))
                        .top(px(13.))
                        .p(px(5.))
                        .rounded(px(4.))
                        .cursor_pointer()
                        .group("switcher-trash")
                        .on_click(click(on, Act::SwitcherEdit))
                        .child(
                            svg()
                                .path("ui/switcher-trash.svg")
                                .size(px(24.))
                                .text_color(if deleting { c(DANGER) } else { white_a(0.45) })
                                .when(!deleting, |i| {
                                    i.group_hover("switcher-trash", |s| s.text_color(white_a(0.75)))
                                }),
                        ),
                )
            })
            .child(info)
            .when_some(editing, |d, e| d.child(edit_bar(e.dirty(cx), on)))
    };

    // ── banner and avatar ──
    let mut banner_box = div()
        .relative()
        .w_full()
        .h(px(banner_h))
        .flex_shrink_0()
        .bg(c(if dark { 0x1b1b1b } else { 0x0a0a0a }));
    if let Some(pick) = editing.and_then(|e| e.banner.as_ref()) {
        banner_box = banner_box.child(
            img(pick.preview.clone())
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(ObjectFit::Cover),
        );
    } else if let Some(path) = banner {
        banner_box = banner_box.child(
            img(path)
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(ObjectFit::Cover),
        );
    }
    if editing.is_some() {
        banner_box = banner_box.child(
            div()
                .id("profile-banner")
                .absolute()
                .inset_0()
                .cursor_pointer()
                .hover(|s| s.bg(c(APP_BG).opacity(0.25)))
                .on_click(click(on, Act::Pick(true))),
        );
    }
    if mine && editing.is_none() {
        banner_box = banner_box
            .child(
                small_option("profile-edit-btn", "icons/edit.svg", Some(t::profile_edit()), true)
                    .left(px(18.5))
                    .on_click(click(on, Act::Edit)),
            )
            .child(
                small_option(
                    "profile-share-btn",
                    if s.copied(Act::Share) {
                        "icons/check.svg"
                    } else {
                        "icons/share.svg"
                    },
                    Some(t::profile_share()),
                    false,
                )
                .right(px(16.))
                .on_click(click(on, Act::Share)),
            );
    }
    if editing.is_none() {
        banner_box = banner_box.child(
            small_option("profile-qr-btn", "ui/qr.svg", None, false).aria_label(t::profile_show_qr())
                .right(px(16.))
                .top(px(if mine { 68. } else { 10. }))
                .on_click(click(on, Act::Qr)),
        );
    }

    let picked = editing
        .and_then(|e| e.avatar.as_ref())
        .map(|p| p.preview.clone());
    let big_avatar = match store.avatar_path(&s.npub) {
        _ if picked.is_some() => img(picked.unwrap())
            .size(px(175.))
            .rounded_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element(),
        Some(path) => crate::pic::img_face(path, 175.)
            .size(px(175.))
            .rounded_full()
            .object_fit(ObjectFit::Cover)
            .into_any_element(),
        None => img(crate::theme::user_face())
            .size(px(175.))
            .rounded_full()
            .into_any_element(),
    };
    let avatar = div()
        .id("profile-avatar")
        .mt(px(-87.))
        .size(px(191.))
        .flex_shrink_0()
        .rounded_full()
        .bg(c(APP_BG))
        .flex()
        .items_center()
        .justify_center()
        .relative()
        .child(
            div()
                .when(editing.is_some(), |d| d.hover(|s| s.opacity(0.75)))
                .child(big_avatar),
        )
        .children(store.presence.get(&s.npub).filter(|v| v.known && editing.is_none()).map(|v| {
            let invisible = mine && v.st.is_none() && crate::presence::my_manual(store) == vector_core::presence::Manual::Invisible;
            let words = crate::presence::badge_words(v, invisible);
            div()
                .child(crate::presence::dot_for(store, &s.npub, v.st, crate::presence::Badge::of(v), 38., APP_BG))
                .id("profile-presence-dot")
                .when(!mine, |d| d.role(gpui::Role::Image))
                .aria_label(words.clone())
                .tip(words)
                .absolute()
                .right(px(14.))
                .bottom(px(14.))
                .when(mine, |d| d.cursor_pointer().on_click(click(on, Act::QuickStatus)))
        }))
        .children(mine.then(|| quick_picker(store, s, on, window)).flatten())
        .when(editing.is_some(), |d| {
            d.cursor_pointer().on_click(click(on, Act::Pick(false)))
        });

    if let Some(e) = editing {
        let body = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .child(banner_box)
            .child(avatar)
            .child(edit_fields(e, detail.banner.trim().is_empty(), on));
        return frame(body, header, true);
    }

    // ── names, status, options ──
    let mut body = div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .child(banner_box)
        .child(avatar)
        .child(
            div()
                .mt(px(10.))
                .w(gpui::relative(0.6))
                .text_center()
                .font_weight(FontWeight::BOLD)
                .text_size(px(18.72))
                .line_height(px(24.))
                .flex()
                .justify_center()
                .gap(px(4.))
                .child(div().min_w_0().child(name_line(&secondary, INTER, c(TEXT), named.then_some((7, &*s.npub))).clamp(3).centre()))
                .when(p.bot, |d| {
                    d.child(
                        svg()
                            .path("icons/bot.svg")
                            .size(px(18.))
                            .mt(px(3.))
                            .text_color(c(PRIMARY)),
                    )
                }),
        );
    let status_line = div()
        .id("profile-secondary-status")
        .mt(px(5.))
        .w(gpui::relative(0.9))
        .text_center()
        .text_size(px(14.))
        .line_height(px(21.))
        .opacity(0.8)
        .when(mine, |d| {
            d.cursor_pointer().on_click(click(on, Act::SetStatus))
        })
        .flex()
        .justify_center()
        .when(status_text.is_empty(), |d| d.h_0())
        .child({
            let on = on.clone();
            let line = rich_tr(
                store,
                Some(media),
                &status_text,
                if status.is_empty() { &[] } else { &p.status().emoji_tags },
                (status_shown, status_tag),
                crate::inline::Look::new(INTER, 14., 21., c(TEXT)),
                false,
            )
            .clamp(3)
            .centre();
            // Our own opens the editor on a press, so it isn't selectable.
            let line = if mine { line } else { line.selectable_alone(3, &s.npub) };
            line.id("profile-status-text")
            .on_click(Rc::new(move |t, w, cx| {
                if let crate::inline::Target::Code(text) = &t {
                    on(Act::CopyCode(text.to_string()), w, cx)
                } else if let crate::inline::Target::Action(a) = t {
                    if let Some(why) = a.strip_prefix(crate::inline::EMOJI_MISSING) {
                        on(Act::EmojiMissing(why.to_string()), w, cx)
                    } else if let Some(act) = crate::translation::parse(&a) {
                        on(Act::Translate(crate::translation::Field::Status, act), w, cx)
                    }
                }
            }))
        });
    body = body.child(status_line);
    if let Some(v) = store.presence.get(&s.npub).filter(|v| v.known && !store.stream_hidden(&s.npub)) {
        let invisible = mine && v.st.is_none() && crate::presence::my_manual(store) == vector_core::presence::Manual::Invisible;
        let open: crate::presence::OpenStore = {
            let on = on.clone();
            Rc::new(move |id, w, cx| on(Act::OpenStore(id), w, cx))
        };
        let lines = crate::presence::profile_lines(store, v, invisible, Some(open));
        // Our own: the line opens the Status Editor.
        body = body.children(lines.map(|lines| {
            if mine {
                lines.id("profile-presence-lines").cursor_pointer().on_click(click(on, Act::SetStatus)).into_any_element()
            } else {
                lines.into_any_element()
            }
        }));
        // The Rich Presence card: the game or track, with its Join inside.
        let steam = crate::presence::steam_game(v);
        let join = (!mine)
            .then(|| crate::presence::joinable(&s.npub, v))
            .flatten()
            .map(|full| {
                let button = crate::presence::join_button("profile-join", full).w_full();
                if full { button } else { button.on_click(click(on, Act::JoinGame)) }.into_any_element()
            })
            .or_else(|| {
                let link = crate::presence::steam_join_link(steam.as_ref().filter(|_| !mine)?)?;
                Some(crate::presence::join_on_steam_button("profile-join-steam").w_full().on_click(click(on, Act::Steam(link))).into_any_element())
            })
            .or_else(|| {
                let (community, channel) = crate::presence::voice_join(store, v).filter(|_| !mine && crate::presence::calling(v))?;
                Some(crate::presence::join_button("profile-join-voice", false).w_full().on_click(click(on, Act::JoinVoice(community, channel))).into_any_element())
            });
        let view_game = crate::presence::store_game(store, v)
            .map(|g| crate::presence::view_game_button("profile-view-game").w_full().on_click(click(on, Act::OpenStore(g.id))).into_any_element())
            .or_else(|| {
                let (msg, chat) = crate::presence::held_game_at(&s.npub, v)?;
                Some(crate::presence::view_game_button("profile-view-held").w_full().on_click(click(on, Act::ShowMessage(msg, chat))).into_any_element())
            })
            .or_else(|| {
                let link = crate::presence::steam_store_link(steam.as_ref()?.app);
                Some(crate::presence::view_on_steam_button("profile-view-steam").w_full().on_click(click(on, Act::Steam(link))).into_any_element())
            })
            .or_else(|| {
                if let Some((msg, chat)) = crate::presence::track_file(v).and_then(|f| crate::presence::track_at(&f)) {
                    return Some(crate::presence::show_track_button("profile-show-track").w_full().on_click(click(on, Act::ShowMessage(msg, chat))).into_any_element());
                }
                crate::presence::play_link(v).map(|(link, service)| crate::presence::play_on_button("profile-play-on", service).w_full().on_click(click(on, Act::Link(link))).into_any_element())
            });
        let card = crate::presence::rich_card(store, v, 300., 0x141414, join, view_game);
        body = body.children(card.map(|card| div().mb(px(10.)).flex().justify_center().child(card)));
    }
    // #profile-badges: empty, its margin collapses into the options'.
    if s.badges.invites > 0 || s.badges.fawkes || s.badges.bug > 0 || s.badges.v2026 {
        let b = s.badges;
        let badge = |id: &'static str, src: SharedString, first: bool, which: Badge| {
            div()
                .id(id)
                .size(px(30.))
                .when(!first, |d| d.ml(px(5.)))
                .cursor_pointer()
                .on_click(click(on, Act::Badge(which)))
                .child(crate::kit::sharp_svg(src, 30., window, cx))
        };
        body = body.child(
            div()
                .mt(px(5.))
                .flex()
                .when(b.invites > 0, |d| {
                    d.child(badge(
                        "badge-inviter",
                        "icons/vector_badge_hex_placeholder.svg".into(),
                        true,
                        Badge::Inviter,
                    ))
                })
                .when(b.fawkes, |d| {
                    d.child(badge(
                        "badge-fawkes",
                        "icons/fawkes_mask.svg".into(),
                        false,
                        Badge::Fawkes,
                    ))
                })
                .when(b.bug > 0, |d| {
                    d.child(badge(
                        "badge-bug",
                        format!("icons/bughunter_{}.svg", b.bug).into(),
                        false,
                        Badge::BugHunter,
                    ))
                })
                .when(b.v2026, |d| {
                    d.child(badge(
                        "badge-v2026",
                        "icons/vforvector2026.svg".into(),
                        false,
                        Badge::V2026,
                    ))
                }),
        );
    }

    if !mine {
        let more = {
            let mut m = option(
                "profile-option-more",
                "icons/dots-horizontal.svg",
                33.,
                0xffffff,
                t::profile_more(),
                s.more_open,
            )
            .on_click(click(on, Act::More));
            if s.more_open {
                let item = |id: &'static str,
                            label: SharedString,
                            icon: &'static str,
                            danger: bool,
                            a: Act| {
                    let tint = if danger { c(DANGER) } else { c(OPTION_TEXT) };
                    div()
                        .id(id)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(10.))
                        .px(px(14.))
                        .py(px(10.))
                        .text_size(px(14.))
                        .line_height(px(24.))
                        .text_color(tint)
                        .whitespace_nowrap()
                        .cursor_pointer()
                        .when(danger, |d| d.hover(|s| s.bg(crate::theme::ta(crate::theme::DANGER, 0.1))))
                        .when(!danger, |d| {
                            d.hover(|s| s.bg(c(0x2a2a2a)).text_color(c(0xffffff)))
                        })
                        .on_click(click(on, a))
                        .child(label)
                        .child(svg().path(icon).size(px(18.)).text_color(if danger {
                            c(DANGER)
                        } else {
                            c(0xffffff)
                        }))
                };
                let close = on.clone();
                m = m.child(
                    gpui::deferred(
                        div()
                            .id("profile-more-dropdown")
                            .absolute()
                            .bottom(px(78.))
                            .right(px(-2.))
                            .min_w(px(150.))
                            .rounded(px(10.))
                            .border_1()
                            .border_color(c(OPTION_BORDER))
                            .bg(c(0x1e1e1e))
                            .overflow_hidden()
                            .shadow(vec![gpui::BoxShadow {
                                color: ca(0, 0, 0, 0.4),
                                offset: gpui::point(px(0.), px(4.)),
                                blur_radius: px(16.),
                                spread_radius: px(0.),
                                inset: false,
                            }])
                            .on_mouse_down_out(move |_, w, cx| close(Act::CloseMore, w, cx))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(item(
                                "profile-more-nickname",
                                t::profile_nickname(),
                                "icons/edit.svg",
                                false,
                                Act::Nickname,
                            ))
                            .child({
                                let hidden = store.my_presence.as_ref().is_some_and(|c| c.hide.contains(&s.npub));
                                item(
                                    "profile-more-presence",
                                    if hidden { t::presence_show_to() } else { t::presence_hide_from() },
                                    "icons/eye-off.svg",
                                    false,
                                    Act::HidePresence(!hidden),
                                )
                            })
                            .child(item(
                                "profile-more-block",
                                if p.is_blocked { t::profile_unblock() } else { t::profile_block() },
                                "icons/x-user.svg",
                                true,
                                Act::Block,
                            )),
                    )
                    .with_priority(1),
                );
            }
            m
        };
        body = body.child(
            div()
                .mt(px(15.))
                .h(px(50.))
                .w_full()
                .flex()
                .justify_center()
                .child(
                    option(
                        "profile-option-message",
                        "icons/message.svg",
                        30.,
                        0xffffff,
                        t::profile_message(),
                        false,
                    )
                    .on_click(click(on, Act::Message)),
                )
                .child(
                    option(
                        "profile-option-mute",
                        if muted {
                            "icons/volume-mute.svg"
                        } else {
                            "icons/volume-max.svg"
                        },
                        30.,
                        0xffffff,
                        if muted { t::profile_unmute() } else { t::profile_mute() },
                        false,
                    )
                    .on_click(click(on, Act::ToggleMute)),
                )
                .child(
                    option(
                        "profile-option-share",
                        if s.copied(Act::Share) {
                            "icons/check.svg"
                        } else {
                            "icons/share.svg"
                        },
                        30.,
                        PRIMARY,
                        t::profile_share(),
                        false,
                    )
                    .on_click(click(on, Act::Share)),
                )
                .child(more),
        );
    }

    let about = detail.about.trim().to_string();
    let placeholder = about.is_empty();
    body = body
        .child(
            div()
                .mt(px(if mine { 10. } else { 50. }))
                .w(gpui::relative(0.9))
                .text_center()
                .text_size(px(14.))
                .line_height(px(24.))
                .opacity(if placeholder { 0.5 } else { 0.8 })
                .flex()
                .justify_center()
                .child(if placeholder {
                    t::profile_no_description().into_any_element()
                } else {
                    let on = on.clone();
                    let tr = crate::translation::offered(tr, crate::translation::Field::Bio, &s.npub, &about, mine);
                    bio(store, Some(media), &s.npub, &about, tr, crate::inline::Look::new(INTER, 14., 24., c(TEXT)))
                        .centre()
                        .selectable_alone(0, &s.npub)
                        .id("profile-description")
                        .on_click(Rc::new(move |t, w, cx| match t {
                            crate::inline::Target::Mention(npub) => on(Act::Mention(npub.to_string()), w, cx),
                            crate::inline::Target::Link(url) => on(Act::Link(url.to_string()), w, cx),
                            crate::inline::Target::Code(text) => on(Act::CopyCode(text.to_string()), w, cx),
                            crate::inline::Target::Action(a) => {
                                if let Some(why) = a.strip_prefix(crate::inline::EMOJI_MISSING) {
                                    on(Act::EmojiMissing(why.to_string()), w, cx)
                                } else if let Some(act) = crate::translation::parse(&a) {
                                    on(Act::Translate(crate::translation::Field::Bio, act), w, cx)
                                }
                            }
                            _ => {}
                        }))
                        .into_any_element()
                }),
        )
        .child(npub_card(s, mine, on));

    frame(body, header, mine)
}

/// A person's name in bold, selectable on the surface given.
fn name_line(name: &str, family: &'static str, color: Hsla, select: Option<(u16, &str)>) -> crate::inline::Inline {
    let mut look = crate::inline::Look::new(family, 18.72, 24., color);
    look.weight = FontWeight::BOLD;
    let line = crate::inline::emoji_line(name, look, 20., 4.);
    match select {
        Some((surface, npub)) => line.selectable_alone(surface, npub),
        None => line,
    }
}

/// The npub and its label, all one copy button.
fn npub_card(s: &Screen, mine: bool, on: &OnAct) -> impl IntoElement {
    let icon = if s.copied(Act::CopyNpub) { "icons/check.svg" } else { "icons/copy.svg" };
    div()
        .id("profile-npub-copy")
        .aria_description(t::profile_copy_npub())
        .mt(px(28.))
        .mb(px(32.))
        .max_w(gpui::relative(0.92))
        .px(px(14.))
        .py(px(12.))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(5.))
        .rounded(px(12.))
        .cursor_pointer()
        .hover(|s| s.bg(white_a(0.05)))
        .active(|s| s.bg(white_a(0.09)))
        .on_click(click(on, Act::CopyNpub))
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .text_size(px(18.72))
                .line_height(px(24.))
                .text_color(c(0xf7f4f4))
                .child(if mine { t::profile_my_npub() } else { t::profile_npub() }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                // Balances the icon, so the key sits centred under its label.
                .pl(px(24.))
                .max_w_full()
                .child(
                    div()
                        .min_w_0()
                        .whitespace_nowrap()
                        .text_size(px(14.))
                        .line_height(px(24.))
                        .opacity(0.9)
                        .child(format!(
                            "{}...{}",
                            &s.npub[..16.min(s.npub.len())],
                            &s.npub[s.npub.len().saturating_sub(16)..]
                        )),
                )
                .child(svg().path(icon).size(px(18.)).flex_shrink_0().text_color(c(PRIMARY))),
        )
}

fn frame(body: gpui::Div, header: gpui::Div, mine: bool) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .h_full()
        .relative()
        .bg(c(APP_BG))
        .child(
            div()
                .id("profile-content")
                .absolute()
                .top(px(60.))
                .left_0()
                .right_0()
                .bottom(px(if mine { 0. } else { 6. }))
                .overflow_y_scroll()
                .child(body),
        )
        .child(header)
        .into_any_element()
}

/// `#profile-edit-bar`: Exit, the state of the draft, Save.
fn edit_bar(dirty: bool, on: &OnAct) -> gpui::Div {
    let side = |id: &'static str,
                icon: &'static str,
                size: f32,
                tint: Hsla,
                label: SharedString,
                a: Act| {
        div()
            .id(id)
            .flex()
            .items_center()
            .gap(px(6.))
            .cursor_pointer()
            .hover(|s| s.opacity(0.75))
            .on_click(click(on, a))
            .child(svg().path(icon).size(px(size)).text_color(tint))
            .child(div().text_size(px(16.)).line_height(px(24.)).child(label))
    };
    div()
        .absolute()
        .inset_0()
        .px(px(20.))
        .flex()
        .items_center()
        .justify_between()
        .bg(c(0x151515))
        .child(side(
            "profile-edit-cancel-btn",
            "icons/edit-x.svg",
            14.,
            c(DANGER),
            t::profile_edit_exit(),
            Act::ExitEdit(true),
        ))
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .text_size(px(12.))
                .line_height(px(24.))
                .text_color(white_a(0.6))
                .opacity(0.8)
                .child(if dirty {
                    t::profile_edit_unsaved()
                } else {
                    t::profile_edit_on()
                }),
        )
        .child(side(
            "profile-edit-save-btn",
            "icons/save.svg",
            16.,
            c(PRIMARY),
            t::profile_edit_save(),
            Act::ExitEdit(false),
        ))
}

/// `ProfileEditFields`: Remove Banner, Username and Bio.
fn edit_fields(e: &Edit, no_banner: bool, on: &OnAct) -> gpui::Div {
    let label = |text: String| {
        div()
            .w_full()
            .text_center()
            .text_size(px(11.))
            .line_height(px(24.))
            .text_color(white_a(0.4))
            .child(text)
    };
    let wrapper = |id: &'static str, field: &gpui::Entity<crate::composer::TextInput>| {
        let field = field.clone();
        div()
            .id(id)
            .on_mouse_down(gpui::MouseButton::Left, move |e, window, cx| {
                // The whole box takes the press, not only the lines written so far.
                if field.update(cx, |f, cx| f.press_beside(e, window, cx)) {
                    window.prevent_default();
                }
            })
            .cursor_text()
            .w_full()
            .mt(px(8.))
            .px(px(14.))
            .py(px(6.))
            .rounded(px(6.))
            .border_1()
            .border_color(white_a(0.12))
            .bg(white_a(0.05))
    };
    div()
        .mt(px(16.))
        .w(gpui::relative(0.9))
        .flex()
        .flex_col()
        .when(!no_banner && !e.removed_banner, |d| {
            d.child(
                div()
                    .id("profile-remove-banner")
                    .self_center()
                    .mb(px(12.))
                    .px(px(6.))
                    .py(px(2.))
                    .text_size(px(12.5))
                    .text_color(c(0x8a8a8a))
                    .hover(|s| s.text_color(c(DANGER)))
                    .cursor_pointer()
                    .on_click(click(on, Act::RemoveBanner))
                    .child(t::profile_remove_banner()),
            )
        })
        .child(label(crate::t::profile_username().to_uppercase()))
        .child(wrapper("profile-edit-name", &e.name).child(div().h(px(24.)).flex().items_center().child(e.name.clone())))
        .child(div().mt(px(12.)).child(label(crate::t::profile_bio().to_uppercase())))
        .child(
            wrapper("profile-edit-bio", &e.bio)
                .pb(px(12.))
                .child(div().min_h(px(60.)).child(e.bio.clone())),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(title: &str) -> crate::data::UiProfile {
        let mut p = crate::data::UiProfile::default();
        p.status_mut().title = title.into();
        p
    }

    #[test]
    fn a_status_reads_as_one_line() {
        assert_eq!(status_title(&with("  first line\nsecond\r\n\n third\tend ")), "first line second third end");
        assert_eq!(status_title(&with("\n\n")), "");
    }

    #[test]
    fn a_huge_status_keeps_what_a_line_can_show() {
        assert_eq!(status_title(&with(&"é".repeat(100_000))).len(), 4096);
        assert_eq!(status_title(&with(&"€".repeat(100_000))).len(), 4095);
        let words = status_title(&with(&"word ".repeat(100_000)));
        assert!(words.len() <= 4096 && words.starts_with("word word"));
    }
}

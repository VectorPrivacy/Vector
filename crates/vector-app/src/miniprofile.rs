//! `MiniProfile.svelte`: the compact preview an avatar or name tap opens. Banner, the
//! overlapping avatar, status pill, name, fingerprint, bio, their roles in the community it
//! was opened within, and two actions. Anchored beside the tap, else centred.

use crate::kit::Tipped as _;
use std::rc::Rc;
use web_time::Instant;

use gpui::prelude::*;
use gpui::AnimationExt as _;
use gpui::{AnyElement, App, Bounds, Hsla, Pixels, Point, SharedString, Size, Window, div, point, px, svg};
use crate::pic::img;
use serde_json::Value;

use crate::data::Store;
use crate::theme::*;

/// Relays stay silent for an identity with no metadata; after this long, call it Anon.
const ANON_AFTER_SECS: u64 = 6;
const WIDTH: f32 = 282.;
const MARGIN: f32 = 8.;

pub struct Mini {
    pub npub: String,
    pub community: Option<String>,
    /// What was tapped, in window coordinates; none centres it.
    pub at: Option<Bounds<Pixels>>,
    pub opened: Instant,
    pub roles: Option<Roles>,
    /// The role a change is under way for.
    pub busy: Option<String>,
    /// When the npub was last copied, for its tick.
    pub copied: Option<Instant>,
}

pub struct Roles {
    pub owner: bool,
    pub roles: Vec<Role>,
    pub addable: bool,
}

pub struct Role {
    pub id: String,
    pub name: String,
    pub tint: Hsla,
    pub channel: String,
    pub removable: bool,
}

pub const COPIED_MS: u128 = 2000;

#[derive(Clone)]
pub enum Act {
    Close,
    Message(String),
    View(String),
    /// A link in the bio.
    Link(String),
    /// A translation pill: after the bio, or the status.
    Translate(crate::translation::Field, crate::translation::Act),
    AddRole(Point<Pixels>),
    RemoveRole(String),
    /// Join the game they're playing, in an instance this device holds.
    Join(String),
    /// A Steam link built here from their AppID or SteamID: the client, or the store's page.
    Steam(String),
    /// Join the voice channel they're in: (community, channel).
    JoinVoice(String, String),
    /// An App Store game's page.
    OpenStore(String),
    /// The message we hold their track or game in: (message, chat).
    ShowMessage(String, String),
    CopyNpub(String),
    /// Inline code, clicked.
    CopyCode(String),
    /// A custom emoji that didn't draw: why, or empty.
    EmojiMissing(String),
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

/// `roleTint`: a role's colour, or Discord's default grey.
pub fn tint(color: Option<u64>) -> Hsla {
    match color {
        Some(c) if c > 0 => crate::theme::c(c as u32),
        _ => crate::theme::c(0x99aab5),
    }
}

fn rank(view: &Value, npub: &str) -> i64 {
    roles_of(view)
        .filter(|r| holds(r, npub))
        .filter_map(|r| r["position"].as_i64())
        .min()
        .unwrap_or(i64::MAX)
}

fn roles_of(view: &Value) -> impl Iterator<Item = &Value> {
    view["roles"].as_array().into_iter().flatten()
}

fn holds(role: &Value, npub: &str) -> bool {
    role["holders"].as_array().is_some_and(|h| h.iter().any(|x| x.as_str() == Some(npub)))
}

/// `canEditMemberRoles`: Manage Roles and a strict outrank; the owner's own only by the owner.
pub fn can_edit(view: &Value, owner: Option<&str>, npub: &str) -> bool {
    if !view["can_manage"].as_bool().unwrap_or(false) {
        return false;
    }
    let is_owner = view["is_owner"].as_bool().unwrap_or(false);
    if owner == Some(npub) {
        return is_owner && view["activated"].as_bool().unwrap_or(false);
    }
    is_owner || view["rank"].as_i64().is_some_and(|r| r < rank(view, npub))
}

/// `loadMiniProfileRoles`: their standing, from the roles view.
pub fn roles(view: &Value, owner: Option<&str>, npub: &str) -> Roles {
    let editable = can_edit(view, owner, npub);
    let channel = |id: &str| {
        view["channels"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| c["channel_id"].as_str() == Some(id))
            .and_then(|c| c["name"].as_str())
            .unwrap_or_default()
            .to_string()
    };
    let manageable = |r: &Value| r["manageable"].as_bool().unwrap_or(false);
    Roles {
        owner: owner == Some(npub),
        roles: roles_of(view)
            .filter(|r| holds(r, npub))
            .map(|r| Role {
                id: r["role_id"].as_str().unwrap_or_default().to_string(),
                name: crate::kit::one_line(r["name"].as_str().unwrap_or_default()).into_owned(),
                tint: tint(r["color"].as_u64()),
                channel: r["channel_id"].as_str().map(channel).unwrap_or_default(),
                removable: editable && manageable(r),
            })
            .collect(),
        addable: editable && roles_of(view).any(|r| manageable(r) && !holds(r, npub)),
    }
}

fn click(on: &OnAct, act: Act) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| {
        cx.stop_propagation();
        on(act.clone(), w, cx)
    }
}

/// Right of the tap, else left, else centred on it; clamped to the window.
fn place(at: Bounds<Pixels>, window: Size<Pixels>) -> Point<Pixels> {
    let w = f32::from(window.width);
    let (left, right) = (f32::from(at.left()), f32::from(at.right()));
    let (after, before) = (right + MARGIN, left - WIDTH - MARGIN);
    let fits = |x: f32| x >= MARGIN && x + WIDTH + MARGIN <= w;
    let order = if gpui::layout_rtl() { [before, after] } else { [after, before] };
    let x = order.into_iter().find(|&x| fits(x)).unwrap_or_else(|| {
        (left + f32::from(at.size.width) / 2. - WIDTH / 2.).min(w - WIDTH - MARGIN).max(MARGIN)
    });
    point(px(x), at.top().max(px(MARGIN)))
}

pub fn render(m: &Mini, store: &Store, tr: Option<&crate::translation::Translations>, window: Size<Pixels>, anchors: &crate::kit::Anchors, on: &OnAct) -> AnyElement {
    let npub = m.npub.as_str();
    let p = store.profiles.get(npub);
    let veiled = store.stream_hidden(npub);
    let real = p
        .map(|p| [&p.nickname, &p.name, &p.display_name].into_iter().find(|n| !n.is_empty()).map(|n| n.to_string()).unwrap_or_default())
        .unwrap_or_default();
    let nick = (!veiled && p.is_none_or(|p| p.nickname.is_empty()))
        .then(|| {
            m.community
                .as_ref()
                .and_then(|c| store.nicknames.get(c))
                .and_then(|n| n.get(npub))
                .filter(|n| !n.is_empty())
                .cloned()
        })
        .flatten();
    let shown = if veiled { store.name(npub) } else { nick.clone().unwrap_or_else(|| real.clone()) };
    let aka = nick.as_ref().filter(|n| !real.is_empty() && **n != real).map(|_| real.clone());
    let settled = p.is_some() || m.opened.elapsed().as_secs() >= ANON_AFTER_SECS;
    let loading = shown.is_empty() && !settled;
    let named = !shown.is_empty();
    let name = if named {
        shown
    } else if settled {
        crate::t::member_anon().into()
    } else {
        crate::t::member_loading().into()
    };
    let status = match p {
        Some(p) if !veiled => crate::profile::status_title(p),
        _ => String::new(),
    };
    let about = if veiled { String::new() } else { p.map(|_| crate::data::details::get(npub).about.trim().to_string()).unwrap_or_default() };
    let fingerprint = if veiled {
        String::new()
    } else if npub.len() > 16 {
        format!("{}…{}", &npub[..12], &npub[npub.len() - 4..])
    } else {
        npub.to_string()
    };
    let banner = p
        .filter(|_| !veiled && !store.pictures_held(npub))
        .map(|_| crate::data::details::get(npub))
        .filter(|d| !d.banner_cached.is_empty())
        .map(|d| store.media_root.join(&*d.banner_cached));
    let bot = p.is_some_and(|p| p.bot);
    let roles = m.roles.as_ref().filter(|r| r.owner || !r.roles.is_empty() || r.addable);
    let view = store.presence.get(npub).filter(|v| v.known && !veiled);
    let presence_dot = view.map(|v| {
        let words = crate::presence::badge_words(v, false);
        crate::presence::dot(v.st, crate::presence::Badge::of(v), 20., 0x1a1a1a)
            .id("mini-presence")
            .role(gpui::Role::Image)
            .aria_label(words.clone())
            .tip(words)
            .absolute()
            .top(px(28. + 70. - 20.))
            .left(px(12. + 70. - 20.))
    });
    let live = view.and_then(|v| presence_card(store, npub, v, on));

    let banner = div()
        .h(px(60.))
        .flex_shrink_0()
        .overflow_hidden()
        .bg(gpui::linear_gradient(
            135.,
            gpui::linear_color_stop(crate::call::accent_mix(0.18).blend(c(0x1a1a1a).opacity(0.82)), 0.),
            gpui::linear_color_stop(c(0x1a1a1a), 1.),
        ))
        .relative()
        .children(banner.map(|path| {
            img(path)
                .w(px(WIDTH - 2.))
                .h(px(60.))
                .aspect_ratio((WIDTH - 2.) / 60.)
                .object_fit(gpui::ObjectFit::Cover)
        }));
    let avatar = div()
        .id("mini-profile-avatar")
        .tip(crate::t::member_view_profile())
        .motion_live()
        .absolute()
        .top(px(28.))
        .left(px(12.))
        .size(px(70.))
        .rounded_full()
        .border(px(3.))
        .border_color(c(0x1a1a1a))
        .bg(c(0x1a1a1a))
        .overflow_hidden()
        .cursor_pointer()
        .on_click(click(on, Act::View(m.npub.clone())))
        .child(crate::ui::avatar(store, npub, 64.));
    let status_tr = crate::translation::offered(tr, crate::translation::Field::Status, npub, &status, store.my_npub == npub);
    let status = (!status.is_empty()).then(|| {
        div()
            .absolute()
            .left(px(84.))
            .top(px(50.))
            .max_w(px(WIDTH - 2. - 94.))
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(9.))
            .py(px(4.))
            .rounded(px(12.))
            .bg(ca(0, 0, 0, 0.55))
            .border_1()
            .border_color(white_a(0.08))
            .child(
                div().min_w_0().overflow_hidden().child(if status_tr.0.is_some() || status_tr.1.is_some() {
                    let on = on.clone();
                    let tags = p.map(|p| p.status().emoji_tags.as_slice()).unwrap_or_default();
                    crate::profile::rich_tr(store, None, &status, tags, status_tr, crate::inline::Look::new(INTER, 11.5, 24., white_a(0.92)), false)
                        .single_line()
                        .selectable_alone(4, npub)
                        .id("mini-profile-status")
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
                        .into_any_element()
                } else if crate::profile::status_has_emoji(store, npub) {
                    let on = on.clone();
                    crate::profile::status(store, npub, crate::inline::Look::new(INTER, 11.5, 24., white_a(0.92)))
                        .selectable_alone(4, npub)
                        .id("mini-profile-status")
                        .on_click(Rc::new(move |t, w, cx| {
                            if let crate::inline::Target::Code(text) = &t {
                                on(Act::CopyCode(text.to_string()), w, cx)
                            } else if let crate::inline::Target::Action(a) = t
                                && let Some(why) = a.strip_prefix(crate::inline::EMOJI_MISSING)
                            {
                                on(Act::EmojiMissing(why.to_string()), w, cx)
                            }
                        }))
                        .into_any_element()
                } else {
                    crate::inline::emoji_line(&status, crate::inline::Look::new(INTER, 11.5, 24., white_a(0.92)), 13., 2.).selectable_alone(4, npub).into_any_element()
                }),
            )
    });
    let action = |id: &'static str, label: SharedString, primary: bool, act: Act| {
        div()
            .id(id)
            .flex_1()
            .h(px(29.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(7.))
            .border_1()
            .text_size(px(12.5))
            .font_weight(gpui::FontWeight::MEDIUM)
            .cursor_pointer()
            .when(primary, |d| {
                d.bg(c(PRIMARY)).border_color(gpui::transparent_black()).text_color(c(0x000000)).hover(|d| d.opacity(0.92))
            })
            .when(!primary, |d| {
                d.bg(white_a(0.04)).border_color(white_a(0.08)).text_color(c(0xffffff)).hover(|d| d.bg(white_a(0.1)))
            })
            .on_click(click(on, act))
            .child(label)
    };
    let roles = roles.map(|r| {
        let busy = m.busy.is_some();
        let pill = |content: gpui::Div| {
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .max_w_full()
                .h(px(22.))
                .pl(px(6.))
                .pr(px(8.))
                .rounded(px(6.))
                .bg(white_a(0.05))
                .border_1()
                .border_color(white_a(0.07))
                .text_size(px(12.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(white_a(0.88))
                .child(content)
        };
        let mut list = div().flex().flex_wrap().gap(px(4.));
        if r.owner {
            list = list.child(pill(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(svg().path("icons/crown.svg").size(px(11.)).text_color(c(0xfce459)))
                    .child(div().text_color(c(0xfce459)).child(crate::t::member_owner())),
            ));
        }
        for role in &r.roles {
            let group = SharedString::from(format!("mp-role-{}", role.id));
            let dot = div()
                .id(SharedString::from(format!("mp-dot-{}", role.id)))
                .size(px(10.))
                .flex_shrink_0()
                .rounded_full()
                .bg(role.tint)
                .border_1()
                .border_color(white_a(0.15))
                .flex()
                .items_center()
                .justify_center()
                .when(role.removable, |d| {
                    d.aria_label(crate::t::member_role_remove(&*role.name))
                        .group_hover(group.clone(), |d| d.size(px(12.)).mx(px(-1.)))
                        .when(!busy, |d| d.cursor_pointer().on_click(click(on, Act::RemoveRole(role.id.clone()))))
                        .child(
                            svg()
                                .path("icons/x.svg")
                                .size_full()
                                .text_color(gpui::transparent_black())
                                .group_hover(group.clone(), |s| s.text_color(c(0x1a1a1a))),
                        )
                });
            let label = div()
                .min_w_0()
                .when(!role.channel.is_empty() && role.channel == role.name, |d| {
                    d.child(div().flex_none().mr(px(1.)).text_color(white_a(0.4)).child("#"))
                })
                .flex()
                .child(div().min_w_0().truncate().child(role.name.clone()));
            let row = pill(div().flex().items_center().gap(px(5.)).min_w_0().child(dot).child(label)).group(group);
            list = list.child(if m.busy.as_deref() == Some(role.id.as_str()) {
                // `miniProfileRolePulse`: 0.45 to 0.25 and back, a second each way.
                row.with_animation(
                    SharedString::from(format!("mp-busy-{}", role.id)),
                    gpui::Animation::new(std::time::Duration::from_secs(2)).repeat(),
                    |d, t| d.opacity(0.45 - 0.2 * crate::kit::bezier(0.42, 0., 0.58, 1.)(1. - (2. * t - 1.).abs())),
                )
                .into_any_element()
            } else {
                row.into_any_element()
            });
        }
        if r.addable {
            let (on, spot) = (on.clone(), anchors.clone());
            list = list.child(
                div()
                    .id("mp-role-add")
                    .relative()
                    .size(px(22.))
                    .rounded(px(6.))
                    .border_1()
                    .border_dashed()
                    .border_color(white_a(0.18))
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(!busy, |d| {
                        d.cursor_pointer().hover(|d| d.bg(white_a(0.08)).border_color(white_a(0.3))).on_mouse_down(
                            gpui::MouseButton::Left,
                            move |e, w, cx| {
                                cx.stop_propagation();
                                let at = spot.borrow().get("mp-role-add").map_or(e.position, |b| b.bottom_left() + point(px(0.), px(4.)));
                                on(Act::AddRole(at), w, cx)
                            },
                        )
                    })
                    .child(svg().path("icons/plus.svg").size(px(12.)).text_color(white_a(0.6)))
                    .child(crate::kit::anchor(anchors, "mp-role-add".into())),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(5.))
            .child(
                crate::kit::spaced(crate::t::member_roles().to_uppercase(), 0.63)
                    .mt(px(4.))
                    .text_size(px(10.5))
                    .line_height(px(24.))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(white_a(0.45)),
            )
            .child(list)
    });
    let body = div()
        .pt(px(38.))
        .px(px(12.))
        .pb(px(12.))
        .flex()
        .flex_col()
        .gap(px(5.))
        .child(
            div()
                .flex()
                .items_center()
                .text_size(px(16.))
                .line_height(px(19.2))
                .font_weight(if loading { gpui::FontWeight::MEDIUM } else { gpui::FontWeight::BOLD })
                .text_color(if loading { white_a(0.4) } else { c(0xffffff) })
                .child({
                    let mut look = crate::inline::Look::new(INTER, 16., 19.2, if loading { white_a(0.4) } else { c(0xffffff) });
                    look.weight = if loading { gpui::FontWeight::MEDIUM } else { gpui::FontWeight::BOLD };
                    let line = crate::inline::emoji_line(&name, look, 18., 3.);
                    // A stand-in for a name is nothing to copy.
                    if named { line.selectable_alone(5, npub) } else { line }
                })
                .when(bot, |d| {
                    d.child(svg().path("icons/bot.svg").ml(px(5.)).size(px(14.)).text_color(c(ACCENT)))
                }),
        )
        .children(aka.map(|a| {
            let look = crate::inline::Look::new(crate::markdown::MONO, 11., 24., white_a(0.45));
            div().mt(px(-10.)).child(crate::inline::emoji_line(&a, look, 13., 2.).selectable_alone(6, npub))
        }))
        .child(if veiled {
            sub(fingerprint).mt(px(-10.)).into_any_element()
        } else {
            let ticked = m.copied.is_some_and(|t| t.elapsed().as_millis() < COPIED_MS);
            // The whole line copies, not only the icon: a finger needs the room.
            sub(fingerprint)
                .id("mini-profile-npub")
                .role(gpui::Role::Button)
                .aria_label(crate::t::profile_copy_npub())
                .mt(px(-10.))
                .mx(px(-6.))
                .px(px(6.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.05)))
                .active(|d| d.bg(white_a(0.09)))
                .on_click(click(on, Act::CopyNpub(m.npub.clone())))
                .child(
                    svg()
                        .path(if ticked { "icons/check.svg" } else { "icons/copy.svg" })
                        .size(px(13.))
                        .flex_shrink_0()
                        .text_color(c(if ticked { PRIMARY } else { 0x808080 })),
                )
                .into_any_element()
        })
        // What they're doing now comes before who they are.
        .children(live)
        .when(!about.is_empty(), |d| {
            d.child(
                div()
                    .px(px(2.))
                    .py(px(3.))
                    .text_center()
                    .text_size(px(12.5))
                    .line_height(px(17.5))
                    .text_color(white_a(0.78))
                    .w_full()
                    .flex()
                    .justify_center()
                    .child({
                        let on = on.clone();
                        let tr = crate::translation::offered(tr, crate::translation::Field::Bio, &m.npub, &about, store.my_npub == m.npub);
                        crate::profile::bio(store, None, &m.npub, &about, tr, crate::inline::Look::new(INTER, 12.5, 17.5, white_a(0.78)))
                            .clamp(4)
                            .centre()
                            .selectable_alone(1, &m.npub)
                            .id("mini-profile-about")
                            .on_click(Rc::new(move |t, w, cx| match t {
                                crate::inline::Target::Mention(npub) => on(Act::View(npub.to_string()), w, cx),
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
                    }),
            )
        })
        .children(roles)
        .child(
            div()
                .mt(px(4.))
                .flex()
                .gap(px(6.))
                .child(action("mp-message", crate::t::member_send_message(), true, Act::Message(m.npub.clone())))
                .child(action("mp-view", crate::t::member_view_profile(), false, Act::View(m.npub.clone()))),
        );
    let card = div()
        .id("mini-profile")
        .relative()
        .w(px(WIDTH))
        .max_h(window.height - px(32.))
        .flex()
        .flex_col()
        .rounded(px(12.))
        .bg(c(0x1a1a1a))
        .border_1()
        .border_color(white_a(0.08))
        .overflow_hidden()
        // A wide soft shadow costs a phone's GPU most of a frame, and the dim behind hides it.
        .when(!cfg!(target_os = "android"), |d| {
            d.shadow(vec![gpui::BoxShadow { color: ca(0, 0, 0, 0.55), offset: point(px(0.), px(10.)), blur_radius: px(36.), spread_radius: px(0.), inset: false }])
        })
        .occlude()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(banner)
        .child(body)
        .child(avatar)
        .children(presence_dot)
        .children(status.map(crate::kit::lit));
    let close = on.clone();
    let placed = match m.at {
        Some(at) => gpui::anchored()
            .position(place(at, window))
            .snap_to_window_with_margin(px(MARGIN))
            .child(card)
            .into_any_element(),
        None => div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(card.w(px(340f32.min(f32::from(window.width) - 32.))))
            .into_any_element(),
    };
    // `popupFadeIn`, the backdrop and the card together.
    let fade = gpui::Animation::new(std::time::Duration::from_millis(180)).with_easing(crate::kit::bezier(0., 0., 0.58, 1.));
    gpui::deferred(
        div()
            .absolute()
            .inset_0()
            .bg(ca(0, 0, 0, 0.55))
            .occlude()
            .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| close(Act::Close, w, cx))
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .child(placed)
            .with_animation(SharedString::from(format!("mp-in-{}", m.npub)), fade, |d, t| d.opacity(t)),
    )
    .with_priority(12)
    .into_any_element()
}

/// What they're doing, when they're doing something: a game's lines, a track with its
/// progress, a call, and a Join. Their status itself is on the avatar's dot.
fn presence_card(store: &Store, npub: &str, v: &vector_core::presence::View, on: &OnAct) -> Option<gpui::Div> {
    let open: crate::presence::OpenStore = {
        let on = on.clone();
        std::rc::Rc::new(move |id, w, cx| on(Act::OpenStore(id), w, cx))
    };
    // "Playing …" above, then the Rich Presence card with everything else, Join included.
    let row = crate::presence::activity_row(store, v, "mp-activity", 13., Some(open));
    if row.is_none() && !crate::presence::calling(v) {
        return None;
    }
    let steam = crate::presence::steam_game(v);
    let join = crate::presence::joinable(npub, v)
        .map(|full| {
            let button = crate::presence::join_button("mp-join", full).w_full();
            if full { button } else { button.on_click(click(on, Act::Join(npub.to_string()))) }.into_any_element()
        })
        .or_else(|| {
            let link = crate::presence::steam_join_link(steam.as_ref()?)?;
            Some(crate::presence::join_on_steam_button("mp-join-steam").w_full().on_click(click(on, Act::Steam(link))).into_any_element())
        })
        .or_else(|| {
            let (community, channel) = crate::presence::voice_join(store, v).filter(|_| crate::presence::calling(v))?;
            Some(crate::presence::join_button("mp-join-voice", false).w_full().on_click(click(on, Act::JoinVoice(community, channel))).into_any_element())
        });
    let view_game = crate::presence::store_game(store, v)
        .map(|g| crate::presence::view_game_button("mp-view-game").w_full().on_click(click(on, Act::OpenStore(g.id))).into_any_element())
        .or_else(|| {
            let (msg, chat) = crate::presence::held_game_at(npub, v)?;
            Some(crate::presence::view_game_button("mp-view-held").w_full().on_click(click(on, Act::ShowMessage(msg, chat))).into_any_element())
        })
        .or_else(|| {
            let link = crate::presence::steam_store_link(steam.as_ref()?.app);
            Some(crate::presence::view_on_steam_button("mp-view-steam").w_full().on_click(click(on, Act::Steam(link))).into_any_element())
        })
        .or_else(|| {
            if let Some((msg, chat)) = crate::presence::track_file(v).and_then(|f| crate::presence::track_at(&f)) {
                return Some(crate::presence::show_track_button("mp-show-track").w_full().on_click(click(on, Act::ShowMessage(msg, chat))).into_any_element());
            }
            crate::presence::play_link(v).map(|(link, service)| crate::presence::play_on_button("mp-play-on", service).w_full().on_click(click(on, Act::Link(link))).into_any_element())
        });
    let mut col = div().w_full().flex().flex_col().items_start().gap(px(6.)).text_color(white_a(0.92)).children(row.map(|r| r.w_full()));
    col = col.children(crate::presence::rich_card(store, v, WIDTH - 2. - 24., 0x222222, join, view_game));
    Some(col)
}

fn sub(text: String) -> gpui::Div {
    div()
        .text_size(px(11.))
        .line_height(px(24.))
        .font_family(crate::markdown::MONO)
        .text_color(white_a(0.45))
        .child(text)
}

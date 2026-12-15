//! The widescreen Main Menu (`shell/StartMenu.svelte`): search, the app's own places down the
//! left, the pins on the right, and you with your audio switches along the bottom. It grows
//! out of your row in the rail.

use crate::kit::Tipped as _;
use crate::lang::LangFonts as _;
use std::cell::Cell;
use std::rc::Rc;

use gpui::AnimationExt;
use gpui::prelude::*;
use gpui::{AnyElement, App, Entity, FontWeight, SharedString, Window, div, px, svg};
use crate::pic::img;
use vector_core::rail_layout::{RailAnchor, RailDrag, RailDrop, RailLayout, RailNode};

use crate::composer::TextInput;
use crate::data::Store;
use crate::t;
use crate::theme::*;

pub struct StartMenu {
    pub layout: RailLayout,
    pub list: bool,
    pub search: Entity<TextInput>,
    /// The folder open in the pins' place.
    pub folder: Option<String>,
    pub mic: vector_core::calls::settings::MicState,
    /// How many accounts this device holds: Accounts lists several, or adds to the only one.
    pub count: usize,
    /// Read once Accounts opens, placeholders standing in meanwhile; opening the menu touches no
    /// account's database.
    pub accounts: Vec<crate::switcher::Row>,
    pub at_cap: bool,
    pub opened: web_time::Instant,
    /// Add Pin: the search finds what to pin instead of what to open.
    pub adding: bool,
    /// Accounts: this device's accounts take the pins' place.
    pub picking: bool,
    pub selected: usize,
    /// The results pane, scrolled to keep a stepped selection in view.
    pub scroll: gpui::ScrollHandle,
    /// A keyboard step moved the selection: bring it into view once laid out.
    pub reveal: Rc<Cell<bool>>,
}

impl StartMenu {
    pub fn pinned(&self, key: &str) -> bool {
        layout_pins(&self.layout, key)
    }
}

pub fn layout_pins(layout: &RailLayout, key: &str) -> bool {
    layout.nodes.iter().any(|n| match n {
        RailNode::Item { key: k } => k == key,
        RailNode::Folder { keys, .. } => keys.iter().any(|k| k == key),
    })
}

/// Every App Store listing: `(id, name, installed)`.
fn market_apps(store: &Store) -> Vec<(String, String, bool)> {
    if store.fixture_market.is_empty() {
        crate::backend::market::ids()
    } else {
        store.fixture_market.iter().map(|a| (a.id.clone(), a.name.clone(), a.installed || a.local_path.is_some())).collect()
    }
}

pub enum Act {
    Close,
    Nav(&'static str),
    Open(String),
    Folder(Option<String>),
    View(bool),
    AddPin,
    Back,
    /// A search result, by its row.
    Pick(usize),
    Hover(usize),
    /// Arrow keys through the results.
    Step(i32),
    Pin(String),
    Switch(String),
    AddAccount,
    Mute,
    Deafen,
    /// `output` or `input`, at the chevron.
    Devices(&'static str, gpui::Point<gpui::Pixels>),
    /// A pin or folder let go somewhere in the pins.
    Drop(RailDrag, RailDrop),
    /// A pin's or folder's own menu; the key, or the folder id.
    Menu(gpui::Point<gpui::Pixels>, Option<String>, Option<String>),
    /// The App Store, searching for what the menu found nothing for.
    SearchNexus(String),
}

/// What a drag carries: the pin or folder, and the tile its ghost replays.
#[derive(Clone)]
pub struct PinDrag {
    source: RailDrag,
    look: Look,
}

/// Everything `tile` needs to draw a pin again.
#[derive(Clone)]
struct Look {
    label: String,
    sub: Option<String>,
    glyph: Glyph,
    size: f32,
    plate: bool,
    missing: bool,
    list: bool,
}

/// The lifted tile riding the pointer: the tile itself, as it sits in the menu.
struct Ghost(Look);

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let l = &self.0;
        let t = tile(
            "stm-ghost".into(),
            l.label.clone(),
            false,
            l.sub.as_deref(),
            glyph(&l.glyph, l.size),
            l.plate,
            l.missing,
            l.list,
            None,
            |_, _, _| {},
        );
        div()
            .w(px(if l.list { 280. } else { 100. }))
            .when(l.list, |d| d.bg(c(0x2a2a2a)).rounded(px(10.)))
            .opacity(0.92)
            .lang_fonts()
            .child(t)
    }
}

thread_local! {
    /// The zone a pin drag is over, by tile and side, while the drag lasts.
    static DROP_AT: std::cell::RefCell<Option<(SharedString, &'static str)>> = const { std::cell::RefCell::new(None) };
}

fn drop_at(tile: &str) -> Option<&'static str> {
    DROP_AT.with_borrow(|d| d.as_ref().filter(|(t, _)| t == tile).map(|(_, z)| *z))
}

/// Where a tile takes a drop: its middle files into it, either side places beside it.
struct Zones {
    before: RailDrop,
    into: Option<RailDrop>,
    after: RailDrop,
}

/// Right-click opens the tile's own menu; a drag lifts it; drops land on its zones.
fn arrangeable(
    id: SharedString,
    el: AnyElement,
    drag: PinDrag,
    zones: Zones,
    menu: (Option<String>, Option<String>),
    list: bool,
    on: &OnAct,
) -> AnyElement {
    let (key, folder) = menu;
    let menu_on = on.clone();
    let source = drag.source.clone();
    let mut wrap = div()
        .id(id.clone())
        .relative()
        // A grid cell's width, so a long title ellipsizes inside it.
        .when(!list, |d| d.w_full().min_w_0())
        .on_mouse_down(gpui::MouseButton::Right, move |e, w, cx| {
            cx.stop_propagation();
            menu_on(Act::Menu(e.position, key.clone(), folder.clone()), w, cx);
        })
        .on_drag(drag, |d: &PinDrag, _, _, cx| {
            cx.new(|_| Ghost(d.look.clone()))
        })
        .child(el);
    for (name, drop, into) in [
        ("before", Some(zones.before), false),
        ("into", zones.into, true),
        ("after", Some(zones.after), false),
    ] {
        let Some(drop) = drop else { continue };
        let on = on.clone();
        let src = source.clone();
        let mut z = div()
            .id(SharedString::from(format!("{id}-{name}")))
            .absolute();
        z = match (list, name) {
            (false, "before") => z.top_0().h(px(80.)).left(px(-7.)).w(px(18.)),
            (false, "after") => z.top_0().h(px(80.)).right(px(-7.)).w(px(18.)),
            (false, _) => z.top_0().h(px(80.)).left(px(11.)).right(px(11.)),
            (true, "before") => z.left_0().right_0().top_0().h(gpui::relative(0.3)),
            (true, "after") => z.left_0().right_0().bottom_0().h(gpui::relative(0.3)),
            (true, _) => z
                .left_0()
                .right_0()
                .top(gpui::relative(0.3))
                .bottom(gpui::relative(0.3)),
        };
        let z = if list {
            z.drag_over::<PinDrag>(move |d, _, _, _| {
                if into {
                    d.rounded(px(12.)).border_2().border_color(c(PRIMARY))
                } else {
                    d.border_color(c(PRIMARY)).border_t_2()
                }
            })
        } else {
            let (tile, src) = (id.clone(), source.clone());
            z.on_drag_move::<PinDrag>(move |e, w, cx| {
                let d = e.drag(cx);
                let takes = d.source != src && !(into && matches!(d.source, RailDrag::Folder { .. }));
                let inside = takes && e.bounds.contains(&e.event.position);
                let changed = DROP_AT.with_borrow_mut(|at| {
                    let here = at.as_ref().is_some_and(|(t, z)| *t == tile && *z == name);
                    if inside && !here {
                        *at = Some((tile.clone(), name));
                    } else if !inside && here {
                        *at = None;
                    } else {
                        return false;
                    }
                    true
                });
                if changed {
                    w.refresh();
                }
            })
        };
        let z = z
            .on_drop(move |d: &PinDrag, w, cx| {
                // A tile dropped on itself stays put, and a folder never files into another.
                if d.source != src && !(into && matches!(d.source, RailDrag::Folder { .. })) {
                    on(Act::Drop(d.source.clone(), drop.clone()), w, cx);
                }
            });
        wrap = wrap.child(z);
    }
    // `stm-mark-in`: the drop line beside the tile grows in from 40% of its height.
    if let Some(side @ ("before" | "after")) = drop_at(&id).filter(|_| !list) {
        let mark = div()
            .absolute()
            .when(side == "before", |d| d.left(px(-9.)))
            .when(side == "after", |d| d.right(px(-9.)))
            .w(px(3.))
            .rounded(px(2.))
            .bg(c(PRIMARY))
            .shadow(vec![gpui::BoxShadow {
                color: c(PRIMARY),
                offset: gpui::point(px(0.), px(0.)),
                blur_radius: px(8.),
                spread_radius: px(0.),
                inset: false,
            }])
            .with_animation(
                SharedString::from(format!("{id}-mark-{side}")),
                gpui::Animation::new(std::time::Duration::from_millis(140)).with_easing(crate::kit::bezier(0., 0., 0.58, 1.)),
                |d, t| {
                    let inset = 40. * 0.6 * (1. - t);
                    d.top(px(6. + inset)).bottom(px(26. + inset)).opacity(t)
                },
            );
        wrap = wrap.child(mark);
    }
    wrap.into_any_element()
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

fn click(
    on: &OnAct,
    act: impl Fn() -> Act + 'static,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| on(act(), w, cx)
}

#[derive(Clone)]
enum Glyph {
    /// A folder's first pins, small, in a wrapped grid; true in a list row.
    Folder(Vec<Glyph>, bool),
    Picture(std::path::PathBuf, bool),
    Initial(String, bool),
    Icon(SharedString),
}

struct Resolved {
    label: String,
    sub: String,
    glyph: Glyph,
    missing: bool,
}

fn initial(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "?".into())
}

/// What a pin shows, from what this device holds; a key it can't resolve keeps its place.
fn resolve(key: &str, store: &Store) -> Resolved {
    let icon = |name: &str| Glyph::Icon(SharedString::from(format!("icons/{name}.svg")));
    let r = |label: String, sub: &str, glyph: Glyph, missing: bool| Resolved {
        label,
        sub: sub.into(),
        glyph,
        missing,
    };
    let parts: Vec<&str> = key.split('/').collect();
    match parts.as_slice() {
        ["dm", npub] => {
            let label = store.name(npub);
            let glyph = match store.avatar_path(npub) {
                Some(p) => Glyph::Picture(p, true),
                None => Glyph::Initial(initial(&label), true),
            };
            r(label, &t::start_kind_dm(), glyph, false)
        }
        ["settings", rest @ ..] => {
            let cats = crate::settings::categories(&crate::settings::Offers {
                voice: false,
                routing: true,
                updates: true,
            });
            let Some(cat) = rest
                .first()
                .and_then(|id| cats.iter().find(|c| c.id == *id))
            else {
                return r(t::start_settings().to_string(), &t::start_kind_settings(), icon("settings"), false);
            };
            match rest
                .get(1)
                .and_then(|id| cat.anchors.iter().find(|a| a.id == *id))
            {
                Some(a) => r(
                    (a.label)().to_string(),
                    &t::start_kind_settings_page(&(cat.label)()),
                    icon(cat.icon),
                    false,
                ),
                None => r((cat.label)().to_string(), &t::start_kind_settings(), icon(cat.icon), false),
            }
        }
        ["requests"] => r(t::start_requests().to_string(), &t::start_kind_messages(), icon("mail"), false),
        ["nexus"] => r(t::start_app_store().to_string(), &t::start_kind_miniapps(), icon("nexus"), false),
        ["app", id] => {
            let app = match store.fixture_market.iter().find(|a| a.id == *id) {
                Some(a) => Some(a.clone()),
                None => crate::backend::market::find(id),
            };
            match app {
                Some(a) => {
                    let glyph = match a.icon_cached.as_ref().map(std::path::PathBuf::from) {
                        Some(p) if p.is_relative() => Glyph::Picture(store.media_root.join(p), false),
                        Some(p) => Glyph::Picture(p, false),
                        None => Glyph::Initial(initial(&a.name), false),
                    };
                    r(a.name, &t::start_kind_miniapp(), glyph, false)
                }
                None => r(id.to_string(), &t::start_kind_miniapp(), icon("grid-fill"), true),
            }
        }
        ["c", id, rest @ ..] => {
            let Some(com) = store.community(id) else {
                return r(
                    t::start_unknown_community().to_string(),
                    &t::start_kind_not_member(),
                    icon("users-multi"),
                    true,
                );
            };
            if let Some(ch) = rest.first() {
                return match com.channel(ch) {
                    Some(c) => r(format!("#{}", c.name), &com.name, icon("channel-hash"), false),
                    None => r(t::start_unknown_channel().to_string(), &com.name, icon("channel-hash"), true),
                };
            }
            let glyph = match store.icon(id) {
                Some(p) => Glyph::Picture(p, false),
                None => Glyph::Initial(initial(&com.name), false),
            };
            r(com.name.clone(), &t::start_kind_community(), glyph, false)
        }
        _ => r(key.into(), "", icon("share"), true),
    }
}

pub struct Hit {
    pub key: Option<String>,
    pub nav: Option<&'static str>,
    label: String,
    sub: String,
    glyph: Glyph,
}

const NAV: [(&str, fn() -> SharedString, &str); 5] = [
    ("profile", t::start_profile, "start-profile"),
    ("chat", t::start_chat, "chats-fill"),
    ("bookmarks", t::start_bookmarks, "bookmark-fill"),
    ("miniapps", t::start_miniapps, "grid-fill"),
    ("settings", t::start_settings, "start-settings"),
];

fn is_npub(s: &str) -> bool {
    s.len() == 63 && s.starts_with("npub1") && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Search: the left column's places and everything pinnable, best matches first. Empty while
/// adding, it suggests recent conversations, then places. A whole npub finds that person.
pub fn hits(sm: &StartMenu, store: &Store, query: &str) -> Vec<Hit> {
    let q = query.trim().to_lowercase();
    let q = q.strip_prefix("nostr:").unwrap_or(&q).to_string();
    let hit = |key: String| {
        let r = resolve(&key, store);
        Hit {
            key: Some(key),
            nav: None,
            label: r.label,
            sub: r.sub,
            glyph: r.glyph,
        }
    };
    if is_npub(&q) {
        let mut h = hit(format!("dm/{q}"));
        h.sub = if q == store.my_npub { t::start_kind_you() } else { t::start_kind_person() }.to_string();
        return vec![h];
    }
    let mut dms: Vec<(u64, String)> = store
        .chats
        .iter()
        .filter(|ch| ch.id.starts_with("npub1") && ch.id != store.my_npub && !store.is_request(ch))
        .filter(|ch| !store.profiles.get(&ch.id).is_some_and(|p| p.is_blocked))
        .map(|ch| (crate::data::last_activity(ch), format!("dm/{}", ch.id)))
        .chain(store.communities.iter().filter(|c| !c.dissolved).map(|c| {
            let recent = c
                .channels
                .iter()
                .filter_map(|ch| store.chat(&ch.channel_id))
                .map(crate::data::last_activity)
                .max()
                .unwrap_or(0);
            (recent, format!("c/{}", c.community_id))
        }))
        .collect();
    dms.sort_by(|a, b| b.0.cmp(&a.0));
    let mut places = Vec::new();
    for cat in crate::settings::categories(&crate::settings::Offers {
        voice: false,
        routing: true,
        updates: true,
    }) {
        places.push(format!("settings/{}", cat.id));
        for a in cat.anchors.iter().filter(|a| (a.label)() != (cat.label)()) {
            places.push(format!("settings/{}/{}", cat.id, a.id));
        }
    }
    places.push("nexus".into());
    places.push("requests".into());
    let apps = market_apps(store);
    let mut out: Vec<Hit> = if q.is_empty() {
        apps.iter()
            .filter(|a| a.2)
            .map(|a| format!("app/{}", a.0))
            .filter(|k| !sm.pinned(k))
            .chain(dms.into_iter().map(|(_, k)| k).filter(|k| !sm.pinned(k)).take(8))
            .chain(places.into_iter().filter(|k| !sm.pinned(k)))
            .map(hit)
            .collect()
    } else {
        let score = |l: &str| {
            let l = l.to_lowercase();
            if l.starts_with(&q) {
                2
            } else if l.contains(&q) {
                1
            } else {
                0
            }
        };
        let nav = NAV
            .iter()
            .filter(|_| !sm.adding)
            .map(|(id, label, icon)| Hit {
                key: None,
                nav: Some(id),
                label: label().to_string(),
                sub: t::start_kind_app().to_string(),
                glyph: Glyph::Icon(SharedString::from(format!("icons/{icon}.svg"))),
            });
        let mut scored: Vec<(u8, Hit)> = nav
            .chain(
                places
                    .into_iter()
                    .chain(dms.into_iter().map(|(_, k)| k))
                    .chain(store.communities.iter().filter(|c| !c.dissolved).flat_map(|c| {
                        c.channels
                            .iter()
                            .map(move |ch| format!("c/{}/{}", c.community_id, ch.channel_id))
                    }))
                    .chain(apps.iter().map(|a| format!("app/{}", a.0)))
                    .map(hit),
            )
            .map(|h| (score(&h.label) * 2 + u8::from(score(&h.sub) > 0), h))
            .filter(|(s, _)| *s > 0)
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored.into_iter().map(|(_, h)| h).collect()
    };
    let mut seen = std::collections::HashSet::new();
    out.retain(|h| {
        seen.insert(
            h.key
                .clone()
                .unwrap_or_else(|| format!("nav:{}", h.nav.unwrap_or(""))),
        )
    });
    out.truncate(40);
    out
}

fn results(sm: &StartMenu, store: &Store, query: &str, on: &OnAct) -> AnyElement {
    let hits = hits(sm, store, query);
    let mut col = div().flex().flex_col();
    if sm.adding || !hits.is_empty() {
        col = col.child(
            div()
                .h(px(32.))
                .flex()
                .items_center()
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(c(0x8a8a8a))
                .when(sm.adding, |d| d.child(back(on)))
                .child(crate::kit::spaced(
                    if sm.adding { t::start_add_pins() } else { t::start_results() }.to_uppercase(),
                    11. * 0.09,
                )),
        );
    }
    if hits.is_empty() {
        let q = query.trim();
        // The query ellipsises in one line beside the words.
        let shown = match q.char_indices().nth(40) {
            Some((i, _)) => format!("{}…", &q[..i]),
            None => q.to_string(),
        };
        let shown = crate::kit::escape(&shown);
        let title = if sm.adding { t::start_nothing_to_pin(&shown) } else { t::start_no_results(&shown) };
        let (said, _) = crate::kit::untag(&title);
        let bright = gpui::HighlightStyle { color: Some(c(0xffffff).into()), ..Default::default() };
        let search = (!sm.adding && !q.is_empty()).then(|| q.to_string());
        return col
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .text_center()
                    .gap(px(6.))
                    .pt(px(56.))
                    .px(px(20.))
                    .pb(px(24.))
                    .child(
                        div()
                            .size(px(64.))
                            .mb(px(10.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .border_1()
                            .border_color(c(0x2c2c2c))
                            .child(
                                svg()
                                    .path("icons/search.svg")
                                    .size(px(26.))
                                    .text_color(white_a(0.5)),
                            ),
                    )
                    .child(
                        div()
                            .max_w_full()
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c(0xe6e6e6))
                            .child(crate::kit::rich_with(&title, bright))
                            .spoken(said),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(c(0x7a7a7a))
                            .child(if sm.adding { t::start_nothing_to_pin_hint() } else { t::start_no_results_hint() }),
                    )
                    .children(search.map(|query| {
                        div()
                            .id("stm-none-action")
                            .mt(px(16.))
                            .py(px(9.))
                            .px(px(16.))
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .rounded(px(20.))
                            .border_1()
                            .border_color(c(0x2c2c2c))
                            .bg(c(0x222222))
                            .text_size(px(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(c(0xe6e6e6))
                            .cursor_pointer()
                            .hover(|d| d.bg(c(0x2a2a2a)).border_color(c(0x3a3a3a)))
                            .on_click(click(on, move || Act::SearchNexus(query.clone())))
                            .child(svg().path("icons/nexus.svg").size(px(16.)).text_color(c(PRIMARY)))
                            .child(t::start_no_results_action())
                    })),
            )
            .into_any_element();
    }
    let mut list = div().mt(px(10.)).flex().flex_col().gap(px(2.));
    for (ix, h) in hits.into_iter().enumerate() {
        let selected = ix == sm.selected;
        let pinned = h.key.as_deref().is_some_and(|k| sm.pinned(k));
        let group = SharedString::from(format!("stm-r-{ix}"));
        let mut row = div()
            .id(group.clone())
            .group(group.clone())
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(10.))
            .py(px(5.))
            .rounded(px(10.))
            .cursor_pointer()
            .when(selected, |d| d.bg(c(0x2a2a2a)))
            .on_hover({
                let on = on.clone();
                move |hovered, w, cx| {
                    if *hovered {
                        on(Act::Hover(ix), w, cx);
                    }
                }
            })
            .on_click(click(on, move || Act::Pick(ix)))
            .child(
                div()
                    .size(px(28.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(glyph(&h.glyph, 28.)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .line_height(px(17.))
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .child(h.label),
                    )
                    .when(!h.sub.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(px(12.))
                                .line_height(px(14.))
                                .text_color(white_a(0.45))
                                .child(h.sub),
                        )
                    }),
            );
        // A pasted npub opens the profile; this messages it instead.
        if let Some(npub) = h
            .key
            .as_deref()
            .and_then(|k| k.strip_prefix("dm/"))
            .filter(|_| !sm.adding && is_npub(query.trim()))
            .map(String::from)
        {
            row = row.child(
                div()
                    .id(SharedString::from(format!("stm-msg-{ix}")))
                    .tip(t::start_message())
                    .p(px(6.))
                    .rounded(px(8.))
                    .opacity(if selected { 1. } else { 0.35 })
                    .group_hover(group.clone(), |d| d.opacity(1.))
                    .hover(|d| d.bg(white_a(0.08)))
                    .on_click(click(on, move || Act::Open(format!("dm/{npub}"))))
                    .child(
                        svg()
                            .path("icons/message.svg")
                            .size(px(16.))
                            .text_color(c(0xffffff)),
                    ),
            );
        }
        if let Some(key) = h.key.clone() {
            row = row.child(
                div()
                    .id(SharedString::from(format!("stm-pin-{ix}")))
                    .tip(if pinned { crate::t::main_menu_unpin() } else { crate::t::main_menu_pin() })
                    .p(px(6.))
                    .rounded(px(8.))
                    .opacity(if selected || pinned { 1. } else { 0.35 })
                    .group_hover(group.clone(), |d| d.opacity(1.))
                    .hover(|d| d.bg(white_a(0.08)))
                    .on_click({
                        let on = on.clone();
                        move |_, w, cx| {
                            cx.stop_propagation();
                            on(Act::Pin(key.clone()), w, cx);
                        }
                    })
                    .child(
                        svg()
                            .path("icons/pin.svg")
                            .size(px(16.))
                            .text_color(c(if pinned { PRIMARY } else { 0xffffff })),
                    ),
            );
        }
        if selected {
            let (scroll, reveal) = (sm.scroll.clone(), sm.reveal.clone());
            row = row.relative().child(
                gpui::canvas(
                    move |b, w, _| {
                        if reveal.replace(false) {
                            let view = scroll.bounds();
                            let mut off = scroll.offset();
                            if b.top() < view.top() {
                                off.y += view.top() - b.top();
                            } else if b.bottom() > view.bottom() {
                                off.y -= b.bottom() - view.bottom();
                            } else {
                                return;
                            }
                            scroll.set_offset(off);
                            w.refresh();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            );
        }
        list = list.child(row);
    }
    col.child(list).into_any_element()
}

fn back(on: &OnAct) -> impl IntoElement {
    div()
        .id("stm-back")
        .mr(px(6.))
        .aria_label(t::start_back())
        .cursor_pointer()
        .on_click(click(on, || Act::Back))
        .child(
            svg()
                .path("icons/chevron-left.svg")
                .size(px(14.))
                .text_color(c(0x8a8a8a)),
        )
}

fn glyph(g: &Glyph, size: f32) -> AnyElement {
    match g {
        Glyph::Folder(minis, list) => div()
            .w(px(if *list { 28. } else { 50. }))
            .flex()
            .flex_wrap()
            .gap(px(if *list { 4. } else { 6. }))
            .justify_center()
            .children(minis.iter().map(|m| glyph(m, if *list { 12. } else { 22. })))
            .into_any_element(),
        Glyph::Picture(p, round) => img(p.clone()).object_fit(gpui::ObjectFit::Cover)
            .size(px(size))
            .flex_shrink_0()
            .when(*round, |d| d.rounded_full())
            .when(!*round, |d| d.rounded(px(10.)))
            .into_any_element(),
        Glyph::Initial(ch, round) => div()
            .size(px(size))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(c(0x333333))
            .when(*round, |d| d.rounded_full())
            .when(!*round, |d| d.rounded(px(10.)))
            .text_size(px(if size > 40. { 27. } else { 12. }))
            .font_weight(FontWeight::BOLD)
            .text_color(c(0xdddddd))
            .child(ch.clone())
            .into_any_element(),
        // The App Store's mark wears its own colours.
        Glyph::Icon(path) if path.as_ref() == "icons/nexus.svg" => img(path.clone())
            .size(px(if size >= 40. { 34. } else { size * 0.7 }))
            .into_any_element(),
        Glyph::Icon(path) => svg()
            .path(path.clone())
            .size(px(if size >= 40. { 34. } else { size * 0.7 }))
            .text_color(c(0xdddddd))
            .into_any_element(),
    }
}

/// A grid tile is named beneath; a list row reads like a search result.
fn tile(
    id: SharedString,
    label: String,
    titled: bool,
    sub: Option<&str>,
    g: AnyElement,
    plate: bool,
    missing: bool,
    list: bool,
    drop: Option<&'static str>,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let tip = titled.then(|| label.clone());
    if list {
        let mut text = div().flex().flex_col().min_w_0().child(
            div()
                .text_size(px(13.))
                .line_height(px(18.))
                .text_color(c(0xffffff))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(label),
        );
        if let Some(sub) = sub {
            text = text.child(
                div()
                    .text_size(px(12.))
                    .line_height(px(16.))
                    .text_color(white_a(0.45))
                    .child(sub.to_string()),
            );
        }
        return div()
            .id(id)
            .when_some(tip, |d, t| d.tip(t))
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(10.))
            .py(px(5.))
            .rounded(px(10.))
            .hover(|d| d.bg(c(0x2a2a2a)))
            .cursor_pointer()
            .on_click(on_click)
            .child(
                div()
                    .size(px(28.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .when(missing, |d| d.opacity(0.5))
                    .child(g),
            )
            .child(text)
            .into_any_element();
    }
    let group = SharedString::from(format!("{id}-g"));
    // The box beside a drop line leans away from it; the one a drop files into lifts.
    let lean = crate::kit::ease(
        format!("{id}-lean").into(),
        match drop {
            Some("before") => 6.,
            Some("after") => -6.,
            _ => 0.,
        },
        0.16,
        crate::kit::css_ease(),
    );
    let into = crate::kit::ease(format!("{id}-into").into(), (drop == Some("into")) as u8 as f32, 0.16, crate::kit::css_ease());
    let boxed = div()
        .size(px(80.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(12.))
        .when(plate, |d| {
            d.border(px(1.5))
                .border_color(crate::kit::mix(c(0x3a3a3a), c(PRIMARY), into))
                .bg(crate::kit::mix(c(0x222222), c(0x226633), into))
                .group_hover(group.clone(), |d| d.border_color(c(PRIMARY)))
        })
        .when(!plate, |d| d.p(px(7.5)).when(into > 0., |d| d.bg(c(0x226633).opacity(into))))
        .when(missing, |d| d.opacity(0.5))
        .child(g);
    div()
        .id(id)
        .when_some(tip, |d, t| d.tip(t))
        .group(group.clone())
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.))
        .cursor_pointer()
        .on_click(on_click)
        .child(div().relative().left(px(lean)).child(gpui::zoom(boxed).scale(1. + 0.08 * into)))
        .child(
            div()
                .max_w_full()
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(13.))
                .line_height(px(24.))
                .text_color(white_a(0.6))
                .group_hover(group, |d| d.text_color(c(0xffffff)))
                .child(label),
        )
        .into_any_element()
}

/// An account's tile while the accounts are read.
fn tile_skeleton(list: bool) -> AnyElement {
    use crate::kit::skeleton;
    if list {
        return div()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(10.))
            .py(px(5.))
            .child(skeleton(14.).size(px(28.)).flex_shrink_0())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(div().h(px(18.)).flex().items_center().child(skeleton(4.).w(px(110.)).h(px(11.))))
                    .child(div().h(px(16.)).flex().items_center().child(skeleton(4.).w(px(130.)).h(px(10.)))),
            )
            .into_any_element();
    }
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.))
        .child(div().size(px(80.)).flex().items_center().justify_center().child(skeleton(32.5).size(px(65.))))
        .child(div().h(px(24.)).flex().items_center().child(skeleton(4.).w(px(60.)).h(px(11.))))
        .into_any_element()
}

fn nav_item(
    id: &'static str,
    label: SharedString,
    icon: &'static str,
    dot: bool,
    on: &OnAct,
) -> impl IntoElement {
    div()
        .id(id)
        .relative()
        .w(px(200.))
        .h(px(42.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(12.))
        .rounded(px(10.))
        .hover(|d| d.bg(c(0x2a2a2a)))
        .cursor_pointer()
        .text_size(px(15.))
        .line_height(px(24.))
        .text_color(c(0xe6e6e6))
        .on_click(click(on, move || Act::Nav(id)))
        .child(
            svg()
                .path(icon)
                .size(px(24.))
                .flex_shrink_0()
                .text_color(c(0x9a9a9a)),
        )
        .child(label)
        .when(dot, |d| {
            d.child(
                div()
                    .absolute()
                    .left(px(30.))
                    .top(px(8.))
                    .size(px(8.))
                    .rounded_full()
                    .bg(c(PRIMARY)),
            )
        })
}

fn audio(
    id: &'static str,
    kind: &'static str,
    icon: &'static str,
    off: bool,
    toggle: Act,
    on: &OnAct,
) -> impl IntoElement {
    let toggle = Rc::new(std::cell::RefCell::new(Some(toggle)));
    let on2 = on.clone();
    div()
        .flex()
        .items_center()
        .rounded(px(10.))
        .hover(|d| d.bg(c(0x1c1c1c)))
        .child(
            div()
                .id(id)
                .tip(match (kind, off) {
                    ("output", true) => t::start_undeafen(),
                    ("output", false) => t::start_deafen(),
                    (_, true) => t::start_unmute(),
                    (_, false) => t::start_mute(),
                })
                .p(px(7.))
                .rounded(px(10.))
                .cursor_pointer()
                .on_click(move |_, w, cx| {
                    // Each render builds a fresh act; one press takes it.
                    if let Some(act) = toggle.borrow_mut().take() {
                        on2(act, w, cx);
                    }
                })
                .child(svg().path(icon).size(px(26.)).text_color(c(if off {
                    crate::timeline::DANGER
                } else {
                    0x888888
                }))),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id}-more")))
                .tip(if kind == "output" { t::start_output_device() } else { t::start_input_device() })
                .px(px(4.))
                .py(px(7.))
                .rounded(px(10.))
                .cursor_pointer()
                .on_click({
                    let on = on.clone();
                    move |e, w, cx| on(Act::Devices(kind, e.position()), w, cx)
                })
                .child(
                    svg()
                        .path("icons/chevron-down.svg")
                        .size(px(14.))
                        .text_color(c(0x888888)),
                ),
        )
}

/// Before a node, or after it (before the next); inside an open folder, by its keys.
fn zones_for(nodes: &[RailNode], ix: usize, folder: Option<&str>, into: Option<RailDrop>) -> Zones {
    let at = |i: usize| -> RailDrop {
        match (folder, nodes.get(i)) {
            (Some(f), Some(RailNode::Item { key })) => RailDrop::IntoFolder {
                folder_id: f.into(),
                before_key: Some(key.clone()),
            },
            (Some(f), _) => RailDrop::IntoFolder {
                folder_id: f.into(),
                before_key: None,
            },
            (None, Some(RailNode::Item { key })) => RailDrop::Before {
                anchor: RailAnchor::Item { key: key.clone() },
            },
            (None, Some(RailNode::Folder { id, .. })) => RailDrop::Before {
                anchor: RailAnchor::Folder { id: id.clone() },
            },
            (None, None) => RailDrop::End,
        }
    };
    Zones {
        before: at(ix),
        into,
        after: at(ix + 1),
    }
}

/// Four to a row in the grid; one under another in the list.
fn arrange(tiles: Vec<AnyElement>, list: bool) -> AnyElement {
    if list {
        return div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(tiles)
            .into_any_element();
    }
    let mut rows = div().flex().flex_col().gap(px(16.));
    let mut tiles = tiles.into_iter().peekable();
    while tiles.peek().is_some() {
        let mut row = div().flex().gap(px(14.));
        for _ in 0..4 {
            row = row.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .justify_center()
                    .children(tiles.next()),
            );
        }
        rows = rows.child(row);
    }
    rows.into_any_element()
}

/// The menu's bottom-left corner is the rail row's, so its footer stands where the row stood.
pub fn render(sm: &StartMenu, store: &Store, window: &Window, on: &OnAct, cx: &App) -> AnyElement {
    if !cx.has_active_drag() {
        DROP_AT.with_borrow_mut(|d| *d = None);
    }
    let viewport = window.viewport_size();
    let height = (viewport.height - px(20.)).min(px(562.));
    let list = sm.list;
    let me = store.my_npub.clone();
    let unread = store
        .chats
        .iter()
        .any(|ch| store.listed(ch) && store.unread_count(ch) > 0);

    let search = div()
        .mx(px(28.))
        .mt(px(24.))
        .h(px(44.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(12.))
        .px(px(18.))
        .rounded(px(22.))
        .bg(c(0x0f0f0f))
        .child(
            svg()
                .path("icons/search.svg")
                .size(px(18.))
                .flex_shrink_0()
                .text_color(c(0xffffff)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_family(RUBIK)
                .child(sm.search.clone()),
        );

    let nav = div()
        .w(px(233.))
        .flex_shrink_0()
        .mt(px(6.))
        .mb(px(22.))
        .pt(px(6.))
        .pl(px(18.))
        .border_r_1()
        .border_color(c(0x333333))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(nav_item(
            "accounts",
            t::start_accounts(),
            if sm.count > 1 {
                "icons/users-multi-fill.svg"
            } else {
                "icons/add-user.svg"
            },
            false,
            on,
        ))
        .child(nav_item(
            "profile",
            t::start_profile(),
            "icons/start-profile.svg",
            false,
            on,
        ))
        .child(nav_item("chat", t::start_chat(), "icons/chats-fill.svg", unread, on))
        .child(nav_item(
            "bookmarks",
            t::start_bookmarks(),
            "icons/bookmark-fill.svg",
            false,
            on,
        ))
        .child(nav_item(
            "miniapps",
            t::start_miniapps(),
            "icons/grid-fill.svg",
            false,
            on,
        ))
        .child(nav_item(
            "settings",
            t::start_settings(),
            "icons/start-settings.svg",
            false,
            on,
        ));

    let folder = sm.folder.as_ref().and_then(|id| {
        sm.layout.nodes.iter().find_map(|n| match n {
            RailNode::Folder {
                id: fid,
                name,
                keys,
                ..
            } if fid == id => Some((name.clone(), keys.clone())),
            _ => None,
        })
    });
    let view_btn = |id: &'static str, icon: &'static str, on_: bool, want: bool| {
        div()
            .id(id)
            .tip(if want { t::start_view_list() } else { t::start_view_grid() })
            .p(px(4.))
            .cursor_pointer()
            .on_click(click(on, move || Act::View(want)))
            .child(svg().path(icon).size(px(16.)).text_color(c(if on_ {
                0xffffff
            } else {
                0x777777
            })))
    };
    let title = match &folder {
        Some((name, _)) => {
            if name.is_empty() {
                t::start_folder().to_string()
            } else {
                name.clone()
            }
        }
        None => t::start_pinned().to_string(),
    };
    let head = div()
        .h(px(32.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .text_size(px(11.))
        .line_height(px(24.))
        .font_weight(FontWeight::BOLD)
        .text_color(c(0x8a8a8a))
        .when(folder.is_some(), |d| {
            d.child(
                div()
                    .id("stm-back")
                    .aria_label(t::start_back())
                    .mr(px(6.))
                    .cursor_pointer()
                    .on_click(click(on, || Act::Folder(None)))
                    .child(
                        svg()
                            .path("icons/chevron-left.svg")
                            .size(px(14.))
                            .text_color(c(0x8a8a8a)),
                    ),
            )
        })
        .child(crate::kit::spaced(title.to_uppercase(), 11. * 0.09))
        .child(
            div()
                .ml_auto()
                .flex()
                .gap(px(2.))
                .child(view_btn("stm-grid", "icons/grid.svg", !list, false))
                .child(view_btn("stm-list", "icons/list.svg", list, true)),
        );

    let mut tiles: Vec<AnyElement> = Vec::new();
    let folder_id = sm.folder.clone().filter(|_| folder.is_some());
    let shown: Vec<RailNode> = match &folder {
        Some((_, keys)) => keys.iter().map(|k| RailNode::item(k.clone())).collect(),
        None => sm.layout.nodes.clone(),
    };
    for (ix, node) in shown.iter().enumerate() {
        match node {
            RailNode::Item { key } => {
                let r = resolve(key, store);
                let plate = matches!(r.glyph, Glyph::Icon(_));
                let k = key.clone();
                let size = if list {
                    28.
                } else if plate {
                    40.
                } else {
                    65.
                };
                let drag = PinDrag {
                    source: RailDrag::Item { key: key.clone() },
                    look: Look {
                        label: r.label.clone(),
                        sub: Some(r.sub.clone()).filter(|s| !s.is_empty()),
                        glyph: r.glyph.clone(),
                        size,
                        plate,
                        missing: r.missing,
                        list,
                    },
                };
                let t = tile(
                    SharedString::from(format!("stm-pin-{ix}")),
                    r.label,
                    true,
                    Some(r.sub.as_str()).filter(|s| !s.is_empty()),
                    glyph(&r.glyph, size),
                    plate,
                    r.missing,
                    list,
                    drop_at(&format!("stm-a-{ix}")),
                    click(on, move || Act::Open(k.clone())),
                );
                let into = if folder_id.is_none() {
                    Some(RailDrop::Combine {
                        with_key: key.clone(),
                    })
                } else {
                    None
                };
                let zones = zones_for(&shown, ix, folder_id.as_deref(), into);
                tiles.push(arrangeable(
                    SharedString::from(format!("stm-a-{ix}")),
                    t,
                    drag,
                    zones,
                    (Some(key.clone()), None),
                    list,
                    on,
                ));
            }
            RailNode::Folder { id, name, keys, .. } => {
                let folder_glyph = Glyph::Folder(
                    keys.iter().take(4).map(|k| resolve(k, store).glyph).collect(),
                    list,
                );
                let fid = id.clone();
                let label = if name.is_empty() {
                    t::start_folder().to_string()
                } else {
                    name.clone()
                };
                let drag = PinDrag {
                    source: RailDrag::Folder { id: id.clone() },
                    look: Look {
                        label: label.clone(),
                        sub: Some(t::start_folder().to_string()),
                        glyph: folder_glyph.clone(),
                        size: 0.,
                        plate: true,
                        missing: false,
                        list,
                    },
                };
                let t = tile(
                    SharedString::from(format!("stm-folder-{ix}")),
                    label,
                    false,
                    Some(&t::start_folder()),
                    glyph(&folder_glyph, 0.),
                    true,
                    false,
                    list,
                    drop_at(&format!("stm-a-{ix}")),
                    click(on, move || Act::Folder(Some(fid.clone()))),
                );
                let zones = zones_for(
                    &shown,
                    ix,
                    None,
                    Some(RailDrop::IntoFolder {
                        folder_id: id.clone(),
                        before_key: None,
                    }),
                );
                tiles.push(arrangeable(
                    SharedString::from(format!("stm-a-{ix}")),
                    t,
                    drag,
                    zones,
                    (None, Some(id.clone())),
                    list,
                    on,
                ));
            }
        }
    }
    if folder.is_none() {
        let add = svg()
            .path("icons/plus-circle.svg")
            .size(px(if list { 22. } else { 34. }))
            .text_color(c(0xbbbbbb))
            .into_any_element();
        tiles.push(tile(
            "stm-add".into(),
            t::start_add_pin().to_string(),
            false,
            None,
            add,
            true,
            false,
            list,
            None,
            click(on, || Act::AddPin),
        ));
    }
    let grid = arrange(tiles, list);
    let query = sm.search.read(cx).text().to_string();
    let body: AnyElement = if !query.trim().is_empty() || sm.adding {
        results(sm, store, &query, on)
    } else if sm.picking {
        let mut tiles: Vec<AnyElement> = sm
            .accounts
            .iter()
            .enumerate()
            .map(|(ix, a)| {
                let current = a.npub == me;
                let label = a.name.clone().unwrap_or_else(|| crate::t::account_unnamed().into());
                let g = match &a.avatar {
                    Some(p) => Glyph::Picture(p.clone(), true),
                    None => Glyph::Initial(initial(&label), true),
                };
                let npub = a.npub.clone();
                let sub = format!(
                    "{}…{}",
                    &a.npub[..12.min(a.npub.len())],
                    &a.npub[a.npub.len().saturating_sub(4)..]
                );
                let size = if list { 28. } else { 65. };
                // The account signed in wears the primary ring.
                let pic = div()
                    .rounded_full()
                    .when(current, |d| {
                        d.shadow(vec![gpui::BoxShadow {
                            color: c(PRIMARY),
                            offset: gpui::point(px(0.), px(0.)),
                            blur_radius: px(0.),
                            spread_radius: px(2.),
                            inset: false,
                        }])
                    })
                    .child(glyph(&g, size));
                tile(
                    SharedString::from(format!("stm-acct-{ix}")),
                    label,
                    true,
                    Some(&sub),
                    pic.into_any_element(),
                    false,
                    false,
                    list,
                    None,
                    click(on, move || {
                        if current {
                            Act::Back
                        } else {
                            Act::Switch(npub.clone())
                        }
                    }),
                )
            })
            .collect();
        if sm.accounts.is_empty() {
            tiles.extend((0..sm.count).map(|_| tile_skeleton(list)));
        }
        if !sm.at_cap {
            let add = svg()
                .path("icons/add-user.svg")
                .size(px(if list { 22. } else { 34. }))
                .text_color(c(0xbbbbbb))
                .into_any_element();
            tiles.push(tile(
                "stm-add-acct".into(),
                t::start_add_account().to_string(),
                false,
                None,
                add,
                true,
                false,
                list,
                None,
                click(on, || Act::AddAccount),
            ));
        }
        let head = div()
            .h(px(32.))
            .flex()
            .items_center()
            .text_size(px(11.))
            .font_weight(FontWeight::BOLD)
            .text_color(c(0x8a8a8a))
            .child(back(on))
            .child(crate::kit::spaced(crate::t::start_accounts().to_uppercase(), 11. * 0.09))
            .child(
                div()
                    .ml_auto()
                    .flex()
                    .gap(px(2.))
                    .child(view_btn("stm-grid", "icons/grid.svg", !list, false))
                    .child(view_btn("stm-list", "icons/list.svg", list, true)),
            );
        div()
            .flex()
            .flex_col()
            .child(head)
            .child(div().mt(px(10.)).child(arrange(tiles, list)))
            .into_any_element()
    } else {
        div()
            .flex()
            .flex_col()
            .child(head)
            .child(div().mt(px(10.)).child(grid))
            .into_any_element()
    };
    let pane = div()
        .id("stm-pane")
        .flex_1()
        .min_w_0()
        .mt(px(6.))
        .mb(px(22.))
        .pl(px(24.))
        .pr(px(14.))
        .overflow_y_scroll()
        .track_scroll(&sm.scroll)
        .flex()
        .flex_col()
        .child(body);

    let name = if store.me().is_some() {
        store.name(&me)
    } else {
        t::start_you().to_string()
    };
    let short = if me.len() > 16 {
        format!("{}…", &me[..16])
    } else {
        me.clone()
    };
    let deaf = sm.mic.deafened;
    let muted = sm.mic.muted || deaf;
    let footer = div()
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(6.))
        .pt(px(16.))
        .px(px(26.))
        .pb(px(18.))
        .bg(c(0x0d0d0d))
        .child(
            div()
                .id("stm-me")
                .tip(t::start_close())
                .flex()
                .items_center()
                .gap(px(14.))
                .min_w_0()
                .cursor_pointer()
                .on_click(click(on, || Act::Close))
                .child(crate::presence::avatar(store, &me, 48., 0x0d0d0d))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .min_w_0()
                        .max_w(px(220.))
                        .child(
                            div()
                                .text_size(px(18.))
                                .line_height(px(24.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c(0xffffff))
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(name),
                        )
                        .child(
                            div()
                                .text_size(px(13.))
                                .line_height(px(24.))
                                .text_color(white_a(0.5))
                                .overflow_hidden()
                                .text_ellipsis()
                                .whitespace_nowrap()
                                .child(short),
                        ),
                ),
        )
        .child(div().flex_1())
        .child(audio(
            "stm-deafen",
            "output",
            if deaf {
                "icons/headphones-off.svg"
            } else {
                "icons/headphones.svg"
            },
            deaf,
            Act::Deafen,
            on,
        ))
        .child(audio(
            "stm-mute",
            "input",
            if muted {
                "icons/mic-off.svg"
            } else {
                "icons/mic-on.svg"
            },
            muted,
            Act::Mute,
            on,
        ));

    let grow = gpui::Animation::new(std::time::Duration::from_millis(280))
        .with_easing(crate::kit::bezier(0.2, 0.9, 0.25, 1.));
    let menu = div()
        .id("stm")
        .absolute()
        .left(px(8.))
        .bottom(px(8.))
        .w(px(682.))
        .h(height)
        .flex()
        .flex_col()
        .rounded(px(24.))
        .border_1()
        .border_color(c(0x333333))
        .bg(c(0x1a1a1a))
        .overflow_hidden()
        .font_family(INTER)
        .text_color(c(0xffffff))
        .occlude()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_key_down({
            let on = on.clone();
            move |e: &gpui::KeyDownEvent, w, cx| match e.keystroke.key.as_str() {
                "down" => on(Act::Step(1), w, cx),
                "up" => on(Act::Step(-1), w, cx),
                _ => {}
            }
        })
        .child(search)
        .child(
            div()
                .mt(px(16.))
                .flex_1()
                .min_h_0()
                .flex()
                .child(nav)
                .child(pane),
        )
        .child(footer)
        .with_animation(
            SharedString::from(format!("stm-grow-{:?}", sm.opened)),
            grow,
            |d, t| d.opacity(t),
        );
    let close = on.clone();
    div()
        .id("stm-dim")
        .absolute()
        .inset_0()
        .occlude()
        .bg(ca(0, 0, 0, 0.6))
        .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| {
            close(Act::Close, w, cx)
        })
        .child(menu)
        .into_any_element()
}

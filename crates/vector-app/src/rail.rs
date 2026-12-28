//! `RailShortcuts`' Communities: the synced arrangement (order and folders) painted over
//! the communities this device holds, dragged to rearrange.

use crate::kit::Tipped as _;
use crate::lang::LangFonts as _;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use gpui::prelude::*;
use gpui::{AnyElement, Hsla, SharedString, Window, div, px, svg};
use vector_core::rail_layout::{RailAnchor, RailDrag, RailDrop, RailLayout, RailNode};

use crate::community::{Act, OnAct, logo};
use crate::data::{Community, Store};
use crate::theme::*;

type Shared = std::rc::Rc<std::cell::RefCell<Store>>;

pub enum Row<'a> {
    Item(&'a Community),
    Folder {
        id: String,
        name: String,
        hue: Option<u16>,
        members: Vec<&'a Community>,
    },
}

/// The layout over the live communities. A key it can't resolve is skipped, never dropped;
/// one it never placed goes on top, newest joined first.
pub fn rows<'a>(store: &'a Store, layout: &RailLayout) -> Vec<Row<'a>> {
    let live: Vec<&Community> = store.communities.iter().filter(|c| !c.dissolved).collect();
    let by_key: HashMap<&str, &Community> = live.iter().map(|c| (c.community_id.as_str(), *c)).collect();
    let mut seen = HashSet::new();
    let mut placed = Vec::new();
    for node in &layout.nodes {
        match node {
            RailNode::Item { key } => {
                if let Some(c) = by_key.get(key.as_str())
                    && seen.insert(key.as_str())
                {
                    placed.push(Row::Item(c));
                }
            }
            RailNode::Folder { id, name, hue, keys } => {
                let members: Vec<&Community> = keys
                    .iter()
                    .filter_map(|k| by_key.get(k.as_str()).filter(|_| seen.insert(k.as_str())).copied())
                    .collect();
                if !members.is_empty() {
                    placed.push(Row::Folder {
                        id: id.clone(),
                        name: name.clone(),
                        hue: *hue,
                        members,
                    });
                }
            }
        }
    }
    // Held in join order, oldest first.
    let mut out: Vec<Row> = live
        .iter()
        .rev()
        .filter(|c| !seen.contains(c.community_id.as_str()))
        .map(|c| Row::Item(c))
        .collect();
    out.extend(placed);
    out
}

/// The communities as painted: what a first drag freezes into the layout.
pub fn painted(store: &Store, layout: &RailLayout) -> Vec<String> {
    rows(store, layout)
        .iter()
        .flat_map(|r| match r {
            Row::Item(c) => vec![c.community_id.clone()],
            Row::Folder { members, .. } => members.iter().map(|c| c.community_id.clone()).collect(),
        })
        .collect()
}

/// Folder colours: neutral grey by default, then a spread around the wheel.
pub const HUES: [(fn() -> gpui::SharedString, u16); 8] = [
    (crate::t::start_folder_red, 0),
    (crate::t::start_folder_orange, 28),
    (crate::t::start_folder_yellow, 50),
    (crate::t::start_folder_green, 140),
    (crate::t::start_folder_teal, 175),
    (crate::t::start_folder_blue, 212),
    (crate::t::start_folder_purple, 265),
    (crate::t::start_folder_pink, 320),
];

pub fn tint(hue: Option<u16>) -> Hsla {
    match hue {
        Some(h) => gpui::hsla(h as f32 / 360., 0.65, 0.62, 1.),
        None => c(0x9a9a9a),
    }
}

#[derive(Clone)]
pub struct Drag {
    pub source: RailDrag,
    look: Look,
}

/// What the pointer carries: the row's label wide, its square tile slim.
#[derive(Clone)]
enum Look {
    Row(SharedString, Option<PathBuf>),
    FolderRow(SharedString, Hsla),
    Tile(Option<PathBuf>),
    Folder(Hsla, Vec<Option<PathBuf>>),
}

struct Ghost(Look);

fn ghost_logo(path: &Option<PathBuf>, size: f32, radius: f32) -> gpui::Stateful<gpui::Img> {
    match path {
        Some(p) => crate::pic::img(p.clone()).object_fit(gpui::ObjectFit::Cover),
        None => crate::pic::img(crate::theme::group_face()),
    }
    .size(px(size))
    .rounded(px(radius))
    .flex_shrink_0()
}

/// `shadow_lg`'s pair, for a plate that casts it.
fn lifted() -> Vec<gpui::BoxShadow> {
    let drop = |y: f32, blur: f32, spread: f32| gpui::BoxShadow {
        color: gpui::hsla(0., 0., 0., 0.1),
        offset: gpui::point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    };
    vec![drop(10., 15., -3.), drop(4., 6., -4.)]
}

fn ghost_row() -> gpui::Div {
    div()
        .w(px(crate::ui::RAIL_W - 16.))
        .h(px(31.))
        .px(px(8.))
        .gap(px(10.))
        .flex()
        .items_center()
        .rounded(px(10.))
        .bg(c(0x161616))
        .opacity(0.92)
        .shadow_lg()
        .font_family(RUBIK)
        .lang_fonts()
        .text_size(px(14.))
        .text_color(c(0xffffff))
}

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        match &self.0 {
            Look::Row(name, path) => ghost_row().child(ghost_logo(path, 26., 4.9)).child(div().truncate().child(name.clone())),
            Look::FolderRow(name, tint) => ghost_row()
                .child(svg().path("icons/folder.svg").size(px(26.)).flex_shrink_0().text_color(*tint))
                .child(div().truncate().child(name.clone())),
            Look::Tile(path) => {
                let tile = div().size(px(45.)).opacity(0.92);
                let fill: Hsla = gpui::rgba(0x090909e6).into();
                let logo = ghost_logo(path, 45., 8.5);
                match path {
                    Some(_) => tile.child(logo.plate(gpui::Plate { fill, shadows: lifted(), ..Default::default() })),
                    None => tile.rounded(px(8.5)).bg(fill).shadow_lg().child(logo),
                }
            }
            Look::Folder(tint, icons) => div()
                .relative()
                .size(px(45.))
                .rounded(px(8.5))
                .bg(c(0x090909))
                .opacity(0.92)
                .shadow_lg()
                .child(
                    div().absolute().inset_0().rounded(px(8.5)).bg(tint.opacity(0.26)).child(
                        div()
                            .absolute()
                            .inset(px(6.))
                            .flex()
                            .flex_wrap()
                            .gap(px(3.))
                            .children(icons.iter().map(|p| ghost_logo(p, 15., 4.5))),
                    ),
                ),
        }
    }
}

/// Where a drop lands in each band of a row: above, onto, below.
#[derive(Debug)]
struct Zones {
    before: RailDrop,
    into: Option<RailDrop>,
    after: RailDrop,
    /// A row inside a folder: a folder never lands here.
    child: bool,
}

impl Zones {
    fn hash_into(&self, h: &mut impl std::hash::Hasher) {
        struct Feed<'a, H>(&'a mut H);
        impl<H: std::hash::Hasher> std::fmt::Write for Feed<'_, H> {
            fn write_str(&mut self, s: &str) -> std::fmt::Result {
                self.0.write(s.as_bytes());
                Ok(())
            }
        }
        let _ = std::fmt::Write::write_fmt(&mut Feed(h), format_args!("{self:?}"));
    }
}

fn anchor(row: &Row) -> RailAnchor {
    match row {
        Row::Item(c) => RailAnchor::Item {
            key: c.community_id.clone(),
        },
        Row::Folder { id, .. } => RailAnchor::Folder { id: id.clone() },
    }
}

fn before(row: Option<&Row>) -> RailDrop {
    match row {
        Some(r) => RailDrop::Before { anchor: anchor(r) },
        None => RailDrop::End,
    }
}

/// The strip's rows. `active` is the open Community; `open` the folders this device holds open.
pub fn render(
    store: &Store,
    shared: &Shared,
    replays: bool,
    layout: &RailLayout,
    open: &HashSet<String>,
    active: Option<&str>,
    voice: &HashMap<String, bool>,
    on: &OnAct,
) -> AnyElement {
    let rows = rows(store, layout);
    let unread = |c: &Community| community_unread(store, c);
    let mut list = div();
    for (ix, row) in rows.iter().enumerate() {
        let next = before(rows.get(ix + 1));
        match row {
            Row::Item(com) => {
                let zones = Zones {
                    before: before(Some(row)),
                    into: Some(RailDrop::Combine {
                        with_key: com.community_id.clone(),
                    }),
                    after: next,
                    child: false,
                };
                let open_now = active == Some(com.community_id.as_str());
                list = list.child(keyed_item(store, shared, replays, com, open_now, unread(com), 8., voice.get(&com.community_id).copied(), zones, on));
            }
            Row::Folder { id, name, hue, members } => {
                let is_open = open.contains(id);
                let label = if name.is_empty() {
                    members.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ")
                } else {
                    name.clone()
                };
                let holds_active = members.iter().any(|c| active == Some(c.community_id.as_str()));
                let any_unread = members.iter().any(|c| active != Some(c.community_id.as_str()) && unread(c));
                let tint = tint(*hue);
                let head_zones = Zones {
                    before: before(Some(row)),
                    into: Some(RailDrop::IntoFolder {
                        folder_id: id.clone(),
                        before_key: is_open.then(|| members[0].community_id.clone()),
                    }),
                    after: if is_open {
                        RailDrop::IntoFolder {
                            folder_id: id.clone(),
                            before_key: Some(members[0].community_id.clone()),
                        }
                    } else {
                        next.clone()
                    },
                    child: false,
                };
                let f = fold(id, is_open);
                let head = folder_head(
                    store,
                    id,
                    &label,
                    members,
                    tint,
                    is_open,
                    &f,
                    !is_open && holds_active,
                    !is_open && any_unread,
                    head_zones,
                    on,
                );
                let mut band = div()
                    .mx(px(4.))
                    .rounded(px(12.))
                    .when(f.tint > 0., |d| d.bg(tint.opacity(0.09 * f.tint)))
                    .my(px(4. * f.size))
                    .pt(px(4. * f.size))
                    .child(head);
                if f.size > 0. {
                    let mut body = div().pb(px(4.));
                    for (i, com) in members.iter().enumerate() {
                        let zones = Zones {
                            before: RailDrop::IntoFolder {
                                folder_id: id.clone(),
                                before_key: Some(com.community_id.clone()),
                            },
                            into: None,
                            after: match members.get(i + 1) {
                                Some(n) => RailDrop::IntoFolder {
                                    folder_id: id.clone(),
                                    before_key: Some(n.community_id.clone()),
                                },
                                // The bottom of the last row is the way back out.
                                None => next.clone(),
                            },
                            child: true,
                        };
                        let open_now = active == Some(com.community_id.as_str());
                        let row = keyed_item(store, shared, replays, com, open_now, unread(com), 4., voice.get(&com.community_id).copied(), zones, on);
                        body = body.child(div().opacity(f.fade).child(row));
                    }
                    band = band.child(fold_body(id, f.size, body));
                }
                list = list.child(band);
            }
        }
    }
    list.into_any_element()
}

/// The open bar, or the grey unread one, at the rail's edge.
/// Shut with something new, a short bar: grey for unread, the accent for a ping.
pub(crate) fn bars(mut d: gpui::Stateful<gpui::Div>, left: f32, inset: f32, open: bool, unread: bool, ping: bool) -> gpui::Stateful<gpui::Div> {
    let key = d.interactivity().element_id.as_ref().map_or_else(|| SharedString::from("rail-bar"), |id| SharedString::from(format!("bar:{id}")));
    let bar = crate::kit::StateBar {
        key,
        left: -left,
        width: 4.,
        edge: true,
        radius: 4.,
        tick: crate::kit::Tick::Px(10.),
        full: crate::kit::Full::Inset(inset),
    };
    let color = if open || ping { c(PRIMARY) } else { c(ICON_MUTED) };
    d.motion_host().child(bar.view(open || unread || ping, open, color))
}

fn pinged(store: &Store, com: &Community) -> bool {
    crate::pings::community(store, &com.community_id) > 0
}

/// `.is-quiet` (nothing new) and `.is-muted` dim a community's name until it's hovered or open.
fn toned_name(text: SharedString, group: SharedString, open: bool, unread: bool, muted: bool) -> impl IntoElement {
    let tone = if open {
        c(0xffffff)
    } else if muted {
        white_a(0.42)
    } else if !unread {
        c(0xb2b2b2)
    } else {
        c(0xffffff)
    };
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .font_family(RUBIK)
        .text_size(px(14.))
        .text_color(tone)
        .group_hover(group, |s| s.text_color(c(0xffffff)))
        .child(text)
}

fn community_unread(store: &Store, com: &Community) -> bool {
    store.community_unread(com)
}

pub(crate) fn community_muted(store: &Store, com: &Community) -> bool {
    com.channels
        .iter()
        .any(|ch| store.chat(&ch.channel_id).is_some_and(|chat| chat.community_muted))
}

/// `.ws-rail-item-voice`: one of its voice calls is in use; the accent when it's ours.
fn voice_badge(mine: bool) -> impl IntoElement {
    div()
        .id("rail-voice")
        .tip(if mine { crate::t::voice_here_you() } else { crate::t::voice_here_someone() })
        .absolute()
        .left(px(2.))
        .bottom(px(2.))
        .size(px(17.))
        .rounded_full()
        .border_2()
        .border_color(c(0x0c0c0c))
        .bg(if mine { c(crate::theme::ACCENT) } else { c(0x1c1c1c) })
        .flex()
        .items_center()
        .justify_center()
        .child(
            gpui::svg()
                .path("icons/volume-max.svg")
                .size(px(8.))
                .text_color(if mine { c(0x000000) } else { white_a(0.7) }),
        )
}

fn row_shell(id: SharedString, inset: f32) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .relative()
        .mx(px(inset))
        .h(px(31.))
        .rounded(px(10.))
        .flex()
        .items_center()
        .px(px(8.))
        .gap(px(10.))
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.045)))
}

/// [`item`] drawn again only when what it shows changes: a hover or a chat list change replays it.
#[allow(clippy::too_many_arguments)]
fn keyed_item(store: &Store, shared: &Shared, replays: bool, com: &Community, open: bool, fresh: bool, inset: f32, voice: Option<bool>, zones: Zones, on: &OnAct) -> AnyElement {
    use std::hash::{Hash, Hasher};
    let id = SharedString::from(format!("rail-k-{}", com.community_id));
    let (muted, ping) = (community_muted(store, com), !open && pinged(store, com));
    if !replays {
        return div().id(id).child(item(store, com, open, fresh, muted, ping, inset, voice, zones, on)).into_any_element();
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (&com.community_id, &com.name, store.icon(&com.community_id), open, fresh, voice, inset.to_bits()).hash(&mut h);
    (muted, ping).hash(&mut h);
    zones.hash_into(&mut h);
    let (shared, cid, on) = (shared.clone(), com.community_id.clone(), on.clone());
    gpui::keyed(id, h.finish(), gpui::StyleRefinement::default().w_full().h(px(31.)), move |_, _| {
        let store = shared.borrow();
        match store.communities.iter().find(|c| c.community_id == cid) {
            Some(com) => item(&store, com, open, fresh, muted, ping, inset, voice, zones, &on),
            None => div().into_any_element(),
        }
    })
    .pure()
    .into_any_element()
}

/// `fresh`: anything new in any of its channels, whether or not it is open.
#[allow(clippy::too_many_arguments)]
fn item(store: &Store, com: &Community, open: bool, fresh: bool, muted: bool, ping: bool, inset: f32, voice: Option<bool>, zones: Zones, on: &OnAct) -> AnyElement {
    let unread = !open && fresh && !muted;
    let id = com.community_id.clone();
    let source = RailDrag::Item { key: id.clone() };
    let group = SharedString::from(format!("rail-c-{id}"));
    let el = bars(
        row_shell(group.clone(), inset).group(group.clone()),
        inset,
        3.,
        open,
        unread,
        ping,
    )
    .tip(com.name.clone())
    .on_click({
        let (on, id) = (on.clone(), id.clone());
        move |_, w, cx| on(Act::Open(id.clone()), w, cx)
    })
    .on_mouse_down(gpui::MouseButton::Right, {
        let (on, id) = (on.clone(), id.clone());
        move |e, w, cx| {
            cx.stop_propagation();
            on(Act::RailMenu(Some(id.clone()), None, e.position), w, cx)
        }
    })
    .child(logo(store, &com.community_id, 26., 4.9))
    .child(toned_name(com.name.clone().into(), group, open, fresh, muted))
    .children(voice.map(voice_badge));
    draggable(el, source, Look::Row(com.name.clone().into(), store.icon(&com.community_id)), zones, 0., on)
}

#[allow(clippy::too_many_arguments)]
fn folder_head(
    store: &Store,
    id: &str,
    label: &str,
    members: &[&Community],
    tint: Hsla,
    open: bool,
    f: &Fold,
    active: bool,
    unread: bool,
    zones: Zones,
    on: &OnAct,
) -> AnyElement {
    let tile = lid(f, tint, 26., 4.9, 3., 2., 15.6, -1., members.iter().take(4).map(|c| logo(store, &c.community_id, 9., 2.7)));
    let fid = id.to_string();
    let group = SharedString::from(format!("rail-f-{id}"));
    let any_unread = members.iter().any(|c| community_unread(store, c));
    let all_muted = !members.is_empty() && members.iter().all(|c| community_muted(store, c));
    let el = bars(
        row_shell(group.clone(), 4.).group(group.clone()),
        8.,
        3.,
        active,
        unread,
        !open && members.iter().any(|c| pinged(store, c)),
    )
    .tip(label.to_string())
    .on_click({
        let (on, fid) = (on.clone(), fid.clone());
        move |_, w, cx| on(Act::RailFolder(fid.clone()), w, cx)
    })
    .on_mouse_down(gpui::MouseButton::Right, {
        let (on, fid) = (on.clone(), fid.clone());
        move |e, w, cx| {
            cx.stop_propagation();
            on(Act::RailMenu(None, Some(fid.clone()), e.position), w, cx)
        }
    })
    .child(tile)
    .child(toned_name(label.to_string().into(), group, active, any_unread, all_muted));
    draggable(el, RailDrag::Folder { id: fid }, Look::FolderRow(label.to_string().into(), tint), zones, 0., on)
}

/// A drag lifts the row; its top and bottom bands drop beside it, its middle drops onto it.
fn draggable(
    el: gpui::Stateful<gpui::Div>,
    source: RailDrag,
    look: Look,
    zones: Zones,
    pad: f32,
    on: &OnAct,
) -> AnyElement {
    let mut el = el.on_drag(
        Drag {
            source: source.clone(),
            look,
        },
        |d: &Drag, _, _, cx| cx.new(|_| Ghost(d.look.clone())),
    );
    let child = zones.child;
    // The bands and the middle never overlap: a drop's highlight is the one place it lands.
    let edge = if zones.into.is_some() { 0.3 } else { 0.5 };
    let group = SharedString::from(match &source {
        RailDrag::Item { key } => format!("rail-into:{key}"),
        RailDrag::Folder { id } => format!("rail-into:f:{id}"),
    });
    for (band, drop) in [("into", zones.into), ("before", Some(zones.before)), ("after", Some(zones.after))] {
        let Some(drop) = drop else { continue };
        let (on, src) = (on.clone(), source.clone());
        let z = div().absolute().left_0().right_0();
        let into = band == "into";
        let top = band == "before";
        let z = match band {
            "before" => z.top(px(-pad)).bottom(gpui::relative(1. - edge)),
            "after" => z.top(gpui::relative(1. - edge)).bottom(px(-pad)),
            // The middle's box outlines the whole row, drawn by a child as tall as the row.
            _ => z.top(gpui::relative(0.3)).bottom(gpui::relative(0.3)).group(group.clone()).child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(gpui::relative(-0.75))
                    .bottom(gpui::relative(-0.75))
                    .group_hover(group.clone(), |s| s)
                    .group_drag_over::<Drag>(group.clone(), |d| {
                        d.rounded(px(10.)).bg(c(PRIMARY).opacity(0.16)).border_2().border_color(c(PRIMARY))
                    }),
            ),
        };
        let z = if into {
            z
        } else {
            z.drag_over::<Drag>(move |d, _, _, _| {
                if top {
                    d.border_t_2().border_color(c(PRIMARY))
                } else {
                    d.border_b_2().border_color(c(PRIMARY))
                }
            })
        };
        el = el.child(z.on_drop(move |d: &Drag, w, cx| {
            let folder = matches!(d.source, RailDrag::Folder { .. });
            // A row let go on itself stays put, and a folder never nests.
            if d.source != src && !(folder && (into || child)) {
                on(Act::RailDrop(d.source.clone(), drop.clone()), w, cx);
            }
        }));
    }
    el.into_any_element()
}

/// The collapsed rail's Communities: 45px tiles, folders as tiles of their members.
pub fn render_slim(
    store: &Store,
    layout: &RailLayout,
    open: &HashSet<String>,
    active: Option<&str>,
    rail_w: f32,
    voice: &HashMap<String, bool>,
    on: &OnAct,
) -> AnyElement {
    let rows = rows(store, layout);
    let unread = |c: &Community| store.community_unread(c);
    // The open bar reaches from the rail's edge.
    let edge = (45. - rail_w) / 2.;
    let mut list = div().flex().flex_col().gap(px(GAP)).py(px(6.));
    for (ix, row) in rows.iter().enumerate() {
        let next = before(rows.get(ix + 1));
        match row {
            Row::Item(com) => {
                let zones = Zones {
                    before: before(Some(row)),
                    into: Some(RailDrop::Combine {
                        with_key: com.community_id.clone(),
                    }),
                    after: next,
                    child: false,
                };
                let open_now = active == Some(com.community_id.as_str());
                list = list.child(tile(store, com, open_now, !open_now && unread(com), edge, voice.get(&com.community_id).copied(), zones, on));
            }
            Row::Folder { id, name, hue, members } => {
                let is_open = open.contains(id);
                let label = if name.is_empty() {
                    members.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ")
                } else {
                    name.clone()
                };
                let holds_active = members.iter().any(|c| active == Some(c.community_id.as_str()));
                let any_unread = members.iter().any(|c| active != Some(c.community_id.as_str()) && unread(c));
                let tint = tint(*hue);
                let zones = Zones {
                    before: before(Some(row)),
                    into: Some(RailDrop::IntoFolder {
                        folder_id: id.clone(),
                        before_key: is_open.then(|| members[0].community_id.clone()),
                    }),
                    after: if is_open {
                        RailDrop::IntoFolder {
                            folder_id: id.clone(),
                            before_key: Some(members[0].community_id.clone()),
                        }
                    } else {
                        next.clone()
                    },
                    child: false,
                };
                let fid = id.clone();
                let f = fold(id, is_open);
                let tile_el = lid(&f, tint, 45., 8.5, 6., 3., 27., -1.6, members.iter().take(4).map(|c| logo(store, &c.community_id, 15., 4.5)));
                let head = bars(
                    ring(SharedString::from(format!("rail-f-{id}"))),
                    -edge - 3.,
                    6.,
                    !is_open && holds_active,
                    !is_open && any_unread,
                    !is_open && members.iter().any(|c| pinged(store, c)),
                )
                .tip(label)
                .on_click({
                    let (on, fid) = (on.clone(), fid.clone());
                    move |_, w, cx| on(Act::RailFolder(fid.clone()), w, cx)
                })
                .on_mouse_down(gpui::MouseButton::Right, {
                    let (on, fid) = (on.clone(), fid.clone());
                    move |e, w, cx| {
                        cx.stop_propagation();
                        on(Act::RailMenu(None, Some(fid.clone()), e.position), w, cx)
                    }
                })
                .child(tile_el);
                let look = Look::Folder(tint, members.iter().take(4).map(|c| store.icon(&c.community_id)).collect());
                let head = draggable(head, RailDrag::Folder { id: fid }, look, zones, RING_GAP / 2., on);
                let mut band = div()
                    .w(px(53.))
                    .mx_auto()
                    .flex_shrink_0()
                    .rounded(px(12.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .when(f.tint > 0., |d| d.bg(tint.opacity(0.09 * f.tint)))
                    .mt(px(-4. * f.size))
                    .pt(px(4. * f.size))
                    .child(head);
                if f.size > 0. {
                    let mut inner = div().w_full().pt(px(GAP)).pb(px(4.)).flex().flex_col().items_center().gap(px(GAP));
                    for (i, com) in members.iter().enumerate() {
                        let zones = Zones {
                            before: RailDrop::IntoFolder {
                                folder_id: id.clone(),
                                before_key: Some(com.community_id.clone()),
                            },
                            into: None,
                            after: match members.get(i + 1) {
                                Some(n) => RailDrop::IntoFolder {
                                    folder_id: id.clone(),
                                    before_key: Some(n.community_id.clone()),
                                },
                                None => next.clone(),
                            },
                            child: true,
                        };
                        let open_now = active == Some(com.community_id.as_str());
                        let t = tile(store, com, open_now, !open_now && unread(com), edge, voice.get(&com.community_id).copied(), zones, on);
                        inner = inner.child(div().opacity(f.fade).child(t));
                    }
                    band = band.child(fold_body(id, f.size, inner));
                }
                list = list.child(band);
            }
        }
    }
    list.into_any_element()
}

/// How far open a folder stands, per `.ws-rail-folder`'s transitions: the fold and the band's
/// spacing, its communities' fade, and its tint.
pub(crate) struct Fold {
    pub size: f32,
    pub fade: f32,
    pub tint: f32,
}

pub(crate) fn fold(id: &str, open: bool) -> Fold {
    use crate::kit::{bezier, ease};
    let key = |part: &str| SharedString::from(format!("fold-{part}:{id}"));
    let to = open as u8 as f32;
    Fold {
        size: ease(key("size"), to, 0.26, bezier(0.22, 1., 0.36, 1.)),
        fade: ease(key("fade"), to, 0.2, bezier(0.25, 0.1, 0.25, 1.)),
        tint: ease(key("tint"), to, 0.24, bezier(0.25, 0.1, 0.25, 1.)),
    }
}

thread_local!(static FOLD_H: std::cell::RefCell<HashMap<String, f32>> = Default::default());

/// `.ws-rail-folder-body`: the rows' own height, clipped to `size` of it while the fold runs.
pub(crate) fn fold_body(id: &str, size: f32, body: gpui::Div) -> AnyElement {
    let key = id.to_string();
    let measure = gpui::canvas(
        {
            let key = key.clone();
            move |b, _, _| FOLD_H.with_borrow_mut(|m| _ = m.insert(key, f32::from(b.size.height)))
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0();
    let body = body.relative().child(measure);
    if size >= 1. {
        return body.into_any_element();
    }
    let h = FOLD_H.with_borrow(|m| m.get(&key).copied()).unwrap_or(0.);
    // Clipped vertically only: a community's bar reaches past the band to the rail's edge, and
    // a visible axis still clips at the box, so the clipping box reaches out over the bars.
    const REACH: f32 = 64.;
    div()
        .relative()
        .w_full()
        .h(px(h * size))
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(-REACH))
                .right_0()
                .overflow_y_hidden()
                .child(div().absolute().top_0().left(px(REACH)).right_0().child(body)),
        )
        .into_any_element()
}

/// A folder's tile: up to four of its communities on its tint, crossfading into the folder
/// glyph as it opens, so the head reads as a lid over what it holds.
#[allow(clippy::too_many_arguments)]
pub(crate) fn lid(f: &Fold, tint: Hsla, side: f32, radius: f32, inset: f32, gap: f32, glyph: f32, lift: f32, minis: impl Iterator<Item = impl IntoElement>) -> gpui::Div {
    div()
        .relative()
        .size(px(side))
        .flex_shrink_0()
        .rounded(px(radius))
        .when(f.tint < 1., |d| d.bg(tint.opacity(0.26 * (1. - f.tint))))
        .when(f.size < 1., |d| {
            d.child(
                // Placed cell by cell: a wrapping row would spill once rounding makes two not fit.
                gpui::zoom(div().absolute().inset(px(inset)).children(minis.take(4).enumerate().map(|(i, m)| {
                    let cell = (side - 2. * inset - gap) / 2.;
                    let (x, y) = ((i % 2) as f32 * (cell + gap), (i / 2) as f32 * (cell + gap));
                    div().absolute().left(px(x)).top(px(y)).size(px(cell)).flex().items_center().justify_center().child(m)
                })))
                    .scale(1. - 0.3 * f.size)
                    .opacity(1. - f.fade),
            )
        })
        .when(f.size > 0., |d| {
            d.child(
                gpui::zoom(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg().path("icons/folder.svg").size(px(glyph)).mt(px(lift)).text_color(tint)),
                )
                .scale(0.7 + 0.3 * f.size)
                .opacity(f.fade),
            )
        })
}

/// Rings stand 3px out from their tile, with 2px between neighbours.
const GAP: f32 = 8.;
/// What is left of [`GAP`] between two tiles once each ring reaches 3px into it.
const RING_GAP: f32 = GAP - 6.;

/// A tile's hover ring, drawn as a plate 3px out from the tile it holds.
fn ring(id: SharedString) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .relative()
        .m(px(-3.))
        .p(px(3.))
        .rounded(px(11.5))
        .mx_auto()
        .flex_shrink_0()
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.045)))
}

#[allow(clippy::too_many_arguments)]
fn tile(store: &Store, com: &Community, open: bool, unread: bool, edge: f32, voice: Option<bool>, zones: Zones, on: &OnAct) -> AnyElement {
    let unread = unread && !community_muted(store, com);
    let id = com.community_id.clone();
    let el = bars(ring(SharedString::from(format!("rail-c-{id}"))), -edge - 3., 6., open, unread, !open && pinged(store, com))
        .tip(com.name.clone())
        .on_click({
            let (on, id) = (on.clone(), id.clone());
            move |_, w, cx| on(Act::Open(id.clone()), w, cx)
        })
        .on_mouse_down(gpui::MouseButton::Right, {
            let (on, id) = (on.clone(), id.clone());
            move |e, w, cx| {
                cx.stop_propagation();
                on(Act::RailMenu(Some(id.clone()), None, e.position), w, cx)
            }
        })
        .child(crate::community::logo_on(store, &com.community_id, 45., 8.5, gpui::rgba(0x090909e6).into()))
        .children(voice.map(voice_badge));
    draggable(el, RailDrag::Item { key: id.clone() }, Look::Tile(store.icon(&id)), zones, RING_GAP / 2., on)
}

/// A held drag near a scroller's top or bottom edge scrolls it, faster the deeper it sits.
/// Paced per frame by elapsed time, so the speed holds at any refresh rate.
pub fn edge_scroll(el: gpui::Stateful<gpui::Div>, key: &'static str) -> gpui::Stateful<gpui::Div> {
    let e = edge(key);
    el.track_scroll(&e.handle).on_drag_move::<Drag>(move |ev, w, _| {
        let (b, p) = (ev.bounds, ev.event.position);
        let speed = if p.x < b.left() || p.x > b.right() {
            0.
        } else {
            let (top, bottom) = (f32::from(p.y - b.top()), f32::from(b.bottom() - p.y));
            let depth = |d: f32| ((EDGE_ZONE - d) / EDGE_ZONE).clamp(0., 1.).powi(2) * EDGE_MAX;
            if top < EDGE_ZONE { -depth(top) } else if bottom < EDGE_ZONE { depth(bottom) } else { 0. }
        };
        e.speed.set(speed);
        if speed != 0. && !e.running.replace(true) {
            e.at.set(None);
            w.on_next_frame(edge_step(e.clone()));
        }
    })
}

const EDGE_ZONE: f32 = 44.;
/// Pixels per second at the very edge.
const EDGE_MAX: f32 = 900.;

struct Edge {
    handle: gpui::ScrollHandle,
    speed: std::cell::Cell<f32>,
    running: std::cell::Cell<bool>,
    at: std::cell::Cell<Option<web_time::Instant>>,
}

thread_local! {
    static EDGES: std::cell::RefCell<HashMap<&'static str, std::rc::Rc<Edge>>> = Default::default();
}

fn edge(key: &'static str) -> std::rc::Rc<Edge> {
    EDGES.with_borrow_mut(|m| {
        m.entry(key)
            .or_insert_with(|| {
                std::rc::Rc::new(Edge {
                    handle: gpui::ScrollHandle::new(),
                    speed: Default::default(),
                    running: Default::default(),
                    at: Default::default(),
                })
            })
            .clone()
    })
}

fn edge_step(e: std::rc::Rc<Edge>) -> impl FnOnce(&mut Window, &mut gpui::App) + 'static {
    move |w, cx| {
        let speed = e.speed.get();
        if !cx.has_active_drag() || speed == 0. {
            e.speed.set(0.);
            e.running.set(false);
            return;
        }
        let now = web_time::Instant::now();
        // A stalled frame resumes at frame pace rather than leaping.
        let dt = e.at.replace(Some(now)).map_or(1. / 120., |t| (now - t).as_secs_f32().min(1. / 30.));
        let off = e.handle.offset();
        let max = e.handle.max_offset().y;
        let y = (off.y - px(speed * dt)).clamp(-max, px(0.));
        // At the end it rests; the drag's next move wakes it.
        if y == off.y {
            e.running.set(false);
            return;
        }
        e.handle.set_offset(gpui::point(off.x, y));
        w.refresh();
        w.on_next_frame(edge_step(e));
    }
}

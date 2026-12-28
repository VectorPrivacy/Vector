//! Communities: the rail's rows, a Community's channel pane, its channel header and the
//! member panel beside the conversation.

use crate::kit::Tipped as _;
use std::collections::HashSet;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnyElement, App, Entity, FontWeight, SharedString, Window, div, px, svg};
use crate::pic::img;

use crate::composer::TextInput;
use crate::data::{Channel, Community, Store, Watched};
use crate::t;
use crate::theme::*;

pub enum Act {
    /// A member list's warning mark: why they're listed apart.
    Unlisted(String),
    Open(String),
    /// Back to Messages.
    Home,
    /// The channel list's unread hint tapped: scroll to the next unread channel below, or above.
    UnreadJump(bool),
    /// Right-click on the Messages door.
    MessagesMenu(gpui::Point<gpui::Pixels>),
    /// An unread DM from the rail.
    Dm(String),
    Channel(String),
    /// A press landed on a channel, which it may be about to open.
    Pressed(String),
    /// A voice channel's chat, without joining its call.
    ChannelChat(String),
    /// A Category or member section folded or unfolded.
    Fold(String),
    Panel,
    /// A first channel, in no Category.
    NewChannel,
    /// The open channel's thread list.
    Threads,
    /// The Community's own menu, hung off its header.
    HeadMenu,
    BannerMenu(gpui::Point<gpui::Pixels>),
    ChannelMenu(String, gpui::Point<gpui::Pixels>),
    /// A Category's "+": a new channel inside it.
    AddChannel(String),
    Create,
    /// Vector Hub: find Communities to join.
    Explore,
    /// The official Community's page in the Hub.
    JoinVector,
    /// A rail folder opened or shut.
    RailFolder(String),
    /// Right-click on a rail row: a community's key, or a folder's id.
    RailMenu(Option<String>, Option<String>, gpui::Point<gpui::Pixels>),
    RailDrop(
        vector_core::rail_layout::RailDrag,
        vector_core::rail_layout::RailDrop,
    ),
    /// Invite People, for the open Community.
    Invite,
    CategoryMenu(String, gpui::Point<gpui::Pixels>),
    /// The channel list's empty space.
    ChannelsMenu(gpui::Point<gpui::Pixels>),
    /// The open channel's description, whole.
    Topic,
    /// A link, mention or emoji pressed in the header's line of it.
    TopicPart(crate::inline::Target),
    /// The open channel's ⋯.
    ChatMenu,
    /// Search this channel.
    Search,
    /// The member pane's search.
    Find(crate::search::Act),
    EditChannel(String),
    /// A member tapped: their mini profile, beside what was painted under the key.
    Member(String, SharedString),
    /// A member right-clicked: their menu.
    MemberMenu(String, gpui::Point<gpui::Pixels>),
    /// A roster section head's menu: a role's carries its id.
    SectionMenu(String, gpui::Point<gpui::Pixels>),
    /// A manager dropped a dragged channel: before or after another, or into a Category's top.
    DropChannel(String, DropAt),
    /// A manager dropped a dragged Category before (`true`) or after another.
    DropCategory(String, String, bool),
}

/// Where a dragged channel lands.
#[derive(Clone, Debug)]
pub enum DropAt {
    Before(String),
    After(String),
    /// The top of this Category.
    Into(String),
}

/// A channel row being moved by a manager.
#[derive(Clone)]
pub struct ChannelDrag {
    id: String,
    name: SharedString,
}

/// A Category heading being moved by a manager.
#[derive(Clone)]
pub struct CategoryDrag {
    id: String,
    name: SharedString,
}

/// What follows the pointer while a channel or Category moves.
struct DragGhost(SharedString);

impl gpui::Render for DragGhost {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .w(px(200.))
            .h(px(32.))
            .px(px(10.))
            .flex()
            .items_center()
            .rounded(px(6.))
            .bg(c(0x161616))
            .opacity(0.92)
            .shadow_lg()
            .text_size(px(15.))
            .text_color(c(0xffffff))
            .child(div().truncate().child(self.0.clone()))
    }
}

/// A drop half over a row or heading: its top or bottom, lit with the accent edge while
/// something of type `D` hovers it.
fn drop_half<D: 'static>(top: bool, on: &OnAct, act: impl Fn(&D) -> Act + 'static) -> gpui::Div {
    let zone = div().absolute().left_0().right_0().h(gpui::relative(0.5));
    let zone = if top { zone.top_0() } else { zone.bottom_0() };
    let on = on.clone();
    zone.drag_over::<D>(move |d, _, _, _| if top { d.border_t_2() } else { d.border_b_2() }.border_color(c(PRIMARY)))
        .on_drop(move |d: &D, w, cx| on(act(d), w, cx))
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

/// The open Community and what its panes hold.
pub struct View {
    pub id: String,
    pub members: Watched<Vec<String>>,
    pub admins: Watched<Vec<String>>,
    /// Seen posting outside the Guestbook: npub → `no_join` | `departed`. Listed, never counted.
    pub unlisted: Watched<std::collections::HashMap<String, String>>,
    /// The roster sorted and sectioned, kept until what it was made from changes.
    pub sorted: RosterCache,
    /// No roster yet, cached or read.
    pub loading: bool,
    pub panel: bool,
    pub search: Entity<TextInput>,
    /// What the member pane's field finds beyond members: the Community's messages.
    pub find: crate::search::Search,
    pub folded: HashSet<String>,
    pub scroll: gpui::ScrollHandle,
    pub channels: gpui::ScrollHandle,
    /// The channel list's unread rows as last built, and which lay out of view at its last frame.
    pub targets: Rc<std::cell::RefCell<Vec<Target>>>,
    pub edges: Rc<std::cell::Cell<Edges>>,
    /// A channel to bring into view once the list is next laid out.
    pub jump: Rc<std::cell::Cell<Option<String>>>,
}

struct GraphRole {
    id: String,
    name: String,
    position: i64,
    color: u32,
    channel: Option<String>,
    display: bool,
}

/// `get_community_role_graph`: every role with its rank, who holds which, and on the new roles
/// each Private Channel's readers.
#[derive(Default)]
pub struct Graph {
    activated: bool,
    roles: Vec<GraphRole>,
    grants: std::collections::HashMap<String, Vec<String>>,
    readers: std::collections::HashMap<String, HashSet<String>>,
}

impl Graph {
    pub fn parse(v: &serde_json::Value) -> Self {
        let text = |v: &serde_json::Value| v.as_str().map(str::to_string);
        let list = |v: &serde_json::Value| v.as_array().into_iter().flatten().filter_map(text).collect::<Vec<_>>();
        Graph {
            activated: v["activated"].as_bool().unwrap_or(false),
            roles: v["roles"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|r| {
                    Some(GraphRole {
                        id: text(&r["role_id"])?,
                        name: text(&r["name"]).map(|n| crate::kit::one_line(&n).into_owned()).unwrap_or_default(),
                        position: r["position"].as_i64().unwrap_or(i64::MAX),
                        color: r["color"].as_u64().unwrap_or(0) as u32,
                        channel: text(&r["channel_id"]).map(|c| c.to_ascii_lowercase()),
                        display: r["display"].as_bool().unwrap_or(false),
                    })
                })
                .collect(),
            grants: v["grants"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|g| Some((text(&g["npub"])?, list(&g["role_ids"]))))
                .collect(),
            readers: v["readers"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(k, v)| (k.to_ascii_lowercase(), list(v).into_iter().collect()))
                .collect(),
        }
    }

    /// Heads a section: on the new roles only a role shown separately; rank still counts them all.
    fn heads(&self, r: &GraphRole) -> bool {
        !self.activated || r.display
    }

    /// Their highest role (lowest position) among those `pick` admits.
    fn highest(&self, npub: &str, pick: impl Fn(&GraphRole) -> bool) -> Option<&GraphRole> {
        self.grants
            .get(npub)?
            .iter()
            .filter_map(|id| self.roles.iter().find(|r| &r.id == id))
            .filter(|r| pick(r))
            .min_by_key(|r| r.position)
    }

    /// Who may read Private Channel `channel`: the owner, and on the old roles the holders of a
    /// role scoped to it.
    pub fn readers(&self, channel: &str, owner: Option<&str>) -> HashSet<String> {
        let mut out: HashSet<String> = owner.map(str::to_string).into_iter().collect();
        if self.activated {
            out.extend(self.readers.get(channel).into_iter().flatten().cloned());
        } else {
            let access: HashSet<&str> =
                self.roles.iter().filter(|r| r.channel.as_deref() == Some(channel)).map(|r| r.id.as_str()).collect();
            out.extend(self.grants.iter().filter(|(_, ids)| ids.iter().any(|i| access.contains(i.as_str()))).map(|(n, _)| n.clone()));
        }
        out
    }
}

const OWNER: u32 = 0xfce459;
const LABEL: u32 = 0x8a8a8a;

/// The community's logo, or the group placeholder until it has one.
pub fn logo(store: &Store, id: &str, size: f32, radius: f32) -> gpui::Stateful<gpui::Img> {
    match store.icon(id) {
        Some(path) => crate::pic::img_face(path, size).object_fit(gpui::ObjectFit::Cover).face(),
        None => img(crate::theme::group_face()),
    }
    .size(px(size))
    .aspect_ratio(1.)
    .rounded(px(radius))
    .flex_shrink_0()
}

/// [`logo`] on a tile. The placeholder always has it; a logo with clear corners never does.
pub fn logo_on(store: &Store, id: &str, size: f32, radius: f32, fill: gpui::Hsla) -> gpui::Stateful<gpui::Img> {
    let el = logo(store, id, size, radius);
    match store.icon(id) {
        Some(_) => el.plate(gpui::Plate { fill, ..Default::default() }),
        None => el.bg(fill),
    }
}

/// `.banner-art`: a banner cut to the 238 x 70 template at `width`, grey until it paints.
pub fn banner_art(path: std::path::PathBuf, width: f32) -> gpui::Stateful<gpui::Img> {
    crate::pic::img_fit(path, width)
        .w(px(width))
        .h(px(width * 70. / 238.))
        .aspect_ratio(238. / 70.)
        .bg(c(0x484848))
        .object_fit(gpui::ObjectFit::Cover)
}

fn click(
    on: &OnAct,
    act: impl Fn() -> Act + 'static,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, window, cx| on(act(), window, cx)
}

fn icon(path: &'static str, size: f32, color: gpui::Hsla) -> gpui::Svg {
    svg()
        .path(path)
        .size(px(size))
        .flex_shrink_0()
        .text_color(color)
}

pub(crate) fn channel_glyph(ch: &Channel) -> &'static str {
    if ch.is_voice() {
        "icons/volume-max.svg"
    } else if ch.is_forum() {
        "ui/forum.svg"
    } else if ch.private {
        "icons/locked.svg"
    } else {
        "icons/channel-hash.svg"
    }
}

fn channel_unread(store: &Store, ch: &Channel) -> bool {
    store.chat(&ch.channel_id).is_some_and(|chat| store.channel_unread(chat))
}

pub(crate) fn channel_row(
    store: &Store,
    ch: &Channel,
    open: bool,
    owner: bool,
    on: &OnAct,
) -> impl IntoElement {
    let id = ch.channel_id.clone();
    let group = SharedString::from(format!("ch-{}", ch.channel_id));
    let muted = store.chat(&ch.channel_id).is_some_and(|chat| chat.muted);
    let unread = !open && !muted && channel_unread(store, ch);
    // A number only for someone calling your name; a room set to Nothing is silent here too.
    let pings = store
        .chat(&ch.channel_id)
        .filter(|chat| !open && chat.notify < 2)
        .map_or(0, |chat| crate::pings::count(store, chat));
    let ink = if open || unread {
        c(0xffffff)
    } else if muted {
        white_a(0.3)
    } else {
        white_a(0.55)
    };
    let action = |path: &'static str, act: Option<Rc<dyn Fn() -> Act>>| {
        let tip = match path {
            "icons/add-user.svg" => Some(t::community_channel_invite()),
            "icons/settings.svg" => Some(t::community_channel_edit()),
            "icons/chat-bubble.svg" => Some(t::community_channel_chat()),
            _ => None,
        };
        div()
            .id(path)
            .when_some(tip, |d, t| d.tip(t))
            .when_some(act, |d, act| {
                let on = on.clone();
                d.on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    on(act(), w, cx)
                })
            })
            .size(px(18.))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .opacity(0.6)
            .child(icon(path, 14., c(0xffffff)))
    };
    // Zero width until hovered, so the name runs full width meanwhile. Width, not display: a
    // hover flip between prepaint and paint would paint children that were never prepainted.
    let actions = div()
        .id("channel-actions")
        .flex()
        .items_center()
        .gap(px(8.))
        .flex_shrink_0()
        .overflow_hidden()
        .when(!open, |d| d.max_w(px(0.)).ml(px(-8.)).group_hover(group.clone(), |d| d.max_w(px(80.)).ml(px(0.))))
        .when(owner && !ch.private, |d| d.child(action("icons/add-user.svg", Some(Rc::new(|| Act::Invite)))))
        .when(owner, |d| {
            let gear = ch.channel_id.clone();
            d.child(action("icons/settings.svg", Some(Rc::new(move || Act::EditChannel(gear.clone())))))
        })
        .when(ch.is_voice(), |d| {
            let chat = ch.channel_id.clone();
            d.child(action("icons/chat-bubble.svg", Some(Rc::new(move || Act::ChannelChat(chat.clone())))))
        });
    div()
        .id(SharedString::from(format!(
            "chatlist-channel-{}",
            ch.channel_id
        )))
        .role(gpui::Role::Button)
        .when_some(ch.topic.clone().filter(|t| !t.is_empty()), |d, t| d.tip(t))
        .group(group.clone())
        .mx(px(8.))
        .h(px(32.))
        .flex_shrink_0()
        .rounded(px(4.))
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .cursor_pointer()
        .text_color(ink)
        .when(open, |d| d.bg(white_a(0.09)))
        .when(!open, |d| {
            d.hover(|d| d.bg(white_a(0.045)).text_color(c(0xffffff)))
        })
        .on_press({
            let (on, id) = (on.clone(), id.clone());
            move |w, cx| on(Act::Pressed(id.clone()), w, cx)
        })
        .on_click(click(on, move || Act::Channel(id.clone())))
        .on_mouse_down(gpui::MouseButton::Right, {
            let (on, id) = (on.clone(), ch.channel_id.clone());
            move |e, w, cx| {
                cx.stop_propagation();
                on(Act::ChannelMenu(id.clone(), e.position), w, cx)
            }
        })
        // A manager moves channels: dragged onto another's top or bottom half.
        .when(owner, |d| {
            let (above, below) = (ch.channel_id.clone(), ch.channel_id.clone());
            d.relative()
                .on_drag(ChannelDrag { id: ch.channel_id.clone(), name: ch.name.clone().into() }, |d: &ChannelDrag, _, _, cx| {
                    cx.new(|_| DragGhost(d.name.clone()))
                })
                .child(drop_half(true, on, move |d: &ChannelDrag| Act::DropChannel(d.id.clone(), DropAt::Before(above.clone()))))
                .child(drop_half(false, on, move |d: &ChannelDrag| Act::DropChannel(d.id.clone(), DropAt::After(below.clone()))))
        })
        .child(icon(channel_glyph(ch), 18., ink))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(15.))
                .line_height(px(24.))
                .when(unread, |d| d.font_weight(FontWeight::MEDIUM))
                .child(ch.name.clone()),
        )
        .when(pings > 0, |d| d.child(crate::pings::channel_pill(pings)))
        .when(owner || ch.is_voice(), |d| d.child(actions))
}

/// The header's way to unread replies in the channel's threads: there only while some wait.
fn threads_button(on: &OnAct) -> gpui::Stateful<gpui::Div> {
    const SPAN: f32 = 2.4;
    // A slow breath: the light swells and settles around a steady dot.
    let strip = crate::sprite::strip("threads-unread", 2., 24, &crate::sprite::times(SPAN, 20.), SPAN, |t, buf, k| {
        let breath = 0.5 - 0.5 * (t / SPAN * std::f32::consts::TAU).cos();
        crate::sprite::glow(buf, 12. * k, 12. * k, 4. * k, (1.6 + 1.4 * breath) * k, ACCENT, 0.2 + 0.45 * breath);
        crate::sprite::disc(buf, 12. * k, 12. * k, 4. * k, ACCENT, 1.);
    });
    div()
        .id("threads-button")
        .role(gpui::Role::Button)
        .tip(t::thread_list())
        .aria_label(t::thread_list())
        .size(px(40.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded(px(6.))
        .hover(|d| d.bg(white_a(0.045)))
        .on_click(click(on, || Act::Threads))
        .child(icon("ui/comment.svg", 22., c(ICON_MUTED)))
        .child(gpui::img(gpui::ImageSource::Render(strip)).id("threads-unread").absolute().left(px(17.)).top(px(-1.)).size(px(24.)))
}

/// `.chatlist-community-head-alert`: pulses, since noticing a raid late costs the community.
fn raid_pip() -> impl IntoElement {
    const SPAN: f32 = 1.9;
    // Its ring is gone for the last 30% of the beat, so that stretch is one still frame.
    let mut times = crate::sprite::times(SPAN * 0.7, 20.);
    times.push(SPAN * 0.7);
    // A ring, not a box-shadow spread: GPUI keeps a shadow's corner radius as the spread grows.
    // Two device pixels a point: the sidebar has no window to ask, and a 22pt pip shows no loss.
    let strip = crate::sprite::strip("raid-pulse", 2., 22, &times, SPAN, |t, buf, k| {
        let p = t / SPAN;
        if p < 0.7 {
            let e = gpui::ease_out_quint()(p / 0.7);
            crate::sprite::disc(buf, 11. * k, 11. * k, (4. + 7. * e) * k, crate::timeline::DANGER, 0.7 * (1. - e));
        }
        crate::sprite::disc(buf, 11. * k, 11. * k, 4. * k, crate::timeline::DANGER, 1.);
    });
    div().relative().size(px(8.)).flex_shrink_0().child(
        gpui::img(gpui::ImageSource::Render(strip)).id("raid-pulse").absolute().left(px(-7.)).top(px(-7.)).size(px(22.)),
    )
}

/// `#chats` over a Community: its head, then its channels by Category.
pub fn sidebar(
    store: &Store,
    view: &View,
    com: &Community,
    open: Option<&str>,
    raid: bool,
    manage: bool,
    on: &OnAct,
    (voice, on_voice, anchors): (&crate::voice::Voice, &crate::voice::OnAct, &crate::kit::Anchors),
    width: f32,
    slim: bool,
    back: bool,
) -> AnyElement {
    let row = |ch: &Channel| {
        let open = open == Some(ch.channel_id.as_str());
        let row = channel_row(store, ch, open, com.is_owner, on).into_any_element();
        if !ch.is_voice() || (voice.present(&ch.channel_id).is_empty() && voice.joining.as_deref() != Some(ch.channel_id.as_str())) {
            return vec![row];
        }
        let who = crate::voice::members(voice, store, &com.community_id, &ch.channel_id, on_voice, anchors);
        vec![row, who]
    };
    let head = div()
        .id("chatlist-community-head")
        .motion_live()
        .h(px(61.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(12.))
        .bg(c(0x171717))
        .border_b_1()
        .border_color(c(DIVIDER))
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.045)))
        .on_click(click(on, || Act::HeadMenu))
        .on_mouse_down(gpui::MouseButton::Right, {
            let on = on.clone();
            move |_, w, cx| on(Act::HeadMenu, w, cx)
        })
        // `.chatlist-community-head-back`: the slim layout's way to the list with no rail beside it.
        .when(back, |d| {
            d.child(
                div()
                    .id("chatlist-community-head-back")
                    .aria_label(t::slim_back())
                    .w(px(52.))
                    .h_full()
                    .ml(px(-12.))
                    .mr(px(-10.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click({
                        let on = on.clone();
                        move |_, w, cx| {
                            cx.stop_propagation();
                            on(Act::Home, w, cx)
                        }
                    })
                    .child(icon("icons/chevron-left.svg", 22., white_a(0.75))),
            )
        })
        .child(logo(store, &com.community_id, 36., 11.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .truncate()
                        .font_family(RUBIK)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(15.))
                        .line_height(px(18.))
                        .text_color(c(0xffffff))
                        .child(com.name.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(2.5))
                        .text_size(px(12.))
                        .line_height(px(14.))
                        .text_color(white_a(0.42))
                        .child(icon("icons/users-multi.svg", 13., white_a(0.42)))
                        .child(match view.members.len() {
                            _ if view.loading => SharedString::default(),
                            n => t::community_member_count(n),
                        }),
                ),
        )
        .when(raid, |d| d.child(raid_pip()))
        .child(
            div()
                .size(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .child(icon("icons/chevron-down.svg", 19.5, white_a(0.4))),
        );

    let banner = store
        .banner(&com.community_id)
        .filter(|_| !store.hidden_banners.contains(&com.community_id))
        .map(|path| {
            div()
                .id("ws-banner")
                .flex_none()
                .border_b_1()
                .border_color(c(0x1f1f1f))
                .on_mouse_down(gpui::MouseButton::Right, {
                    let on = on.clone();
                    move |e, w, cx| on(Act::BannerMenu(e.position), w, cx)
                })
                .child(match crate::banner::shown(store, &path, width) {
                    Some(image) => gpui::img(image)
                        .w(px(width))
                        .h(px(width * 70. / 238.))
                        .object_fit(gpui::ObjectFit::Cover)
                        .into_any_element(),
                    None => banner_art(path, width).into_any_element(),
                })
        });
    let head = div()
        .flex_none()
        .flex()
        .flex_col()
        .child(head)
        .children(banner);

    let owner = com.is_owner;
    // One child of the scroller per row, so the frame's layout says where each unread row sits.
    let mut items: Vec<AnyElement> = Vec::new();
    let mut targets: Vec<Target> = Vec::new();
    // Space owed above the next child: a group's gap, or the padding that closed the last one.
    let mut gap = 0.;
    let push = |items: &mut Vec<AnyElement>, gap: &mut f32, el: AnyElement| {
        items.push(div().flex_none().pt(px(*gap)).child(el).into_any_element());
    };
    let rows = |items: &mut Vec<AnyElement>, gap: &mut f32, targets: &mut Vec<Target>, inside: &[&Channel]| {
        for (i, ch) in inside.iter().enumerate() {
            if i > 0 {
                *gap = 2.;
            }
            if let Some(ping) = lit(store, ch, open == Some(ch.channel_id.as_str())) {
                targets.push(Target { ix: items.len(), channel: ch.channel_id.clone(), fold: None, ping });
            }
            for el in row(ch) {
                push(items, gap, el);
                *gap = 2.;
            }
        }
        *gap = 2.;
    };
    let loose: Vec<&Channel> = com
        .channels
        .iter()
        .filter(|ch| ch.category_id.is_none() && ch.visible())
        .collect();
    if !loose.is_empty() {
        gap = 10.;
        rows(&mut items, &mut gap, &mut targets, &loose);
    }
    for cat in &com.categories {
        let inside: Vec<&Channel> = com
            .channels
            .iter()
            .filter(|ch| ch.category_id.as_deref() == Some(cat.category_id.as_str()) && ch.visible())
            .collect();
        // Nothing here this member can see, and no way to add any.
        if inside.is_empty() && !manage {
            continue;
        }
        let closed = view.folded.contains(&cat.category_id);
        // A folded Category stands in for the unread channels it hides.
        let hidden = closed
            .then(|| {
                let unread: Vec<(&Channel, bool)> =
                    inside.iter().filter_map(|ch| Some((*ch, lit(store, ch, open == Some(ch.channel_id.as_str()))?))).collect();
                let first = unread.first()?.0.channel_id.clone();
                Some(Target { ix: items.len(), channel: first, fold: Some(cat.category_id.clone()), ping: unread.iter().any(|l| l.1) })
            })
            .flatten();
        let key = cat.category_id.clone();
        let head = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .pt(px(10.))
            .pb(px(4.))
            .px(px(12.))
            .child(
                div()
                    .id(SharedString::from(format!("cat-{}", cat.category_id)))
                    .flex_1()
                    .min_w_0()
                    .h(px(28.))
                    .px(px(4.))
                    .rounded(px(6.))
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .cursor_pointer()
                    .on_click(click(on, move || Act::Fold(key.clone())))
                    .on_mouse_down(gpui::MouseButton::Right, {
                        let (on, id) = (on.clone(), cat.category_id.clone());
                        move |e, w, cx| {
                            cx.stop_propagation();
                            on(Act::CategoryMenu(id.clone(), e.position), w, cx)
                        }
                    })
                    // A manager's heading is the Category's handle, and the top of it for a channel.
                    .when(owner, |d| {
                        let (above, below, into) = (cat.category_id.clone(), cat.category_id.clone(), cat.category_id.clone());
                        let on_into = on.clone();
                        d.relative()
                            .on_drag(CategoryDrag { id: cat.category_id.clone(), name: cat.name.clone().into() }, |d: &CategoryDrag, _, _, cx| {
                                cx.new(|_| DragGhost(d.name.clone()))
                            })
                            .drag_over::<ChannelDrag>(|d, _, _, _| d.bg(white_a(0.09)))
                            .on_drop(move |d: &ChannelDrag, w, cx| on_into(Act::DropChannel(d.id.clone(), DropAt::Into(into.clone())), w, cx))
                            .child(drop_half(true, on, move |d: &CategoryDrag| Act::DropCategory(d.id.clone(), above.clone(), true)))
                            .child(drop_half(false, on, move |d: &CategoryDrag| Act::DropCategory(d.id.clone(), below.clone(), false)))
                    })
                    .child(
                        crate::kit::spaced_cut(cat.name.to_uppercase(), 0.99)
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(11.))
                            .line_height(px(24.))
                            .text_color(c(if hidden.is_some() { 0xcfcfcf } else { LABEL })),
                    )
                    .child(
                        div()
                            .flex_none()
                            .size(px(18.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("icons/chevron-down.svg", 11.7, white_a(0.38)).with_transformation(crate::kit::turn(
                                format!("caret-cat-{}", cat.category_id),
                                closed,
                                -std::f32::consts::FRAC_PI_2,
                                0.15,
                                crate::kit::css_ease(),
                            ))),
                    )
                    .when(hidden.is_some(), |d| d.child(div().flex_none().ml(px(2.)).size(px(6.)).rounded_full().bg(white_a(0.6)))),
            )
            .when(owner, |d| {
                let key = cat.category_id.clone();
                d.child(
                    div()
                        .id(SharedString::from(format!("cat-add-{}", cat.category_id)))
                        .tip(t::community_add_channel_to(cat.name.as_str()))
                        .flex_none()
                        .size(px(22.))
                        .rounded(px(6.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .hover(|d| d.bg(white_a(0.045)))
                        .on_click(click(on, move || Act::AddChannel(key.clone())))
                        .child(icon("icons/plus.svg", 14.3, white_a(0.38))),
                )
            });
        if !items.is_empty() {
            gap += 14.;
        }
        targets.extend(hidden);
        push(&mut items, &mut gap, head.into_any_element());
        gap = 0.;
        if !closed {
            rows(&mut items, &mut gap, &mut targets, &inside);
        }
    }
    if gap > 0. && !items.is_empty() {
        items.push(div().flex_none().h(px(gap)).into_any_element());
    }
    // Wide layouts say this in the empty conversation pane instead.
    if let Some(why) = com.no_channels().filter(|_| slim) {
        items.push(div().flex_none().child(crate::nochannels::view(why, manage, on)).into_any_element());
    }

    let edges = view.edges.get();
    let pill = |down: bool| {
        let lit = if down { edges.below } else { edges.above };
        let shown = crate::kit::ease(
            SharedString::from(if down { "unread-below" } else { "unread-above" }),
            lit.is_some() as u8 as f32,
            0.18,
            crate::kit::css_ease(),
        );
        (shown > 0.).then(|| unread_pill(down, lit.unwrap_or(false), shown, slim, on))
    };
    let (above, below) = (pill(false), pill(true));
    *view.targets.borrow_mut() = targets;
    let watch = {
        let (handle, targets, edges, jump) =
            (view.channels.clone(), view.targets.clone(), view.edges.clone(), view.jump.clone());
        gpui::canvas(
            move |_, window, _| {
                let targets = targets.borrow();
                if let Some(channel) = jump.take() {
                    scroll_to(&handle, &targets, &channel);
                    window.request_slide_frame();
                }
                let now = Edges::measure(&handle, &targets);
                if edges.replace(now) != now {
                    window.request_slide_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0()
    };
    div()
        .w(px(width))
        .flex_shrink_0()
        .h_full()
        .flex()
        .flex_col()
        .when(!slim, |d| d.bg(c(LIST_BG)).border_r_1())
        .border_color(c(DIVIDER))
        .child(head)
        .child(
            div()
                .flex_1()
                .min_h_0()
                .relative()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("community-channels")
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .overflow_y_scroll()
                        .track_scroll(&view.channels)
                        .edge_fade(px(24.))
                        .pb(px(if slim { 16. } else { 8. }))
                        .on_mouse_down(gpui::MouseButton::Right, {
                            let on = on.clone();
                            move |e, w, cx| on(Act::ChannelsMenu(e.position), w, cx)
                        })
                        .children(items),
                )
                .child(watch)
                .children(above)
                .children(below),
        )
        .into_any_element()
}

/// Whether a row shows unread (and whether that includes a ping): what its bold name says.
fn lit(store: &Store, ch: &Channel, open: bool) -> Option<bool> {
    let chat = store.chat(&ch.channel_id)?;
    if open || chat.muted || !store.channel_unread(chat) {
        return None;
    }
    Some(chat.notify < 2 && crate::pings::count(store, chat) > 0)
}

/// An unread channel in the list: the scroller child that shows it, or its folded Category's.
pub struct Target {
    ix: usize,
    channel: String,
    fold: Option<String>,
    ping: bool,
}

/// Unread channels scrolled out of the channel list's view, above and below: `Some(ping)`.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Edges {
    above: Option<bool>,
    below: Option<bool>,
}

/// A row and its gap above: what a scroller child's bottom is measured back from.
const ROW_H: f32 = 32.;
/// Half the list's edge fade: a row's middle past it reads as gone.
const EDGE: f32 = 12.;

/// A target's middle, as scrolled now, and the viewport it is measured against.
fn middle(handle: &gpui::ScrollHandle, t: &Target) -> Option<f32> {
    let b = handle.bounds_for_item(t.ix)?;
    Some(f32::from(b.bottom() + handle.offset().y) - ROW_H / 2.)
}

impl Edges {
    /// From the frame just laid out: a few lookups per unread channel, on a frame the list draws.
    fn measure(handle: &gpui::ScrollHandle, targets: &[Target]) -> Self {
        let view = handle.bounds();
        let mut out = Edges::default();
        if view.size.height <= px(0.) {
            return out;
        }
        let (top, bottom) = (f32::from(view.top()) + EDGE, f32::from(view.bottom()) - EDGE);
        for t in targets {
            let Some(mid) = middle(handle, t) else { continue };
            let side = if mid < top {
                &mut out.above
            } else if mid > bottom {
                &mut out.below
            } else {
                continue;
            };
            *side = Some(side.unwrap_or(false) || t.ping);
        }
        out
    }
}

impl View {
    /// The nearest unread channel out of view that way: its id, and the Category to unfold for it.
    pub fn unread_target(&self, down: bool) -> Option<(String, Option<String>)> {
        let handle = &self.channels;
        let view = handle.bounds();
        let (top, bottom) = (f32::from(view.top()) + EDGE, f32::from(view.bottom()) - EDGE);
        let targets = self.targets.borrow();
        let out = |t: &&Target| middle(handle, t).is_some_and(|m| if down { m > bottom } else { m < top });
        let t = if down { targets.iter().find(out) } else { targets.iter().rev().find(out) }?;
        Some((t.channel.clone(), t.fold.clone()))
    }
}

/// Brings `channel`'s row two fifths down the list, as near as the list's ends allow.
fn scroll_to(handle: &gpui::ScrollHandle, targets: &[Target], channel: &str) {
    let Some(b) = targets.iter().find(|t| t.fold.is_none() && t.channel == channel).and_then(|t| handle.bounds_for_item(t.ix)) else {
        return;
    };
    let view = handle.bounds();
    let row_top = f32::from(b.bottom()) - ROW_H;
    let y = f32::from(view.top()) + f32::from(view.size.height) * 0.4 - row_top;
    let max = f32::from(handle.max_offset().y);
    handle.set_offset(gpui::point(handle.offset().x, px(y.clamp(-max, 0.))));
}

/// The quiet hint at the list's edge that unread channels lie past it; a tap scrolls to the next.
fn unread_pill(down: bool, ping: bool, shown: f32, slim: bool, on: &OnAct) -> impl IntoElement {
    let ink = white_a(0.78);
    let arrow = icon("icons/chevron-down.svg", 12., ink)
        .when(!down, |s| s.with_transformation(gpui::Transformation::rotate(gpui::radians(std::f32::consts::PI))));
    div()
        .absolute()
        .left_0()
        .right_0()
        .map(|d| if down { d.bottom(px(if slim { 18. } else { 10. })) } else { d.top(px(8.)) })
        .flex()
        .justify_center()
        .opacity(shown)
        .child(
            div()
                .id(if down { "community-unread-below" } else { "community-unread-above" })
                .role(gpui::Role::Button)
                .block_mouse_except_scroll()
                .h(px(26.))
                .flex()
                .items_center()
                .gap(px(6.))
                .pl(px(10.))
                .pr(px(12.))
                .rounded_full()
                .border_1()
                .border_color(white_a(0.1))
                .bg(c(0x1a1a1a))
                .shadow(vec![gpui::BoxShadow {
                    color: ca(0, 0, 0, 0.45),
                    offset: gpui::point(px(0.), px(3.)),
                    blur_radius: px(12.),
                    spread_radius: px(0.),
                    inset: false,
                }])
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .text_color(ink)
                .cursor_pointer()
                .hover(|d| d.bg(c(0x222222)).border_color(white_a(0.18)))
                .active(|d| d.opacity(0.75))
                .on_click(click(on, move || Act::UnreadJump(down)))
                .child(div().flex_none().size(px(6.)).rounded_full().bg(if ping { c(PRIMARY) } else { white_a(0.6) }))
                .child(if ping { t::community_unread_mentions() } else { t::community_unread_messages() })
                .child(arrow),
        )
}

/// The conversation header over a channel: its glyph and name, its topic past a hairline,
/// then the menu and the member panel's toggle.
pub fn header(
    ch: &Channel,
    panel: bool,
    probe: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    pins: Option<crate::pins::OnAct>,
    threads: bool,
    topic: Option<AnyElement>,
    on: &OnAct,
) -> impl IntoElement {
    div()
        .h(px(61.))
        .flex_shrink_0()
        .map(|d| crate::theme::chat_header_ground(d, false))
        .flex()
        .items_center()
        .pl(px(20.))
        .pr(px(10.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .mt(px(5.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .min_w_0()
                        .gap(px(8.))
                        .child(icon(channel_glyph(ch), 19., white_a(0.45)).flex_none())
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .font_family(RUBIK)
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(18.72))
                                .line_height(px(24.))
                                .text_color(c(TEXT))
                                .child(ch.name.clone()),
                        ),
                )
                .children(topic.map(|line| {
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .pl(px(12.))
                        .border_l_1()
                        .border_color(white_a(0.15))
                        // As wide as its words, so the room past a short one stays inert.
                        .child(
                            div()
                                .id("channel-topic-open")
                                .role(gpui::Role::Button)
                                .min_w_0()
                                .cursor_pointer()
                                .opacity(0.8)
                                .hover(|d| d.opacity(1.))
                                .on_click(click(on, || Act::Topic))
                                .child(line),
                        )
                })),
        )
        .when(threads, |d| d.child(threads_button(on).relative()))
        .child(crate::search::button(click(on, || Act::Search)))
        .children(pins.map(crate::pins::button))
        .child(
            div()
                .id("chat-menu")
                .tip(t::community_chat_options())
                .relative()
                .size(px(40.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(click(on, || Act::ChatMenu))
                .child(
                    gpui::canvas(move |b, _, _| probe.set(Some(b)), |_, _, _, _| {})
                        .absolute()
                        .size_full(),
                )
                .child(icon("ui/menu-dots.svg", 28., c(ICON_MUTED))),
        )
        .child(
            div()
                .id("details-toggle")
                .tip(if panel { t::community_details_hide() } else { t::community_details_show() })
                .aria_expanded(panel)
                .ml(px(4.))
                .size(px(32.))
                .rounded(px(6.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .text_color(c(ICON_MUTED))
                .hover(|d| d.bg(white_a(0.045)))
                .on_click(click(on, || Act::Panel))
                .child(icon(
                    if panel {
                        "ui/details-toggle-open.svg"
                    } else {
                        "ui/details-toggle.svg"
                    },
                    22.8,
                    c(ICON_MUTED),
                )),
        )
}

/// The slim layout's channel header: the community's face and `#name` centred over the topic,
/// as a DM's is, with the channel's menu, pins and threads.
pub fn slim_header(
    store: &Store,
    com: &Community,
    ch: &Channel,
    probe: Rc<std::cell::Cell<Option<gpui::Bounds<gpui::Pixels>>>>,
    pins: Option<crate::pins::OnAct>,
    threads: bool,
    topic: Option<AnyElement>,
    on: &OnAct,
) -> impl IntoElement {
    // Centred while the name fits, else in the room between Back and the buttons.
    let actions_w = 54. + 40. * (pins.is_some() as u8 + threads as u8) as f32;
    let face = match store.icon(&com.community_id) {
        Some(path) => crate::pic::img_face(path, 22.).object_fit(gpui::ObjectFit::Cover).size(px(22.)).rounded_full().flex_shrink_0().into_any_element(),
        None => img(crate::theme::group_face()).size(px(22.)).rounded_full().flex_shrink_0().into_any_element(),
    };
    div()
        .h(px(61.))
        .flex_shrink_0()
        .relative()
        .map(|d| crate::theme::chat_header_ground(d, false))
        .flex()
        .child(div().flex_1().min_w(px(46.)))
        .child(
            div()
                .id("slim-chat-title")
                .cursor_pointer()
                .on_click(click(on, || Act::Panel))
                .pt(px(if topic.is_some() { 8. } else { 18. }))
                .max_w(gpui::relative(0.6))
                .min_w_0()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .max_w_full()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(face)
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .font_family(RUBIK)
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(18.72))
                                .line_height(px(24.))
                                .text_color(c(TEXT))
                                .child(if ch.is_voice() || ch.is_forum() { ch.name.clone() } else { format!("#{}", ch.name) }),
                        ),
                )
                .children(topic.map(|line| {
                    div()
                        .id("slim-topic-open")
                        .role(gpui::Role::Button)
                        .max_w_full()
                        .opacity(0.8)
                        .on_click({
                            let open = click(on, || Act::Topic);
                            move |e, w, cx| {
                                cx.stop_propagation();
                                open(e, w, cx)
                            }
                        })
                        .child(line)
                })),
        )
        .child(div().flex_1().min_w(px(actions_w)))
        .child(
            div()
                .absolute()
                .right(px(50.))
                .top(px(10.))
                .flex()
                .children(pins.map(crate::pins::button))
                .when(threads, |d| d.child(threads_button(on))),
        )
        .child(
            div()
                .id("chat-menu")
                .absolute()
                .right(px(10.))
                .top(px(10.))
                .size(px(40.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .on_click(click(on, || Act::ChatMenu))
                .child(gpui::canvas(move |b, _, _| probe.set(Some(b)), |_, _, _, _| {}).absolute().size_full())
                .child(icon("ui/menu-dots.svg", 28., c(ICON_MUTED))),
        )
}

/// The roster's search: `body.ws`'s slim pill, else the boxed field.
pub fn member_search_look(slim: bool) -> crate::composer::Look {
    crate::composer::Look {
        family: INTER,
        weight: FontWeight::MEDIUM,
        size: px(if slim { 16. } else { 13. }),
        line_height: px(if slim { 20. } else { 16. }),
        color: c(0xffffff),
        placeholder: c(0x757575),
        ..Default::default()
    }
}

fn status_line(text: &str) -> AnyElement {
    let slim = crate::theme::is_slim();
    let look = if slim {
        crate::inline::Look::new(INTER, 12., 16.2, white_a(0.38))
    } else {
        crate::inline::Look::new(INTER, 11.5, 15.5, white_a(0.38))
    };
    crate::inline::inline(crate::preview::atoms(text, usize::MAX, &look), look)
        .single_line()
        .held()
        .into_any_element()
}

/// A roster row drawn again only when the roster's data changes: a hover or a scroll replays it.
fn keyed_member_row(
    shared: &std::rc::Rc<std::cell::RefCell<Store>>,
    cid: &str,
    npub: &str,
    owner: bool,
    colour: Option<u32>,
    unlisted: Option<&str>,
    on: &OnAct,
    anchors: &crate::kit::Anchors,
) -> impl IntoElement {
    use std::hash::{Hash, Hasher};
    let slim = crate::theme::is_slim();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (owner, colour, unlisted, slim).hash(&mut h);
    let id = gpui::ElementId::Name(SharedString::from(format!("member-row-{npub}")));
    let style = gpui::StyleRefinement::default().w_full().h(px(if slim { 46. } else { 40. }));
    let (shared, cid, npub, unlisted, on, anchors) =
        (shared.clone(), cid.to_string(), npub.to_string(), unlisted.map(str::to_string), on.clone(), anchors.clone());
    gpui::keyed(id, h.finish(), style, move |_, _| {
        gpui::draw_stats::probe("roster_row", std::time::Duration::ZERO);
        member_row(&shared.borrow(), &cid, &npub, owner, colour, unlisted.as_deref(), &on, &anchors).into_any_element()
    })
}

fn member_row(store: &Store, cid: &str, npub: &str, owner: bool, colour: Option<u32>, unlisted: Option<&str>, on: &OnAct, anchors: &crate::kit::Anchors) -> impl IntoElement {
    let (activity, status) = match crate::presence::headline(store, npub) {
        Ok(doing) => (Some(doing), None),
        Err(status) => (None, Some(status).filter(|t| !t.is_empty())),
    };
    let gaming = store.presence.get(npub).is_some_and(crate::presence::playing);
    let key = SharedString::from(format!("roster:{npub}"));
    let (tap, k, n) = (on.clone(), key.clone(), npub.to_string());
    let (menu, m) = (on.clone(), npub.to_string());
    // Phone widths keep the base roster row; `body.ws` tightens it around a larger avatar.
    let slim = crate::theme::is_slim();
    div()
        .id(SharedString::from(format!("member-{npub}")))
        .motion_host()
        .h(px(if slim { 46. } else { 40. }))
        .rounded(px(6.))
        .flex()
        .items_center()
        .px(px(if slim { 10. } else { 8. }))
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.045)))
        .on_click(move |_, w, cx| tap(Act::Member(n.clone(), k.clone()), w, cx))
        .on_mouse_down(gpui::MouseButton::Right, move |e, w, cx| {
            cx.stop_propagation();
            menu(Act::MemberMenu(m.clone(), e.position), w, cx)
        })
        .child(
            div()
                .relative()
                .child(crate::presence::avatar_on(store, npub, if slim { 25. } else { 32. }, 0x070707))
                .child(crate::kit::anchor(anchors, key)),
        )
        .child(
            div()
                .ml(px(if slim { 10. } else { 12. }))
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(
                            div()
                                .truncate()
                                .font_weight(if slim { FontWeight::NORMAL } else { FontWeight::SEMIBOLD })
                                .text_size(px(14.))
                                .line_height(px(if slim { 24. } else { 18. }))
                                .text_color(c(colour.unwrap_or(0xf7f4f4)))
                                .child(store.name_in(npub, Some(cid))),
                        )
                        .when(owner, |d| {
                            d.child(
                                div()
                                    .id("rank")
                                    .ml(px(5.))
                                    .flex()
                                    .tip(t::community_owner())
                                    .child(icon("icons/crown.svg", 15., c(OWNER))),
                            )
                        })
                        .when(store.profiles.get(npub).is_some_and(|p| p.bot) && !store.stream_hidden(npub), |d| {
                            d.child(
                                div()
                                    .id("bot")
                                    .flex()
                                    .tip(t::community_bot())
                                    .child(svg().path("icons/bot.svg").size(px(14.)).flex_shrink_0().text_color(c(0x5b6060))),
                            )
                        })
                        .children(crate::timeline::timeout_mark(store, Some(cid), npub))
                        .children(unlisted.map(|why| {
                            let label = if why == "departed" { t::community_departed() } else { t::community_unannounced() };
                            let (tap, why) = (on.clone(), why.to_string());
                            div()
                                .id("unlisted")
                                .flex()
                                .p(px(8.))
                                .m(px(-8.))
                                .cursor_pointer()
                                .tip(label)
                                .on_click(move |_, w, cx| {
                                    cx.stop_propagation();
                                    tap(Act::Unlisted(why.clone()), w, cx)
                                })
                                .child(icon("icons/vector_warning.svg", 14., c(0xfbbf24)))
                        })),
                )
                .children(status.map(|s| {
                    div()
                        .truncate()
                        .text_size(px(if slim { 12. } else { 11.5 }))
                        .line_height(px(if slim { 16.2 } else { 15.5 }))
                        .text_color(white_a(0.38))
                        .child(if crate::profile::status_has_emoji(store, npub) {
                            let look = if slim {
                                crate::inline::Look::new(INTER, 12., 16.2, white_a(0.38))
                            } else {
                                crate::inline::Look::new(INTER, 11.5, 15.5, white_a(0.38))
                            };
                            crate::profile::status(store, npub, look).held().into_any_element()
                        } else {
                            status_line(&s)
                        })
                }))
                .children(activity.map(|(icon, line)| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .min_w_0()
                        .text_size(px(if slim { 12. } else { 11.5 }))
                        .line_height(px(if slim { 16.2 } else { 15.5 }))
                        .text_color(if gaming { c(ACCENT) } else { white_a(0.38) })
                        .child(icon.el(12., if gaming { c(ACCENT) } else { white_a(0.45) }))
                        .child(div().truncate().child(line))
                })),
        )
}

/// Members listed above the messages while the pane searches.
const MINI_MEMBERS: usize = 5;

/// What [`roster`] derives from the members, their names and the role graph, kept so a render
/// reads it rather than sorting a roster of thousands again. `VECTOR_ROSTER_CACHE=0` sorts
/// every time.
#[derive(Default)]
pub struct RosterCache(std::cell::RefCell<Option<(u64, Rc<Sorted>)>>);

/// The members a roster shows, sorted, and its sections with the members in each (indices into
/// `everyone`).
pub struct Sorted {
    everyone: Vec<String>,
    sections: Vec<(SharedString, Label, Vec<u32>)>,
}

/// A section's title: a role's own name, or one the app names (read at render, so a change of
/// language needs no rebuild).
enum Label {
    Role(String),
    Admin,
    Members,
}

static ROSTER_CACHE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("VECTOR_ROSTER_CACHE").as_deref() != Ok("0"));

/// Everything the sort and sections read: a change to any of them rebuilds the cache.
fn roster_key(store: &Store, open: &str, view: &View, com: &Community, query: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (view.members.seq(), view.admins.seq(), view.unlisted.seq()).hash(&mut h);
    (store.profiles.seq(), store.nicknames.seq(), store.role_graphs.seq(), store.streamer.on).hash(&mut h);
    (&store.my_npub, &com.community_id, &com.owner_npub, query).hash(&mut h);
    // A Private Channel scopes the roster to its readers.
    com.channel(open).filter(|ch| ch.private).map(|ch| &ch.channel_id).hash(&mut h);
    h.finish()
}

/// The roster's sections, filtered by the search, by rank, or why there are none.
pub fn roster<E: ParentElement>(
    d: E,
    store: &Store,
    shared: &std::rc::Rc<std::cell::RefCell<Store>>,
    open: &str,
    view: &View,
    com: &Community,
    on: &OnAct,
    anchors: &crate::kit::Anchors,
    visible: Option<(f32, f32)>,
    cx: &App,
) -> E {
    let finding = !view.search.read(cx).text().trim().is_empty();
    let query = view.find.parsed.words.trim().to_lowercase();
    let owner = com.owner_npub.as_deref();
    let matches = |n: &&String| {
        query.is_empty()
            || store
                .name_in(n, Some(&com.community_id))
                .to_lowercase()
                .contains(&query)
            || n.contains(&query)
    };
    let is_admin = |n: &str| owner == Some(n) || view.admins.iter().any(|a| a == n);
    let graph = store.role_graphs.get(&com.community_id);
    // A Private Channel lists only who may read it; unscoped until the graph lands.
    let scope = graph
        .zip(com.channel(open).filter(|ch| ch.private))
        .map(|(g, ch)| g.readers(&ch.channel_id.to_ascii_lowercase(), owner));
    let everyone = || {
        view.members
            .iter()
            .chain(view.unlisted.keys().filter(|n| !view.members.contains(n)))
            .filter(|n| scope.as_ref().is_none_or(|s| s.contains(n.as_str())))
    };
    let named = |n: &str| {
        store.profiles.get(n).is_some_and(|p| !p.name.is_empty() || !p.display_name.is_empty())
            || store.nicknames.get(&com.community_id).is_some_and(|k| k.contains_key(n))
    };
    // Owner, then admins, then members; names A to Z and bare keys last, the same in every channel.
    let key = |n: &&String| {
        let tier = if owner == Some(n.as_str()) { 0 } else if is_admin(n) { 1 } else { 2 };
        let unnamed = !store.stream_hidden(n) && !named(n);
        (tier, unnamed, store.name_in(n, Some(&com.community_id)).to_lowercase())
    };
    let build = || {
        let mut everyone: Vec<&String> = everyone().filter(matches).collect();
        everyone.sort_by_cached_key(key);
        let mut order: Vec<(String, Label)> = Vec::new();
        if let Some(g) = graph {
            let mut heads: Vec<&GraphRole> = g.roles.iter().filter(|r| g.heads(r)).collect();
            heads.sort_by_key(|r| r.position);
            order.extend(heads.into_iter().map(|r| (format!("sec-role:{}", r.id), Label::Role(r.name.clone()))));
        }
        if order.is_empty() && !graph.is_some_and(|g| g.activated) {
            order.push(("sec-admin".into(), Label::Admin));
        }
        order.push(("sec-members".into(), Label::Members));
        let at: std::collections::HashMap<&str, usize> = order.iter().enumerate().map(|(i, (k, _))| (k.as_str(), i)).collect();
        let (admin, members) = (at.get("sec-admin").copied(), order.len() - 1);
        let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); order.len()];
        for (i, n) in everyone.iter().enumerate() {
            // A role the graph no longer defines must not drop its holder off the roster.
            let ix = match graph.and_then(|g| g.highest(n, |r| g.heads(r))) {
                Some(r) => order.iter().position(|(k, _)| k.strip_prefix("sec-role:") == Some(r.id.as_str())).unwrap_or(members),
                None if is_admin(n) => admin.unwrap_or(members),
                None => members,
            };
            buckets[ix].push(i as u32);
        }
        Sorted {
            everyone: everyone.into_iter().cloned().collect(),
            sections: order.into_iter().zip(buckets).map(|((k, l), b)| (SharedString::from(k), l, b)).collect(),
        }
    };
    let probe = gpui::draw_stats::probe_start();
    let sorted = if *ROSTER_CACHE {
        let key = roster_key(store, open, view, com, &query);
        let mut cache = view.sorted.0.borrow_mut();
        match cache.as_ref() {
            Some((k, sorted)) if *k == key => sorted.clone(),
            _ => {
                let sorted = Rc::new(build());
                *cache = Some((key, sorted.clone()));
                sorted
            }
        }
    } else {
        Rc::new(build())
    };
    gpui::draw_stats::probe_since("roster_sort", probe);
    let everyone: Vec<&String> = sorted.everyone.iter().collect();
    if finding {
        let colour = |n: &str| graph.filter(|g| g.activated).and_then(|g| g.highest(n, |r| r.color != 0)).map(|r| r.color);
        let people = if query.is_empty() || !view.find.parsed.tokens.is_empty() { Vec::new() } else { everyone };
        let rows = people
            .iter()
            .take(MINI_MEMBERS)
            .map(|n| member_row(store, &com.community_id, n, owner == Some(n.as_str()), colour(n), view.unlisted.get(n.as_str()).map(String::as_str), on, anchors).into_any_element())
            .collect();
        let find: crate::search::OnAct = {
            let on = on.clone();
            Rc::new(move |a, w, cx| on(Act::Find(a), w, cx))
        };
        return d.children(crate::search::mini(&view.find, store, open, rows, people.len(), &find));
    }
    let order: Vec<(String, String)> = sorted
        .sections
        .iter()
        .map(|(k, l, _)| {
            let label = match l {
                Label::Role(name) => name.clone(),
                Label::Admin => t::community_section_admin().into(),
                Label::Members => t::community_section_members().into(),
            };
            (k.to_string(), label)
        })
        .collect();
    let buckets: Vec<Vec<&String>> = sorted.sections.iter().map(|(_, _, b)| b.iter().map(|&i| &sorted.everyone[i as usize]).collect()).collect();
    let colour = |n: &str| graph.filter(|g| g.activated).and_then(|g| g.highest(n, |r| r.color != 0)).map(|r| r.color);
    // Rows outside the viewport (plus a screen of slack) are spacers: a big roster otherwise
    // rebuilds and lays out every member on each frame.
    let row_h = if crate::theme::is_slim() { 46. } else { 40. };
    let top = std::cell::Cell::new(0f32);
    let section = |key: String, label: String, list: Vec<&String>| {
        let closed = view.folded.contains(&key);
        let rows_at = top.get() + if top.get() > 0. { 12. } else { 0. } + 36.;
        if !list.is_empty() {
            top.set(rows_at + if closed { 0. } else { list.len() as f32 * row_h });
        }
        let (skip, take) = match visible {
            Some((from, height)) => {
                let lo = ((from - height - rows_at) / row_h).floor().max(0.) as usize;
                let hi = ((from + 2. * height - rows_at) / row_h).ceil().max(0.) as usize;
                (lo.min(list.len()), hi.min(list.len()).saturating_sub(lo.min(list.len())))
            }
            None => (0, list.len()),
        };
        let after = list.len() - skip - take;
        (!list.is_empty()).then(|| {
            div()
                .child(
                    div()
                        .id(SharedString::from(key.clone()))
                        .h(px(36.))
                        .rounded(px(6.))
                        .flex()
                        .items_start()
                        .pt(px(4.))
                        .px(px(if crate::theme::is_slim() { 6. } else { 8. }))
                        .gap(px(6.))
                        .cursor_pointer()
                        .on_click(click(on, { let key = key.clone(); move || Act::Fold(key.clone()) }))
                        .on_mouse_down(gpui::MouseButton::Right, {
                            let (on, key) = (on.clone(), key.clone());
                            move |e, w, cx| {
                                cx.stop_propagation();
                                on(Act::SectionMenu(key.clone(), e.position), w, cx)
                            }
                        })
                        .child(
                            crate::kit::spaced_cut(label.to_uppercase(), 0.99)
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(11.))
                                .line_height(px(24.))
                                .text_color(c(LABEL)),
                        )
                        .child(
                            div()
                                .flex_none()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(11.))
                                .line_height(px(24.))
                                .text_color(white_a(0.32))
                                .child(list.iter().filter(|n| !view.unlisted.contains_key(n.as_str())).count().to_string()),
                        )
                        .child(
                            div()
                                .flex_none()
                                .ml_auto()
                                .w(px(16.))
                                .h(px(24.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon("icons/chevron-down.svg", 10.4, white_a(0.32)).with_transformation(crate::kit::turn(
                                    format!("caret-{key}"),
                                    closed,
                                    -std::f32::consts::FRAC_PI_2,
                                    0.15,
                                    crate::kit::css_ease(),
                                ))),
                        ),
                )
                .when(!closed, |d| {
                    d.when(skip > 0, |d| d.child(div().h(px(skip as f32 * row_h))))
                        .children(list.into_iter().skip(skip).take(take).map(|n| {
                            keyed_member_row(shared, &com.community_id, n, owner == Some(n.as_str()), colour(n), view.unlisted.get(n.as_str()).map(String::as_str), on, anchors)
                        }))
                        .when(after > 0, |d| d.child(div().h(px(after as f32 * row_h))))
                })
        })
    };
    let sections: Vec<_> = order
        .into_iter()
        .zip(buckets)
        .filter_map(|((key, label), list)| section(key, label, list))
        .enumerate()
        .map(|(i, s)| s.when(i > 0, |d| d.mt(px(12.))))
        .collect();
    if !sections.is_empty() {
        return d.children(sections);
    }
    let (text, italic) = match (view.loading, query.is_empty()) {
        (true, true) => (t::community_members_loading(), false),
        (_, true) => (t::community_members_quiet(), true),
        _ => (t::community_members_no_matches(), true),
    };
    d.child(
        div()
            .mt(px(16.))
            .p(px(14.))
            .text_center()
            .text_size(if italic { px(16.) } else { px(12.5) })
            .line_height(px(if italic { 24. } else { 18. }))
            .text_color(c(TEXT))
            .opacity(if italic { 0.5 } else { 0.4 })
            .when(italic, |d| d.italic())
            .child(text),
    )
}

/// Rows past the window's height a first frame builds, before the roster knows its own.
const UNLAID_SLACK: f32 = 120.;
/// `VECTOR_WINDOWED_ROSTER=0` builds the whole roster until its first layout.
static WINDOWED_ROSTER: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var("VECTOR_WINDOWED_ROSTER").as_deref() != Ok("0"));

/// `#group-overview`: the search over the roster.
pub fn members_panel(
    store: &Store,
    shared: &std::rc::Rc<std::cell::RefCell<Store>>,
    open: &str,
    view: &View,
    com: &Community,
    on: &OnAct,
    anchors: &crate::kit::Anchors,
    viewport_h: f32,
    cx: &App,
) -> impl IntoElement {
    div()
        .id("group-overview")
        .w(px(240.))
        .flex_shrink_0()
        .h_full()
        .flex()
        .flex_col()
        .bg(c(0x070707))
        .border_l_1()
        .border_color(c(DIVIDER))
        .child(
            div()
                .h(px(61.))
                .flex_shrink_0()
                .map(|d| crate::theme::chat_header_ground(d, false))
                .flex()
                .items_center()
                .px(px(14.))
                .child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(32.))
                        .rounded_full()
                        .border_1()
                        .border_color(c(DIVIDER))
                        .flex()
                        .items_center()
                        .pl(px(37.))
                        .pr(px(12.))
                        .child(
                            icon("icons/search.svg", 16., white_a(0.4))
                                .absolute()
                                .left(px(13.))
                                .top(px(7.)),
                        )
                        .child(div().flex_1().min_w_0().child(view.search.clone())),
                ),
        )
        .child(
            div()
                .id("member-roster")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&view.scroll)
                .px(px(8.))
                .map(|d| {
                    let height = f32::from(view.scroll.bounds().size.height);
                    let from = -f32::from(view.scroll.offset().y);
                    // Before its first layout, a roster at the top builds the window's height of rows
                    // and a little more, not every member: the window below reaches twice `height`.
                    let visible = if height > 0. {
                        Some((from, height))
                    } else {
                        (*WINDOWED_ROSTER && from == 0.).then_some((0., (viewport_h + UNLAID_SLACK) / 2.))
                    };
                    let probe = gpui::draw_stats::probe_start();
                    let d = roster(d, store, shared, open, view, com, on, anchors, visible, cx);
                    gpui::draw_stats::probe_since("roster_build", probe);
                    d
                }),
        )
}

/// An author's name colour in a channel: their topmost coloured role, on the new roles.
pub fn author_colour(store: &Store, chat_id: &str, npub: &str) -> Option<u32> {
    let g = store.role_graphs.get(&store.community_of(chat_id)?.community_id)?;
    g.activated.then(|| g.highest(npub, |r| r.color != 0)).flatten().map(|r| r.color)
}

/// The Owner chip after an author's name in a channel; on the new roles the name's colour stands instead.
pub fn author_badge(store: &Store, chat_id: &str, npub: &str) -> Option<AnyElement> {
    let com = store.community_of(chat_id)?;
    if store.role_graphs.get(&com.community_id).is_some_and(|g| g.activated) {
        return None;
    }
    let owner = com.owner_npub.as_deref() == Some(npub);
    owner.then(|| {
        crate::kit::spaced(t::community_owner().to_uppercase(), 0.5)
            .flex_shrink_0()
            .pt(crate::scale::chat_px(2.75))
            .pb(crate::scale::chat_px(1.25))
            .px(crate::scale::chat_px(5.))
            .rounded(crate::scale::chat_px(3.))
            .bg(c(OWNER))
            .font_family(RUBIK)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(crate::scale::chat_px(9.))
            .line_height(crate::scale::chat_px(9.))
            .text_color(c(0x000000))
            .into_any_element()
    })
}

type Click = Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static>;

/// A stranger's logo is theirs to choose, so it shows only from someone known.
fn invite_logo(store: &Store, inv: &crate::data::Invite, size: f32, radius: f32) -> AnyElement {
    if store.knows(&inv.inviter) {
        return logo(store, &inv.community_id, size, radius).into_any_element();
    }
    img(crate::theme::group_face())
        .size(px(size))
        .rounded(px(radius))
        .flex_shrink_0()
        .into_any_element()
}

/// `InviteRow.svelte`: a pending invite, shaped like the Community row it becomes.
pub fn invite_row(
    store: &Store,
    inv: &crate::data::Invite,
    open: Click,
    accept: Click,
    decline: Click,
) -> impl IntoElement {
    let button = |id: String, icon_path: &'static str, tip: SharedString, ink: gpui::Hsla, on: Click| {
        div()
            .id(SharedString::from(id))
            .tip(tip)
            .size(px(28.))
            .flex_shrink_0()
            .rounded_full()
            .border_2()
            .border_color(ink)
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|d| d.bg(white_a(0.04)))
            .on_click(move |e, w, cx| {
                cx.stop_propagation();
                on(e, w, cx)
            })
            .child(svg().path(icon_path).size(px(16.)).text_color(ink))
    };
    div()
        .id(SharedString::from(format!(
            "community-invite-{}",
            inv.community_id
        )))
        .mx(px(7.))
        .mb(px(4.))
        .h(px(50.))
        .flex_shrink_0()
        .bg(white_a(0.05))
        .flex()
        .items_center()
        .pl(px(5.))
        .pr(px(15.))
        .cursor_pointer()
        .on_click(open)
        .child(invite_logo(store, inv, 40., 7.56))
        .child(
            div()
                .w(px(99.))
                .flex_shrink_0()
                .pl(px(10.))
                .flex()
                .flex_col()
                .font_family(RUBIK)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(px(15.))
                                .line_height(px(20.))
                                .text_color(c(0xffffff))
                                .child(inv.name.clone()),
                        )
                        .child(
                            svg()
                                .path("icons/users-multi.svg")
                                .size(px(14.))
                                .flex_shrink_0()
                                .text_color(white_a(0.55)),
                        ),
                )
                .child(
                    div()
                        .mt(px(-4.))
                        .truncate()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(white_a(0.85))
                        .child(t::community_invite_card()),
                ),
        )
        .child(
            div()
                .ml_auto()
                .flex()
                .gap(px(8.))
                .child(button(
                    format!("invite-accept-{}", inv.community_id),
                    "icons/check.svg",
                    t::community_invite_accept(),
                    c(ACCENT),
                    accept,
                ))
                .child(button(
                    format!("invite-decline-{}", inv.community_id),
                    "icons/x.svg",
                    t::community_invite_decline(),
                    c(crate::timeline::DANGER),
                    decline,
                )),
        )
}

/// `InviteDetails.svelte`: who sent a pending invite, when, and until when.
pub fn invite_details(
    store: &Store,
    inv: &crate::data::Invite,
    close: Click,
    accept: Click,
    decline: Click,
) -> impl IntoElement {
    let now = (store.now_ms() / 1000) as i64;
    let person = |npub: &String| {
        div()
            .id(SharedString::from(format!("invite-person-{npub}")))
            .tip(npub.clone())
            .flex()
            .items_center()
            .gap(px(8.))
            .min_w_0()
            .child(crate::ui::avatar(store, npub, 22.))
            .child(div().truncate().child(store.name(npub)))
    };
    let owner = inv
        .owner
        .as_deref()
        .and_then(|h| nostr_sdk::prelude::PublicKey::from_hex(h).ok())
        .and_then(|k| nostr_sdk::prelude::ToBech32::to_bech32(&k).ok())
        .filter(|o| *o != inv.inviter);
    let sent = if inv.sent_at > 0 {
        (t::community_invite_sent(), inv.sent_at)
    } else {
        (t::community_invite_received(), inv.received_at)
    };
    let row = |first: bool, label: SharedString, value: AnyElement| {
        div()
            .h(px(42.))
            .px(px(14.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .when(!first, |d| {
                d.h(px(43.)).border_t_1().border_color(c(0x1e1e1e))
            })
            .text_size(px(14.))
            .line_height(px(24.))
            .text_color(c(0xe8e8e8))
            .child(div().flex_shrink_0().text_color(white_a(0.5)).child(label))
            .child(value)
    };
    let button = |id: &'static str, label: SharedString, primary: bool, on: Click| {
        div()
            .id(id)
            .flex_1()
            .h(px(42.))
            .rounded(px(8.))
            .border_1()
            .flex()
            .items_center()
            .justify_center()
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(16.))
            .cursor_pointer()
            .hover(|d| d.opacity(0.85))
            .map(|d| {
                if primary {
                    d.border_color(gpui::transparent_black())
                        .bg(c(ACCENT))
                        .text_color(c(0x000000))
                } else {
                    d.border_color(c(crate::timeline::DANGER))
                        .text_color(c(0xffffff))
                }
            })
            .on_click(on)
            .child(label)
    };
    let card = div()
        .id("invite-details")
        .w_full()
        .max_w(px(422.))
        .p(px(21.))
        .rounded(px(16.))
        .border_1()
        .border_color(c(0x262626))
        .bg(ca(20, 20, 20, 0.95))
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.4),
            offset: gpui::point(px(0.), px(8.)),
            blur_radius: px(32.),
            spread_radius: px(0.),
            inset: false,
        }])
        .on_click(|_, _, cx| cx.stop_propagation())
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .child(invite_logo(store, inv, 72., 36.))
                .child(
                    div()
                        .mt(px(12.))
                        .max_w_full()
                        .truncate()
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(20.))
                        .line_height(px(24.))
                        .text_color(c(0xffffff))
                        .child(inv.name.clone()),
                )
                .child(
                    div()
                        .mt(px(4.))
                        .text_size(px(13.))
                        .line_height(px(24.))
                        .text_color(white_a(0.5))
                        .child(t::community_invite_card()),
                ),
        )
        .child(
            div()
                .mt(px(15.))
                .rounded(px(12.))
                .border_1()
                .border_color(c(0x262626))
                .flex()
                .flex_col()
                .child(row(true, t::community_invite_from(), person(&inv.inviter).into_any_element()))
                .children(owner.map(|o| row(false, t::community_invite_owner(), person(&o).into_any_element())))
                .child(row(
                    false,
                    sent.0,
                    div()
                        .id("invite-sent")
                        .tip(crate::texttime::full(sent.1, false))
                        .child(crate::util::relative_time(sent.1, now))
                        .into_any_element(),
                ))
                .child(row(
                    false,
                    t::community_invite_expires(),
                    div()
                        .id("invite-ends")
                        .tip(crate::texttime::full(inv.ends_at, false))
                        .child(crate::util::relative_time(inv.ends_at, now))
                        .into_any_element(),
                )),
        )
        .child(
            div()
                .mt(px(25.))
                .flex()
                .gap(px(10.))
                .child(button("invite-decline", t::community_invite_decline_short(), false, decline))
                .child(button("invite-accept", t::community_invite_accept_short(), true, accept)),
        );
    gpui::deferred(
        div()
            .id("invite-details-overlay")
            .absolute()
            .inset_0()
            .bg(ca(0, 0, 0, 0.85))
            .occlude()
            .on_click(close)
            .child(crate::kit::stage("invite-details-stage", 19., crate::kit::pop("pop-dialog", card, 160))),
    )
    .with_priority(13)
}

#[cfg(test)]
mod tests {
    use super::Graph;

    fn graph(activated: bool) -> Graph {
        Graph::parse(&serde_json::json!({
            "activated": activated,
            "roles": [
                {"role_id": "core", "name": "Core", "position": 1, "color": 0x59fcb3, "channel_id": null, "display": true},
                {"role_id": "art", "name": "Art", "position": 3, "color": 0xffb35c, "channel_id": "ABCD", "display": false},
                {"role_id": "mod", "name": "Mods", "position": 2, "color": 0, "channel_id": null, "display": true},
            ],
            "grants": [
                {"npub": "a", "role_ids": ["art", "core"]},
                {"npub": "b", "role_ids": ["mod", "art"]},
                {"npub": "c", "role_ids": ["art"]},
            ],
            "readers": {"ABCD": ["b"]},
        }))
    }

    #[test]
    fn highest_role_picks_the_lowest_position() {
        let g = graph(true);
        assert_eq!(g.highest("a", |r| g.heads(r)).map(|r| r.id.as_str()), Some("core"));
        assert_eq!(g.highest("b", |r| g.heads(r)).map(|r| r.id.as_str()), Some("mod"));
        assert!(g.highest("c", |r| g.heads(r)).is_none());
        // A colourless role passes its colour down to the next one.
        assert_eq!(g.highest("b", |r| r.color != 0).map(|r| r.color), Some(0xffb35c));
    }

    #[test]
    fn private_readers_follow_the_roles_in_use() {
        let owner = Some("o");
        let new = graph(true).readers("abcd", owner);
        assert_eq!(new, ["o", "b"].iter().map(|s| s.to_string()).collect());
        let old = graph(false).readers("abcd", owner);
        assert_eq!(old, ["o", "a", "b", "c"].iter().map(|s| s.to_string()).collect());
        // The old roles head a section with every role, shown separately or not.
        let g = graph(false);
        assert_eq!(g.highest("c", |r| g.heads(r)).map(|r| r.id.as_str()), Some("art"));
    }
}

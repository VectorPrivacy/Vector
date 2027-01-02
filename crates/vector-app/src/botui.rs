//! A bot's embeds and components under its message, drawn like Discord's, and the private
//! answers it gave this member.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px, svg};
use vector_core::components::{ButtonStyle, CollapsibleItem, Component, Components, Embed, Emoji, EntityKind, MenuGroup, MenuItemStyle, Spacing, ThumbnailSize, Wire};
use vector_core::types::Message;

use crate::inline::{Look, OnClick};
use crate::kit::Tipped as _;
use crate::media::Linked;
use crate::pic::img;
use crate::theme::*;
use crate::timeline::{Act, Ctx};

const EMBED_W: f32 = 520.;
const THUMB: f32 = 80.;
const GREY_BAR: u32 = 0x4e5058;

/// What a member did to a bot's component.
#[derive(Clone)]
pub enum BotAct {
    /// A button pressed or a menu picked, on the message or on private answer `eph`.
    Press { eph: Option<String>, custom_id: Box<str>, component_type: u8, values: Vec<String> },
    Link(String),
    /// A dropdown opened, or closed when it already was.
    Menu { eph: Option<String>, custom_id: Box<str> },
    /// An option of the open dropdown: sent at once from a single pick, toggled in a multiple one.
    MenuPick(String),
    MenuDone,
    /// A collapsible's row opened or closed, on this screen alone.
    Fold { eph: Option<String>, row: Box<str> },
    /// Load the message's pictures straight from their hosts.
    LoadPictures,
    Dismiss(String),
}

/// A private answer, held in memory only.
#[derive(Clone)]
pub struct Eph {
    pub id: String,
    pub bot: String,
    pub content: String,
    pub wire: Option<Wire>,
    /// The private command this answers, as the member typed it.
    pub command: Option<SharedString>,
    /// Still waiting on the bot.
    pub waiting: bool,
    pub failed: Option<SharedString>,
}

impl Eph {
    pub fn answer(id: String, bot: String, content: String, wire: Option<Wire>) -> Self {
        Eph { id, bot, content, wire, command: None, waiting: false, failed: None }
    }
}

/// What the timeline needs to draw bot components beyond the messages.
#[derive(Clone, Default)]
pub struct State {
    /// Presses awaiting their answer, by message and component.
    pub pending: HashSet<(String, Box<str>)>,
    pub failed: HashMap<String, SharedString>,
    /// Private answers, under the message they answer.
    pub ephemeral: HashMap<String, Vec<Eph>>,
    /// Messages whose pictures the member chose to load directly.
    pub shown: HashSet<String>,
    /// The media proxy or an anonymity network fetches bot pictures, so they load on sight.
    pub proxied: bool,
    pub probed: Option<web_time::Instant>,
    /// The open dropdown: where it sits, which one, and what is picked so far.
    pub menu: Option<(String, Box<str>, Vec<String>)>,
    /// Numbers private commands awaiting their answer.
    pub runs: u64,
    /// Collapsible rows the member turned from how they arrived, by message (or private answer).
    pub folds: HashSet<(String, Box<str>)>,
}

impl State {
    /// Private answers and notes go when their chat closes.
    pub fn forget_chat(&mut self) {
        self.ephemeral.clear();
        self.failed.clear();
        self.menu = None;
        self.folds.clear();
    }
}

thread_local! {
    /// Decoded trees by their bytes: a row redraws far more often than its message changes.
    static TREES: RefCell<HashMap<Box<[u8]>, Rc<Components>>> = RefCell::new(HashMap::new());
}

const TREES_MAX: usize = 256;

pub fn tree(wire: &Wire) -> Rc<Components> {
    TREES.with(|t| {
        let mut t = t.borrow_mut();
        if let Some(c) = t.get(wire.bytes()) {
            return c.clone();
        }
        if t.len() >= TREES_MAX {
            t.clear();
        }
        let c = Rc::new(wire.tree());
        t.insert(wire.bytes().into(), c.clone());
        c
    })
}

/// A text-less bot message's line in the chat list: its first title or text.
pub fn snippet(wire: &Wire) -> Option<String> {
    fn text(c: &Component) -> Option<&str> {
        match c {
            Component::TextDisplay { content, .. } => Some(content),
            Component::Container { components, .. } | Component::Section { components, .. } => components.iter().find_map(text),
            Component::Collapsible { items, .. } => items.first().map(|i| &*i.label),
            _ => None,
        }
    }
    let t = tree(wire);
    let first = t.embeds.iter().find_map(|e| e.title.as_deref().or(e.description.as_deref())).or_else(|| t.components.iter().find_map(text))?;
    let line = crate::markdown::flatten(first.lines().map(str::trim).find(|l| !l.is_empty())?);
    Some(line.chars().take(120).collect())
}

/// Whether `m`'s author may show components: bots only, so a person can't dress a message up
/// as one.
fn from_bot(ctx: &Ctx, m: &Message) -> bool {
    !m.mine && ctx.store.profiles.get(m.npub.as_deref().unwrap_or(&ctx.chat.id)).is_some_and(|p| p.bot)
}

/// Where a drawn tree sits: its message, or one of the private answers under it.
struct Spot<'a, 'b> {
    ctx: &'a Ctx<'b>,
    msg: &'a str,
    eph: Option<&'a str>,
    pictures: bool,
}

impl Spot<'_, '_> {
    fn key(&self, what: &str) -> SharedString {
        match self.eph {
            Some(e) => format!("bot-{}-{e}-{what}", self.msg).into(),
            None => format!("bot-{}-{what}", self.msg).into(),
        }
    }

    fn act(&self, a: BotAct) -> impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
        let (act, id) = (self.ctx.on_act.clone(), self.msg.to_string());
        move |_, w, cx| act(&id, Act::Bot(a.clone()), w, cx)
    }

    fn pending(&self, custom_id: &str) -> bool {
        let target = self.eph.unwrap_or(self.msg);
        self.ctx.bot.pending.iter().any(|(m, c)| m == target && &**c == custom_id)
    }
}

/// The components under `m`, its failure note, and its private answers.
pub fn view(ctx: &Ctx, m: &Message) -> Option<AnyElement> {
    let answers = ctx.bot.ephemeral.get(&m.id).filter(|a| !a.is_empty());
    let failed = ctx.bot.failed.get(&m.id);
    let wire = m.components.as_ref().filter(|_| from_bot(ctx, m));
    if wire.is_none() && answers.is_none() && failed.is_none() {
        return None;
    }
    let pictures = ctx.bot.proxied || ctx.bot.shown.contains(&m.id);
    let spot = Spot { ctx, msg: &m.id, eph: None, pictures };
    Some(
        div()
            .flex()
            .flex_col()
            .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .children(wire.map(|w| draw(&spot, &tree(w))))
            .children(failed.map(|why| failed_note(why.clone())))
            .children(answers.into_iter().flatten().map(|a| ephemeral(ctx, &m.id, a, pictures)))
            .into_any_element(),
    )
}

fn failed_note(why: SharedString) -> AnyElement {
    div()
        .mt(px(4.))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.))
        .text_color(c(DANGER))
        .child(svg().path("icons/x.svg").size(px(12.)).text_color(c(DANGER)))
        .child(why)
        .into_any_element()
}

/// Private command answers given in a chat that had no messages yet.
pub fn loose(ctx: &Ctx) -> Option<AnyElement> {
    let answers = ctx.bot.ephemeral.get(&ctx.chat.id).filter(|a| !a.is_empty())?;
    let pictures = ctx.bot.proxied || ctx.bot.shown.contains(&ctx.chat.id);
    Some(
        div()
            .w_full()
            .px(px(16.))
            .flex()
            .flex_col()
            .children(answers.iter().map(|a| ephemeral(ctx, &ctx.chat.id, a, pictures)))
            .into_any_element(),
    )
}

fn ephemeral(ctx: &Ctx, msg: &str, a: &Eph, pictures: bool) -> AnyElement {
    let spot = Spot { ctx, msg, eph: Some(&a.id), pictures };
    let used = a.command.as_ref().map(|cmd| {
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(px(13.))
            .text_color(white_a(0.6))
            .child(svg().path("icons/eye.svg").size(px(12.)).text_color(white_a(0.5)))
            .child(crate::kit::run_text(&crate::t::bot_you_used(crate::kit::escape(cmd)), gpui::HighlightStyle { color: Some(white_a(0.85)), font_weight: Some(FontWeight::SEMIBOLD), ..Default::default() }))
    });
    if a.waiting || a.failed.is_some() {
        let thinking = a.waiting.then(|| {
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .text_size(px(14.))
                .text_color(white_a(0.6))
                .child(div().size(px(14.)).flex_shrink_0().child(crate::attachments::spinner(14., 1.5, 0.8, 0.25, white_a(0.15), white_a(0.7))))
                .child(crate::t::bot_thinking(ctx.store.name(&a.bot)))
        });
        return div()
            .mt(px(6.))
            .pl(px(10.))
            .border_l_2()
            .border_color(white_a(0.15))
            .flex()
            .flex_col()
            .gap(px(4.))
            .children(used)
            .children(thinking)
            .children(a.failed.clone().map(failed_note))
            .into_any_element();
    }
    let dismiss = div()
        .id(spot.key("dismiss"))
        .cursor_pointer()
        .text_color(c(0x00a8fc))
        .hover(|d| d.underline())
        .on_click(spot.act(BotAct::Dismiss(a.id.clone())))
        .child(crate::t::bot_dismiss());
    div()
        .mt(px(6.))
        .pl(px(10.))
        .border_l_2()
        .border_color(white_a(0.15))
        .flex()
        .flex_col()
        .gap(px(4.))
        .children(used)
        .when(!a.content.is_empty(), |d| d.child(rich(&spot, "eph-text", &a.content, 15., 21., white_a(0.85))))
        .children(a.wire.as_ref().map(|w| draw(&spot, &tree(w))))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.))
                .text_color(white_a(0.5))
                .child(svg().path("icons/eye.svg").size(px(12.)).text_color(white_a(0.5)))
                .child(crate::t::bot_only_you())
                .child("·")
                .child(dismiss),
        )
        .into_any_element()
}

fn draw(spot: &Spot, tree: &Components) -> AnyElement {
    let mut col = div().flex().flex_col().gap(px(6.)).mt(px(4.)).max_w(px(EMBED_W));
    for (i, e) in tree.embeds.iter().enumerate() {
        col = col.child(embed(spot, i, e));
    }
    for (i, comp) in tree.components.iter().enumerate() {
        col = col.child(component(spot, &format!("{i}"), comp));
    }
    col.into_any_element()
}

fn colour(rgb: u32) -> gpui::Hsla {
    ca((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 1.)
}

/// Markdown as a message draws it, parsed once per text.
fn rich(spot: &Spot, what: &str, text: &str, size: f32, lh: f32, color: gpui::Hsla) -> AnyElement {
    let ctx = spot.ctx;
    let empty = HashSet::new();
    let key = spot.key(what);
    let (act, id) = (ctx.on_act.clone(), spot.msg.to_string());
    let click: OnClick = Rc::new(move |t, w, cx| act(&id, Act::Text(t), w, cx));
    let md = crate::markdown::Ctx {
        base: Look::new(RUBIK, size, lh, color),
        revealed: &empty,
        now: ctx.store.now_ms() as f64 / 1000.,
        mention: Some(&|npub: &str| ctx.store.chat_name(npub, &ctx.chat.id)),
        tags: &[],
        mask: Some(&|t: &str| ctx.store.stream_mask(t)),
        colors: &[],
        go: None,
        custom: None,
    };
    let blocks = crate::markdown::cache::parse(&ctx.chat.id, &key, text.trim(), &md);
    crate::timeline::stack(&blocks, &key, &click, lh)
}

fn host(url: &str) -> String {
    url::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_default()
}

/// A bot's picture: through the proxy, or once the member asks.
fn picture(spot: &Spot, url: &str, max_w: f32, max_h: f32, round: f32) -> Option<AnyElement> {
    if !url.starts_with("https://") {
        return None;
    }
    if !spot.pictures && !crate::backend::botui::inside_network(url) {
        return Some(
            div()
                .id(spot.key(&format!("pic-{url}")))
                .w(px(max_w.min(260.)))
                .h(px(max_h.min(64.)))
                .rounded(px(round))
                .bg(white_a(0.05))
                .border_1()
                .border_color(white_a(0.08))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .px(px(8.))
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.08)))
                .text_size(px(12.))
                .text_color(white_a(0.6))
                .child(svg().path("icons/image.svg").size(px(14.)).flex_shrink_0().text_color(white_a(0.6)))
                .child(div().truncate().child(crate::t::bot_load_picture(host(url))))
                .on_click(spot.act(BotAct::LoadPictures))
                .into_any_element(),
        );
    }
    match spot.ctx.media.borrow_mut().linked_in(url, spot.msg, crate::media::Shown::whole(max_w, max_h)) {
        Linked::Ready { image, w, h } => {
            let scale = (max_w / w.max(1) as f32).min(max_h / h.max(1) as f32).min(1.);
            Some(
                img(gpui::ImageSource::Render(image))
                    .w(px(w as f32 * scale))
                    .h(px(h as f32 * scale))
                    .rounded(px(round))
                    .into_any_element(),
            )
        }
        Linked::Loading(_) => Some(div().w(px(max_w.min(160.))).h(px(max_h.min(90.))).rounded(px(round)).bg(white_a(0.05)).into_any_element()),
        Linked::Failed => None,
    }
}

fn embed(spot: &Spot, i: usize, e: &Embed) -> AnyElement {
    let bar = e.color.map_or(c(GREY_BAR), colour);
    let mut body = div().flex().flex_col().gap(px(6.)).flex_1().min_w_0();
    if let Some(a) = &e.author {
        let name = div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(a.name.to_string());
        body = body.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .children(a.icon_url.as_deref().and_then(|u| picture(spot, u, 24., 24., 12.).filter(|_| spot.pictures)))
                .child(match a.url.as_deref() {
                    Some(u) => div()
                        .id(spot.key(&format!("e{i}-author")))
                        .cursor_pointer()
                        .hover(|d| d.underline())
                        .on_click(spot.act(BotAct::Link(u.to_string())))
                        .child(name)
                        .into_any_element(),
                    None => name.into_any_element(),
                }),
        );
    }
    if let Some(t) = &e.title {
        let title = rich(spot, &format!("e{i}-title"), t, 16., 22., if e.url.is_some() { c(0x00a8fc) } else { c(TEXT) });
        body = body.child(match e.url.as_deref() {
            Some(u) => div()
                .id(spot.key(&format!("e{i}-title-link")))
                .cursor_pointer()
                .font_weight(FontWeight::SEMIBOLD)
                .hover(|d| d.underline())
                .on_click(spot.act(BotAct::Link(u.to_string())))
                .child(title)
                .into_any_element(),
            None => div().font_weight(FontWeight::SEMIBOLD).child(title).into_any_element(),
        });
    }
    if let Some(d) = &e.description {
        body = body.child(rich(spot, &format!("e{i}-desc"), d, 14., 19., white_a(0.85)));
    }
    if !e.fields.is_empty() {
        let mut grid = div().flex().flex_wrap().gap_x(px(16.)).gap_y(px(8.)).mt(px(2.));
        for (j, f) in e.fields.iter().enumerate() {
            let cell = div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .min_w_0()
                .map(|d| if f.inline { d.flex_basis(px(140.)).flex_grow(1.) } else { d.w_full() })
                .child(rich(spot, &format!("e{i}-f{j}-name"), &f.name, 14., 18., c(TEXT)))
                .child(rich(spot, &format!("e{i}-f{j}-value"), &f.value, 14., 18., white_a(0.8)));
            grid = grid.child(cell);
        }
        body = body.child(grid);
    }
    let image = e.image.as_deref().and_then(|u| picture(spot, u, EMBED_W - 32., 300., 4.));
    let footer = (e.footer.is_some() || e.timestamp.is_some()).then(|| {
        let text = e.footer.as_ref().map(|f| f.text.to_string());
        let when = e.timestamp.map(|ms| crate::texttime::when_at((ms / 1000) as i64, spot.ctx.store.now_ms() as f64 / 1000.));
        let line = match (text, when) {
            (Some(t), Some(w)) => format!("{t} • {w}"),
            (Some(t), None) => t,
            (None, Some(w)) => w,
            (None, None) => String::new(),
        };
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .children(e.footer.as_ref().and_then(|f| f.icon_url.as_deref()).and_then(|u| picture(spot, u, 20., 20., 10.).filter(|_| spot.pictures)))
            .child(div().text_size(px(12.)).text_color(white_a(0.6)).child(line))
    });
    let thumb = e.thumbnail.as_deref().and_then(|u| picture(spot, u, THUMB, THUMB, 4.));
    div()
        .flex()
        .w_full()
        .rounded(px(4.))
        .overflow_hidden()
        .bg(white_a(0.04))
        .border_1()
        .border_color(white_a(0.06))
        .child(div().w(px(4.)).flex_shrink_0().bg(bar))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .flex_1()
                .min_w_0()
                .pt(px(8.))
                .pb(px(12.))
                .pl(px(12.))
                .pr(px(16.))
                .child(div().flex().gap(px(16.)).child(body).children(thumb.map(|t| div().flex_shrink_0().child(t))))
                .children(image)
                .children(footer),
        )
        .into_any_element()
}

fn emoji(spot: &Spot, e: &Emoji, size: f32) -> Option<AnyElement> {
    match e.url.as_deref() {
        Some(u) => picture(spot, u, size, size, 2.).filter(|_| spot.pictures),
        None => Some(match crate::emoji::twemoji(&e.name) {
            Some(src) => img(src).size(px(size)).flex_shrink_0().into_any_element(),
            None if e.name.is_empty() => return None,
            None => div().flex_shrink_0().text_size(px(size * 0.85)).child(e.name.to_string()).into_any_element(),
        }),
    }
}

fn button(spot: &Spot, key: &str, b: &vector_core::components::Button) -> AnyElement {
    let (bg, hover, fg) = match b.style {
        ButtonStyle::Primary => (c(PRIMARY), c(PRIMARY), c(0x000000)),
        ButtonStyle::Success => (c(0x248046), c(0x1a6334), c(0xffffff)),
        ButtonStyle::Danger => (c(0xda373c), c(0xa12828), c(0xffffff)),
        _ => (white_a(0.1), white_a(0.16), c(TEXT)),
    };
    let link = b.style == ButtonStyle::Link;
    let pending = b.custom_id.as_deref().is_some_and(|id| spot.pending(id));
    // A request's sender hears nothing back until it is accepted.
    let off = b.disabled || pending || spot.ctx.held || b.style == ButtonStyle::Premium;
    let mut el = div()
        .id(spot.key(key))
        .h(px(32.))
        .min_w(px(60.))
        .px(px(16.))
        .rounded(px(8.))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .bg(bg)
        .text_size(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .children(b.emoji.as_ref().and_then(|e| emoji(spot, e, 18.)))
        .children(b.label.as_ref().map(|l| div().truncate().child(l.to_string())))
        .when(link, |d| d.child(svg().path("ui/external-link.svg").size(px(13.)).text_color(fg)))
        .when(pending, |d| d.child(div().size(px(12.)).flex_shrink_0().child(crate::attachments::spinner(12., 1.5, 0.8, 0.25, white_a(0.15), fg))));
    if off {
        el = el.opacity(if pending { 0.75 } else { 0.5 });
    } else if link {
        if let Some(u) = b.url.as_deref() {
            el = el.cursor_pointer().hover(move |d| d.bg(hover)).tip(crate::t::bot_link(u.to_string())).on_click(spot.act(BotAct::Link(u.to_string())));
        }
    } else if let Some(id) = b.custom_id.as_deref() {
        let press = BotAct::Press { eph: spot.eph.map(str::to_string), custom_id: id.into(), component_type: 2, values: Vec::new() };
        el = el.cursor_pointer().hover(move |d| d.bg(hover)).on_click(spot.act(press));
    }
    el.into_any_element()
}

/// One choice in a dropdown.
struct Opt<'a> {
    value: String,
    label: String,
    desc: Option<String>,
    emoji: Option<&'a Emoji>,
}

/// The people, Roles or Channels an entity menu offers in `chat`, as (id, label).
pub fn entity_options(store: &crate::data::Store, chat: &str, kind: EntityKind, channel_types: &[u8]) -> Vec<(String, String)> {
    let community = store.community_of(chat);
    let users = || {
        let npubs: Vec<&str> = match community {
            Some(c) => store.rosters.get(&c.community_id).map_or(&c.members, |r| &r.0).iter().map(String::as_str).collect(),
            None => vec![store.my_npub.as_str(), chat],
        };
        let mut v: Vec<(String, String)> = npubs
            .into_iter()
            .filter_map(|n| Some((nostr_sdk::prelude::PublicKey::parse(n).ok()?.to_hex(), store.chat_name(n, chat))))
            .collect();
        v.sort_by_cached_key(|(_, name)| name.to_lowercase());
        v
    };
    let roles = || -> Vec<(String, String)> {
        community
            .and_then(|c| store.mention_rules.get(&c.community_id))
            .map(|r| r.roles.iter().map(|x| (x.id.clone(), format!("@{}", x.name))).collect())
            .unwrap_or_default()
    };
    match kind {
        EntityKind::User => users(),
        EntityKind::Role => roles(),
        EntityKind::Mentionable => {
            let mut v = users();
            v.extend(roles());
            v
        }
        EntityKind::Channel => community
            .map(|c| {
                c.channels
                    .iter()
                    .filter(|ch| channel_types.is_empty() || channel_types.contains(&if ch.view == "voice" { 2 } else { 0 }))
                    .map(|ch| (ch.channel_id.clone(), format!("#{}", ch.name)))
                    .collect()
            })
            .unwrap_or_default(),
    }
}

/// The longest list a message's dropdown draws; Discord's own cap on options.
const MENU_MAX: usize = 25;

fn select(spot: &Spot, key: &str, comp: &Component) -> AnyElement {
    let (custom_id, placeholder, disabled, max) = match comp {
        Component::StringSelect(s) => (&s.custom_id, &s.placeholder, s.disabled, s.max_values),
        Component::EntitySelect(s) => (&s.custom_id, &s.placeholder, s.disabled, s.max_values),
        _ => return div().into_any_element(),
    };
    let target = spot.eph.unwrap_or(spot.msg);
    let open = spot.ctx.bot.menu.as_ref().filter(|(t, id, _)| t == target && id == custom_id).map(|(_, _, picks)| picks);
    let label = match comp {
        Component::StringSelect(s) if s.options.iter().any(|o| o.default) => {
            s.options.iter().filter(|o| o.default).map(|o| &*o.label).collect::<Vec<_>>().join(", ")
        }
        _ => placeholder.as_deref().unwrap_or("").to_string(),
    };
    let off = disabled || spot.ctx.held || spot.pending(custom_id);
    let head = closed_menu(spot, key, label, off)
        .when(!off, |d| d.cursor_pointer().on_click(spot.act(BotAct::Menu { eph: spot.eph.map(str::to_string), custom_id: custom_id.clone() })));
    let Some(picks) = open else { return head.into_any_element() };
    let options: Vec<Opt> = match comp {
        Component::StringSelect(s) => s
            .options
            .iter()
            .map(|o| Opt { value: o.value.to_string(), label: o.label.to_string(), desc: o.description.as_deref().map(str::to_string), emoji: o.emoji.as_ref() })
            .collect(),
        Component::EntitySelect(s) => entity_options(spot.ctx.store, &spot.ctx.chat.id, s.kind, &s.channel_types)
            .into_iter()
            .take(MENU_MAX)
            .map(|(value, label)| Opt { value, label, desc: None, emoji: None })
            .collect(),
        _ => Vec::new(),
    };
    let multi = max > 1;
    let min = match comp {
        Component::StringSelect(s) => s.min_values,
        Component::EntitySelect(s) => s.min_values,
        _ => 1,
    };
    let list = div()
        .mt(px(4.))
        .p(px(4.))
        .rounded(px(8.))
        .bg(c(0x1a1a1a))
        .border_1()
        .border_color(white_a(0.1))
        .flex()
        .flex_col()
        .children(options.iter().enumerate().map(|(i, o)| {
            let on = picks.iter().any(|p| *p == o.value);
            div()
                .id(spot.key(&format!("{key}-o{i}")))
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(10.))
                .py(px(7.))
                .rounded(px(6.))
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.08)))
                .on_click(spot.act(BotAct::MenuPick(o.value.clone())))
                .children(o.emoji.and_then(|e| emoji(spot, e, 20.)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().text_size(px(14.)).text_color(c(TEXT)).child(o.label.clone()))
                        .children(o.desc.clone().map(|d| div().truncate().text_size(px(12.)).text_color(white_a(0.5)).child(d))),
                )
                .when(on, |d| d.child(svg().path("icons/check.svg").size(px(14.)).text_color(c(ACCENT))))
        }))
        .when(multi, |d| {
            let ready = picks.len() >= min as usize && !picks.is_empty();
            d.child(
                div()
                    .id(spot.key(&format!("{key}-done")))
                    .m(px(6.))
                    .h(px(30.))
                    .px(px(14.))
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(c(PRIMARY))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(13.))
                    .text_color(c(0x000000))
                    .when(!ready, |d| d.opacity(0.45))
                    .when(ready, |d| d.cursor_pointer().on_click(spot.act(BotAct::MenuDone)))
                    .child(crate::t::bot_menu_done()),
            )
        });
    div().w_full().max_w(px(400.)).flex().flex_col().child(head).child(list.w_full()).into_any_element()
}

/// Below this the message column counts as a phone's.
const NARROW: f32 = 500.;

fn thumb_side(size: ThumbnailSize, narrow: bool) -> f32 {
    match size {
        ThumbnailSize::LargeResponsive if narrow => 64.,
        ThumbnailSize::LargeResponsive | ThumbnailSize::Large => THUMB,
        ThumbnailSize::MediumResponsive if narrow => 44.,
        ThumbnailSize::MediumResponsive | ThumbnailSize::Medium => 64.,
        ThumbnailSize::Small => 44.,
    }
}

fn collapsible(spot: &Spot, key: &str, items: &[CollapsibleItem]) -> AnyElement {
    let target = spot.eph.unwrap_or(spot.msg);
    let mut card = div().flex().flex_col().w_full().rounded(px(8.)).overflow_hidden().bg(white_a(0.04)).border_1().border_color(white_a(0.06));
    for (i, item) in items.iter().enumerate() {
        let row: Box<str> = format!("{key}.f{i}").into();
        let turned = spot.ctx.bot.folds.iter().any(|(m, r)| m == target && *r == row);
        let open = item.expanded != turned;
        let head = div()
            .id(spot.key(&row))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .cursor_pointer()
            .hover(|d| d.bg(white_a(0.05)))
            .on_click(spot.act(BotAct::Fold { eph: spot.eph.map(str::to_string), row: row.clone() }))
            .child(svg().path(if open { "icons/chevron-down.svg" } else { "icons/chevron-right.svg" }).size(px(14.)).flex_shrink_0().text_color(white_a(0.6)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(div().truncate().font_weight(FontWeight::SEMIBOLD).text_size(px(14.)).text_color(c(TEXT)).child(item.label.to_string()))
                    .children(item.description.as_ref().map(|d| div().line_clamp(2).text_size(px(12.)).text_color(white_a(0.5)).child(d.to_string()))),
            );
        card = card.child(
            div()
                .flex()
                .flex_col()
                .when(i > 0, |d| d.border_t_1().border_color(white_a(0.06)))
                .child(head)
                .when(open, |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .px(px(12.))
                            .pt(px(4.))
                            .pb(px(12.))
                            .children(item.components.iter().enumerate().map(|(j, c)| component(spot, &format!("{row}.{j}"), c))),
                    )
                }),
        );
    }
    card.into_any_element()
}

/// The key an open overflow menu goes by: it has no `custom_id`, and no real one holds a NUL.
fn overflow_key(key: &str) -> Box<str> {
    format!("\0{key}").into()
}

fn overflow(spot: &Spot, key: &str, groups: &[MenuGroup]) -> AnyElement {
    let target = spot.eph.unwrap_or(spot.msg);
    let id = overflow_key(key);
    let open = spot.ctx.bot.menu.as_ref().is_some_and(|(t, i, _)| t == target && *i == id);
    let waiting = groups.iter().flat_map(|g| &g.items).any(|i| i.custom_id().is_some_and(|c| spot.pending(c)));
    let head = div()
        .id(spot.key(key))
        .h(px(32.))
        .w(px(36.))
        .flex_shrink_0()
        .rounded(px(8.))
        .flex()
        .items_center()
        .justify_center()
        .bg(white_a(0.1))
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.16)))
        .on_click(spot.act(BotAct::Menu { eph: spot.eph.map(str::to_string), custom_id: id }))
        .map(|d| match waiting {
            true => d.child(div().size(px(12.)).child(crate::attachments::spinner(12., 1.5, 0.8, 0.25, white_a(0.15), c(TEXT)))),
            false => d.child(svg().path("ui/menu-dots.svg").size(px(16.)).text_color(c(TEXT))),
        });
    if !open {
        return head.into_any_element();
    }
    let mut list = div().mt(px(4.)).w(px(260.)).p(px(4.)).rounded(px(8.)).bg(c(0x1a1a1a)).border_1().border_color(white_a(0.1)).flex().flex_col();
    for (g, group) in groups.iter().enumerate() {
        if g > 0 {
            list = list.child(div().my(px(4.)).h(px(1.)).bg(white_a(0.1)));
        }
        list = list.children(group.label.as_ref().map(|l| div().px(px(10.)).py(px(4.)).truncate().text_size(px(11.)).font_weight(FontWeight::SEMIBOLD).text_color(white_a(0.45)).child(l.to_string())));
        for (i, item) in group.items.iter().enumerate() {
            let Component::MenuItem(item) = item else { continue };
            let link = item.style == MenuItemStyle::Link;
            let fg = if item.style == MenuItemStyle::Danger { c(DANGER) } else { c(TEXT) };
            let off = item.disabled || spot.ctx.held || item.custom_id.as_deref().is_some_and(|c| spot.pending(c));
            let mut row = div()
                .id(spot.key(&format!("{key}.g{g}i{i}")))
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(10.))
                .py(px(7.))
                .rounded(px(6.))
                .children(item.emoji.as_ref().and_then(|e| emoji(spot, e, 18.)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().text_size(px(14.)).text_color(fg).child(item.label.to_string()))
                        .children(item.description.as_ref().map(|d| div().truncate().text_size(px(12.)).text_color(white_a(0.5)).child(d.to_string()))),
                )
                .when(link, |d| d.child(svg().path("ui/external-link.svg").size(px(13.)).text_color(white_a(0.6))));
            if off {
                row = row.opacity(0.5);
            } else if let Some(url) = item.url.as_deref().filter(|_| link) {
                row = row.cursor_pointer().hover(|d| d.bg(white_a(0.08))).tip(crate::t::bot_link(url.to_string())).on_click(spot.act(BotAct::Link(url.to_string())));
            } else if let Some(cid) = item.custom_id.as_deref() {
                let press = BotAct::Press { eph: spot.eph.map(str::to_string), custom_id: cid.into(), component_type: 26, values: Vec::new() };
                row = row.cursor_pointer().hover(|d| d.bg(white_a(0.08))).on_click(spot.act(press));
            }
            list = list.child(row);
        }
    }
    // Floats over what follows, so opening it moves nothing.
    let float = gpui::anchored()
        .anchor(if gpui::layout_rtl() { gpui::Anchor::TopLeft } else { gpui::Anchor::TopRight })
        .snap_to_window_with_margin(px(8.))
        .child(list.occlude().shadow_lg());
    let corner = div().absolute().top(px(32.));
    let corner = if gpui::layout_rtl() { corner.left_0() } else { corner.right_0() };
    div().relative().flex_shrink_0().child(head).child(corner.child(gpui::deferred(float))).into_any_element()
}

/// A menu that isn't open: its placeholder, or what is picked by default.
fn closed_menu(spot: &Spot, key: &str, label: String, disabled: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(spot.key(key))
        .w_full()
        .max_w(px(400.))
        .h(px(40.))
        .px(px(12.))
        .rounded(px(8.))
        .bg(white_a(0.06))
        .border_1()
        .border_color(white_a(0.1))
        .flex()
        .items_center()
        .justify_between()
        .text_size(px(14.))
        .text_color(white_a(0.6))
        .when(disabled, |d| d.opacity(0.5))
        .child(div().truncate().child(label))
        .child(svg().path("icons/chevron-down.svg").size(px(14.)).text_color(white_a(0.6)))
}

fn component(spot: &Spot, key: &str, comp: &Component) -> AnyElement {
    match comp {
        Component::ActionRow { components, .. } => div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .children(components.iter().enumerate().map(|(i, c)| component(spot, &format!("{key}.{i}"), c)))
            .into_any_element(),
        Component::Button(b) => button(spot, key, b),
        Component::StringSelect(_) | Component::EntitySelect(_) => select(spot, key, comp),
        Component::TextDisplay { content, .. } => rich(spot, key, content, 15., 21., white_a(0.85)),
        Component::Separator { divider, spacing, .. } => {
            let gap = if *spacing == Spacing::Large { 16. } else { 8. };
            div().py(px(gap / 2.)).when(*divider, |d| d.child(div().h(px(1.)).bg(white_a(0.1)))).into_any_element()
        }
        Component::Container { components, accent_color, spoiler: _, .. } => div()
            .flex()
            .w_full()
            .rounded(px(8.))
            .overflow_hidden()
            .bg(white_a(0.04))
            .border_1()
            .border_color(white_a(0.06))
            .children(accent_color.map(|a| div().w(px(4.)).flex_shrink_0().bg(colour(a))))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .flex_1()
                    .min_w_0()
                    .p(px(16.))
                    .children(components.iter().enumerate().map(|(i, c)| component(spot, &format!("{key}.{i}"), c))),
            )
            .into_any_element(),
        Component::Section { components, accessory, .. } => div()
            .flex()
            .gap(px(12.))
            .w_full()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .flex_1()
                    .min_w_0()
                    .children(components.iter().enumerate().map(|(i, c)| component(spot, &format!("{key}.{i}"), c))),
            )
            .child(div().flex_shrink_0().child(component(spot, &format!("{key}.a"), accessory)))
            .into_any_element(),
        Component::Thumbnail { url, size, .. } => {
            let side = thumb_side(*size, spot.ctx.content_w > 0. && spot.ctx.content_w < NARROW);
            picture(spot, url, side, side, 8.).unwrap_or_else(|| div().into_any_element())
        }
        Component::Collapsible { items, .. } => collapsible(spot, key, items),
        Component::OverflowMenu { groups, .. } => overflow(spot, key, groups),
        Component::MediaGallery { items, .. } => {
            let n = items.len().max(1);
            let side = if n == 1 { EMBED_W - 40. } else { (EMBED_W - 40.) / 2. - 4. };
            div()
                .flex()
                .flex_wrap()
                .gap(px(4.))
                .children(items.iter().filter_map(|it| picture(spot, &it.url, side, if n == 1 { 300. } else { side }, 6.)))
                .into_any_element()
        }
        Component::File { url, .. } => div()
            .id(spot.key(key))
            .flex()
            .items_center()
            .gap(px(8.))
            .p(px(10.))
            .rounded(px(8.))
            .bg(white_a(0.05))
            .cursor_pointer()
            .on_click(spot.act(BotAct::Link(url.to_string())))
            .child(svg().path("icons/file.svg").size(px(18.)).text_color(white_a(0.7)))
            .child(div().truncate().text_size(px(14.)).text_color(c(TEXT)).child(url.rsplit('/').next().unwrap_or("").to_string()))
            .into_any_element(),
        Component::Label { label, component: inner, .. } => div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(div().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(c(TEXT)).child(label.to_string()))
            .child(component(spot, &format!("{key}.c"), inner))
            .into_any_element(),
        // Inputs belong to forms, and a kind this build can't draw takes no room.
        _ => div().into_any_element(),
    }
}

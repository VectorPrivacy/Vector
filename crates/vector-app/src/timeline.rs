//! One message row (`MessageRow.svelte` + `MessageContent.svelte`): the gutter avatar, the
//! header, a reply's quote, the markdown body and the reactions, with the `.dmsg-*` metrics
//! measured from the Tauri render.

use crate::kit::Tipped as _;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AnyElement, App, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div, prelude::*, px, svg};
use crate::pic::img;
use pulldown_cmark::Alignment;
use vector_core::chat::SerializableChat;
use vector_core::types::Message;

use crate::data::{self, Store};
use crate::emoji;
use crate::inline::{Atom, Kind, Look, OnClick, Target, inline};
use crate::markdown::{self, Block, MONO, Para, ParaKind};
use crate::media::Linked;
use crate::theme::*;

pub const DANGER: u32 = crate::theme::DANGER;
pub const TEXT_SIZE: f32 = 15.;
pub const TEXT_LH: f32 = 21.;

/// What the user did to a message.
#[derive(Clone)]
pub enum Act {
    /// A link card's play button: its video or track in the player window.
    Play(crate::linkcard::Play),
    /// A collapsed post, or a run of them, tapped open.
    Unveil(Vec<String>),
    /// Collapse shown messages again.
    Veil(Vec<String>),
    /// Older history failed to load: ask again.
    RetryHistory,
    /// An avatar or name tapped: their mini profile, beside what was painted under the key.
    Mini(String, SharedString),
    /// A reaction chip hovered, or left.
    ReactionHover(String, bool),
    /// A reaction chip right-clicked: who reacted.
    ReactionDetails(String),
    /// A poll's vote count: who voted for what.
    PollVoters,
    /// A reaction chip pressed (true) or released; a long press opens its details.
    ReactionPress(String, bool),
    /// Right-click on a message: its menu, at the pointer.
    MessageMenu(gpui::Point<gpui::Pixels>),
    /// Right-click on one of its attachments: that file's items, then the message's.
    AttachmentMenu(String, gpui::Point<gpui::Pixels>),
    /// Right-click on a GIF in the text: its link and size, for the favourite item above the message's.
    GifMenu(String, (u32, u32), gpui::Point<gpui::Pixels>),
    /// A GIF's star toggled: repaint the timeline.
    GifFaved,
    /// A press outside the hover bar: an overlay on a phone puts it away.
    PressAway,
    /// A finger's scroll over the row, which may be a swipe to reply.
    Swipe(gpui::ScrollEvent),
    /// Right-clicked: in a community, their member menu.
    AuthorMenu(String, SharedString, gpui::Point<gpui::Pixels>),
    /// Right-clicked a system line: its actor's member menu, and a moderator's hide of the run's lines.
    SystemMenu(Vec<String>, String, SharedString, gpui::Point<gpui::Pixels>),
    Text(Target),
    Hover(bool),
    React,
    /// A reaction chip, or a quick pick: react with this emoji.
    ReactWith(String),
    /// Our own reaction chip pressed: take it back.
    Unreact(String),
    Reply,
    Edit,
    Retry,
    Delete,
    /// A bot's button, menu or link.
    Bot(crate::botui::BotAct),
    /// Fetch this attachment (or retry it).
    Download(String),
    CancelDownload(String),
    /// Open or shut the progress over a fetch's ring.
    FetchInfo(String, bool),
    /// Stop an upload still sending, by its pending message.
    CancelUpload(String),
    /// Tap a spoiler picture open.
    RevealMedia(String),
    /// A file on this device: show it, or save a held one.
    OpenFile(String),
    /// An app's info line: open app message `.0`'s Mini App at `.1`.
    OpenApp(String, Option<String>),
    /// A downloaded attachment's toolbar buttons: reveal it (or save a held one), or copy it.
    RevealFile(String),
    CopyFile(String),
    /// A Mini App link: fetch it (or retry), or open what it fetched.
    XdcUrl(String),
    OpenXdcUrl(String),
    /// Open a picture full screen.
    View(crate::viewer::Open),
    /// An invite card's button: join its Community, or open it once joined.
    Invite(String),
    /// A Nostr card's controls.
    Embed(crate::embeds::Act),
    /// An emoji pack card's controls.
    Pack(crate::packs::Act),
    /// A reply's quote: go to the message it answers.
    Jump(String),
    /// An audio attachment's controls, by attachment.
    Audio(String, crate::audio::Act),
    Video(String, crate::video::Act),
    Model(String, crate::model3d::stage::Act),
    /// An invocation line's command name: the composer takes it, to run again.
    Rerun(String),
    /// A past payment's bubble: the retired wallet's key export.
    OldWallet,
    /// A titled post's comments button: its page.
    Thread,
    /// A comment tree's lines and stubs, by the comment whose replies they are.
    Branch(Branch),
    /// A poll's answer tapped, by index, and whether the poll takes several.
    PollPick(usize, bool),
    /// A poll's Vote pressed.
    PollVote,
    /// A game invite's Join: download the app, keep its keys, play.
    JoinGame,
    Translate(crate::translation::Act),
    /// A web preview card's translation: its menu item or tag.
    PreviewTranslate(crate::translation::Act),
}

#[derive(Clone)]
pub enum Branch {
    /// Hide the comment's replies under its header.
    Close,
    /// Show a closed comment again.
    Open,
    /// Show the deeper replies folded behind a stub.
    More,
    /// The pointer on the comment's thread line, or off it, in the named row.
    Lit(bool, String),
}

pub type OnAct = Rc<dyn Fn(&str, Act, &mut Window, &mut App)>;

/// Leftward travel before it rubber-bands, and the travel a release replies from.
const SWIPE_MAX: f32 = 102.;
const SWIPE_TRIGGER: f32 = 60.;

/// Swipe a row left to reply (`_dmsgInitGestures`): the row follows the finger, rubber-banded past
/// its travel, over a chip that ignites past the point where letting go replies.
pub struct ReplySwipe {
    pub id: String,
    pub drag: crate::pull::Drag,
    off: f32,
    past: bool,
    crossings: u32,
    /// Let go: when, the row's offset and the chip's size then, and whether it springs back (a
    /// let-go short of a reply; a reply returns flat, handing off to reply mode).
    released: Option<(web_time::Instant, f32, f32, bool)>,
}

/// What a row draws of a swipe.
#[derive(Clone, Copy, Debug)]
pub struct Swiped {
    /// px, leftward negative.
    pub off: f32,
    /// The chip's size and opacity, 0 to 1.
    pub chip: f32,
    pub past: bool,
    /// Bumped each time it crosses into replying, so the chip's pop plays again.
    pub crossings: u32,
}

impl ReplySwipe {
    pub fn new(id: String) -> Self {
        Self { id, drag: Default::default(), off: 0., past: false, crossings: 0, released: None }
    }

    pub fn crossings(&self) -> u32 {
        self.crossings
    }

    /// The finger at `dx` px from where it began.
    pub fn moved(&mut self, dx: f32) {
        let mut off = dx.min(0.);
        if off < -SWIPE_MAX {
            off = -SWIPE_MAX + (off + SWIPE_MAX) * 0.2;
        }
        self.off = off;
        let past = off <= -SWIPE_TRIGGER;
        if past && !self.past {
            self.crossings += 1;
        }
        self.past = past;
    }

    /// Let go (or lost): whether it replies, given whether the message can take one.
    pub fn release(&mut self, let_go: bool, can_reply: bool) -> bool {
        let reply = let_go && self.past && can_reply;
        self.released = Some((web_time::Instant::now(), self.off, (self.off.abs() / SWIPE_TRIGGER).min(1.), !reply));
        self.past = false;
        reply
    }

    pub fn frame(&self, window: &mut Window) -> Option<Swiped> {
        let Some((at, off, chip, spring)) = self.released else {
            if !self.drag.dragging() {
                return None;
            }
            let chip = (self.off.abs() / SWIPE_TRIGGER).min(1.);
            return Some(Swiped { off: self.off, chip, past: self.past, crossings: self.crossings });
        };
        let secs = at.elapsed().as_secs_f32();
        let (span, ease) = if spring { (0.3, crate::kit::bezier(0.34, 1.4, 0.7, 1.)) } else { (0.18, crate::kit::bezier(0.25, 0.1, 0.25, 1.)) };
        let row = (secs / span).min(1.);
        let fade = (secs / 0.2).min(1.);
        if row >= 1. && fade >= 1. {
            return None;
        }
        window.request_slide_frame();
        Some(Swiped { off: off * (1. - ease(row)), chip: chip * (1. - fade), past: false, crossings: self.crossings })
    }
}

/// What the rows of one chat share while drawing.
pub struct Ctx<'a> {
    pub store: &'a Store,
    pub chat: &'a SerializableChat,
    /// Spoilers revealed, by message.
    pub revealed: &'a HashMap<String, HashSet<u32>>,
    pub on_act: OnAct,
    /// The row under the pointer, which carries the toolbar.
    pub hovered: Option<&'a str>,
    /// The message heading the hovered row's streak.
    pub hover_head: Option<usize>,
    /// The toolbar was put up by a finger, so its targets are sized for one.
    pub touch: bool,
    /// The message the composer is replying to or editing.
    pub replying: Option<&'a str>,
    /// The message whose reaction menu is open.
    pub picker: Option<&'a str>,
    /// The message whose context menu is open.
    pub menu: Option<&'a str>,
    /// Why a send failed, by message.
    pub fail_reasons: &'a HashMap<String, String>,
    /// What the hover toolbar's delete offers, by message, once the backend has said.
    pub delete_meta: &'a HashMap<String, crate::backend::actions::DeleteOptions>,
    /// Attachment pictures, blurs and transfers.
    pub media: &'a std::cell::RefCell<crate::media::Media>,
    /// Device pixels per pixel, for decoding pictures at the size they draw.
    pub scale: f32,
    /// A DM request: what its sender sent stays unloaded.
    pub held: bool,
    /// Invite links looked up, by invite key.
    pub invites: &'a HashMap<String, crate::newchat::Preview>,
    /// The message a jump landed on, and seconds since.
    pub jumped: Option<(&'a str, f32)>,
    /// The Community's mention rules, for `@everyone` and Role chips.
    pub rules: Option<&'a crate::mentions::Rules>,
    /// The command names the chat's bots declare, once known.
    pub commands: Option<&'a HashSet<String>>,
    pub anchors: &'a crate::kit::Anchors,
    /// The message column's width, for media to fit; 0 before the list has laid out.
    pub content_w: f32,
    /// The chat's message positions by id; a stale entry falls back to a scan.
    pub by_id: &'a HashMap<String, usize>,
    /// The window's width: what `100vw` reads.
    pub vw: f32,
    /// The row mid swipe-to-reply, and how far it has gone.
    pub swiped: Option<(&'a str, Swiped)>,
    /// The message the keyboard is on, while the timeline has focus.
    pub cursor: Option<&'a str>,
    /// Answers picked on poll cards not voted on yet, by poll.
    pub poll_picks: &'a HashMap<String, u32>,
    /// Polls whose vote is on its way.
    pub poll_voting: &'a HashSet<String>,
    /// Presses on bot components, and the private answers to them.
    pub bot: &'a crate::botui::State,
    /// Game invites whose Join is underway.
    pub game_joining: &'a HashSet<String>,
    pub translations: &'a crate::translation::Translations,
    pub forum: &'a crate::forum::RowCtx,
    /// Drawn in a game overlay: the hover bar keeps only React, Reply and Reply in Thread.
    pub overlay: bool,
    /// The message whose toolbar has opened into quick reactions, how far it has opened
    /// (0 to 1), and the reactions it offers.
    pub quick: Option<(&'a str, f32, &'a [&'static str])>,
}

/// The open chat's message `id`.
pub fn find<'b>(ctx: &Ctx<'b>, id: &str) -> Option<&'b Message> {
    match ctx.by_id.get(id).and_then(|&i| ctx.chat.messages.get(i)) {
        Some(m) if m.id == id => Some(m),
        _ => ctx.chat.messages.iter().rev().find(|m| m.id == id),
    }
}

/// `_dmsgIsPinged`: a tag of me, an authorised `@everyone` or live `@here`, a Role I hold, or a reply to me.
fn pings_me(ctx: &Ctx, m: &Message) -> bool {
    if m.mine || m.npub.as_deref().is_some_and(|n| ctx.store.profiles.get(n).is_some_and(|p| p.is_blocked)) {
        return false;
    }
    let me = ctx.store.my_npub.as_str();
    let text = vector_core::types::outside_code(&m.content);
    if !me.is_empty() && text.contains(&format!("@{me}")) {
        return true;
    }
    // Answering a thread's first message is just being in the thread, so it doesn't highlight there.
    let to_open_root = m.thread.is_some() && ctx.forum.root.as_deref() == Some(m.replied_to.as_str());
    if !m.replied_to.is_empty() && !to_open_root {
        let to_me = match find(ctx, &m.replied_to) {
            Some(p) => p.mine,
            None => m.replied_to_npub.as_deref() == Some(me),
        };
        if to_me {
            return true;
        }
    }
    let Some(rules) = ctx.rules else { return false };
    let sender = m.npub.as_deref().unwrap_or_default();
    let by_anyone = rules.anyone || rules.pingers.iter().any(|p| p == sender);
    (by_anyone && m.calls_everyone())
        || rules.roles.iter().any(|r| {
            r.held
                && !r.name.is_empty()
                && m.role_mentions.contains(&r.id)
                && text.contains(&format!("@{}", r.name))
                && (r.mentionable || by_anyone)
        })
}

/// The `@everyone`, `@here` and Role chips `m` may show (`standingRoleMentions`): names and colours.
fn tag_chips(ctx: &Ctx, m: &Message) -> Vec<(String, Option<u32>)> {
    let Some(rules) = ctx.rules else { return Vec::new() };
    let sender = if m.mine { ctx.store.my_npub.as_str() } else { m.npub.as_deref().unwrap_or_default() };
    let by_anyone = rules.anyone || rules.pingers.iter().any(|p| p == sender);
    let text = vector_core::types::outside_code(&m.content);
    let mut out: Vec<(String, Option<u32>)> = rules
        .roles
        .iter()
        .filter(|r| {
            !r.name.is_empty()
                && m.role_mentions.contains(&r.id)
                && text.contains(&format!("@{}", r.name))
                && (r.mentionable || by_anyone)
        })
        .map(|r| (r.name.clone(), Some(r.color.map_or(PRIMARY, |c| c & 0xff_ffff))))
        .collect();
    if by_anyone {
        out.push(("everyone".into(), None));
        out.push(("here".into(), None));
    }
    out
}

/// `highlightMessage`: in to 20%, held to 80%, out, over 1.5s eased out.
pub fn jump_flash(t: f32) -> f32 {
    let p = 1. - (1. - (t / 1.5).clamp(0., 1.)).powi(2);
    let a = if p < 0.2 {
        p / 0.2
    } else if p < 0.8 {
        1.
    } else {
        (1. - p) / 0.2
    };
    0.18 * a
}

pub fn base_look() -> Look {
    Look::chat(RUBIK, TEXT_SIZE, TEXT_LH, white_a(0.85))
}

fn avatar(store: &Store, npub: &str, size: f32) -> AnyElement {
    crate::presence::seen(npub);
    match store.avatar_path(npub) {
        Some(path) => crate::pic::img_face(path, size).object_fit(gpui::ObjectFit::Cover)
            .face()
            .size(px(size))
            .rounded_full()
            .flex_shrink_0()
            .into_any_element(),
        None => img(crate::theme::user_face())
            .size(px(size))
            .rounded_full()
            .flex_shrink_0()
            .into_any_element(),
    }
}

/// The row of `chat.messages[index]`. `first` heads a streak; `gap` is the space above it.
fn author_menu(ctx: &Ctx, m: &Message, npub: &str, key: &SharedString) -> impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static {
    let (act, id, npub, key) = (ctx.on_act.clone(), m.id.clone(), npub.to_string(), key.clone());
    move |e, w, cx| {
        cx.stop_propagation();
        act(&id, Act::AuthorMenu(npub.clone(), key.clone(), e.position), w, cx)
    }
}

pub fn message_row(ctx: &Ctx, index: usize, first: bool, run: u32, shown: u32, gap: f32) -> AnyElement {
    let _inert = crate::inline::InertPeople::enter(ctx.overlay);
    let m = &ctx.chat.messages[index];
    let author = author_of(ctx, m);
    let hidden = ctx.store.hidden(ctx.chat, m);
    let revealed = ctx.store.revealed_as(ctx.chat, m);
    // A shown blocked post dims what it says; its author reads as it did collapsed.
    let dim = |d: gpui::Div| d.when(matches!(revealed, Some(data::Hidden::Blocked | data::Hidden::Unauthorized)), |d| d.opacity(0.4));
    let tree = ctx.forum.tree.as_ref();
    let node = tree.and_then(|t| t.nodes.get(&m.id));
    if let (Some(t), Some(n)) = (tree, node)
        && n.closed
    {
        return closed_row(ctx, m, &author, n, t.metrics);
    }
    // In a post's tree a comment sits under what it answers, which says it without a quote; past
    // the deepest indent the tree can't, so the quote returns.
    let nested = tree.is_some_and(|t| m.replied_to == t.post || node.is_some_and(|n| n.level <= t.metrics.cap));
    let first = first || node.is_some();
    let avatar_side = tree.filter(|_| node.is_some()).map(|t| t.metrics.avatar);
    let quote = (!m.replied_to.is_empty() && hidden.is_none() && !nested)
        .then(|| reply_quote(ctx, m))
        .flatten();
    let has_quote = quote.is_some();
    let failed = m.mine && m.failed;
    let pending = m.mine && m.pending && !failed;
    let group: SharedString = format!("dmsg-{}", m.id).into();
    let replying = ctx.replying == Some(m.id.as_str());
    let hovered = ctx.hovered == Some(m.id.as_str());
    let pinged = pings_me(ctx, m);
    let cmd = data::command(m, ctx.commands);

    let gutter = div()
        .relative()
        .w(px(avatar_side.map_or(56., |a| a + 10.)))
        .flex_shrink_0()
        .pr(px(if avatar_side.is_some() { 10. } else { 16. }))
        .when(first, |g| {
            let key = SharedString::from(format!("av:{}", m.id));
            let (act, id, who, k) = (ctx.on_act.clone(), m.id.clone(), author.clone(), key.clone());
            g.child(
                div()
                    .id(key.clone())
                    .aria_label(ctx.store.chat_name(&author, &ctx.chat.id))
                    .relative()
                    .mt(px(if has_quote { 26. } else if avatar_side.is_some() { 0. } else { 2. }))
                    .when(!ctx.overlay, |d| {
                        d.cursor_pointer()
                            .on_click(move |_, w, cx| act(&id, Act::Mini(who.clone(), k.clone()), w, cx))
                            .on_mouse_down(gpui::MouseButton::Right, author_menu(ctx, m, &author, &key))
                    })
                    .when(ctx.hover_head == Some(index), |d| d.motion_live())
                    .child(avatar(ctx.store, &author, avatar_side.unwrap_or(40.)))
                    .child(crate::kit::anchor(ctx.anchors, key)),
            )
        })
        .when_some(cmd.as_ref().filter(|_| !first), |g, _| {
            let key = SharedString::from(format!("av:{}", m.id));
            let (act, id, who, k) = (ctx.on_act.clone(), m.id.clone(), author.clone(), key.clone());
            g.flex().justify_center().child(
                div()
                    .id(key.clone())
                    .aria_label(ctx.store.chat_name(&author, &ctx.chat.id))
                    .mt(px(if has_quote { 24.5 } else { -1.5 }))
                    .when(!ctx.overlay, |d| {
                        d.cursor_pointer()
                            .on_click(move |_, w, cx| act(&id, Act::Mini(who.clone(), k.clone()), w, cx))
                            .on_mouse_down(gpui::MouseButton::Right, author_menu(ctx, m, &author, &key))
                    })
                    .child(avatar(ctx.store, &author, 24.))
                    .child(crate::kit::anchor(ctx.anchors, key)),
            )
        })
        .when(!first && cmd.is_none(), |g| {
            g.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right(px(16.))
                    .text_center()
                    // The gutter keeps its width: past 140% the stamp would spill out of it.
                    .text_size(px(crate::scale::chat_f(10.).min(14.)))
                    .line_height(crate::scale::chat_px(21.))
                    .text_color(white_a(0.4))
                    .whitespace_nowrap()
                    .invisible()
                    .group_hover(group.clone(), |s| s.visible())
                    .child(data::clock(m.at)),
            )
        });

    let mut body = div().flex_1().min_w_0().pr(px(12.)).flex().flex_col();
    if let Some(pay) = ctx.store.payments.get(&m.id) {
        body = body.child(payment_bubble(ctx, m, pay));
        return row_shell(ctx, m, gap, gutter, body, pinged, replying, failed, hovered, first);
    }
    if let Some(q) = quote {
        body = body.child(dim(div()).child(q));
    }
    if first {
        body = body.child(
            div()
                .h(crate::scale::chat_px(24.))
                .mb(px(-2.))
                .flex()
                .items_center()
                .gap(px(8.))
                .min_w_0()
                .child({
                    let key = SharedString::from(format!("au:{}", m.id));
                    let (act, id, who, k) = (ctx.on_act.clone(), m.id.clone(), author.clone(), key.clone());
                    div()
                        .id(key.clone())
                        .relative()
                        .top(px(1.))
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .font_weight(FontWeight::BOLD)
                        .text_size(crate::scale::chat_px(15.))
                        .line_height(crate::scale::chat_px(19.5))
                        .text_color(c(crate::community::author_colour(ctx.store, &ctx.chat.id, &author).unwrap_or(0xffffff)))
                        .when(!ctx.overlay, |d| {
                            d.cursor_pointer()
                                .hover(|d| d.underline())
                                .on_click(move |_, w, cx| act(&id, Act::Mini(who.clone(), k.clone()), w, cx))
                                .on_mouse_down(gpui::MouseButton::Right, author_menu(ctx, m, &author, &key))
                        })
                        .child(ctx.store.chat_name(&author, &ctx.chat.id))
                        .child(crate::kit::anchor(ctx.anchors, key))
                })
                .children(crate::community::author_badge(
                    ctx.store,
                    &ctx.chat.id,
                    &author,
                ))
                .children(timeout_mark(
                    ctx.store,
                    ctx.store.community_of(&ctx.chat.id).map(|c| c.community_id.as_str()),
                    &author,
                ))
                .children(node.filter(|n| n.op).map(|_| op_tag()))
                .child(match tree {
                    Some(_) => dated(ctx, m).into_any_element(),
                    None => div()
                        .flex_shrink_0()
                        .text_size(crate::scale::chat_px(12.))
                        .text_color(white_a(0.4))
                        .child(data::clock(m.at))
                        .into_any_element(),
                })
                .children(node.filter(|n| n.new).map(|_| new_dot(&m.id))),
        );
    }
    if let Some(why) = hidden {
        let ids: Vec<String> = if run > 1 {
            ctx.chat.messages[index..]
                .iter()
                .filter(|o| o.npub == m.npub && ctx.store.hidden(ctx.chat, o) == Some(data::Hidden::Blocked))
                .take(run as usize)
                .map(|o| o.id.clone())
                .collect()
        } else {
            vec![m.id.clone()]
        };
        let label: SharedString = if run > 1 { crate::t::hidden_blocked_run(run) } else { why.label() };
        body = body.child(hidden_toggle(ctx, m, why, label, Act::Unveil(ids)));
        return row_shell(ctx, m, gap, gutter, body, false, replying, failed, hovered, first);
    }
    if let Some(why) = revealed.filter(|_| shown > 0) {
        let ids = ctx.chat.messages[index..].iter().take(shown as usize).map(|o| o.id.clone()).collect();
        let what = if shown > 1 && why == data::Hidden::Blocked { crate::t::hidden_blocked_run(shown) } else { why.label() };
        body = body.child(hidden_toggle(ctx, m, why, crate::t::hidden_hide(what.as_ref()), Act::Veil(ids)));
    }
    body = body.child(
        dim(div())
            .when(pending || failed, |d| d.opacity(0.6))
            .children(m.title.as_deref().filter(|_| tree.is_none_or(|t| t.post != m.id)).map(|t| {
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_size(crate::scale::chat_px(16.))
                    .line_height(crate::scale::chat_px(22.))
                    .text_color(white_a(0.95))
                    .child(SharedString::from(t.to_string()))
            }))
            .children((!captionless(m)).then(|| content(ctx, m, cmd)))
            .children(crate::botui::view(ctx, m))
            .children(m.poll.as_deref().map(|p| poll_card(ctx, m, p)))
            .children(m.xdc_invite.as_deref().map(|i| game_invite_card(ctx, m, i)))
            .children(m.xdc_invite.is_none().then(|| crate::attachments::attachments(ctx, m)).flatten())
            // Marks on a file with no text go under it, not on an empty line above.
            .children(captionless(m).then(|| content(ctx, m, None)))
            .children(crate::payaddr::detect(&m.content).map(|coin| {
                let (act, id) = (ctx.on_act.clone(), m.id.clone());
                crate::payaddr::card(&m.id, &coin, move |uri, w, cx| act(&id, Act::Text(Target::Link(uri.into())), w, cx))
            }))
            .children(crate::packs::cards(ctx, m))
            .when_some(m.expiration.filter(|_| !m.attachments.is_empty()), |d, at| {
                d.child(
                    div().h(crate::scale::chat_px(21.)).relative().child(
                        div()
                            .id(SharedString::from(format!("{}-sd", m.id)))
                            .absolute()
                            .top(px(11.1))
                            .left(px(6.))
                            .size(px(12.))
                            .opacity(0.4)
                            .hover(|s| s.opacity(1.))
                            .tooltip(move |w, cx| {
                                let left = at as i64 - vector_core::clock::now_secs() as i64;
                                let text = if left > 0 {
                                    crate::t::msg_dissolves_in(countdown(left as u64))
                                } else {
                                    crate::t::msg_dissolving()
                                };
                                crate::kit::tooltip(text)(w, cx)
                            })
                            .child(svg().path("ui/self-destruct.svg").size_full().text_color(c(ACCENT))),
                    )
                    .when(cfg!(target_os = "android"), |d| {
                        d.child(
                            div()
                                .absolute()
                                .top(px(9.))
                                .left(px(21.))
                                .text_size(crate::scale::chat_px(10.))
                                .line_height(crate::scale::chat_px(14.))
                                .text_color(white_a(0.45))
                                .child(dissolve_label(at)),
                        )
                    }),
                )
            })
            .when(!ctx.held && !m.content.is_empty(), |d| {
                d.children(
                    crate::newchat::invite_card_keys(&m.content)
                        .into_iter()
                        .map(|k| invite_card(ctx, m, k)),
                )
            })
            .children(crate::embeds::cards(ctx, m))
            .children(crate::attachments::xdc_url_card(ctx, m))
            .when(!m.attachments.is_empty() || crate::backend::xdcurl::find(&m.content).is_none(), |d| {
                d.children(crate::linkcard::card(ctx, m))
            }),
    );
    if let Some(reason) = ctx.fail_reasons.get(&m.id).filter(|_| failed) {
        body = body.child(
            dim(div())
                .mt(px(4.))
                .text_size(crate::scale::chat_px(12.))
                .line_height(crate::scale::chat_px(16.2))
                .text_color(c(DANGER))
                .child(reason.clone()),
        );
    }
    if let Some(r) = reactions(ctx, m) {
        body = body.child(dim(div()).child(r));
    }
    if tree.is_none() && m.title.is_some() && m.thread.is_none() {
        let (act, id) = (ctx.on_act.clone(), m.id.clone());
        let count = ctx.forum.counts.get(&m.id).copied().unwrap_or_else(|| ctx.chat.messages.iter().filter(|c| c.thread.as_deref() == Some(m.id.as_str())).count() as u32);
        body = body.child(crate::forum::comments_button(&m.id, count, Rc::new(move |w, cx| act(&id, Act::Thread, w, cx))));
    } else if let Some(p) = ctx.forum.threads.get(&m.id).filter(|p| p.comments > 0 && ctx.forum.root.is_none() && tree.is_none()) {
        let (act, id) = (ctx.on_act.clone(), m.id.clone());
        body = body.child(crate::forum::thread_chip(ctx.store, p, Rc::new(move |w, cx| act(&id, Act::Thread, w, cx))));
    }
    row_shell(ctx, m, gap, gutter, body, pinged, replying, failed, hovered, first)
}

fn thread_lines(ctx: &Ctx, key: &str, node: &crate::forum::Node, metrics: crate::forum::Metrics, middle: f32) -> Vec<AnyElement> {
    let (close, light) = (ctx.on_act.clone(), ctx.on_act.clone());
    let row = key.to_string();
    crate::forum::rails(
        key,
        node,
        metrics,
        ctx.forum.lit.as_deref(),
        middle,
        Rc::new(move |id, w, cx| close(id, Act::Branch(Branch::Close), w, cx)),
        Rc::new(move |id, on, w, cx| light(id, Act::Branch(Branch::Lit(on, row.clone())), w, cx)),
    )
}

/// The header's date, with the whole of it on hover.
fn dated(ctx: &Ctx, m: &Message) -> impl IntoElement {
    let full = crate::data::local(m.at);
    // "Today at …" until midnight.
    let now = crate::data::local(ctx.store.now_ms());
    gpui::keyed_for(std::time::Duration::from_secs(86_400 - u64::from(chrono::Timelike::num_seconds_from_midnight(&now).min(86_399))));
    let tip: SharedString = crate::dates::date_time(&full, crate::dates::DateStyle::Full, crate::dates::Clock::SHORT).into();
    div()
        .id(SharedString::from(format!("when-{}", m.id)))
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_size(crate::scale::chat_px(12.))
        .text_color(white_a(0.4))
        .tip(tip)
        .child(crate::forum::stamp(ctx.store.now_ms(), m.at))
}

/// Marks the post author's comments.
fn op_tag() -> impl IntoElement {
    div()
        .flex_shrink_0()
        .px(px(4.))
        .rounded(px(4.))
        .bg(white_a(0.1))
        .text_size(crate::scale::chat_px(10.))
        .line_height(crate::scale::chat_px(15.))
        .font_weight(FontWeight::BOLD)
        .text_color(white_a(0.7))
        .child(crate::t::forum_op())
}

fn new_dot(id: &str) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("new-{id}")))
        .flex_shrink_0()
        .size(px(6.))
        .rounded_full()
        .bg(c(ACCENT))
        .tip(crate::t::forum_unread())
}

/// The round + that a closed comment and a stub open by.
fn plus(side: f32) -> gpui::Div {
    div()
        .size(px(side))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_1()
        .border_color(white_a(0.22))
        .child(svg().path("icons/plus.svg").size(px(side * 0.5)).text_color(white_a(0.75)))
}

/// A closed comment: its header alone, with what it hides.
fn closed_row(ctx: &Ctx, m: &Message, author: &str, node: &crate::forum::Node, metrics: crate::forum::Metrics) -> AnyElement {
    const SIDE: f32 = 24.;
    let top = crate::forum::row_top(node.level);
    let act = ctx.on_act.clone();
    let id = m.id.clone();
    div()
        .id(SharedString::from(format!("closed-{}", m.id)))
        .relative()
        .w_full()
        .pl(px(metrics.left(node.level) + 3.))
        .pr(px(12.))
        .pt(px(top))
        .pb(px(2.))
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .font_family(RUBIK)
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.03)))
        .aria_label(crate::t::forum_expand())
        .on_click(move |_, w, cx| act(&id, Act::Branch(Branch::Open), w, cx))
        // The row's left border is absent here, so the lines sit where its neighbours draw theirs.
        .child(div().absolute().top_0().bottom_0().left(px(3.)).right_0().children(thread_lines(ctx, &m.id, node, metrics, top + SIDE / 2.)))
        .child(div().w(px(metrics.avatar)).flex().justify_center().child(plus(18.)))
        .child(
            div()
                .h(px(SIDE))
                .flex()
                .items_center()
                .gap(px(8.))
                .min_w_0()
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::BOLD)
                        .text_size(crate::scale::chat_px(13.))
                        .text_color(white_a(0.55))
                        .child(ctx.store.chat_name(author, &ctx.chat.id)),
                )
                .child(dated(ctx, m))
                .when(node.replies > 0, |d| {
                    d.child(
                        div()
                            .flex_shrink_0()
                            .text_size(crate::scale::chat_px(12.))
                            .text_color(white_a(0.55))
                            .child(crate::t::forum_replies(node.replies as i64)),
                    )
                })
                .children((node.new || node.new_below > 0).then(|| new_dot(&m.id))),
        )
        .into_any_element()
}

/// The stub deep replies fold behind.
pub fn more_row(ctx: &Ctx, parent: &str) -> AnyElement {
    const SIDE: f32 = 26.;
    let Some(tree) = ctx.forum.tree.as_ref() else { return div().into_any_element() };
    let key = crate::forum::more_key(parent);
    let Some(node) = tree.nodes.get(&key) else { return div().into_any_element() };
    let metrics = tree.metrics;
    let act = ctx.on_act.clone();
    let id = parent.to_string();
    div()
        .relative()
        .w_full()
        .pl(px(metrics.left(node.level) + 3.))
        .pt(px(4.))
        .flex()
        .font_family(RUBIK)
        .child(div().absolute().top_0().bottom_0().left(px(3.)).right_0().children(thread_lines(ctx, &key, node, metrics, 4. + SIDE / 2.)))
        .child(
            div()
                .id(SharedString::from(format!("more-{parent}")))
                .h(px(SIDE))
                .pr(px(10.))
                .flex()
                .items_center()
                .gap(px(8.))
                .rounded(px(13.))
                .cursor_pointer()
                .text_size(crate::scale::chat_px(12.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(white_a(0.65))
                .hover(|d| d.bg(white_a(0.06)).text_color(c(0xffffff)))
                .on_click(move |_, w, cx| act(&id, Act::Branch(Branch::More), w, cx))
                .child(div().w(px(metrics.avatar)).flex().justify_center().child(plus(18.)))
                .child(crate::t::forum_more_replies(node.replies as i64))
                .when(node.new_below > 0, |d| {
                    d.child(div().text_color(c(ACCENT)).child(crate::t::forum_new_replies(node.new_below as i64)))
                }),
        )
        .into_any_element()
}

/// `.dmsg-hidden-toggle`: what a collapsed row says in its place, or the line that collapses a
/// shown run again.
fn hidden_toggle(ctx: &Ctx, m: &Message, why: data::Hidden, label: SharedString, on: Act) -> AnyElement {
    let (act, id) = (ctx.on_act.clone(), m.id.clone());
    let icon = if matches!(why, data::Hidden::NoSend | data::Hidden::TimedOut) { "icons/clock.svg" } else { "icons/cancel.svg" };
    div()
        .flex()
        .child(
            div()
                .id(SharedString::from(format!("unveil:{}", m.id)))
                .flex()
                .items_center()
                .gap(px(5.))
                .cursor_pointer()
                .italic()
                .font_family(RUBIK)
                .text_size(crate::scale::chat_px(15.))
                .line_height(crate::scale::chat_px(21.))
                .text_color(white_a(0.3))
                .on_click(move |_, w, cx| act(&id, on.clone(), w, cx))
                .child(svg().path(icon).size(px(14.)).flex_shrink_0().text_color(white_a(0.3)))
                .child(label),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn row_shell(
    ctx: &Ctx,
    m: &Message,
    gap: f32,
    gutter: gpui::Div,
    body: gpui::Div,
    pinged: bool,
    replying: bool,
    failed: bool,
    hovered: bool,
    first: bool,
) -> AnyElement {
    let group: SharedString = format!("dmsg-{}", m.id).into();
    let held = ctx.menu == Some(m.id.as_str());
    let swiped = ctx.swiped.filter(|(id, _)| *id == m.id).map(|(_, s)| s);
    if swiped.is_some() {
        gpui::keyed_volatile();
    }
    let tree = ctx.forum.tree.as_ref();
    let comment = tree.and_then(|t| Some((t.nodes.get(&m.id)?, t.metrics)));
    let left = comment.map_or(12., |(n, metrics)| metrics.left(n.level));
    let top = comment.map_or(0., |(n, _)| crate::forum::row_top(n.level));
    let lines = comment.map(|(n, metrics)| thread_lines(ctx, &m.id, n, metrics, top + metrics.avatar / 2.));
    // The swipe is followed by what stays put, as the row slides out from under the finger.
    div()
        .id(SharedString::from(format!("{}-swipe", m.id)))
        .pt(px(gap))
        .relative()
        .on_scroll({
            let (act, id) = (ctx.on_act.clone(), m.id.clone());
            move |e, w, cx| {
                if e.source == gpui::ScrollSource::Touch {
                    act(&id, Act::Swipe(e.clone()), w, cx)
                }
            }
        })
        .children(swiped.filter(|s| s.chip > 0.).map(|s| swipe_chip(&m.id, s, gap)))
        .child(
            div()
                .id(SharedString::from(m.id.clone()))
                .role(gpui::Role::ListItem)
                .when_some(swiped, |d, s| d.left(px(s.off)))
                .when(ctx.cursor == Some(m.id.as_str()), |d| {
                    d.aria_active_descendant().child(
                        div().absolute().inset_0().border_2().border_color(c(ACCENT)).rounded(px(6.)),
                    )
                })
                .group(group)
                .motion_host()
                .relative()
                .on_hover({
                    let (act, id) = (ctx.on_act.clone(), m.id.clone());
                    move |h, w, cx| act(&id, Act::Hover(*h), w, cx)
                })
                .on_mouse_down(gpui::MouseButton::Right, {
                    let (act, id) = (ctx.on_act.clone(), m.id.clone());
                    move |e, w, cx| act(&id, Act::MessageMenu(e.position), w, cx)
                })
                .flex()
                .items_start()
                .pl(px(left))
                .pr(px(12.))
                .pt(px(top))
                .pb(px(2.))
                .children(lines.into_iter().flatten())
                .border_l(px(3.))
                .border_color(gpui::transparent_black())
                .font_family(RUBIK)
                .hover(|s| s.bg(white_a(0.03)))
                .when(pinged, |d| d.bg(c(PRIMARY).opacity(0.13)).border_color(c(PRIMARY)))
                .when(replying, |d| d.bg(white_a(0.05)).border_color(white_a(0.5)))
                .when_some(ctx.jumped.filter(|(id, _)| *id == m.id), |d, (_, t)| {
                    gpui::keyed_volatile();
                    d.bg(crate::theme::ta(crate::theme::ACCENT, jump_flash(t)))
                })
                .when(failed, |d| {
                    d.bg(crate::theme::ta(crate::theme::DANGER, 0.1)).border_color(c(DANGER))
                })
                // Last, to show over every other wash: it says which message the menu acts on.
                .when(held, |d| match () {
                    _ if failed => d.bg(crate::theme::ta(crate::theme::DANGER, 0.22)),
                    _ if pinged => d.bg(c(PRIMARY).opacity(0.24)),
                    _ => d.bg(white_a(0.1)).border_color(white_a(0.5)),
                })
                .child(gutter)
                .child(body)
                // A phone has no hover: a hold opens the menu (in a game overlay, this bar) and a swipe replies.
                .when((hovered && (ctx.overlay || !cfg!(target_os = "android"))) || ctx.picker == Some(m.id.as_str()) || ctx.quick.is_some_and(|q| q.0 == m.id), |d| {
                    d.children(toolbar(ctx, m, first))
                }),
        )
        .into_any_element()
}

/// `.dmsg-swipe-reply`: beside the swiped row's end, growing as the swipe nears a reply and lit
/// once a release would send one.
fn swipe_chip(id: &str, s: Swiped, gap: f32) -> AnyElement {
    use gpui::AnimationExt as _;
    let size = 36. * (0.4 + 0.6 * s.chip);
    let chip = div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .border_1()
        .flex()
        .items_center()
        .justify_center()
        .opacity(s.chip)
        .map(|d| {
            if s.past {
                d.bg(ca(10, 10, 10, 0.9)).border_color(c(ACCENT)).shadow(vec![
                    gpui::BoxShadow { color: c(ACCENT).into(), offset: gpui::point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(2.), inset: false },
                    gpui::BoxShadow { color: crate::theme::ta(crate::theme::ACCENT, 0.55), offset: gpui::point(px(0.), px(0.)), blur_radius: px(18.), spread_radius: px(3.), inset: false },
                    gpui::BoxShadow { color: ca(0, 0, 0, 0.4), offset: gpui::point(px(0.), px(3.)), blur_radius: px(10.), spread_radius: px(0.), inset: false },
                ])
            } else {
                d.bg(ca(18, 18, 18, 0.82)).border_color(white_a(0.1)).shadow(vec![gpui::BoxShadow {
                    color: ca(0, 0, 0, 0.4),
                    offset: gpui::point(px(0.), px(3.)),
                    blur_radius: px(10.),
                    spread_radius: px(0.),
                    inset: false,
                }])
            }
        });
    let icon = svg().path("icons/reply.svg").size(px(18. * (0.4 + 0.6 * s.chip))).text_color(if s.past { c(ACCENT) } else { white_a(0.88) });
    let chip = if s.past {
        // `dmsg-swipe-pop` on the glyph, and `dmsg-swipe-ring` pulsing out from the chip.
        let key = format!("swipe-{id}-{}", s.crossings);
        chip.child(
            gpui::zoom(icon)
                .with_animation(
                    SharedString::from(format!("{key}-pop")),
                    gpui::Animation::new(std::time::Duration::from_millis(340)).with_easing(crate::kit::bezier(0.34, 1.56, 0.64, 1.)),
                    |z, t| z.scale(1. + 0.38 * (1. - (2. * t - 1.).abs())),
                ),
        )
        .child(
            gpui::zoom(div().absolute().size(px(size)).rounded_full().border_2().border_color(c(ACCENT)))
                .with_animation(
                    SharedString::from(format!("{key}-ring")),
                    gpui::Animation::new(std::time::Duration::from_millis(520)).with_easing(crate::kit::bezier(0., 0., 0.58, 1.)),
                    |z, t| z.scale(1. + 0.95 * t).opacity(0.22 * (1. - t)),
                ),
        )
    } else {
        chip.child(icon)
    };
    div()
        .absolute()
        .top(px(gap))
        .bottom_0()
        .right(px(22.))
        .w(px(36.))
        .flex()
        .items_center()
        .justify_center()
        .child(chip)
        .into_any_element()
}

fn author_of(ctx: &Ctx, m: &Message) -> String {
    if m.mine {
        ctx.store.my_npub.clone()
    } else {
        m.npub.clone().unwrap_or_else(|| ctx.chat.id.clone())
    }
}

/// The side of an emoji sent alone, in points.
pub(crate) const JUMBO: f32 = 50.;
/// The most emoji a message of nothing else shows that large.
pub(crate) const JUMBO_MOST: usize = 6;
/// An emoji in text, against the text's size.
pub(crate) const EMOJI_EM: f32 = 1.15;
/// A reaction's emoji.
pub(crate) const REACTION: f32 = 16.;

enum Jumbo {
    /// The twemoji asset and the character.
    Stock(SharedString, SharedString),
    /// A tagged `:shortcode:` with its `:code:`, drawn once it has loaded.
    Custom(Option<std::sync::Arc<gpui::RenderImage>>, SharedString),
    /// A line break the sender typed.
    Break,
}

/// `.dmsg-emoji-only`: one to six emoji, stock or the message's own `:shortcode:`s, and nothing else.
fn jumbo(ctx: &Ctx, m: &Message, text: &str) -> Option<Vec<Jumbo>> {
    let custom = custom_emoji(ctx.store, ctx.media, &m.emoji_tags);
    let mut out = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (stock, code, after) = match rest.find(':') {
            Some(i) => {
                let tail = &rest[i + 1..];
                let end = tail.find(':');
                let code = end.map(|e| &tail[..e]).filter(|c| {
                    !c.is_empty()
                        && c.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '~' | '-'))
                        && m.emoji_tags.iter().any(|t| t.shortcode == *c)
                });
                match code {
                    Some(c) => (&rest[..i], Some(c), &tail[c.len() + 1..]),
                    // A colon that opens no known shortcode is text.
                    None => return None,
                }
            }
            None => (rest, None, ""),
        };
        emoji::only_emoji_count(stock)?;
        for g in unicode_segmentation::UnicodeSegmentation::graphemes(stock, true) {
            if let Some(src) = emoji::twemoji(g) {
                out.push(Jumbo::Stock(src, g.to_string().into()));
            } else if g == "\n" || g == "\r\n" {
                out.push(Jumbo::Break);
            }
        }
        if let Some(code) = code {
            match custom.as_ref().and_then(|f| f(code, crate::media::text_box(JUMBO)))? {
                crate::media::Custom::Ready(image) => out.push(Jumbo::Custom(Some(image), format!(":{code}:").into())),
                crate::media::Custom::Pending => out.push(Jumbo::Custom(None, format!(":{code}:").into())),
                crate::media::Custom::Missing(_) => return None,
            }
        }
        if out.iter().filter(|j| !matches!(j, Jumbo::Break)).count() > JUMBO_MOST {
            return None;
        }
        rest = after;
    }
    out.iter().any(|j| !matches!(j, Jumbo::Break)).then_some(out)
}

/// A message's text with its colour spans marked for `markdown::parse` and its times as codes,
/// and the colours the marks index: none when nothing is coloured.
pub fn effects<'a>(content: &'a str, spans: &[vector_core::text_spans::TextSpan]) -> (std::borrow::Cow<'a, str>, Vec<vector_core::text_color::ColorSpan>) {
    use vector_core::text_spans::TextSpan;
    let colors: Vec<vector_core::text_color::ColorSpan> = spans
        .iter()
        .filter_map(|s| match s {
            TextSpan::Color(c) => Some(c.clone()),
            _ => None,
        })
        .collect();
    let times: Vec<(usize, usize)> = spans
        .iter()
        .filter_map(|s| match s {
            TextSpan::Time(t) => Some((t.from as usize, t.to as usize)),
            _ => None,
        })
        .collect();
    let marked = crate::textcolor::mark(content, &colors, &times);
    let content = match &marked {
        Some((text, at)) => {
            let moved = |x: u32, inclusive: bool| {
                x + at.iter().filter(|&&a| if inclusive { a <= x as usize } else { a < x as usize }).count() as u32
            };
            let spans: Vec<TextSpan> = spans
                .iter()
                .filter_map(|s| match s {
                    TextSpan::Time(t) => Some(TextSpan::Time(vector_core::text_time::TimeSpan {
                        from: moved(t.from, true),
                        to: moved(t.to, false),
                        ..t.clone()
                    })),
                    _ => None,
                })
                .collect();
            std::borrow::Cow::Owned(crate::texttime::spans_to_codes(text, &spans).into_owned())
        }
        None => crate::texttime::spans_to_codes(content, spans),
    };
    (content, if marked.is_some() { colors } else { Vec::new() })
}

/// A message's NIP-30 tags as the renderer asks for them: a web URL through the emoji cache,
/// a fixture's path from beside its file.
pub fn custom_emoji<'a>(
    store: &'a Store,
    media: &'a std::cell::RefCell<crate::media::Media>,
    tags: &'a [vector_core::types::EmojiTag],
) -> Option<impl Fn(&str, f32) -> Option<crate::media::Custom> + 'a> {
    (!tags.is_empty()).then(move || {
        move |code: &str, pt: f32| {
            let tag = tags.iter().find(|t| t.shortcode == code)?;
            Some(media.borrow_mut().custom_text(&emoji_source(store, &tag.url), pt))
        }
    })
}

pub fn emoji_source(store: &Store, url: &str) -> String {
    // Fixtures name their pictures under a reserved host, beside the fixture file.
    match url.strip_prefix("https://ref.invalid/") {
        Some(path) => store.media_root.join(path).to_string_lossy().into_owned(),
        None => url.to_string(),
    }
}

/// `.dmsg-command-line`: "JSKitty ran /roll with Concordia", the arguments left out.
fn command_line(ctx: &Ctx, m: &Message, name: String, bot: Option<String>) -> AnyElement {
    let author = if m.mine { ctx.store.my_npub.clone() } else { m.npub.clone().unwrap_or_default() };
    let to = |npub: String| {
        let act = ctx.on_act.clone();
        let id = m.id.clone();
        move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| {
            act(&id, Act::Text(Target::Mention(npub.clone().into())), w, cx)
        }
    };
    let word = |t: &'static str| div().child(t);
    let accent = |d: gpui::Stateful<gpui::Div>| {
        d.not_italic()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(c(PRIMARY))
            .cursor_pointer()
            .hover(|s| s.underline())
    };
    let rerun = {
        let act = ctx.on_act.clone();
        let (id, name) = (m.id.clone(), name.clone());
        move |_: &gpui::ClickEvent, w: &mut Window, cx: &mut App| act(&id, Act::Rerun(name.clone()), w, cx)
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(crate::scale::chat_px(4.))
        .text_size(crate::scale::chat_px(13.))
        .line_height(crate::scale::chat_px(21.))
        .italic()
        .text_color(white_a(0.45))
        .child(
            div()
                .id(SharedString::from(format!("cmd-author-{}", m.id)))
                .not_italic()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(white_a(0.8))
                .child(ctx.store.name(&author))
                .when(!ctx.overlay, |d| d.cursor_pointer().on_click(to(author.clone()))),
        )
        .child(word("ran"))
        .child(accent(div().id(SharedString::from(format!("cmd-name-{}", m.id))).child(format!("/{name}"))).on_click(rerun))
        .when_some(bot, |d, bot| {
            d.child(word("with")).child(
                div()
                    .id(SharedString::from(format!("cmd-bot-{}", m.id)))
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(avatar(ctx.store, &bot, crate::scale::chat_f(15.)))
                    .child(accent(div().id("bot-name").max_w(crate::scale::chat_px(22. * 7.)).truncate().child(ctx.store.name(&bot))))
                    .when(!ctx.overlay, |d| d.on_click(to(bot.clone()))),
            )
        })
        .into_any_element()
}

fn captionless(m: &Message) -> bool {
    !m.attachments.is_empty() && m.content.trim().is_empty()
}

/// `.dmsg-content`: the text, then its trailing marks.
fn content(ctx: &Ctx, m: &Message, cmd: Option<(String, Option<String>)>) -> AnyElement {
    if let Some((name, bot)) = cmd {
        return command_line(ctx, m, name, bot);
    }
    let empty = HashSet::new();
    let revealed = ctx.revealed.get(&m.id).unwrap_or(&empty);
    let id = m.id.clone();
    let act = ctx.on_act.clone();
    let click: OnClick = Rc::new(move |t, w, cx| act(&id, Act::Text(t), w, cx));
    let _selectable = crate::select::Scope::enter(m.at, &m.id);
    let translation = ctx.translations.get(&m.id);
    let (content, colors) = match translation.and_then(|t| t.text(&m.content)) {
        Some(text) => (std::borrow::Cow::Borrowed(text), Vec::new()),
        None => effects(&m.content, &m.text_spans),
    };
    let mut text = crate::newchat::replace_invite_links(&content, "");
    if let std::borrow::Cow::Owned(s) = crate::packs::strip(&text) {
        text = s.into();
    }
    if !ctx.held && !ctx.media.borrow().web_previews_off {
        if let std::borrow::Cow::Owned(s) = crate::embeds::strip(&text) {
            text = s.into();
        }
    }

    // Emoji-only, up to six: jumbo glyphs (`.dmsg-emoji-only`).
    let headed = text.lines().any(|l| {
        let t = l.trim_start();
        t.starts_with("-# ")
            || (t.starts_with('#') && t.trim_start_matches('#').starts_with([' ', '\t']))
    });
    let bare: std::borrow::Cow<str> = if !colors.is_empty() {
        text.chars().filter(|&c| !crate::textcolor::is_sentinel(c)).collect::<String>().into()
    } else {
        text.as_ref().into()
    };
    if !headed && let Some(glyphs) = jumbo(ctx, m, &bare) {
        let mut lines = div().flex().flex_col().py(px(4.));
        let mut row = div().flex().items_center().min_h(crate::scale::chat_px(50.));
        for (n, glyph) in glyphs.into_iter().enumerate() {
            let (el, alt) = match glyph {
                Jumbo::Break => {
                    lines = lines.child(std::mem::replace(&mut row, div().flex().items_center().min_h(crate::scale::chat_px(50.))));
                    continue;
                }
                Jumbo::Stock(src, alt) => (img(src).size(crate::scale::chat_px(50.)).flex_shrink_0().into_any_element(), Some(alt)),
                Jumbo::Custom(Some(image), alt) => (
                    img(gpui::ImageSource::Render(image))
                        .size(px(crate::media::text_box(crate::scale::chat_f(JUMBO))))
                        .object_fit(gpui::ObjectFit::Contain)
                        .flex_shrink_0()
                        .into_any_element(),
                    Some(alt),
                ),
                Jumbo::Custom(None, _) => (crate::kit::emoji_loading(crate::scale::chat_f(50.)).into_any_element(), None),
            };
            let el = match alt {
                Some(alt) => {
                    let (act, id) = (ctx.on_act.clone(), m.id.clone());
                    div()
                        .id(SharedString::from(format!("jumbo-{}-{n}", m.id)))
                        .flex_shrink_0()
                        .tooltip({
                            let alt = alt.clone();
                            crate::kit::tooltip_lazy(move || crate::emoji::hover_name(&alt).unwrap_or_default())
                        })
                        .when(!ctx.overlay, |d| {
                            d.cursor_pointer().on_click(move |_, w, cx| act(&id, Act::Text(Target::Emoji(alt.clone())), w, cx))
                        })
                        .child(el)
                        .into_any_element()
                }
                None => el,
            };
            row = row.child(el);
        }
        return div()
            .flex()
            .items_end()
            .child(lines.child(row))
            .children(marks(m))
            .into_any_element();
    }

    let custom = custom_emoji(ctx.store, ctx.media, &m.emoji_tags);
    let chips = tag_chips(ctx, m);
    let here = ctx.store.community_of(&ctx.chat.id).map(|c| c.community_id.clone());
    let md = markdown::Ctx {
        base: base_look(),
        revealed,
        now: ctx.store.now_ms() as f64 / 1000.,
        mention: Some(&|npub: &str| ctx.store.chat_name(npub, &ctx.chat.id)),
        tags: &chips,
        mask: Some(&|t: &str| ctx.store.stream_mask(t)),
        colors: &colors,
        go: Some(&|url: &str, look: &crate::inline::Look| crate::golinks::pill(ctx.store, url, here.as_deref(), look)),
        custom: custom
            .as_ref()
            .map(|f| f as &dyn Fn(&str, f32) -> Option<crate::media::Custom>),
    };
    let mut blocks = markdown::cache::parse(&ctx.chat.id, &m.id, text.trim(), &md);
    let mut trail = trailing_atoms(m);
    if let Some(tag) = translation.and_then(crate::translation::tag) {
        if trail.is_empty() {
            trail.push(Atom::Text { text: " ".into(), look: base_look(), kind: Kind::Plain });
        }
        trail.push(Atom::Gap(6.));
        trail.push(tag);
    } else if ctx.translations.waiting(&m.id) {
        trail.push(Atom::Ring(None));
    }
    if !trail.is_empty() {
        match last_para(&mut blocks) {
            Some(p) => {
                let mut atoms: Vec<Atom> = p.atoms.iter().cloned().collect();
                atoms.extend(trail);
                p.atoms = atoms.into();
            }
            None => blocks.push(Block::Para(Para {
                atoms: trail.into(),
                base: base_look(),
                kind: ParaKind::Text,
            })),
        }
    }
    let mut col = dir_auto(div().flex().flex_col(), &blocks);
    let pieces = linked_pictures(ctx, &m.id, blocks);
    let mut prev_bottom: Option<f32> = None;
    let mut prev_para = false;
    let count = pieces.len();
    for (i, piece) in pieces.iter().enumerate() {
        let b = match piece {
            Piece::Block(b, _) => b,
            Piece::Picture { image, w, h, ext, src, url } => {
                // `.inline-image`: its own size, no taller than 400px nor wider than the bubble.
                let open = crate::viewer::Open {
                    image: image.clone(),
                    w: *w,
                    h: *h,
                    full: Some(crate::viewer::Full::linked(src)),
                };
                let s = (400. / *h as f32).min(1.);
                let (mut w, mut h) = (*w as f32 * s, *h as f32 * s);
                // Sized in pixels: left to its ratio, the picture is measured at its decoded
                // height, which a big animation shrinks, and painted taller over the next row.
                if ctx.content_w > 0. && w > ctx.content_w {
                    h *= ctx.content_w / w;
                    w = ctx.content_w;
                }
                let (on_act, mid) = (ctx.on_act.clone(), m.id.clone());
                let live = ctx.media.borrow().live_of(src);
                let gif = ext == "gif" || live.is_some();
                let size = (open.w, open.h);
                let star = (gif && crate::gifstar::roomy(w, h) && (crate::gifstar::is_fav(url) || crate::gifstar::busy(url) || ctx.hovered == Some(m.id.as_str()))).then(|| {
                    let faved = {
                        let (act, mid) = (ctx.on_act.clone(), m.id.clone());
                        Rc::new(move |win: &mut gpui::Window, cx: &mut gpui::App| act(&mid, Act::GifFaved, win, cx)) as Rc<dyn Fn(&mut gpui::Window, &mut gpui::App)>
                    };
                    crate::gifstar::star(url, crate::gifstar::Vis::Always, size, None, faved)
                });
                let menu = gif.then(|| {
                    let (act, mid, url) = (ctx.on_act.clone(), m.id.clone(), url.clone());
                    move |e: &gpui::MouseDownEvent, win: &mut gpui::Window, cx: &mut gpui::App| {
                        cx.stop_propagation();
                        act(&mid, Act::GifMenu(url.clone(), size, e.position), win, cx)
                    }
                });
                let viewer = !ctx.overlay;
                col = col.child(
                    crate::nativemenu::picture(div(), image)
                        .id(SharedString::from(format!("linked-{}-{i}", m.id)))
                        .relative()
                        .w(px(w))
                        .max_w_full()
                        .when_some(menu, |d, menu| d.on_mouse_down(gpui::MouseButton::Right, menu))
                        .when(viewer, |d| {
                            d.cursor_pointer().on_click(move |_, win, cx| {
                                cx.stop_propagation();
                                on_act(&mid, Act::View(open.clone()), win, cx)
                            })
                        })
                        .child(match live {
                            Some(live) => div()
                                .w_full()
                                .h(px(h))
                                .hover(|s| s.opacity(0.9))
                                .child(crate::media::live_picture(live, px(8.), gpui::ObjectFit::Cover).size_full())
                                .into_any_element(),
                            None => img(image.clone())
                                .object_fit(gpui::ObjectFit::Cover)
                                .w_full()
                                .h(px(h))
                                .rounded(px(8.))
                                .hover(|s| s.opacity(0.9))
                                .into_any_element(),
                        })
                        .when(ctx.media.borrow().image_types, |d| d.children(crate::attachments::ext_badge(ext, w, h)))
                        .children(star),
                );
                prev_bottom = Some(0.);
                prev_para = false;
                continue;
            }
        };
        let cont = matches!(piece, Piece::Block(_, true));
        let (top, bottom) = margins(b, i == 0, i + 1 == count);
        let is_para = matches!(b, Block::Para(p) if p.kind == ParaKind::Text);
        let gap = match prev_bottom {
            Some(_) if cont => 0.,
            // Consecutive paragraphs sit a blank line apart (`<br><br>`).
            Some(_) if is_para && prev_para => crate::scale::chat_f(TEXT_LH),
            Some(pb) => pb.max(top),
            None => top,
        };
        col = col.child(div().mt(px(gap)).child(block(
            b,
            &format!("{}-{i}", m.id),
            &click,
        )));
        prev_bottom = Some(bottom);
        prev_para = is_para;
    }
    if let Some(pb) = prev_bottom {
        col = col.child(div().h(px(pb)));
    }
    col.into_any_element()
}

enum Piece {
    /// A block, and whether it continues the paragraph a picture split.
    Block(Block, bool),
    Picture {
        image: Arc<gpui::RenderImage>,
        w: u32,
        h: u32,
        /// The type its link names (`getExtensionFromUrl`), for the badge.
        ext: String,
        /// What the linked cache reads it from, for the viewer's full-size copy.
        src: String,
        /// The link as written, which a favourite keeps.
        url: String,
    },
}

/// `getExtensionFromUrl`: what follows the last dot of the link's path.
fn url_ext(url: &str) -> String {
    let path = url::Url::parse(url).map(|u| u.path().to_string()).unwrap_or_else(|_| url.split(['?', '#']).next().unwrap_or("").to_string());
    match path.rfind('.') {
        Some(i) if i + 1 < path.len() && !path[i + 1..].contains('/') => path[i + 1..].to_lowercase(),
        _ => String::new(),
    }
}

/// `isImageUrl`: the path ends in a picture's extension, or the text names one anywhere.
/// A link straight to a video file the player opens.
pub fn is_video_url(url: &str) -> bool {
    video_link(url).is_some()
}

/// `token` as an https link to a video file, without the punctuation prose wraps it in.
pub fn video_link(token: &str) -> Option<&str> {
    let url = token
        .trim_start_matches(['(', '<', '[', '"', '\''])
        .trim_end_matches([')', '>', ']', '"', '\'', '.', ',', '!', '?', ';', ':']);
    let path = url.split(['?', '#']).next().unwrap_or("");
    let named = path.rsplit_once('.').is_some_and(|(_, x)| ["mp4", "webm", "mov", "m4v", "3gp", "3g2"].iter().any(|e| x.eq_ignore_ascii_case(e)));
    (named && url.get(..8).is_some_and(|s| s.eq_ignore_ascii_case("https://"))).then_some(url)
}

pub fn is_image_url(url: &str) -> bool {
    const EXTS: [&str; 11] = ["png", "jpg", "jpeg", "gif", "webp", "jxl", "avif", "heic", "bmp", "ico", "svg"];
    url.split('.').skip(1).any(|rest| EXTS.iter().any(|e| rest.get(..e.len()).is_some_and(|x| x.eq_ignore_ascii_case(e))))
}

/// The picture a link names: a picture file itself, or the GIF behind a Giphy page.
pub fn picture_link(url: &str) -> Option<std::borrow::Cow<'_, str>> {
    if is_image_url(url) { Some(url.into()) } else { crate::backend::sitevideo::giphy_gif(url).map(Into::into) }
}

/// Links to pictures, as `processInlineImages` swaps them: a ring beside the link while it
/// fetches, then the picture in its place, splitting the paragraph around it.
fn linked_pictures(ctx: &Ctx, msg: &str, blocks: Vec<Block>) -> Vec<Piece> {
    let mut out = Vec::with_capacity(blocks.len());
    for b in blocks {
        let Block::Para(p) = b else {
            out.push(Piece::Block(b, false));
            continue;
        };
        if !p
            .atoms
            .iter()
            .any(|a| matches!(a, Atom::Text { kind: Kind::Link(u), .. } if picture_link(u).is_some()))
        {
            out.push(Piece::Block(Block::Para(p), false));
            continue;
        }
        let (base, kind) = (p.base.clone(), p.kind.clone());
        let para = |atoms: Vec<Atom>| {
            Block::Para(Para {
                atoms: atoms.into(),
                base: base.clone(),
                kind: kind.clone(),
            })
        };
        let mut run: Vec<Atom> = Vec::new();
        let mut cont = false;
        let atoms: Vec<Atom> = p.atoms.iter().cloned().collect();
        let mut i = 0;
        while i < atoms.len() {
            let url = match &atoms[i] {
                Atom::Text {
                    kind: Kind::Link(u),
                    ..
                } if picture_link(u).is_some() => u.clone(),
                a => {
                    run.push(a.clone());
                    i += 1;
                    continue;
                }
            };
            // The link's text, however many runs it spans.
            let mut end = i;
            while end < atoms.len()
                && matches!(&atoms[end], Atom::Text { kind: Kind::Link(u), .. } if *u == url)
            {
                end += 1;
            }
            let picture = picture_link(&url).map(|p| p.into_owned()).unwrap_or_default();
            let src = emoji_source(ctx.store, &picture);
            match ctx.media.borrow_mut().linked_in(&src, msg, crate::media::Shown::whole(if ctx.content_w > 0. { ctx.content_w } else { 800. }, 400.)) {
                Linked::Ready { image, w, h } => {
                    if !run.is_empty() {
                        out.push(Piece::Block(para(std::mem::take(&mut run)), cont));
                    }
                    out.push(Piece::Picture { image, w, h, ext: url_ext(&picture), src, url: picture.clone() });
                    cont = true;
                    // A space the link was set off by goes with it.
                    if let Some(Atom::Text { text, look, kind }) = atoms.get(end)
                        && text.starts_with(' ')
                    {
                        let rest = text.trim_start_matches(' ');
                        if !rest.is_empty() {
                            run.push(Atom::Text {
                                text: rest.to_string().into(),
                                look: look.clone(),
                                kind: kind.clone(),
                            });
                        }
                        end += 1;
                    }
                }
                Linked::Loading(pct) => {
                    run.extend(atoms[i..end].iter().cloned());
                    run.push(Atom::Ring(pct));
                }
                Linked::Failed => run.extend(atoms[i..end].iter().cloned()),
            }
            i = end;
        }
        // Text left after a picture, less the break that led to it.
        while matches!(run.first(), Some(Atom::Break)) && cont {
            run.remove(0);
        }
        if !run.is_empty() {
            out.push(Piece::Block(para(run), cont));
        }
    }
    out
}

/// The space a block keeps above and below it, by its CSS margins.
pub(crate) fn margins(b: &Block, first: bool, last: bool) -> (f32, f32) {
    let (t, bt) = match b {
        Block::Para(p) => match p.kind {
            ParaKind::Heading(_) => (p.base.size * 0.4, p.base.size * 0.15),
            _ => (0., 0.),
        },
        Block::Code { .. } | Block::Quote(_) | Block::List { .. } => (8., 8.),
        Block::Rule => (16., 16.),
        Block::Table { .. } => (10., 10.),
    };
    // A heading first or last in the text drops that margin.
    let heading = matches!(b, Block::Para(p) if matches!(p.kind, ParaKind::Heading(_)));
    (
        if heading && first { 0. } else { t },
        if heading && last { 0. } else { bt },
    )
}

pub(crate) fn block(b: &Block, key: &str, click: &OnClick) -> AnyElement {
    match b {
        Block::Para(p) => {
            let el = inline(p.atoms.clone(), p.base.clone())
                .dir_auto()
                .id(SharedString::from(key.to_string()))
                .on_click(click.clone())
                ;
            match crate::select::key_for(key) {
                Some(k) => el.selectable(k).into_any_element(),
                None => el.into_any_element(),
            }
        }
        Block::Rule => div()
            .min_w(px(192.))
            .w_full()
            .h(px(1.))
            .bg(white_a(0.2))
            .into_any_element(),
        Block::Quote(inner) => div()
            .border_l(crate::scale::chat_px(3.))
            .border_color(c(ACCENT))
            .pl(crate::scale::chat_px(12.))
            .child(stack(inner, key, click, crate::scale::chat_f(TEXT_LH)))
            .into_any_element(),
        Block::List { start, items } => {
            let mut col = div().flex().flex_col().pl(crate::scale::chat_px(24.));
            for (i, item) in items.iter().enumerate() {
                let marker: AnyElement = match start {
                    Some(n) => div()
                        .absolute()
                        .right_full()
                        .top_0()
                        .pr(crate::scale::chat_px(4.))
                        .text_size(crate::scale::chat_px(TEXT_SIZE))
                        .line_height(crate::scale::chat_px(TEXT_LH))
                        .text_color(white_a(0.85))
                        .whitespace_nowrap()
                        .child(format!("{}.", n + i as u64))
                        .into_any_element(),
                    None => div()
                        .absolute()
                        .left(crate::scale::chat_px(-15.))
                        .top(crate::scale::chat_px(8.5))
                        .size(crate::scale::chat_px(5.))
                        .rounded_full()
                        .bg(white_a(0.85))
                        .into_any_element(),
                };
                col = col.child(
                    div()
                        .relative()
                        .when(i > 0, |d| d.mt(crate::scale::chat_px(4.)))
                        .child(marker)
                        .child(stack(item, &format!("{key}-{i}"), click, crate::scale::chat_f(TEXT_LH))),
                );
            }
            col.into_any_element()
        }
        Block::Code { lang, text } => code_block(lang, text, key),
        Block::Table { align, head, rows } => table(align, head, rows, key, click),
    }
}

/// Blocks inside a quote or list item, spaced as at the top level.
/// The direction `dir="auto"` gives `blocks`: their first strong letter's, if any. Code has none.
fn starts_rtl(blocks: &[Block]) -> Option<bool> {
    fn para(p: &Para) -> Option<bool> {
        p.atoms.iter().find_map(|a| match a {
            Atom::Text { text, .. } => text.chars().find_map(|ch| match unicode_bidi::bidi_class(ch) {
                unicode_bidi::BidiClass::L => Some(false),
                unicode_bidi::BidiClass::R | unicode_bidi::BidiClass::AL => Some(true),
                _ => None,
            }),
            _ => None,
        })
    }
    blocks.iter().find_map(|b| match b {
        Block::Para(p) => para(p),
        Block::Quote(inner) => starts_rtl(inner),
        Block::List { items, .. } => items.iter().find_map(|i| starts_rtl(i)),
        Block::Table { head, rows, .. } => head.iter().chain(rows.iter().flatten()).find_map(para),
        Block::Code { .. } | Block::Rule => None,
    })
}

/// Left-to-right text keeps its bullets and quote bars on its own side in a mirrored UI.
fn dir_auto(col: gpui::Div, blocks: &[Block]) -> gpui::Div {
    col.when(gpui::layout_rtl() && starts_rtl(blocks) == Some(false), |d| d.keep_ltr())
}

pub fn stack(blocks: &[Block], key: &str, click: &OnClick, lh: f32) -> AnyElement {
    let mut col = dir_auto(div().flex().flex_col(), blocks);
    let mut prev: Option<(f32, bool)> = None;
    for (i, b) in blocks.iter().enumerate() {
        let (top, bottom) = margins(b, i == 0, i + 1 == blocks.len());
        let is_para = matches!(b, Block::Para(p) if p.kind == ParaKind::Text);
        let gap = match prev {
            Some((_, true)) if is_para => lh,
            Some((pb, _)) => pb.max(top),
            None => 0.,
        };
        col = col.child(
            div()
                .mt(px(gap))
                .child(block(b, &format!("{key}-{i}"), click)),
        );
        prev = Some((bottom, is_para));
    }
    col.into_any_element()
}

/// A code block's sideways scroll: the offset, the gesture it has latched and a thumb drag,
/// kept by its key so they outlast the renders between.
#[derive(Clone, Default)]
struct CodeScroll {
    handle: gpui::ScrollHandle,
    /// The gesture in hand, while it is the block's: when its last event came.
    latched: Rc<std::cell::Cell<Option<web_time::Instant>>>,
    /// The thumb held: where the press began and the offset then.
    drag: Rc<std::cell::Cell<Option<(gpui::Pixels, gpui::Pixels)>>>,
    /// The lines a long block builds: what was on screen at the last paint, and a margin.
    window: Rc<std::cell::Cell<(usize, usize)>>,
}

/// A code block's highlighted lines, kept while it is on screen: highlighting reads the whole
/// block, and a long one would be read again every frame.
struct Colored {
    hash: u64,
    lines: Vec<Vec<(SharedString, gpui::Hsla)>>,
    /// The widest line, once measured: a long block's lines are not all built to say so.
    widest: std::cell::Cell<Option<f32>>,
}

fn colored_cached(text: &str, lang: &str) -> Rc<Colored> {
    use std::hash::{Hash, Hasher};
    thread_local!(static CACHE: std::cell::RefCell<Vec<Rc<Colored>>> = const { std::cell::RefCell::new(Vec::new()) });
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (lang, text).hash(&mut h);
    let hash = h.finish();
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(i) = cache.iter().position(|c| c.hash == hash) {
            let hit = cache.remove(i);
            cache.push(hit.clone());
            return hit;
        }
        let lines = crate::highlight::colored(text, lang)
            .into_iter()
            .map(|pieces| pieces.into_iter().map(|(t, color)| (SharedString::from(t), color)).collect())
            .collect();
        let fresh = Rc::new(Colored { hash, lines, widest: std::cell::Cell::new(None) });
        if cache.len() >= 16 {
            cache.remove(0);
        }
        cache.push(fresh.clone());
        fresh
    })
}

/// Finds which lines of a long code block the screen shows, after layout, and asks for another
/// frame when they are not the ones built; measures the widest line once.
fn code_window_probe(colored: Rc<Colored>, built: std::ops::Range<usize>, window_cell: Rc<std::cell::Cell<(usize, usize)>>) -> AnyElement {
    gpui::canvas(
        move |bounds, window, _| {
            let count = colored.lines.len();
            let mask = window.content_mask().bounds;
            let top = f32::from(mask.top().max(bounds.top()) - bounds.top());
            let bottom = f32::from(mask.bottom().min(bounds.bottom()) - bounds.top());
            let first = (top / code_lh()).floor().max(0.) as usize;
            let last = ((bottom / code_lh()).ceil().max(0.) as usize).min(count);
            let mut again = false;
            if bottom > top && (first < built.start || last > built.end) {
                window_cell.set((first.saturating_sub(CODE_OVERSCAN), (last + CODE_OVERSCAN).min(count)));
                again = true;
            }
            if colored.widest.get().is_none() {
                let look = Look::chat(MONO, 13., CODE_LH_BASE, gpui::white());
                let widest = colored
                    .lines
                    .iter()
                    .map(|pieces| {
                        let line: String = pieces.iter().map(|(t, _)| t.as_ref()).collect();
                        crate::inline::text_width(&line, &look, window)
                    })
                    .fold(0., f32::max);
                colored.widest.set(Some(widest.ceil()));
                again = true;
            }
            if again {
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

fn code_scroll(key: &str) -> CodeScroll {
    thread_local!(static SCROLLS: std::cell::RefCell<HashMap<String, CodeScroll>> = Default::default());
    SCROLLS.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() > 512 && !s.contains_key(key) {
            s.clear();
        }
        s.entry(key.to_string()).or_default().clone()
    })
}

/// How long a pause ends a gesture, for wheels that report no phases.
const GESTURE_GAP: std::time::Duration = std::time::Duration::from_millis(150);

impl CodeScroll {
    /// A browser's scroll latching: a gesture that opens sideways over a block that can scroll
    /// belongs to the block until it ends, its up-and-down drift with it, so the chat holds still.
    /// One that opens upright goes on to the chat untouched.
    fn latch(&self, e: &gpui::ScrollWheelEvent, cx: &mut App) {
        let now = web_time::Instant::now();
        let d = e.delta.pixel_delta(px(19.5));
        let ended = matches!(e.touch_phase, gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled);
        let fresh = e.touch_phase == gpui::TouchPhase::Started || self.latched.get().is_none_or(|t| now - t >= GESTURE_GAP);
        if fresh {
            let sideways = d.x.abs() > d.y.abs() && self.handle.max_offset().x > px(0.5);
            self.latched.set(sideways.then_some(now));
        } else if self.latched.get().is_some() {
            self.latched.set(Some(now));
        }
        if self.latched.get().is_some() {
            cx.stop_propagation();
        }
        if ended {
            self.latched.set(None);
        }
    }
}

/// `pre::-webkit-scrollbar`: the thumb, in the block's bottom padding, lit while hovered or
/// held; dragged, it scrolls in proportion, and a press on the track pages.
fn code_scrollbar(scroll: CodeScroll) -> AnyElement {
    use gpui::{Bounds, DispatchPhase, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent};
    let handle = scroll.handle.clone();
    gpui::canvas(
        // A wheel over the bar still scrolls the timeline, as a page's does; with nothing to
        // scroll sideways the strip is no bar at all.
        move |bounds, window, _| {
            let bar = handle.max_offset().x > px(0.5);
            window.insert_hitbox(bounds, if bar { HitboxBehavior::BlockMouseExceptScroll } else { HitboxBehavior::Normal })
        },
        move |bounds: Bounds<gpui::Pixels>, hitbox, window, _| {
            let h = &scroll.handle;
            let (view, max) = (h.bounds().size.width, h.max_offset().x);
            if max <= px(0.5) || view <= px(0.) {
                return;
            }
            let track = bounds.size.width - px(4.);
            let w = (track * (view / (view + max))).max(px(24.));
            let room = (track - w).max(px(1.));
            let at = room * (-h.offset().x / max).clamp(0., 1.);
            let thumb = Bounds::new(gpui::point(bounds.origin.x + px(2.) + at, bounds.origin.y + px(2.)), gpui::size(w, px(6.)));
            let lit = scroll.drag.get().is_some() || (hitbox.is_hovered(window) && thumb.contains(&window.mouse_position()));
            let color = if lit { ca(180, 180, 180, 0.8) } else { ca(71, 71, 71, 0.6) };
            window.paint_quad(gpui::fill(thumb, color).corner_radii(px(4.)));
            let view_id = window.current_view();
            let set = {
                let h = h.clone();
                move |x: gpui::Pixels, cx: &mut App| {
                    let y = h.offset().y;
                    h.set_offset(gpui::point(x.clamp(-max, px(0.)), y));
                    cx.notify(view_id);
                }
            };
            {
                let (scroll, set, hitbox) = (scroll.clone(), set.clone(), hitbox.clone());
                window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble || e.button != MouseButton::Left || !hitbox.is_hovered(window) {
                        return;
                    }
                    cx.stop_propagation();
                    let off = scroll.handle.offset().x;
                    if thumb.contains(&e.position) {
                        scroll.drag.set(Some((e.position.x, off)));
                        cx.notify(view_id);
                    } else {
                        // Page toward the press, a view at a time.
                        let toward = if e.position.x < thumb.origin.x { 1. } else { -1. };
                        set(off + view * toward, cx);
                    }
                });
            }
            {
                let scroll = scroll.clone();
                window.on_hover_change(move |e: &MouseMoveEvent, _, _, cx| {
                    if let Some((x0, off0)) = scroll.drag.get() {
                        set(off0 - (e.position.x - x0) * (max / room), cx);
                    }
                });
            }
            window.on_mouse_event(move |_: &MouseUpEvent, _, _, cx| {
                if scroll.drag.take().is_some() {
                    cx.notify(view_id);
                }
            });
        },
    )
    .absolute()
    .left_0()
    .right_0()
    .bottom_0()
    .h(px(10.))
    .into_any_element()
}

/// `.code-block-wrapper` + `pre code.hljs` (GitHub Dark).
/// A code block longer than this builds only the lines on screen and a screenful either side.
const CODE_WINDOW_FROM: usize = 300;
/// Lines built past each edge of the screen, so a scroll rarely outruns them.
const CODE_OVERSCAN: usize = 80;
const CODE_LH_BASE: f32 = 19.5;

fn code_lh() -> f32 {
    crate::scale::chat_f(CODE_LH_BASE)
}

/// How long a code block's copy button stays ticked.
const COPIED_HOLD: std::time::Duration = std::time::Duration::from_secs(2);

thread_local!(static CODE_COPIED: std::cell::RefCell<Option<(String, web_time::Instant)>> = const { std::cell::RefCell::new(None) });

fn code_copied(key: &str) -> bool {
    CODE_COPIED.with_borrow(|c| c.as_ref().is_some_and(|(k, at)| k == key && at.elapsed() < COPIED_HOLD))
}

/// Copies a code block and ticks its button, on whichever surface drew it.
fn copy_block(key: &str, text: String, window: &mut gpui::Window, cx: &mut App) {
    cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
    CODE_COPIED.set(Some((key.to_string(), web_time::Instant::now())));
    window.refresh();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(COPIED_HOLD).await;
            cx.update(|window, _| window.refresh()).ok();
        })
        .detach();
}

fn code_block(lang: &str, text: &SharedString, key: &str) -> AnyElement {
    let mut lines = div().flex().flex_col();
    let plain = c(crate::highlight::PLAIN);
    let scroll = code_scroll(key);
    let colored = colored_cached(text, lang);
    let count = colored.lines.len();
    let built = if count < CODE_WINDOW_FROM {
        0..count
    } else {
        // Which lines it builds follows the scroll, which a replay would not.
        gpui::keyed_volatile();
        let (a, b) = scroll.window.get();
        a.min(count)..b.min(count).max(a.min(count))
    };
    let built = if count >= CODE_WINDOW_FROM && built.is_empty() { 0..count.min(2 * CODE_OVERSCAN) } else { built };
    if built.start > 0 {
        lines = lines.child(div().flex_none().h(px(built.start as f32 * code_lh())));
    }
    for (n, pieces) in colored.lines[built.clone()].iter().enumerate() {
        let n = built.start + n;
        // Each line its own paragraph, coloured run by run, so a drag selects code like prose.
        let atoms: Vec<Atom> = pieces
            .iter()
            .map(|(piece, color)| Atom::Text { text: piece.clone(), look: Look::chat(MONO, 13., CODE_LH_BASE, *color), kind: Kind::Plain })
            .collect();
        let line_key = format!("{key}-{n}");
        let el = inline(atoms, Look::chat(MONO, 13., CODE_LH_BASE, plain)).nowrap().ltr();
        let el = match crate::select::key_for(&line_key) {
            Some(k) => el.selectable(k),
            None => el,
        };
        lines = lines.child(div().h(px(code_lh())).flex().child(div().flex_none().child(el.id(SharedString::from(line_key)))));
    }
    if count >= CODE_WINDOW_FROM {
        if built.end < count {
            lines = lines.child(div().flex_none().h(px((count - built.end) as f32 * code_lh())));
        }
        lines = lines
            .relative()
            .when_some(colored.widest.get(), |d, w| d.min_w(px(w)))
            .child(code_window_probe(colored.clone(), built, scroll.window.clone()));
    }
    let (text, lang) = (text.clone(), lang.to_string());
    let copied = code_copied(key);
    let block_key = key.to_string();
    div()
        .relative()
        .keep_ltr()
        .max_w(px(470.))
        .w_full()
        .rounded(px(6.))
        .border_1()
        .border_color(white_a(0.1))
        .bg(c(0x0d1117))
        .overflow_hidden()
        .child(
            // Sideways only: a vertical wheel goes on to the timeline.
            div()
                .id(SharedString::from(format!("{key}-code")))
                .overflow_x_scroll()
                .restrict_scroll_to_axis()
                .track_scroll(&scroll.handle)
                .on_scroll_wheel({
                    let scroll = scroll.clone();
                    move |e, _, cx| scroll.latch(e, cx)
                })
                // A row, so the lines keep their own width and the overflow is there to scroll.
                .flex()
                .p(px(13.))
                .font_family(MONO)
                .text_size(crate::scale::chat_px(13.))
                .line_height(px(19.5))
                .text_color(c(crate::highlight::PLAIN))
                .child(lines.flex_none()),
        )
        // `pre { overflow-x: auto }`'s thumb, laid in the bottom padding so the block keeps its height.
        .child(code_scrollbar(scroll))
        .child(
            div()
                .id(SharedString::from(format!("{key}-copy")))
                .absolute()
                .top(px(8.))
                .right(px(8.))
                .size(px(32.))
                .rounded(px(6.))
                .border_1()
                // Opaque, so code scrolled under it doesn't show through: `.code-copy-btn`'s
                // black at 60%, at 70% opacity, as it falls on the block.
                .border_color(crate::theme::ta(crate::theme::ACCENT, if copied { 1. } else { 0.21 }))
                .bg(c(0x050709))
                .when(!copied, |d| d.hover(|s| s.bg(c(0x030405)).border_color(crate::theme::ta(crate::theme::ACCENT, 0.5))))
                .group(SharedString::from(format!("{key}-copy")))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .on_click(move |_, w, cx| copy_block(&block_key, crate::highlight::shown(&text, &lang), w, cx))
                .child(
                    svg()
                        .path(if copied { "icons/check.svg" } else { "icons/copy.svg" })
                        .size(px(16.))
                        .text_color(c(ACCENT).opacity(if copied { 1. } else { 0.7 }))
                        .group_hover(SharedString::from(format!("{key}-copy")), |s| s.text_color(c(ACCENT))),
                ),
        )
        .into_any_element()
}

fn table(
    align: &[Alignment],
    head: &[Para],
    rows: &[Vec<Para>],
    key: &str,
    click: &OnClick,
) -> AnyElement {
    let cell = |p: &Para, i: usize, header: bool, k: String| {
        let mut base = p.base.clone();
        if header {
            base.size *= 0.82;
            base.weight = FontWeight::SEMIBOLD;
            base.color = c(ACCENT);
        } else {
            base.size *= 0.95;
        }
        let d = div().flex_1().px(px(14.)).py(px(10.));
        let d = match align.get(i) {
            Some(Alignment::Right) => d.flex().justify_end(),
            Some(Alignment::Center) => d.flex().justify_center(),
            _ => d,
        };
        let el = inline(p.atoms.clone(), base).dir_auto().on_click(click.clone());
        let el = match crate::select::key_for(&k) {
            Some(sel) => el.selectable(sel),
            None => el,
        };
        d.child(el.id(SharedString::from(k)))
    };
    let mut t = div()
        .flex()
        .flex_col()
        .rounded(px(8.))
        .border_1()
        .border_color(white_a(0.08))
        .bg(white_a(0.015))
        .overflow_hidden();
    let mut hrow = div()
        .flex()
        .bg(crate::theme::ta(crate::theme::ACCENT, 0.04))
        .border_b_1()
        .border_color(crate::theme::ta(crate::theme::ACCENT, 0.18));
    for (i, p) in head.iter().enumerate() {
        hrow = hrow.child(cell(p, i, true, format!("{key}-h{i}")));
    }
    t = t.child(hrow);
    for (r, row) in rows.iter().enumerate() {
        let mut d = div().flex().when(r + 1 < rows.len(), |d| {
            d.border_b_1().border_color(white_a(0.05))
        });
        for (i, p) in row.iter().enumerate() {
            d = d.child(cell(p, i, false, format!("{key}-{r}-{i}")));
        }
        t = t.child(d);
    }
    t.into_any_element()
}

/// `.dmsg-author-timeout` / `.member-timeout`: a running Timeout beside a name.
pub fn timeout_mark(store: &Store, community: Option<&str>, npub: &str) -> Option<AnyElement> {
    let t = store.timeout(community?, npub)?;
    Some(
        div()
            .id(SharedString::from(format!("to:{npub}")))
            .flex_shrink_0()
            .child(svg().path("icons/clock-snooze.svg").size(crate::scale::chat_px(14.)).text_color(c(DANGER)))
            .tooltip(crate::kit::countdown_tip(t.until, store.now_ms() / 1000, |left| {
                if left > 0 { crate::t::member_timeout_ends(countdown(left as u64)).into() } else { crate::t::member_timeout_ending().into() }
            }))
            .into_any_element(),
    )
}

/// `fmtCountdown`: days and hours, hours and minutes, or m:ss.
pub fn countdown(secs: u64) -> String {
    if secs >= 86_400 {
        crate::t::countdown_days(secs / 86_400, secs % 86_400 / 3600).into()
    } else if secs >= 3600 {
        crate::t::countdown_hours(secs / 3600, secs % 3600 / 60).into()
    } else {
        crate::lang::digits(format!("{}:{:02}", secs / 60, secs % 60))
    }
}

/// Seconds until [`countdown`] next reads differently.
fn countdown_holds(secs: u64) -> u64 {
    match secs {
        n if n >= 86_400 => n % 3600 + 1,
        n if n >= 3600 => n % 60 + 1,
        _ => 1,
    }
}

fn dissolve_label(_at: u64) -> String {
    #[cfg(target_os = "android")]
    return dissolve::label(_at);
    #[cfg(not(target_os = "android"))]
    String::new()
}

/// A dissolving message's countdown, shown beside its clock where there is no hover to read it.
#[cfg(target_os = "android")]
pub mod dissolve {
    fn left(at: u64) -> u64 {
        at.saturating_sub(vector_core::clock::now_secs())
    }

    pub fn label(at: u64) -> String {
        match left(at) {
            0 => String::new(),
            n => super::countdown(n),
        }
    }

    /// Seconds until [`label`] next reads differently; none once it is gone.
    pub fn wait(at: u64) -> Option<u64> {
        match left(at) {
            0 => None,
            n => Some(super::countdown_holds(n)),
        }
    }

    pub fn atom(at: u64) -> super::Atom {
        super::Atom::Text {
            text: format!(" {}", label(at)).into(),
            look: super::Look::chat(super::RUBIK, 10., 14., super::white_a(0.45)),
            kind: super::Kind::Plain,
        }
    }
}

/// `(edited)` (and later marks) at the end of the text's last line.
/// The paragraph a message's text ends on, inside a closing quote, list item or heading too, so
/// marks after it sit on its last line; `None` when it ends on code, a table or a rule.
fn last_para(blocks: &mut [Block]) -> Option<&mut Para> {
    match blocks.last_mut()? {
        Block::Para(p) => Some(p),
        Block::Quote(inner) => last_para(inner),
        Block::List { items, .. } => last_para(items.last_mut()?),
        _ => None,
    }
}

fn trailing_atoms(m: &Message) -> Vec<Atom> {
    let mut out = Vec::new();
    if m.edited {
        out.push(Atom::Text {
            text: " ".into(),
            look: base_look(),
            kind: Kind::Plain,
        });
        out.push(Atom::Gap(6.));
        let history = m.edit_history.as_ref().is_some_and(|h| !h.is_empty());
        out.push(Atom::Text {
            text: "(edited)".into(),
            look: Look::chat(RUBIK, 10., 14., white_a(0.4)),
            kind: if history { Kind::Action("edited".into()) } else { Kind::Plain },
        });
    }
    // `.dmsg-selfdestruct`: the message dissolves at its NIP-40 expiry; after any attachment, a
    // line of its own.
    if m.expiration.is_some() && m.attachments.is_empty() {
        if !m.edited {
            out.push(Atom::Text { text: " ".into(), look: base_look(), kind: Kind::Plain });
        }
        out.push(Atom::Gap(6.));
        out.push(Atom::Image {
            src: SharedString::from("ui/self-destruct-chip.svg").into(),
            size: 12.,
            drop: -2.,
            tip: m.expiration.map(|at| crate::inline::Tip::Dissolve(at as i64)),
            alt: SharedString::default(),
            emoji: false, veil: None,
        });
        #[cfg(target_os = "android")]
        if let Some(at) = m.expiration {
            out.push(dissolve::atom(at));
        }
    }
    out
}

/// Marks beside a jumbo-emoji message.
fn marks(m: &Message) -> Option<AnyElement> {
    m.edited.then(|| {
        div()
            .ml(px(6.))
            .pb(px(4.))
            .text_size(crate::scale::chat_px(10.))
            .text_color(white_a(0.4))
            .child("(edited)")
            .into_any_element()
    })
}

/// `.dmsg-reactions`: one chip per emoji in first-seen order, then the add button.
fn reactions(ctx: &Ctx, m: &Message) -> Option<AnyElement> {
    let mut groups: Vec<(&str, usize, bool, Option<&str>)> = Vec::new();
    for r in ctx.store.counted(&ctx.chat.id, m) {
        let mine = r.author_id == ctx.store.my_npub;
        match groups.iter_mut().find(|g| g.0 == r.emoji) {
            Some(g) => {
                g.1 += 1;
                g.2 |= mine;
                g.3 = g.3.or(r.emoji_url.as_deref());
            }
            None => groups.push((&r.emoji, 1, mine, r.emoji_url.as_deref())),
        }
    }
    let seen = ctx.media.borrow_mut().settle.row(&m.id);
    if groups.is_empty() {
        return None;
    }
    let mut row = div()
        .flex()
        .flex_wrap()
        .gap(crate::scale::chat_px(4.))
        .mt(crate::scale::chat_px(4.))
        .mb(crate::scale::chat_px(4.));
    for (emoji_str, count, mine, url) in groups {
        let custom = url.map(|u| {
            ctx.media
                .borrow_mut()
                .custom_text(&emoji_source(ctx.store, u), crate::scale::chat_f(REACTION))
        });
        let glyph: AnyElement = match (custom, emoji::twemoji(emoji_str)) {
            (Some(crate::media::Custom::Ready(image)), _) => img(image)
                .size(crate::scale::chat_px(REACTION))
                .aspect_ratio(1.)
                .object_fit(gpui::ObjectFit::Contain)
                .into_any_element(),
            (Some(crate::media::Custom::Pending), _) => crate::kit::emoji_loading(crate::scale::chat_f(REACTION)).into_any_element(),
            (_, Some(src)) => img(src).size(crate::scale::chat_px(REACTION)).into_any_element(),
            _ => div()
                .text_size(crate::scale::chat_px(12.))
                .child(emoji_str.to_string())
                .into_any_element(),
        };
        let (act, id, e) = (ctx.on_act.clone(), m.id.clone(), emoji_str.to_string());
        let hover = {
            let (act, id, e) = (act.clone(), id.clone(), e.clone());
            move |h: &bool, w: &mut Window, cx: &mut App| act(&id, Act::ReactionHover(e.clone(), *h), w, cx)
        };
        let details = {
            let (act, id, e) = (act.clone(), id.clone(), e.clone());
            move |_: &gpui::MouseDownEvent, w: &mut Window, cx: &mut App| {
                cx.stop_propagation();
                act(&id, Act::ReactionDetails(e.clone()), w, cx)
            }
        };
        let press = {
            let (act, id, e) = (act.clone(), id.clone(), e.clone());
            move |_: &gpui::MouseDownEvent, w: &mut Window, cx: &mut App| act(&id, Act::ReactionPress(e.clone(), true), w, cx)
        };
        let release = {
            let (act, id, e) = (act.clone(), id.clone(), e.clone());
            move |_: &gpui::MouseUpEvent, w: &mut Window, cx: &mut App| act(&id, Act::ReactionPress(e.clone(), false), w, cx)
        };
        let key = crate::reactpop::chip_key(&m.id, emoji_str);
        let entering = ctx.media.borrow_mut().settle.part(seen, &key);
        let chip = div()
                .id(SharedString::from(format!("{}-r-{emoji_str}", m.id)))
                .relative()
                .on_hover(hover)
                .on_mouse_down(gpui::MouseButton::Right, details)
                .on_mouse_down(gpui::MouseButton::Left, press)
                .on_mouse_up(gpui::MouseButton::Left, release)
                .child(crate::kit::anchor(&ctx.anchors, key.clone()))
                .cursor_pointer()
                .when(!mine, |d| d.hover(|s| s.bg(white_a(0.1)).opacity(1.)))
                .on_click(move |_, w, cx| {
                    act(&id, if mine { Act::Unreact(e.clone()) } else { Act::ReactWith(e.clone()) }, w, cx)
                })
                .flex()
                .items_center()
                .gap(crate::scale::chat_px(4.))
                .px(crate::scale::chat_px(6.))
                .py(crate::scale::chat_px(3.))
                .rounded(crate::scale::chat_px(6.))
                .border_1()
                .opacity(0.9)
                .when(mine, |d| {
                    d.bg(crate::theme::ta(crate::theme::ACCENT, 0.18)).border_color(c(ACCENT))
                })
                .when(!mine, |d| d.bg(white_a(0.05)).border_color(white_a(0.08)))
                .text_size(crate::scale::chat_px(12.))
                .line_height(crate::scale::chat_px(12.))
                .text_color(white_a(0.85))
                .child(glyph)
                .child(crate::kit::roll(SharedString::from(format!("{key}-n")), count, 12.));
        row = row.child(if entering {
            crate::kit::chip_pop(SharedString::from(format!("{key}-in")), chip).into_any_element()
        } else {
            chip.into_any_element()
        });
    }
    if !ctx.store.can_react(&ctx.chat.id) {
        return Some(row.into_any_element());
    }
    let (act, id) = (ctx.on_act.clone(), m.id.clone());
    row = row.child(
        div()
            .id(SharedString::from(format!("{}-r-add", m.id)))
            .cursor_pointer()
            .hover(|s| s.bg(white_a(0.1)).border_color(white_a(0.15)))
            .on_click(move |_, w, cx| act(&id, Act::React, w, cx))
            .flex()
            .items_center()
            .px(crate::scale::chat_px(6.))
            .py(crate::scale::chat_px(4.))
            .rounded(crate::scale::chat_px(6.))
            .border_1()
            .border_color(white_a(0.08))
            .bg(white_a(0.04))
            .child(
                svg()
                    .path("icons/smile-face.svg")
                    .size(crate::scale::chat_px(14.))
                    .text_color(white_a(0.55)),
            ),
    );
    Some(row.into_any_element())
}

/// `.dmsg-reply`: the quoted parent above a reply, one line, with the elbow from the avatar.
/// Whether a thread can be started under `m` from here.
pub fn can_thread(forum: &crate::forum::RowCtx, store: &Store, chat: &str, m: &Message) -> bool {
    forum.root.is_none()
        && forum.tree.is_none()
        && m.thread.is_none()
        && m.title.is_none()
        && !(m.mine && (m.pending || m.failed))
        && store.community_of(chat).is_some_and(|c| {
            !c.dissolved && c.channel(chat).is_some_and(|ch| ch.threads_apart() && (ch.can_comment || ch.manage_threads))
        })
}

fn reply_quote(ctx: &Ctx, m: &Message) -> Option<AnyElement> {
    // Every reply in a thread answers its first message unless it says otherwise.
    if ctx.forum.root.as_deref() == Some(m.replied_to.as_str()) && m.thread.is_some() {
        return None;
    }
    let parent = find(ctx, &m.replied_to);
    let content = m
        .replied_to_content
        .clone()
        .or_else(|| parent.map(|p| p.content.clone()));
    // The parent's translation while it shows there, so the quote reads as the parent does.
    let content = parent
        .and_then(|p| ctx.translations.get(&p.id)?.text(&p.content))
        .map(str::to_owned)
        .or(content);
    let has_attachment = m.replied_to_has_attachment.unwrap_or(false)
        || parent.is_some_and(|p| !p.attachments.is_empty());
    if content.is_none() && !has_attachment {
        return None;
    }
    let mine = parent
        .map(|p| p.mine)
        .unwrap_or_else(|| m.replied_to_npub.as_deref() == Some(ctx.store.my_npub.as_str()));
    let npub = if mine {
        ctx.store.my_npub.clone()
    } else {
        m.replied_to_npub
            .clone()
            .or_else(|| parent.and_then(|p| p.npub.clone()))
            .unwrap_or_else(|| ctx.chat.id.clone())
    };
    let content = content.filter(|c| !c.is_empty()).or_else(|| parent.and_then(|p| p.components.as_ref()).and_then(crate::botui::snippet));
    let snippet: AnyElement = match content {
        Some(text) => {
            let mut look = Look::chat(RUBIK, 13., 16.9, white_a(0.45));
            look.weight = FontWeight::NORMAL;
            let text = ctx.store.resolve_mentions(&text, ctx.store.community_of(&ctx.chat.id).map(|c| c.community_id.as_str()));
            let mut atoms = crate::preview::reply_atoms(&text, &look);
            // Only the parent's own tags: a reader's pack would turn plain text into emoji.
            let tags = parent
                .map(|p| p.emoji_tags.as_slice())
                .filter(|t| !t.is_empty())
                .or(m.replied_to_emoji_tags.as_deref())
                .unwrap_or_default();
            if let Some(custom) = custom_emoji(ctx.store, ctx.media, tags) {
                atoms = crate::preview::with_customs(atoms, &custom);
            }
            div()
                .flex_1()
                .min_w_0()
                .overflow_hidden()
                .h(crate::scale::chat_px(16.9))
                .child(inline(atoms, look))
                .into_any_element()
        }
        None => {
            let ext = m
                .replied_to_attachment_extension
                .clone()
                .or_else(|| parent.and_then(|p| p.attachments.first()).map(|a| a.extension.clone()))
                .filter(|e| !e.is_empty());
            let (icon, label) = ext.as_deref().map_or_else(|| ("attachment", crate::t::file_type_attachment()), crate::data::file_type);
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .text_color(white_a(0.45))
                .child(svg().path(SharedString::from(format!("icons/{icon}.svg"))).size(px(18.)).flex_shrink_0().text_color(white_a(0.45)))
                .child(label)
                .into_any_element()
        }
    };
    let elbow = div()
        .absolute()
        .left(px(20. - 56. - 1.))
        .top(px(20.9 / 2. - 2.))
        .w(px(56. - 20. - 2.))
        .h(px(12.))
        .border_l(px(2.))
        .border_t(px(2.))
        .border_color(white_a(0.25))
        .rounded_tl(px(8.));
    let (on, id, parent_id) = (ctx.on_act.clone(), m.id.clone(), m.replied_to.clone());
    let (on_name, name_id, name_npub) = (ctx.on_act.clone(), m.id.clone(), npub.clone());
    Some(
        div()
            .id(SharedString::from(format!("r-{}", m.id)))
            .cursor_pointer()
            .on_click(move |_, w, cx| on(&id, Act::Jump(parent_id.clone()), w, cx))
            .relative()
            .flex()
            .items_center()
            .gap(px(6.))
            .pt(px(2.))
            .pb(px(2.))
            .pl(px(3.))
            .mb(px(4.))
            .h(crate::scale::chat_px(20.9))
            .text_size(crate::scale::chat_px(13.))
            .line_height(crate::scale::chat_px(16.9))
            .child(elbow)
            .child(avatar(ctx.store, &npub, crate::scale::chat_f(16.)))
            .child(
                div()
                    .flex_shrink_0()
                    .max_w(gpui::relative(0.5))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(white_a(0.7))
                    .id("reply-name")
                    .when(!ctx.overlay, |d| {
                        d.hover(|s| s.underline()).on_click(move |_, w, cx| {
                            cx.stop_propagation();
                            on_name(
                                &name_id,
                                Act::Text(crate::inline::Target::Mention(name_npub.clone().into())),
                                w,
                                cx,
                            )
                        })
                    })
                    .child(ctx.store.chat_name(&npub, &ctx.chat.id)),
            )
            .child(snippet)
            .into_any_element(),
    )
}

/// `#dmsg-toolbar`: the hover actions at the row's top right (`_dmsgToolbarView`).
fn toolbar(ctx: &Ctx, m: &Message, first: bool) -> Option<AnyElement> {
    if let Some((_, k, emojis)) = ctx.quick.filter(|q| q.0 == m.id) {
        return Some(quick_bar(ctx, m, first, k, emojis));
    }
    // Icon, label (its tooltip), action, danger, dimmed.
    let mut acts: Vec<(&'static str, SharedString, Act, bool, bool)> = Vec::new();
    let community = ctx.store.community_of(&ctx.chat.id);
    let dissolved = community.is_some_and(|c| c.dissolved);
    if m.mine && m.pending && !m.failed {
        // An upload can be called off until its last byte has left; a text send has no cancel.
        let publishing = ctx.media.borrow().transfers.get(&m.id).is_some_and(|t| t.publishing());
        if m.attachments.is_empty() || publishing {
            return None;
        }
        acts.push(("icons/x.svg", crate::t::msg_cancel_upload(), Act::CancelUpload(m.id.clone()), true, false));
    } else if dissolved && !m.mine {
        return None;
    } else if m.mine && m.failed {
        let retry = match ctx.fail_reasons.get(&m.id) {
            Some(why) => crate::t::msg_bar_retry_why(why.as_str()),
            None => crate::t::msg_retry(),
        };
        acts.push(("icons/refresh.svg", retry, Act::Retry, false, false));
        acts.push(("icons/trash.svg", crate::t::msg_bar_delete_failed(), Act::Delete, true, false));
    } else {
        let unique: HashSet<&str> = m.reactions.iter().map(|r| r.emoji.as_str()).collect();
        if !dissolved && unique.len() < 8 && ctx.store.can_react(&ctx.chat.id) {
            acts.push(("icons/smile-face.svg", crate::t::msg_bar_react(), Act::React, false, false));
        }
        if !dissolved {
            acts.push(("icons/reply.svg", crate::t::msg_reply(), Act::Reply, false, false));
        }
        if can_thread(&ctx.forum, ctx.store, &ctx.chat.id, m) {
            acts.push(("ui/comment.svg", crate::t::thread_reply(), Act::Thread, false, false));
        }
        if !ctx.overlay && !dissolved && m.mine && crate::data::editable(m, ctx.commands) {
            acts.push(("icons/edit.svg", crate::t::msg_edit(), Act::Edit, false, false));
        }
        if let Some(att) = crate::attachments::sole_ready(ctx, m).filter(|_| !ctx.overlay) {
            for (icon, label, a) in crate::attachments::toolbar_buttons(att) {
                acts.push((icon, label, a, false, false));
            }
        }
        let meta = ctx.delete_meta.get(&m.id);
        if m.mine {
            let limited = meta.is_some_and(|o| o.limited);
            let label = if limited { crate::t::msg_bar_delete_limited() } else { crate::t::msg_bar_delete() };
            acts.push(("icons/trash.svg", label, Act::Delete, true, limited));
        } else if community.is_none() && ctx.chat.id.starts_with("npub1") {
            acts.push(("icons/trash.svg", crate::t::msg_bar_delete(), Act::Delete, true, false));
        } else if community.is_some() && meta.is_some_and(|o| o.hide) {
            acts.push(("icons/trash.svg", crate::t::msg_bar_hide(), Act::Delete, true, false));
        }
    }
    // A continuation's text starts at its top edge: lift the bar clear of it.
    let lift = if first { 16. } else { 32. } + if ctx.touch { 10. } else { 0. };
    let mut bar = div()
        .id(SharedString::from(format!("{}-toolbar", m.id)))
        .absolute()
        .top(px(-lift))
        // Clear of the 22px scrollbar strip, which would otherwise take the last button's edge.
        .right(px(26.))
        .flex()
        .gap(px(2.))
        .p(px(4.))
        .rounded(px(8.))
        .border_1()
        .border_color(white_a(0.08))
        .bg(c(0x1a1a1a))
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.5),
            offset: gpui::point(px(0.), px(4.)),
            blur_radius: px(14.),
            spread_radius: px(0.),
            inset: false,
        }])
        .block_mouse_except_scroll()
        .on_hover({
            let (act, id) = (ctx.on_act.clone(), m.id.clone());
            move |h, w, cx| act(&id, Act::Hover(*h), w, cx)
        })
        .when(ctx.overlay, |d| {
            let (act, id) = (ctx.on_act.clone(), m.id.clone());
            d.on_mouse_down_out(move |_, w, cx| act(&id, Act::PressAway, w, cx))
        });
    let (target, glyph) = if ctx.touch { (42., 22.) } else { (26., 20.) };
    for (i, (icon, label, act, danger, dim)) in acts.into_iter().enumerate() {
        let (on, id) = (ctx.on_act.clone(), m.id.clone());
        bar = bar.child(
            div()
                .id(i)
                .tip(label)
                .when(dim, |d| d.opacity(0.45))
                .size(px(target))
                .rounded(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .group("tb-btn")
                .hover(|s| s.bg(white_a(0.08)))
                .on_click(move |_, w, cx| on(&id, act.clone(), w, cx))
                .child(svg().path(icon).size(px(glyph)).text_color(if danger {
                    c(DANGER)
                } else {
                    white_a(0.7)
                })),
        );
    }
    let root = div().absolute().top_0().right_0().child(bar);
    // In the overlay layer, clipped as in place: animated emoji under the bar or its shadow
    // keep stepping on their own layers, with no render.
    if gpui::overlay_layer_enabled() {
        return Some(gpui::deferred(root).with_priority(2).overlay().keep_clip().into_any_element());
    }
    Some(root.into_any_element())
}

/// The toolbar opened out into quick reactions: it widens from its own right edge as the
/// reactions arrive, nearest first. A press anywhere else folds it away.
fn quick_bar(ctx: &Ctx, m: &Message, first: bool, k: f32, emojis: &[&'static str]) -> AnyElement {
    let (btn, tall, target) = if ctx.touch { (36., 42., 42.) } else { (30., 26., 26.) };
    let lift = if first { 16. } else { 32. } + if ctx.touch { 10. } else { 0. };
    let n = emojis.len() as f32;
    // The bar it opens out of: React and Reply.
    let from = 2. * target + 2. + 10.;
    let to = n * btn + (n - 1.) * 2. + 10.;
    let e = crate::kit::bezier(0.2, 1., 0.3, 1.)(k.clamp(0., 1.));
    let (dismiss, id) = (ctx.on_act.clone(), m.id.clone());
    let mut bar = div()
        .id(SharedString::from(format!("{}-quick", m.id)))
        .absolute()
        .top(px(-lift))
        .right(px(if ctx.touch { 8. } else { 26. }))
        .w(px(from + (to - from) * e))
        .flex()
        .justify_end()
        .gap(px(2.))
        .p(px(4.))
        .overflow_hidden()
        .rounded(px(8.))
        .border_1()
        .border_color(white_a(0.08))
        .bg(c(0x1a1a1a))
        .shadow(vec![gpui::BoxShadow {
            color: ca(0, 0, 0, 0.5),
            offset: gpui::point(px(0.), px(4.)),
            blur_radius: px(14.),
            spread_radius: px(0.),
            inset: false,
        }])
        .block_mouse_except_scroll()
        .on_mouse_down_out(move |_, w, cx| dismiss(&id, Act::React, w, cx));
    for (i, emoji) in emojis.iter().enumerate() {
        let nearer = emojis.len() - 1 - i;
        let a = ((k - nearer as f32 * 0.05) / 0.45).clamp(0., 1.);
        let (on, id, glyph, emoji) = (ctx.on_act.clone(), m.id.clone(), *emoji, emoji.to_string());
        bar = bar.child(
            div()
                .id(i)
                .flex_shrink_0()
                .w(px(btn))
                .h(px(tall))
                .rounded(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(18.))
                .opacity(a)
                .cursor_pointer()
                .hover(|s| s.bg(white_a(0.08)))
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    on(&id, Act::ReactWith(emoji.clone()), w, cx)
                })
                .child(glyph),
        );
    }
    let root = div().absolute().top_0().right_0().child(bar);
    if gpui::overlay_layer_enabled() {
        return gpui::deferred(root).with_priority(2).overlay().keep_clip().into_any_element();
    }
    root.into_any_element()
}

/// `InviteCard.svelte`: a Community invite link as its Community, with Join (or Open, once in).
fn invite_card(ctx: &Ctx, m: &Message, key: String) -> AnyElement {
    use crate::newchat::Preview;
    let state = ctx.invites.get(&key);
    let joined = match state {
        Some(Preview::Ready(i)) => ctx.store.community(&i.community_id),
        _ => None,
    };
    let (name, desc) = match (state, joined) {
        (_, Some(c)) => (Some(c.name.clone()), crate::kit::one_line(&c.description).into_owned()),
        (Some(Preview::Ready(i)), None) => (Some(i.name.clone()), crate::kit::one_line(&i.description).into_owned()),
        (Some(Preview::Failed), _) => (
            Some(crate::t::invite_card_unavailable().into()),
            crate::t::invite_card_unavailable_text().into(),
        ),
        _ => (None, String::new()),
    };
    let invalid = matches!(state, Some(Preview::Failed));
    let ready = matches!(state, Some(Preview::Ready(_)));
    let skel = |w: f32, h: f32| div().w(px(w)).h(px(h)).rounded(px(4.)).bg(white_a(0.06));
    let id = m.id.clone();
    let act = ctx.on_act.clone();
    let button = (!invalid).then(|| {
        let k = key.clone();
        div()
            .id(SharedString::from(format!("cic-{}-{key}", m.id)))
            .flex_shrink_0()
            .px(px(18.))
            .h(crate::scale::chat_px(33.))
            .flex()
            .items_center()
            .rounded(px(8.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(crate::scale::chat_px(13.))
            .map(|d| {
                if joined.is_some() {
                    d.bg(white_a(0.08)).text_color(c(0xffffff))
                } else {
                    d.bg(c(ACCENT)).text_color(c(0x0e0e0e))
                }
            })
            .when(!ready, |d| d.opacity(0.55))
            .when(ready, |d| {
                d.cursor_pointer()
                    .hover(|d| d.opacity(0.9))
                    .on_click(move |_, w, cx| act(&id, Act::Invite(k.clone()), w, cx))
            })
            .child(if joined.is_some() { crate::t::invite_card_open() } else { crate::t::invite_card_join() })
    });
    let card = div()
        .mt(px(8.))
        .max_w(px(446.))
        .p(px(12.))
        .rounded(px(10.))
        .border_1()
        .border_color(white_a(0.08))
        .bg(ca(10, 10, 10, 0.85))
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            crate::kit::spaced(&crate::t::invite_card_title().to_uppercase(), 0.9)
                .font_weight(FontWeight::BOLD)
                .text_size(crate::scale::chat_px(10.))
                .line_height(crate::scale::chat_px(14.))
                .text_color(white_a(0.45)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .min_w_0()
                .child(
                    match joined
                        .and_then(|c| ctx.store.icon(&c.community_id))
                        .or_else(|| match state {
                            Some(Preview::Ready(i)) => i.icon.clone().map(std::path::PathBuf::from),
                            _ => None,
                        }) {
                        Some(path) => img(path).object_fit(gpui::ObjectFit::Cover).plate(gpui::Plate { fill: white_a(0.05), ..Default::default() }),
                        None => img(crate::theme::group_face()).bg(white_a(0.05)),
                    }
                    .size(px(42.))
                    .flex_shrink_0()
                    .rounded_full()
                    .when(invalid, |d| d.opacity(0.5)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .map(|d| match name {
                            Some(name) => d
                                .child(
                                    div()
                                        .truncate()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_size(crate::scale::chat_px(14.))
                                        .line_height(crate::scale::chat_px(19.6))
                                        .text_color(if invalid {
                                            white_a(0.6)
                                        } else {
                                            c(0xffffff)
                                        })
                                        .child(name),
                                )
                                .when(!desc.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .text_size(crate::scale::chat_px(11.))
                                            .line_height(crate::scale::chat_px(14.85))
                                            .text_color(white_a(0.55))
                                            .line_clamp(2)
                                            .text_ellipsis()
                                            .child(desc),
                                    )
                                }),
                            None => d.child(skel(140., 14.)).child(skel(200., 10.)),
                        }),
                )
                .children(button),
        );
    let fresh = ctx.media.borrow_mut().settle.fresh(&format!("cic-{key}"), state.is_some());
    if fresh && ready {
        crate::kit::settle_pop(SharedString::from(format!("cic-pop-{}-{key}", m.id)), card).into_any_element()
    } else {
        card.into_any_element()
    }
}

/// A payment from the retired wallet, as history: its amount, and a way to the key export.
fn payment_bubble(ctx: &Ctx, m: &Message, pay: &crate::data::Payment) -> AnyElement {
    let act = ctx.on_act.clone();
    let id = m.id.clone();
    div()
        .id(SharedString::from(format!("{}-pay", m.id)))
        .flex()
        .items_center()
        .p(px(10.))
        .mt(px(10.))
        .rounded(px(16.))
        .border_1()
        .border_color(white_a(0.12))
        .bg(white_a(0.04))
        .cursor_pointer()
        .hover(|s| s.bg(white_a(0.08)))
        .on_click(move |_, w, cx| act(&id, Act::OldWallet, w, cx))
        .child(img("icons/pivx.svg").h(crate::scale::chat_px(50.)).w(px(50.)).mr(px(10.)).flex_shrink_0().opacity(0.6))
        .child(
            div()
                .ml_auto()
                .flex()
                .flex_col()
                .items_end()
                .child(
                    div()
                        .text_size(crate::scale::chat_px(18.))
                        .line_height(crate::scale::chat_px(18.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(TEXT))
                        .child(crate::t::oldwallet_amount(pay.amount)),
                )
                .child(
                    div()
                        .mt(px(2.))
                        .text_size(crate::scale::chat_px(11.))
                        .line_height(crate::scale::chat_px(15.4))
                        .text_color(c(TEXT))
                        .opacity(0.6)
                        .child(crate::t::oldwallet_bubble_hint()),
                ),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_links_are_https_video_files_without_their_punctuation() {
        let u = "https://media.contra.com/video/upload/fl_progressive/q_auto:best,w_2500/qfcjmxrewmjarz70qihp.mp4";
        assert_eq!(video_link(u), Some(u));
        assert_eq!(video_link(&format!("({u}).")), Some(u));
        assert_eq!(video_link("https://x.io/a.WEBM?t=3#s"), Some("https://x.io/a.WEBM?t=3#s"));
        assert_eq!(video_link("http://x.io/a.mp4"), None);
        assert_eq!(video_link("https://x.io/a.mp4.html"), None);
        assert_eq!(video_link("https://x.io/mp4"), None);
        assert!(is_image_url("https://x.io/A.PNG?x=1") && is_image_url("https://x.io/i?f=a.jpg&s=2") && is_image_url("https://é.io/é.webp"));
        assert!(!is_image_url("https://x.io/png") && !is_image_url("https://x.io/a.pn") && !is_image_url("https://x.io/a.é"));
    }

    #[test]
    fn a_code_block_is_highlighted_once_while_it_stays() {
        let code = "fn main() {\n    println!(\"x\");\n}\n".repeat(400);
        let a = colored_cached(&code, "rust");
        let b = colored_cached(&code.clone(), "rust");
        assert!(Rc::ptr_eq(&a, &b));
        assert_eq!(a.lines.len(), code.split('\n').count());
        assert!(!Rc::ptr_eq(&a, &colored_cached(&code, "")));
        let joined: Vec<String> = a.lines.iter().map(|l| l.iter().map(|(t, _)| t.as_ref()).collect()).collect();
        assert_eq!(joined.join("\n"), code);
    }
}

/// A game invite: the app's name and a Join that boots it straight into the game.
fn game_invite_card(ctx: &Ctx, m: &Message, invite: &vector_core::xdc_state::invite::Invite) -> AnyElement {
    let ended = invite.expires.is_some_and(|e| e.saturating_mul(1000) <= ctx.store.now_ms());
    if let Some(at) = invite.expires.filter(|_| !ended) {
        gpui::keyed_for(std::time::Duration::from_millis(at.saturating_mul(1000) - ctx.store.now_ms()));
    }
    let joining = ctx.game_joining.contains(&m.id);
    let can_join = !m.mine && !m.pending && !m.failed && !ended;
    let (act, id) = (ctx.on_act.clone(), m.id.clone());
    div()
        .mt(px(4.))
        .w(px(300.))
        .max_w_full()
        .p(px(12.))
        .rounded(px(12.))
        .bg(white_a(0.05))
        .border_1()
        .border_color(white_a(0.08))
        .flex()
        .items_center()
        .gap(px(12.))
        .child(
            div()
                .size(px(40.))
                .flex_shrink_0()
                .rounded(px(10.))
                .bg(crate::theme::ta(ACCENT, 0.15))
                .flex()
                .items_center()
                .justify_center()
                .child(svg().path("icons/gamepad.svg").size(px(22.)).text_color(c(ACCENT))),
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
                        .truncate()
                        .text_size(crate::scale::chat_px(14.5))
                        .line_height(crate::scale::chat_px(19.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c(TEXT))
                        .child(crate::t::miniapp_game_card_title(invite.name.clone())),
                )
                .child(
                    div()
                        .text_size(crate::scale::chat_px(12.))
                        .line_height(crate::scale::chat_px(16.))
                        .text_color(white_a(0.5))
                        .child(if ended { crate::t::miniapp_game_expired() } else { crate::t::miniapp_game_card_hint() }),
                ),
        )
        .when(can_join, |d| {
            d.child(
                div()
                    .id(SharedString::from(format!("{}-join", m.id)))
                    .h(crate::scale::chat_px(30.))
                    .px(px(14.))
                    .flex_shrink_0()
                    .rounded(px(8.))
                    .flex()
                    .items_center()
                    .bg(c(ACCENT))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(crate::scale::chat_px(13.))
                    .text_color(c(0x000000))
                    .when(joining, |d| d.opacity(0.45))
                    .when(!joining, |d| d.cursor_pointer().on_click(move |_, w, cx| act(&id, Act::JoinGame, w, cx)))
                    .child(if joining { crate::t::miniapp_game_joining() } else { crate::t::miniapp_game_join() }),
            )
        })
        .into_any_element()
}

/// A poll and what this account may do with it here.
pub struct PollLook<'a> {
    pub id: &'a str,
    pub poll: &'a vector_core::polls::Poll,
    pub now_ms: u64,
    pub me: &'a str,
    pub can_vote: bool,
    pub picks: u32,
    pub voting: bool,
    /// Where the who-voted list hangs from; without it the vote count is only a count.
    pub voters: Option<&'a crate::kit::Anchors>,
}

fn poll_card(ctx: &Ctx, m: &Message, poll: &vector_core::polls::Poll) -> AnyElement {
    let look = PollLook {
        id: &m.id,
        poll,
        now_ms: ctx.store.now_ms(),
        me: &ctx.store.my_npub,
        can_vote: !m.pending && !m.failed && ctx.store.can_vote(&ctx.chat.id),
        picks: ctx.poll_picks.get(&m.id).copied().unwrap_or(0),
        voting: ctx.poll_voting.contains(&m.id),
        voters: Some(ctx.anchors),
    };
    poll_body(look, &ctx.on_act)
}

/// A NIP-88 poll under its question: answers to pick and a Vote button, or, once voted (or
/// ended, or out of reach), each answer's share of the voters.
pub fn poll_body(p: PollLook, on_act: &OnAct) -> AnyElement {
    let poll = p.poll;
    let now = p.now_ms / 1000;
    let ended = poll.ended(now);
    if let Some(end) = poll.ends_at.filter(|_| !ended) {
        gpui::keyed_for(std::time::Duration::from_secs(countdown_holds(end.saturating_sub(now))));
    }
    let tally = poll.tally(Some(p.me));
    let (voting, can_vote, picks) = (p.voting, p.can_vote, p.picks);
    let results = tally.mine.is_some() || ended || !can_vote;
    let head = div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(crate::scale::chat_px(12.))
        .line_height(crate::scale::chat_px(16.))
        .text_color(white_a(0.5))
        .child(svg().path("ui/poll.svg").size(px(12.)).text_color(white_a(0.5)))
        .child(if poll.multi { crate::t::poll_label_multiple() } else { crate::t::poll_label() })
        .children(poll.ends_at.map(|end| {
            div().ml_auto().child(if ended {
                crate::t::poll_ended()
            } else {
                crate::t::poll_ends_in(countdown(end.saturating_sub(now)))
            })
        }));
    let mut list = div().flex().flex_col().gap(px(6.));
    for (i, option) in poll.options.iter().enumerate() {
        let bit = 1u32 << i;
        let row_id = SharedString::from(format!("{}-poll-{i}", p.id));
        let label = div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_size(crate::scale::chat_px(14.))
            .line_height(crate::scale::chat_px(18.))
            .text_color(c(TEXT))
            .child(option.label.clone());
        if results {
            let mine = tally.mine.is_some_and(|m| m & bit != 0);
            let pct = tally.percent(i);
            list = list.child(
                div()
                    .id(row_id)
                    .relative()
                    .h(crate::scale::chat_px(34.))
                    .rounded(px(8.))
                    .overflow_hidden()
                    .bg(white_a(0.04))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left_0()
                            .w(gpui::relative(pct as f32 / 100.))
                            .bg(if mine { crate::theme::ta(ACCENT, 0.22) } else { white_a(0.09) }),
                    )
                    .child(
                        div()
                            .relative()
                            .size_full()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .px(px(10.))
                            .child(label)
                            .when(mine, |d| {
                                d.child(svg().path("icons/check.svg").size(px(14.)).flex_shrink_0().text_color(c(ACCENT)))
                            })
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(crate::scale::chat_px(12.5))
                                    .text_color(white_a(0.6))
                                    .child(crate::lang::digits(format!("{pct}%"))),
                            ),
                    ),
            );
        } else {
            let on = picks & bit != 0;
            let (act, id, multi) = (on_act.clone(), p.id.to_string(), poll.multi);
            let mark = div()
                .size(px(16.))
                .flex_shrink_0()
                .border_2()
                .flex()
                .items_center()
                .justify_center()
                .map(|d| if poll.multi { d.rounded(px(4.)) } else { d.rounded_full() })
                .when(on, |d| {
                    d.border_color(c(ACCENT)).bg(c(ACCENT)).child(svg().path("icons/check.svg").size(px(11.)).text_color(c(0x000000)))
                })
                .when(!on, |d| d.border_color(white_a(0.35)));
            list = list.child(
                div()
                    .id(row_id)
                    .h(crate::scale::chat_px(34.))
                    .rounded(px(8.))
                    .border_1()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .px(px(10.))
                    .cursor_pointer()
                    .when(on, |d| d.border_color(crate::theme::ta(ACCENT, 0.6)).bg(crate::theme::ta(ACCENT, 0.08)))
                    .when(!on, |d| d.border_color(gpui::transparent_black()).bg(white_a(0.06)).hover(|d| d.bg(white_a(0.1))))
                    .on_click(move |_, w, cx| act(&id, Act::PollPick(i, multi), w, cx))
                    .child(mark)
                    .child(label),
            );
        }
    }
    let votes = div()
        .id(SharedString::from(format!("{}-poll-n", p.id)))
        .relative()
        .text_size(crate::scale::chat_px(12.))
        .text_color(white_a(0.5))
        .child(crate::t::poll_votes(tally.voters as i64))
        .map(|d| {
            // Results stay hidden until you vote, so the breakdown does too.
            let Some(anchors) = p.voters.filter(|_| results && tally.voters > 0) else {
                return d.tip(crate::t::poll_visible_note());
            };
            let (act, id) = (on_act.clone(), p.id.to_string());
            d.child(crate::kit::anchor(anchors, crate::reactpop::poll_key(p.id)))
                .cursor_pointer()
                .hover(|d| d.text_color(white_a(0.85)).underline())
                .tip(crate::t::poll_see_voters())
                .on_click(move |_, w, cx| act(&id, Act::PollVoters, w, cx))
        });
    let foot = div().flex().items_center().justify_between().gap(px(10.)).child(votes).map(|d| {
        if results {
            return d;
        }
        let ready = picks != 0 && !voting;
        let (act, id) = (on_act.clone(), p.id.to_string());
        d.child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .when(picks == 0, |d| {
                    d.child(div().text_size(crate::scale::chat_px(12.)).text_color(white_a(0.4)).child(if poll.multi {
                        crate::t::poll_select_many()
                    } else {
                        crate::t::poll_select_one()
                    }))
                })
                .child(
                    div()
                        .id(SharedString::from(format!("{}-poll-vote", p.id)))
                        .h(crate::scale::chat_px(30.))
                        .px(px(14.))
                        .rounded(px(8.))
                        .flex()
                        .items_center()
                        .bg(c(PRIMARY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(crate::scale::chat_px(13.))
                        .text_color(c(0x000000))
                        .when(!ready, |d| d.opacity(0.45))
                        .when(ready, |d| d.cursor_pointer().on_click(move |_, w, cx| act(&id, Act::PollVote, w, cx)))
                        .child(if voting { crate::t::poll_voting() } else { crate::t::poll_vote() }),
                ),
        )
    });
    div()
        .id(SharedString::from(format!("{}-poll", p.id)))
        .mt(px(6.))
        .mb(px(2.))
        .max_w(px(420.))
        .p(px(12.))
        .rounded(px(12.))
        .border_1()
        .border_color(white_a(0.08))
        .bg(white_a(0.03))
        .flex()
        .flex_col()
        .gap(px(10.))
        .on_mouse_down(gpui::MouseButton::Right, |_, _, cx| cx.stop_propagation())
        .child(head)
        .child(list)
        .child(foot)
        .into_any_element()
}

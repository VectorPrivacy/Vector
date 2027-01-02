//! Forum Channels (CORD-03 `view: "forum"`): the feed of titled posts, a post's page with its
//! comments as a tree, the New Post pane and the dialog that retitles or retags a post.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnyElement, App, Entity, FontWeight, ListAlignment, ListState, SharedString, Window, div, img, px, svg};

use crate::composer::TextInput;
use crate::data::{Channel, ForumMeta, Row, Store};
use crate::kit::Tipped as _;
use crate::t;
use crate::theme::*;
use vector_core::Message;
use vector_core::community::forum::{MAX_POST_TAGS, MAX_TITLE_BYTES};
use vector_core::db::threads::ForumPost;

/// Reply levels shown under a comment before the rest tuck behind "more replies".
const SHOWN_LEVELS: u8 = 3;

/// What a feed row shows of a post beyond its feed entry.
#[derive(Clone, Debug, Default)]
pub struct Body {
    /// One line of the post's words.
    pub excerpt: SharedString,
    pub attachments: Vec<vector_core::types::Attachment>,
    pub poll: Option<std::sync::Arc<vector_core::polls::Poll>>,
}

impl Body {
    /// The line that names a thread: the message's words, or what it attached.
    pub fn heading(&self) -> String {
        if !self.excerpt.is_empty() {
            return self.excerpt.to_string();
        }
        self.attachments.first().map(|a| crate::data::attachment_type(a).1.to_string()).unwrap_or_default()
    }

    pub fn of(m: &Message) -> Self {
        Body { excerpt: crate::preview::plain(&m.content).into(), attachments: m.attachments.clone(), poll: m.poll.as_deref().map(|p| std::sync::Arc::new(p.clone())) }
    }
}

/// One Forum's posts as last read, refreshed only by that Forum's events.
#[derive(Default)]
pub struct Feed {
    pub posts: Rc<Vec<ForumPost>>,
    pub bodies: Rc<HashMap<String, Body>>,
    pub loaded: bool,
    /// Still walking back to the Forum's first post.
    pub walking: bool,
    /// Bumps whenever `posts`, `bodies` or `walking` change.
    pub seq: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FeedRow {
    Pinned,
    Posts,
    Post(usize),
    /// One line of the gallery's cards, and how many it holds when full.
    Cards(Vec<usize>, usize),
    Empty(bool),
    /// Older posts still on their way.
    Loading,
}

/// A comment tree's sizes: the step per reply level, the avatar, and the deepest level indented.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Metrics {
    pub indent: f32,
    pub avatar: f32,
    pub cap: u8,
}

impl Metrics {
    pub fn new(slim: bool) -> Self {
        if slim { Metrics { indent: 22., avatar: 24., cap: 4 } } else { Metrics { indent: 34., avatar: 28., cap: 7 } }
    }

    /// Where a row at `level` starts, from the row's left edge.
    pub fn left(&self, level: u8) -> f32 {
        12. + level.min(self.cap) as f32 * self.indent
    }

    /// The thread line under an avatar at `level`.
    fn line(&self, level: u8) -> f32 {
        self.left(level) + self.avatar / 2. - 1.
    }
}

/// One row of a comment tree: a comment, or the stub its folded replies hide behind.
#[derive(Clone, Debug, Default, PartialEq, Hash)]
pub struct Node {
    /// 0 for a reply to the post itself.
    pub level: u8,
    /// Each ancestor level's comment, and whether its line runs on below this row.
    pub rails: Vec<(String, bool)>,
    /// Shown replies hang under this one.
    pub stem: bool,
    pub closed: bool,
    /// Every reply under it (a stub: the replies it hides).
    pub replies: u32,
    /// Arrived since the post was last read.
    pub new: bool,
    pub new_below: u32,
    /// By the post's author.
    pub op: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    /// An index into the chat's messages.
    Comment(usize),
    /// The replies folded under this comment.
    More(String),
}

/// The stub's key among a [`Tree`]'s nodes.
pub fn more_key(parent: &str) -> String {
    format!("more:{parent}")
}

/// A post's comments laid out as a tree, for the timeline's rows.
#[derive(Default, Clone)]
pub struct Tree {
    pub post: String,
    pub nodes: HashMap<String, Node>,
    pub metrics: Metrics,
}

/// What the reader folded and unfolded on post pages.
#[derive(Default)]
pub struct Folding {
    pub closed: HashSet<String>,
    pub opened: HashSet<String>,
    /// Comments by others sent after this second are new; 0 marks none.
    pub fresh_after: u64,
}

impl Folding {
    /// Unfolds whatever hides `id`.
    pub fn reveal(&mut self, messages: &[Message], post: &str, id: &str) {
        let parents: HashMap<&str, &str> = messages
            .iter()
            .filter(|m| m.thread.as_deref() == Some(post))
            .map(|m| (m.id.as_str(), m.replied_to.as_str()))
            .collect();
        self.closed.remove(id);
        let mut at = id;
        let mut seen = HashSet::new();
        while let Some(&up) = parents.get(at) {
            if !parents.contains_key(up) || !seen.insert(up) {
                break;
            }
            self.closed.remove(up);
            self.opened.insert(up.to_string());
            at = up;
        }
    }
}

/// Where a page read before opens.
#[derive(Clone, Debug, PartialEq)]
pub enum Resume {
    /// The first comment or reply since the last read.
    New(String),
    /// Nothing is new: the newest one read.
    Read(String),
}

/// `read` is the second the page was last read through. Threads run in time order and comment
/// trees in the order drawn, so "first new" is the first on the page either way.
pub fn resume_at(messages: &[Message], post: &str, read: u64, apart: bool, seen: Option<&HashSet<String>>) -> Option<Resume> {
    let mut order: Vec<usize> = if apart {
        (0..messages.len()).filter(|&i| messages[i].thread.as_deref() == Some(post)).collect()
    } else {
        tree(messages, post).into_iter().skip(1).map(|(i, _)| i).collect()
    };
    if apart {
        order.sort_by_key(|&i| messages[i].at);
    }
    // A tree is read out of time order: what was on screen past the marker isn't offered again.
    let new = |m: &Message| !m.mine && m.at / 1000 > read && !seen.is_some_and(|s| s.contains(&m.id));
    if let Some(&i) = order.iter().find(|&&i| new(&messages[i])) {
        return Some(Resume::New(messages[i].id.clone()));
    }
    order.into_iter().max_by_key(|&i| messages[i].at).map(|i| Resume::Read(messages[i].id.clone()))
}

/// How far a page is read, given what has been on screen: the second just short of the first
/// reply not yet seen, and whether that is all of them. The marker is one time, so a reply seen
/// after an unseen older one waits for it. `floor` is what was read before.
pub fn seen_through(messages: &[Message], post: &str, floor: u64, seen: &HashSet<String>) -> (u64, bool) {
    let (mut newest, mut unseen) = (0, None::<u64>);
    for m in messages.iter().filter(|m| m.id == post || m.thread.as_deref() == Some(post)) {
        let at = m.at / 1000;
        newest = newest.max(at);
        if m.id != post && !m.mine && at > floor && !seen.contains(&m.id) {
            unseen = Some(unseen.map_or(at, |u| u.min(at)));
        }
    }
    (unseen.map_or(newest, |u| u.saturating_sub(1).min(newest)).max(floor), unseen.is_none())
}

/// Puts the row a page resumes at on screen. `height` is the viewport's, `ix` the row of the
/// message resumed at; `apart` threads carry a NEW divider just above their first new reply.
pub fn scroll_resume(list: &gpui::ListState, resume: &Resume, ix: usize, height: gpui::Pixels, apart: bool) {
    let height = if height > gpui::px(0.) { height } else { gpui::px(600.) };
    let (ix, above) = match resume {
        // What was read stays in view above the first new one.
        Resume::New(_) => (ix.saturating_sub(apart as usize), 0.25),
        Resume::Read(_) if apart => return list.scroll_to_end(),
        Resume::Read(_) => (ix, 0.5),
    };
    list.scroll_to(gpui::ListOffset { item_ix: ix, offset_in_item: gpui::px(0.) });
    list.scroll_by(-height * above);
}

/// The rows under `post`, depth first: deep replies fold behind a stub until opened.
pub fn layout(messages: &[Message], post: &str, folding: &Folding, metrics: Metrics) -> (Vec<Entry>, HashMap<String, Node>) {
    let order = tree(messages, post);
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); order.len()];
    let mut stack: Vec<usize> = Vec::new();
    for (k, &(_, depth)) in order.iter().enumerate() {
        stack.truncate(depth as usize);
        if let Some(&up) = stack.last() {
            children[up].push(k);
        }
        stack.push(k);
    }
    let op = order.first().and_then(|&(i, _)| messages[i].npub.as_deref());
    let fresh = |i: usize| {
        let m = &messages[i];
        folding.fresh_after > 0 && !m.mine && m.at / 1000 > folding.fresh_after
    };
    // Descendants and new ones, leaves first.
    let mut below = vec![(0u32, 0u32); order.len()];
    for k in (0..order.len()).rev() {
        below[k] = children[k].iter().fold((0, 0), |(n, new), &c| (n + 1 + below[c].0, new + fresh(order[c].0) as u32 + below[c].1));
    }
    let mut rows = Vec::with_capacity(order.len());
    let mut nodes = HashMap::with_capacity(order.len());
    let Some(top) = children.first() else { return (rows, nodes) };
    // (comment, level, deepest level shown here, its ancestors' rails)
    let mut walk: Vec<(usize, u8, u8, Vec<(String, bool)>)> =
        top.iter().rev().map(|&c| (c, 0, SHOWN_LEVELS, Vec::new())).collect();
    while let Some((k, level, mut limit, rails)) = walk.pop() {
        let (i, _) = order[k];
        let m = &messages[i];
        let kids = &children[k];
        let closed = folding.closed.contains(&m.id);
        if folding.opened.contains(&m.id) {
            limit = limit.max(level.saturating_add(SHOWN_LEVELS));
        }
        // A lone leaf is shorter shown than stubbed.
        let folded = !closed && !kids.is_empty() && level.saturating_add(1) > limit && below[k].0 > 1;
        let shown = !closed && !kids.is_empty();
        nodes.insert(
            m.id.clone(),
            Node {
                level,
                rails: rails.clone(),
                stem: shown && level < metrics.cap,
                closed,
                replies: below[k].0,
                new: fresh(i),
                new_below: below[k].1,
                op: op.is_some() && m.npub.as_deref() == op,
            },
        );
        rows.push(Entry::Comment(i));
        if !shown {
            continue;
        }
        let under = |more: bool| {
            let mut r = rails.clone();
            if r.len() < metrics.cap as usize {
                r.push((m.id.clone(), more));
            }
            r
        };
        let level = level.saturating_add(1);
        if folded {
            nodes.insert(more_key(&m.id), Node { level, rails: under(false), replies: below[k].0, new_below: below[k].1, ..Node::default() });
            rows.push(Entry::More(m.id.clone()));
            continue;
        }
        for (n, &c) in kids.iter().enumerate().rev() {
            walk.push((c, level, limit, under(n + 1 < kids.len())));
        }
    }
    (rows, nodes)
}

/// What the timeline's rows read of the Forum: the open post's tree, the thread line under the
/// pointer, and comment counts for titled posts in a chat timeline.
#[derive(Default, Clone)]
pub struct RowCtx {
    pub tree: Option<Tree>,
    pub lit: Option<String>,
    pub counts: HashMap<String, u32>,
    /// A text channel's threads, by the message each hangs from.
    pub threads: HashMap<String, ForumPost>,
    /// The thread open in a text channel: its replies quote only each other.
    pub root: Option<String>,
}

/// The New Post pane: its title, tags and poll; the composer below takes the body.
pub struct Compose {
    pub channel: String,
    pub title: Entity<TextInput>,
    pub tags: Vec<String>,
    pub poll: Option<crate::pollcompose::Draft>,
    pub error: Option<String>,
}

/// The dialog that retitles and retags a post.
pub struct EditPost {
    pub channel: String,
    pub post: String,
    pub title: Entity<TextInput>,
    pub tags: Vec<String>,
    pub saved: (String, Vec<String>),
    /// Its title is a poll's question, which stays as voted on.
    pub poll: bool,
    pub busy: bool,
    pub error: Option<String>,
}

pub struct Forum {
    pub feeds: HashMap<String, Feed>,
    /// The order each Forum was last sorted in here: true for newest posts first.
    pub newest: HashMap<String, bool>,
    pub filter: HashMap<String, Vec<String>>,
    /// Forums this device shows as a plain timeline.
    pub chat_view: HashSet<String>,
    /// The layout this device picked per Forum: true for the gallery.
    pub gallery: HashMap<String, bool>,
    /// The feed's width, as last laid out: the gallery's columns follow it.
    pub width: Rc<std::cell::Cell<f32>>,
    /// The post open on the open channel.
    pub post: Option<String>,
    /// A text channel's thread list is up.
    pub listing: bool,
    pub compose: Option<Compose>,
    pub edit: Option<EditPost>,
    pub list: ListState,
    pub rows: Rc<Vec<FeedRow>>,
    rows_key: Option<(String, u64, bool, usize, Vec<String>, Vec<String>)>,
    pub loading: HashSet<String>,
    /// Forums walking back to their first post now.
    pub walks: HashSet<String>,
    /// Forums whose feed changed while a read was running: read once more after it.
    pub again: HashSet<String>,
    /// A post just sent, by channel and title: its page opens once the feed holds it.
    pub await_post: Option<(String, String)>,
    /// A message to land on once the open post's comments are read in.
    pub jump_to: Option<String>,
    /// The chat timeline a post's page took over from, and its row keys: back returns to its place.
    pub behind: Option<(String, gpui::ListState, Vec<u64>)>,
    /// The comments and replies that have been on screen, by post.
    pub seen: HashMap<String, HashSet<String>>,
    /// Posts whose comments were read in from the database: only those can be judged.
    pub held: HashSet<String>,
    /// A look at the open page is already on its way.
    pub watching: bool,
    /// The rows last noted, so a scroll within them costs a comparison.
    pub seen_rows: std::ops::Range<usize>,
    pub rows_ctx: Rc<RowCtx>,
    pub folding: Folding,
    /// The row whose stretch of the lit thread line the pointer is on.
    pub lit_row: String,
    /// Rows just unfolded, fading in.
    pub unfolded: Option<(web_time::Instant, HashSet<String>)>,
}

const PREFS: &str = "forum_prefs";

impl Forum {
    pub fn new() -> Self {
        let (newest, chat_view, gallery) = load_prefs();
        Self {
            feeds: HashMap::new(),
            newest,
            filter: HashMap::new(),
            chat_view,
            gallery,
            width: Rc::new(std::cell::Cell::new(0.)),
            post: None,
            listing: false,
            compose: None,
            edit: None,
            list: ListState::new(0, ListAlignment::Top, px(800.)),
            rows: Rc::new(Vec::new()),
            rows_key: None,
            loading: HashSet::new(),
            walks: HashSet::new(),
            again: HashSet::new(),
            await_post: None,
            jump_to: None,
            behind: None,
            seen: HashMap::new(),
            held: HashSet::new(),
            watching: false,
            seen_rows: 0..0,
            rows_ctx: Rc::new(RowCtx::default()),
            folding: Folding::default(),
            lit_row: String::new(),
            unfolded: None,
        }
    }

    /// Newest-first for `ch`: this device's pick, else the Forum's default.
    pub fn sorted_newest(&self, ch: &Channel) -> bool {
        self.newest.get(&ch.channel_id).copied().unwrap_or(ch.forum.newest())
    }

    /// The gallery for `ch`: this device's pick, else the Forum's default.
    pub fn in_gallery(&self, ch: &Channel) -> bool {
        self.gallery.get(&ch.channel_id).copied().unwrap_or(ch.forum.gallery())
    }

    /// The gallery's columns at the feed's current width; 0 in the list.
    pub fn columns(&self, ch: &Channel) -> usize {
        if self.in_gallery(ch) { gallery_columns(self.width.get()) } else { 0 }
    }

    pub fn save_prefs(&self) {
        let v = serde_json::json!({
            "newest": self.newest,
            "gallery": self.gallery,
            "chat": self.chat_view.iter().collect::<Vec<_>>(),
        });
        crate::backend::device::set(PREFS, v.to_string());
    }

    /// The feed's rows for `ch`, rebuilt only when its posts, order, filter or pins changed.
    pub fn sync_rows(&mut self, ch: &Channel, pinned: &[String]) -> bool {
        let newest = self.sorted_newest(ch);
        let filter = self.filter.get(&ch.channel_id).cloned().unwrap_or_default();
        let seq = self.feeds.get(&ch.channel_id).map_or(0, |f| f.seq);
        let cols = self.columns(ch);
        let key = (ch.channel_id.clone(), seq, newest, cols, filter.clone(), pinned.to_vec());
        if self.rows_key.as_ref() == Some(&key) {
            return false;
        }
        let rows = match self.feeds.get(&ch.channel_id) {
            Some(feed) => {
                let rows = feed_rows(feed, newest, &filter, pinned);
                if cols > 0 { into_cards(rows, cols) } else { rows }
            }
            None => Vec::new(),
        };
        let top = self.list.logical_scroll_top();
        let same_channel = self.rows_key.as_ref().is_some_and(|k| k.0 == ch.channel_id);
        self.list.reset(rows.len());
        if same_channel {
            self.list.scroll_to(top);
        }
        self.rows = Rc::new(rows);
        self.rows_key = Some(key);
        true
    }
}

fn load_prefs() -> (HashMap<String, bool>, HashSet<String>, HashMap<String, bool>) {
    let v: serde_json::Value = crate::backend::device::get(PREFS).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let newest = serde_json::from_value(v["newest"].clone()).unwrap_or_default();
    let chat = serde_json::from_value(v["chat"].clone()).unwrap_or_default();
    let gallery = serde_json::from_value(v["gallery"].clone()).unwrap_or_default();
    (newest, chat, gallery)
}

/// The feed's side margin and the space between cards.
pub const FEED_PAD: f32 = 16.;
const CARD_MIN_W: f32 = 230.;
const GALLERY_MAX_COLS: usize = 5;

/// How many cards fit across a feed `width` wide: two until it has been laid out.
pub fn gallery_columns(width: f32) -> usize {
    if width <= 0. {
        return 2;
    }
    (((width - FEED_PAD) / (CARD_MIN_W + FEED_PAD)).floor() as usize).clamp(1, GALLERY_MAX_COLS)
}

/// One card's width in a feed `width` wide.
pub fn card_width(width: f32, cols: usize) -> f32 {
    ((width - FEED_PAD * (cols as f32 + 1.)) / cols as f32).max(CARD_MIN_W.min(width))
}

/// The list's rows as the gallery's: each run of posts in lines of `cols`.
pub fn into_cards(rows: Vec<FeedRow>, cols: usize) -> Vec<FeedRow> {
    let mut out = Vec::with_capacity(rows.len() / cols.max(1) + 3);
    let mut line = Vec::with_capacity(cols);
    for row in rows {
        match row {
            FeedRow::Post(i) => {
                line.push(i);
                if line.len() == cols {
                    out.push(FeedRow::Cards(std::mem::replace(&mut line, Vec::with_capacity(cols)), cols));
                }
            }
            other => {
                if !line.is_empty() {
                    out.push(FeedRow::Cards(std::mem::take(&mut line), cols));
                }
                out.push(other);
            }
        }
    }
    if !line.is_empty() {
        out.push(FeedRow::Cards(line, cols));
    }
    out
}

/// Pinned posts first, then the rest in `newest` or activity order, each passing `filter`.
pub fn feed_rows(feed: &Feed, newest: bool, filter: &[String], pinned: &[String]) -> Vec<FeedRow> {
    let mut order: Vec<usize> = (0..feed.posts.len())
        .filter(|&i| filter.iter().all(|t| feed.posts[i].tags.contains(t)))
        .collect();
    let key = |p: &ForumPost| if newest { p.at } else { p.last_at.max(p.at) };
    order.sort_by(|&a, &b| key(&feed.posts[b]).cmp(&key(&feed.posts[a])).then_with(|| feed.posts[a].id.cmp(&feed.posts[b].id)));
    let (pins, rest): (Vec<usize>, Vec<usize>) = order.into_iter().partition(|&i| pinned.contains(&feed.posts[i].id));
    let mut rows = Vec::with_capacity(pins.len() + rest.len() + 2);
    if !pins.is_empty() {
        rows.push(FeedRow::Pinned);
        rows.extend(pins.into_iter().map(FeedRow::Post));
        if !rest.is_empty() {
            rows.push(FeedRow::Posts);
        }
    }
    if rows.is_empty() && rest.is_empty() {
        rows.push(if feed.walking && filter.is_empty() { FeedRow::Loading } else { FeedRow::Empty(!filter.is_empty()) });
        return rows;
    }
    rows.extend(rest.into_iter().map(FeedRow::Post));
    if feed.walking {
        rows.push(FeedRow::Loading);
    }
    rows
}

/// Posts of mine still sending or not sent, under a temporary id until they land: once the
/// published row is there too, that one alone is shown.
pub fn with_unsent(store: &Store, channel: &str, posts: &mut Vec<ForumPost>, bodies: &HashMap<String, Body>) -> Vec<(String, Body)> {
    let waiting = |p: &ForumPost| p.id.starts_with("pending-");
    let landed: Vec<(u64, String)> = posts.iter().filter(|p| p.mine && !waiting(p)).map(|p| (p.at, p.title.clone())).collect();
    posts.retain(|p| !waiting(p) || !landed.iter().any(|(at, title)| *at == p.at && *title == p.title));
    let Some(chat) = store.chat(channel) else { return Vec::new() };
    let mut out = Vec::new();
    for m in chat.messages.iter().filter(|m| m.mine && (m.pending || m.failed) && m.thread.is_none()) {
        let Some(title) = &m.title else { continue };
        if posts.iter().any(|p| p.id == m.id || (p.mine && p.at == m.at && p.title == *title)) {
            continue;
        }
        posts.push(ForumPost {
            id: m.id.clone(),
            title: title.clone(),
            npub: m.npub.clone(),
            mine: true,
            at: m.at,
            last_at: m.at,
            last_npub: m.npub.clone(),
            tags: m.forum_tags.clone(),
            ..Default::default()
        });
        if !bodies.contains_key(&m.id) {
            out.push((m.id.clone(), Body::of(m)));
        }
    }
    out
}

/// A post of mine not on the relays yet: `Some(true)` once it failed.
pub fn unsent(store: &Store, channel: &str, p: &ForumPost) -> Option<bool> {
    if !p.mine {
        return None;
    }
    store.chat(channel)?.messages.iter().rev().find(|m| m.id == p.id).filter(|m| m.pending || m.failed).map(|m| m.failed)
}

/// The comments of `post` among `messages`, depth first, oldest first among siblings: each
/// message's index and depth (the post 0). A comment whose parent isn't held hangs off the post.
pub fn tree(messages: &[Message], post: &str) -> Vec<(usize, u8)> {
    let Some(root) = messages.iter().position(|m| m.id == post) else { return Vec::new() };
    let members: HashMap<&str, usize> = messages
        .iter()
        .enumerate()
        .filter(|(_, m)| m.thread.as_deref() == Some(post))
        .map(|(i, m)| (m.id.as_str(), i))
        .collect();
    let mut children: HashMap<&str, Vec<usize>> = HashMap::new();
    for (&id, &i) in &members {
        let parent = messages[i].replied_to.as_str();
        let parent = if members.contains_key(parent) && parent != id { parent } else { post };
        children.entry(parent).or_default().push(i);
    }
    for kids in children.values_mut() {
        kids.sort_by_key(|&i| (messages[i].at, i));
    }
    let mut out = Vec::with_capacity(members.len() + 1);
    let mut stack = vec![(root, 0u8)];
    let mut seen = HashSet::new();
    while let Some((i, d)) = stack.pop() {
        if !seen.insert(i) {
            continue;
        }
        out.push((i, d));
        if let Some(kids) = children.get(messages[i].id.as_str()) {
            for &k in kids.iter().rev() {
                stack.push((k, d.saturating_add(1)));
            }
        }
    }
    out
}

/// A fixture Forum's feed from the messages it holds: `locks` names each locked post's locker.
pub fn fixture_posts(messages: &[Message], me: &str, locks: &HashMap<String, String>, threads: bool) -> Vec<ForumPost> {
    messages
        .iter()
        .filter(|m| m.thread.is_none() && if threads { messages.iter().any(|c| c.thread.as_deref() == Some(m.id.as_str())) } else { m.title.is_some() })
        .map(|p| {
            let comments: Vec<&Message> = messages.iter().filter(|c| c.thread.as_deref() == Some(p.id.as_str())).collect();
            let last = comments.iter().map(|c| c.at).max().unwrap_or(p.at);
            let mut participants: Vec<String> = Vec::new();
            for c in comments.iter().rev() {
                if let Some(n) = &c.npub
                    && !participants.contains(n)
                    && participants.len() < vector_core::db::threads::PARTICIPANTS
                {
                    participants.push(n.clone());
                }
            }
            let locker = locks.get(&p.id);
            ForumPost {
                id: p.id.clone(),
                title: p.title.clone().unwrap_or_default(),
                npub: p.npub.clone(),
                mine: p.npub.as_deref() == Some(me),
                at: p.at,
                comments: comments.len() as u32,
                last_at: last,
                last_npub: comments.last().and_then(|c| c.npub.clone()).or_else(|| p.npub.clone()),
                participants,
                tags: p.forum_tags.clone(),
                locked: locker.is_some(),
                locked_by: locker.filter(|l| !l.is_empty()).cloned(),
                locked_at: locker.map(|_| last),
                auto_locked: locker.is_some_and(|l| l.is_empty()),
                edited: false,
                unread: false,
                follow: None,
                joined: p.npub.as_deref() == Some(me) || comments.iter().any(|c| c.npub.as_deref() == Some(me)),
            }
        })
        .collect()
}

#[derive(Clone)]
pub enum Act {
    NewPost,
    /// A text channel's thread list.
    Threads,
    SortMenu(gpui::Point<gpui::Pixels>),
    Filter(String),
    ClearFilter,
    Open(String),
    Menu(String, gpui::Point<gpui::Pixels>),
    Back,
    ComposeTag(String),
    /// Opens the dialog that makes the new post's poll, or changes it.
    ComposePoll,
    DropPoll,
    CloseCompose,
    EditTag(String),
    EditSave,
    EditClose,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

fn click(on: &OnAct, act: impl Fn() -> Act + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| on(act(), w, cx)
}

/// The space above a comment's avatar.
pub fn row_top(level: u8) -> f32 {
    if level == 0 { 14. } else { 8. }
}

/// A post's page as timeline rows: it, a divider, then its comments as a tree. A text channel's
/// thread (`apart`) is flat instead, with no [`Tree`].
pub fn post_rows(messages: &[Message], post: &str, apart: bool, folding: &mut Folding, slim: bool) -> (Vec<Row>, Option<Tree>) {
    // A comment of mine on its way out is never left folded.
    for m in messages.iter().filter(|m| m.mine && m.pending && m.thread.as_deref() == Some(post)) {
        folding.reveal(messages, post, &m.id);
    }
    let root = messages.iter().position(|m| m.id == post);
    let mut rows = Vec::new();
    if apart {
        rows.extend(root.map(|index| Row::Message { index, first: true, run: 1, shown: 0 }));
        let mut replies: Vec<usize> = (0..messages.len()).filter(|&i| messages[i].thread.as_deref() == Some(post)).collect();
        replies.sort_by_key(|&i| messages[i].at);
        if !replies.is_empty() && !rows.is_empty() {
            rows.push(Row::Notice(t::forum_replies(replies.len() as i64).into()));
        }
        let mut prev: Option<usize> = None;
        let mut marked = folding.fresh_after == 0;
        for i in replies {
            // A reply answering another reply shows that quote, so it heads its own run.
            let m = &messages[i];
            let mut first = m.replied_to != post || prev.is_none_or(|p| messages[p].npub != m.npub || m.at.saturating_sub(messages[p].at) > 7 * 60_000);
            if !marked && !m.mine && m.at / 1000 > folding.fresh_after {
                rows.push(Row::Unread);
                marked = true;
                first = true;
            }
            rows.push(Row::Message { index: i, first, run: 1, shown: 0 });
            prev = Some(i);
        }
        return (rows, None);
    }
    let metrics = Metrics::new(slim);
    let (entries, nodes) = layout(messages, post, folding, metrics);
    if let Some(index) = root {
        rows.push(Row::Message { index, first: true, run: 1, shown: 0 });
        let n = messages.iter().filter(|m| m.thread.as_deref() == Some(post)).count() as i64;
        rows.push(Row::Notice(if n == 0 { t::forum_no_comments().into() } else { t::forum_comment_count(n).into() }));
    }
    rows.extend(entries.into_iter().map(|e| match e {
        Entry::Comment(index) => Row::Message { index, first: true, run: 1, shown: 0 },
        Entry::More(parent) => Row::More { parent },
    }));
    (rows, Some(Tree { post: post.to_string(), nodes, metrics }))
}

/// The thread lines beside a row: one per ancestor, an elbow into the row's own avatar or stub,
/// and the stem down to its replies. `middle` is the height the elbow meets; `fold` and `lit`
/// close a comment's branch and light its line.
pub fn rails(
    key: &str,
    node: &Node,
    metrics: Metrics,
    lit: Option<&str>,
    middle: f32,
    fold: Rc<dyn Fn(&str, &mut Window, &mut App)>,
    light: Rc<dyn Fn(&str, bool, &mut Window, &mut App)>,
) -> Vec<AnyElement> {
    // A finger needs more than a pointer does.
    const HIT: f32 = if cfg!(target_os = "android") { 22. } else { 14. };
    let column = |id: &str, level: u8| {
        let (on, hover, at) = (fold.clone(), light.clone(), id.to_string());
        let over = at.clone();
        div()
            .id(SharedString::from(format!("rail-{key}-{level}")))
            .aria_label(t::forum_collapse())
            .absolute()
            .left(px(metrics.line(level) - (HIT - 2.) / 2.))
            .w(px(HIT))
            .cursor_pointer()
            .on_hover(move |h, w, cx| hover(&over, *h, w, cx))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(&at, w, cx)
            })
    };
    // Opaque, so an elbow laid over its own line doesn't brighten.
    let ink = |id: &str| if lit == Some(id) { c(0x6e6e6e) } else { c(0x282828) };
    let stroke = |id: &str| div().absolute().left(px((HIT - 2.) / 2.)).w(px(2.)).bg(ink(id));
    let mut out = Vec::with_capacity(node.rails.len() + 1);
    let elbow_level = (node.level <= metrics.cap).then(|| node.level.checked_sub(1)).flatten();
    for (i, (id, runs_on)) in node.rails.iter().enumerate() {
        let level = i as u8;
        let elbow = elbow_level == Some(level);
        if !elbow && !runs_on {
            continue;
        }
        let mut col = column(id, level).top_0();
        col = if *runs_on { col.bottom_0().child(stroke(id).top_0().bottom_0()) } else { col.h(px(middle + 1.)) };
        if elbow {
            col = col.child(
                div()
                    .absolute()
                    .left(px((HIT - 2.) / 2.))
                    .top_0()
                    .h(px(middle + 1.))
                    .w(px(metrics.left(node.level) - metrics.line(level) - 4.))
                    .border_l_2()
                    .border_b_2()
                    .border_color(ink(id))
                    .rounded_bl(px(9.)),
            );
        }
        out.push(col.into_any_element());
    }
    if node.stem {
        let top = row_top(node.level) + metrics.avatar + 4.;
        out.push(column(key, node.level).top(px(top)).bottom_0().child(stroke(key).top_0().bottom_0()).into_any_element());
    }
    out
}

/// When a comment or post was written, as its header says it.
pub fn stamp(now_ms: u64, at_ms: u64) -> String {
    use chrono::Datelike as _;
    let (now, then) = (crate::data::local(now_ms), crate::data::local(at_ms));
    match (now.date_naive() - then.date_naive()).num_days() {
        0 => t::forum_today_at(crate::data::clock(at_ms)).into(),
        1 => t::forum_yesterday_at(crate::data::clock(at_ms)).into(),
        _ => {
            let style = if now.year() == then.year() { crate::dates::DateStyle::DayMonth } else { crate::dates::DateStyle::Medium };
            crate::dates::date_time(&then, style, crate::dates::Clock::SHORT)
        }
    }
}

/// A tag's emoji, as Twemoji where it has one.
fn emoji(e: &str, size: f32) -> AnyElement {
    match crate::emoji::twemoji(e) {
        Some(path) => img(path).size(px(size)).flex_shrink_0().into_any_element(),
        None => div().text_size(px(size * 0.9)).line_height(px(size)).child(e.to_string()).into_any_element(),
    }
}

/// A tag's chip: lit when picked, dimmed when it can't be.
pub fn tag_chip(meta: &ForumMeta, id: &str, lit: bool, small: bool) -> gpui::Div {
    let tag = meta.tag(id);
    let name = tag.map_or_else(|| id.to_string(), |t| t.name.clone());
    let (h, size, px_) = if small { (20., 12., 7.) } else { (28., 13., 10.) };
    div()
        .h(px(h))
        .px(px(px_))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(5.))
        .rounded(px(999.))
        .border_1()
        .text_size(px(size))
        .font_weight(FontWeight::MEDIUM)
        .when(lit, |d| d.border_color(c(ACCENT).opacity(0.55)).bg(c(0x1b2621)).text_color(c(0xe8e8e8)))
        .when(!lit, |d| d.border_color(c(0x2a2a2a)).bg(c(0x161616)).text_color(c(0xbdbdbd)))
        .children(tag.and_then(|t| t.emoji.as_deref()).map(|e| emoji(e, if small { 12. } else { 14. })))
        .child(div().whitespace_nowrap().child(name))
        .when(tag.is_some_and(|t| t.moderated), |d| d.child(svg().path("icons/shield-filled.svg").size(px(if small { 9. } else { 11. })).text_color(white_a(0.45))))
}

fn new_post_button(on: &OnAct, slim: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id("forum-new-post")
        .h(px(if slim { 40. } else { 32. }))
        .px(px(if slim { 16. } else { 13. }))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(7.))
        .rounded(px(if slim { 999. } else { 9. }))
        .bg(c(PRIMARY))
        .cursor_pointer()
        .text_size(px(if slim { 15. } else { 14. }))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(0x000000))
        .hover(|d| d.opacity(0.9))
        .on_click(click(on, || Act::NewPost))
        .child(svg().path("icons/plus.svg").size(px(13.)).text_color(c(0x000000)))
        .child(if slim { t::forum_post_short() } else { t::forum_new_post() })
}

/// A phone's New Post: floating over the feed's corner, so the toolbar leaves the tags room.
pub fn post_fab(on: &OnAct) -> AnyElement {
    new_post_button(on, true).occlude().absolute().right(px(16.)).bottom(px(18.)).shadow_lg().into_any_element()
}

fn sort_button(on: &OnAct, slim: bool) -> impl IntoElement {
    let on = on.clone();
    div()
        .id("forum-sort-view")
        .h(px(32.))
        .when(slim, |d| d.w(px(36.)).justify_center().aria_label(t::forum_sort_view()))
        .when(!slim, |d| d.px(px(11.)))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(7.))
        .rounded(px(9.))
        .border_1()
        .border_color(white_a(0.1))
        .cursor_pointer()
        .text_size(px(13.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(white_a(0.75))
        .hover(|d| d.bg(white_a(0.04)).text_color(c(0xffffff)))
        .on_mouse_down(gpui::MouseButton::Left, move |e, w, cx| {
            cx.stop_propagation();
            on(Act::SortMenu(e.position), w, cx)
        })
        .child(svg().path("icons/sort.svg").size(px(if slim { 16. } else { 14. })).text_color(white_a(0.6)))
        .when(!slim, |d| {
            d.child(div().whitespace_nowrap().child(t::forum_sort_view()))
                .child(svg().path("icons/chevron-down.svg").size(px(12.)).text_color(white_a(0.5)))
        })
}

/// Over the feed: Sort & View, the tag filter and New Post.
pub fn toolbar(f: &Forum, ch: &Channel, can_post: bool, slim: bool, on: &OnAct) -> AnyElement {
    let filter = f.filter.get(&ch.channel_id).cloned().unwrap_or_default();
    let pad = if slim { 12. } else { FEED_PAD };
    let chips = (!ch.forum.tags.is_empty()).then(|| {
        div()
            .id("forum-tag-filter")
            .flex()
            .items_center()
            .gap(px(6.))
            .when(slim, |d| d.overflow_x_scroll())
            .when(!slim, |d| d.flex_wrap())
            .children(ch.forum.tags.iter().map(|tag| {
                let id = tag.id.clone();
                tag_chip(&ch.forum, &tag.id, filter.contains(&tag.id), false)
                    .id(SharedString::from(format!("forum-filter-{}", tag.id)))
                    .cursor_pointer()
                    .on_click(click(on, move || Act::Filter(id.clone())))
            }))
            .when(!filter.is_empty(), |d| {
                d.child(
                    div()
                        .id("forum-clear-filter")
                        .h(px(28.))
                        .px(px(8.))
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .cursor_pointer()
                        .text_size(px(13.))
                        .text_color(white_a(0.5))
                        .hover(|d| d.text_color(c(0xffffff)))
                        .on_click(click(on, || Act::ClearFilter))
                        .child(t::forum_clear_filter()),
                )
            })
    });
    let row = div()
        .flex()
        .items_start()
        .gap(px(if slim { 8. } else { 10. }))
        .child(sort_button(on, slim))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(if slim { 8. } else { 10. }))
                .min_h(px(32.))
                .when(chips.is_some(), |d| d.child(div().w(px(1.)).h(px(20.)).flex_shrink_0().bg(white_a(0.1))))
                .children(chips.map(|c| div().flex_1().min_w_0().child(c))),
        )
        .when(can_post && !slim, |d| d.child(new_post_button(on, false)));
    div()
        .flex_shrink_0()
        .px(px(pad))
        .pt(px(14.))
        .pb(px(12.))
        .child(row)
        .into_any_element()
}

fn section_head(text: SharedString) -> AnyElement {
    crate::kit::spaced(text.to_uppercase(), 1.)
        .px(px(FEED_PAD + 2.))
        .pt(px(10.))
        .pb(px(10.))
        .text_size(px(11.))
        .font_weight(FontWeight::BOLD)
        .text_color(white_a(0.45))
        .into_any_element()
}

/// One row of the feed. `pictures` gives a post's pictures at the size its card draws them, and
/// `polls` the poll to vote in on a list's card.
pub fn feed_row(row: &FeedRow, store: &Store, posts: &[ForumPost], bodies: &HashMap<String, Body>, ch: &Channel, pictures: &dyn Fn(&ForumPost) -> Vec<Picture>, polls: &dyn Fn(&ForumPost) -> Option<AnyElement>, open: Option<&str>, newest: bool, slim: bool, on: &OnAct) -> AnyElement {
    match row {
        FeedRow::Pinned => section_head(t::forum_pinned()),
        FeedRow::Posts => section_head(t::forum_posts()),
        FeedRow::Empty(_) if ch.threads_apart() => div()
            .py(px(56.))
            .px(px(24.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.))
            .child(svg().path("ui/comment.svg").size(px(36.)).text_color(white_a(0.25)))
            .child(div().text_center().text_size(px(14.5)).text_color(white_a(0.5)).child(t::thread_list_empty()))
            .into_any_element(),
        FeedRow::Empty(filtered) => div()
            .py(px(56.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.))
            .child(svg().path("ui/forum.svg").size(px(36.)).text_color(white_a(0.25)))
            .child(
                div()
                    .text_size(px(14.5))
                    .text_color(white_a(0.5))
                    .child(if *filtered { t::forum_empty_filtered() } else { t::forum_empty() }),
            )
            .into_any_element(),
        FeedRow::Loading => div()
            .py(px(if posts.is_empty() { 56. } else { 20. }))
            .flex()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .child(div().size(px(16.)).child(crate::attachments::spinner(16., 2., 0.9, 0.3, white_a(0.1), white_a(0.55))))
            .child(div().text_size(px(14.)).text_color(white_a(0.5)).child(t::forum_loading()))
            .into_any_element(),
        FeedRow::Post(i) => match posts.get(*i) {
            // A thread's card is headed by its message's words, so they aren't repeated below.
            Some(p) => post_row(store, p, ch, bodies.get(&p.id).filter(|_| ch.is_forum()).map(|b| &b.excerpt), &pictures(p), polls(p), open == Some(p.id.as_str()), newest, slim, on),
            None => div().into_any_element(),
        },
        FeedRow::Cards(line, cols) => div()
            .px(px(if slim { 12. } else { FEED_PAD }))
            .pb(px(FEED_PAD))
            .flex()
            .gap(px(FEED_PAD))
            .children(line.iter().filter_map(|&i| posts.get(i)).map(|p| {
                gallery_card(store, p, ch, bodies.get(&p.id), pictures(p).first(), open == Some(p.id.as_str()), newest, on)
            }))
            .children((line.len()..*cols).map(|_| div().flex_1().min_w_0()))
            .into_any_element(),
    }
}

/// A picture in a row's strip: drawn, or its blur while it can't be.
#[derive(Clone)]
pub enum Picture {
    Ready(std::sync::Arc<gpui::RenderImage>),
    /// Its blur: veiled (a spoiler, held back) or still on its way.
    Blur(std::sync::Arc<gpui::RenderImage>, bool),
    Hidden,
}

fn picture(pic: &Picture, tile: gpui::Div) -> gpui::Div {
    match pic {
        Picture::Ready(i) => tile.child(crate::pic::img(gpui::ImageSource::Render(i.clone())).size_full().object_fit(gpui::ObjectFit::Cover)),
        Picture::Blur(i, veiled) => tile
            .relative()
            .child(crate::pic::img(gpui::ImageSource::Render(i.clone())).size_full().object_fit(gpui::ObjectFit::Fill))
            .when(*veiled, |d| {
                d.child(crate::kit::lit(div().absolute().inset_0().flex().items_center().justify_center().child(svg().path("icons/eye-off.svg").size(px(18.)).text_color(white_a(0.7)))))
            }),
        Picture::Hidden => tile.flex().items_center().justify_center().child(svg().path("icons/image.svg").size(px(20.)).text_color(white_a(0.3))),
    }
}

/// The card's frame, shared by the list and the gallery: flush with the feed, lit on hover.
fn card(p: &ForumPost, open: bool, on: &OnAct) -> gpui::Stateful<gpui::Div> {
    let id = p.id.clone();
    let menu_id = p.id.clone();
    div()
        .id(SharedString::from(format!("forum-post-{}", p.id)))
        .rounded(px(12.))
        .border_1()
        .cursor_pointer()
        .when(open, |d| d.bg(white_a(0.05)).border_color(white_a(0.14)))
        .when(!open, |d| d.border_color(white_a(0.08)).hover(|d| d.bg(white_a(0.025)).border_color(white_a(0.13))))
        .on_click(click(on, move || Act::Open(id.clone())))
        .on_mouse_down(gpui::MouseButton::Right, {
            let on = on.clone();
            move |e, w, cx| {
                cx.stop_propagation();
                on(Act::Menu(menu_id.clone(), e.position), w, cx)
            }
        })
}

fn new_badge() -> impl IntoElement {
    div()
        .id("forum-unread")
        .tip(t::forum_unread())
        .flex_shrink_0()
        .h(px(18.))
        .px(px(6.))
        .flex()
        .items_center()
        .rounded(px(5.))
        .bg(white_a(0.14))
        .text_size(px(10.5))
        .font_weight(FontWeight::BOLD)
        .text_color(c(0xffffff))
        .child(crate::kit::spaced(t::forum_new_badge().to_uppercase(), 0.6))
}

fn title_line(p: &ForumPost, size: f32, line: f32, wrap: bool) -> gpui::Div {
    let title = div()
        .min_w_0()
        .text_size(px(size))
        .line_height(px(line))
        .font_weight(if p.unread { FontWeight::BOLD } else { FontWeight::SEMIBOLD })
        .text_color(if p.unread { c(0xffffff) } else { white_a(0.88) })
        .when(!wrap, |d| d.truncate())
        .when(wrap, |d| d.line_clamp(2))
        .child(SharedString::from(p.title.clone()));
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .when(p.locked, |d| d.child(div().id("forum-locked").flex_shrink_0().tip(t::forum_locked()).child(svg().path("icons/locked.svg").size(px(size * 0.8)).text_color(white_a(0.45)))))
        .child(title)
        .when(p.unread, |d| d.child(new_badge()))
}

/// "Name: first line", the author's name in their role colour.
fn byline(store: &Store, p: &ForumPost, ch: &Channel, excerpt: Option<&SharedString>) -> gpui::Div {
    let author = p.npub.clone().unwrap_or_default();
    let name = store.chat_name(&author, &ch.channel_id);
    let colour = crate::community::author_colour(store, &ch.channel_id, &author).map_or(white_a(0.78), |c_| c(c_).into());
    let excerpt = excerpt.filter(|e| !e.is_empty());
    div()
        .flex()
        .min_w_0()
        .text_size(px(14.))
        .line_height(px(20.))
        .child(div().flex_shrink_0().font_weight(FontWeight::SEMIBOLD).text_color(colour).child(if excerpt.is_some() { format!("{name}:") } else { name.to_string() }))
        .children(excerpt.map(|e| div().ml(px(5.)).min_w_0().truncate().text_color(white_a(0.6)).child(e.clone())))
}

/// Comments, then when the post went up or, sorted by activity, when it last saw some.
fn footer(store: &Store, p: &ForumPost, ch: &Channel, newest: bool, participants: bool) -> gpui::Div {
    let now = store.now_ms();
    let when = if newest || p.last_at <= p.at + 60_000 { crate::data::time_ago(now, p.at) } else { t::forum_active_ago(crate::data::time_ago(now, p.last_at)).to_string() };
    if let Some(failed) = unsent(store, &ch.channel_id, p) {
        let row = div().flex().items_center().gap(px(7.)).min_w_0().text_size(px(13.)).line_height(px(18.));
        return if failed {
            row.text_color(c(DANGER)).child(svg().path("icons/shield-alert.svg").size(px(14.)).text_color(c(DANGER))).child(t::forum_not_sent())
        } else {
            row.text_color(white_a(0.55)).child(div().size(px(13.)).child(crate::attachments::spinner(13., 1.6, 0.9, 0.3, white_a(0.1), white_a(0.6)))).child(t::forum_sending())
        };
    }
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .text_size(px(13.))
        .line_height(px(18.))
        .text_color(white_a(0.5))
        .child(
            div()
                .id("forum-comment-count")
                .tip(t::forum_comments(p.comments as i64))
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(5.))
                .child(svg().path("ui/comment.svg").size(px(14.)).text_color(white_a(0.55)))
                .child(div().font_weight(FontWeight::MEDIUM).text_color(white_a(0.7)).child(crate::lang::num(p.comments as u64))),
        )
        .child(div().text_color(white_a(0.25)).child("•"))
        .child(div().min_w_0().truncate().child(when))
        .when(participants && !p.participants.is_empty(), |d| {
            d.child(div().ml(px(2.)).flex().flex_shrink_0().children(p.participants.iter().enumerate().map(|(k, n)| {
                div().when(k > 0, |d| d.ml(px(-5.))).rounded_full().border_2().border_color(c(MESSAGES_BG)).child(crate::ui::avatar(store, n, 18.))
            })))
        })
}

fn post_row(store: &Store, p: &ForumPost, ch: &Channel, excerpt: Option<&SharedString>, pictures: &[Picture], poll: Option<AnyElement>, open: bool, newest: bool, slim: bool, on: &OnAct) -> AnyElement {
    let tags = (!p.tags.is_empty()).then(|| div().mb(px(10.)).flex().flex_wrap().gap(px(6.)).children(p.tags.iter().map(|t| tag_chip(&ch.forum, t, false, true))));
    let thumb_side = if slim { 64. } else { 84. };
    let thumb = pictures.first().map(|pic| {
        let more = pictures.len().saturating_sub(1);
        picture(pic, div().size(px(thumb_side)).flex_shrink_0().rounded(px(9.)).overflow_hidden().bg(c(0x141414)))
            .relative()
            .when(more > 0, |d| {
                d.child(
                    crate::kit::lit(div()
                        .absolute()
                        .right(px(5.))
                        .bottom(px(5.))
                        .px(px(5.))
                        .h(px(18.))
                        .flex()
                        .items_center()
                        .rounded(px(5.))
                        .bg(ca(0, 0, 0, 0.7))
                        .text_size(px(11.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c(0xffffff))
                        .child(format!("+{more}"))),
                )
            })
    });
    card(p, open, on)
        .mx(px(if slim { 12. } else { FEED_PAD }))
        .mb(px(12.))
        .px(px(if slim { 14. } else { 18. }))
        .py(px(16.))
        .flex()
        .gap(px(16.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .children(tags)
                .child(title_line(p, if slim { 16. } else { 17.5 }, if slim { 22. } else { 24. }, false))
                .child(div().mt(px(6.)).child(byline(store, p, ch, excerpt)))
                .children(poll.map(|e| div().mt(px(4.)).child(e)))
                .child(div().mt(px(12.)).child(footer(store, p, ch, newest, !slim))),
        )
        .children(thumb)
        .into_any_element()
}

/// A poll's answers on a gallery card, where there's no room to vote.
fn poll_cover(poll: &vector_core::polls::Poll) -> gpui::Div {
    const SHOWN: usize = 3;
    let more = poll.options.len().saturating_sub(SHOWN);
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .children(poll.options.iter().take(SHOWN).map(|o| {
            div().h(px(30.)).px(px(10.)).flex().items_center().rounded(px(7.)).bg(white_a(0.05)).child(div().min_w_0().truncate().text_size(px(13.5)).text_color(white_a(0.8)).child(o.label.clone()))
        }))
        .child(
            div()
                .mt(px(2.))
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(12.5))
                .text_color(white_a(0.5))
                .child(svg().path("ui/poll.svg").size(px(12.)).text_color(white_a(0.5)))
                .child(t::poll_votes(poll.ballots().len() as i64))
                .when(more > 0, |d| d.child(div().ml_auto().child(format!("+{}", crate::lang::num(more as u64))))),
        )
}

/// The gallery's height for a card's picture, or its words when it has none.
pub const COVER_H: f32 = 168.;

fn gallery_card(store: &Store, p: &ForumPost, ch: &Channel, body: Option<&Body>, cover: Option<&Picture>, open: bool, newest: bool, on: &OnAct) -> AnyElement {
    let cover = match cover {
        Some(pic) => picture(pic, div().w_full().h(px(COVER_H)).overflow_hidden().bg(c(0x141414))).into_any_element(),
        None => div()
            .w_full()
            .h(px(COVER_H))
            .px(px(16.))
            .py(px(14.))
            .bg(white_a(0.03))
            .overflow_hidden()
            .text_size(px(14.5))
            .line_height(px(21.))
            .text_color(white_a(0.55))
            .map(|d| match body.and_then(|b| b.poll.as_deref()) {
                Some(poll) => d.child(poll_cover(poll)),
                None => d.child(div().line_clamp(7).child(body.map(|b| b.excerpt.clone()).unwrap_or_default())),
            })
            .into_any_element(),
    };
    let tags = (!p.tags.is_empty()).then(|| div().mb(px(8.)).flex().gap(px(5.)).overflow_hidden().children(p.tags.iter().map(|t| tag_chip(&ch.forum, t, false, true))));
    let author = p.npub.clone().unwrap_or_default();
    let name = store.chat_name(&author, &ch.channel_id);
    let colour = crate::community::author_colour(store, &ch.channel_id, &author).map_or(white_a(0.72), |c_| c(c_).into());
    card(p, open, on)
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .child(div().rounded_t(px(11.)).overflow_hidden().child(cover))
        .child(
            div()
                .flex_1()
                .px(px(14.))
                .pt(px(12.))
                .pb(px(14.))
                .flex()
                .flex_col()
                .children(tags)
                .child(title_line(p, 15.5, 22., true))
                .child(div().flex_1().min_h(px(6.)))
                .child(div().mt(px(4.)).min_w_0().truncate().text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(colour).child(name))
                .child(div().mt(px(8.)).child(footer(store, p, ch, newest, false))),
        )
        .into_any_element()
}

/// Under the channel's header on a post's page: the way back, its title, tags and lock.
pub fn post_bar(store: &Store, ch: &Channel, post: Option<&ForumPost>, title: &str, tags: &[String], slim: bool, on: &OnAct) -> AnyElement {
    let locked = post.is_some_and(|p| p.locked);
    let edited = post.is_some_and(|p| p.edited);
    let back = div()
        .id("forum-back")
        .aria_label(t::forum_back())
        .tip(t::forum_back())
        .size(px(32.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.08)))
        .on_click(click(on, || Act::Back))
        .child(svg().path("icons/chevron-left.svg").size(px(18.)).text_color(white_a(0.8)));
    let status = locked.then(|| {
        let who = post.and_then(|p| p.locked_by.as_deref()).map(|n| store.chat_name(n, &ch.channel_id));
        div()
            .flex()
            .items_center()
            .gap(px(5.))
            .text_size(px(12.5))
            .text_color(white_a(0.5))
            .child(svg().path("icons/locked.svg").size(px(12.)).text_color(white_a(0.5)))
            .child(match who {
                Some(name) => t::forum_locked_by(name),
                None => t::forum_auto_locked(),
            })
    });
    div()
        .flex_shrink_0()
        .px(px(if slim { 10. } else { 14. }))
        .py(px(10.))
        .flex()
        .items_start()
        .gap(px(8.))
        .border_b_1()
        .border_color(white_a(0.06))
        .child(back)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pt(px(4.))
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(8.))
                        .child(
                            div()
                                .min_w_0()
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(18.))
                                .line_height(px(23.))
                                .text_color(c(0xffffff))
                                .child(SharedString::from(title.to_string())),
                        )
                        .when(edited, |d| d.child(div().flex_shrink_0().text_size(px(11.5)).text_color(white_a(0.35)).child(t::forum_edited()))),
                )
                .when(!tags.is_empty() || status.is_some(), |d| {
                    d.child(div().flex().flex_wrap().items_center().gap(px(6.)).children(tags.iter().map(|t| tag_chip(&ch.forum, t, false, true))).children(status))
                }),
        )
        .into_any_element()
}

fn tag_picker(meta: &ForumMeta, picked: &[String], manager: bool, prefix: &'static str, on: &OnAct, act: fn(String) -> Act) -> gpui::Div {
    let full = picked.len() >= MAX_POST_TAGS;
    div().flex().flex_wrap().gap(px(6.)).children(meta.tags.iter().map(|tag| {
        let lit = picked.contains(&tag.id);
        let usable = (manager || !tag.moderated) && (lit || !full);
        let id = tag.id.clone();
        tag_chip(meta, &tag.id, lit, false)
            .id(SharedString::from(format!("{prefix}-{}", tag.id)))
            .when(tag.moderated, |d| d.tip(t::forum_moderated_tag()))
            .when(!usable, |d| d.opacity(0.4))
            .when(usable, |d| d.cursor_pointer().on_click(click(on, move || act(id.clone()))))
    }))
}

fn label(text: SharedString) -> gpui::Div {
    crate::kit::spaced(text.to_uppercase(), 1.1).mb(px(8.)).font_weight(FontWeight::BOLD).text_size(px(11.)).line_height(px(16.)).text_color(white_a(0.5))
}

fn title_field(input: &Entity<TextInput>, left: i64) -> gpui::Div {
    div()
        .h(px(44.))
        .rounded(px(10.))
        .border_1()
        .border_color(if left < 0 { c(crate::timeline::DANGER) } else { c(0x2a2a2a) })
        .bg(c(0x111111))
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(13.))
        .child(div().flex_1().min_w_0().child(input.clone()))
        .when(left < 64, |d| {
            d.child(
                div()
                    .flex_shrink_0()
                    .text_size(px(12.))
                    .text_color(if left < 0 { c(crate::timeline::DANGER) } else { white_a(0.4) })
                    .child(t::forum_title_left(left)),
            )
        })
}

pub fn title_left(input: &Entity<TextInput>, cx: &App) -> i64 {
    MAX_TITLE_BYTES as i64 - vector_core::community::forum::title_bytes(input.read(cx).text()) as i64
}

/// The New Post pane, over the composer that takes the post's body.
pub fn compose_view(m: &Compose, ch: &Channel, slim: bool, on: &OnAct, cx: &App) -> AnyElement {
    let left = title_left(&m.title, cx);
    let manager = ch.manage_threads;
    let close = div()
        .id("forum-compose-close")
        .tip(t::dialog_cancel())
        .size(px(32.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.08)))
        .on_click(click(on, || Act::CloseCompose))
        .child(svg().path("icons/x.svg").size(px(14.)).text_color(white_a(0.7)));
    let tags = (!ch.forum.tags.is_empty()).then(|| {
        let note = if ch.forum.require_tag { t::forum_tags_required() } else { t::forum_tags_max(MAX_POST_TAGS as i64) };
        div()
            .mt(px(20.))
            .child(label(t::forum_tags()))
            .child(tag_picker(&ch.forum, &m.tags, manager, "forum-compose-tag", on, Act::ComposeTag))
            .child(div().mt(px(8.)).text_size(px(12.5)).text_color(white_a(0.4)).child(note))
    });
    let poll = match &m.poll {
        None => div()
            .id("forum-add-poll")
            .h(px(36.))
            .px(px(13.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(10.))
            .border_1()
            .border_dashed()
            .border_color(c(0x333333))
            .cursor_pointer()
            .text_size(px(13.5))
            .font_weight(FontWeight::MEDIUM)
            .text_color(white_a(0.6))
            .hover(|d| d.text_color(c(0xffffff)).border_color(c(0x4a4a4a)))
            .on_click(click(on, || Act::ComposePoll))
            .child(svg().path("ui/poll.svg").size(px(14.)).text_color(white_a(0.6)))
            .child(t::poll_add_to_post()),
        Some(p) => div()
            .id("forum-poll-draft")
            .w_full()
            .max_w(px(420.))
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .rounded(px(12.))
            .border_1()
            .border_color(white_a(0.08))
            .bg(white_a(0.03))
            .cursor_pointer()
            .hover(|d| d.border_color(white_a(0.16)))
            .tip(t::poll_change())
            .on_click(click(on, || Act::ComposePoll))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(12.))
                    .text_color(white_a(0.5))
                    .child(svg().path("ui/poll.svg").size(px(12.)).text_color(white_a(0.5)))
                    .child(if p.multi { t::poll_label_multiple() } else { t::poll_label() })
                    .child(div().ml_auto().child(if p.days == 0 { t::poll_no_end() } else { t::poll_days(p.days as i64) }))
                    .child(
                        div()
                            .id("forum-poll-drop")
                            .tip(t::poll_remove())
                            .size(px(24.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(6.))
                            .hover(|d| d.bg(white_a(0.08)))
                            .on_click({
                                let on = on.clone();
                                move |_, w, cx| {
                                    cx.stop_propagation();
                                    on(Act::DropPoll, w, cx)
                                }
                            })
                            .child(svg().path("icons/x.svg").size(px(11.)).text_color(white_a(0.7))),
                    ),
            )
            .children(p.labels.iter().map(|l| {
                div().h(px(34.)).px(px(10.)).flex().items_center().rounded(px(8.)).bg(white_a(0.06)).child(div().min_w_0().truncate().text_size(px(14.)).text_color(c(TEXT)).child(l.clone()))
            })),
    };
    div()
        .id("forum-compose")
        .size_full()
        .overflow_y_scroll()
        .child(
            div()
                .w_full()
                .max_w(px(720.))
                .mx_auto()
                .px(px(if slim { 14. } else { 24. }))
                .pt(px(18.))
                .pb(px(24.))
                .child(
                    div()
                        .mb(px(18.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(svg().path("ui/forum.svg").size(px(18.)).text_color(white_a(0.7)))
                        .child(div().flex_1().font_weight(FontWeight::BOLD).text_size(px(19.)).text_color(c(0xffffff)).child(t::forum_compose_title()))
                        .child(close),
                )
                .child(label(t::forum_title_placeholder()))
                .child(title_field(&m.title, left))
                .children(tags)
                .child(div().mt(px(20.)).flex().child(poll))
                .children(m.error.clone().map(|e| {
                    div().mt(px(14.)).text_size(px(13.)).text_color(c(crate::timeline::DANGER)).child(crate::coretext::say(&e).into_owned())
                }))
                .child(
                    div()
                        .mt(px(22.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .text_size(px(13.))
                        .text_color(white_a(0.45))
                        .child(svg().path("icons/edit.svg").size(px(13.)).text_color(white_a(0.45)))
                        .child(t::forum_compose_hint()),
                ),
        )
        .into_any_element()
}

/// The dialog that retitles and retags a post.
pub fn edit_view(m: &EditPost, ch: &Channel, on: &OnAct, cx: &App) -> AnyElement {
    let left = title_left(&m.title, cx);
    let title = m.title.read(cx).text().trim().to_string();
    let changed = title != m.saved.0 || m.tags != m.saved.1;
    let valid = changed && !m.busy && left >= 0 && !title.is_empty() && !(ch.forum.require_tag && !ch.forum.tags.is_empty() && m.tags.is_empty());
    let card = div()
        .id("forum-edit-card")
        .w_full()
        .max_w(px(460.))
        .flex()
        .flex_col()
        .pt(px(18.))
        .pb(px(16.))
        .px(px(20.))
        .rounded(px(18.))
        .border_1()
        .border_color(c(0x2c2e2f))
        .bg(c(0x101010))
        .occlude()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(div().mb(px(16.)).font_weight(FontWeight::BOLD).text_size(px(19.)).text_color(c(0xffffff)).child(t::forum_edit_heading()))
        .child(label(t::forum_title_placeholder()))
        .when(!m.poll, |d| d.child(title_field(&m.title, left)))
        .when(m.poll, |d| {
            d.child(div().text_size(px(15.)).line_height(px(20.)).text_color(c(TEXT)).child(m.saved.0.clone()))
                .child(div().mt(px(6.)).text_size(px(12.5)).text_color(white_a(0.4)).child(t::poll_title_fixed()))
        })
        .when(!ch.forum.tags.is_empty(), |d| {
            d.child(div().mt(px(18.)).child(label(t::forum_tags())).child(tag_picker(&ch.forum, &m.tags, ch.manage_threads, "forum-edit-tag", on, Act::EditTag)))
        })
        .children(m.error.clone().map(|e| div().mt(px(12.)).text_size(px(12.5)).text_color(c(crate::timeline::DANGER)).child(crate::coretext::say(&e).into_owned())))
        .child(
            div()
                .mt(px(20.))
                .flex()
                .justify_end()
                .gap(px(8.))
                .child(
                    div()
                        .id("forum-edit-cancel")
                        .h(px(34.))
                        .px(px(14.))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .text_size(px(14.))
                        .text_color(c(0xcfcfcf))
                        .hover(|d| d.text_color(c(0xffffff)).underline())
                        .on_click(click(on, || Act::EditClose))
                        .child(t::dialog_cancel()),
                )
                .child(
                    div()
                        .id("forum-edit-save")
                        .h(px(34.))
                        .px(px(14.))
                        .rounded(px(8.))
                        .flex()
                        .items_center()
                        .bg(c(PRIMARY))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(14.))
                        .text_color(c(0x000000))
                        .when(!valid, |d| d.opacity(0.45))
                        .when(valid, |d| d.cursor_pointer().on_click(click(on, || Act::EditSave)))
                        .child(if m.busy { t::forum_saving() } else { t::dialog_save() }),
                ),
        );
    let close = on.clone();
    gpui::deferred(
        div()
            .id("forum-edit-overlay")
            .absolute()
            .inset_0()
            .bg(ca(0, 0, 0, 0.72))
            .flex()
            .items_center()
            .justify_center()
            .p(px(16.))
            .occlude()
            .on_click(move |_, w, cx| close(Act::EditClose, w, cx))
            .child(crate::kit::pop("forum-edit-pop", card, 160)),
    )
    .with_priority(13)
    .into_any_element()
}

/// Why this account can't comment on `post`, when it can't.
pub fn comment_lock(store: &Store, ch: &Channel, post: Option<&ForumPost>) -> Option<SharedString> {
    if !ch.can_comment && !ch.manage_threads {
        return Some(t::forum_comment_denied());
    }
    let p = post.filter(|p| p.locked && !ch.manage_threads)?;
    Some(match p.locked_by.as_deref() {
        Some(n) => t::forum_locked_by(store.chat_name(n, &ch.channel_id)),
        None => t::forum_auto_locked(),
    })
}

/// Under a message with replies: who replied, how many and when last.
pub fn thread_chip(store: &Store, p: &ForumPost, on: Rc<dyn Fn(&mut Window, &mut App)>) -> AnyElement {
    let new = p.unread && p.joined;
    div()
        .flex()
        .mt(px(6.))
        .child(
            div()
                .id(SharedString::from(format!("thread-open-{}", p.id)))
                .h(px(30.))
                .pl(px(6.))
                .pr(px(10.))
                .flex()
                .items_center()
                .gap(px(8.))
                .rounded(px(8.))
                .border_1()
                .border_color(c(0x262626))
                .bg(c(0x111111))
                .cursor_pointer()
                .text_size(px(13.))
                .hover(|d| d.bg(c(0x181818)).border_color(c(0x3a3a3a)))
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    on(w, cx)
                })
                .child(div().flex().children(p.participants.iter().enumerate().map(|(k, n)| {
                    div().when(k > 0, |d| d.ml(px(-6.))).rounded_full().border_2().border_color(c(0x111111)).child(crate::ui::avatar(store, n, 18.))
                })))
                .child(div().font_weight(if new { FontWeight::BOLD } else { FontWeight::SEMIBOLD }).text_color(white_a(if new { 1. } else { 0.85 })).child(t::forum_replies(p.comments as i64)))
                .child(div().text_color(white_a(0.4)).child(crate::data::time_ago_live(store.now_ms(), p.last_at)))
                .when(new, |d| d.child(div().size(px(7.)).rounded_full().bg(c(ACCENT)))),
        )
        .into_any_element()
}

/// The bar over an open thread, or over a channel's thread list: back, what this is, and where.
pub fn thread_bar(title: SharedString, channel: &str, slim: bool, on: &OnAct) -> AnyElement {
    let back = div()
        .id("thread-back")
        .aria_label(t::thread_back())
        .tip(t::thread_back())
        .size(px(32.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(8.))
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.08)))
        .on_click(click(on, || Act::Back))
        .child(svg().path("icons/chevron-left.svg").size(px(18.)).text_color(white_a(0.8)));
    div()
        .flex_shrink_0()
        .px(px(if slim { 10. } else { 14. }))
        .py(px(8.))
        .flex()
        .items_center()
        .gap(px(8.))
        .border_b_1()
        .border_color(white_a(0.06))
        .child(back)
        .child(div().flex_shrink_0().font_weight(FontWeight::BOLD).text_size(px(15.)).text_color(c(0xffffff)).child(title))
        .child(div().min_w_0().truncate().text_size(px(12.5)).text_color(white_a(0.45)).child(t::thread_in_channel(channel)))
        .into_any_element()
}

/// "N comments" under a titled post in a chat timeline.
pub fn comments_button(id: &str, count: u32, on: Rc<dyn Fn(&mut Window, &mut App)>) -> AnyElement {
    div()
        .flex()
        .mt(px(6.))
        .child(
            div()
                .id(SharedString::from(format!("forum-open-{id}")))
                .h(px(28.))
                .px(px(10.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(8.))
                .border_1()
                .border_color(c(0x262626))
                .bg(c(0x111111))
                .cursor_pointer()
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(white_a(0.75))
                .hover(|d| d.bg(c(0x181818)).text_color(c(0xffffff)))
                .on_click(move |_, w, cx| {
                    cx.stop_propagation();
                    on(w, cx)
                })
                .child(svg().path("ui/comment.svg").size(px(14.)).text_color(white_a(0.6)))
                .child(t::forum_open_comments(count as i64)),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(id: &str, at: u64, thread: Option<&str>, parent: &str) -> Message {
        Message { id: id.into(), at, thread: thread.map(str::to_string), replied_to: parent.into(), ..Default::default() }
    }

    #[test]
    fn a_page_resumes_at_the_first_new_comment_or_the_newest_read() {
        let ms = vec![
            msg("p", 1000, None, ""),
            msg("a", 2000, Some("p"), "p"),
            msg("b", 9000, Some("p"), "a"),
            msg("c", 5000, Some("p"), "p"),
        ];
        let new = |id: &str| Some(Resume::New(id.to_string()));
        // A tree takes the first new one as drawn (b sits under a), a thread the earliest.
        assert_eq!(resume_at(&ms, "p", 2, false, None), new("b"));
        assert_eq!(resume_at(&ms, "p", 2, true, None), new("c"));
        assert_eq!(resume_at(&ms, "p", 9, false, None), Some(Resume::Read("b".into())));
        assert_eq!(resume_at(&ms[..1], "p", 9, false, None), None);
        let seen = HashSet::from(["b".to_string()]);
        assert_eq!(resume_at(&ms, "p", 2, false, Some(&seen)), new("c"), "b was on screen already");
        let mut mine = ms.clone();
        mine[3].mine = true;
        assert_eq!(resume_at(&mine, "p", 2, true, None), new("b"), "my own reply is never news");

        let seen = |ids: &[&str]| ids.iter().map(|s| s.to_string()).collect::<HashSet<_>>();
        assert_eq!(seen_through(&ms, "p", 0, &seen(&[])), (1, false), "only the post itself");
        assert_eq!(seen_through(&ms, "p", 0, &seen(&["a"])), (4, false), "up to c, at 5");
        assert_eq!(seen_through(&ms, "p", 0, &seen(&["a", "b"])), (4, false), "b waits for the older c");
        assert_eq!(seen_through(&ms, "p", 0, &seen(&["a", "b", "c"])), (9, true));
        assert_eq!(seen_through(&ms, "p", 6, &seen(&[])), (8, false), "what was read stays read");

        let mut folding = Folding { fresh_after: 2, ..Default::default() };
        let (rows, _) = post_rows(&ms, "p", true, &mut folding, false);
        let line = rows.iter().position(|r| matches!(r, Row::Unread)).unwrap();
        assert!(matches!(rows[line + 1], Row::Message { index: 3, first: true, .. }), "the NEW line sits above the first new reply");
        folding.fresh_after = 0;
        assert!(!post_rows(&ms, "p", true, &mut folding, false).0.iter().any(|r| matches!(r, Row::Unread)));
    }

    #[test]
    fn comments_nest_under_their_parents_oldest_first() {
        let mut post = msg("p", 1, None, "");
        post.title = Some("Hello".into());
        let ms = vec![
            post,
            msg("a", 2, Some("p"), "p"),
            msg("b", 3, Some("p"), "a"),
            msg("x", 4, None, ""),
            msg("c", 5, Some("p"), "p"),
            msg("d", 6, Some("p"), "gone"),
            msg("e", 7, Some("p"), "b"),
        ];
        let got: Vec<(&str, u8)> = tree(&ms, "p").into_iter().map(|(i, d)| (ms[i].id.as_str(), d)).collect();
        assert_eq!(got, vec![("p", 0), ("a", 1), ("b", 2), ("e", 3), ("c", 1), ("d", 1)]);
    }

    fn chain(n: usize) -> Vec<Message> {
        let mut ms = vec![msg("p", 1_000, None, "")];
        for k in 0..n {
            let parent = if k == 0 { "p".to_string() } else { format!("c{}", k - 1) };
            ms.push(msg(&format!("c{k}"), 2_000 + k as u64 * 1_000, Some("p"), &parent));
        }
        ms
    }

    fn shape(rows: &[Entry], ms: &[Message]) -> Vec<String> {
        rows.iter()
            .map(|r| match r {
                Entry::Comment(i) => ms[*i].id.clone(),
                Entry::More(p) => more_key(p),
            })
            .collect()
    }

    #[test]
    fn deep_replies_fold_until_opened_or_jumped_to() {
        let ms = chain(9);
        let metrics = Metrics::new(false);
        let mut folding = Folding::default();
        let (rows, nodes) = layout(&ms, "p", &folding, metrics);
        assert_eq!(shape(&rows, &ms), ["c0", "c1", "c2", "c3", "more:c3"]);
        assert_eq!(nodes["more:c3"].replies, 5);
        folding.opened.insert("c3".into());
        let (rows, _) = layout(&ms, "p", &folding, metrics);
        assert_eq!(shape(&rows, &ms), ["c0", "c1", "c2", "c3", "c4", "c5", "c6", "more:c6"]);
        let mut folding = Folding::default();
        folding.closed.insert("c1".into());
        folding.reveal(&ms, "p", "c8");
        let (rows, _) = layout(&ms, "p", &folding, metrics);
        assert_eq!(rows.len(), 9);
    }

    #[test]
    fn a_lone_deep_reply_is_shown_rather_than_stubbed() {
        let ms = chain(5);
        let (rows, _) = layout(&ms, "p", &Folding::default(), Metrics::new(false));
        assert_eq!(shape(&rows, &ms), ["c0", "c1", "c2", "c3", "c4"]);
    }

    #[test]
    fn a_closed_comment_hides_its_replies_and_says_how_many_are_new() {
        let ms = vec![
            msg("p", 1_000, None, ""),
            msg("a", 2_000, Some("p"), "p"),
            msg("b", 3_000, Some("p"), "a"),
            msg("c", 9_000, Some("p"), "b"),
            msg("d", 4_000, Some("p"), "a"),
            msg("e", 5_000, Some("p"), "p"),
        ];
        let mut folding = Folding { fresh_after: 5, ..Default::default() };
        let (rows, nodes) = layout(&ms, "p", &folding, Metrics::new(false));
        assert_eq!(shape(&rows, &ms), ["a", "b", "c", "d", "e"]);
        assert_eq!(nodes["b"].rails, [("a".to_string(), true)], "a's line runs on to d");
        assert_eq!(nodes["c"].rails, [("a".to_string(), true), ("b".to_string(), false)]);
        assert!(nodes["a"].stem && !nodes["d"].stem);
        folding.closed.insert("a".into());
        let (rows, nodes) = layout(&ms, "p", &folding, Metrics::new(false));
        assert_eq!(shape(&rows, &ms), ["a", "e"]);
        assert_eq!((nodes["a"].replies, nodes["a"].new_below), (3, 1));
    }

    #[test]
    fn pinned_posts_lead_and_filters_keep_only_tagged_posts() {
        let post = |id: &str, at: u64, last: u64, tags: &[&str]| ForumPost {
            id: id.into(),
            at,
            last_at: last,
            tags: tags.iter().map(|t| t.to_string()).collect(),
            ..Default::default()
        };
        let feed = Feed { posts: Rc::new(vec![post("a", 1, 9, &["t1"]), post("b", 5, 5, &[]), post("c", 3, 3, &["t1"])]), ..Default::default() };
        assert_eq!(feed_rows(&feed, false, &[], &[]), vec![FeedRow::Post(0), FeedRow::Post(1), FeedRow::Post(2)]);
        assert_eq!(feed_rows(&feed, true, &[], &[]), vec![FeedRow::Post(1), FeedRow::Post(2), FeedRow::Post(0)]);
        assert_eq!(feed_rows(&feed, false, &["t1".into()], &["c".into()]), vec![FeedRow::Pinned, FeedRow::Post(2), FeedRow::Posts, FeedRow::Post(0)]);
        assert_eq!(feed_rows(&feed, false, &["zz".into()], &[]), vec![FeedRow::Empty(true)]);
    }

    #[test]
    fn a_post_that_landed_shows_once_beside_its_temporary_row() {
        let post = |id: &str, at: u64| ForumPost { id: id.into(), title: "Hello".into(), mine: true, at, ..Default::default() };
        let mut posts = vec![post("ab12", 5000), post("pending-1", 5000), post("pending-2", 9000)];
        with_unsent(&Store::from_fixtures(std::path::Path::new(crate::FIXTURES)).unwrap(), "c", &mut posts, &HashMap::new());
        let ids: Vec<&str> = posts.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["ab12", "pending-2"]);
    }

    #[test]
    fn a_forum_still_walking_says_so_where_its_older_posts_will_land() {
        let walking = Feed { posts: Rc::new(vec![ForumPost { id: "a".into(), ..Default::default() }]), walking: true, ..Default::default() };
        assert_eq!(feed_rows(&walking, true, &[], &[]), vec![FeedRow::Post(0), FeedRow::Loading]);
        let empty = Feed { walking: true, ..Default::default() };
        assert_eq!(feed_rows(&empty, true, &[], &[]), vec![FeedRow::Loading], "not \"no posts yet\" before the walk ends");
        assert_eq!(feed_rows(&empty, true, &["t".into()], &[]), vec![FeedRow::Empty(true)]);
    }

    #[test]
    fn the_gallery_lines_up_each_run_of_posts_and_keeps_the_headers() {
        let rows = vec![FeedRow::Pinned, FeedRow::Post(0), FeedRow::Posts, FeedRow::Post(1), FeedRow::Post(2), FeedRow::Post(3)];
        assert_eq!(
            into_cards(rows, 2),
            vec![FeedRow::Pinned, FeedRow::Cards(vec![0], 2), FeedRow::Posts, FeedRow::Cards(vec![1, 2], 2), FeedRow::Cards(vec![3], 2)]
        );
        assert_eq!(gallery_columns(0.), 2, "before the first layout");
        assert_eq!(gallery_columns(400.), 1);
        assert_eq!(gallery_columns(700.), 2);
        assert_eq!(gallery_columns(5000.), GALLERY_MAX_COLS);
    }
}

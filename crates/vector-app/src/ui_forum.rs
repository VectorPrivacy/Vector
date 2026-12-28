//! Forum Channels on `VectorApp`: the feed follows its channel's events, a post's page is the
//! channel's own timeline narrowed to the post and its comments, and the composer sends a post
//! or a comment while either is open.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnyElement, Context, Focusable as _, SharedString, Window, div, px};

use super::{MenuAct, VectorApp};
use crate::backend;
use crate::backend::community::Thread;
use crate::data::{Channel, Row};
use crate::forum::{Act, Body, Compose, EditPost, Picture};
use crate::kit;
use crate::timeline::Branch;
use crate::t;
use vector_core::community::forum::{MAX_POST_TAGS, PostStateChange};
use vector_core::Message;
use vector_core::db::threads::ForumPost;

/// Where a feed list is drawn and how: the window's and the overlay's differ only here.
pub(super) struct FeedView {
    pub list: gpui::ListState,
    pub rows: Rc<Vec<crate::forum::FeedRow>>,
    pub width: Rc<std::cell::Cell<f32>>,
    pub cols: usize,
    /// The post to show as open.
    pub open: Option<String>,
    pub slim: bool,
}

/// What a Forum's chat pane shows.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Mode {
    Feed,
    Post(String),
    Compose,
}

/// A pick from a post's menu or a Forum channel's.
#[derive(Clone, Debug)]
pub enum Pick {
    Open(String),
    Follow(String, Option<bool>),
    Lock(String, bool),
    Edit(String),
    Delete(String),
    CopyLink(String),
    ChatView(String, bool),
    /// The feed's order: true for newest posts first.
    Sort(bool),
    /// The feed's layout: true for the gallery.
    Layout(bool),
}

impl VectorApp {
    /// The open channel, when it is a Forum.
    pub(super) fn forum_channel(&self) -> Option<Channel> {
        let id = self.open.as_deref()?;
        let store = self.store.borrow();
        store.community_of(id)?.channel(id).filter(|ch| ch.is_forum()).cloned()
    }

    /// The open channel, when threads can hang from its messages.
    pub(super) fn thread_channel(&self) -> Option<Channel> {
        let id = self.open.as_deref()?;
        let store = self.store.borrow();
        store.community_of(id)?.channel(id).filter(|ch| ch.threads_apart()).cloned()
    }

    pub(super) fn threads_apart(&self, chat: &str) -> bool {
        self.store.borrow().community_of(chat).and_then(|c| c.channel(chat)).is_some_and(|ch| ch.threads_apart())
    }

    /// What the composer's draft is kept under: the channel, or the open thread or post.
    fn draft_key(&self) -> Option<SharedString> {
        let chat = self.open.clone()?;
        Some(match &self.forum.post {
            Some(post) => format!("{chat}\u{1f}{post}").into(),
            None => chat,
        })
    }

    /// Puts the draft being left away and brings back the one being opened.
    fn swap_draft(&mut self, leave: impl FnOnce(&mut Self), cx: &mut Context<Self>) {
        self.stash_draft(cx);
        leave(self);
        let Some(key) = self.draft_key() else { return };
        self.restore_draft(&key, cx);
        self.draft_owner = Some(key);
    }

    /// The open channel's thread list.
    pub(super) fn open_threads(&mut self, cx: &mut Context<Self>) {
        let Some(ch) = self.thread_channel() else { return };
        if self.forum.post.is_some() {
            self.forum_back(cx);
        }
        self.forum.listing = true;
        self.load_feed(ch.channel_id, cx);
        self.notify_forum(cx);
        cx.notify();
    }

    /// What the open channel's pane shows, when it is a Forum not viewed as a chat, or a thread
    /// or the thread list is up.
    pub(super) fn forum_mode(&self) -> Option<Mode> {
        let id = self.open.as_deref()?;
        let forum = self.store.borrow().community_of(id).and_then(|c| c.channel(id)).is_some_and(|ch| ch.is_forum());
        if !forum {
            return self.forum.post.clone().map(Mode::Post).or_else(|| (self.forum.listing && self.threads_apart(id)).then_some(Mode::Feed));
        }
        if let Some(post) = &self.forum.post {
            return Some(Mode::Post(post.clone()));
        }
        if self.forum.compose.as_ref().is_some_and(|c| c.channel == id) {
            return Some(Mode::Compose);
        }
        (!self.forum.chat_view.contains(id)).then_some(Mode::Feed)
    }

    /// What a send from the composer is in the open channel: a post, a comment, or neither.
    pub(super) fn thread_target(&self, cx: &gpui::App) -> Option<Thread> {
        match self.forum_mode()? {
            Mode::Post(post) => Some(Thread::Comment { post }),
            Mode::Compose => {
                let c = self.forum.compose.as_ref()?;
                Some(Thread::Post {
                    title: c.title.read(cx).text().trim().to_string(),
                    tags: c.tags.clone(),
                    poll: c.poll.as_ref().and_then(crate::pollcompose::Draft::poll),
                })
            }
            Mode::Feed => None,
        }
    }

    /// Refuses a post the Forum would refuse, saying why on the pane; true when it may go.
    pub(super) fn forum_send_ready(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(Mode::Compose) = self.forum_mode() else { return true };
        let ch = self.forum_channel();
        let Some(c) = self.forum.compose.as_mut() else { return true };
        let left = crate::forum::title_left(&c.title, cx);
        let error = if c.title.read(cx).text().trim().is_empty() {
            Some(t::forum_title_needed().to_string())
        } else if left < 0 {
            Some(t::forum_core_title_long(vector_core::community::forum::MAX_TITLE_BYTES).to_string())
        } else if ch.is_some_and(|ch| ch.forum.require_tag && !ch.forum.tags.is_empty()) && c.tags.is_empty() {
            Some(t::forum_core_pick_tag().to_string())
        } else {
            None
        };
        let ok = error.is_none();
        c.error = error;
        if !ok {
            self.notify_forum(cx);
        }
        ok
    }

    /// After a post went out: the pane closes, and its page opens once the echo lands.
    pub(super) fn forum_sent(&mut self, cx: &mut Context<Self>) {
        if let Some(c) = self.forum.compose.take() {
            self.forum.await_post = Some((c.channel, c.title.read(cx).text().trim().to_string()));
            self.staged_changed(cx);
            self.notify_forum(cx);
        }
    }

    /// The new post being written has a poll, so it can go without words.
    pub(super) fn post_has_poll(&self) -> bool {
        matches!(self.forum_mode(), Some(Mode::Compose)) && self.forum.compose.as_ref().is_some_and(|c| c.poll.is_some())
    }

    /// The window or the overlay over a game has this channel's posts up.
    fn shows_forum(&self, channel: &str) -> bool {
        self.open.as_deref() == Some(channel) || self.overlay_forum.as_deref() == Some(channel)
    }

    pub(super) fn notify_forum(&self, cx: &mut Context<Self>) {
        crate::pane::notify(&self.panes.forum, cx);
        crate::pane::notify(&self.panes.chat, cx);
    }

    /// The open channel changed: a Forum's feed is read, and a post or pane of another closes.
    pub(super) fn forum_opened(&mut self, switching: bool, cx: &mut Context<Self>) {
        if switching {
            self.forum.post = None;
            self.forum.listing = false;
            self.forum.compose = None;
            self.forum.edit = None;
            self.forum.await_post = None;
            self.forum.behind = None;
            Rc::make_mut(&mut self.forum.rows_ctx).tree = None;
        }
        let Some(ch) = self.forum_channel() else {
            self.refresh_post_counts(cx);
            return;
        };
        if self.forum_mode().is_some() {
            backend::notify::set_pinned(false);
        }
        if !self.forum.feeds.get(&ch.channel_id).is_some_and(|f| f.loaded) {
            self.load_feed(ch.channel_id.clone(), cx);
        }
        self.walk_forum(ch.channel_id.clone(), cx);
    }

    /// Reads the Forum's history back to its first post, a page at a time, once per device:
    /// its feed grows as each page lands, and a walk cut short resumes on the next open.
    pub(super) fn walk_forum(&mut self, channel: String, cx: &mut Context<Self>) {
        if !self.live || !self.forum.walks.insert(channel.clone()) {
            return;
        }
        self.set_walking(&channel, true, cx);
        let id = channel.clone();
        let rx = backend::run(backend::forum::walk(id));
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(t::cancelled().to_string()));
            this.update(cx, |this, cx| {
                this.forum.walks.remove(&channel);
                match res {
                    Ok(false) if this.open.as_deref() == Some(channel.as_str()) && this.forum_channel().is_some() || this.overlay_forum.as_deref() == Some(channel.as_str()) => {
                        this.load_feed(channel.clone(), cx);
                        this.walk_forum(channel, cx);
                    }
                    _ => {
                        this.set_walking(&channel, false, cx);
                        this.load_feed(channel, cx);
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    /// A post's file arrived: its feed entry draws it from the copy now held.
    pub(super) fn forum_file_landed(&mut self, msg_id: &str, cx: &mut Context<Self>) {
        let channels: Vec<String> = self.forum.feeds.iter().filter(|(_, f)| f.bodies.contains_key(msg_id)).map(|(c, _)| c.clone()).collect();
        if channels.is_empty() {
            return;
        }
        let rx = backend::run(backend::forum::bodies(vec![msg_id.to_string()]));
        cx.spawn(async move |this, cx| {
            let Ok(bodies) = rx.await else { return };
            this.update(cx, |this, cx| {
                for ch in &channels {
                    if let Some(f) = this.forum.feeds.get_mut(ch) {
                        Rc::make_mut(&mut f.bodies).extend(bodies.iter().cloned());
                    }
                }
                this.notify_forum(cx);
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn set_walking(&mut self, channel: &str, walking: bool, cx: &mut Context<Self>) {
        let feed = self.forum.feeds.entry(channel.to_string()).or_default();
        if feed.walking != walking {
            feed.walking = walking;
            feed.seq += 1;
            if self.shows_forum(channel) {
                self.notify_forum(cx);
            }
        }
    }

    /// Re-reads `channel`'s feed; a read already running runs once more after it.
    pub(super) fn load_feed(&mut self, channel: String, cx: &mut Context<Self>) {
        if !self.live {
            let feed = self.fixture_feed(&channel);
            let bodies = self.store.borrow().chat(&channel).map(|c| {
                c.messages.iter().filter(|m| feed.iter().any(|p| p.id == m.id)).map(|m| (m.id.clone(), Body::of(m))).collect()
            });
            self.feed_landed(channel, Ok((feed, bodies.unwrap_or_default())), cx);
            return;
        }
        if !self.forum.loading.insert(channel.clone()) {
            self.forum.again.insert(channel);
            return;
        }
        let known: Vec<String> = self.forum.feeds.get(&channel).map(|f| f.bodies.iter().filter(|(_, b)| b.poll.is_none()).map(|(id, _)| id.clone()).collect()).unwrap_or_default();
        let id = channel.clone();
        let rx = backend::run(async move {
            let posts = backend::forum::posts(id.clone()).await?;
            let want: Vec<String> = posts.iter().map(|p| p.id.clone()).filter(|p| !known.contains(p)).collect();
            let bodies = backend::forum::bodies(want).await;
            Ok::<_, String>((posts, bodies))
        });
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(t::cancelled().to_string()));
            this.update(cx, |this, cx| {
                this.forum.loading.remove(&channel);
                let again = this.forum.again.remove(&channel);
                this.feed_landed(channel.clone(), res, cx);
                if again {
                    this.load_feed(channel, cx);
                }
            })
            .ok();
        })
        .detach();
    }

    fn feed_landed(&mut self, channel: String, res: Result<(Vec<ForumPost>, Vec<(String, Body)>), String>, cx: &mut Context<Self>) {
        let Ok((mut posts, mut bodies)) = res else { return };
        let feed = self.forum.feeds.entry(channel.clone()).or_default();
        bodies.extend(crate::forum::with_unsent(&self.store.borrow(), &channel, &mut posts, &feed.bodies));
        // A thread hanging from an untitled message is named by that message's words.
        for p in posts.iter_mut().filter(|p| p.title.is_empty()) {
            let body = bodies.iter().find(|(id, _)| *id == p.id).map(|(_, b)| b).or_else(|| feed.bodies.get(&p.id));
            p.title = body.map(crate::forum::Body::heading).unwrap_or_default();
        }
        // A poll's body is read again for its votes: only a changed one redraws the feed.
        bodies.retain(|(id, b)| feed.bodies.get(id).is_none_or(|held| held.poll.is_none() || held.poll != b.poll));
        let changed = !feed.loaded || *feed.posts != posts || !bodies.is_empty();
        if *feed.posts != posts {
            feed.posts = Rc::new(posts);
        }
        if !bodies.is_empty() {
            Rc::make_mut(&mut feed.bodies).extend(bodies);
        }
        feed.loaded = true;
        if changed {
            feed.seq += 1;
        }
        // A post just sent opens once the feed holds it.
        if let Some((ch, title)) = self.forum.await_post.clone().filter(|(ch, _)| *ch == channel) {
            let mine = self.forum.feeds.get(&ch).and_then(|f| f.posts.iter().filter(|p| p.mine && p.title == title).max_by_key(|p| p.at)).map(|p| p.id.clone());
            if let Some(id) = mine {
                self.forum.await_post = None;
                if self.open.as_deref() == Some(ch.as_str()) {
                    self.open_post(id, cx);
                }
            }
        }
        self.refresh_post_counts(cx);
        if changed && self.shows_forum(&channel) {
            if self.open.as_deref() == Some(channel.as_str()) && matches!(self.forum_mode(), Some(Mode::Post(_))) {
                self.refresh_rows(false);
            }
            self.notify_forum(cx);
        }
    }

    /// Fixtures: the feed from the chat's messages, with the demo's locks.
    fn fixture_feed(&self, channel: &str) -> Vec<ForumPost> {
        let store = self.store.borrow();
        let Some(chat) = store.chat(channel) else { return Vec::new() };
        let locks: HashMap<String, String> = store.forum_locks.clone();
        let threads = store.community_of(channel).and_then(|c| c.channel(channel)).is_some_and(|ch| ch.threads_apart());
        let mut posts = crate::forum::fixture_posts(&chat.messages, &store.my_npub, &locks, threads);
        for p in &mut posts {
            p.unread = store.forum_unread.contains(&p.id);
        }
        posts
    }

    /// The comment counts and threads a chat timeline shows, from the open channel's feed.
    fn refresh_post_counts(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.open.clone() else { return };
        let counts: HashMap<String, u32> = self.forum.feeds.get(open.as_ref()).map(|f| f.posts.iter().map(|p| (p.id.clone(), p.comments)).collect()).unwrap_or_default();
        let apart = self.threads_apart(&open);
        let threads: HashMap<String, ForumPost> = match self.forum.feeds.get(open.as_ref()).filter(|_| apart) {
            Some(f) => f.posts.iter().map(|p| (p.id.clone(), p.clone())).collect(),
            None => HashMap::new(),
        };
        if counts != self.forum.rows_ctx.counts || threads != self.forum.rows_ctx.threads {
            let ctx = Rc::make_mut(&mut self.forum.rows_ctx);
            ctx.counts = counts;
            ctx.threads = threads;
            self.refresh_rows(false);
            crate::pane::notify(&self.panes.timeline, cx);
        }
        // A chat timeline with titled posts reads its feed for their counts.
        let titled = self.store.borrow().chat(&open).is_some_and(|c| c.messages.iter().any(|m| m.title.is_some()));
        if (titled || apart) && !self.forum.feeds.contains_key(open.as_ref()) && !self.forum.loading.contains(open.as_ref()) {
            self.forum.feeds.entry(open.to_string()).or_default();
            self.load_feed(open.to_string(), cx);
        }
    }

    /// A message in `chat` arrived or changed: its Forum's feed follows.
    pub(super) fn forum_message(&mut self, chat: &str, cx: &mut Context<Self>) {
        if self.forum.feeds.contains_key(chat) {
            self.load_feed(chat.to_string(), cx);
        }
    }

    /// Read markers of posts or threads moved outside their pages: every feed held is judged again.
    pub(super) fn reload_feeds(&mut self, cx: &mut Context<Self>) {
        let held: Vec<String> = self.forum.feeds.keys().cloned().collect();
        for channel in held {
            self.load_feed(channel, cx);
        }
    }

    /// `forum_post_changed`: a post's title, tags or lock may have moved, or its comments found.
    pub(super) fn forum_post_changed(&mut self, chat: &str, cx: &mut Context<Self>) {
        if self.forum.feeds.contains_key(chat) {
            self.load_feed(chat.to_string(), cx);
        }
        if let (Some(open), Some(Mode::Post(post))) = (self.open.clone().filter(|o| o.as_ref() == chat), self.forum_mode()) {
            self.load_thread(open, post, None, cx);
        }
    }

    /// The post's messages into the chat: new ones added, held ones given the post they answer,
    /// which a copy read before its Forum row existed lacks.
    pub(super) fn merge_thread(&mut self, chat: &str, views: Vec<Message>) -> usize {
        let mut store = self.store.borrow_mut();
        let Some(c) = store.chat_mut(chat) else { return 0 };
        let at: HashMap<String, usize> = c.messages.iter().enumerate().map(|(i, m)| (m.id.clone(), i)).collect();
        let mut changed = 0;
        let mut fresh = Vec::new();
        for v in views {
            match at.get(&v.id) {
                Some(&i) => {
                    let m = &mut c.messages[i];
                    if m.thread != v.thread || m.title != v.title {
                        m.thread = v.thread;
                        m.title = v.title;
                        m.forum_tags = v.forum_tags;
                        changed += 1;
                    }
                }
                None => fresh.push(v),
            }
        }
        if !fresh.is_empty() {
            changed += fresh.len();
            c.messages.extend(fresh);
            c.messages.sort_by_key(|m| m.at);
        }
        changed
    }

    /// The post `id`'s page, where this account left off in it.
    pub(super) fn open_post(&mut self, id: String, cx: &mut Context<Self>) {
        self.enter_post(id, true, cx);
    }

    /// The post `id`'s page, with every comment this device holds read in. A jump goes where it
    /// is told, so only a plain open resumes.
    fn enter_post(&mut self, id: String, resume: bool, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else { return };
        // Not on the relays yet: its page opens once it lands.
        if self.message(&id).is_some_and(|m| m.mine && (m.pending || m.failed)) {
            return;
        }
        if self.forum.feeds.get(chat.as_ref()).and_then(|f| f.posts.iter().find(|p| p.id == id)).is_some_and(|p| crate::forum::unsent(&self.store.borrow(), &chat, p).is_some()) {
            return;
        }
        // Read before the page marks itself read, so what arrived since still shows as new.
        let (fresh_after, read) = self.page_reads(&chat, &id);
        self.forum.folding.fresh_after = fresh_after;
        let height = self.timeline.viewport_bounds().size.height;
        if self.forum_mode().is_none() {
            self.forum.behind = Some((chat.to_string(), self.timeline.clone(), self.row_keys.clone()));
        }
        Rc::make_mut(&mut self.forum.rows_ctx).lit = None;
        let post = id.clone();
        self.swap_draft(|app| app.forum.post = Some(post), cx);
        self.forum.compose = None;
        self.relayout_thread(true, cx);
        self.forum.seen_rows = 0..0;
        self.watch_seen(cx);
        self.notify_forum(cx);
        self.load_thread(chat, id, Some((read, height)).filter(|_| resume && read > 0), cx);
    }

    /// The second a page's new marks start after, and the one it resumes from: 0 when it was
    /// never opened, which reads from the top.
    pub(crate) fn page_reads(&self, chat: &str, post: &str) -> (u64, u64) {
        if !self.live {
            let store = self.store.borrow();
            let at = store.chat(chat).filter(|_| store.forum_unread.contains(post)).and_then(|c| c.messages.iter().find(|m| m.id == post)).map_or(0, |m| m.at / 1000 + 4 * 3600);
            return (at, at);
        }
        // The page's own marker: reading the Channel's feed is not reading the comments.
        let own = vector_core::community::forum::thread_read_through(post);
        if own > 0 {
            return (own, own);
        }
        let joined = self.threads_apart(chat) && self.forum.feeds.get(chat).is_some_and(|f| f.posts.iter().any(|p| p.id == post && p.joined));
        (if joined { 0 } else { vector_core::community::forum::post_read_through(chat, post) }, 0)
    }

    /// Reads the open post and its comments in from the database.
    fn load_thread(&mut self, chat: SharedString, id: String, resume: Option<(u64, gpui::Pixels)>, cx: &mut Context<Self>) {
        if !self.live {
            if let Some((read, height)) = resume {
                self.resume_page(&id, read, height);
            }
            return;
        }
        let (c, p) = (chat.to_string(), id.clone());
        let mut rx = backend::run(backend::forum::thread(c, p));
        // Waited for briefly, so the page's first frame is already where it resumes.
        if resume.is_some()
            && let Some(res) = crate::kit::recv_until(&mut rx, web_time::Instant::now() + super::OPEN_HOLD)
        {
            if let Ok(views) = res {
                self.thread_landed(chat, id, views, resume, cx);
            }
            return;
        }
        cx.spawn(async move |this, cx| {
            let Ok(Ok(views)) = rx.await else { return };
            this.update(cx, |this, cx| this.thread_landed(chat, id, views, resume, cx)).ok();
        })
        .detach();
    }

    fn thread_landed(&mut self, chat: SharedString, id: String, views: Vec<Message>, resume: Option<(u64, gpui::Pixels)>, cx: &mut Context<Self>) {
        if self.open.as_ref() != Some(&chat) || self.forum.post.as_deref() != Some(id.as_str()) {
            return;
        }
        if self.merge_thread(&chat, views) > 0 {
            self.relayout_thread(false, cx);
        }
        self.forum.held.insert(id.clone());
        self.watch_seen(cx);
        // A late answer leaves a page already scrolled where it is.
        let top = self.timeline.logical_scroll_top();
        if let Some((read, height)) = resume.filter(|_| top.item_ix == 0 && top.offset_in_item == px(0.)) {
            self.resume_page(&id, read, height);
        }
        if let Some(target) = self.forum.jump_to.take() {
            self.jump_to_message(target, cx);
        }
        cx.notify();
    }

    fn resume_page(&mut self, post: &str, read: u64, height: gpui::Pixels) {
        let Some(chat) = self.open.clone() else { return };
        let apart = self.threads_apart(&chat);
        let Some(resume) = self.store.borrow().chat(&chat).and_then(|c| crate::forum::resume_at(&c.messages, post, read, apart, self.forum.seen.get(post))) else { return };
        let (crate::forum::Resume::New(id) | crate::forum::Resume::Read(id)) = &resume;
        if !apart && self.row_of(id).is_none() {
            self.unfold_to(id);
        }
        if let Some(ix) = self.row_of(id) {
            crate::forum::scroll_resume(&self.timeline, &resume, ix, height, apart);
        }
    }

    /// Looks at what the open page shows once it has rested a moment. Cheap to call on every draw.
    pub(super) fn watch_seen(&mut self, cx: &mut Context<Self>) {
        if self.forum.watching || self.forum.post.is_none() || !self.window_active {
            return;
        }
        self.forum.watching = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SEEN_REST).await;
            this.update(cx, |this, cx| {
                this.forum.watching = false;
                if this.window_active && matches!(this.forum_mode(), Some(Mode::Post(_))) {
                    if let Some(rows) = this.timeline.visible_range() {
                        // Rows can change under an unmoved range: an unfold, an arrival.
                        this.forum.seen_rows = 0..0;
                        this.note_seen(rows);
                    }
                    this.commit_seen(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Rows of the open page that have been on screen.
    pub(super) fn note_seen(&mut self, rows: std::ops::Range<usize>) {
        if self.forum.seen_rows == rows || !matches!(self.forum_mode(), Some(Mode::Post(_))) {
            return;
        }
        let (Some(chat), Some(post)) = (self.open.clone(), self.forum.post.clone()) else { return };
        let store = self.store.borrow();
        let Some(chat) = store.chat(&chat) else { return };
        let seen = self.forum.seen.entry(post).or_default();
        for row in self.rows.get(rows.start..rows.end.min(self.rows.len())).unwrap_or_default() {
            if let Row::Message { index, .. } = row
                && let Some(m) = chat.messages.get(*index)
                && !seen.contains(&m.id)
            {
                seen.insert(m.id.clone());
            }
        }
        self.forum.seen_rows = rows;
    }

    fn commit_seen(&mut self, cx: &mut Context<Self>) {
        if let (Some(chat), Some(post)) = (self.open.clone(), self.forum.post.clone()) {
            self.commit_page(&chat, &post, cx);
        }
    }

    /// Marks `post` read as far as it has been seen.
    pub(crate) fn commit_page(&mut self, chat: &str, post: &str, cx: &mut Context<Self>) {
        // Before the database answers, a reply not yet held would be passed over.
        if self.live && !self.forum.held.contains(post) {
            return;
        }
        let Some(seen) = self.forum.seen.get(post).filter(|s| !s.is_empty()) else { return };
        let floor = self.page_reads(chat, post).0;
        let Some((through, all)) = self.store.borrow().chat(chat).map(|c| crate::forum::seen_through(&c.messages, post, floor, seen)) else { return };
        let marked = if self.live { vector_core::community::forum::thread_read_through(post) } else { 0 };
        let dotted = self.forum.feeds.get(chat).is_some_and(|f| f.posts.iter().any(|p| p.id == post && p.unread)) || self.store.borrow().unread_threads.get(chat).is_some_and(|t| t.contains(post));
        if through > marked || (all && dotted) {
            self.read_post(chat, post, through * 1000, all, cx);
        }
    }

    /// The post read up to `at`; `all` when nothing in it is left, which clears its marks.
    pub(super) fn read_post(&mut self, chat: &str, post: &str, at: u64, all: bool, cx: &mut Context<Self>) {
        let unread = self.forum.feeds.get_mut(chat).filter(|_| all).and_then(|f| {
            let k = f.posts.iter().position(|p| p.id == post && p.unread)?;
            Rc::make_mut(&mut f.posts)[k].unread = false;
            f.seq += 1;
            Some(())
        });
        if self.live {
            let _ = backend::run(backend::forum::mark_read(chat.to_string(), post.to_string(), at));
        } else if unread.is_some() {
            self.store.borrow_mut().forum_unread.remove(post);
        }
        // Read on screen already: the marks don't wait for the recount.
        let mut threads = self.store.borrow().unread_threads.clone();
        if all && threads.get_mut(chat).is_some_and(|t| t.remove(post)) {
            threads.retain(|_, t| !t.is_empty());
            self.set_unread_threads(threads, cx);
        }
        if unread.is_some() {
            // The timeline's chips hold their own copy of the feed.
            self.refresh_post_counts(cx);
            self.notify_side(cx);
        }
    }

    /// A reply or edit begun elsewhere doesn't carry into the New Post pane.
    fn mode_reset_for_thread(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.mode, super::Mode::Normal) {
            let editing = matches!(self.mode, super::Mode::Edit { .. });
            self.mode = super::Mode::Normal;
            if editing {
                self.unhold_edit(cx);
            }
        }
    }

    /// The timeline's rows for the open post: rebuilt, from its top when `top`.
    fn relayout_thread(&mut self, top: bool, cx: &mut Context<Self>) {
        let count = self.rebuild_rows();
        if top {
            self.timeline = super::timeline_state(count, cx.entity().downgrade());
            self.timeline.pause_following_tail();
            self.timeline.scroll_to(gpui::ListOffset { item_ix: 0, offset_in_item: px(0.) });
        } else {
            self.relayout_keeping_top();
        }
    }

    /// The open post's rows: it, a divider, then its comments as a tree.
    pub(super) fn thread_rows(&mut self) -> Option<Vec<Row>> {
        let post = match self.forum_mode()? {
            Mode::Post(p) => p,
            _ => return None,
        };
        let store = self.store.borrow();
        let chat = store.chat(self.open.as_deref()?)?;
        let apart = store.community_of(&chat.id).and_then(|c| c.channel(&chat.id)).is_some_and(|ch| ch.threads_apart());
        let (rows, tree) = crate::forum::post_rows(&chat.messages, &post, apart, &mut self.forum.folding, self.is_slim);
        drop(store);
        let ctx = Rc::make_mut(&mut self.forum.rows_ctx);
        ctx.tree = tree;
        if apart {
            ctx.root = Some(post);
        }
        Some(rows)
    }

    /// A fold, unfold or hover on the open post's comment tree.
    pub(super) fn on_branch(&mut self, id: String, branch: Branch, cx: &mut Context<Self>) {
        match &branch {
            Branch::Lit(on, row) => {
                // A line spans rows, and the one entered reports before the one left.
                if *on {
                    self.forum.lit_row = row.clone();
                } else if self.forum.lit_row != *row || self.forum.rows_ctx.lit.as_ref() != Some(&id) {
                    return;
                }
                let lit = on.then(|| id.clone());
                Rc::make_mut(&mut self.forum.rows_ctx).lit = lit;
                crate::pane::notify(&self.panes.timeline, cx);
                return;
            }
            Branch::Close => {
                self.forum.folding.closed.insert(id.clone());
                Rc::make_mut(&mut self.forum.rows_ctx).lit = None;
            }
            Branch::Open => {
                self.forum.folding.closed.remove(&id);
            }
            Branch::More => {
                self.forum.folding.opened.insert(id.clone());
            }
        }
        let shown = |app: &Self| -> HashSet<String> { app.forum.rows_ctx.tree.as_ref().map(|t| t.nodes.keys().cloned().collect()).unwrap_or_default() };
        let before = shown(self);
        self.refold();
        let fresh: HashSet<String> = shown(self).difference(&before).cloned().collect();
        self.forum.unfolded = (!fresh.is_empty()).then(|| (web_time::Instant::now(), fresh));
        // A branch closed from far down its line: back to the comment that now stands for it.
        if matches!(branch, Branch::Close)
            && let Some(ix) = self.row_of(&id)
            && ix <= self.timeline.logical_scroll_top().item_ix
        {
            self.timeline.scroll_to(gpui::ListOffset { item_ix: ix, offset_in_item: px(0.) });
        }
        crate::pane::notify(&self.panes.timeline, cx);
        cx.notify();
    }

    /// Re-lays the post's rows, splicing only what changed so the rest keep their heights and the
    /// reading place holds.
    fn refold(&mut self) {
        self.timeline.pause_following_tail();
        let old = self.timeline.item_count();
        let old_keys = std::mem::take(&mut self.row_keys);
        let new = self.rebuild_rows();
        let same = old_keys.iter().zip(&self.row_keys).take_while(|(a, b)| a == b).count();
        let tail = old_keys[same..].iter().rev().zip(self.row_keys[same..].iter().rev()).take_while(|(a, b)| a == b).count();
        self.timeline.splice(same..old - tail, new - tail - same);
    }

    /// Unfolds whatever hides `id` on the open post.
    fn unfold_to(&mut self, id: &str) {
        let Some(post) = self.forum.post.clone() else { return };
        {
            let store = self.store.borrow();
            let Some(chat) = self.open.as_deref().and_then(|c| store.chat(c)) else { return };
            self.forum.folding.reveal(&chat.messages, &post, id);
        }
        self.refold();
    }

    /// Leaves a post's page or the New Post pane for the feed.
    pub(super) fn forum_back(&mut self, cx: &mut Context<Self>) -> bool {
        if self.forum.edit.take().is_some() {
            self.notify_forum(cx);
            return true;
        }
        if self.forum.post.is_some() {
            self.commit_seen(cx);
            self.swap_draft(|app| app.forum.post = None, cx);
            let ctx = Rc::make_mut(&mut self.forum.rows_ctx);
            ctx.tree = None;
            ctx.root = None;
            match self.forum.behind.take().filter(|(chat, ..)| self.open.as_deref() == Some(chat.as_str())) {
                Some((_, list, keys)) => {
                    self.timeline = list;
                    self.row_keys = keys;
                    self.relayout_keeping_top();
                }
                None => {
                    let count = self.rebuild_rows();
                    self.timeline = super::timeline_state(count, cx.entity().downgrade());
                    self.timeline.scroll_to_end();
                }
            }
            self.notify_forum(cx);
            cx.notify();
            return true;
        }
        if std::mem::take(&mut self.forum.listing) {
            self.notify_forum(cx);
            cx.notify();
            return true;
        }
        if self.forum.compose.take().is_some() {
            self.notify_forum(cx);
            cx.notify();
            return true;
        }
        false
    }

    /// A jump to `id` in a Forum shown as posts opens the post holding it; true when it did.
    pub(super) fn forum_jump(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        if self.open.clone().is_some_and(|c| self.threads_apart(&c)) {
            return self.thread_jump(id, cx);
        }
        let Some(mode) = self.forum_mode() else { return false };
        let open = match &mode {
            Mode::Post(p) => Some(p.as_str()),
            _ => None,
        };
        if open.is_some() && self.message(id).is_some_and(|m| m.thread.as_deref() == open) {
            if self.row_of(id).is_none() {
                self.unfold_to(id);
            }
            return false;
        }
        let held = self.message(id).map(|m| m.thread.clone().unwrap_or_else(|| m.id.clone()));
        if let Some(root) = held {
            self.enter_post(root, false, cx);
            self.unfold_to(id);
            if self.row_of(id).is_none() {
                self.forum.jump_to = Some(id.to_string());
                return true;
            }
            return false;
        }
        if !self.live {
            return false;
        }
        let (target, chat) = (id.to_string(), self.open.clone());
        let rx = backend::run(async move { vector_core::db::threads::thread_author(&target).map(|(_, root)| root) });
        let target = id.to_string();
        cx.spawn(async move |this, cx| {
            let Ok(Some(root)) = rx.await else { return };
            this.update(cx, |this, cx| {
                if this.open != chat {
                    return;
                }
                this.forum.jump_to = Some(target);
                this.enter_post(root, false, cx);
            })
            .ok();
        })
        .detach();
        true
    }

    /// A jump in a text channel: into the thread holding `id`, or back out to the channel.
    fn thread_jump(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        let root = match self.message(id) {
            Some(m) => m.thread,
            None => vector_core::db::threads::thread_author(id).map(|(_, root)| root).filter(|root| root != id),
        };
        let Some(root) = root else {
            while self.forum_mode().is_some() && self.forum_back(cx) {}
            return false;
        };
        if self.forum.post.as_ref() != Some(&root) {
            self.enter_post(root, false, cx);
        }
        if self.row_of(id).is_none() {
            self.forum.jump_to = Some(id.to_string());
            return true;
        }
        false
    }

    pub(super) fn on_forum_act(&self, cx: &mut Context<Self>) -> crate::forum::OnAct {
        let app = cx.entity().downgrade();
        Rc::new(move |act, window, cx| {
            app.update(cx, |app, cx| app.on_forum(act, window, cx)).ok();
        })
    }

    pub(super) fn on_forum(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let Some(ch) = self.forum_channel().or_else(|| {
            let id = self.open.as_deref()?;
            self.store.borrow().community_of(id)?.channel(id).cloned()
        }) else {
            return;
        };
        let channel = ch.channel_id.clone();
        match act {
            Act::NewPost => self.new_post(window, cx),
            Act::SortMenu(at) => self.sort_menu(&ch, at, cx),
            Act::Filter(tag) => {
                let f = self.forum.filter.entry(channel).or_default();
                match f.iter().position(|t| *t == tag) {
                    Some(i) => {
                        f.remove(i);
                    }
                    None => f.push(tag),
                }
            }
            Act::ClearFilter => {
                self.forum.filter.remove(&channel);
            }
            Act::Open(id) => self.open_post(id, cx),
            Act::Menu(id, at) => self.post_menu(&ch, id, at, cx),
            Act::Back => {
                self.forum_back(cx);
            }
            Act::Threads => self.open_threads(cx),
            Act::ComposeTag(tag) => {
                if let Some(c) = self.forum.compose.as_mut() {
                    toggle_tag(&mut c.tags, tag);
                }
            }
            Act::ComposePoll => self.open_poll_compose(window, cx),
            Act::DropPoll => {
                if let Some(c) = self.forum.compose.as_mut() {
                    c.poll = None;
                }
                self.staged_changed(cx);
            }
            Act::CloseCompose => {
                self.forum.compose = None;
                self.staged_changed(cx);
            }
            Act::EditTag(tag) => {
                if let Some(e) = self.forum.edit.as_mut() {
                    toggle_tag(&mut e.tags, tag);
                }
            }
            Act::EditClose => {
                self.forum.edit = None;
            }
            Act::EditSave => self.save_post_edit(cx),
        }
        self.notify_forum(cx);
        cx.notify();
    }

    pub(super) fn new_post(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else { return };
        let title = cx.new(|cx| {
            crate::composer::TextInput::localised(t::forum_title_placeholder, cx)
                .assisted()
                .with_look(crate::composer::Look { size: px(15.5), line_height: px(19.), weight: gpui::FontWeight::MEDIUM, ..kit::field_look() })
                .keep_on_submit()
        });
        cx.subscribe(&title, |app, _, _: &crate::composer::InputChanged, cx| {
            if let Some(c) = app.forum.compose.as_mut() {
                c.error = None;
            }
            app.notify_forum(cx);
        })
        .detach();
        cx.subscribe_in(&title, window, |app, _, _: &crate::composer::SendText, window, cx| {
            window.focus(&app.input.read(cx).focus_handle(cx), cx);
        })
        .detach();
        window.focus(&title.read(cx).focus_handle(cx), cx);
        self.forum.compose = Some(Compose { channel: chat.to_string(), title, tags: Vec::new(), poll: None, error: None });
        self.mode_reset_for_thread(cx);
    }

    fn post_menu(&mut self, ch: &Channel, id: String, at: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        let Some(p) = self.forum.feeds.get(&ch.channel_id).and_then(|f| f.posts.iter().find(|p| p.id == id)).cloned() else { return };
        let manager = ch.manage_threads;
        let moderator = manager || self.store.borrow().community_of(&ch.channel_id).is_some_and(|c| c.is_owner);
        let mut rows = vec![(kit::MenuItem::thread(t::forum_open()), MenuAct::Forum(Pick::Open(id.clone())))];
        let following = p.follow.unwrap_or(if ch.threads_apart() { p.joined } else { p.mine });
        rows.push(if following {
            (kit::MenuItem::new(t::forum_unfollow(), "bell"), MenuAct::Forum(Pick::Follow(id.clone(), Some(false))))
        } else {
            (kit::MenuItem::new(t::forum_follow(), "bell"), MenuAct::Forum(Pick::Follow(id.clone(), Some(true))))
        });
        // A thread has no title, lock or delete of its own: its message does.
        if ch.threads_apart() {
            rows.push((kit::MenuItem::new(t::msg_copy_link(), "share"), MenuAct::Forum(Pick::CopyLink(id))));
            return self.show_menu(at, rows, cx);
        }
        if manager {
            let label = if p.locked { t::forum_unlock() } else { t::forum_lock() };
            rows.push((kit::MenuItem::new(label, "lock"), MenuAct::Forum(Pick::Lock(id.clone(), !p.locked))));
        }
        if manager || p.mine {
            rows.push((kit::MenuItem::new(t::forum_edit(), "edit"), MenuAct::Forum(Pick::Edit(id.clone()))));
        }
        rows.push((kit::MenuItem::new(t::msg_copy_link(), "share"), MenuAct::Forum(Pick::CopyLink(id.clone()))));
        if moderator || p.mine {
            rows.push((kit::MenuItem { danger: true, ..kit::MenuItem::new(t::forum_delete(), "trash") }, MenuAct::Forum(Pick::Delete(id))));
        }
        self.show_menu(at, rows, cx);
    }

    fn sort_menu(&mut self, ch: &Channel, at: gpui::Point<gpui::Pixels>, cx: &mut Context<Self>) {
        let newest = self.forum.sorted_newest(ch);
        let gallery = self.forum.in_gallery(ch);
        let pick = |label, checked, pick| (kit::MenuItem { checked, ..kit::MenuItem::new(label, "") }, MenuAct::Forum(pick));
        let rows = vec![
            (kit::MenuItem::header(t::forum_sort_by()), MenuAct::Nothing),
            pick(t::forum_sort_active(), !newest, Pick::Sort(false)),
            pick(t::forum_sort_newest(), newest, Pick::Sort(true)),
            (kit::MenuItem::divider(), MenuAct::Nothing),
            (kit::MenuItem::header(t::forum_view_as()), MenuAct::Nothing),
            pick(t::forum_layout_list(), !gallery, Pick::Layout(false)),
            pick(t::forum_layout_gallery(), gallery, Pick::Layout(true)),
        ];
        self.show_menu(at, rows, cx);
    }

    pub(super) fn forum_pick(&mut self, pick: Pick, window: &mut Window, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else { return };
        match pick {
            Pick::Open(id) => self.open_post(id, cx),
            Pick::Follow(id, follow) => {
                if let Some(f) = self.forum.feeds.get_mut(chat.as_ref())
                    && let Some(k) = f.posts.iter().position(|p| p.id == id)
                {
                    Rc::make_mut(&mut f.posts)[k].follow = follow;
                    f.seq += 1;
                }
                if self.live {
                    let rx = backend::run(backend::forum::set_follow(id, follow));
                    self.report(rx, t::forum_follow(), cx);
                }
                self.show_toast(&if follow == Some(true) { t::forum_followed() } else { t::forum_muted() }, cx);
            }
            Pick::Lock(id, locked) => self.change_post(chat.to_string(), id, PostStateChange { locked: Some(locked), ..Default::default() }, cx),
            Pick::Edit(id) => self.edit_post(id, window, cx),
            Pick::Delete(id) => {
                if self.message(&id).is_some() {
                    self.on_act(id, crate::timeline::Act::Delete, window, cx);
                } else if self.live {
                    let rx = backend::run(backend::forum::thread(chat.to_string(), id.clone()));
                    cx.spawn_in(window, async move |this, cx| {
                        let Ok(Ok(views)) = rx.await else { return };
                        this.update_in(cx, |this, window, cx| {
                            if this.open.as_ref() != Some(&chat) {
                                return;
                            }
                            this.merge_messages(&chat, views);
                            if this.message(&id).is_some() {
                                this.on_act(id, crate::timeline::Act::Delete, window, cx);
                            }
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Pick::CopyLink(id) => {
                let community = self.store.borrow().community_of(&chat).map(|c| c.community_id.clone()).unwrap_or_default();
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(format!("https://vectorapp.io/go#c/{community}/{chat}/{id}")));
                self.show_toast(&t::msg_link_copied(), cx);
            }
            Pick::Sort(newest) => {
                self.forum.newest.insert(chat.to_string(), newest);
                self.forum.save_prefs();
            }
            Pick::Layout(gallery) => {
                self.forum.gallery.insert(chat.to_string(), gallery);
                self.forum.save_prefs();
            }
            Pick::ChatView(channel, on) => {
                if on {
                    self.forum.chat_view.insert(channel);
                } else {
                    self.forum.chat_view.remove(&channel);
                }
                self.forum.post = None;
                self.forum.compose = None;
                Rc::make_mut(&mut self.forum.rows_ctx).tree = None;
                self.forum.save_prefs();
                let count = self.rebuild_rows();
                self.timeline = super::timeline_state(count, cx.entity().downgrade());
                self.timeline.scroll_to_end();
            }
        }
        self.notify_forum(cx);
        cx.notify();
    }

    fn change_post(&mut self, chat: String, post: String, change: PostStateChange, cx: &mut Context<Self>) {
        if !self.live {
            let me = self.store.borrow().my_npub.clone();
            {
                let mut store = self.store.borrow_mut();
                if let Some(locked) = change.locked {
                    if locked {
                        store.forum_locks.insert(post.clone(), me);
                    } else {
                        store.forum_locks.remove(&post);
                    }
                }
                if let Some(c) = store.chat_mut(&chat)
                    && let Some(m) = c.messages.iter_mut().find(|m| m.id == post)
                {
                    if let Some(t) = &change.title {
                        m.title = Some(t.clone());
                    }
                    if let Some(tags) = &change.tags {
                        m.forum_tags = tags.clone();
                    }
                }
            }
            self.load_feed(chat, cx);
            return;
        }
        let rx = backend::run(backend::forum::set_state(chat, post, change));
        self.report(rx, t::forum_edit_heading(), cx);
    }

    fn edit_post(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else { return };
        let Some(p) = self.forum.feeds.get(chat.as_ref()).and_then(|f| f.posts.iter().find(|p| p.id == id)).cloned() else { return };
        let title = cx.new(|cx| {
            let mut i = crate::composer::TextInput::localised(t::forum_title_placeholder, cx)
                .assisted()
                .with_look(crate::composer::Look { size: px(15.), line_height: px(18.), ..kit::field_look() })
                .keep_on_submit();
            i.set_text(&p.title, cx);
            i
        });
        cx.subscribe(&title, |app, _, _: &crate::composer::InputChanged, cx| app.notify_forum(cx)).detach();
        cx.subscribe_in(&title, window, |app, _, _: &crate::composer::SendText, _, cx| app.save_post_edit(cx)).detach();
        cx.subscribe_in(&title, window, |app, _, _: &crate::composer::CancelInput, _, cx| {
            app.forum.edit = None;
            app.notify_forum(cx);
        })
        .detach();
        window.focus(&title.read(cx).focus_handle(cx), cx);
        let poll = self.forum.feeds.get(chat.as_ref()).and_then(|f| f.bodies.get(&id)).is_some_and(|b| b.poll.is_some());
        self.forum.edit = Some(EditPost { channel: chat.to_string(), post: id, title, tags: p.tags.clone(), saved: (p.title, p.tags), poll, busy: false, error: None });
    }

    fn save_post_edit(&mut self, cx: &mut Context<Self>) {
        let Some(e) = self.forum.edit.as_mut() else { return };
        let title = e.title.read(cx).text().trim().to_string();
        if e.busy || title.is_empty() || crate::forum::title_left(&e.title, cx) < 0 {
            return;
        }
        let change = PostStateChange {
            title: (title != e.saved.0).then_some(title),
            tags: (e.tags != e.saved.1).then(|| e.tags.clone()),
            locked: None,
        };
        if change.is_empty() {
            self.forum.edit = None;
            return self.notify_forum(cx);
        }
        let (chat, post) = (e.channel.clone(), e.post.clone());
        if !self.live {
            self.forum.edit = None;
            return self.change_post(chat, post, change, cx);
        }
        e.busy = true;
        e.error = None;
        let rx = backend::run(backend::forum::set_state(chat, post.clone(), change));
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(t::cancelled().to_string()));
            this.update(cx, |this, cx| {
                let Some(e) = this.forum.edit.as_mut().filter(|e| e.post == post) else { return };
                match res {
                    Ok(()) => this.forum.edit = None,
                    Err(err) => {
                        e.busy = false;
                        e.error = Some(err);
                    }
                }
                this.notify_forum(cx);
            })
            .ok();
        })
        .detach();
        self.notify_forum(cx);
    }

    /// The feed's cards. `weak` is redrawn as the pictures they ask for land.
    pub(super) fn forum_list<V: 'static>(&self, ch: &Channel, view: FeedView, on: crate::forum::OnAct, on_poll: crate::timeline::OnAct, app: gpui::WeakEntity<VectorApp>, weak: gpui::WeakEntity<V>, window: &Window) -> gpui::List {
        let FeedView { list, rows, width, cols, open, slim } = view;
        let channel = ch.channel_id.clone();
        let store = self.store.clone();
        let (picks, voting) = (self.poll_picks.clone(), self.poll_voting.clone());
        let media = self.media.clone();
        let live = self.live;
        let (posts, bodies) = self.forum.feeds.get(&channel).map(|f| (f.posts.clone(), f.bodies.clone())).unwrap_or_default();
        let newest = self.forum.sorted_newest(ch);
        let scale = window.scale_factor();
        // A whole number of 64px steps, so a resize re-decodes a cover only now and then.
        let cover = (cols > 0).then(|| {
            let w = crate::forum::card_width(width.get().max(480.), cols);
            (((w / 64.).ceil() * 64. * scale) as u32, (crate::forum::COVER_H * scale).ceil() as u32)
        });
        let ch = ch.clone();
        gpui::list(list, move |i, _, cx| {
            let Some(row) = rows.get(i) else { return div().into_any_element() };
            let s = store.borrow();
            let pics = |p: &ForumPost| {
                let (key, size, take) = match cover {
                    Some(size) => ("forum-cover", size, 1),
                    None => ("forum", (((84. * scale).ceil() as u32) * 2, ((84. * scale).ceil() as u32) * 2), 4),
                };
                post_pictures(&s, &ch, p, bodies.get(&p.id), &media, key, size, take)
            };
            let polls = |p: &ForumPost| {
                let poll = bodies.get(&p.id).filter(|_| ch.is_forum())?.poll.as_deref()?;
                let look = crate::timeline::PollLook {
                    id: &p.id,
                    poll,
                    now_ms: s.now_ms(),
                    me: &s.my_npub,
                    can_vote: crate::forum::unsent(&s, &ch.channel_id, p).is_none() && s.can_vote(&ch.channel_id),
                    picks: picks.get(&p.id).copied().unwrap_or(0),
                    voting: voting.contains(&p.id),
                    voters: None,
                };
                Some(crate::timeline::poll_body(look, &on_poll))
            };
            let el = crate::forum::feed_row(row, &s, &posts, &bodies, &ch, &pics, &polls, open.as_deref(), newest, slim, &on);
            drop(s);
            crate::media::pump(&media, weak.clone(), live, cx);
            let autos = std::mem::take(&mut media.borrow_mut().auto_queue);
            if !autos.is_empty() {
                let app = app.clone();
                cx.defer(move |cx| {
                    app.update(cx, |app, cx| app.start_downloads(autos, cx)).ok();
                });
            }
            let last = i + 1 == rows.len();
            div().when(last, |d| d.pb(px(if slim { 76. } else { 24. }))).when(i == 0, |d| d.pt(px(4.))).child(el).into_any_element()
        })
    }

    /// The feed, as a pane of its own: a hover or a picture landing redraws it alone.
    pub(super) fn forum_feed_cached(&self, ch: &Channel, cx: &mut Context<Self>) -> AnyElement {
        let channel = ch.channel_id.clone();
        crate::pane::cached(
            &self.panes.forum,
            gpui::StyleRefinement::default().size_full(),
            move |app, window, cx| {
                let store = app.store.clone();
                let Some(ch) = store.borrow().community_of(&channel).and_then(|c| c.channel(&channel)).cloned() else {
                    return div().into_any_element();
                };
                let pins: Vec<String> = if app.pins.channel == ch.channel_id { app.pins.list.iter().map(|p| p.id.clone()).collect() } else { Vec::new() };
                app.forum.sync_rows(&ch, &pins);
                let on = app.on_forum_act(cx);
                let on_poll: crate::timeline::OnAct = {
                    let app = cx.entity().downgrade();
                    Rc::new(move |id, act, window, cx| {
                        // The card under it would open the post.
                        cx.stop_propagation();
                        let id = id.to_string();
                        app.update(cx, |app, cx| app.on_act(id, act, window, cx)).ok();
                    })
                };
                let can_post = ch.can_post && app.store.borrow().send_lock(&channel).is_none();
                let threads = ch.threads_apart();
                let bar = (!threads).then(|| crate::forum::toolbar(&app.forum, &ch, can_post, app.is_slim, &on));
                let fab = on.clone();
                let slim = app.is_slim;
                let cols = app.forum.columns(&ch);
                let width = app.forum.width.clone();
                let view = FeedView { list: app.forum.list.clone(), rows: app.forum.rows.clone(), width: width.clone(), cols, open: app.forum.post.clone(), slim };
                let list = app.forum_list(&ch, view, on, on_poll, cx.entity().downgrade(), cx.entity().downgrade(), window).size_full();
                let pane = app.panes.forum.entity_id();
                let gallery = cols > 0;
                let probe = gpui::canvas(
                    move |bounds, _, cx| {
                        let w = f32::from(bounds.size.width);
                        let was = width.replace(w);
                        if gallery && crate::forum::gallery_columns(w) != crate::forum::gallery_columns(was) {
                            cx.notify(pane);
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0();
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .children(bar)
                    .child(div().relative().flex_1().min_h_0().child(probe).child(list).when(slim && can_post && !threads, |d| d.child(crate::forum::post_fab(&fab))))
                    .into_any_element()
            },
            cx,
        )
    }
}

/// How long a page rests before what it shows counts as read.
const SEEN_REST: std::time::Duration = std::time::Duration::from_millis(400);

pub(super) fn toggle_tag(tags: &mut Vec<String>, tag: String) {
    match tags.iter().position(|t| *t == tag) {
        Some(i) => {
            tags.remove(i);
        }
        None if tags.len() < MAX_POST_TAGS => tags.push(tag),
        None => {}
    }
}

/// A row's strip: each image the post carries, drawn when it may be, its blur when it is a
/// spoiler or held back, and nothing of a blocked author's.
#[allow(clippy::too_many_arguments)]
fn post_pictures(store: &crate::data::Store, ch: &Channel, p: &ForumPost, body: Option<&Body>, media: &std::cell::RefCell<crate::media::Media>, key: &str, size: (u32, u32), take: usize) -> Vec<Picture> {
    let held = store.chat(&ch.channel_id).and_then(|c| c.messages.iter().find(|m| m.id == p.id));
    let attachments = match (held, body) {
        (Some(m), _) => &m.attachments,
        (None, Some(b)) => &b.attachments,
        (None, None) => return Vec::new(),
    };
    let blocked = p.npub.as_deref().is_some_and(|n| store.profiles.get(n).is_some_and(|q| q.is_blocked));
    let mut media = media.borrow_mut();
    attachments
        .iter()
        // A video carries a preview too, but its bytes are no picture to decode.
        .filter(|a| !crate::video::EXTENSIONS.contains(&a.extension.as_str()))
        .filter(|a| a.img_meta.is_some() || matches!(a.extension.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif" | "avif"))
        .take(take)
        .map(|a| {
            if blocked {
                return Picture::Hidden;
            }
            let blur = a.img_meta.as_ref().and_then(|m| media.thumb(&m.thumbhash));
            let veiled = crate::attachments::spoiler(a) || store.pictures_held(&ch.channel_id);
            if !veiled {
                if let Some(source) = crate::attachments::local_source(a, &store.media_root) {
                    media.auto_arrived(&a.id);
                    if let crate::media::Slot::Ready { image, .. } = media.still(&format!("{key}:{}:{}", a.id, size.0), source, &a.extension, size) {
                        return Picture::Ready(image);
                    }
                } else if media.auto_download.on
                    && !a.url.is_empty()
                    && a.size > 0
                    && a.size <= media.auto_download.limit
                    && !media.failed.contains_key(&a.id)
                {
                    media.want_auto(&ch.channel_id, &p.id, &a.id);
                }
            }
            match blur {
                Some(b) => Picture::Blur(b, veiled),
                None => Picture::Hidden,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::VectorApp;
    use crate::data::Store;

    #[gpui::test]
    fn a_thread_read_and_closed_leaves_no_dot_on_its_message(cx: &mut gpui::TestAppContext) {
        cx.executor().allow_parking();
        cx.update(crate::composer::bind_keys);
        let mut json: serde_json::Value = serde_json::from_slice(&std::fs::read(crate::FIXTURES).unwrap()).unwrap();
        let demo = json["thread_demo"].take();
        let chat = demo["chat"].as_str().unwrap().to_string();
        let root = demo["replies"][0]["thread"].as_str().unwrap().to_string();
        let chats = json["chats"].as_array_mut().unwrap();
        let held = chats.iter_mut().find(|c| c["id"] == chat.as_str()).unwrap();
        held["messages"].as_array_mut().unwrap().extend(demo["replies"].as_array().unwrap().iter().cloned());
        let root_dir = std::path::Path::new(crate::FIXTURES).parent().unwrap();
        let mut store = Store::from_fixture_json(&serde_json::to_vec(&json).unwrap(), root_dir).unwrap();
        store.forum_unread.insert(root.clone());
        store.unread_threads.insert(chat.clone(), std::collections::HashSet::from([root.clone()]));
        let community = store.communities.iter().position(|c| c.channel(&chat).is_some()).unwrap();

        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(main.into(), cx);
        cx.simulate_resize(gpui::size(px(1200.), px(800.)));
        app.update_in(&mut cx, |a, window, cx| a.open_chat(chat.clone().into(), window, cx));
        cx.run_until_parked();
        let dot = |cx: &mut gpui::VisualTestContext| app.read_with(cx, |a, _| a.forum.rows_ctx.threads[&root].unread);
        assert!(dot(&mut cx), "the reply is news before the thread is opened");
        let waiting = |cx: &mut gpui::VisualTestContext| {
            app.read_with(cx, |a, _| {
                let store = a.store.borrow();
                let c = store.chat(&chat).unwrap();
                (store.threads_unread(c, a.forum.post.as_deref()), store.channel_unread(c), store.community_unread(&store.communities[community]))
            })
        };
        assert_eq!(waiting(&mut cx), (true, true, true), "header, channel and Community all say so");
        app.update(&mut cx, |a, _| a.store.borrow_mut().chat_mut(&chat).unwrap().muted = true);
        assert!(!waiting(&mut cx).0, "a muted channel's threads are quiet");
        app.update(&mut cx, |a, _| a.store.borrow_mut().chat_mut(&chat).unwrap().muted = false);

        assert!(app.read_with(&cx, |a, _| a.offers_poll()));
        app.update(&mut cx, |a, cx| a.open_post(root.clone(), cx));
        cx.run_until_parked();
        assert!(!app.read_with(&cx, |a, _| a.offers_poll()), "a poll would land in the channel, not the thread");
        cx.executor().advance_clock(super::SEEN_REST * 2);
        cx.run_until_parked();
        app.update(&mut cx, |a, cx| a.forum_back(cx));
        cx.run_until_parked();
        assert!(app.read_with(&cx, |a, _| a.offers_poll()));
        assert!(!dot(&mut cx), "read, so the dot is gone without reopening the channel");
        assert!(!waiting(&mut cx).0, "and so is the header's button");
        assert!(app.read_with(&mut cx, |a, _| a.store.borrow().unread_threads.is_empty()));
    }

    #[gpui::test]
    fn a_channel_too_short_to_scroll_still_asks_for_older_history(cx: &mut gpui::TestAppContext) {
        cx.executor().allow_parking();
        cx.update(crate::composer::bind_keys);
        let mut json: serde_json::Value = serde_json::from_slice(&std::fs::read(crate::FIXTURES).unwrap()).unwrap();
        let chat = json["thread_demo"]["chat"].as_str().unwrap().to_string();
        let held = json["chats"].as_array_mut().unwrap().iter_mut().find(|c| c["id"] == chat.as_str()).unwrap();
        let messages = held["messages"].as_array_mut().unwrap();
        messages.drain(..messages.len() - 2);
        let root_dir = std::path::Path::new(crate::FIXTURES).parent().unwrap();
        let store = Store::from_fixture_json(&serde_json::to_vec(&json).unwrap(), root_dir).unwrap();

        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(main.into(), cx);
        cx.simulate_resize(gpui::size(px(1200.), px(800.)));
        app.update_in(&mut cx, |a, window, cx| a.open_chat(chat.clone().into(), window, cx));
        cx.run_until_parked();
        // Live with no runtime: the relay ask fails at once, which is what records it.
        app.update(&mut cx, |a, cx| {
            a.live = true;
            a.history_done.insert(chat.clone());
            a.relayout_keeping_top();
            cx.notify();
        });
        for _ in 0..3 {
            app.update(&mut cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        app.read_with(&cx, |a, _| assert_eq!(a.history_net.get(&chat), Some(&false)));
    }

    #[gpui::test]
    fn a_thread_opens_where_it_was_left_and_back_keeps_the_channels_place(cx: &mut gpui::TestAppContext) {
        cx.executor().allow_parking();
        cx.update(crate::composer::bind_keys);
        let mut json: serde_json::Value = serde_json::from_slice(&std::fs::read(crate::FIXTURES).unwrap()).unwrap();
        let demo = json["thread_demo"].take();
        let chat = demo["chat"].as_str().unwrap().to_string();
        let root = demo["replies"][0]["thread"].as_str().unwrap().to_string();
        let reply = demo["replies"][0].clone();
        let held = json["chats"].as_array_mut().unwrap().iter_mut().find(|c| c["id"] == chat.as_str()).unwrap();
        let messages = held["messages"].as_array_mut().unwrap();
        let root_at = messages.iter().find(|m| m["id"] == root.as_str()).unwrap()["at"].as_u64().unwrap();
        // Earlier talk, so the channel has somewhere to be scrolled to.
        for i in 0..60u64 {
            let mut m = reply.clone();
            (m["id"], m["at"], m["thread"], m["replied_to"]) = (format!("{i:064x}").into(), (root_at - 100_000_000 + i * 600_000).into(), serde_json::Value::Null, "".into());
            messages.push(m);
        }
        // Fixtures call what came four hours after the root new: replies 24 on.
        for i in 0..40u64 {
            let mut m = reply.clone();
            (m["id"], m["at"], m["replied_to"]) = (format!("{:064x}", 1000 + i).into(), (root_at + (i + 1) * 600_000).into(), root.clone().into());
            messages.push(m);
        }
        messages.sort_by_key(|m| m["at"].as_u64());
        let root_dir = std::path::Path::new(crate::FIXTURES).parent().unwrap();
        let mut store = Store::from_fixture_json(&serde_json::to_vec(&json).unwrap(), root_dir).unwrap();
        store.forum_unread.insert(root.clone());

        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(main.into(), cx);
        cx.simulate_resize(gpui::size(px(1200.), px(800.)));
        app.update_in(&mut cx, |a, window, cx| a.open_chat(chat.clone().into(), window, cx));
        cx.run_until_parked();
        app.update(&mut cx, |a, cx| {
            a.timeline.pause_following_tail();
            a.timeline.scroll_to(gpui::ListOffset { item_ix: 10, offset_in_item: px(0.) });
            cx.notify();
        });
        cx.run_until_parked();
        let place = app.read_with(&cx, |a, _| (a.row_keys[a.timeline.logical_scroll_top().item_ix], a.timeline.logical_scroll_top().offset_in_item));
        // How far down the page the NEW line sits, as a share of its height.
        let line = |cx: &mut gpui::VisualTestContext| {
            app.read_with(cx, |a, _| {
                let ix = a.rows.iter().position(|r| matches!(r, crate::data::Row::Unread))?;
                let view = a.timeline.viewport_bounds();
                a.timeline.bounds_for_item(ix).map(|b| f32::from(b.top() - view.top()) / f32::from(view.size.height))
            })
        };

        app.update(&mut cx, |a, cx| a.open_post(root.clone(), cx));
        // Rows above are measured a few a frame.
        for _ in 0..3 {
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
        }
        let at = line(&mut cx).expect("the NEW line is drawn");
        assert!((0.15..0.35).contains(&at), "the new replies start a quarter down, under what was read: {at}");
        app.update(&mut cx, |a, cx| a.forum_back(cx));
        cx.run_until_parked();
        let back = app.read_with(&cx, |a, _| (a.row_keys[a.timeline.logical_scroll_top().item_ix], a.timeline.logical_scroll_top().offset_in_item));
        assert_eq!(back, place, "the channel is where it was left");
    }

    #[gpui::test]
    fn a_thread_counts_only_the_replies_that_were_on_screen(cx: &mut gpui::TestAppContext) {
        cx.executor().allow_parking();
        cx.update(crate::composer::bind_keys);
        let mut json: serde_json::Value = serde_json::from_slice(&std::fs::read(crate::FIXTURES).unwrap()).unwrap();
        let demo = json["thread_demo"].take();
        let chat = demo["chat"].as_str().unwrap().to_string();
        let root = demo["replies"][0]["thread"].as_str().unwrap().to_string();
        let reply = demo["replies"][0].clone();
        let held = json["chats"].as_array_mut().unwrap().iter_mut().find(|c| c["id"] == chat.as_str()).unwrap();
        let messages = held["messages"].as_array_mut().unwrap();
        let root_at = messages.iter().find(|m| m["id"] == root.as_str()).unwrap()["at"].as_u64().unwrap();
        let id = |i: u64| format!("{:064x}", 1000 + i);
        for i in 0..80u64 {
            let mut m = reply.clone();
            (m["id"], m["at"], m["replied_to"], m["mine"]) = (id(i).into(), (root_at + (i + 1) * 600_000).into(), root.clone().into(), false.into());
            messages.push(m);
        }
        messages.sort_by_key(|m| m["at"].as_u64());
        let root_dir = std::path::Path::new(crate::FIXTURES).parent().unwrap();
        let mut store = Store::from_fixture_json(&serde_json::to_vec(&json).unwrap(), root_dir).unwrap();
        store.forum_unread.insert(root.clone());
        store.unread_threads.insert(chat.clone(), std::collections::HashSet::from([root.clone()]));

        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(main.into(), cx);
        cx.simulate_resize(gpui::size(px(1200.), px(800.)));
        app.update_in(&mut cx, |a, window, cx| a.open_chat(chat.clone().into(), window, cx));
        cx.run_until_parked();
        let rest = |cx: &mut gpui::VisualTestContext| {
            for _ in 0..4 {
                cx.update(|window, _| window.refresh());
                cx.run_until_parked();
                cx.executor().advance_clock(super::SEEN_REST * 2);
                cx.run_until_parked();
            }
        };
        let saw = |cx: &mut gpui::VisualTestContext, i: u64| app.read_with(cx, |a, _| a.forum.seen.get(&root).is_some_and(|s| s.contains(&id(i))));
        let unread = |cx: &mut gpui::VisualTestContext| app.read_with(cx, |a, _| a.store.borrow().unread_threads.contains_key(&chat));

        app.update(&mut cx, |a, cx| a.open_post(root.clone(), cx));
        rest(&mut cx);
        assert!(saw(&mut cx, 24) && !saw(&mut cx, 79), "it saw where it opened, not the end");
        assert!(unread(&mut cx), "most of the thread is still to read");

        // Jumping to the end skips the middle.
        app.update(&mut cx, |a, cx| {
            a.to_tail();
            cx.notify();
        });
        rest(&mut cx);
        assert!(saw(&mut cx, 79) && !saw(&mut cx, 50));
        assert!(unread(&mut cx), "the skipped replies are still unread");

        // Back up through them by hand.
        let middle = app.read_with(&cx, |a, _| a.timeline.viewport_bounds().center());
        for _ in 0..80 {
            cx.simulate_event(gpui::ScrollWheelEvent { position: middle, delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(200.))), ..Default::default() });
            cx.run_until_parked();
        }
        rest(&mut cx);
        assert!(saw(&mut cx, 50));
        assert!(!unread(&mut cx), "all of it has been on screen");
    }

    #[gpui::test]
    fn a_post_resumes_at_its_first_new_comment_even_when_folded_or_at_the_newest_read(cx: &mut gpui::TestAppContext) {
        cx.executor().allow_parking();
        cx.update(crate::composer::bind_keys);
        let mut json: serde_json::Value = serde_json::from_slice(&std::fs::read(crate::FIXTURES).unwrap()).unwrap();
        let demo = json["forum_demo"].take();
        let chat = demo["channel"]["channel_id"].as_str().unwrap().to_string();
        let mut held = demo["chat"].clone();
        let messages = held["messages"].as_array_mut().unwrap();
        let post = messages.iter().find(|m| m["thread"].is_null()).unwrap().clone();
        let (root, root_at) = (post["id"].as_str().unwrap().to_string(), post["at"].as_u64().unwrap());
        messages.retain(|m| m["thread"] != root.as_str());
        // Forty comments on the post, then a chain under the last read one deep enough to fold.
        let id = |i: u64| format!("{:064x}", 2000 + i);
        for i in 0..46u64 {
            let mut m = post.clone();
            let parent = match i {
                0..40 => root.clone(),
                40 => id(20),
                _ => id(i - 1),
            };
            // Fixtures call what came four hours after the post new: only the chain's end.
            let at = root_at + if i == 45 { 5 * 3_600_000 } else { (i + 1) * 60_000 };
            (m["id"], m["at"], m["thread"], m["replied_to"], m["title"], m["mine"]) = (id(i).into(), at.into(), root.clone().into(), parent.into(), serde_json::Value::Null, false.into());
            messages.push(m);
        }
        let community = json["communities"].as_array_mut().unwrap().iter_mut().find(|c| c["community_id"] == demo["community"]).unwrap();
        community["channels"].as_array_mut().unwrap().push(demo["channel"].clone());
        json["chats"].as_array_mut().unwrap().push(held);
        let root_dir = std::path::Path::new(crate::FIXTURES).parent().unwrap();
        let mut store = Store::from_fixture_json(&serde_json::to_vec(&json).unwrap(), root_dir).unwrap();
        store.forum_unread.insert(root.clone());

        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(main.into(), cx);
        cx.simulate_resize(gpui::size(px(1200.), px(800.)));
        app.update_in(&mut cx, |a, window, cx| a.open_chat(chat.clone().into(), window, cx));
        cx.run_until_parked();
        let shown = |cx: &mut gpui::VisualTestContext, target: &str| {
            for _ in 0..4 {
                cx.update(|window, _| window.refresh());
                cx.run_until_parked();
            }
            app.read_with(cx, |a, _| {
                let ix = a.row_of(target).expect("unfolded into a row");
                let view = a.timeline.viewport_bounds();
                a.timeline.bounds_for_item(ix).is_some_and(|b| b.top() >= view.top() && b.bottom() <= view.bottom())
            })
        };
        app.update(&mut cx, |a, cx| a.open_post(root.clone(), cx));
        assert!(shown(&mut cx, &id(45)), "the new comment, six deep, is on screen");
        app.update(&mut cx, |a, cx| a.forum_back(cx));

        // Nothing new: it opens at the newest one read, not at the top.
        app.update(&mut cx, |a, cx| {
            let mut store = a.store.borrow_mut();
            let c = store.chat_mut(&chat).unwrap();
            c.messages.iter_mut().find(|m| m.id == id(45)).unwrap().mine = true;
            drop(store);
            a.store.borrow_mut().forum_unread.insert(root.clone());
            cx.notify();
        });
        app.update(&mut cx, |a, cx| a.open_post(root.clone(), cx));
        assert!(shown(&mut cx, &id(45)), "the newest comment is on screen");
    }

    #[gpui::test]
    fn a_new_post_takes_a_poll_and_goes_without_words(cx: &mut gpui::TestAppContext) {
        cx.executor().allow_parking();
        cx.update(crate::composer::bind_keys);
        let mut json: serde_json::Value = serde_json::from_slice(&std::fs::read(crate::FIXTURES).unwrap()).unwrap();
        let demo = json["forum_demo"].take();
        let chat = demo["channel"]["channel_id"].as_str().unwrap().to_string();
        let community = json["communities"].as_array_mut().unwrap().iter_mut().find(|c| c["community_id"] == demo["community"]).unwrap();
        community["channels"].as_array_mut().unwrap().push(demo["channel"].clone());
        json["chats"].as_array_mut().unwrap().push(demo["chat"].clone());
        let root_dir = std::path::Path::new(crate::FIXTURES).parent().unwrap();
        let store = Store::from_fixture_json(&serde_json::to_vec(&json).unwrap(), root_dir).unwrap();

        let main = cx.add_window(|window, cx| VectorApp::fixtures(store, None, window, cx));
        let app = main.update(cx, |_, _, cx| cx.entity()).unwrap();
        let mut cx = gpui::VisualTestContext::from_window(main.into(), cx);
        cx.simulate_resize(gpui::size(px(1200.), px(800.)));
        app.update_in(&mut cx, |a, window, cx| {
            a.open_chat(chat.clone().into(), window, cx);
            a.new_post(window, cx);
        });
        cx.run_until_parked();
        assert!(app.read_with(&cx, |a, _| a.offers_poll() && !a.post_has_poll()));
        app.update_in(&mut cx, |a, window, cx| {
            let c = a.forum.compose.as_mut().unwrap();
            c.tags = vec!["b2c3d4e5".into()];
            c.title.update(cx, |t, cx| t.set_text("Lunch?", cx));
            a.open_poll_compose(window, cx);
            let m = a.poll_compose.as_ref().unwrap();
            for (input, label) in m.answers.clone().iter().zip(["Pizza", "Sushi"]) {
                input.update(cx, |i, cx| i.set_text(label, cx));
            }
            a.on_poll_compose(crate::pollcompose::Act::Submit, window, cx);
        });
        cx.run_until_parked();
        assert!(app.read_with(&cx, |a, _| a.post_has_poll() && a.send_shown), "the poll alone is enough to send");
        app.update(&mut cx, |a, cx| a.send(String::new(), cx));
        cx.run_until_parked();
        app.read_with(&cx, |a, _| {
            let store = a.store.borrow();
            let sent = store.chat(&chat).unwrap().messages.last().unwrap();
            assert_eq!((sent.title.as_deref(), sent.content.as_str()), (Some("Lunch?"), ""));
            let labels = |p: &vector_core::polls::Poll| p.options.iter().map(|o| o.label.clone()).collect::<Vec<_>>();
            assert_eq!(labels(sent.poll.as_deref().unwrap()), ["Pizza", "Sushi"]);
            assert_eq!(labels(a.forum.feeds[&chat].bodies[&sent.id].poll.as_deref().unwrap()), ["Pizza", "Sushi"], "the feed's card shows it");
            assert!(!a.post_has_poll() && !a.offers_poll(), "its page is open, and a comment takes no poll");
        });
    }
}

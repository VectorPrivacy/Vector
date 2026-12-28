//! Forum Channels and threads in the overlay's Chats tab: the feed, a post's page, a new post
//! with its poll. The overlay keeps its own place; posts themselves are the window's.

use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{AnyElement, App, Context, Entity, Focusable as _, SharedString, Window, div, px};
use web_time::Instant;

use super::{Act, Overlay, Toast, ToastKind, toast_key};
use crate::backend::community::Thread;
use crate::composer::TextInput;
use crate::data::Row;
use crate::forum::{Compose, FeedRow, Folding, RowCtx};
use crate::pollcompose::PollCompose;
use crate::t;
use crate::theme::*;
use crate::timeline::Branch;

/// What the open chat's panel shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum View {
    Chat,
    /// A Forum's posts.
    Feed,
    /// A post's page, or a text channel's thread.
    Post(String),
    Compose,
}

pub(crate) struct State {
    pub post: Option<String>,
    pub compose: Option<Compose>,
    pub poll: Option<PollCompose>,
    pub sort_open: bool,
    /// The chat whose posts were last asked for.
    shown_for: Option<String>,
    list: gpui::ListState,
    rows: Rc<Vec<FeedRow>>,
    rows_key: Option<(String, u64, bool, usize, Vec<String>)>,
    width: Rc<Cell<f32>>,
    folding: Folding,
    /// Bumps as a fold or a loaded thread changes a page's rows.
    pub rev: u64,
    /// The row whose stretch of the lit thread line the pointer is on.
    lit_row: String,
    /// The page being opened and the second it was last read through, until its rows are up.
    pub resume: Option<(String, u64)>,
    /// A look at the open page is already on its way.
    watching: bool,
    /// Where the rows just built should be scrolled to.
    pub land: Option<crate::forum::Resume>,
    /// The chat's list, ids and rows a post's page took over from: back returns to its place.
    behind: Option<(gpui::ListState, Vec<String>, Rc<Vec<Row>>)>,
    /// A post just sent from here, by channel and title: its page opens once the relays have it.
    sent: Option<(String, String)>,
    /// A comment just sent: its post, mine held there before it, and when.
    pub(super) commented: Option<(String, std::collections::HashSet<String>, web_time::Instant)>,
}

impl Default for State {
    fn default() -> Self {
        State {
            post: None,
            compose: None,
            poll: None,
            sort_open: false,
            shown_for: None,
            list: gpui::ListState::new(0, gpui::ListAlignment::Top, px(600.)),
            rows: Rc::default(),
            rows_key: None,
            width: Rc::default(),
            folding: Folding::default(),
            rev: 0,
            lit_row: String::new(),
            sent: None,
            commented: None,
            resume: None,
            watching: false,
            land: None,
            behind: None,
        }
    }
}

impl Overlay {
    pub(crate) fn view_of(&self, chat: &str, cx: &App) -> View {
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return View::Chat };
        let app = app.read(cx);
        match app.overlay_channel(chat) {
            Some(ch) if ch.is_forum() => {
                if let Some(post) = &self.posts.post {
                    View::Post(post.clone())
                } else if self.posts.compose.as_ref().is_some_and(|c| c.channel == chat) {
                    View::Compose
                } else if app.forum_as_chat(chat) {
                    View::Chat
                } else {
                    View::Feed
                }
            }
            Some(_) => self.posts.post.clone().map_or(View::Chat, View::Post),
            None => View::Chat,
        }
    }

    /// What the composer's draft is kept under: the chat, or the post open in it.
    pub(super) fn draft_key(&self) -> Option<String> {
        let chat = self.chat.clone()?;
        Some(match &self.posts.post {
            Some(post) => format!("{chat}\u{1f}{post}"),
            None => chat,
        })
    }

    /// Leaves the post or New Post behind as the chat changes.
    pub(super) fn leave_posts(&mut self) {
        self.posts.post = None;
        self.posts.compose = None;
        self.posts.poll = None;
        self.posts.sort_open = false;
        self.posts.sent = None;
        self.posts.commented = None;
        self.posts.resume = None;
        self.posts.land = None;
        self.posts.behind = None;
    }

    /// Reads the chat's posts, once per chat shown.
    pub(super) fn show_posts(&mut self, chat: &str, cx: &mut Context<Self>) {
        if self.posts.shown_for.as_deref() == Some(chat) {
            return;
        }
        self.posts.shown_for = Some(chat.to_string());
        let (Some(app), chat) = (super::app().and_then(|a| a.upgrade()), chat.to_string()) else { return };
        app.update(cx, |a, cx| a.overlay_forum_show(&chat, cx));
    }

    pub(super) fn open_post(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(chat), Some(app)) = (self.chat.clone(), super::app().and_then(|a| a.upgrade())) else { return };
        if app.read(cx).overlay_unsent(&chat, &id) {
            return;
        }
        let (fresh_after, read) = app.read(cx).overlay_page_reads(&chat, &id);
        let live = app.read(cx).overlay_live();
        let behind = (self.posts.post.is_none() && self.chat_built).then(|| (self.chat_list.clone(), self.chat_ids.clone(), self.chat_rows.clone()));
        self.clear_compose(window, cx);
        self.leave_posts();
        self.posts.behind = behind;
        let resume = Some((id.clone(), read)).filter(|_| read > 0);
        if !live {
            self.posts.resume = resume.clone();
        }
        self.posts.post = Some(id.clone());
        self.posts.folding.fresh_after = fresh_after;
        self.restage(cx);
        self.replying = None;
        self.chat_built = false;
        self.read_sent = None;
        let me = cx.entity().downgrade();
        app.update(cx, |a, cx| {
            a.overlay_load_thread(
                chat.clone(),
                id.clone(),
                move |cx| {
                    me.update(cx, |o, cx| {
                        // Once the whole page is held, unless it was left already.
                        if resume.as_ref().is_some_and(|(p, _)| o.posts.post.as_ref() == Some(p)) {
                            o.posts.resume = resume;
                        }
                        o.posts.rev += 1;
                        o.read_sent = None;
                        cx.notify();
                    })
                    .ok();
                },
                cx,
            );
        });
        cx.notify();
    }

    /// One step out of a post, New Post or a menu over the feed; false when on the feed or chat.
    pub(super) fn posts_back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.posts.poll.take().is_some() || std::mem::take(&mut self.posts.sort_open) {
        } else if self.posts.post.is_some() {
            self.commit_seen(cx);
            self.clear_compose(window, cx);
            self.posts.post = None;
            self.restage(cx);
            self.replying = None;
            self.chat_built = false;
            self.posts.resume = None;
            self.posts.land = None;
            if let Some((list, ids, rows)) = self.posts.behind.take() {
                (self.chat_list, self.chat_ids, self.chat_rows) = (list, ids, rows);
                self.chat_built = true;
                self.chat_sig = 0;
            }
            window.focus(&self.focus, cx);
        } else if self.posts.compose.take().is_some() {
            self.restage(cx);
            window.focus(&self.focus, cx);
        } else {
            return false;
        }
        cx.notify();
        true
    }

    /// Looks at what the open page shows once it has rested a moment.
    pub(super) fn watch_seen(&mut self, cx: &mut Context<Self>) {
        if self.posts.watching || self.posts.post.is_none() {
            return;
        }
        self.posts.watching = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(400)).await;
            this.update(cx, |this, cx| {
                this.posts.watching = false;
                if this.open
                    && let Some(rows) = this.chat_list.visible_range()
                {
                    this.note_seen(rows, cx);
                    this.commit_seen(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// Rows of the open page that have been on screen.
    pub(super) fn note_seen(&mut self, rows: std::ops::Range<usize>, cx: &mut Context<Self>) {
        let (Some(post), Some(app)) = (self.posts.post.as_ref(), super::app().and_then(|a| a.upgrade())) else { return };
        let Some(ids) = self.chat_ids.get(rows.start..rows.end.min(self.chat_ids.len())) else { return };
        app.update(cx, |a, _| a.overlay_saw(post, ids));
    }

    fn commit_seen(&mut self, cx: &mut Context<Self>) {
        let (Some(chat), Some(post), Some(app)) = (self.chat.clone(), self.posts.post.clone(), super::app().and_then(|a| a.upgrade())) else { return };
        app.update(cx, |a, cx| a.commit_page(&chat, &post, cx));
    }

    pub(super) fn posts_layered(&self) -> bool {
        self.posts.post.is_some() || self.posts.compose.is_some() || self.posts.poll.is_some() || self.posts.sort_open
    }

    pub(super) fn new_post(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(chat) = self.chat.clone() else { return };
        let title = cx.new(|cx| {
            TextInput::localised(t::forum_title_placeholder, cx)
                .assisted()
                .with_look(crate::composer::Look { size: px(15.5), line_height: px(19.), weight: gpui::FontWeight::MEDIUM, ..crate::kit::field_look() })
                .keep_on_submit()
        });
        cx.subscribe(&title, |o, _, _: &crate::composer::InputChanged, cx| {
            if let Some(c) = o.posts.compose.as_mut() {
                c.error = None;
            }
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&title, window, |o, _, _: &crate::composer::SendText, window, cx| {
            window.focus(&o.composer.focus_handle(cx), cx);
        })
        .detach();
        cx.subscribe_in(&title, window, |o, _, _: &crate::composer::CancelInput, window, cx| o.act(Act::Close, window, cx)).detach();
        window.focus(&title.read(cx).focus_handle(cx), cx);
        window.request_virtual_keyboard();
        self.replying = None;
        self.posts.compose = Some(Compose { channel: chat, title, tags: Vec::new(), poll: None, error: None });
        self.sync_submit_empty(cx);
    }

    pub(super) fn on_forum(&mut self, act: crate::forum::Act, window: &mut Window, cx: &mut Context<Self>) {
        use crate::forum::Act as F;
        let (Some(chat), Some(app)) = (self.chat.clone(), super::app().and_then(|a| a.upgrade())) else { return };
        match act {
            F::NewPost => self.new_post(window, cx),
            F::SortMenu(_) => self.posts.sort_open = !self.posts.sort_open,
            F::Filter(tag) => app.update(cx, |a, _| a.forum_filter(&chat, Some(tag))),
            F::ClearFilter => app.update(cx, |a, _| a.forum_filter(&chat, None)),
            F::Open(id) => self.open_post(id, window, cx),
            F::Back => {
                self.posts_back(window, cx);
            }
            F::ComposeTag(tag) => {
                if let Some(c) = self.posts.compose.as_mut() {
                    app.read(cx).forum_toggle_tag(&mut c.tags, tag);
                    c.error = None;
                }
            }
            F::ComposePoll => self.open_poll(window, cx),
            F::DropPoll => {
                if let Some(c) = self.posts.compose.as_mut() {
                    c.poll = None;
                }
                self.sync_submit_empty(cx);
            }
            F::CloseCompose => {
                self.posts_back(window, cx);
            }
            // A post's menu and its editor open in the window.
            F::Menu(..) | F::Threads | F::EditTag(_) | F::EditSave | F::EditClose => {}
        }
        cx.notify();
    }

    /// A fold, unfold or hover on the open post's comment tree.
    pub(super) fn on_branch(&mut self, id: String, branch: Branch, cx: &mut Context<Self>) {
        let ctx = Rc::make_mut(&mut self.rows_ctx);
        match branch {
            Branch::Lit(on, row) => {
                // A line spans rows, and the one entered reports before the one left.
                if on {
                    self.posts.lit_row = row;
                } else if self.posts.lit_row != row || ctx.lit.as_ref() != Some(&id) {
                    return;
                }
                ctx.lit = on.then_some(id);
                return cx.notify();
            }
            Branch::Close => {
                self.posts.folding.closed.insert(id);
                ctx.lit = None;
            }
            Branch::Open => {
                self.posts.folding.closed.remove(&id);
            }
            Branch::More => {
                self.posts.folding.opened.insert(id);
            }
        }
        self.posts.rev += 1;
        cx.notify();
    }

    fn open_poll(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(c) = self.posts.compose.as_ref() else { return };
        let (channel, draft) = (c.channel.clone(), c.poll.clone());
        let labels = draft.as_ref().map(|d| d.labels.clone()).unwrap_or_default();
        let question = cx.new(crate::pollcompose::question_input);
        let answers: Vec<Entity<TextInput>> = (0..labels.len().max(2))
            .map(|i| {
                let input = cx.new(|cx| crate::pollcompose::answer_input(i + 1, cx));
                if let Some(l) = labels.get(i) {
                    input.update(cx, |input, cx| input.set_text(l, cx));
                }
                self.watch_answer(&input, window, cx);
                input
            })
            .collect();
        window.focus(&answers[0].focus_handle(cx), cx);
        window.request_virtual_keyboard();
        self.posts.poll = Some(PollCompose {
            channel,
            question,
            for_post: true,
            answers,
            multi: draft.as_ref().is_some_and(|d| d.multi),
            days: draft.map_or(crate::pollcompose::DEFAULT_DAYS, |d| d.days),
            busy: false,
            error: None,
        });
    }

    fn watch_answer(&mut self, input: &Entity<TextInput>, window: &mut Window, cx: &mut Context<Self>) {
        cx.subscribe_in(input, window, |o, input, _: &crate::composer::SendText, window, cx| {
            let Some(m) = o.posts.poll.as_ref() else { return };
            let next = m.answers.iter().position(|a| a == input).map_or(usize::MAX, |i| i + 1);
            match m.answers.get(next) {
                Some(next) => window.focus(&next.focus_handle(cx), cx),
                None if m.answers.len() < vector_core::polls::MAX_OPTIONS && !input.read(cx).text().trim().is_empty() => o.on_poll(crate::pollcompose::Act::Add, window, cx),
                None => o.on_poll(crate::pollcompose::Act::Submit, window, cx),
            }
        })
        .detach();
        cx.subscribe_in(input, window, |o, _, _: &crate::composer::CancelInput, window, cx| o.on_poll(crate::pollcompose::Act::Close, window, cx)).detach();
        cx.subscribe(input, |o, _, _: &crate::composer::InputChanged, cx| {
            if let Some(m) = o.posts.poll.as_mut() {
                m.error = None;
            }
            cx.notify();
        })
        .detach();
    }

    pub(super) fn on_poll(&mut self, act: crate::pollcompose::Act, window: &mut Window, cx: &mut Context<Self>) {
        use crate::pollcompose::Act as P;
        let Some(m) = self.posts.poll.as_mut() else { return };
        match act {
            P::Close => self.posts.poll = None,
            P::Multi => m.multi = !m.multi,
            P::Days(days) => m.days = days,
            P::Add => {
                if m.answers.len() < vector_core::polls::MAX_OPTIONS {
                    let n = m.answers.len() + 1;
                    let input = cx.new(|cx| crate::pollcompose::answer_input(n, cx));
                    window.focus(&input.focus_handle(cx), cx);
                    self.watch_answer(&input, window, cx);
                    if let Some(m) = self.posts.poll.as_mut() {
                        m.answers.push(input);
                    }
                }
            }
            P::Remove(i) => {
                if m.answers.len() > 2 && i < m.answers.len() {
                    m.answers.remove(i);
                    for (j, a) in m.answers.iter().enumerate().skip(i) {
                        a.update(cx, |a, cx| a.set_placeholder(t::poll_answer_placeholder(j as i64 + 1), cx));
                    }
                }
            }
            P::Submit => {
                if !m.valid(cx) {
                    m.error = Some(t::poll_post_needs_two().to_string());
                } else {
                    let labels = m.labels(cx).into_iter().filter(|l| !l.is_empty()).collect();
                    let draft = crate::pollcompose::Draft { labels, multi: m.multi, days: m.days };
                    if let Some(c) = self.posts.compose.as_mut() {
                        c.poll = Some(draft);
                    }
                    self.posts.poll = None;
                    window.focus(&self.composer.focus_handle(cx), cx);
                    self.sync_submit_empty(cx);
                }
            }
        }
        cx.notify();
    }

    /// What a send from the composer is here: a post, a comment or a plain message. `Err` when
    /// nothing may go: a Forum's feed takes no loose words, and a post may lack what it needs.
    pub(crate) fn thread_for_send(&mut self, cx: &mut Context<Self>) -> Result<Option<Thread>, ()> {
        let Some(chat) = self.chat.clone() else { return Err(()) };
        match self.view_of(&chat, cx) {
            View::Chat => Ok(None),
            View::Post(post) => Ok(Some(Thread::Comment { post })),
            View::Feed => Err(()),
            View::Compose => {
                let ch = super::app().and_then(|a| a.upgrade()).and_then(|a| a.read(cx).overlay_channel(&chat));
                let c = self.posts.compose.as_mut().ok_or(())?;
                let title = c.title.read(cx).text().trim().to_string();
                let error = if title.is_empty() {
                    Some(t::forum_title_needed().to_string())
                } else if crate::forum::title_left(&c.title, cx) < 0 {
                    Some(t::forum_core_title_long(vector_core::community::forum::MAX_TITLE_BYTES).to_string())
                } else if ch.is_some_and(|ch| ch.forum.require_tag && !ch.forum.tags.is_empty()) && c.tags.is_empty() {
                    Some(t::forum_core_pick_tag().to_string())
                } else {
                    None
                };
                if error.is_some() {
                    c.error = error;
                    cx.notify();
                    return Err(());
                }
                Ok(Some(Thread::Post { title, tags: c.tags.clone(), poll: c.poll.as_ref().and_then(crate::pollcompose::Draft::poll) }))
            }
        }
    }

    /// A post went out: back to the feed, where it shows as sending.
    pub(super) fn post_sent(&mut self, title: String, cx: &mut Context<Self>) {
        self.posts.compose = None;
        self.posts.sent = self.chat.clone().map(|c| (c, title));
        self.sync_submit_empty(cx);
    }

    /// Opens the post just sent once the relays have it, while the feed is still up.
    pub(super) fn follow_sent(&mut self, chat: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some((ch, title)) = self.posts.sent.clone().filter(|(c, _)| c == chat) else { return };
        let id = super::app().and_then(|a| a.upgrade()).and_then(|a| a.read(cx).overlay_my_post(&ch, &title));
        if let Some(id) = id {
            self.posts.sent = None;
            cx.defer_in(window, |o, window, cx| o.open_post(id, window, cx));
        }
    }

    pub(super) fn comment_sent(&mut self, post: String, cx: &App) {
        let (Some(chat), Some(app)) = (self.chat.as_deref(), super::app().and_then(|a| a.upgrade())) else { return };
        let held = app.read(cx).overlay_my_comments(chat, &post).into_iter().collect();
        self.posts.commented = Some((post, held, web_time::Instant::now()));
    }

    /// The comment just sent, once it is held.
    fn sent_comment(&mut self, chat: &str, post: &str, cx: &App) -> Option<String> {
        let (of, held, at) = self.posts.commented.as_ref()?;
        if of != post || at.elapsed().as_secs() > 10 {
            self.posts.commented = None;
            return None;
        }
        let app = super::app().and_then(|a| a.upgrade())?;
        app.read(cx).overlay_my_comments(chat, post).into_iter().find(|id| !held.contains(id))
    }

    /// Unfolds what would hide the comment just sent, before the rows are built.
    pub(super) fn unfold_sent(&mut self, chat: &str, post: &str, cx: &App) {
        let Some(id) = self.sent_comment(chat, post, cx) else { return };
        if let Some(app) = super::app().and_then(|a| a.upgrade())
            && app.read(cx).overlay_unfold(chat, post, &id, &mut self.posts.folding)
        {
            self.posts.rev += 1;
        }
    }

    /// Brings the comment just sent into view, at the foot of the page.
    pub(super) fn show_sent(&mut self, chat: &str, post: &str, cx: &mut Context<Self>) {
        let Some(id) = self.sent_comment(chat, post, cx) else { return };
        let Some(ix) = self.chat_ids.iter().position(|i| *i == id) else { return };
        self.posts.commented = None;
        let list = self.chat_list.clone();
        let view = list.viewport_bounds();
        if list.bounds_for_item(ix).is_some_and(|b| b.top() >= view.top() && b.bottom() <= view.bottom()) {
            return;
        }
        list.scroll_to(gpui::ListOffset { item_ix: ix, offset_in_item: px(0.) });
        // Set on the foot once a layout has measured it.
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(32)).await;
            let row = list.bounds_for_item(ix).map_or(px(0.), |b| b.size.height);
            if list.logical_scroll_top().item_ix == ix {
                list.scroll_by(-(list.viewport_bounds().size.height - row).max(px(0.)));
            }
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
    }

    /// A New Post's poll can go without words.
    pub(super) fn post_has_poll(&self) -> bool {
        self.posts.compose.as_ref().is_some_and(|c| c.poll.is_some())
    }

    pub(super) fn forum_on(&self, cx: &mut Context<Self>) -> crate::forum::OnAct {
        let on = self.on_act(cx);
        Rc::new(move |a, w, cx| on(Act::Forum(a), w, cx))
    }

    /// A Forum's posts, under its toolbar.
    pub(super) fn feed(&mut self, chat: &str, slim: bool, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return div().into_any_element() };
        let on = self.forum_on(cx);
        let on_poll: crate::timeline::OnAct = {
            let (me, chat) = (cx.entity().downgrade(), chat.to_string());
            Rc::new(move |id: &str, act, w, cx| {
                // The card under it would open the post.
                cx.stop_propagation();
                let (id, chat) = (id.to_string(), chat.clone());
                me.update(cx, |o, cx| o.row_act(chat, id, act, w, cx)).ok();
            })
        };
        let width = self.posts.width.clone();
        let Some(ch) = app.read(cx).overlay_channel(chat) else { return div().into_any_element() };
        let (newest, filter, cols, seq) = app.read(cx).overlay_feed_order(&ch, width.get());
        let key = (ch.channel_id.clone(), seq, newest, cols, filter.clone());
        if self.posts.rows_key.as_ref() != Some(&key) {
            let rows = app.read(cx).overlay_feed_rows(chat, newest, &filter, cols);
            let top = self.posts.list.logical_scroll_top();
            let same = self.posts.rows_key.as_ref().is_some_and(|k| k.0 == key.0);
            self.posts.list.reset(rows.len());
            if same {
                self.posts.list.scroll_to(top);
            }
            self.posts.rows = Rc::new(rows);
            self.posts.rows_key = Some(key);
        }
        let (bar, list, can_post) = app.read(cx).overlay_feed(&ch, self.posts.list.clone(), self.posts.rows.clone(), width.clone(), slim, on.clone(), on_poll, app.downgrade(), cx.entity().downgrade(), window);
        let pane = cx.entity_id();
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
        let menu = self.posts.sort_open.then(|| self.sort_menu(&ch, cx));
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .relative()
            .child(bar)
            .child(div().relative().flex_1().min_h_0().child(probe).child(list.size_full()).when(slim && can_post, |d| d.child(crate::forum::post_fab(&on))))
            .children(menu)
            .into_any_element()
    }

    fn sort_menu(&self, ch: &crate::data::Channel, cx: &mut Context<Self>) -> AnyElement {
        let Some(app) = super::app().and_then(|a| a.upgrade()) else { return div().into_any_element() };
        let (newest, gallery) = app.read(cx).overlay_feed_look(ch);
        let on = self.on_act(cx);
        let head = |text: SharedString| div().px(px(10.)).pt(px(6.)).pb(px(2.)).text_size(px(11.)).font_weight(gpui::FontWeight::BOLD).text_color(white_a(0.45)).child(text);
        let row = |id: &'static str, label: SharedString, checked: bool, act: Act| {
            let on = on.clone();
            div()
                .id(id)
                .h(px(30.))
                .px(px(10.))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(14.))
                .rounded(px(7.))
                .cursor_pointer()
                .text_size(px(13.5))
                .text_color(c(TEXT))
                .hover(|d| d.bg(white_a(0.08)))
                .on_click(move |_, w, cx| on(act.clone(), w, cx))
                .child(label)
                .child(div().size(px(14.)).when(checked, |d| d.child(gpui::svg().path("icons/check.svg").size(px(14.)).text_color(c(ACCENT)))))
        };
        // Solid: it drops over post text, which shows through glass.
        let card = super::glass(div(), 12.)
            .bg(c(0x1a1a1e))
            .id("overlay-forum-sort")
            .occlude()
            .absolute()
            .top(px(48.))
            .left(px(12.))
            .w(px(220.))
            .p(px(6.))
            .flex()
            .flex_col()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(head(t::forum_sort_by()))
            .child(row("ov-sort-active", t::forum_sort_active(), !newest, Act::ForumSort(false)))
            .child(row("ov-sort-newest", t::forum_sort_newest(), newest, Act::ForumSort(true)))
            .child(head(t::forum_view_as()))
            .child(row("ov-view-list", t::forum_layout_list(), !gallery, Act::ForumLayout(false)))
            .child(row("ov-view-gallery", t::forum_layout_gallery(), gallery, Act::ForumLayout(true)));
        let shut = on.clone();
        div()
            .id("overlay-forum-sort-shade")
            .absolute()
            .inset_0()
            .occlude()
            .on_click(move |_, w, cx| shut(Act::Forum(crate::forum::Act::SortMenu(gpui::Point::default())), w, cx))
            .child(card)
            .into_any_element()
    }

    /// The New Post pane, over the composer that takes the post's words.
    pub(super) fn compose_pane(&mut self, chat: &str, slim: bool, cx: &mut Context<Self>) -> AnyElement {
        let on = self.forum_on(cx);
        let ch = super::app().and_then(|a| a.upgrade()).and_then(|a| a.read(cx).overlay_channel(chat));
        let (Some(ch), Some(m)) = (ch, self.posts.compose.as_ref()) else { return div().into_any_element() };
        div().flex_1().min_h_0().flex().flex_col().child(crate::forum::compose_view(m, &ch, slim, &on, cx)).into_any_element()
    }

    pub(super) fn poll_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let m = self.posts.poll.as_ref()?;
        let me = cx.entity().downgrade();
        let on: crate::pollcompose::OnAct = Rc::new(move |act, window, cx| {
            me.update(cx, |o, cx| o.on_poll(act, window, cx)).ok();
        });
        Some(crate::pollcompose::view(m, &on, cx).into_any_element())
    }

    /// Words with nowhere to go yet: said over the game.
    pub(super) fn say(&mut self, title: SharedString, cx: &mut Context<Self>) {
        self.push_toast(Toast { key: toast_key(), npub: None, title, body: SharedString::default(), chat: None, msg: None, direct: true, kind: ToastKind::Info, at: Instant::now(), file: None }, cx);
    }

    /// The rows the open chat's panel lists, and what its posts and threads add to them.
    pub(super) fn sync_chat_rows(&mut self, chat: &str, post: Option<&str>, slim: bool, cx: &mut Context<Self>) -> Option<(Vec<Row>, Vec<String>, RowCtx)> {
        let app = super::app().and_then(|a| a.upgrade())?;
        if let Some((page, read)) = self.posts.resume.take_if(|(p, _)| post == Some(p.as_str())) {
            self.posts.land = app.read(cx).overlay_resume(chat, &page, read, &mut self.posts.folding);
            self.posts.rev += 1;
        }
        let sig = app.read(cx).overlay_chat_sig(chat, post, self.posts.rev, slim);
        if self.chat_built && self.chat_sig == sig {
            return None;
        }
        self.chat_sig = sig;
        Some(app.read(cx).overlay_rows(chat, post, &mut self.posts.folding, slim))
    }
}

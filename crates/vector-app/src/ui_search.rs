//! Message search's lifecycle: opened from the keyboard or a chat header, the corpus read in
//! the background, each keystroke a fresh scan, and a result opened where it was said.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AnyElement, AppContext as _, Context, Focusable as _, IntoElement as _, SharedString, StatefulInteractiveElement as _, Window, px};
use vector_core::search::Has;

use super::VectorApp;
use crate::backend;
use crate::composer::{CancelInput, Edge, InputChanged, Nav, TextInput};
use crate::rangepick::{PickAct, Picked, RangePick};
use crate::search::{Act, Directory, Pin, Search, Strip, Suggest, Thumb};
use std::sync::atomic::{AtomicU32, Ordering};
use vector_core::search::Corpus;
use crate::t;

impl VectorApp {
    /// Opens search over every chat, or over the open one when `here`.
    pub(super) fn open_search(&mut self, here: bool, window: &mut Window, cx: &mut Context<Self>) {
        let dir = Directory::read(&self.store.borrow(), self.open.as_deref());
        // Not looked up in `dir`: a chat it leaves out (a new or blocked DM) is still the scope.
        let scope = self.open.clone().filter(|_| here);
        // A slim window's list docks search in its header; over a chat it fills the window.
        let docked = self.is_slim && scope.is_none() && self.open.is_none() && self.community.is_none();
        if let Some(s) = self.search.as_mut() {
            if s.closing {
                s.closing = false;
                s.shown.go(1.);
                cx.notify();
            }
            let focus = s.input.focus_handle(cx);
            window.focus(&focus, cx);
            window.request_virtual_keyboard();
            if scope.is_none() {
                return;
            }
        }
        let look = if docked {
            // The header field's own type, so the field reads as the same one.
            crate::composer::Look {
                family: crate::theme::INTER,
                weight: gpui::FontWeight::NORMAL,
                size: px(15.),
                line_height: px(24.),
                color: crate::theme::c(0xffffff),
                placeholder: crate::theme::white_a(0.55),
                ..Default::default()
            }
        } else {
            crate::composer::Look {
                size: gpui::px(17.),
                ..crate::kit::field_look()
            }
        };
        let input = cx.new(|cx| {
            let mut i = TextInput::new(SharedString::default(), cx)
                .with_look(look)
                .edges();
            i.set_nav(true);
            i
        });
        cx.subscribe_in(&input, window, |app, _, _: &InputChanged, _, cx| app.search_changed(cx)).detach();
        cx.subscribe_in(&input, window, |app, _, nav: &Nav, window, cx| {
            let Some(s) = app.search.as_mut() else { return };
            match nav {
                Nav::Up => s.step(false),
                Nav::Down => s.step(true),
                Nav::Pick => {
                    let sel = s.sel;
                    let act = if s.showing_suggestions() { Act::Suggest(sel) } else { Act::Pick(sel) };
                    return app.on_search(act, window, cx);
                }
                Nav::Close => return app.search_escape(window, cx),
            }
            cx.notify();
        })
        .detach();
        cx.subscribe_in(&input, window, |app, _, _: &CancelInput, window, cx| app.search_escape(window, cx)).detach();
        // Backspace in an empty field takes the last picked filter off.
        cx.subscribe_in(&input, window, |app, _, edge: &Edge, window, cx| {
            if *edge == Edge::Empty
                && let Some(n) = app.search.as_ref().map(|s| s.pins.len())
                && n > 0
            {
                app.on_search(Act::Unpin(n - 1), window, cx);
            }
        })
        .detach();
        window.focus(&input.focus_handle(cx), cx);
        window.request_virtual_keyboard();
        let reuse = self.search.as_mut().and_then(|s| s.corpus.take());
        let mut search = Search::new(input, dir);
        if let Some(c) = scope {
            search.pins.push(Pin::In(c.to_string()));
        }
        if docked {
            search.docked = true;
            search.shown = crate::pull::Eased::at(0.);
            search.shown.go(1.);
        }
        self.search = Some(search);
        self.close_popups(cx);
        match reuse {
            Some(corpus) => self.search_loaded(corpus, cx),
            None => self.search_load(cx),
        }
        self.search_changed(cx);
    }

    /// Docked search, once eased out of sight, goes: before anything draws, so the header that
    /// held its field draws its own again in the same frame.
    pub(super) fn search_settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(s) = self.search.as_mut().filter(|s| s.docked && s.closing)
            && s.shown.get(window) <= 0.
        {
            self.search = None;
            self.release_search_thumbs(window, cx);
        }
    }

    /// Empties the field, keeping the filters picked.
    pub(super) fn search_clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.search.as_ref().map(|s| s.input.clone()) else { return };
        input.update(cx, |i, cx| i.clear(window, cx));
        window.focus(&input.focus_handle(cx), cx);
        self.search_changed(cx);
    }

    /// Escape closes the calendar first, then the panel.
    pub(super) fn search_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(s) = self.search.as_mut().filter(|s| s.calendar.is_some()) {
            s.calendar = None;
            return self.search_changed(cx);
        }
        self.on_search(Act::Close, window, cx)
    }

    /// Reads the messages into a corpus off the UI thread, one at a time so their plaintext is
    /// never held twice, with `progress` (ten-thousandths) telling how far it is.
    fn read_corpus(&self, progress: Arc<AtomicU32>) -> Option<futures::channel::oneshot::Receiver<Result<Arc<Corpus>, String>>> {
        if !self.live {
            return None;
        }
        let builder = crate::search::Builder::new(&self.store.borrow());
        Some(backend::run(async move {
            let mut builder = builder;
            let tell = |p: f32| progress.store((p * 10_000.) as u32, Ordering::Relaxed);
            vector_core::search::load_into(&tell, |r| builder.push(r))?;
            Ok::<_, String>(Arc::new(builder.finish()))
        }))
    }

    fn search_load(&mut self, cx: &mut Context<Self>) {
        let Some(progress) = self.search.as_ref().map(|s| s.progress.clone()) else { return };
        let Some(rx) = self.read_corpus(progress) else {
            let corpus = Arc::new(crate::search::fixture_corpus(&self.store.borrow()));
            return self.search_loaded(corpus, cx);
        };
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| match res {
                Ok(Ok(corpus)) => this.search_loaded(corpus, cx),
                Ok(Err(e)) => this.show_toast(&e, cx),
                Err(_) => {}
            })
            .ok();
        })
        .detach();
    }

    fn search_loaded(&mut self, corpus: Arc<Corpus>, cx: &mut Context<Self>) {
        if let Some(s) = self.search.as_mut() {
            s.corpus = Some(corpus);
        }
        self.search_changed(cx);
    }

    fn search_changed(&mut self, cx: &mut Context<Self>) {
        let now = self.store.borrow().now_ms();
        let Some(s) = self.search.as_mut() else { return };
        let (text, caret) = {
            let i = s.input.read(cx);
            (i.text().to_string(), i.caret())
        };
        s.refresh(&text, caret, now);
        let placeholder = crate::search::placeholder(&s.pins, &s.dir, s.docked);
        s.input.update(cx, |i, cx| i.set_placeholder(placeholder, cx));
        s.all_places = false;
        s.places = if s.docked && s.pins.is_empty() && s.parsed.tokens.is_empty() {
            crate::search::rank_places(super::slim_ops::slim_places(&self.store.borrow()), &s.parsed.words)
        } else {
            Vec::new()
        };
        cx.notify();
    }

    pub(super) fn on_search(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let Some(s) = self.search.as_mut() else { return };
        match act {
            Act::Close if s.docked => {
                // Eased away under the header; the panel goes once it is out of sight.
                s.closing = true;
                s.shown.go(0.);
                window.blur(cx);
            }
            Act::Close => {
                // The plaintext corpus goes with the panel.
                self.search = None;
                self.release_search_thumbs(window, cx);
                window.focus(&self.input.read(cx).focus_handle(cx), cx);
            }
            Act::Hover(i) => {
                if s.sel == i {
                    return;
                }
                s.sel = i;
            }
            Act::Sort => {
                s.oldest = !s.oldest;
                return self.search_changed(cx);
            }
            Act::Suggest(i) => {
                let Some(sg) = s.suggest.get(i).cloned() else { return };
                let range = s.suggest_at.clone();
                let input = s.input.clone();
                match sg {
                    Suggest::Dates => {
                        input.update(cx, |inp, cx| inp.replace(range, "", window, cx));
                        let now = self.store.borrow().now_ms();
                        if let Some(s) = self.search.as_mut() {
                            s.calendar = Some(calendar(s.days(), now, self.is_slim));
                        }
                    }
                    Suggest::Value { pin: Some(pin), .. } => {
                        s.pin(pin);
                        input.update(cx, |inp, cx| inp.replace(range, "", window, cx));
                    }
                    sg => input.update(cx, |inp, cx| inp.replace(range, &crate::search::completion(&sg), window, cx)),
                }
                window.focus(&input.focus_handle(cx), cx);
                return self.search_changed(cx);
            }
            Act::Unfilter(range) => {
                let input = s.input.clone();
                input.update(cx, |inp, cx| {
                    let text = inp.text().to_string();
                    let end = text[range.end..].find(|c: char| !c.is_whitespace()).map_or(text.len(), |n| range.end + n);
                    inp.replace(range.start..end, "", window, cx);
                });
                let focus = input.focus_handle(cx);
                window.focus(&focus, cx);
                return self.search_changed(cx);
            }
            Act::Unpin(i) => {
                if i < s.pins.len() {
                    s.pins.remove(i);
                }
                if s.pins.iter().all(|p| !matches!(p, Pin::Days(..))) {
                    s.calendar = None;
                }
                return self.search_changed(cx);
            }
            Act::Key(key) => {
                s.calendar = None;
                let input = s.input.clone();
                input.update(cx, |inp, cx| {
                    let text = inp.text().to_string();
                    let next = crate::search::start_key(&text, key);
                    if next != text {
                        inp.replace(0..text.len(), &next, window, cx);
                    }
                });
                let focus = input.focus_handle(cx);
                window.focus(&focus, cx);
                return self.search_changed(cx);
            }
            Act::Dates => {
                let now = self.store.borrow().now_ms();
                s.calendar = match s.calendar {
                    Some(_) => None,
                    None => Some(calendar(s.days(), now, self.is_slim)),
                };
                return self.search_changed(cx);
            }
            Act::Calendar(pick) => {
                let Some(cal) = s.calendar.as_mut() else { return };
                let shifted = matches!(pick, PickAct::Shift(_));
                match cal.act(pick) {
                    Some(Picked::Span(a, b)) => {
                        s.pin(Pin::Days(a, b));
                        s.calendar = None;
                    }
                    Some(Picked::Cleared) => {
                        s.pins.retain(|p| !matches!(p, Pin::Days(..)));
                        s.calendar = None;
                    }
                    None if shifted => return self.search_changed(cx),
                    None => {}
                }
                if s.calendar.is_none() {
                    let focus = s.input.focus_handle(cx);
                    window.focus(&focus, cx);
                    return self.search_changed(cx);
                }
            }
            Act::View(open) => return self.open_viewer(open, window, cx),
            Act::AllPlaces => s.all_places = true,
            Act::Place(i) => {
                let Some(place) = s.places.get(i).cloned() else { return };
                self.search = None;
                self.release_search_thumbs(window, cx);
                window.blur(cx);
                match place {
                    crate::search::Place::Chat(id) => {
                        self.slim.drawer = false;
                        self.open_chat(SharedString::from(id), window, cx);
                    }
                    crate::search::Place::Community(id) => self.on_community(crate::community::Act::Open(id), window, cx),
                }
            }
            Act::Pick(i) => {
                let Some(hit) = s.found.hits.get(i).cloned() else { return };
                self.search = None;
                self.release_search_thumbs(window, cx);
                self.leave_panes(cx);
                if self.is_slim {
                    self.slim.drawer = false;
                }
                self.open_chat(SharedString::from(hit.chat), window, cx);
                self.jump_or_say(hit.id, t::msg_jump_not_local(), cx);
            }
        }
        cx.notify();
    }

    pub(super) fn search_view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.search_settle(window, cx);
        let thumbs = self.search_thumbs(window, cx);
        // The header eases in a pane of its own: the sheet asks for its own frames too.
        if let Some(s) = self.search.as_mut().filter(|s| s.docked) {
            s.shown.get(window);
        }
        let s = self.search.as_ref()?;
        // The ring turns and fills while the messages are read.
        if s.corpus.is_none() && !s.showing_suggestions() {
            window.request_animation_frame();
        }
        let app = cx.entity().downgrade();
        let on: crate::search::OnAct = Rc::new(move |act, window, cx| {
            app.update(cx, |app, cx| app.on_search(act, window, cx)).ok();
        });
        let vp = window.viewport_size();
        let store = self.store.borrow();
        let docked = s.docked.then(|| {
            let rows = s
                .places
                .iter()
                .take(s.places_shown())
                .enumerate()
                .filter_map(|(i, place)| {
                    let on = on.clone();
                    super::slim_ops::place_row(&store, place).map(|row| row.on_click(move |_, window, cx| on(Act::Place(i), window, cx)).into_any_element())
                })
                .collect();
            (self.slim.header_bottom.get(), f32::from(window.insets().effective().bottom), rows)
        });
        Some(crate::search::view(s, &store, &thumbs, (f32::from(vp.width), f32::from(vp.height)), self.is_slim, docked, cx, &on))
    }

    /// Thumbnails for the media results on screen or near it: only those decode, and a message
    /// no open chat holds is read once for its attachments. Pictures there follow the
    /// auto-download setting, and a streamable video opens only enough for its first frame.
    fn search_thumbs(&mut self, window: &Window, cx: &mut Context<Self>) -> HashMap<usize, Strip> {
        let mut out = HashMap::new();
        let live = self.live;
        let Some(s) = self.search.as_mut() else { return out };
        if s.showing_suggestions() {
            return out;
        }
        let area = s.scroll.bounds();
        let top = area.top() - s.scroll.offset().y - px(400.);
        let bottom = area.bottom() - s.scroll.offset().y + px(400.);
        let scale = window.scale_factor();
        let store = self.store.borrow();
        let mut media = self.media.borrow_mut();
        let mut wanted = Vec::new();
        // Rows are the chats' headers and the results, as the view lays them out.
        let mut row = 0;
        for (i, hit) in s.found.hits.iter().enumerate() {
            if i == 0 || s.found.hits[i - 1].chat != hit.chat {
                row += 1;
            }
            row += 1;
            if !(hit.has.contains(Has::IMAGE) || hit.has.contains(Has::VIDEO)) {
                continue;
            }
            let near = match s.scroll.bounds_for_item(row - 1) {
                Some(b) => b.bottom() > top && b.top() < bottom,
                None => i < 12,
            };
            if !near {
                continue;
            }
            let held = store.chat(&hit.chat).and_then(|c| c.messages.iter().find(|m| m.id == hit.id)).map(|m| &m.attachments);
            let read = s.atts.get(&hit.id).and_then(Option::as_ref);
            let Some(atts) = held.or(read) else {
                if live && !s.atts.contains_key(&hit.id) {
                    s.atts.insert(hit.id.clone(), None);
                    wanted.push((hit.chat.clone(), hit.id.clone()));
                }
                continue;
            };
            let visual: Vec<_> = atts.iter().filter(|a| visual(a)).collect();
            if live && media.auto_download.on && !store.chat(&hit.chat).is_some_and(|c| store.is_request(c)) {
                for a in visual.iter().take(crate::search::THUMBS) {
                    fetch(&mut media, &hit.chat, &hit.id, a);
                }
            }
            let thumbs: Vec<Thumb> = visual.iter().take(crate::search::THUMBS).filter_map(|a| thumb(&mut media, &store.media_root, a, scale)).collect();
            if !thumbs.is_empty() {
                out.insert(i, Strip { more: visual.len() - thumbs.len(), thumbs });
            }
        }
        drop((store, media));
        for (_, id) in wanted {
            self.search_read_atts(id, cx);
        }
        // No chat need be open behind the panel to start what its rows asked for.
        let (media, app) = (self.media.clone(), cx.entity().downgrade());
        cx.defer(move |cx| {
            crate::media::pump(&media, app.clone(), live, cx);
            Self::start_row_work(&media, &app, live, cx);
        });
        out
    }

    fn search_read_atts(&mut self, id: String, cx: &mut Context<Self>) {
        let msg = id.clone();
        let rx = backend::run(async move { backend::messaging::attachments_of(&msg).await });
        cx.spawn(async move |this, cx| {
            let Ok(atts) = rx.await else { return };
            this.update(cx, |this, cx| {
                if let Some(s) = this.search.as_mut() {
                    s.atts.insert(id, Some(atts));
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// A download ended: a result's row reads its file's new state.
    pub(super) fn search_refetched(&mut self, msg_id: &str, cx: &mut Context<Self>) {
        if self.search.as_ref().is_some_and(|s| s.atts.contains_key(msg_id)) {
            self.search_read_atts(msg_id.to_string(), cx);
        }
    }

    /// The attachment of a search result read for its row.
    pub(super) fn search_attachment(&self, msg_id: &str, att_id: &str) -> Option<vector_core::types::Attachment> {
        self.search.as_ref()?.atts.get(msg_id)?.as_ref()?.iter().find(|a| a.id == att_id).cloned()
    }

    /// The member pane's field changed: members filter as before, messages scan the Community.
    pub(super) fn pane_find_changed(&mut self, cx: &mut Context<Self>) {
        let now = self.store.borrow().now_ms();
        let Some(v) = self.community.as_mut() else { return };
        let (text, caret) = {
            let i = v.search.read(cx);
            (i.text().to_string(), i.caret())
        };
        if text.trim().is_empty() {
            // Read afresh on the next search, so it sees what arrived meanwhile.
            v.find.corpus = None;
            v.find.loading = false;
            v.find.refresh(&text, caret, now);
            return cx.notify();
        }
        if v.find.corpus.is_none() && !v.find.loading {
            let store = self.store.borrow();
            if let Some(com) = store.community(&v.id) {
                let people = v.members.iter().chain(v.unlisted.keys()).cloned();
                v.find.dir = Directory::community(&store, com, people);
                v.find.scope = crate::search::within(com.channels.iter().filter(|c| c.visible()).map(|c| c.channel_id.clone()).collect());
            }
            drop(store);
            v.find.loading = true;
            let id = v.id.clone();
            self.pane_find_load(id, cx);
        }
        let Some(v) = self.community.as_mut() else { return };
        v.find.refresh(&text, caret, now);
        cx.notify();
    }

    fn pane_find_load(&mut self, id: String, cx: &mut Context<Self>) {
        let done = move |this: &mut Self, corpus: Arc<Corpus>, cx: &mut Context<Self>| {
            if let Some(v) = this.community.as_mut().filter(|v| v.id == id && v.find.loading) {
                v.find.corpus = Some(corpus);
                v.find.loading = false;
                this.pane_find_changed(cx);
            }
        };
        let progress = self.community.as_ref().map(|v| v.find.progress.clone()).unwrap_or_default();
        progress.store(0, Ordering::Relaxed);
        let Some(rx) = self.read_corpus(progress) else {
            let corpus = Arc::new(crate::search::fixture_corpus(&self.store.borrow()));
            return done(self, corpus, cx);
        };
        cx.spawn(async move |this, cx| {
            let res = rx.await;
            this.update(cx, |this, cx| match res {
                Ok(Ok(corpus)) => done(this, corpus, cx),
                Ok(Err(e)) => {
                    if let Some(v) = this.community.as_mut() {
                        v.find.loading = false;
                    }
                    this.show_toast(&e, cx)
                }
                Err(_) => {}
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn pane_find_nav(&mut self, nav: &Nav, window: &mut Window, cx: &mut Context<Self>) {
        let Some(v) = self.community.as_mut() else { return };
        if v.search.read(cx).text().trim().is_empty() {
            return;
        }
        match nav {
            Nav::Up => v.find.step(false),
            Nav::Down => v.find.step(true),
            Nav::Pick => {
                let act = if v.find.showing_suggestions() { Act::Suggest(v.find.sel) } else { Act::Pick(v.find.sel) };
                return self.on_pane_find(act, window, cx);
            }
            Nav::Close => return self.on_pane_find(Act::Close, window, cx),
        }
        cx.notify();
    }

    pub(super) fn on_pane_find(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        let Some(v) = self.community.as_mut() else { return };
        let input = v.search.clone();
        match act {
            Act::Close => input.update(cx, |i, cx| i.set_text("", cx)),
            Act::Hover(i) => {
                if v.find.sel == i {
                    return;
                }
                v.find.sel = i;
                return cx.notify();
            }
            Act::Suggest(i) => {
                let Some(sg) = v.find.suggest.get(i).cloned().filter(|sg| *sg != Suggest::Dates) else { return };
                let range = v.find.suggest_at.clone();
                input.update(cx, |inp, cx| inp.replace(range, &crate::search::completion(&sg), window, cx));
                window.focus(&input.focus_handle(cx), cx);
            }
            Act::Pick(i) => {
                let Some(hit) = v.find.found.hits.get(i).cloned() else { return };
                if self.is_slim {
                    self.slim.details = None;
                }
                self.open_channel(hit.chat, window, cx);
                self.jump_or_say(hit.id, t::msg_jump_not_local(), cx);
                return cx.notify();
            }
            Act::View(open) => return self.open_viewer(open, window, cx),
            Act::Sort | Act::Unfilter(_) | Act::Key(_) | Act::Dates | Act::Calendar(_) | Act::Unpin(_) | Act::AllPlaces | Act::Place(_) => {}
        }
        self.pane_find_changed(cx);
    }
}

/// A result's attachment as a thumbnail: a downloaded picture decoded small, a video's first
/// frame once probed, else the picture's blur. A file not downloaded stays so.
impl VectorApp {
    /// The panel's thumbnails off the GPU soon after it closes: nothing else draws them. The
    /// sweep waits for a frame without them, as one still on screen is kept.
    fn release_search_thumbs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.media.borrow_mut().let_go(THUMB_KEY);
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(std::time::Duration::from_millis(500)).await;
            this.update_in(cx, |this, window, cx| this.sweep_pictures(false, window, cx)).ok();
        })
        .detach();
    }
}

/// Search's own cache keys: the timeline decodes the same pictures at its own size.
const THUMB_KEY: &str = "search\u{0}";

fn visual(att: &vector_core::types::Attachment) -> bool {
    let ext = att.extension.to_ascii_lowercase();
    crate::formats::picture(&ext) || crate::video::EXTENSIONS.contains(&ext.as_str())
}

/// What a result's row fetches on sight: a picture within the auto-download limit, or a
/// streamable video's head. A whole video is never fetched for its first frame.
fn fetch(media: &mut crate::media::Media, chat: &str, msg: &str, att: &vector_core::types::Attachment) {
    let ext = att.extension.to_ascii_lowercase();
    let here = att.downloaded || resident(att).is_some();
    if here {
        media.auto_arrived(&att.id);
    } else if media.failed.contains_key(&att.id) {
    } else if crate::video::EXTENSIONS.contains(&ext.as_str()) {
        if crate::attachments::streamable(att) && !media.clips.contains_key(&att.id) {
            media.clips.insert(att.id.clone(), crate::media::Streaming::Opening);
            media.clip_queue.push((chat.to_string(), msg.to_string(), att.id.clone(), false));
        }
    } else if att.size > 0 && att.size <= media.auto_download.limit {
        media.want_auto(chat, msg, &att.id);
    }
}

fn resident(att: &vector_core::types::Attachment) -> Option<[u8; 32]> {
    vector_core::simd::hex::hex_to_bytes_32_checked(&att.id).filter(|h| vector_core::media::resident(h))
}

fn thumb(media: &mut crate::media::Media, root: &std::path::Path, att: &vector_core::types::Attachment, scale: f32) -> Option<Thumb> {
    use crate::media::{Slot, Source};
    let ext = att.extension.to_ascii_lowercase();
    let picture = crate::formats::picture(&ext);
    let video = crate::video::EXTENSIONS.contains(&ext.as_str());
    if !picture && !video {
        return None;
    }
    let source = match resident(att) {
        Some(h) => Some(Source::Held(h)),
        None => crate::attachments::local_source(att, root),
    };
    let device = |w: f32, h: f32| (((w * scale).ceil() as u32).max(1), ((h * scale).ceil() as u32).max(1));
    let veiled = crate::attachments::veiled(media, att);
    let blur = |media: &mut crate::media::Media| {
        let meta = att.img_meta.as_ref().filter(|m| !m.thumbhash.is_empty()).or_else(|| media.first_frames.get(&att.id))?.clone();
        let (w, h) = (meta.width.max(1), meta.height.max(1));
        let image = media.thumb(&meta.thumbhash)?;
        Some(Thumb { image, w, h, open: None, video, veiled })
    };
    if veiled {
        return blur(media);
    }
    if video {
        let input = match source {
            Some(Source::Held(h)) => Some(crate::audio::AudioInputSpec::Held(h)),
            Some(Source::File(p)) => Some(crate::audio::AudioInputSpec::File(p)),
            None => media.clips.get(&att.id).and_then(|s| s.ready()).cloned().map(crate::audio::AudioInputSpec::Stream),
        };
        if let Some(input) = input {
            media.videos.want_probe(&att.id, &input, (crate::video::MAX_W, crate::video::MAX_H));
        }
        // A frame already read, by this panel or the chat, shows whatever the file's state.
        let held = media.videos.clip(&att.id).and_then(|c| Some((c.info.clone()?, c.picture())));
        if let Some((i, picture)) = held
            && let Some(image) = i.poster.clone().or(picture)
        {
            return Some(Thumb { image, w: i.w, h: i.h, open: None, video: true, veiled });
        }
        return blur(media);
    }
    let Some(source) = source else { return blur(media) };
    let (hash, path) = match &source {
        Source::Held(h) => (Some(*h), None),
        Source::File(p) => (None, Some(p.clone())),
    };
    // Shown cropped to cover its box, so decode large enough to fill it both ways.
    let fill = match att.img_meta.as_ref().filter(|m| m.width > 0 && m.height > 0) {
        Some(m) => {
            let a = m.width as f32 / m.height as f32;
            let shown = (crate::search::THUMB_H * a).clamp(crate::search::THUMB_W.0, crate::search::THUMB_W.1);
            device((crate::search::THUMB_H * a).max(shown).min(4096.), (shown / a).max(crate::search::THUMB_H).min(4096.))
        }
        None => device(crate::search::THUMB_W.1, crate::search::THUMB_H),
    };
    match media.still(&format!("{THUMB_KEY}{}", att.id), source, &ext, fill) {
        Slot::Ready { image, w, h } => Some(Thumb {
            open: Some(crate::viewer::Open {
                image: image.clone(),
                w,
                h,
                full: Some(crate::viewer::Full { hash, path, ext, url: None }),
            }),
            image,
            w,
            h,
            video: false,
            veiled,
        }),
        _ => blur(media),
    }
}

/// The date picker, opened on the days already picked or on this month; days ahead can't be
/// picked.
fn calendar(span: Option<(chrono::NaiveDate, chrono::NaiveDate)>, now_ms: u64, slim: bool) -> RangePick {
    let today = crate::data::local(now_ms).date_naive();
    let mut cal = RangePick::new(today, span, Search::months(slim));
    cal.last = Some(today);
    cal
}

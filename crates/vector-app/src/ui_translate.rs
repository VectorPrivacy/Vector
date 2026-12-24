//! Message translation from the timeline: the menu's Translate, the card's buttons, and the
//! jobs they start on the translation worker and the network.

use gpui::Context;

use super::{Mode, VectorApp};
use crate::backend;
use crate::data::Row;
use crate::translation::{Act, Job};

/// Who sent `m`: a DM's messages may not name their sender.
fn sender<'a>(chat: &'a vector_core::chat::SerializableChat, m: &'a vector_core::Message) -> Option<&'a str> {
    m.npub.as_deref().or((chat.chat_type == vector_core::ChatType::DirectMessage).then_some(chat.id.as_str()))
}

/// What `who` writes in your DM with them, newest first: the language mix detection leans on.
/// None without a DM.
fn writer_of(store: &crate::data::Store, who: &str) -> vector_translate::Writer {
    const WRITER: usize = 40;
    let Some(dm) = store.chat(who).filter(|c| c.chat_type == vector_core::ChatType::DirectMessage) else { return Default::default() };
    std::sync::Arc::new(
        dm.messages
            .iter()
            .rev()
            .filter(|m| !m.mine && !m.content.trim().is_empty())
            .take(WRITER)
            .map(|m| m.content.clone())
            .collect(),
    )
}

impl VectorApp {
    pub(crate) fn translate_act(&mut self, id: &str, act: Act, cx: &mut Context<Self>) {
        let job = match act {
            Act::Toggle => {
                let (streak, writer) = self.translate_streak(id);
                let to = backend::translate::target();
                let mut tr = self.translations.borrow_mut();
                let show = !(tr.shown(id) || tr.preview_shown(id));
                let mut jobs = Vec::new();
                for (m, text) in &streak {
                    if tr.shown(m) != show {
                        jobs.extend(tr.toggle(m, text, &writer, to.clone()));
                    }
                }
                drop(tr);
                for job in jobs {
                    self.translate_job(job, cx);
                }
                self.preview_toggle(id, show, cx);
                None
            }
            Act::Flip => {
                self.translations.borrow_mut().flip(id);
                None
            }
            Act::Download => self.translations.borrow_mut().download(id),
            Act::Retry => self.translations.borrow_mut().retry(id),
        };
        if let Some(job) = job {
            self.translate_job(job, cx);
        }
        self.translate_tick(cx);
        crate::pane::notify(&self.panes.timeline, cx);
    }

    /// Translate on a voice note's transcript: its sentences, in the language Whisper heard,
    /// through the same engines as text. The translation is kept with the transcript.
    pub(crate) fn voice_translate_act(&mut self, att: &str, act: Act, cx: &mut Context<Self>) {
        let id = crate::translation::voice_key(att);
        let job = match act {
            Act::Toggle => {
                let media = self.media.borrow();
                let Some(crate::transcript::Phase::Ready { sections, language, .. }) = media.audio.transcripts.get(att).map(|t| &t.phase) else { return };
                let text = crate::transcript::source(sections);
                let from = vector_translate::model_lang(language, &text);
                drop(media);
                self.translations.borrow_mut().toggle_voice(&id, &text, from, backend::translate::target())
            }
            Act::Flip => {
                self.translations.borrow_mut().flip(&id);
                None
            }
            Act::Download => self.translations.borrow_mut().download(&id),
            Act::Retry => self.translations.borrow_mut().retry(&id),
        };
        if let Some(job) = job {
            self.translate_job(job, cx);
        }
        self.translate_tick(cx);
        crate::pane::notify(&self.panes.timeline, cx);
        cx.notify();
    }

    /// Someone else's bio and status on screen: each read once by the detector, again only when
    /// it changes, so only text in another language is offered for translation.
    pub(super) fn profile_text_watch(&self, store: &crate::data::Store, npub: &str, cx: &mut Context<Self>) {
        use crate::translation::Field;
        if npub == store.my_npub || !backend::translate::has_lid() {
            return;
        }
        let Some(t) = backend::translate::translator() else { return };
        let Some(p) = store.profiles.get(npub) else { return };
        let to = backend::translate::target();
        let mut writer = None;
        for field in [Field::Bio, Field::Status] {
            let raw = field.raw(npub, p);
            let raw = &*raw;
            if self.translations.borrow().offer_read(field, npub, raw, &to) {
                continue;
            }
            let text = field.text(npub, p);
            self.translations.borrow_mut().offer_detect(field, npub, raw, &text, &to);
            if !vector_translate::has_words(&text) {
                continue;
            }
            let writer = writer.get_or_insert_with(|| writer_of(store, npub)).clone();
            let (tx, rx) = futures::channel::oneshot::channel();
            t.detect(text.clone(), writer, Box::new(move |d| {
                let _ = tx.send(d);
            }));
            let (to, npub) = (to.clone(), npub.to_string());
            cx.spawn(async move |this, cx| {
                let Ok(got) = rx.await else { return };
                this.update(cx, |this, cx| {
                    this.translations.borrow_mut().offer_detected(field, &npub, &text, &got, &to);
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }
    }

    /// The pill after a profile's bio or status: translate it, flip it, or fetch what it needs.
    pub(crate) fn profile_translate_act(&mut self, npub: &str, field: crate::translation::Field, act: Act, cx: &mut Context<Self>) {
        let id = field.key(npub);
        let job = match act {
            Act::Toggle => {
                let store = self.store.borrow();
                let Some(text) = store.profiles.get(npub).map(|p| field.text(npub, p)) else { return };
                let writer = writer_of(&store, npub);
                drop(store);
                self.translations.borrow_mut().toggle(&id, &text, &writer, backend::translate::target())
            }
            Act::Flip => {
                self.translations.borrow_mut().flip(&id);
                None
            }
            Act::Download => self.translations.borrow_mut().download(&id),
            Act::Retry => self.translations.borrow_mut().retry(&id),
        };
        if let Some(job) = job {
            self.translate_job(job, cx);
        }
        self.translate_tick(cx);
        cx.notify();
    }

    /// A message's preview title and description, as translation sees them.
    pub(crate) fn preview_texts(&self, id: &str) -> Option<(String, String)> {
        let store = self.store.borrow();
        let find = |c: &str| store.chat(c).filter(|c| c.messages.iter().any(|m| m.id == id));
        let chat = self.open.as_deref().and_then(find).or_else(|| self.popout.item.as_ref().and_then(|i| find(&i.chat)))?;
        let meta = chat.messages.iter().find(|m| m.id == id)?.preview_metadata.as_ref()?;
        Some(crate::linkcard::texts(meta))
    }

    /// Shows or hides a preview's translation; showing starts only where it read as foreign.
    fn preview_toggle(&mut self, id: &str, show: bool, cx: &mut Context<Self>) {
        use crate::translation::Pv;
        let Some((title, desc)) = self.preview_texts(id) else { return };
        let to = backend::translate::target();
        let mut tr = self.translations.borrow_mut();
        if show && !(tr.preview_foreign(id) || !backend::translate::has_lid()) {
            return;
        }
        let mut jobs = Vec::new();
        for (pv, text) in [(Pv::Title, &title), (Pv::Desc, &desc)] {
            let key = pv.key(id);
            if vector_translate::has_words(text) && tr.shown(&key) != show {
                jobs.extend(tr.toggle(&key, text, &Default::default(), to.clone()));
            }
        }
        drop(tr);
        for job in jobs {
            self.translate_job(job, cx);
        }
        self.translate_tick(cx);
        crate::pane::notify(&self.panes.timeline, cx);
    }

    /// A web preview's Translate, its tag's Flip, Get and Retry: on its title and description.
    pub(crate) fn preview_translate_act(&mut self, id: &str, act: Act, cx: &mut Context<Self>) {
        use crate::translation::Pv;
        let mut jobs = Vec::new();
        match act {
            Act::Toggle => {
                let show = !self.translations.borrow().preview_shown(id);
                self.preview_toggle(id, show, cx);
                return;
            }
            Act::Flip => {
                let mut tr = self.translations.borrow_mut();
                for pv in Pv::BOTH {
                    tr.flip(&pv.key(id));
                }
            }
            Act::Download => {
                let mut tr = self.translations.borrow_mut();
                jobs.extend(Pv::BOTH.iter().filter_map(|pv| tr.download(&pv.key(id))));
            }
            Act::Retry => {
                let mut tr = self.translations.borrow_mut();
                jobs.extend(Pv::BOTH.iter().filter_map(|pv| tr.retry(&pv.key(id))));
            }
        }
        for job in jobs {
            self.translate_job(job, cx);
        }
        self.translate_tick(cx);
        crate::pane::notify(&self.panes.timeline, cx);
    }

    /// Web preview cards on screen: each read once by the detector, so the menu offers Translate
    /// only where a title or description is in another language.
    pub(super) fn preview_watch(&mut self, reads: Vec<(String, String, String)>, cx: &mut Context<Self>) {
        use crate::translation::Pv;
        let Some(t) = backend::translate::translator() else { return };
        if !backend::translate::has_lid() {
            return;
        }
        let to = backend::translate::target();
        for (id, title, desc) in reads {
            if self.translations.borrow().preview_read(&id, &title, &desc, &to) {
                continue;
            }
            self.translations.borrow_mut().preview_detect(&id, &title, &desc, &to);
            for (pv, text) in [(Pv::Title, title), (Pv::Desc, desc)] {
                if !vector_translate::has_words(&text) {
                    continue;
                }
                let (tx, rx) = futures::channel::oneshot::channel();
                t.detect(text.clone(), Default::default(), Box::new(move |d| {
                    let _ = tx.send(d);
                }));
                let (to, id) = (to.clone(), id.clone());
                cx.spawn(async move |this, cx| {
                    let Ok(got) = rx.await else { return };
                    this.update(cx, |this, _| {
                        this.translations.borrow_mut().preview_detected(&id, pv, &text, &got, &to);
                    })
                    .ok();
                })
                .detach();
            }
        }
    }

    /// Redraws what shows translations: the timeline, and an open profile's bio and status.
    fn translate_redraw(&self, cx: &mut Context<Self>) {
        crate::pane::notify(&self.panes.timeline, cx);
        if self.profile.is_some() || self.mini_profile.is_some() {
            cx.notify();
        }
    }

    /// The run of messages `id` sits in, as the timeline groups them (one sender, close
    /// together), with their text; and that sender's language mix, from your DM with them.
    fn translate_streak(&self, id: &str) -> (Vec<(String, String)>, vector_translate::Writer) {
        let store = self.store.borrow();
        let find = |c: &str| store.chat(c).filter(|c| c.messages.iter().any(|m| m.id == id));
        let Some(chat) = self.open.as_deref().and_then(find).or_else(|| self.popout.item.as_ref().and_then(|i| find(&i.chat))) else {
            return (Vec::new(), Default::default());
        };
        let ms = &chat.messages;
        let Some(at) = ms.iter().position(|m| m.id == id) else { return (Vec::new(), Default::default()) };
        let mut lo = at;
        while lo > 0 && crate::data::collapses(&ms[lo - 1], &ms[lo]) {
            lo -= 1;
        }
        let mut hi = at;
        while hi + 1 < ms.len() && crate::data::collapses(&ms[hi], &ms[hi + 1]) {
            hi += 1;
        }
        let streak: Vec<(String, String)> = ms[lo..=hi]
            .iter()
            .filter(|m| m.id == id || (!m.mine && !m.content.trim().is_empty()))
            .map(|m| (m.id.clone(), m.content.clone()))
            .collect();
        let writer = sender(chat, &ms[at]).map(|who| writer_of(&store, who)).unwrap_or_default();
        (streak, writer)
    }

    /// The reply bar's quote in the parent's translation while that shows on the parent.
    pub(super) fn reply_mode_shown(&self) -> Option<Mode> {
        let Mode::Reply { id, name, tags, .. } = &self.mode else { return None };
        let tr = self.translations.borrow();
        let t = tr.get(id)?;
        let store = self.store.borrow();
        let m = store.chat(self.open.as_deref()?)?.messages.get(*self.msg_index.get(id)?).filter(|m| &m.id == id)?;
        let text = t.text(&m.content)?;
        Some(Mode::Reply { id: id.clone(), name: name.clone(), snippet: store.resolve_mentions(text, None), tags: tags.clone() })
    }

    /// The chat's ⋯ Auto Translate: on, it translates what's on screen and what arrives.
    pub(super) fn translate_auto_toggle(&mut self, chat: String, cx: &mut Context<Self>) {
        let on = !backend::translate::auto(&chat);
        backend::translate::set_auto(&chat, on);
        if on {
            self.translate_auto_scan(None, cx);
        } else {
            let store = self.store.borrow();
            if let Some(c) = store.chat(&chat) {
                self.translations.borrow_mut().auto_off(c.messages.iter().map(|m| m.id.as_str()));
            }
        }
        crate::pane::notify(&self.panes.timeline, cx);
    }

    /// Auto Translate's pass over the open chat: `rows`, else those on screen, else the newest
    /// (a timeline not laid out yet), newest first.
    /// Each message is translated once; a pass with nothing new to start reads nothing else.
    pub(super) fn translate_auto_scan(&mut self, rows: Option<std::ops::Range<usize>>, cx: &mut Context<Self>) {
        const NEWEST: usize = 30;
        let Some(chat) = self.open.as_ref().map(|c| c.to_string()) else { return };
        if backend::translate::translator().is_none() || !backend::translate::auto(&chat) {
            return;
        }
        let to = backend::translate::target();
        let store = self.store.borrow();
        let Some(c) = store.chat(&chat) else { return };
        let indices: Vec<usize> = match rows.or_else(|| self.timeline.visible_range()) {
            Some(r) => self.rows.get(r).unwrap_or_default().iter().rev().filter_map(|row| match row {
                Row::Message { index, .. } => Some(*index),
                _ => None,
            }).collect(),
            None => (c.messages.len().saturating_sub(NEWEST)..c.messages.len()).rev().collect(),
        };
        let tr = self.translations.borrow();
        let previews: Vec<(String, String)> = indices
            .iter()
            .filter_map(|&i| c.messages.get(i))
            .filter(|m| !m.mine)
            .filter_map(|m| Some((crate::translation::Pv::Desc.key(&m.id), crate::linkcard::texts(m.preview_metadata.as_ref()?).1)))
            .filter(|(key, desc)| vector_translate::has_words(desc) && !tr.has(key, desc, &to))
            .collect();
        let fresh: Vec<usize> = indices
            .into_iter()
            .filter(|&i| c.messages.get(i).is_some_and(|m| !m.mine && !tr.has(&m.id, &m.content, &to) && vector_translate::has_words(&m.content)))
            .collect();
        drop(tr);
        if fresh.is_empty() && previews.is_empty() {
            return;
        }
        let mut writers: std::collections::HashMap<&str, vector_translate::Writer> = Default::default();
        let mut jobs = Vec::new();
        let mut tr = self.translations.borrow_mut();
        for i in fresh {
            let m = &c.messages[i];
            let writer = match sender(c, m) {
                Some(who) => writers.entry(who).or_insert_with(|| writer_of(&store, who)).clone(),
                None => Default::default(),
            };
            jobs.extend(tr.auto(&m.id, &m.content, &writer, to.clone()));
        }
        for (key, desc) in &previews {
            jobs.extend(tr.auto(key, desc, &Default::default(), to.clone()));
        }
        drop(tr);
        drop(store);
        for job in jobs {
            self.translate_job(job, cx);
        }
        crate::pane::notify(&self.panes.timeline, cx);
    }

    /// Fetches Hy-MT3 and measures this device on it: asked for in Settings, or unasked on a
    /// capable desktop (`auto`), where Firefox keeps translating until it lands.
    pub(super) fn hy_get(&mut self, auto: bool, cx: &mut Context<Self>) {
        if self.translate_view.hy_busy.is_some() {
            return;
        }
        let progress = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        self.translate_state(|v| {
            v.hy_busy = Some(progress.clone());
            v.hy_failed = None;
        });
        let rx = backend::run(backend::translate::hy_download(progress, auto));
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(crate::t::translate_unsaved().to_string()));
            if let Err(e) = &res {
                vector_core::log_warn!("[Translate] Hy-MT3 fetch failed: {e}");
            }
            this.update(cx, |this, cx| {
                this.translate_state(|v| {
                    v.hy_busy = None;
                    v.hy_failed = if auto { None } else { res.clone().err() };
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
        self.watch_models(cx);
    }

    /// Fetches the Highest Quality model and switches it on.
    pub(super) fn hy_best_get(&mut self, cx: &mut Context<Self>) {
        if self.translate_view.best_busy.is_some() {
            return;
        }
        let progress = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        self.translate_state(|v| {
            v.best_busy = Some(progress.clone());
            v.best_failed = None;
        });
        let rx = backend::run(backend::translate::hy_best_download(progress));
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(crate::t::translate_unsaved().to_string()));
            if let Err(e) = &res {
                vector_core::log_warn!("[Translate] Hy-MT3 7B fetch failed: {e}");
            }
            this.update(cx, |this, cx| {
                this.translate_state(|v| {
                    v.best_busy = None;
                    v.best_failed = res.clone().err();
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
        self.watch_models(cx);
    }

    /// Repaints Settings while a model is on its way.
    fn watch_models(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(250)).await;
            let going = this
                .update(cx, |this, cx| {
                    let on = this.translate_view.hy_busy.is_some() || this.translate_view.best_busy.is_some();
                    if on && this.settings.is_some() {
                        cx.notify();
                    }
                    on
                })
                .unwrap_or(false);
            if !going {
                break;
            }
        })
        .detach();
    }

    pub(super) fn translate_job(&mut self, job: Job, cx: &mut Context<Self>) {
        // Not while Highest Quality is on its way: one is what they asked for.
        if self.translate_view.best_busy.is_none() && backend::translate::hy_auto_due() {
            self.hy_get(true, cx);
        }
        match job {
            Job::Translate { id, text, writer, asked, from, to } => {
                let rx = backend::translate::translate(text, writer, asked, from, to);
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(crate::translation::SLOW).await;
                    this.update(cx, |this, cx| {
                        if this.translations.borrow_mut().mark_slow() {
                            crate::pane::notify(&this.panes.timeline, cx);
                        }
                    })
                    .ok();
                })
                .detach();
                cx.spawn(async move |this, cx| {
                    let Ok(outcome) = rx.await else { return };
                    this.update(cx, |this, cx| {
                        let next = this.translations.borrow_mut().landed(&id, outcome, backend::translate::need_bytes);
                        if let Some(job) = next {
                            this.translate_job(job, cx);
                        }
                        this.translate_tick(cx);
                        this.translate_redraw(cx);
                    })
                    .ok();
                })
                .detach();
            }
            Job::Download { need, progress } => {
                // One download at a time: what else waits translates again when it lands.
                if self.translate_fetching {
                    return;
                }
                self.translate_fetching = true;
                let rx = backend::run(backend::translate::download(need, progress));
                cx.spawn(async move |this, cx| {
                    let res = rx.await.unwrap_or_else(|_| Err(crate::t::translate_unsaved().to_string()));
                    this.update(cx, |this, cx| {
                        this.translate_fetching = false;
                        let jobs = this.translations.borrow_mut().downloaded(res);
                        for job in jobs {
                            this.translate_job(job, cx);
                        }
                        this.translate_state(|v| v.busy = None);
                        crate::pane::notify(&this.panes.timeline, cx);
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }
    }

    /// Settings' Add a Language: fetch what reading it into the reader's language needs.
    pub(super) fn translate_add(&mut self, lang: &'static str, need: vector_translate::Need, cx: &mut Context<Self>) {
        if self.translate_fetching {
            return;
        }
        if self.settings.is_none() {
            return;
        }
        let progress = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        self.translate_state(|v| {
            v.busy = Some((lang, progress.clone()));
            v.failed = None;
        });
        self.translate_fetching = true;
        let rx = backend::run(backend::translate::download(need, progress));
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(crate::t::translate_unsaved().to_string()));
            this.update(cx, |this, cx| {
                this.translate_fetching = false;
                this.translate_state(|v| {
                    v.busy = None;
                    v.failed = res.as_ref().err().cloned();
                });
                let jobs = this.translations.borrow_mut().downloaded(res.map(|_| ()));
                for job in jobs {
                    this.translate_job(job, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(100)).await;
            let going = this
                .update(cx, |this, cx| {
                    let on = this.translate_view.busy.is_some();
                    if on {
                        cx.notify();
                    }
                    on
                })
                .unwrap_or(false);
            if !going {
                break;
            }
        })
        .detach();
    }

    /// Changes the translation downloads' state, in the app's copy and the open Settings page's.
    pub(super) fn translate_state(&mut self, f: impl Fn(&mut crate::settings::TranslateView)) {
        f(&mut self.translate_view);
        if let Some(s) = self.settings.as_mut() {
            f(&mut s.translate);
        }
    }

    /// Redraws the tags while a download's percentage moves.
    pub(super) fn translate_tick(&mut self, cx: &mut Context<Self>) {
        if self.translate_ticking {
            return;
        }
        self.translate_ticking = true;
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(33)).await;
            let going = this
                .update(cx, |this, cx| {
                    let moving = this.translations.borrow_mut().tick();
                    this.translate_redraw(cx);
                    if !moving {
                        this.translate_ticking = false;
                    }
                    moving
                })
                .unwrap_or(false);
            if !going {
                break;
            }
        })
        .detach();
    }
}

/// Where a `/translate` lands: `Some(text)` for the composer, and a note to show. It answers
/// whether the draft is still the one that asked, so a stale result neither lands nor downloads.
pub(crate) type DraftOut = std::rc::Rc<dyn Fn(&mut VectorApp, Option<&str>, Option<&str>, &mut Context<VectorApp>) -> bool>;

/// A `/translate` on its way: the words, into `to`, read with `writer`.
#[derive(Clone)]
pub(crate) struct DraftJob {
    pub to: &'static str,
    pub words: String,
    pub writer: vector_translate::Writer,
    pub from: Option<String>,
    /// Held until the job ends, however it ends: [`Translating`] watches it.
    pub _alive: std::rc::Rc<()>,
}

/// A `/translate` not yet landed: Send turns while its draft stands.
pub(crate) struct Translating {
    chat: String,
    draft: String,
    job: std::rc::Weak<()>,
}

/// Stands where Send does while a `/translate` works.
pub(crate) fn turning_ring(size: f32) -> gpui::AnyElement {
    use crate::theme::*;
    crate::attachments::spinner(size, 2.5, 0.8, 0.25, white_a(0.15), c(PRIMARY))
}

impl Translating {
    pub(crate) fn covers(list: &[Self], chat: &str, draft: &str) -> bool {
        list.iter().any(|t| t.job.strong_count() > 0 && t.chat == chat && t.draft == draft)
    }

    pub(crate) fn begin(list: &mut Vec<Self>, chat: &str, draft: &str) -> std::rc::Rc<()> {
        let alive = std::rc::Rc::new(());
        list.retain(|t| t.job.strong_count() > 0);
        list.push(Self { chat: chat.into(), draft: draft.into(), job: std::rc::Rc::downgrade(&alive) });
        alive
    }
}

impl VectorApp {
    /// `/translate` from the main composer: the translation replaces `draft` to edit before
    /// sending. A draft changed meanwhile is left alone.
    pub(super) fn composer_translate(&mut self, draft: String, to: &'static str, words: String, cx: &mut Context<Self>) {
        let Some(chat) = self.open.clone() else { return };
        // Enter again while it works: the same words are already on their way.
        if Translating::covers(&self.translating, &chat, &draft) {
            return;
        }
        let writer = self.own_writing(&chat);
        // An @npub is one word the engines keep; a name with a space in it is not.
        let tracked = self.tracked.clone();
        let words = crate::mentions::resolve(&words, &tracked);
        let alive = Translating::begin(&mut self.translating, &chat, &draft);
        cx.notify();
        let out: DraftOut = std::rc::Rc::new(move |app: &mut Self, text: Option<&str>, note: Option<&str>, cx: &mut Context<Self>| {
            let still = app.open.as_deref() == Some(&*chat) && app.input.read(cx).text() == draft.as_str();
            if !still {
                return false;
            }
            if let Some(text) = text {
                let text = crate::mentions::restore(text, &tracked);
                app.input.update(cx, |i, cx| i.set_text(&text, cx));
                let now = app.input.read(cx).text().to_string();
                app.update_commands(&now, cx);
                cx.notify();
            }
            if let Some(note) = note {
                app.show_toast(note, cx);
            }
            true
        });
        self.translate_draft(DraftJob { to, words, writer, from: None, _alive: alive }, out, cx);
    }

    /// What you write in `chat`, newest first: how detection knows your own language.
    pub(crate) fn own_writing(&self, chat: &str) -> vector_translate::Writer {
        const WRITER: usize = 40;
        let store = self.store.borrow();
        let mine = store.chat(chat).map(|c| {
            c.messages.iter().rev().filter(|m| m.mine && !m.content.trim().is_empty()).take(WRITER).map(|m| m.content.clone()).collect()
        });
        std::sync::Arc::new(mine.unwrap_or_default())
    }

    /// Translates a draft on this device, fetching the models it needs first. Custom emoji at
    /// either end stay as typed; the engines would garble their shortcodes.
    pub(crate) fn translate_draft(&mut self, job: DraftJob, out: DraftOut, cx: &mut Context<Self>) {
        let (lead, core, trail) = shortcode_edges(&job.words);
        if lead.is_empty() && trail.is_empty() {
            return self.translate_draft_core(job, out, cx);
        }
        if core.is_empty() {
            out(self, Some(&job.words), None, cx);
            return;
        }
        let (lead, trail) = (lead.to_string(), trail.to_string());
        let wrap: DraftOut = std::rc::Rc::new(move |app: &mut Self, text: Option<&str>, note: Option<&str>, cx: &mut Context<Self>| {
            let whole = text.map(|t| format!("{lead}{t}{trail}")); // i18n-exempt: rejoins the draft's own pieces
            out(app, whole.as_deref(), note, cx)
        });
        let job = DraftJob { words: core.to_string(), ..job };
        self.translate_draft_core(job, wrap, cx);
    }

    fn translate_draft_core(&mut self, job: DraftJob, out: DraftOut, cx: &mut Context<Self>) {
        let short = |l: &str| crate::langnames::english(l).map_or_else(|| l.to_string(), str::to_string);
        if !out(self, None, None, cx) {
            return;
        }
        // Not while Highest Quality is on its way: one is what they asked for.
        if self.translate_view.best_busy.is_none() && backend::translate::hy_auto_due() {
            self.hy_get(true, cx);
        }
        let rx = backend::translate::translate(job.words.clone(), job.writer.clone(), true, job.from.clone(), job.to.to_string());
        cx.spawn(async move |this, cx| {
            let Ok(outcome) = rx.await else { return };
            this.update(cx, |app, cx| {
                use vector_translate::Outcome;
                let note = |app: &mut Self, s: &str, cx: &mut Context<Self>| {
                    out(app, None, Some(s), cx);
                };
                match outcome {
                    Outcome::Done { text, .. } => {
                        out(app, Some(&text), None, cx);
                    }
                    Outcome::Same(l) => {
                        out(app, Some(&job.words), Some(&crate::t::translate_same(short(&l))), cx);
                    }
                    // Too short to tell: read it as the app's own language.
                    Outcome::Unknown if job.from.is_none() => {
                        let own = crate::langnames::lookup(&vector_i18n::language(), backend::translate::targets()).unwrap_or("en");
                        if own == job.to {
                            out(app, Some(&job.words), Some(&crate::t::translate_same(short(own))), cx);
                            return;
                        }
                        app.translate_draft_core(DraftJob { from: Some(own.to_string()), ..job }, out, cx);
                    }
                    Outcome::Unknown => note(app, &crate::t::translate_unknown(), cx),
                    Outcome::Unsupported(l) => note(app, &crate::t::translate_unsupported(short(&l)), cx),
                    Outcome::NoTranslation(_) => note(app, &crate::t::translate_no_translation(), cx),
                    Outcome::NoRoom => note(app, &crate::t::translate_low_memory(), cx),
                    Outcome::Failed(e) => note(app, &crate::t::translate_failed(e.as_str()), cx),
                    Outcome::Missing { from, need } => {
                        if app.translate_fetching {
                            return note(app, &crate::t::composer_translate_busy(), cx);
                        }
                        let bytes = crate::media::format_bytes_with(backend::translate::need_bytes(&need) as f64, 0, false);
                        let pair = from.as_deref().map_or_else(|| short(job.to), |f| format!("{} → {}", short(f), short(job.to))); // i18n-exempt: a language pair
                        if !out(app, None, Some(&crate::t::composer_translate_fetching(pair, bytes)), cx) {
                            return;
                        }
                        app.translate_fetching = true;
                        let progress = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
                        let rx = backend::run(backend::translate::download(need, progress));
                        cx.spawn(async move |this, cx| {
                            let res = rx.await.unwrap_or_else(|_| Err(crate::t::translate_unsaved().to_string()));
                            this.update(cx, |app, cx| {
                                app.translate_fetching = false;
                                let failed = res.as_ref().err().cloned();
                                let jobs = app.translations.borrow_mut().downloaded(res);
                                for j in jobs {
                                    app.translate_job(j, cx);
                                }
                                match failed {
                                    Some(e) => {
                                        out(app, None, Some(&crate::t::translate_download_failed(e.as_str())), cx);
                                    }
                                    None => app.translate_draft_core(job, out, cx),
                                }
                            })
                            .ok();
                        })
                        .detach();
                    }
                }
            })
            .ok();
        })
        .detach();
    }
}

/// `words` as (custom emoji and spaces before, the text between, custom emoji and spaces after).
fn shortcode_edges(words: &str) -> (&str, &str, &str) {
    fn code_len(s: &str) -> Option<usize> {
        let rest = s.strip_prefix(':')?;
        let end = rest.find(':')?;
        let name = &rest[..end];
        (!name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')).then_some(end + 2)
    }
    let mut start = 0;
    loop {
        let ws = words[start..].len() - words[start..].trim_start().len();
        match code_len(&words[start + ws..]) {
            Some(n) => start += ws + n,
            None => break,
        }
    }
    let mut end = words.len();
    loop {
        let t = words[start..end].trim_end();
        let Some(colon) = t.strip_suffix(':').and_then(|h| h.rfind(':')) else { break };
        let at = start + colon;
        if code_len(&words[at..]) != Some(t.len() - colon) {
            break;
        }
        end = at;
    }
    let core = &words[start..end];
    let (lead_ws, trail_ws) = (core.len() - core.trim_start().len(), core.len() - core.trim_end().len());
    (&words[..start + lead_ws], core.trim(), &words[end - trail_ws..])
}

#[cfg(test)]
mod tests {
    use super::{Translating, shortcode_edges};

    #[test]
    fn custom_emoji_at_the_edges_stay_out_of_the_translation() {
        assert_eq!(shortcode_edges("how do I sound? :kitty_wave:"), ("", "how do I sound?", " :kitty_wave:"));
        assert_eq!(shortcode_edges(":a: :b-c: hi there :d:"), (":a: :b-c: ", "hi there", " :d:"));
        assert_eq!(shortcode_edges("time is 10:30: ok"), ("", "time is 10:30: ok", ""));
        assert_eq!(shortcode_edges("plain"), ("", "plain", ""));
        assert_eq!(shortcode_edges(":only:"), (":only:", "", ""));
    }

    #[test]
    fn a_translating_draft_is_covered_until_its_job_ends() {
        let mut list = Vec::new();
        let job = Translating::begin(&mut list, "chat", "/tr ja hello");
        assert!(Translating::covers(&list, "chat", "/tr ja hello"));
        assert!(!Translating::covers(&list, "chat", "/tr ja hello!"));
        assert!(!Translating::covers(&list, "other", "/tr ja hello"));
        drop(job);
        assert!(!Translating::covers(&list, "chat", "/tr ja hello"));
    }
}

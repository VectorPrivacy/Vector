//! Message translation from the timeline: the menu's Translate, the card's buttons, and the
//! jobs they start on the translation worker and the network.

use gpui::Context;

use super::VectorApp;
use crate::backend;
use crate::translation::{Act, Job};

impl VectorApp {
    pub(crate) fn translate_act(&mut self, id: &str, act: Act, cx: &mut Context<Self>) {
        let job = match act {
            Act::Toggle => {
                let (streak, writer) = self.translate_streak(id);
                let to = backend::translate::target();
                let mut tr = self.translations.borrow_mut();
                let show = !tr.shown(id);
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

    /// The run of messages `id` sits in, as the timeline groups them (one sender, close
    /// together), with their text; and, in a DM, that sender's recent messages, for detection.
    fn translate_streak(&self, id: &str) -> (Vec<(String, String)>, vector_translate::Writer) {
        const WRITER: usize = 40;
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
        let streak = ms[lo..=hi]
            .iter()
            .filter(|m| m.id == id || (!m.mine && !m.content.trim().is_empty()))
            .map(|m| (m.id.clone(), m.content.clone()))
            .collect();
        // A sender's language mix is read per DM only; a Community channel reads the text alone.
        if chat.chat_type != vector_core::ChatType::DirectMessage {
            return (streak, Default::default());
        }
        let who = &ms[at].npub;
        let writer = ms
            .iter()
            .rev()
            .filter(|m| !m.mine && &m.npub == who && !m.content.trim().is_empty())
            .take(WRITER)
            .map(|m| m.content.clone())
            .collect();
        (streak, std::sync::Arc::new(writer))
    }

    fn translate_job(&mut self, job: Job, cx: &mut Context<Self>) {
        match job {
            Job::Translate { id, text, writer, from, to } => {
                let rx = backend::translate::translate(text, writer, from, to);
                cx.spawn(async move |this, cx| {
                    let Ok(outcome) = rx.await else { return };
                    this.update(cx, |this, cx| {
                        let next = this.translations.borrow_mut().landed(&id, outcome, backend::translate::need_bytes);
                        if let Some(job) = next {
                            this.translate_job(job, cx);
                        }
                        this.translate_tick(cx);
                        crate::pane::notify(&this.panes.timeline, cx);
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
                        if let Some(s) = this.settings.as_mut() {
                            s.translate.busy = None;
                        }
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
        let Some(s) = self.settings.as_mut() else { return };
        let progress = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        s.translate.busy = Some((lang, progress.clone()));
        s.translate.failed = None;
        self.translate_fetching = true;
        let rx = backend::run(backend::translate::download(need, progress));
        cx.spawn(async move |this, cx| {
            let res = rx.await.unwrap_or_else(|_| Err(crate::t::translate_unsaved().to_string()));
            this.update(cx, |this, cx| {
                this.translate_fetching = false;
                if let Some(s) = this.settings.as_mut() {
                    s.translate.busy = None;
                    s.translate.failed = res.as_ref().err().cloned();
                }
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
                    let on = this.settings.as_ref().is_some_and(|s| s.translate.busy.is_some());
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

    /// Redraws the tags while a download's percentage moves.
    fn translate_tick(&mut self, cx: &mut Context<Self>) {
        if self.translate_ticking {
            return;
        }
        self.translate_ticking = true;
        cx.spawn(async move |this, cx| loop {
            cx.background_executor().timer(std::time::Duration::from_millis(33)).await;
            let going = this
                .update(cx, |this, cx| {
                    let moving = this.translations.borrow_mut().tick();
                    crate::pane::notify(&this.panes.timeline, cx);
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

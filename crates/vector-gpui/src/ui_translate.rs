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
                let Some(m) = self.message(id) else { return };
                self.translations.borrow_mut().toggle(id, &m.content, backend::translate::target())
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

    fn translate_job(&mut self, job: Job, cx: &mut Context<Self>) {
        match job {
            Job::Translate { id, text, from, to } => {
                let rx = backend::translate::translate(text, from, to);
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

//! A message translated on this device: one translation per message, into the reader's own
//! language, shown under what was sent. Outgoing messages are never translated: whoever reads
//! one translates the original with their own models.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use gpui::{AnyElement, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div, prelude::*, px, svg};
use vector_translate::Need;

use crate::theme::*;

#[derive(Clone, Copy, Debug)]
pub enum Act {
    /// The menu's Translate, or Hide Translation.
    Toggle,
    /// Fetch the models the card asks for.
    Download,
    Retry,
}

pub enum Phase {
    Working,
    Ready { text: String, from: String },
    /// Models to download first: the language when known, and how many bytes.
    Need { from: Option<String>, need: Need, bytes: u64 },
    Downloading { from: Option<String>, bytes: u64, progress: Arc<AtomicU32> },
    Same(String),
    Unknown,
    Unsupported(String),
    Failed(String),
}

pub struct Translation {
    pub phase: Phase,
    pub open: bool,
    pub to: String,
    /// The text it was made from; an edit makes it stale.
    pub source: String,
    since: Instant,
    /// Bumped on every change, so the row redraws.
    pub rev: u32,
}

impl Translation {
    /// 0 shut to 1 open: 0.3s in, 0.2s out, eased.
    pub fn reveal(&self) -> f32 {
        let t = self.since.elapsed().as_secs_f32();
        let ease = |x: f32| 1. - (1. - x).powi(3);
        if self.open { ease((t / 0.3).min(1.)) } else { 1. - ease((t / 0.2).min(1.)) }
    }

    pub fn moving(&self) -> bool {
        self.since.elapsed() < Duration::from_millis(350) || matches!(self.phase, Phase::Working | Phase::Downloading { .. })
    }
}

/// What the app should start for a message.
pub enum Job {
    Translate { id: String, text: String, from: Option<String>, to: String },
    Download { need: Need, progress: Arc<AtomicU32> },
}

#[derive(Default)]
pub struct Translations {
    by_msg: HashMap<String, Translation>,
    /// Messages waiting on a download, to translate once it lands.
    waiting: Vec<String>,
}

impl Translations {
    pub fn get(&self, id: &str) -> Option<&Translation> {
        self.by_msg.get(id)
    }

    /// The row's part of its redraw key.
    pub fn rev(&self, id: &str) -> u32 {
        self.by_msg.get(id).map_or(0, |t| t.rev.wrapping_add(t.open as u32 * 0x8000_0000))
    }

    pub fn shown(&self, id: &str) -> bool {
        self.by_msg.get(id).is_some_and(|t| t.open)
    }

    fn set(&mut self, id: &str, phase: Phase, open: bool) {
        if let Some(t) = self.by_msg.get_mut(id) {
            let was = t.open;
            t.phase = phase;
            t.open = open;
            t.rev = t.rev.wrapping_add(1);
            if was != open {
                t.since = Instant::now();
            }
        }
    }

    /// Translate, or hide: a ready translation of the same text opens and shuts; anything else
    /// starts over.
    pub fn toggle(&mut self, id: &str, text: &str, to: String) -> Option<Job> {
        if let Some(t) = self.by_msg.get_mut(id)
            && t.source == text
            && t.to == to
            && !matches!(t.phase, Phase::Failed(_))
        {
            t.open = !t.open;
            t.since = Instant::now();
            t.rev = t.rev.wrapping_add(1);
            return None;
        }
        self.by_msg.insert(
            id.to_string(),
            Translation { phase: Phase::Working, open: true, to: to.clone(), source: text.to_string(), since: Instant::now(), rev: 0 },
        );
        Some(Job::Translate { id: id.to_string(), text: text.to_string(), from: None, to })
    }

    /// The card's Retry: the same text again.
    pub fn retry(&mut self, id: &str) -> Option<Job> {
        let t = self.by_msg.get(id)?;
        let (text, to) = (t.source.clone(), t.to.clone());
        self.set(id, Phase::Working, true);
        Some(Job::Translate { id: id.to_string(), text, from: None, to })
    }

    /// The card's Download.
    pub fn download(&mut self, id: &str) -> Option<Job> {
        let t = self.by_msg.get(id)?;
        let Phase::Need { from, need, bytes } = &t.phase else { return None };
        let (from, need, bytes) = (from.clone(), need.clone(), *bytes);
        let progress = Arc::new(AtomicU32::new(0));
        self.set(id, Phase::Downloading { from, bytes, progress: progress.clone() }, true);
        self.waiting.push(id.to_string());
        Some(Job::Download { need, progress })
    }

    pub fn landed(&mut self, id: &str, outcome: vector_translate::Outcome, bytes: impl Fn(&Need) -> u64) -> Option<Job> {
        use vector_translate::Outcome as O;
        let t = self.by_msg.get(id)?;
        let phase = match outcome {
            O::Done { text, from } => Phase::Ready { text, from },
            O::Same(l) => Phase::Same(l),
            O::Unknown => Phase::Unknown,
            O::Unsupported(l) => Phase::Unsupported(l),
            O::Failed(e) => Phase::Failed(e),
            // The detector is small and asked for by the tap itself: fetch it straight away.
            O::Missing { need, .. } if need.directions.is_empty() && need.lid => {
                let progress = Arc::new(AtomicU32::new(0));
                self.waiting.push(id.to_string());
                return Some(Job::Download { need, progress });
            }
            O::Missing { from, need } => {
                let b = bytes(&need);
                Phase::Need { from, need, bytes: b }
            }
        };
        let open = t.open;
        self.set(id, phase, open);
        None
    }

    /// A download ended: what waited on it translates again, or shows why it can't.
    pub fn downloaded(&mut self, res: Result<(), String>) -> Vec<Job> {
        let ids = std::mem::take(&mut self.waiting);
        let mut jobs = Vec::new();
        for id in ids {
            match &res {
                Ok(()) => jobs.extend(self.retry(&id)),
                Err(e) => self.set(&id, Phase::Failed(e.clone()), true),
            }
        }
        jobs
    }

    /// One frame: true while anything still moves.
    pub fn tick(&mut self) -> bool {
        let mut moving = false;
        for t in self.by_msg.values_mut() {
            if t.moving() {
                moving = true;
                t.rev = t.rev.wrapping_add(1);
            }
        }
        moving
    }
}

fn label(text: SharedString) -> gpui::Div {
    div().text_size(px(10.8)).line_height(px(15.12)).text_color(white_a(0.34)).child(text)
}

fn button(id: SharedString, text: SharedString, on: crate::timeline::OnAct, msg: String, act: Act) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_shrink_0()
        .px(px(10.))
        .py(px(4.))
        .rounded(px(6.))
        .border_1()
        .border_color(c(0x363636))
        .text_size(px(12.))
        .line_height(px(16.))
        .text_color(white_a(0.85))
        .cursor_pointer()
        .hover(|s| s.bg(white_a(0.07)))
        .on_click(move |_, w, cx| {
            cx.stop_propagation();
            on(&msg, crate::timeline::Act::Translate(act), w, cx)
        })
        .child(text)
}

fn spinner() -> AnyElement {
    use gpui::AnimationExt as _;
    svg()
        .path("icons/loading.svg")
        .size(px(13.))
        .flex_shrink_0()
        .text_color(white_a(0.5))
        .with_animation("translate-spin", gpui::Animation::new(Duration::from_secs(1)).repeat(), |s, t| {
            s.with_transformation(gpui::Transformation::rotate(gpui::percentage(t)))
        })
        .into_any_element()
}

fn size(bytes: u64) -> String {
    crate::media::format_bytes_with(bytes as f64, 0, false)
}

/// The card under a message, while it has one to show.
pub fn view(m: &vector_core::Message, t: &Translation, select: Option<crate::select::Key>, on: crate::timeline::OnAct) -> Option<AnyElement> {
    let reveal = t.reveal();
    if reveal <= 0. {
        return None;
    }
    if t.moving() {
        gpui::keyed_volatile();
    }
    let id = &m.id;
    let name = |l: &str| crate::backend::translate::name(l);
    let head = |text: SharedString| div().flex().items_center().gap(px(6.)).child(svg().path("icons/globe.svg").size(px(12.)).flex_shrink_0().text_color(white_a(0.34))).child(label(text));
    let body: AnyElement = match &t.phase {
        Phase::Working => div().flex().items_center().gap(px(8.)).child(spinner()).child(label(crate::t::translate_working())).into_any_element(),
        Phase::Ready { text, from } => {
            use crate::inline::{Atom, Kind, Look};
            let base = Look::new(RUBIK, 15., 21., white_a(0.92));
            let mut atoms = Vec::new();
            for (i, line) in text.lines().enumerate() {
                if i > 0 {
                    atoms.push(Atom::Break);
                }
                if !line.is_empty() {
                    atoms.push(Atom::Text { text: line.to_string().into(), look: base.clone(), kind: Kind::Plain });
                }
            }
            let el = crate::inline::inline(atoms, base).dir_auto().id(SharedString::from(format!("translation-{id}")));
            let text: AnyElement = match select {
                Some(k) => el.selectable(k).into_any_element(),
                None => el.into_any_element(),
            };
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(head(crate::t::translate_from(name(from))))
                .child(text)
                .into_any_element()
        }
        Phase::Need { from, bytes, .. } => {
            let what: SharedString = match from {
                Some(l) => crate::t::translate_need(name(l), name(&t.to)),
                None => crate::t::translate_need_detect(),
            };
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(head(crate::t::translate_on_device()))
                .child(div().text_size(px(13.)).line_height(px(18.)).text_color(white_a(0.75)).child(what))
                .child(
                    div().flex().child(button(
                        SharedString::from(format!("translate-dl-{id}")),
                        crate::t::translate_download(size(*bytes)),
                        on.clone(),
                        id.clone(),
                        Act::Download,
                    )),
                )
                .into_any_element()
        }
        Phase::Downloading { from, bytes, progress } => {
            let p = progress.load(Ordering::Relaxed).min(1000);
            let what = match from {
                Some(l) => crate::t::translate_downloading(name(l), size(*bytes), p / 10),
                None => crate::t::translate_downloading_detect(p / 10),
            };
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(head(what))
                .child(
                    div()
                        .h(px(4.))
                        .w_full()
                        .rounded(px(2.))
                        .bg(white_a(0.1))
                        .child(div().h_full().rounded(px(2.)).bg(white_a(0.6)).w(gpui::relative(p as f32 / 1000.))),
                )
                .into_any_element()
        }
        Phase::Same(l) => head(crate::t::translate_same(name(l))).into_any_element(),
        Phase::Unknown => head(crate::t::translate_unknown()).into_any_element(),
        Phase::Unsupported(l) => head(crate::t::translate_unsupported(name(l))).into_any_element(),
        Phase::Failed(e) => div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .child(div().min_w_0().text_size(px(12.)).text_color(c(0xff5e5e)).child(crate::t::translate_failed(e.as_str())))
            .child(button(SharedString::from(format!("translate-retry-{id}")), crate::t::translate_retry(), on, id.clone(), Act::Retry))
            .into_any_element(),
    };
    Some(
        div()
            .mt(px(8. * reveal))
            .rounded(px(10.))
            .bg(ca(0, 0, 0, 0.3))
            .overflow_hidden()
            .opacity(reveal.max(0.2))
            .when(reveal < 1., |d| d.max_h(px(400. * reveal)))
            .child(div().px(px(14.)).py(px(10. * reveal)).child(body))
            .into_any_element(),
    )
}

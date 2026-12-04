//! Voice transcription on Whisper (`Transcription.svelte`, `cTranscriber`): one transcript per
//! attachment, the model downloaded on first use with its progress in the card, and the
//! sections lit as the audio plays.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;
use web_time::Instant;

use gpui::{
    AnyElement, App, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::*, px, svg,
};

use crate::theme::*;

/// What a transcription produced; mirrors `whisper::TranscriptionResult`.
#[derive(Clone)]
pub struct Section {
    pub text: String,
    pub at: u64,
}

pub enum Phase {
    Loading,
    /// `translated`: the whole transcript in the reader's language, and that language.
    Ready { sections: Vec<Section>, lang: String, language: String, translated: Option<(String, String)> },
    Error(String),
}

pub struct Transcript {
    pub phase: Phase,
    pub open: bool,
    /// When `open` last changed, for the slide.
    since: Instant,
}

impl Transcript {
    /// 0 shut to 1 open: 0.35s in, 0.25s out, eased.
    pub fn reveal(&self) -> f32 {
        let t = self.since.elapsed().as_secs_f32();
        let ease = |x: f32| 1. - (1. - x).powi(3);
        if self.open { ease((t / 0.35).min(1.)) } else { 1. - ease((t / 0.25).min(1.)) }
    }

    pub fn moving(&self) -> bool {
        self.since.elapsed() < Duration::from_millis(400) || matches!(self.phase, Phase::Loading)
    }
}

/// The model download, shown in whichever card asked for it.
pub struct Download {
    pub pct: u32,
    pub text: String,
    pub failed: bool,
    /// When it should leave the card (after "Ready!" or a failure).
    pub until: Option<Instant>,
}

#[derive(Default)]
pub struct Transcripts {
    by_att: HashMap<String, Transcript>,
    pub download: Option<Download>,
}

/// What the app should start: a transcription of `att`.
pub struct Job {
    pub att: String,
}

impl Transcripts {
    pub fn get(&self, att: &str) -> Option<&Transcript> {
        self.by_att.get(att)
    }

    /// `toggleTranscript`: open or shut one that's ready, or make it.
    pub fn toggle(&mut self, att: &str) -> Option<Job> {
        match self.by_att.get_mut(att) {
            Some(t) if matches!(t.phase, Phase::Loading) => None,
            Some(t) if matches!(t.phase, Phase::Ready { .. }) => {
                t.open = !t.open;
                t.since = Instant::now();
                None
            }
            _ => {
                self.by_att.insert(
                    att.to_string(),
                    Transcript { phase: Phase::Loading, open: false, since: Instant::now() },
                );
                Some(Job { att: att.to_string() })
            }
        }
    }

    pub fn landed(&mut self, att: &str, phase: Phase) {
        self.by_att.insert(att.to_string(), Transcript { phase, open: true, since: Instant::now() });
    }

    pub fn progress(&mut self, pct: u32) {
        self.download = Some(Download { pct, text: crate::t::transcript_downloading(pct).to_string(), failed: false, until: None });
    }

    pub fn download_done(&mut self, ok: bool) {
        self.download = Some(if ok {
            Download { pct: 100, text: crate::t::transcript_ready().into(), failed: false, until: Some(Instant::now() + Duration::from_secs(1)) }
        } else {
            Download {
                pct: self.download.as_ref().map_or(0, |d| d.pct),
                text: crate::t::transcript_download_failed().into(),
                failed: true,
                until: Some(Instant::now() + Duration::from_secs(3)),
            }
        });
    }

    /// One frame: true while anything still moves.
    pub fn tick(&mut self) -> bool {
        if self.download.as_ref().is_some_and(|d| d.until.is_some_and(|u| Instant::now() >= u)) {
            self.download = None;
        }
        self.download.is_some() || self.by_att.values().any(|t| t.moving())
    }
}

/// The index of the section under the playhead, while playing.
fn current(sections: &[Section], pos: u64, playing: bool) -> Option<usize> {
    if !playing {
        return None;
    }
    sections.iter().enumerate().rev().find(|(_, s)| pos >= s.at).map(|(i, _)| i)
}

/// `.audio-transcribe-btn` in its transcript role.
pub fn button(id: &str, t: Option<&Transcript>, accent: gpui::Hsla, on: Rc<dyn Fn(&mut Window, &mut App)>) -> AnyElement {
    let (icon, lit, spin) = match t.map(|t| (&t.phase, t.open)) {
        Some((Phase::Loading, _)) => ("icons/loading.svg", false, true),
        Some((Phase::Ready { .. }, true)) => ("icons/file-minus.svg", true, false),
        _ => ("icons/file-plus.svg", false, false),
    };
    let glyph = svg().path(icon).size(px(17.)).text_color(if lit { accent } else { white_a(0.7) });
    div()
        .id(SharedString::from(format!("audio-transcribe-{id}")))
        .size(px(34.))
        .ml(px(10.))
        .flex_shrink_0()
        .rounded(px(8.))
        .border_1()
        .border_color(c(0x363636))
        .flex()
        .items_center()
        .justify_center()
        .when(!spin, |d| d.cursor_pointer().hover(|s| s.bg(white_a(0.07))))
        .on_click(move |_, w, cx| {
            cx.stop_propagation();
            on(w, cx)
        })
        .child(if spin {
            use gpui::AnimationExt as _;
            glyph
                .with_animation(
                    "transcribe-spin",
                    gpui::Animation::new(Duration::from_secs(1)).repeat(),
                    |s, t| s.with_transformation(gpui::Transformation::rotate(gpui::percentage(t))),
                )
                .into_any_element()
        } else {
            glyph.into_any_element()
        })
        .into_any_element()
}

/// `.transcribe-download`: the model's progress where the bars were, with its Cancel.
pub fn download_view(d: &Download, on_cancel: Rc<dyn Fn(&mut Window, &mut App)>) -> AnyElement {
    div()
        .flex_1()
        .min_w_0()
        .ml(px(10.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(8.))
        .bg(ca(0, 0, 0, 0.25))
        .child(
            div()
                .w_full()
                .min_w(px(120.))
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .text_size(px(12.))
                        .whitespace_nowrap()
                        .overflow_hidden()
                        .text_color(c(PRIMARY))
                        .child(d.text.clone()),
                )
                .child(
                    div().mt(px(4.)).h(px(4.)).w_full().rounded(px(2.)).bg(ca(60, 60, 60, 0.8)).child(
                        div()
                            .h_full()
                            .w(gpui::relative(d.pct.min(100) as f32 / 100.))
                            .rounded(px(2.))
                            .bg(if d.failed { c(0xff5e5e) } else { c(PRIMARY) }),
                    ),
                )
                .child(
                    div().flex().justify_center().child(
                        div()
                            .id("cancel-download-inline")
                            .mt(px(6.))
                            .px(px(12.))
                            .py(px(3.))
                            .text_size(px(11.))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .rounded(px(4.))
                            .border_1()
                            .border_color(c(crate::timeline::DANGER))
                            .text_color(c(crate::timeline::DANGER))
                            .cursor_pointer()
                            .hover(|s| s.bg(crate::theme::ta(crate::theme::DANGER, 0.15)))
                            .on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                on_cancel(w, cx)
                            })
                            .child(crate::t::dialog_cancel()),
                    ),
                ),
        )
        .into_any_element()
}

/// `.transcription-result`: the language, then the sections; a click on one seeks there, and a
/// drag selects them as message text when `select` places them in the timeline.
pub fn view(
    id: &str,
    t: &Transcript,
    pos: u64,
    playing: bool,
    accent: gpui::Hsla,
    select: Option<crate::select::Key>,
    on_seek: Rc<dyn Fn(u64, &mut Window, &mut App)>,
) -> Option<AnyElement> {
    let reveal = t.reveal();
    if reveal <= 0. || matches!(t.phase, Phase::Loading) {
        return None;
    }
    let body: AnyElement = match &t.phase {
        Phase::Error(e) => div().text_color(c(0xff5e5e)).child(crate::t::transcript_error(&**e)).into_any_element(),
        Phase::Ready { sections, lang, language, translated } => {
            let named = (!language.is_empty() && language != "en" && !lang.is_empty() && lang != "auto")
                .then(|| crate::langnames::name(language))
                .flatten();
            let lang_row = named.map(|name| {
                let flag = crate::langnames::flag(lang).unwrap_or_else(|| "\u{1F30D}".into());
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
                    .mb(px(6.))
                    .h(px(16.))
                    .text_size(px(10.8))
                    .line_height(px(15.12))
                    .text_color(white_a(0.34))
                    .child(crate::t::transcript_language())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .min_w_0()
                            .text_color(white_a(0.55))
                            .children(crate::emoji::twemoji(&flag).map(|p| crate::pic::img(p).size(px(14.))))
                            .child(name),
                    )
            });
            let text: AnyElement = if sections.is_empty() {
                div().child(crate::t::transcript_none()).into_any_element()
            } else {
                use crate::inline::{Atom, Kind, Look, Target};
                let base = if translated.is_some() {
                    Look::new(crate::theme::RUBIK, 13., 19.5, white_a(0.55))
                } else {
                    Look::new(crate::theme::RUBIK, 15., 22.5, white_a(0.92))
                };
                let lit = current(sections, pos, playing);
                let mut atoms = Vec::with_capacity(sections.len() * 2);
                for (i, s) in sections.iter().enumerate() {
                    if i > 0 {
                        // The sections' 1px side margins, as gaps a copy leaves out.
                        atoms.extend([Atom::Gap(1.), Atom::Text { text: " ".into(), look: base.clone(), kind: Kind::Plain }, Atom::Gap(1.)]);
                    }
                    let mut look = base.clone();
                    if lit == Some(i) {
                        look.color = accent;
                        look.bg = Some(accent.opacity(0.16));
                    }
                    atoms.push(Atom::Text { text: s.text.clone().into(), look, kind: Kind::Seek(i as u32) });
                }
                let ats: Vec<u64> = sections.iter().map(|s| s.at).collect();
                let el = crate::inline::inline(atoms, base)
                    .dir_auto()
                    .id(SharedString::from(format!("transcript-{id}")))
                    .on_click(Rc::new(move |t, w, cx| {
                        if let Target::Seek(i) = t
                            && let Some(&at) = ats.get(i as usize)
                        {
                            on_seek(at, w, cx)
                        }
                    }));
                match select {
                    Some(k) => el.selectable(k).into_any_element(),
                    None => el.into_any_element(),
                }
            };
            let label = |left: SharedString, right: String| {
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(10.))
                    .mb(px(6.))
                    .h(px(16.))
                    .text_size(px(10.8))
                    .line_height(px(15.12))
                    .text_color(white_a(0.34))
                    .child(left)
                    .child(div().min_w_0().text_color(white_a(0.55)).child(right))
            };
            let translation = translated.as_ref().map(|(said, to)| {
                div()
                    .child(label(crate::t::transcript_translation(), crate::backend::translate::name(to)))
                    .child(div().mb(px(10.)).child({
                        use crate::inline::{Atom, Kind, Look};
                        let look = Look::new(crate::theme::RUBIK, 15., 22.5, white_a(0.92));
                        crate::inline::inline(vec![Atom::Text { text: said.clone().into(), look: look.clone(), kind: Kind::Plain }], look)
                            .dir_auto()
                            .id(SharedString::from(format!("transcript-tr-{id}")))
                    }))
                    .child(label(crate::t::transcript_original(), String::new()))
            });
            div()
                .children(lang_row)
                .children(translation)
                .child(div().text_size(px(15.)).line_height(px(22.5)).text_color(white_a(0.92)).child(text))
                .into_any_element()
        }
        Phase::Loading => return None,
    };
    Some(
        div()
            .mt(px(10. * reveal))
            .rounded(px(10.))
            .bg(ca(0, 0, 0, 0.3))
            .overflow_hidden()
            .opacity(reveal.max(0.2))
            .when(reveal < 1., |d| d.max_h(px(400. * reveal)))
            .child(div().px(px(14.)).py(px(12. * reveal)).child(body))
            .into_any_element(),
    )
}

/// Speech in a format Whisper reads: a voice message, or a named file whose tags (once read)
/// name no track. Music shows its own lyrics or nothing.
pub fn supported(att: &vector_core::Attachment, tags_read: bool, music: bool) -> bool {
    ["wav", "mp3", "flac", "ogg", "opus", "oga", "m4a", "aac"].contains(&att.extension.as_str())
        && (att.name.is_empty() || (tags_read && !music))
}

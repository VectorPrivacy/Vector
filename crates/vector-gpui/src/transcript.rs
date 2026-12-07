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
    Ready { sections: Vec<Section>, lang: String, language: String },
    Error(String),
}

pub struct Transcript {
    pub phase: Phase,
    pub open: bool,
    /// When `open` last changed, for the slide.
    since: Instant,
    /// The card's natural height as last laid out, which the slide runs to.
    height: Rc<std::cell::Cell<f32>>,
    /// The spoken line kept in view, in the timeline and in the pop-out.
    pub chat: Follow,
    pub pop: Follow,
}

/// How long a scroll, a jump or a click on a line keeps the view where the reader put it.
pub const HOLD: Duration = Duration::from_secs(4);
const GLIDE_MS: f32 = 450.;
/// Where the spoken line settles, as a share of the view's height from its top.
const SETTLE: f32 = 0.3;

/// Keeps the spoken line in view: a glide to it each time a new one lights, unless the reader
/// scrolled or jumped within [`HOLD`].
pub struct Follow {
    /// The view's own scroller, where it has one (the pop-out's).
    pub scroll: gpui::ScrollHandle,
    /// The lit line as last painted.
    mark: Rc<std::cell::Cell<Option<crate::inline::Mark>>>,
    /// Which line that is.
    lit: std::cell::Cell<Option<usize>>,
    followed: Option<usize>,
    held_until: Option<Instant>,
    /// Started, the whole distance, and how much of it is scrolled.
    glide: Option<(Instant, f32, f32)>,
    /// The read-along pill behind the spoken word.
    pill: Rc<std::cell::RefCell<crate::spring::Glide>>,
    /// The spoken word, the one before it, and when it changed, for their colours' fade.
    word: std::cell::Cell<Option<usize>>,
    was: std::cell::Cell<Option<usize>>,
    since: std::cell::Cell<Instant>,
}

impl Default for Follow {
    fn default() -> Self {
        Follow {
            scroll: gpui::ScrollHandle::new(),
            mark: Default::default(),
            lit: Default::default(),
            followed: None,
            held_until: None,
            glide: None,
            pill: Default::default(),
            word: Default::default(),
            was: Default::default(),
            since: std::cell::Cell::new(Instant::now()),
        }
    }
}

impl Follow {
    /// `by` for [`Follow::step`] on [`Follow::scroll`].
    pub fn scroll_by(scroll: &gpui::ScrollHandle, d: f32) {
        let max = f32::from(scroll.max_offset().y).max(0.);
        let y = (-f32::from(scroll.offset().y) + d).clamp(0., max);
        scroll.set_offset(gpui::point(px(0.), px(-y)));
    }

    pub fn hold(&mut self) {
        self.held_until = Some(Instant::now() + HOLD);
        self.glide = None;
    }

    /// One frame over a view spanning `top..bottom` in window pixels; `by` scrolls the content
    /// up by that many pixels. True while gliding.
    pub fn step(&mut self, playing: bool, top: f32, bottom: f32, mut by: impl FnMut(f32)) -> bool {
        let mark = self.mark.take();
        let held = self.held_until.is_some_and(|t| Instant::now() < t);
        if let Some(d) = follow_by(mark, self.lit.get(), self.followed, playing, held, top, bottom) {
            self.followed = self.lit.get();
            self.glide = (d.abs() >= 1.).then(|| (Instant::now(), d, 0.));
        }
        if !playing {
            self.followed = None;
        }
        if let Some((t, total, done)) = &mut self.glide {
            let x = (t.elapsed().as_secs_f32() * 1000. / GLIDE_MS).min(1.);
            let want = *total * (1. - (1. - x).powi(3));
            by(want - *done);
            *done = want;
            if x >= 1. {
                self.glide = None;
            }
        }
        self.glide.is_some()
    }

    /// Whether the pill or a word's colour is still on its way.
    fn animating(&self) -> bool {
        self.since.get().elapsed().as_secs_f32() < FADE + 0.02 || self.pill.borrow().moving()
    }

    /// Notes the spoken word; how far its colour fade has run, 0 to 1.
    fn speak(&self, word: Option<usize>) -> f32 {
        if word != self.word.get() {
            self.was.set(self.word.replace(word));
            self.since.set(Instant::now());
        }
        let x = (self.since.get().elapsed().as_secs_f32() / FADE).min(1.);
        // CSS `ease`, near enough.
        x * x * (3. - 2. * x)
    }
}

/// How long a word takes to change colour as the pill reaches or leaves it.
const FADE: f32 = 0.18;

/// How far to scroll so a newly lit line settles in a `top..bottom` view, when its paragraph is
/// on screen and the reader isn't holding the view.
fn follow_by(
    mark: Option<crate::inline::Mark>,
    lit: Option<usize>,
    followed: Option<usize>,
    playing: bool,
    held: bool,
    top: f32,
    bottom: f32,
) -> Option<f32> {
    let m = mark?;
    let h = bottom - top;
    if !playing || held || lit.is_none() || lit == followed || h <= 0. || m.box_bottom <= top || m.box_top >= bottom {
        return None;
    }
    Some(m.top - (top + h * SETTLE))
}

impl Transcript {
    /// 0 shut to 1 open: 0.35s in, 0.25s out, eased.
    pub fn reveal(&self) -> f32 {
        let t = self.since.elapsed().as_secs_f32();
        let ease = |x: f32| 1. - (1. - x).powi(3);
        if self.open { ease((t / 0.35).min(1.)) } else { 1. - ease((t / 0.25).min(1.)) }
    }

    pub fn moving(&self) -> bool {
        self.since.elapsed() < Duration::from_millis(400)
            || matches!(self.phase, Phase::Loading)
            || self.chat.animating()
            || self.pop.animating()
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
    /// When each line of a translation was said, where it was made from other lines than the
    /// transcript's own (Whisper's English).
    ats: HashMap<String, Vec<u64>>,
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
                    Transcript { phase: Phase::Loading, open: false, since: Instant::now(), height: Default::default(), chat: Follow::default(), pop: Follow::default() },
                );
                Some(Job { att: att.to_string() })
            }
        }
    }

    pub fn get_mut(&mut self, att: &str) -> Option<&mut Transcript> {
        self.by_att.get_mut(att)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&String, &mut Transcript)> {
        self.by_att.iter_mut()
    }

    pub fn translated_ats(&self, att: &str) -> Option<&[u64]> {
        self.ats.get(att).map(Vec::as_slice)
    }

    pub fn set_translated_ats(&mut self, att: &str, ats: Vec<u64>) {
        self.ats.insert(att.to_string(), ats);
    }

    pub fn landed(&mut self, att: &str, phase: Phase) {
        self.by_att.insert(att.to_string(), Transcript { phase, open: true, since: Instant::now(), height: Default::default(), chat: Follow::default(), pop: Follow::default() });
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

const READ: gpui::Hsla = gpui::Hsla { h: 0., s: 0., l: 1., a: 0.92 };
const UNREAD: gpui::Hsla = gpui::Hsla { h: 0., s: 0., l: 1., a: 0.45 };
const PILL: gpui::Hsla = gpui::Hsla { h: 0., s: 0., l: 1., a: 1. };
const ON_PILL: gpui::Hsla = gpui::Hsla { h: 0., s: 0., l: 0., a: 1. };

fn mix(a: gpui::Hsla, b: gpui::Hsla, t: f32) -> gpui::Hsla {
    let (a, b) = (gpui::Rgba::from(a), gpui::Rgba::from(b));
    let l = |x: f32, y: f32| x + (y - x) * t;
    gpui::Rgba { r: l(a.r, b.r), g: l(a.g, b.g), b: l(a.b, b.b), a: l(a.a, b.a) }.into()
}

/// A line's words as the read-along steps through them, each with whether a space goes before
/// it. Scripts written without spaces go a character at a time, punctuation riding with the one
/// before.
fn words(line: &str) -> Vec<(&str, bool)> {
    use unicode_segmentation::UnicodeSegmentation;
    let unspaced = |c: char| {
        matches!(c, '\u{0E00}'..='\u{0EFF}' | '\u{1000}'..='\u{109F}' | '\u{1780}'..='\u{17FF}' | '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}')
    };
    let mut out = Vec::new();
    for token in line.split_whitespace() {
        if !token.chars().any(unspaced) {
            out.push((token, !out.is_empty()));
            continue;
        }
        let base = token.as_ptr() as usize - line.as_ptr() as usize;
        let mut piece: Option<(usize, usize, bool)> = None;
        let mut first = true;
        for (i, g) in token.grapheme_indices(true) {
            let mark = g.chars().all(|c| !c.is_alphanumeric());
            let cjk = g.chars().any(unspaced);
            match &mut piece {
                Some((_, end, last_cjk)) if mark || (!cjk && !*last_cjk) => {
                    *end = i + g.len();
                    *last_cjk &= mark;
                }
                _ => {
                    if let Some((a, b, _)) = piece.take() {
                        out.push((&line[base + a..base + b], first && !out.is_empty()));
                        first = false;
                    }
                    piece = Some((i, i + g.len(), cjk));
                }
            }
        }
        if let Some((a, b, _)) = piece {
            out.push((&line[base + a..base + b], first && !out.is_empty()));
        }
    }
    out
}

/// When each word is spoken: each line's span shared out by its words' lengths, the last line
/// running to `end`, or at the pace of the lines before it when that's unknown.
fn word_ats(lines: &[Vec<(&str, bool)>], ats: &[u64], end: u64) -> Vec<u64> {
    let weight = |w: &str| w.chars().count() as f32 + 1.;
    let weights: Vec<f32> = lines.iter().map(|l| l.iter().map(|(w, _)| weight(w)).sum()).collect();
    let (mut spoken, mut said) = (0., 0.);
    for i in 1..lines.len().min(ats.len()) {
        spoken += ats[i].saturating_sub(ats[i - 1]) as f32;
        said += weights[i - 1];
    }
    let pace = if said > 0. && spoken > 0. { spoken / said } else { 65. };
    let mut out = Vec::with_capacity(lines.iter().map(Vec::len).sum());
    for (i, line) in lines.iter().enumerate() {
        let Some(&start) = ats.get(i) else {
            out.extend(std::iter::repeat_n(u64::MAX, line.len()));
            continue;
        };
        let stop = ats.get(i + 1).copied().unwrap_or(end);
        let span = if stop > start { (stop - start) as f32 } else { weights[i] * pace };
        let mut gone = 0.;
        for (w, _) in line {
            out.push(start + (span * gone / weights[i].max(1.)) as u64);
            gone += weight(w);
        }
    }
    out
}

/// The index of the section under the playhead, while playing.
fn current(ats: &[u64], pos: u64, playing: bool) -> Option<usize> {
    if !playing {
        return None;
    }
    ats.iter().rposition(|&at| pos >= at)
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
    duration: u64,
    select: Option<crate::select::Key>,
    tr: Option<&crate::translation::Translation>,
    tr_ats: Option<&[u64]>,
    follow: &Follow,
    on_seek: Rc<dyn Fn(u64, &mut Window, &mut App)>,
    on_translate: Rc<dyn Fn(crate::translation::Act, &mut Window, &mut App)>,
) -> Option<AnyElement> {
    let reveal = t.reveal();
    if reveal <= 0. || matches!(t.phase, Phase::Loading) {
        return None;
    }
    let body: AnyElement = match &t.phase {
        Phase::Error(e) => div().text_color(c(0xff5e5e)).child(crate::t::transcript_error(&**e)).into_any_element(),
        Phase::Ready { sections, lang, language } => {
            let named = (!language.is_empty() && language != "en" && !lang.is_empty() && lang != "auto")
                .then(|| crate::langnames::name(language))
                .flatten();
            let label = |left: SharedString, right: AnyElement| {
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
                    .child(div().flex().items_center().gap(px(6.)).min_w_0().text_color(white_a(0.55)).child(right))
            };
            let lang_row = named.map(|name| {
                let country = if language == "pt" { portuguese_country(sections) } else { lang.as_str() };
                let flag = crate::langnames::flag(country).unwrap_or_else(|| "\u{1F30D}".into());
                label(
                    crate::t::transcript_language(),
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .children(crate::emoji::twemoji(&flag).map(|p| crate::pic::img(p).size(px(14.))))
                        .child(name)
                        .into_any_element(),
                )
            });
            if sections.is_empty() {
                return Some(card(reveal, &t.height, div().children(lang_row).child(div().child(crate::t::transcript_none())).into_any_element()));
            }
            use crate::inline::{Atom, Kind, Look, Target};
            let src = source(sections);
            let translated = tr.and_then(|t| t.text(&src));
            let tag = tr.filter(|t| t.source == src).and_then(crate::translation::tag);
            let section_ats: Rc<[u64]> = sections.iter().map(|s| s.at).collect();
            // A line per sentence when the translation kept them, so playback lights both.
            let lines: Option<Vec<&str>> = translated.map(|t| t.split('\n').collect());
            let line_ats: Option<Rc<[u64]>> = lines.as_ref().and_then(|l| match tr_ats {
                Some(a) if a.len() == l.len() => Some(a.into()),
                _ if l.len() == sections.len() => Some(section_ats.clone()),
                _ => None,
            });
            // Read along: past words bright, the spoken one on a pill gliding word to word, the
            // rest dimmed while it plays (or sits paused part way).
            let active = playing || (pos > 0 && (duration == 0 || pos < duration));
            let paragraph = |key: &str, texts: Vec<&str>, ats: Option<Rc<[u64]>>, base: Look, tag: Option<Atom>, sel: Option<crate::select::Key>| {
                let split: Vec<Vec<(&str, bool)>> = texts.iter().map(|t| words(t.trim())).collect();
                let word_ats: Option<Rc<[u64]>> = ats.as_deref().map(|a| word_ats(&split, a, duration).into());
                follow.lit.set(ats.as_deref().and_then(|a| current(a, pos, active)));
                let lit = word_ats.as_deref().and_then(|a| current(a, pos, active));
                let fade = follow.speak(lit);
                let was = follow.was.get();
                let dim = follow.pill.borrow().shown();
                // A replayed row would keep the old colours: draw again as they fade, and when
                // the next word starts.
                let again = if fade < 1. {
                    Some(Duration::ZERO)
                } else if playing {
                    let next = word_ats.as_deref().and_then(|a| a.get(lit.map_or(0, |l| l + 1)).copied());
                    next.filter(|&at| at != u64::MAX).map(|at| Duration::from_millis(at.saturating_sub(pos)))
                } else {
                    None
                };
                let unread = mix(READ, UNREAD, dim);
                let mut marked = None;
                let mut pill = None;
                let mut atoms = Vec::with_capacity(split.iter().map(|l| l.len() * 2).sum::<usize>() + 2);
                let mut w = 0;
                for (i, line) in split.iter().enumerate() {
                    for (j, &(word, spaced)) in line.iter().enumerate() {
                        if spaced || (j == 0 && i > 0) {
                            atoms.push(Atom::Text { text: " ".into(), look: base.clone(), kind: Kind::Plain });
                        }
                        let after = match lit {
                            Some(l) if w < l => READ,
                            _ => unread,
                        };
                        let color = if lit == Some(w) {
                            pill = Some(atoms.len());
                            mix(unread, ON_PILL, fade.min(dim))
                        } else if was == Some(w) {
                            mix(ON_PILL, after, fade)
                        } else {
                            after
                        };
                        if j == 0 && follow.lit.get() == Some(i) {
                            marked = Some(atoms.len());
                        }
                        let kind = if word_ats.is_some() { Kind::Seek(w as u32) } else { Kind::Plain };
                        atoms.push(Atom::Text { text: word.to_string().into(), look: Look { color, ..base.clone() }, kind });
                        w += 1;
                    }
                }
                if let Some(tag) = tag {
                    atoms.extend([Atom::Gap(4.), tag]);
                }
                let (on_seek, on_translate) = (on_seek.clone(), on_translate.clone());
                let mut el = crate::inline::inline(atoms, base).dir_auto().glide(pill, follow.pill.clone(), PILL).again_in(again);
                if let Some(at) = marked {
                    el = el.report_mark(at, follow.mark.clone());
                }
                let el = el
                    .id(SharedString::from(format!("{key}-{id}")))
                    .on_click(Rc::new(move |t, w, cx| match t {
                        Target::Seek(i) => {
                            if let Some(&at) = word_ats.as_deref().and_then(|a| a.get(i as usize)) {
                                on_seek(at, w, cx)
                            }
                        }
                        Target::Action(a) => {
                            if let Some(act) = crate::translation::parse(&a) {
                                on_translate(act, w, cx)
                            }
                        }
                        _ => {}
                    }));
                match sel {
                    Some(k) => el.selectable(k).into_any_element(),
                    None => el.into_any_element(),
                }
            };
            let big = Look { weight: gpui::FontWeight::SEMIBOLD, ..Look::new(crate::theme::INTER, 15., 22.5, READ) };
            let originals: Vec<&str> = sections.iter().map(|s| s.text.as_str()).collect();
            let body = match lines {
                Some(lines) => div().children(lang_row).child(paragraph("transcript-tr", lines, line_ats, big, tag, select)),
                None => div().children(lang_row).child(paragraph("transcript", originals, Some(section_ats), big, tag, select)),
            };
            body.into_any_element()
        }
        Phase::Loading => return None,
    };
    Some(card(reveal, &t.height, body))
}

fn card(reveal: f32, height: &Rc<std::cell::Cell<f32>>, body: AnyElement) -> AnyElement {
    let probe = height.clone();
    let inner = div()
        .relative()
        .flex_shrink_0()
        .px(px(14.))
        .py(px(12.))
        .child(body)
        .child(
            gpui::canvas(
                move |b, window, _| {
                    let h = f32::from(b.size.height);
                    if probe.replace(h) != h {
                        window.request_animation_frame();
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full(),
        );
    div()
        .mt(px(10. * reveal))
        .rounded(px(10.))
        .bg(ca(0, 0, 0, 0.3))
        .overflow_hidden()
        .opacity(reveal.max(0.2))
        // The natural height scaled, so the slide ends where the content does and follows it as it grows.
        .when(reveal < 1., |d| d.h(px(height.get() * reveal)))
        .child(inner)
        .into_any_element()
}

/// What a transcript's translation is made from: a line per sentence, so the translation comes
/// back a line per sentence too.
pub fn source(sentences: &[Section]) -> String {
    sentences.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("\n")
}

const ENDS: [char; 9] = ['.', '!', '?', '\u{2026}', '\u{3002}', '\u{FF01}', '\u{FF1F}', '\u{0964}', '\u{061F}'];
/// Past this, a sentence with no end in sight breaks at its next piece.
const LONGEST: usize = 180;

/// Whisper's pieces (about 30 characters each) as sentences, each timed by its first piece.
/// Casual speech often comes back unpunctuated, each new sentence only capitalised: those get
/// their full stop, so neither the reader nor a translation model sees run-ons.
pub fn sentences<'a>(pieces: impl IntoIterator<Item = (&'a str, u64)>, lang: &str) -> Vec<Section> {
    // German capitalises every noun, so a capital there starts nothing.
    let capitals_start = !matches!(lang, "de" | "lb");
    let mut out: Vec<Section> = Vec::new();
    let mut open = false;
    for (text, at) in pieces {
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        let first = text.split_whitespace().next().unwrap_or("");
        let capital = capitals_start
            && first.chars().next().is_some_and(char::is_uppercase)
            && !matches!(first.trim_end_matches([',', '.', '!', '?']), "I" | "I'm" | "I'll" | "I've" | "I'd"); // i18n-exempt: words the speech is matched against
        match out.last_mut() {
            Some(last) if open && !(capital || last.text.len() > LONGEST) => {
                last.text.push(' ');
                last.text.push_str(text);
            }
            Some(last) if open && capital => {
                if last.text.ends_with(',') {
                    last.text.pop();
                }
                last.text.push('.');
                out.push(Section { text: text.to_string(), at });
            }
            _ => out.push(Section { text: text.to_string(), at }),
        }
        open = !text.ends_with(ENDS);
    }
    out
}

/// Whisper names Portuguese without its country: Brazil's everyday words tell it from
/// Portugal's, and Brazil, with most of its speakers, wins a tie.
fn portuguese_country(sentences: &[Section]) -> &'static str {
    const BR: [&str; 14] = ["a gente", "tá", "tava", "tô", "pra", "pro", "você", "vocês", "ônibus", "celular", "legal", "cara", "banheiro", "geladeira"]; // i18n-exempt: words the speech is matched against
    const PT: [&str; 12] = ["estou a", "está a", "estava a", "estás", "tu", "autocarro", "telemóvel", "comboio", "casa de banho", "frigorífico", "fixe", "rapariga"]; // i18n-exempt: words the speech is matched against
    let mut text = String::with_capacity(sentences.iter().map(|s| s.text.len() + 2).sum());
    text.push(' ');
    for s in sentences {
        text.extend(s.text.chars().map(|c| if c.is_alphanumeric() { c.to_lowercase().next().unwrap_or(c) } else { ' ' }));
        text.push(' ');
    }
    let count = |words: &[&str]| words.iter().map(|w| text.matches(&format!(" {w} ")).count()).sum::<usize>();
    if count(&PT) > count(&BR) { "PT" } else { "BR" }
}

/// Speech in a format Whisper reads: a voice message, or a named file whose tags (once read)
/// name no track. Music shows its own lyrics or nothing.
pub fn supported(att: &vector_core::Attachment, tags_read: bool, music: bool) -> bool {
    ["wav", "mp3", "flac", "ogg", "opus", "oga", "m4a", "aac"].contains(&att.extension.as_str())
        && (att.name.is_empty() || (tags_read && !music))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(s: &[Section]) -> Vec<&str> {
        s.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn unpunctuated_speech_gets_its_sentences_back() {
        let pieces = [("Então, eu vou falar aqui", 0), (" Deixa eu só ler aqui", 1500), (" o que você mandou", 2600), (" O seu sonho foi muito fofo", 4000)];
        let s = sentences(pieces, "pt");
        assert_eq!(texts(&s), ["Então, eu vou falar aqui.", "Deixa eu só ler aqui o que você mandou.", "O seu sonho foi muito fofo"]);
        assert_eq!(s.iter().map(|s| s.at).collect::<Vec<_>>(), [0, 1500, 4000]);
    }

    #[test]
    fn punctuation_and_the_english_i_are_kept() {
        let s = sentences([("I think so.", 0), ("I'm sure", 900), (" I will go", 1800)], "en");
        assert_eq!(texts(&s), ["I think so.", "I'm sure I will go"]);
    }

    #[test]
    fn german_nouns_start_no_sentence() {
        let s = sentences([("ich habe einen", 0), (" Hund gesehen", 900)], "de");
        assert_eq!(texts(&s), ["ich habe einen Hund gesehen"]);
    }

    #[test]
    fn portuguese_names_its_country_by_its_words() {
        let say = |t: &str| vec![Section { text: t.into(), at: 0 }];
        assert_eq!(portuguese_country(&say("A gente tava numa viagem, você sabe")), "BR");
        assert_eq!(portuguese_country(&say("Estou a ver o comboio, tu vens?")), "PT");
        assert_eq!(portuguese_country(&say("Bom dia")), "BR");
    }
}

#[cfg(test)]
mod follow_tests {
    use super::*;
    use crate::inline::Mark;

    fn mark(top: f32) -> Option<Mark> {
        Some(Mark { top, bottom: top + 22., box_top: 100., box_bottom: 900. })
    }

    #[test]
    fn a_new_line_settles_near_the_top() {
        let d = follow_by(mark(700.), Some(5), Some(4), true, false, 0., 1000.).unwrap();
        assert_eq!(d, 400.);
    }

    #[test]
    fn the_reader_holds_the_view() {
        assert_eq!(follow_by(mark(700.), Some(5), Some(4), true, true, 0., 1000.), None);
        assert_eq!(follow_by(mark(700.), Some(5), Some(5), true, false, 0., 1000.), None);
        assert_eq!(follow_by(mark(700.), Some(5), None, false, false, 0., 1000.), None);
    }

    #[test]
    fn a_card_scrolled_away_is_left_alone() {
        assert_eq!(follow_by(mark(700.), Some(5), None, true, false, 950., 1900.), None);
    }
}

#[cfg(test)]
mod read_along_tests {
    use super::*;

    #[test]
    fn spaced_words_and_unspaced_characters() {
        assert_eq!(words("Make the thing, then"), [("Make", false), ("the", true), ("thing,", true), ("then", true)]);
        assert_eq!(words("我们走吧。"), [("我", false), ("们", false), ("走", false), ("吧。", false)]);
        assert_eq!(words("买了 iPhone了"), [("买", false), ("了", false), ("iPhone", true), ("了", false)]);
    }

    #[test]
    fn words_share_their_line_by_length_and_the_last_runs_to_the_end() {
        let lines = vec![words("aaa bbbbbbb"), words("cc")];
        let at = word_ats(&lines, &[1000, 3000], 4000);
        assert_eq!(at, [1000, 1666, 3000]);
        // An unknown length: the last line goes at the pace of the ones before.
        let lines = vec![words("aaa bbbbbbb"), words("ccc ddd")];
        assert_eq!(word_ats(&lines, &[0, 1200], 0), [0, 400, 1200, 1600]);
    }

    #[test]
    fn the_spoken_word_is_the_last_one_begun() {
        let at = [0, 400, 1200, 1600];
        assert_eq!(current(&at, 1300, true), Some(2));
        assert_eq!(current(&at, 1300, false), None);
    }
}

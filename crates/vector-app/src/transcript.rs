//! Voice transcription on Whisper (`Transcription.svelte`, `cTranscriber`): one transcript per
//! attachment, what it needs fetched on first use as one filling ring and a line saying what it
//! is, and the sections lit as the audio plays.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;
use web_time::Instant;

use gpui::{
    AnyElement, App, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::*, px, svg,
};

use crate::kit::Tipped as _;
use crate::media::Glide;
use crate::t;
use crate::theme::*;

/// What a transcription produced; mirrors `whisper::TranscriptionResult`.
#[derive(Clone, Default)]
pub struct Section {
    pub text: String,
    pub at: u64,
    /// When each timed piece of `text` was said, in order.
    pub times: Vec<Timed>,
}

/// A piece of a section's text (its bytes `off..off + len`) and when it was said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timed {
    pub off: u32,
    pub len: u32,
    pub ms: u64,
}

/// One of Whisper's pieces of text: when it starts, and its tokens with theirs.
pub struct Piece<'a> {
    pub text: &'a str,
    pub at: u64,
    pub tokens: Vec<(&'a str, u64)>,
}

pub enum Phase {
    Loading,
    Ready { sections: Vec<Section>, lang: String, language: String },
    Error(String),
}

/// What a transcription is doing before there are words.
#[derive(Clone, PartialEq, Debug)]
enum Step {
    /// The files every language needs.
    Setup,
    /// Naming the language, now those are here.
    Listening,
    /// A language's file, by its name.
    Getting(SharedString),
    /// A model that reads every language.
    Whole,
    Writing,
}

/// The files a first transcription needs, told as one job on one ring however many they are.
pub struct Making {
    step: Step,
    /// The step in words, and since when: it trails `step` so a quick one doesn't flash by.
    shown: (Step, Instant),
    /// Where the ring is headed, and the way there.
    goal: f32,
    fill: Glide,
    /// Where the ring stood as this step began.
    from: f32,
    /// The file on its way, the bytes of the step's files before it, and its own.
    file: String,
    before: u64,
    got: u64,
    total: u64,
    /// How far along the step in words got, while it trails the real one.
    last: (u64, u64),
    failed: bool,
}

/// What [`Step::Setup`] fetches in all, and the share of the ring that is.
const SETUP_BYTES: u64 = VAD_BYTES + 3_877_996;
const VAD_BYTES: u64 = 1_936_861;
const SETUP_SHARE: f32 = 15.;
/// The shortest a line of it stays up.
const DWELL: Duration = Duration::from_millis(700);
/// The arc that turns while there is nothing to measure.
const TURNING: f32 = 0.25;

/// How much of [`Step::Setup`] is here with `got` of one of its files, and what it comes to.
pub fn setup_so_far(file: &str, got: u64) -> (u64, u64) {
    let before = if file == "tinylid.bin" { VAD_BYTES } else { 0 };
    ((before + got).min(SETUP_BYTES), SETUP_BYTES)
}

/// A download report as the transcription tells it.
pub struct Fetched<'a> {
    pub file: &'a str,
    /// The language it is for, by name.
    pub language: Option<&'a str>,
    pub pct: f32,
    pub got: u64,
    pub total: u64,
}

impl Making {
    fn new(step: Step) -> Self {
        let now = Instant::now();
        Making { shown: (step.clone(), now), step, goal: 0., fill: Glide::still(0., now), from: 0., file: String::new(), before: 0, got: 0, total: 0, last: (0, 0), failed: false }
    }

    fn fetching(&self) -> bool {
        !self.failed && matches!(self.step, Step::Setup | Step::Getting(_) | Step::Whole)
    }

    fn begin(&mut self, step: Step) {
        if self.step == step {
            return;
        }
        if self.step == self.shown.0 {
            self.last = self.sizes();
        }
        (self.step, self.from) = (step, self.goal);
        self.file.clear();
        (self.before, self.got, self.total) = (0, 0, 0);
    }

    /// The step's bytes so far, and in all.
    fn sizes(&self) -> (u64, u64) {
        match self.step {
            Step::Setup => (self.before + self.got, (self.before + self.total).max(SETUP_BYTES)),
            _ => (self.got, self.total),
        }
    }

    fn report(&mut self, f: &Fetched) {
        match f.language {
            Some(l) => self.begin(Step::Getting(l.to_string().into())),
            None if matches!(self.step, Step::Listening | Step::Writing) => self.begin(Step::Setup),
            None => {}
        }
        if self.file != f.file {
            self.before += self.total;
            self.file = f.file.to_string();
        }
        (self.got, self.total) = (f.got, f.total);
        let (got, total) = self.sizes();
        let share = if total > 0 { got as f32 / total as f32 } else { f.pct / 100. };
        let ceiling = if self.step == Step::Setup { SETUP_SHARE.max(self.from) } else { 100. };
        self.head_for(self.from + (ceiling - self.from) * share.clamp(0., 1.));
    }

    /// The ring only ever fills.
    fn head_for(&mut self, pct: f32) {
        self.goal = self.goal.max(pct);
        self.fill.aim(self.goal, Instant::now());
    }

    /// A file is in, or was given up on, which the transcription itself will say.
    fn landed(&mut self, file: &str) {
        match self.step {
            Step::Setup if file == "tinylid.bin" => self.begin(Step::Listening),
            Step::Getting(_) | Step::Whole if self.goal >= 99.5 => self.begin(Step::Writing),
            _ => {}
        }
    }

    /// The same fetch from the start, after one that failed.
    fn again(&mut self) {
        let step = self.step.clone();
        *self = Making { shown: self.shown.clone(), ..Making::new(step) };
    }

    /// Brings the words up to the step, once the last ones have had their time.
    fn settle(&mut self) {
        if self.shown.0 != self.step && self.shown.1.elapsed() >= DWELL {
            self.shown = (self.step.clone(), Instant::now());
        }
    }

    /// How much of the ring is drawn at `now`: what is fetched, then a short turning arc.
    fn arc(&self) -> impl Fn() -> f32 + 'static {
        let (fill, resting) = (self.fill, self.shown.0 == Step::Writing);
        let since = self.shown.1;
        move || {
            let full = (fill.at(Instant::now()) / 100.).clamp(0.04, 1.);
            if !resting {
                return full;
            }
            let x = (since.elapsed().as_secs_f32() / 0.5).min(1.);
            full + (TURNING - full) * x * x * (3. - 2. * x)
        }
    }

    /// `.transcribe-making`: what is happening, over why and how far along.
    fn line(&self, id: &str, on_retry: Rc<dyn Fn(&mut Window, &mut App)>) -> AnyElement {
        let (step, since) = &self.shown;
        let once = matches!(step, Step::Setup | Step::Getting(_) | Step::Whole);
        let (title, why): (SharedString, SharedString) = if self.failed {
            (t::transcript_fetch_failed().into(), t::transcript_fetch_failed_why().into())
        } else {
            let title = match step {
                Step::Setup | Step::Whole => t::transcript_setup().into(),
                Step::Listening => t::transcript_listening().into(),
                Step::Getting(name) => t::transcript_getting_language(&**name).into(),
                Step::Writing => t::transcript_writing().into(),
            };
            (title, if once { t::transcript_once().into() } else { t::transcript_on_device().into() })
        };
        let mb = |b: u64| b as f64 / (1024. * 1024.);
        let sizes = (once && !self.failed).then(|| if self.step == *step { self.sizes() } else { self.last });
        let sizes = sizes.filter(|(got, _)| *got > 0).map(|(got, total)| t::progress_mb(mb(got), mb(total)));
        let fresh = if self.failed { 1. } else { (since.elapsed().as_secs_f32() / 0.25).min(1.) };
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(14.))
                            .line_height(px(19.))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(READ)
                            .opacity(fresh)
                            .truncate()
                            .child(title),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(5.))
                            .text_size(px(12.))
                            .line_height(px(16.))
                            .text_color(white_a(0.5))
                            .child(div().min_w_0().truncate().child(why))
                            .children(sizes.map(|s| {
                                div()
                                    .flex()
                                    .flex_shrink_0()
                                    .gap(px(5.))
                                    .font_features(crate::kit::tabular())
                                    .child("\u{b7}")
                                    .child(s)
                            })),
                    ),
            )
            .when(self.failed, |d| {
                d.child(
                    div()
                        .id(SharedString::from(format!("transcribe-retry-{id}")))
                        .flex_shrink_0()
                        .px(px(11.))
                        .py(px(6.))
                        .rounded(px(8.))
                        .bg(white_a(0.07))
                        .text_size(px(12.5))
                        .line_height(px(16.))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(white_a(0.85))
                        .cursor_pointer()
                        .hover(|s| s.bg(white_a(0.12)))
                        .on_click(move |_, w, cx| {
                            cx.stop_propagation();
                            on_retry(w, cx)
                        })
                        .child(t::transfer_try_again()),
                )
            })
            .into_any_element()
    }
}

pub struct Transcript {
    pub phase: Phase,
    pub open: bool,
    /// When it was asked for: with several under way, the first is the one being fetched for.
    asked: Instant,
    making: Option<Making>,
    /// When `open` last changed, for the slide.
    since: Instant,
    /// Read along in the timeline, the pop-out and the in-game overlay: one each, as a place
    /// drawn at its own width would pull a shared pill to its own word box every frame.
    pub chat: Follow,
    pub pop: Follow,
    pub over: Follow,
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
    /// The card's natural height as last laid out here, which the slide runs to.
    height: Rc<std::cell::Cell<f32>>,
    /// The height the card was at as its contents changed, for it to grow from. 0 slides it open.
    from: std::cell::Cell<f32>,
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
            height: Default::default(),
            from: Default::default(),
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
    fn new() -> Self {
        let now = Instant::now();
        Transcript { phase: Phase::Loading, open: false, asked: now, making: None, since: now, chat: Follow::default(), pop: Follow::default(), over: Follow::default() }
    }

    fn slide(&mut self, open: bool) {
        (self.open, self.since) = (open, Instant::now());
        for f in [&self.chat, &self.pop, &self.over] {
            f.from.set(0.);
        }
    }

    /// The card's contents changed: it grows from where it stands.
    fn morph(&mut self) {
        (self.open, self.since) = (true, Instant::now());
        for f in [&self.chat, &self.pop, &self.over] {
            f.from.set(f.height.get());
        }
    }

    /// Whether a press on its button stops a download. Not in the first moment, where it is the
    /// second half of a double click.
    pub fn stoppable(&self) -> bool {
        matches!(self.phase, Phase::Loading)
            && self.asked.elapsed() > Duration::from_millis(500)
            && self.making.as_ref().is_some_and(Making::fetching)
    }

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
            || self.over.animating()
    }
}

#[derive(Default)]
pub struct Transcripts {
    by_att: HashMap<String, Transcript>,
    /// The lines a translation was made from, with their timings, where they aren't the
    /// transcript's own (Whisper's English).
    ats: HashMap<String, Vec<Section>>,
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
                t.slide(!t.open);
                None
            }
            // The line that said it failed says it is trying again.
            Some(t) if t.open && t.making.is_some() => {
                (t.phase, t.asked) = (Phase::Loading, Instant::now());
                if let Some(m) = &mut t.making {
                    m.again();
                }
                Some(Job { att: att.to_string() })
            }
            _ => {
                self.by_att.insert(att.to_string(), Transcript::new());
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

    pub fn translated_ats(&self, att: &str) -> Option<&[Section]> {
        self.ats.get(att).map(Vec::as_slice)
    }

    pub fn set_translated_ats(&mut self, att: &str, ats: Vec<Section>) {
        self.ats.insert(att.to_string(), ats);
    }

    pub fn landed(&mut self, att: &str, phase: Phase) {
        let t = self.by_att.entry(att.to_string()).or_insert_with(Transcript::new);
        // The reader stopped it: the button offers it again.
        let stopped = matches!(&phase, Phase::Error(e) if e == CANCELLED);
        if matches!(phase, Phase::Error(_)) && let Some(m) = &mut t.making {
            m.failed = !stopped && m.fetching();
        }
        if t.making.as_ref().is_some_and(|m| !m.failed && !stopped) {
            t.making = None;
        }
        t.phase = phase;
        match (stopped, t.open) {
            (true, true) => t.slide(false),
            (true, false) => {}
            (false, true) => t.morph(),
            (false, false) => t.slide(true),
        }
    }

    /// `att` needs a model that isn't here: a `whole` one, or the files every language needs.
    pub fn expect(&mut self, att: &str, whole: bool) {
        if let Some(t) = self.by_att.get_mut(att).filter(|t| t.making.is_none()) {
            t.making = Some(Making::new(if whole { Step::Whole } else { Step::Setup }));
            t.slide(true);
        }
    }

    /// The transcription a download now is for: the first asked for, as they are made in turn.
    fn first(&mut self) -> Option<&mut Transcript> {
        self.by_att.values_mut().filter(|t| matches!(t.phase, Phase::Loading)).min_by_key(|t| t.asked)
    }

    /// Bytes arrived. `own`: fetched by a transcription, not from Settings.
    pub fn progress(&mut self, own: bool, f: &Fetched) {
        let Some(t) = self.first().filter(|t| own || t.making.is_some()) else { return };
        if t.making.is_none() {
            t.making = Some(Making::new(f.language.map_or(Step::Setup, |l| Step::Getting(l.to_string().into()))));
            t.slide(true);
        }
        if let Some(m) = &mut t.making {
            m.report(f);
        }
    }

    pub fn fetched(&mut self, file: &str) {
        if let Some(m) = self.first().and_then(|t| t.making.as_mut()) {
            m.landed(file);
        }
    }

    /// Whether anything is being fetched for a transcription.
    pub fn fetching(&self) -> bool {
        self.by_att.values().any(|t| matches!(t.phase, Phase::Loading) && t.making.as_ref().is_some_and(Making::fetching))
    }

    /// Whether the card of `att` draws anew each frame.
    pub fn moving(&self, att: &str) -> bool {
        self.by_att.get(att).is_some_and(Transcript::moving)
    }

    /// One frame: true while anything still moves.
    pub fn tick(&mut self) -> bool {
        for m in self.by_att.values_mut().filter_map(|t| t.making.as_mut()) {
            m.settle();
        }
        self.by_att.values().any(|t| t.moving())
    }
}

const CANCELLED: &str = "Download cancelled"; // i18n-exempt: sentinel, never shown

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

/// How long the last timed piece of a line is taken to last, where nothing follows it.
const LAST_PIECE_MS: u64 = 350;

/// When each word is spoken. A line said as `timing`'s own text takes its pieces' times, a word
/// starting part way into a piece that far into it; any other (a translation) shares out the
/// span its source was spoken over by word length, as does a line with no times, running to the
/// next line or `end`, or at the pace of the lines before when that's unknown.
fn word_ats(texts: &[&str], lines: &[Vec<(&str, bool)>], timing: &[Section], end: u64) -> Vec<u64> {
    let weight = |w: &str| w.chars().count() as f32 + 1.;
    let weights: Vec<f32> = lines.iter().map(|l| l.iter().map(|(w, _)| weight(w)).sum()).collect();
    let (mut spoken, mut said) = (0., 0.);
    for i in 1..lines.len().min(timing.len()) {
        spoken += timing[i].at.saturating_sub(timing[i - 1].at) as f32;
        said += weights[i - 1];
    }
    let pace = if said > 0. && spoken > 0. { spoken / said } else { 65. };
    let mut out = Vec::with_capacity(lines.iter().map(Vec::len).sum());
    for (i, line) in lines.iter().enumerate() {
        let Some(src) = timing.get(i) else {
            out.extend(std::iter::repeat_n(u64::MAX, line.len()));
            continue;
        };
        let next = timing.get(i + 1).map_or(end, |s| s.at);
        if !src.times.is_empty() && texts.get(i).is_some_and(|t| *t == src.text) {
            let base = texts[i].as_ptr() as usize;
            for (w, _) in line {
                out.push(piece_at(&src.times, (w.as_ptr() as usize - base) as u32, next));
            }
            continue;
        }
        let (start, stop) = match (src.times.first(), src.times.last()) {
            (Some(a), Some(b)) => (a.ms.max(src.at), (b.ms + LAST_PIECE_MS).min(next.max(b.ms))),
            _ => (src.at, next),
        };
        let span = if stop > start { (stop - start) as f32 } else { weights[i] * pace };
        let mut gone = 0.;
        for (w, _) in line {
            out.push(start + (span * gone / weights[i].max(1.)) as u64);
            gone += weight(w);
        }
    }
    // Alignment can put a piece a little before the one ahead of it.
    let mut floor = 0;
    for at in out.iter_mut().filter(|a| **a != u64::MAX) {
        floor = (*at).max(floor);
        *at = floor;
    }
    out
}

/// When the byte at `off` was said: its piece's time, or that far between it and the next.
fn piece_at(times: &[Timed], off: u32, next_line: u64) -> u64 {
    let j = times.partition_point(|t| t.off <= off);
    let Some(p) = j.checked_sub(1).map(|j| times[j]) else { return times[0].ms };
    let into = off.saturating_sub(p.off);
    if into == 0 || into >= p.len {
        return p.ms;
    }
    let after = times.get(j).map_or((p.ms + LAST_PIECE_MS).min(next_line.max(p.ms)), |t| t.ms.max(p.ms));
    p.ms + ((after - p.ms) as f32 * into as f32 / p.len as f32) as u64
}

/// The index of the section under the playhead, while playing.
fn current(ats: &[u64], pos: u64, playing: bool) -> Option<usize> {
    if !playing {
        return None;
    }
    ats.iter().rposition(|&at| pos >= at)
}

/// What a press on the transcribe button does next.
pub fn tip(t: Option<&Transcript>) -> SharedString {
    match t.map(|t| (&t.phase, t.open)) {
        Some((Phase::Loading, _)) if t.is_some_and(Transcript::stoppable) => t::settings_voice_cancel_download().into(),
        Some((Phase::Ready { .. }, true)) => t::popout_transcript_hide().into(),
        Some((Phase::Ready { .. }, false)) => t::popout_transcript_show().into(),
        _ => t::popout_transcribe().into(),
    }
}

/// The transcribe button's face, `size` across: its icon, or while it works the progress ring,
/// with a cross where a press stops it. `group` is the button's hover group.
pub fn face(t: Option<&Transcript>, size: f32, icon: f32, accent: gpui::Hsla, group: SharedString) -> AnyElement {
    let (path, lit) = match t.map(|t| (&t.phase, t.open)) {
        Some((Phase::Loading, _)) => {
            let making = t.and_then(|t| t.making.as_ref());
            let (thick, period) = (2.5, 2.);
            let ring = match making {
                Some(m) => crate::attachments::spinner_with(size, thick, period, m.arc(), white_a(0.16), accent),
                None => crate::attachments::spinner(size, thick, 1.2, TURNING, white_a(0.16), accent),
            };
            return div()
                .relative()
                .size(px(size))
                .child(ring)
                .when(making.is_some_and(Making::fetching), |d| {
                    d.child(
                        div().absolute().inset_0().flex().items_center().justify_center().child(
                            svg().path("icons/x.svg").size(px(size * 0.5)).text_color(white_a(0.45)).group_hover(group, |s| s.text_color(white_a(0.95))),
                        ),
                    )
                })
                .into_any_element();
        }
        Some((Phase::Ready { .. }, true)) => ("icons/file-minus.svg", true),
        _ => ("icons/file-plus.svg", false),
    };
    svg().path(path).size(px(icon)).text_color(if lit { accent } else { white_a(0.7) }).into_any_element()
}

/// `.audio-transcribe-btn` in its transcript role.
pub fn button(id: &str, t: Option<&Transcript>, accent: gpui::Hsla, on: Rc<dyn Fn(&mut Window, &mut App)>) -> AnyElement {
    let busy = t.is_some_and(|t| matches!(t.phase, Phase::Loading));
    let still = busy && !t.is_some_and(Transcript::stoppable);
    let id = SharedString::from(format!("audio-transcribe-{id}"));
    div()
        .id(id.clone())
        .group(id.clone())
        .tip(tip(t))
        .size(px(34.))
        .ml(px(10.))
        .flex_shrink_0()
        .rounded(px(8.))
        .border_1()
        .border_color(if busy { gpui::transparent_black() } else { c(0x363636) })
        .flex()
        .items_center()
        .justify_center()
        .when(!still, |d| d.cursor_pointer())
        .when(!busy, |d| d.hover(|s| s.bg(white_a(0.07))))
        .on_click(move |_, w, cx| {
            cx.stop_propagation();
            on(w, cx)
        })
        .child(face(t, 26., 17., accent, id))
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
    tr_ats: Option<&[Section]>,
    follow: &Follow,
    on_seek: Rc<dyn Fn(u64, &mut Window, &mut App)>,
    on_translate: Rc<dyn Fn(crate::translation::Act, &mut Window, &mut App)>,
    on_retry: Rc<dyn Fn(&mut Window, &mut App)>,
) -> Option<AnyElement> {
    let reveal = t.reveal();
    if reveal <= 0. {
        return None;
    }
    if let Some(m) = &t.making {
        return Some(card(reveal, follow, m.line(id, on_retry)));
    }
    let body: AnyElement = match &t.phase {
        Phase::Error(e) if e == CANCELLED => return None,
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
                return Some(card(reveal, follow, div().children(lang_row).child(div().child(crate::t::transcript_none())).into_any_element()));
            }
            use crate::inline::{Atom, Kind, Look, Target};
            let src = source(sections);
            let translated = tr.and_then(|t| t.text(&src));
            let tag = tr.filter(|t| t.source == src).and_then(crate::translation::tag);
            // A line per sentence when the translation kept them, so playback lights both.
            let lines: Option<Vec<&str>> = translated.map(|t| t.split('\n').collect());
            let line_ats: Option<&[Section]> = lines.as_ref().and_then(|l| match tr_ats {
                Some(a) if a.len() == l.len() => Some(a),
                _ if l.len() == sections.len() => Some(sections.as_slice()),
                _ => None,
            });
            // Read along: past words bright, the spoken one on a pill gliding word to word, the
            // rest dimmed while it plays (or sits paused part way).
            let active = playing || (pos > 0 && (duration == 0 || pos < duration));
            let paragraph = |key: &str, texts: Vec<&str>, timing: Option<&[Section]>, base: Look, tag: Option<Atom>, sel: Option<crate::select::Key>| {
                let texts: Vec<&str> = texts.iter().map(|t| t.trim()).collect();
                let split: Vec<Vec<(&str, bool)>> = texts.iter().map(|t| words(t)).collect();
                let word_ats: Option<Rc<[u64]>> = timing.map(|t| word_ats(&texts, &split, t, duration).into());
                let ats: Option<Vec<u64>> = timing.map(|t| t.iter().map(|s| s.at).collect());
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
                None => div().children(lang_row).child(paragraph("transcript", originals, Some(sections.as_slice()), big, tag, select)),
            };
            body.into_any_element()
        }
        Phase::Loading => return None,
    };
    Some(card(reveal, follow, body))
}

fn card(reveal: f32, follow: &Follow, body: AnyElement) -> AnyElement {
    let height = &follow.height;
    let from = follow.from.get();
    let grown = from > 0.;
    let probe = height.clone();
    let inner = div()
        .relative()
        .flex_shrink_0()
        .px(px(14.))
        .py(px(12.))
        .child(div().when(grown, |d| d.opacity(reveal)).child(body))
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
        .mt(px(if grown { 10. } else { 10. * reveal }))
        .rounded(px(10.))
        .bg(ca(0, 0, 0, 0.3))
        .overflow_hidden()
        .when(!grown, |d| d.opacity(reveal.max(0.2)))
        // The natural height scaled, so the slide ends where the content does and follows it as it grows.
        .when(reveal < 1., |d| d.h(px(from + (height.get() - from) * reveal)))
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

/// Whisper's pieces (about 30 characters each) as sentences, each timed by its first piece and
/// keeping its tokens' times. Casual speech often comes back unpunctuated, each new sentence only
/// capitalised: those get their full stop, so neither the reader nor a translation model sees
/// run-ons.
pub fn sentences<'a>(pieces: impl IntoIterator<Item = Piece<'a>>, lang: &str) -> Vec<Section> {
    // German capitalises every noun, so a capital there starts nothing.
    let capitals_start = !matches!(lang, "de" | "lb");
    let mut out: Vec<Section> = Vec::new();
    let mut open = false;
    for Piece { text: raw, at, tokens } in pieces {
        let text = raw.trim();
        if text.is_empty() {
            continue;
        }
        let first = text.split_whitespace().next().unwrap_or("");
        let capital = capitals_start
            && first.chars().next().is_some_and(char::is_uppercase)
            && !matches!(first.trim_end_matches([',', '.', '!', '?']), "I" | "I'm" | "I'll" | "I've" | "I'd"); // i18n-exempt: words the speech is matched against
        let lead = raw.len() - raw.trim_start().len();
        match out.last_mut() {
            Some(last) if open && !(capital || last.text.len() > LONGEST) => {
                last.text.push(' ');
                let base = last.text.len();
                last.text.push_str(text);
                last.times.extend(timed(raw, lead, text.len(), &tokens, base));
            }
            Some(last) if open && capital => {
                if last.text.ends_with(',') {
                    last.text.pop();
                }
                last.text.push('.');
                out.push(Section { text: text.to_string(), at, times: timed(raw, lead, text.len(), &tokens, 0) });
            }
            _ => out.push(Section { text: text.to_string(), at, times: timed(raw, lead, text.len(), &tokens, 0) }),
        }
        open = !text.ends_with(ENDS);
    }
    out
}

/// A piece's tokens placed in its trimmed text (`lead` bytes in, `len` long), which starts `base`
/// bytes into its sentence. Tokens that don't spell the piece out are left untimed.
fn timed(raw: &str, lead: usize, len: usize, tokens: &[(&str, u64)], base: usize) -> Vec<Timed> {
    let mut rest = raw;
    for (tok, _) in tokens {
        match rest.strip_prefix(tok) {
            Some(r) => rest = r,
            None => return Vec::new(),
        }
    }
    if !rest.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(tokens.len());
    let mut at = 0;
    for &(tok, ms) in tokens {
        let start = at + (tok.len() - tok.trim_start().len());
        let stop = (at + tok.trim_end().len()).max(start);
        at += tok.len();
        let (start, stop) = (start.max(lead) - lead, stop.saturating_sub(lead).min(len));
        if stop > start {
            out.push(Timed { off: (base + start) as u32, len: (stop - start) as u32, ms });
        }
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

    fn untimed<'a>(pieces: impl IntoIterator<Item = (&'a str, u64)>) -> Vec<Piece<'a>> {
        pieces.into_iter().map(|(text, at)| Piece { text, at, tokens: Vec::new() }).collect()
    }

    fn texts(s: &[Section]) -> Vec<&str> {
        s.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn unpunctuated_speech_gets_its_sentences_back() {
        let pieces = [("Então, eu vou falar aqui", 0), (" Deixa eu só ler aqui", 1500), (" o que você mandou", 2600), (" O seu sonho foi muito fofo", 4000)];
        let s = sentences(untimed(pieces), "pt");
        assert_eq!(texts(&s), ["Então, eu vou falar aqui.", "Deixa eu só ler aqui o que você mandou.", "O seu sonho foi muito fofo"]);
        assert_eq!(s.iter().map(|s| s.at).collect::<Vec<_>>(), [0, 1500, 4000]);
    }

    #[test]
    fn punctuation_and_the_english_i_are_kept() {
        let s = sentences(untimed([("I think so.", 0), ("I'm sure", 900), (" I will go", 1800)]), "en");
        assert_eq!(texts(&s), ["I think so.", "I'm sure I will go"]);
    }

    #[test]
    fn german_nouns_start_no_sentence() {
        let s = sentences(untimed([("ich habe einen", 0), (" Hund gesehen", 900)]), "de");
        assert_eq!(texts(&s), ["ich habe einen Hund gesehen"]);
    }

    #[test]
    fn portuguese_names_its_country_by_its_words() {
        let say = |t: &str| vec![Section { text: t.into(), ..Default::default() }];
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

    fn at(at: u64, text: &str) -> Section {
        Section { text: text.into(), at, times: Vec::new() }
    }

    fn ats(texts: &[&str], timing: &[Section], end: u64) -> Vec<u64> {
        let lines: Vec<_> = texts.iter().map(|t| words(t)).collect();
        word_ats(texts, &lines, timing, end)
    }

    #[test]
    fn untimed_words_share_their_line_by_length_and_the_last_runs_to_the_end() {
        assert_eq!(ats(&["aaa bbbbbbb", "cc"], &[at(1000, "aaa bbbbbbb"), at(3000, "cc")], 4000), [1000, 1666, 3000]);
        // An unknown length: the last line goes at the pace of the ones before.
        assert_eq!(ats(&["aaa bbbbbbb", "ccc ddd"], &[at(0, "x"), at(1200, "y")], 0), [0, 400, 1200, 1600]);
    }

    fn whisper(pieces: &[(&'static str, u64, &[(&'static str, u64)])]) -> Vec<Section> {
        let pieces = pieces.iter().map(|&(text, at, tokens)| Piece { text, at, tokens: tokens.to_vec() });
        sentences(pieces, "en")
    }

    #[test]
    fn spoken_words_take_their_tokens_times_and_a_pause_holds() {
        let s = whisper(&[
            (" Hey, it's me.", 60, &[(" Hey", 120), (",", 360), (" it", 660), ("'s", 740), (" me", 900), (".", 1360)]),
            (" So I picked up the sourdough", 6000, &[(" So", 6240), (" I", 6320), (" picked", 6540), (" up", 6740), (" the", 6860), (" sour", 7120), ("d", 7260), ("ough", 7260)]),
        ]);
        assert_eq!(s.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["Hey, it's me.", "So I picked up the sourdough"]);
        let texts: Vec<&str> = s.iter().map(|s| s.text.as_str()).collect();
        // \"So\" waits out the silence after \"me.\" rather than starting where the piece does.
        assert_eq!(ats(&texts, &s, 9000), [120, 660, 900, 6240, 6320, 6540, 6740, 6860, 7120]);
    }

    #[test]
    fn a_character_part_way_into_its_token_is_said_that_far_in() {
        let s = whisper(&[("我们走吧", 0, &[("我们", 1000), ("走", 1400), ("吧", 1600)])]);
        let texts = [s[0].text.as_str()];
        assert_eq!(ats(&texts, &s, 3000), [1000, 1200, 1400, 1600]);
    }

    #[test]
    fn tokens_that_dont_spell_the_text_leave_it_estimated() {
        let s = whisper(&[(" one two", 0, &[(" one", 100), (" tw", 500)])]);
        assert!(s[0].times.is_empty());
    }

    #[test]
    fn a_translation_is_spread_over_the_speech_of_its_line() {
        let s = whisper(&[
            (" Hey there.", 0, &[(" Hey", 500), (" there", 900), (".", 1200)]),
            (" Bye.", 5000, &[(" Bye", 5100), (".", 5400)]),
        ]);
        // The pause after line one isn't spoken: its words fit in 500..1550, not 500..5000.
        assert_eq!(ats(&["Hallo du da.", "Tschüss."], &s, 6000), [500, 984, 1226, 5100]);
    }

    #[test]
    fn the_spoken_word_is_the_last_one_begun() {
        let at = [0, 400, 1200, 1600];
        assert_eq!(current(&at, 1300, true), Some(2));
        assert_eq!(current(&at, 1300, false), None);
    }
}

#[cfg(test)]
mod making_tests {
    use super::*;

    fn at<'a>(file: &'a str, language: Option<&'a str>, got: u64, total: u64) -> Fetched<'a> {
        Fetched { file, language, pct: 100. * got as f32 / total as f32, got, total }
    }

    fn asked() -> Transcripts {
        let mut t = Transcripts::default();
        assert!(t.toggle("a").is_some());
        t
    }

    fn making(t: &Transcripts) -> &Making {
        t.get("a").unwrap().making.as_ref().unwrap()
    }

    const VAD: u64 = 1_936_861;
    const LID: u64 = 3_877_996;

    #[test]
    fn three_files_fill_one_ring_once() {
        let mut t = asked();
        let mut last = 0.;
        let mut go = |t: &mut Transcripts, file: &str, language: Option<&str>, total: u64| {
            for k in 1..=4 {
                t.progress(true, &at(file, language, total * k / 4, total));
                let goal = making(t).goal;
                assert!(goal >= last && goal <= 100., "{file}: {last} then {goal}");
                last = goal;
            }
            t.fetched(file);
        };
        go(&mut t, "silero_vad.onnx", None, VAD);
        assert_eq!(making(&t).step, Step::Setup);
        go(&mut t, "tinylid.bin", None, LID);
        assert_eq!(making(&t).step, Step::Listening);
        assert!((making(&t).goal - SETUP_SHARE).abs() < 0.01);
        assert!(!t.fetching());
        go(&mut t, "fr", Some("French"), 36_000_000);
        assert_eq!(making(&t).step, Step::Writing);
        assert_eq!(making(&t).goal, 100.);
    }

    #[test]
    fn a_language_alone_has_the_whole_ring() {
        let mut t = asked();
        t.progress(true, &at("fr", Some("French"), 10, 100));
        assert_eq!(making(&t).step, Step::Getting("French".into()));
        assert!((making(&t).goal - 10.).abs() < 0.01);
        assert!(t.get("a").unwrap().open);
    }

    #[test]
    fn a_download_from_settings_opens_no_card() {
        let mut t = asked();
        t.progress(false, &at("large-v3", None, 10, 100));
        assert!(t.get("a").unwrap().making.is_none());
        t.expect("a", true);
        t.progress(false, &at("large-v3", None, 10, 100));
        assert_eq!(making(&t).step, Step::Whole);
    }

    #[test]
    fn a_lost_connection_offers_another_go() {
        let mut t = asked();
        t.progress(true, &at("fr", Some("French"), 40, 100));
        t.fetched("fr");
        t.landed("a", Phase::Error("timed out".into()));
        assert!(making(&t).failed && t.get("a").unwrap().open && !t.fetching());
        assert!(t.toggle("a").is_some());
        let m = making(&t);
        assert!(!m.failed && m.goal == 0. && m.step == Step::Getting("French".into()));
        assert!(t.fetching());
    }

    #[test]
    fn stopping_slides_it_shut() {
        let mut t = asked();
        t.progress(true, &at("fr", Some("French"), 40, 100));
        t.landed("a", Phase::Error(CANCELLED.into()));
        assert!(!t.get("a").unwrap().open && !making(&t).failed);
        assert!(t.toggle("a").is_some());
        assert!(t.get("a").unwrap().making.is_none());
    }

    #[test]
    fn words_take_the_line_s_place() {
        let mut t = asked();
        t.progress(true, &at("fr", Some("French"), 100, 100));
        t.get("a").unwrap().chat.height.set(61.);
        t.landed("a", Phase::Ready { sections: Vec::new(), lang: "auto".into(), language: "fr".into() });
        let t = t.get("a").unwrap();
        assert!(t.making.is_none() && t.open);
        assert_eq!(t.chat.from.get(), 61.);
    }

    #[test]
    fn the_first_asked_for_is_the_one_told() {
        let mut t = asked();
        std::thread::sleep(Duration::from_millis(2));
        assert!(t.toggle("b").is_some());
        t.progress(true, &at("fr", Some("French"), 10, 100));
        assert!(t.get("a").unwrap().making.is_some() && t.get("b").unwrap().making.is_none());
    }

    #[test]
    fn nonsense_reports_stay_on_the_ring() {
        let mut t = asked();
        for (got, total) in [(0, 0), (u64::MAX / 4, 1), (5, 0), (1, u64::MAX / 4)] {
            for language in [None, Some("French")] {
                t.progress(true, &Fetched { file: "x", language, pct: f32::NAN, got, total });
                t.fetched("x");
                let goal = making(&t).goal;
                assert!((0. ..=100.).contains(&goal), "{got}/{total}: {goal}");
            }
        }
    }
}

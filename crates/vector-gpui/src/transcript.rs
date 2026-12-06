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
                    Transcript { phase: Phase::Loading, open: false, since: Instant::now(), height: Default::default() },
                );
                Some(Job { att: att.to_string() })
            }
        }
    }

    pub fn translated_ats(&self, att: &str) -> Option<&[u64]> {
        self.ats.get(att).map(Vec::as_slice)
    }

    pub fn set_translated_ats(&mut self, att: &str, ats: Vec<u64>) {
        self.ats.insert(att.to_string(), ats);
    }

    pub fn landed(&mut self, att: &str, phase: Phase) {
        self.by_att.insert(att.to_string(), Transcript { phase, open: true, since: Instant::now(), height: Default::default() });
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
    accent: gpui::Hsla,
    select: Option<crate::select::Key>,
    tr: Option<&crate::translation::Translation>,
    tr_ats: Option<&[u64]>,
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
            let paragraph = |key: &str, texts: Vec<&str>, ats: Option<Rc<[u64]>>, base: Look, tag: Option<Atom>, sel: Option<crate::select::Key>| {
                let lit = ats.as_deref().and_then(|a| current(a, pos, playing));
                let mut atoms = Vec::with_capacity(texts.len() * 2 + 1);
                for (i, text) in texts.iter().enumerate() {
                    if i > 0 {
                        atoms.extend([Atom::Gap(1.), Atom::Text { text: " ".into(), look: base.clone(), kind: Kind::Plain }, Atom::Gap(1.)]);
                    }
                    let mut look = base.clone();
                    if lit == Some(i) {
                        look.color = accent;
                        look.bg = Some(accent.opacity(0.16));
                    }
                    let kind = if ats.is_some() { Kind::Seek(i as u32) } else { Kind::Plain };
                    atoms.push(Atom::Text { text: text.trim().to_string().into(), look, kind });
                }
                if let Some(tag) = tag {
                    atoms.extend([Atom::Gap(4.), tag]);
                }
                let (on_seek, on_translate) = (on_seek.clone(), on_translate.clone());
                let el = crate::inline::inline(atoms, base)
                    .dir_auto()
                    .id(SharedString::from(format!("{key}-{id}")))
                    .on_click(Rc::new(move |t, w, cx| match t {
                        Target::Seek(i) => {
                            if let Some(&at) = ats.as_deref().and_then(|a| a.get(i as usize)) {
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
            let big = Look::new(crate::theme::RUBIK, 15., 22.5, white_a(0.92));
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

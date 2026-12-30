//! A message translated on this device: one translation per message, into the reader's own
//! language, shown in place of what was sent with a small tag after it. Outgoing messages are never translated: whoever reads
//! one translates the original with their own models.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use gpui::SharedString;
use vector_translate::Need;

use crate::inline::{Atom, Look};
use crate::theme::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// The menu's Translate, or Hide Translation.
    Toggle,
    /// The tag: the original, or back to the translation.
    Flip,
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
    /// The models gave nothing back but the text itself.
    NoTranslation(String),
    Failed(String),
}

pub struct Translation {
    pub phase: Phase,
    /// The translation shows, rather than the original.
    pub open: bool,
    /// Hidden from the menu: no tag either, though the translation is kept.
    pub hidden: bool,
    pub to: String,
    /// The text it was made from; an edit makes it stale.
    pub source: String,
    /// Its writer's other messages, the prior detection leans on.
    writer: vector_translate::Writer,
    /// Made by the chat's Auto Translate, which shows only a translation or what it needs.
    pub auto: bool,
    /// The language the source is known to be in (a voice note's, from Whisper), so it skips detection.
    known: Option<String>,
    /// Bumped on every change, so the row redraws.
    pub rev: u32,
    /// When it started translating, while it is.
    since: Option<web_time::Instant>,
    /// Translating for longer than [`SLOW`]: Auto Translate shows it's waiting.
    slow: bool,
}

impl Translation {
    pub fn moving(&self) -> bool {
        !self.hidden && matches!(self.phase, Phase::Downloading { .. })
    }

    /// The text to show in place of `content`, while that's what it was made from.
    pub fn text(&self, content: &str) -> Option<&str> {
        match &self.phase {
            Phase::Ready { text, .. } if self.open && !self.hidden && self.source == content => Some(text),
            _ => None,
        }
    }
}

/// What the app should start for a message.
pub enum Job {
    Translate { id: String, text: String, writer: vector_translate::Writer, asked: bool, from: Option<String>, to: String },
    Download { need: Need, progress: Arc<AtomicU32> },
}

/// How long an automatic translation runs before its message shows it's waiting.
pub const SLOW: std::time::Duration = std::time::Duration::from_millis(200);

#[derive(Default)]
pub struct Translations {
    by_msg: HashMap<String, Translation>,
    /// Messages waiting on a download, to translate once it lands.
    waiting: Vec<String>,
    /// Profile text read by the detector, by npub and [`Field`]: whether each is in another language.
    read: HashMap<String, [Option<Read>; 3]>,
    /// A web preview's title and description as the detector read them, by message.
    previews: HashMap<String, PreviewRead>,
}

/// The two texts of a web preview card, each translated on its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pv {
    Title,
    Desc,
}

impl Pv {
    pub const BOTH: [Pv; 2] = [Pv::Title, Pv::Desc];

    pub fn key(self, msg: &str) -> String {
        match self {
            Pv::Title => format!("pvt:{msg}"),
            Pv::Desc => format!("pvd:{msg}"),
        }
    }
}

struct PreviewRead {
    to: String,
    /// Each text with whether the detector found it foreign, None while it reads.
    parts: [Option<(String, Option<bool>)>; 2],
}

/// Someone's profile text that translates in place, as a message does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Field {
    Bio,
    Status,
    /// A Vector Hub listing's description, keyed by listing id.
    Hub,
}

impl Field {
    /// Where its translation and its detection are kept.
    pub fn key(self, npub: &str) -> String {
        match self {
            Field::Bio => format!("bio:{npub}"),
            Field::Status => format!("status:{npub}"),
            Field::Hub => format!("hub:{npub}"),
        }
    }

    /// What its text is made from, unchanged while the text is.
    pub fn raw<'a>(self, npub: &str, p: &'a crate::data::UiProfile) -> std::borrow::Cow<'a, str> {
        match self {
            Field::Bio => crate::data::details::get(npub).about.trim().to_string().into(),
            Field::Status => p.status().title.as_str().into(),
            Field::Hub => "".into(),
        }
    }

    /// Its text, as the profile screens show it.
    pub fn text(self, npub: &str, p: &crate::data::UiProfile) -> String {
        match self {
            Field::Bio => crate::data::details::get(npub).about.trim().to_string(),
            Field::Status => crate::profile::status_title(p),
            Field::Hub => String::new(),
        }
    }
}

/// One profile text's detection, for the text it was made from.
struct Read {
    raw: String,
    source: String,
    /// The reader's language it was read against.
    to: String,
    /// None while the detector reads it.
    foreign: Option<bool>,
}

/// The smallest share a profile text's language must hold before it's offered for translation.
const OFFER_SURE: f32 = 0.5;

impl Translations {
    pub fn get(&self, id: &str) -> Option<&Translation> {
        self.by_msg.get(id)
    }

    /// Marks automatic translations running past [`SLOW`]; whether any changed.
    pub fn mark_slow(&mut self) -> bool {
        let mut any = false;
        for t in self.by_msg.values_mut() {
            if !t.slow && matches!(t.phase, Phase::Working) && t.since.is_some_and(|s| s.elapsed() >= SLOW) {
                t.slow = true;
                t.rev = t.rev.wrapping_add(1);
                any = true;
            }
        }
        any
    }

    /// An automatic translation still running past [`SLOW`], which has no tag of its own yet.
    pub fn waiting(&self, id: &str) -> bool {
        self.by_msg.get(id).is_some_and(|t| t.slow && t.hidden && matches!(t.phase, Phase::Working))
    }

    /// The row's part of its redraw key.
    pub fn rev(&self, id: &str) -> u32 {
        self.by_msg.get(id).map_or(0, |t| t.rev.wrapping_add(t.open as u32 * 0x8000_0000))
    }

    /// The menu offers Hide Translation.
    pub fn shown(&self, id: &str) -> bool {
        self.by_msg.get(id).is_some_and(|t| !t.hidden)
    }

    fn set(&mut self, id: &str, phase: Phase) {
        if let Some(t) = self.by_msg.get_mut(id) {
            t.hidden = t.auto && !matches!(phase, Phase::Ready { .. } | Phase::Need { .. } | Phase::Downloading { .. });
            t.since = matches!(phase, Phase::Working).then(web_time::Instant::now);
            t.slow = false;
            t.phase = phase;
            t.open = true;
            t.rev = t.rev.wrapping_add(1);
        }
    }

    /// The menu's Translate, or Hide Translation: a kept translation of the same text shows or
    /// hides; anything else starts over.
    pub fn toggle(&mut self, id: &str, text: &str, writer: &vector_translate::Writer, to: String) -> Option<Job> {
        if let Some(t) = self.by_msg.get_mut(id)
            && t.source == text
            && t.to == to
            && !matches!(t.phase, Phase::Failed(_))
            && (!t.auto || matches!(t.phase, Phase::Ready { .. }))
        {
            t.open = t.hidden;
            t.hidden = !t.hidden;
            t.rev = t.rev.wrapping_add(1);
            return None;
        }
        self.by_msg.insert(
            id.to_string(),
            Translation { phase: Phase::Working, open: true, hidden: false, to: to.clone(), source: text.to_string(), writer: writer.clone(), auto: false, known: None, rev: 0, since: Some(web_time::Instant::now()), slow: false },
        );
        Some(Job::Translate { id: id.to_string(), text: text.to_string(), writer: writer.clone(), asked: true, from: None, to })
    }

    /// The menu's Translate on a voice note's transcript, whose language Whisper told.
    pub fn toggle_voice(&mut self, id: &str, text: &str, from: String, to: String) -> Option<Job> {
        let job = self.toggle(id, text, &Default::default(), to)?;
        if let Some(t) = self.by_msg.get_mut(id) {
            t.known = Some(from.clone());
        }
        Some(match job {
            Job::Translate { id, text, writer, asked, to, .. } => Job::Translate { id, text, writer, asked, from: Some(from), to },
            j => j,
        })
    }

    /// A translation made elsewhere (a voice note's Auto-Translate), kept and shown as if asked for.
    pub fn put(&mut self, id: &str, source: String, from: String, to: String, text: String) {
        let rev = self.by_msg.get(id).map_or(0, |t| t.rev.wrapping_add(1));
        self.by_msg.insert(
            id.to_string(),
            Translation { phase: Phase::Ready { text, from: from.clone() }, open: true, hidden: false, to, source, writer: Default::default(), auto: false, known: Some(from), rev, since: None, slow: false },
        );
    }

    /// Whether Auto Translate has nothing to start for this message.
    pub fn has(&self, id: &str, text: &str, to: &str) -> bool {
        self.by_msg.get(id).is_some_and(|t| t.source == text && t.to == to && !(t.auto && t.hidden && matches!(t.phase, Phase::Ready { .. })))
    }

    /// Auto Translate reaching a message: translated quietly, kept if it already was.
    pub fn auto(&mut self, id: &str, text: &str, writer: &vector_translate::Writer, to: String) -> Option<Job> {
        if let Some(t) = self.by_msg.get_mut(id)
            && t.source == text
            && t.to == to
        {
            if t.auto && t.hidden && matches!(t.phase, Phase::Ready { .. }) {
                t.hidden = false;
                t.open = true;
                t.rev = t.rev.wrapping_add(1);
            }
            return None;
        }
        self.by_msg.insert(
            id.to_string(),
            Translation { phase: Phase::Working, open: true, hidden: true, to: to.clone(), source: text.to_string(), writer: writer.clone(), auto: true, known: None, rev: 0, since: Some(web_time::Instant::now()), slow: false },
        );
        Some(Job::Translate { id: id.to_string(), text: text.to_string(), writer: writer.clone(), asked: false, from: None, to })
    }

    /// Auto Translate turned off: its translations hide, kept for turning it back on.
    pub fn auto_off<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>) {
        for id in ids {
            if let Some(t) = self.by_msg.get_mut(id).filter(|t| t.auto) {
                t.hidden = true;
                t.rev = t.rev.wrapping_add(1);
            }
        }
    }

    /// The tag: the original, or the translation again.
    pub fn flip(&mut self, id: &str) {
        if let Some(t) = self.by_msg.get_mut(id) {
            t.open = !t.open;
            t.rev = t.rev.wrapping_add(1);
        }
    }

    /// The tag's Retry: the same text again.
    pub fn retry(&mut self, id: &str) -> Option<Job> {
        let t = self.by_msg.get(id)?;
        let (text, to, writer, asked, from) = (t.source.clone(), t.to.clone(), t.writer.clone(), !t.auto, t.known.clone());
        self.set(id, Phase::Working);
        Some(Job::Translate { id: id.to_string(), text, writer, asked, from, to })
    }

    /// The tag's Get.
    pub fn download(&mut self, id: &str) -> Option<Job> {
        let t = self.by_msg.get(id)?;
        let Phase::Need { from, need, bytes } = &t.phase else { return None };
        let (from, need, bytes) = (from.clone(), need.clone(), *bytes);
        let progress = Arc::new(AtomicU32::new(0));
        self.set(id, Phase::Downloading { from, bytes, progress: progress.clone() });
        self.waiting.push(id.to_string());
        Some(Job::Download { need, progress })
    }

    pub fn landed(&mut self, id: &str, outcome: vector_translate::Outcome, bytes: impl Fn(&Need) -> u64) -> Option<Job> {
        use vector_translate::Outcome as O;
        self.by_msg.get(id)?;
        let phase = match outcome {
            O::Done { text, from, .. } => Phase::Ready { text, from },
            O::Same(l) => Phase::Same(l),
            O::Unknown => Phase::Unknown,
            O::Unsupported(l) => Phase::Unsupported(l),
            O::NoRoom => Phase::Failed(crate::t::translate_low_memory().to_string()),
            O::Failed(e) => Phase::Failed(e),
            O::NoTranslation(l) => Phase::NoTranslation(l),
            // The detector is small and asked for by the tap, or the chat's Auto Translate.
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
        self.set(id, phase);
        None
    }

    /// A download ended: what waited on it translates again, or shows why it can't; what was
    /// waiting to be offered one tries again too.
    pub fn downloaded(&mut self, res: Result<(), String>) -> Vec<Job> {
        let mut ids = std::mem::take(&mut self.waiting);
        if res.is_ok() {
            ids.extend(self.by_msg.iter().filter(|(_, t)| matches!(t.phase, Phase::Need { .. })).map(|(id, _)| id.clone()));
        }
        let mut jobs = Vec::new();
        for id in ids {
            match &res {
                Ok(()) => jobs.extend(self.retry(&id)),
                Err(e) => self.set(&id, Phase::Failed(e.clone())),
            }
        }
        jobs
    }

    fn read(&self, field: Field, npub: &str) -> Option<&Read> {
        self.read.get(npub)?[field as usize].as_ref()
    }

    /// Whether `field`'s text, made from `raw`, was read against `to` already.
    pub fn offer_read(&self, field: Field, npub: &str, raw: &str, to: &str) -> bool {
        self.read(field, npub).is_some_and(|b| b.raw == raw && b.to == to)
    }

    /// Marks `text` (made from `raw`) as being read by the detector.
    pub fn offer_detect(&mut self, field: Field, npub: &str, raw: &str, text: &str, to: &str) {
        let slots = self.read.entry(npub.to_string()).or_default();
        slots[field as usize] = Some(Read { raw: raw.to_string(), source: text.to_string(), to: to.to_string(), foreign: None });
    }

    /// The detector's verdict on a profile text, kept while it reads the same.
    pub fn offer_detected(&mut self, field: Field, npub: &str, text: &str, got: &vector_translate::Detected, to: &str) {
        let foreign = is_foreign(got, to);
        let slot = self.read.get_mut(npub).and_then(|s| s[field as usize].as_mut());
        if let Some(b) = slot.filter(|b| b.source == text && b.to == to) {
            b.foreign = Some(foreign);
        }
    }

    /// What a profile text shows: its translation in place of `text`, if it shows, and the pill
    /// after it. `lid`: the detector is here, so only text it reads as foreign is offered.
    pub fn offered(&self, field: Field, npub: &str, text: &str, lid: bool) -> (Option<&str>, Option<Atom>) {
        let key = field.key(npub);
        if let Some(t) = self.by_msg.get(&key).filter(|t| t.source == text && !t.hidden) {
            return (t.text(text), tag(t));
        }
        let foreign = self.read(field, npub).is_some_and(|b| b.source == text && b.foreign == Some(true));
        if lid && !foreign {
            return (None, None);
        }
        (None, Some(offer(foreign, field)))
    }

    /// Whether a preview's texts were read against `to` already.
    pub fn preview_read(&self, msg: &str, title: &str, desc: &str, to: &str) -> bool {
        self.previews.get(msg).is_some_and(|r| {
            r.to == to
                && r.parts[0].as_ref().map_or(title.is_empty(), |p| p.0 == title)
                && r.parts[1].as_ref().map_or(desc.is_empty(), |p| p.0 == desc)
        })
    }

    /// Marks a preview's texts as being read; texts with no words are left out.
    pub fn preview_detect(&mut self, msg: &str, title: &str, desc: &str, to: &str) {
        let part = |t: &str| vector_translate::has_words(t).then(|| (t.to_string(), None));
        self.previews.insert(msg.to_string(), PreviewRead { to: to.to_string(), parts: [part(title), part(desc)] });
    }

    /// The detector's verdict on one of a preview's texts.
    pub fn preview_detected(&mut self, msg: &str, pv: Pv, text: &str, got: &vector_translate::Detected, to: &str) {
        let foreign = is_foreign(got, to);
        let slot = self.previews.get_mut(msg).filter(|r| r.to == to).and_then(|r| r.parts[pv as usize].as_mut());
        if let Some(p) = slot.filter(|p| p.0 == text) {
            p.1 = Some(foreign);
        }
    }

    /// A preview's title or description was read as another language.
    pub fn preview_foreign(&self, msg: &str) -> bool {
        self.previews.get(msg).is_some_and(|r| r.parts.iter().flatten().any(|p| p.1 == Some(true)))
    }

    /// The menu offers Hide Translation on a preview.
    pub fn preview_shown(&self, msg: &str) -> bool {
        Pv::BOTH.iter().any(|pv| self.shown(&pv.key(msg)))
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

/// Where a voice note's transcript keeps its translation, apart from its message's text.
pub fn voice_key(att: &str) -> String {
    format!("voice:{att}")
}

/// Someone else's profile text as it shows here: [`Translations::offered`], or nothing while
/// translation isn't available on this device.
pub fn offered<'a>(tr: Option<&'a Translations>, field: Field, npub: &str, text: &'a str, mine: bool) -> (Option<&'a str>, Option<Atom>) {
    match tr {
        Some(tr) if !mine && crate::backend::translate::translator().is_some() => {
            // Drawn each frame: the text itself is read only where there is something to offer.
            let offered = tr.offered(field, npub, text, crate::backend::translate::has_lid());
            if offered.0.is_none() && offered.1.is_none() || vector_translate::has_words(text) { offered } else { (None, None) }
        }
        _ => (None, None),
    }
}

fn is_foreign(got: &vector_translate::Detected, to: &str) -> bool {
    match got {
        vector_translate::Detected::Lang(l, p) => *p >= OFFER_SURE && base(l) != base(to),
        _ => false,
    }
}

fn base(lang: &str) -> &str {
    lang.split(['-', '_']).next().unwrap_or(lang)
}

/// `Target::Action` for the tag: `translate:<what>`.
pub const ACTION: &str = "translate:";

/// What the tag asks for, if anything.
pub fn parse(action: &str) -> Option<Act> {
    let act = match action.strip_prefix(ACTION)? {
        "flip" => Act::Flip,
        "get" => Act::Download,
        "retry" => Act::Retry,
        "ask" => Act::Toggle,
        _ => return None,
    };
    Some(act)
}

fn size(bytes: u64) -> String {
    crate::media::format_bytes_with(bytes as f64, 0, false)
}

/// The tag after a message's text: one small pill holding a globe and its language, or what
/// translating it waits on.
pub fn tag(t: &Translation) -> Option<Atom> {
    tag_as(t, ACTION)
}

/// A web preview's tag: the same pill, answered by the card rather than the message's text.
pub const PREVIEW_ACTION: &str = "translate-preview:";

pub fn parse_preview(action: &str) -> Option<Act> {
    parse(&format!("{ACTION}{}", action.strip_prefix(PREVIEW_ACTION)?))
}

pub fn tag_as(t: &Translation, prefix: &str) -> Option<Atom> {
    use crate::inline::{Part, Pill, Target};
    if t.hidden {
        return None;
    }
    let name = |l: &str| crate::backend::translate::name(l);
    let short = |l: &str| crate::langnames::english(l).map_or_else(|| l.to_string(), str::to_string);
    let (text, tip, what): (SharedString, SharedString, &str) = match &t.phase {
        Phase::Working => (crate::t::translate_working(), SharedString::default(), ""),
        Phase::Ready { from, .. } if t.open => (code(from).into(), crate::t::translate_from_tip(name(from)), "flip"),
        Phase::Ready { .. } => (code(&t.to).into(), crate::t::translate_back_tip(name(&t.to)), "flip"),
        Phase::Need { from, bytes, .. } => {
            let text = match from {
                Some(l) => crate::t::translate_get(short(l), size(*bytes)),
                None => crate::t::translate_get_detect(size(*bytes)),
            };
            (text, crate::t::translate_get_tip(), "get")
        }
        Phase::Downloading { from, bytes, progress } => {
            let p = progress.load(Ordering::Relaxed).min(1000) / 10;
            let text = match from {
                Some(l) => crate::t::translate_downloading(short(l), p, size(*bytes)),
                None => crate::t::translate_downloading_detect(p),
            };
            (text, crate::t::translate_get_tip(), "")
        }
        Phase::Same(l) => (crate::t::translate_same(short(l)), SharedString::default(), ""),
        Phase::Unknown => (crate::t::translate_unknown(), SharedString::default(), ""),
        Phase::Unsupported(l) => (crate::t::translate_unsupported(short(l)), SharedString::default(), ""),
        Phase::NoTranslation(l) => (crate::t::translate_no_translation(), crate::t::translate_no_translation_tip(name(l)), ""),
        Phase::Failed(e) => (
            format!("{} · {}", crate::t::translate_failed_short(), crate::t::translate_retry()).into(),
            crate::t::translate_failed(e.as_str()),
            "retry",
        ),
    };
    let dim = t.open || !matches!(t.phase, Phase::Ready { .. });
    Some(Atom::Pill(std::rc::Rc::new(Pill {
        parts: vec![Part::Icon("icons/globe.svg"), Part::Text { text, alpha: 1., strike: false }],
        look: Look::new(RUBIK, 10., 14., white_a(if dim { 0.45 } else { 0.7 })),
        tip: (!tip.is_empty()).then_some(tip),
        target: Target::Action(format!("{prefix}{what}").into()),
    })))
}

/// The pill offering a profile text's translation: labelled when the detector read it as
/// foreign, else the globe alone (no detector yet to tell).
fn offer(labelled: bool, field: Field) -> Atom {
    use crate::inline::{Part, Pill, Target};
    let mut parts = vec![Part::Icon("icons/globe.svg")];
    if labelled {
        parts.push(Part::Text { text: crate::t::bio_translate(), alpha: 1., strike: false });
    }
    Atom::Pill(std::rc::Rc::new(Pill {
        parts,
        look: Look::new(RUBIK, 10., 14., white_a(0.45)),
        tip: Some(match field {
            Field::Bio => crate::t::bio_translate_tip(),
            Field::Status => crate::t::status_translate_tip(),
            Field::Hub => crate::t::hub_translate_tip(),
        }),
        target: Target::Action(format!("{ACTION}ask").into()),
    }))
}

/// A language's tag: its code without the script, as written in Latin capitals (`ZH`, `DE`).
fn code(lang: &str) -> String {
    lang.split('-').next().unwrap_or(lang).to_ascii_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use vector_translate::Detected;

    #[test]
    fn a_bio_is_read_once_per_text_and_offered_only_when_foreign() {
        let mut tr = Translations::default();
        let fr = "Ancien jeune con militant, maintenant vieux con rôliste";
        assert!(!tr.offer_read(Field::Bio, "npub1a", fr, "en"));
        tr.offer_detect(Field::Bio, "npub1a", fr, fr, "en");
        assert!(tr.offer_read(Field::Bio, "npub1a", fr, "en"));
        assert!(tr.offered(Field::Bio, "npub1a", fr, true).1.is_none());
        tr.offer_detected(Field::Bio, "npub1a", fr, &Detected::Lang("fr".into(), 0.9), "en");
        assert!(tr.offered(Field::Bio, "npub1a", fr, true).1.is_some());
        // Another reader's language, or an edited bio, is read again.
        assert!(!tr.offer_read(Field::Bio, "npub1a", fr, "fr"));
        tr.offer_detect(Field::Bio, "npub1a", fr, fr, "fr");
        tr.offer_detected(Field::Bio, "npub1a", fr, &Detected::Lang("fr".into(), 0.9), "fr");
        assert!(tr.offered(Field::Bio, "npub1a", fr, true).1.is_none());
        tr.offer_detect(Field::Bio, "npub1a", "Hello there, I make games", "Hello there, I make games", "fr");
        tr.offer_detected(Field::Bio, "npub1a", "Hello there, I make games", &Detected::Lang("en".into(), 0.3), "fr");
        assert!(tr.offered(Field::Bio, "npub1a", "Hello there, I make games", true).1.is_none());
        // No detector yet: the globe alone offers it.
        assert!(tr.offered(Field::Bio, "npub1b", fr, false).1.is_some());
    }

    #[test]
    fn a_bio_and_a_status_are_read_apart() {
        let mut tr = Translations::default();
        let fr = "Parano.. ou pas .. à voir..";
        tr.offer_detect(Field::Bio, "npub1a", fr, fr, "en");
        tr.offer_detect(Field::Status, "npub1a", fr, fr, "en");
        tr.offer_detected(Field::Status, "npub1a", fr, &Detected::Lang("fr".into(), 0.8), "en");
        assert!(tr.offered(Field::Status, "npub1a", fr, true).1.is_some());
        assert!(tr.offered(Field::Bio, "npub1a", fr, true).1.is_none());
    }

    #[test]
    fn a_bio_translation_is_kept_for_its_text() {
        let mut tr = Translations::default();
        let key = Field::Bio.key("npub1a");
        tr.put(&key, "Bonjour à tous".into(), "fr".into(), "en".into(), "Hello everyone".into());
        assert_eq!(tr.offered(Field::Bio, "npub1a", "Bonjour à tous", true).0, Some("Hello everyone"));
        assert_eq!(tr.offered(Field::Bio, "npub1a", "Bonsoir à tous", true).0, None);
        assert!(matches!(parse("translate:ask"), Some(Act::Toggle)));
    }

    #[test]
    fn a_preview_is_offered_when_either_text_is_foreign() {
        let mut tr = Translations::default();
        let (title, desc) = ("Hello there", "Ancien jeune con militant, maintenant vieux con rôliste");
        assert!(!tr.preview_read("m1", title, desc, "en"));
        tr.preview_detect("m1", title, desc, "en");
        assert!(tr.preview_read("m1", title, desc, "en"));
        assert!(!tr.preview_foreign("m1"));
        tr.preview_detected("m1", Pv::Title, title, &Detected::Lang("en".into(), 0.9), "en");
        assert!(!tr.preview_foreign("m1"));
        tr.preview_detected("m1", Pv::Desc, desc, &Detected::Lang("fr".into(), 0.9), "en");
        assert!(tr.preview_foreign("m1"));
        assert!(!tr.preview_read("m1", title, desc, "fr"));
        assert!(matches!(parse_preview("translate-preview:flip"), Some(Act::Flip)));
        assert!(parse_preview("translate:flip").is_none());
    }
}

//! On-device message translation: language identification, Firefox Translations models run by
//! fxtranslate, and the folder they live in. Nothing here touches the network; a client fetches
//! the files a [`Need`] names into the [`store::Store`], and translation runs on one worker thread
//! that owns the loaded models.

pub mod catalog;
pub mod lid;
pub mod store;
pub mod text;

use std::sync::mpsc;
use std::time::{Duration, Instant};

use catalog::{Direction, FileKind};
use store::Store;

/// Below this the guess is too weak to act on.
const MIN_CONFIDENCE: f32 = 0.3;
/// A guess this sure may ask for a download, or name a language without models.
const SURE: f32 = 0.6;
/// A message this sure on its own counts towards its writer's languages.
const VOTE: f32 = 0.7;
/// How much a language its writer never uses keeps of its weight.
const PRIOR_FLOOR: f32 = 0.1;
/// Models are dropped after this long unused.
const IDLE: Duration = Duration::from_secs(180);

/// What a translation needs downloaded first.
#[derive(Debug, Clone)]
pub struct Need {
    pub lid: bool,
    pub directions: Vec<&'static Direction>,
}

impl Need {
    pub fn bytes(&self, store: &Store) -> u64 {
        let lid = if self.lid { store::LID.size } else { 0 };
        lid + self.directions.iter().flat_map(|d| store.missing(d)).map(|f| f.size).sum::<u64>()
    }
}

#[derive(Debug, Clone)]
pub enum Outcome {
    Done { text: String, from: String },
    /// Already in the language asked for.
    Same(String),
    /// No language could be told with confidence.
    Unknown,
    /// The language has no model.
    Unsupported(String),
    Missing { from: Option<String>, need: Need },
    Failed(String),
}

/// A language as Firefox's models name it, from fastText's label and the text.
pub fn model_lang(label: &str, text: &str) -> String {
    match label {
        "zh" | "wuu" | "yue" => if traditional(text) { "zh-Hant" } else { "zh-Hans" }.into(),
        "no" | "nn" => "nb".into(),
        "fil" => "tl".into(),
        "iw" => "he".into(),
        "in" => "id".into(),
        "sh" => "sr".into(),
        l => l.into(),
    }
}

/// Whether Chinese text uses traditional characters, by its common characters that differ.
fn traditional(text: &str) -> bool {
    const TRAD: &str = "這們說會個來為國時學對後還過麼樣點開關見經頭動東車話長門問間現聽讓從實應種發與當於無進體錢買賣電業號歡覺認識請謝氣隻麼";
    const SIMP: &str = "这们说会个来为国时学对后还过么样点开关见经头动东车话长门问间现听让从实应种发与当于无进体钱买卖电业号欢觉认识请谢气只么";
    let (t, s) = text.chars().fold((0, 0), |(t, s), c| (t + TRAD.contains(c) as u32, s + SIMP.contains(c) as u32));
    t > s
}

/// Prose of a message, joined, for detection.
fn prose(text: &str) -> String {
    let mut out = String::new();
    for p in text::split(text) {
        if let text::Piece::Prose(s) = p {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(s);
        }
    }
    out
}

/// What detection made of a message.
#[derive(Debug, Clone, PartialEq)]
pub enum Detected {
    Lang(String, f32),
    /// Nothing to read, or no language stood out.
    Unknown,
    /// Surely a language with no models.
    Unsupported(String),
}

/// Weighs each label for `text`, as written and in lower case: the identifier learned short
/// greetings mostly in lower case.
fn weigh(id: &lid::Identifier, text: &str) -> Option<Vec<f32>> {
    let flat = text.replace(['\n', '\r'], " ");
    let mut p = id.probabilities(&flat);
    let lower = flat.to_lowercase();
    if lower != flat {
        for (a, b) in p.iter_mut().zip(id.probabilities(&lower)) {
            *a = (*a + b) / 2.;
        }
    }
    (p.iter().sum::<f32>() > 0.).then_some(p)
}

/// The languages someone writes, from their other messages: each one clear on its own is a
/// vote. `None` when none is clear.
pub fn prior<'a>(id: &lid::Identifier, messages: impl IntoIterator<Item = &'a str>) -> Option<Vec<f32>> {
    let mut votes = vec![0f32; id.labels().len()];
    for m in messages {
        if let Some(p) = weigh(id, &prose(m))
            && let Some((i, &top)) = p.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1))
            && top >= VOTE
        {
            votes[i] += 1.;
        }
    }
    let n: f32 = votes.iter().sum();
    (n > 0.).then(|| votes.into_iter().map(|v| v / n).collect())
}

/// The language of `text`, leaning on its writer's usual languages (see [`prior`]) so short or
/// slangy lines like "Bom dia" or "vc vem hj?" land where a clear sentence would not move.
/// `reader` is the language translating into: asking means the reader doubts it's theirs, so
/// it's named only when the text alone leans that way, never on its writer's habits.
pub fn detect(id: &lid::Identifier, text: &str, prior: Option<&[f32]>, reader: Option<&str>) -> Detected {
    let prose = prose(text);
    let Some(mut p) = weigh(id, &prose) else { return Detected::Unknown };
    let lang = |i: usize| model_lang(&id.labels()[i], &prose);
    let alone_top = (0..p.len()).max_by(|&a, &b| p[a].total_cmp(&p[b]));
    let theirs = |i: usize| reader.is_some_and(|r| lang(i) == r);
    let reader_alone: f32 = (0..p.len()).filter(|&i| theirs(i)).map(|i| p[i]).sum();
    let readers_own = alone_top.is_some_and(theirs) || reader_alone >= SURE;
    if let Some(prior) = prior {
        for (a, b) in p.iter_mut().zip(prior) {
            *a *= PRIOR_FLOOR + b;
        }
        let sum: f32 = p.iter().sum();
        p.iter_mut().for_each(|a| *a /= sum);
    }
    if !readers_own {
        for i in 0..p.len() {
            if theirs(i) {
                p[i] = 0.;
            }
        }
        let sum: f32 = p.iter().sum();
        if sum <= 0. {
            return Detected::Unknown;
        }
        p.iter_mut().for_each(|a| *a /= sum);
    }
    let best = |ok: &dyn Fn(usize) -> bool| (0..p.len()).filter(|&i| ok(i)).max_by(|&a, &b| p[a].total_cmp(&p[b]));
    let Some(top) = best(&|_| true) else { return Detected::Unknown };
    let ours = best(&|i| catalog::known(&lang(i)));
    match ours {
        Some(i) if i == top || p[top] < SURE => {
            if p[i] >= MIN_CONFIDENCE { Detected::Lang(lang(i), p[i]) } else { Detected::Unknown }
        }
        _ if p[top] >= SURE => Detected::Unsupported(lang(top)),
        _ => Detected::Unknown,
    }
}

pub type Reply = Box<dyn FnOnce(Outcome) + Send>;

/// A message's writer's other messages, newest first, which [`prior`] reads. Messages of one
/// writer share it, and the worker reads it once for them all.
pub type Writer = std::sync::Arc<Vec<String>>;

enum Job {
    Translate { text: String, writer: Writer, asked: bool, from: Option<String>, to: String, reply: Reply },
    Detect { text: String, writer: Writer, reply: Box<dyn FnOnce(Detected) + Send> },
    Forget(String),
}

/// The translation worker: one thread, holding at most `cap` models and the identifier, all
/// dropped after a few minutes idle.
#[derive(Clone)]
pub struct Translator {
    tx: mpsc::Sender<Job>,
    store: Store,
    phone: bool,
}

impl Translator {
    /// `phone` picks Firefox's Android builds where they exist and keeps one pair loaded.
    pub fn spawn(store: Store, phone: bool) -> Translator {
        let (tx, rx) = mpsc::channel();
        let at = store.clone();
        std::thread::Builder::new()
            .name("translate".into())
            .spawn(move || Worker { store: at, phone, lid: None, priors: Vec::new(), loaded: Vec::new(), cap: if phone { 2 } else { 4 } }.run(rx))
            .expect("the translation thread starts");
        Translator { tx, store, phone }
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn phone(&self) -> bool {
        self.phone
    }

    /// Translates `text` into `to`, from `from` or the language detected with its writer's other
    /// messages as the prior (see [`detect`]). `asked`: the reader asked for this message, so
    /// doubts it's in their language; an automatic translation takes no such hint.
    pub fn translate(&self, text: String, writer: Writer, asked: bool, from: Option<String>, to: String, reply: Reply) {
        let _ = self.tx.send(Job::Translate { text, writer, asked, from, to, reply });
    }

    pub fn detect(&self, text: String, writer: Writer, reply: Box<dyn FnOnce(Detected) + Send>) {
        let _ = self.tx.send(Job::Detect { text, writer, reply });
    }

    /// Unloads a direction about to be removed.
    pub fn forget(&self, d: &Direction) {
        let _ = self.tx.send(Job::Forget(d.id()));
    }
}

struct Loaded {
    id: String,
    engine: fxtranslate::engine::Engine,
    used: Instant,
}

struct Worker {
    store: Store,
    phone: bool,
    lid: Option<lid::Identifier>,
    /// The writers read lately, most recent last, and what [`prior`] made of each.
    priors: Vec<(Writer, Option<Vec<f32>>)>,
    loaded: Vec<Loaded>,
    cap: usize,
}

impl Worker {
    fn run(mut self, rx: mpsc::Receiver<Job>) {
        loop {
            let job = if self.lid.is_none() && self.loaded.is_empty() {
                match rx.recv() {
                    Ok(j) => j,
                    Err(_) => return,
                }
            } else {
                match rx.recv_timeout(IDLE) {
                    Ok(j) => j,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        self.lid = None;
                        self.priors.clear();
                        self.loaded.clear();
                        continue;
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                }
            };
            match job {
                Job::Translate { text, writer, asked, from, to, reply } => {
                    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.translate(&text, &writer, asked, from, &to)))
                        .unwrap_or_else(|_| Outcome::Failed("the translation engine stopped".into()));
                    reply(out);
                }
                Job::Detect { text, writer, reply } => {
                    let got = self.detect(&text, &writer, None).unwrap_or(Detected::Unknown);
                    reply(got);
                }
                Job::Forget(id) => self.loaded.retain(|l| l.id != id),
            }
        }
    }

    fn identifier(&mut self) -> Result<&lid::Identifier, String> {
        if self.lid.is_none() {
            let bytes = std::fs::read(self.store.lid_path()).map_err(|e| e.to_string())?;
            self.lid = Some(lid::Identifier::from_bytes(&bytes).map_err(|e| e.to_string())?);
        }
        Ok(self.lid.as_ref().unwrap())
    }

    fn detect(&mut self, text: &str, writer: &Writer, reader: Option<&str>) -> Result<Detected, String> {
        self.identifier()?;
        let id = self.lid.as_ref().unwrap();
        const KEEP: usize = 16;
        let at = match self.priors.iter().position(|(w, _)| std::sync::Arc::ptr_eq(w, writer) || **w == **writer) {
            Some(i) => i,
            None => {
                if self.priors.len() >= KEEP {
                    self.priors.remove(0);
                }
                self.priors.push((writer.clone(), prior(id, writer.iter().map(String::as_str))));
                self.priors.len() - 1
            }
        };
        Ok(detect(id, text, self.priors[at].1.as_deref(), reader))
    }

    fn translate(&mut self, text: &str, writer: &Writer, asked: bool, from: Option<String>, to: &str) -> Outcome {
        let from = match from {
            Some(f) => f,
            None => {
                if !self.store.has_lid() {
                    return Outcome::Missing { from: None, need: Need { lid: true, directions: vec![] } };
                }
                match self.detect(text, writer, asked.then_some(to)) {
                    Ok(Detected::Lang(lang, p)) => {
                        if p < SURE && catalog::route(&lang, to, self.phone).is_some_and(|r| r.iter().any(|d| !self.store.installed(d))) {
                            return Outcome::Unknown;
                        }
                        lang
                    }
                    Ok(Detected::Unknown) => return Outcome::Unknown,
                    Ok(Detected::Unsupported(lang)) => return Outcome::Unsupported(lang),
                    Err(e) => return Outcome::Failed(e),
                }
            }
        };
        if from == to {
            return Outcome::Same(from);
        }
        if !catalog::known(&from) {
            return Outcome::Unsupported(from);
        }
        let Some(route) = catalog::route(&from, to, self.phone) else { return Outcome::Unsupported(to.to_string()) };
        let missing: Vec<_> = route.iter().copied().filter(|d| !self.store.installed(d)).collect();
        if !missing.is_empty() {
            return Outcome::Missing { from: Some(from), need: Need { lid: false, directions: missing } };
        }
        let mut out = text.to_string();
        for d in &route {
            let engine = match self.engine(d) {
                Ok(e) => e,
                Err(e) => return Outcome::Failed(e),
            };
            out = translate_pieces(engine, &out, d.to);
        }
        Outcome::Done { text: out, from }
    }

    fn engine(&mut self, d: &'static Direction) -> Result<&fxtranslate::engine::Engine, String> {
        let id = d.id();
        if let Some(i) = self.loaded.iter().position(|l| l.id == id) {
            self.loaded[i].used = Instant::now();
            return Ok(&self.loaded[i].engine);
        }
        if self.loaded.len() >= self.cap {
            let oldest = self.loaded.iter().enumerate().min_by_key(|(_, l)| l.used).map(|(i, _)| i).unwrap();
            self.loaded.swap_remove(oldest);
        }
        let engine = load(&self.store, d)?;
        self.loaded.push(Loaded { id, engine, used: Instant::now() });
        Ok(&self.loaded.last().unwrap().engine)
    }
}

fn load(store: &Store, d: &'static Direction) -> Result<fxtranslate::engine::Engine, String> {
    let path = |k| d.file(k).map(|f| store.path(d, f)).ok_or_else(|| format!("{} has no {k:?}", d.id()));
    let (src, trg) = match d.file(FileKind::Vocab) {
        Some(_) => (path(FileKind::Vocab)?, path(FileKind::Vocab)?),
        None => (path(FileKind::SrcVocab)?, path(FileKind::TrgVocab)?),
    };
    let lex = fxtranslate::shortlist::Shortlist::load(path(FileKind::Lex)?).map_err(|e| e.to_string())?;
    let engine = fxtranslate::engine::Engine::load_mmapped(path(FileKind::Model)?, src, trg)?;
    Ok(engine.with_shortlist(lex))
}

/// Each prose piece through the model; everything else as it was.
fn translate_pieces(engine: &fxtranslate::engine::Engine, text: &str, to: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 4);
    for p in text::split(text) {
        match p {
            text::Piece::Keep(s) => out.push_str(s),
            text::Piece::Prose(s) if unspaced(to) => out.push_str(&translate_prose(engine, s)),
            text::Piece::Prose(s) => out.push_str(&translate_prose(engine, &space_sentences(s))),
        }
    }
    out
}

/// Sentences go through in units of a few words at least: alone, a "Danke!" or "Hey!" comes
/// back repeated, in Firefox's own engine too.
const MIN_UNIT_WORDS: usize = 4;

fn translate_prose(engine: &fxtranslate::engine::Engine, s: &str) -> String {
    use fxtranslate::segment::{BasicSegmenter, Segmenter, Span};
    let mut units: Vec<Span> = Vec::new();
    let mut open: Option<Span> = None;
    for sp in BasicSegmenter.sentences(s) {
        let unit = match open.take() {
            Some(u) => Span { start: u.start, end: sp.end },
            None => sp,
        };
        if unit.of(s).split_whitespace().count() >= MIN_UNIT_WORDS {
            units.push(unit);
        } else {
            open = Some(unit);
        }
    }
    if let Some(u) = open {
        match units.last_mut() {
            Some(last) if u.of(s).split_whitespace().count() < 2 => last.end = u.end,
            _ => units.push(u),
        }
    }
    let outs: Vec<String> = units
        .iter()
        .map(|u| {
            let src = u.of(s);
            let out = if engine.src_ids(src).len() <= fxtranslate::segment::CONTEXT_WINDOW {
                engine.translate(src)
            } else {
                engine.translate_long(src)
            };
            capitalise_like(src, drop_repeats(src, &out))
        })
        .collect();
    fxtranslate::segment::reassemble(s, &units, &outs)
}

/// A sentence starts with a capital when its source did, or had no case to go by.
fn capitalise_like(src: &str, out: String) -> String {
    let (Some(s), Some(o)) = (src.chars().next(), out.chars().next()) else { return out };
    if s.is_lowercase() || !o.is_lowercase() {
        return out;
    }
    o.to_uppercase().chain(out.chars().skip(1)).collect()
}

/// A sentence the model said twice in a row, when the source didn't, said once.
fn drop_repeats(src: &str, out: &str) -> String {
    use fxtranslate::segment::{BasicSegmenter, Segmenter};
    let norm = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let sentences = |t: &str| BasicSegmenter.sentences(t).iter().map(|sp| norm(sp.of(t))).collect::<Vec<_>>();
    let src_repeats = sentences(src).windows(2).any(|w| w[0] == w[1]);
    if src_repeats {
        return out.to_string();
    }
    let spans = BasicSegmenter.sentences(out);
    let mut kept = String::with_capacity(out.len());
    let mut last: Option<String> = None;
    let mut at = 0;
    for sp in &spans {
        let n = norm(sp.of(out));
        if last.as_deref() == Some(n.as_str()) {
            at = sp.end;
            continue;
        }
        kept.push_str(&out[at..sp.end]);
        at = sp.end;
        last = Some(n);
    }
    kept.push_str(&out[at..]);
    kept
}

/// Languages that write sentences without a space between them.
fn unspaced(lang: &str) -> bool {
    matches!(lang, "ja" | "zh-Hans" | "zh-Hant" | "th")
}

/// A space after each full-width stop, so sentences translated into a spaced language don't run
/// together.
fn space_sentences(s: &str) -> std::borrow::Cow<'_, str> {
    let stop = |c: char| matches!(c, '。' | '！' | '？' | '｡');
    let mut chars = s.chars().peekable();
    if !s.chars().zip(s.chars().skip(1)).any(|(a, b)| stop(a) && !b.is_whitespace()) {
        return s.into();
    }
    let mut out = String::with_capacity(s.len() + 8);
    while let Some(c) = chars.next() {
        out.push(c);
        if stop(c) && chars.peek().is_some_and(|n| !n.is_whitespace() && !stop(*n)) {
            out.push(' ');
        }
    }
    out.into()
}

/// Which SIMD kernel the models run on here, for diagnostics.
pub fn kernel() -> &'static str {
    fxtranslate::gemm::backend()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_said_twice_is_said_once() {
        assert_eq!(drop_repeats("Danke!", "Thank you! Thank you!"), "Thank you!");
        assert_eq!(drop_repeats("Ja.", "Yeah. Yeah. Yeah."), "Yeah.");
        assert_eq!(drop_repeats("Ja. Ja.", "Yes. Yes."), "Yes. Yes.");
        assert_eq!(drop_repeats("Hey! Bist du da?", "Hey! Hey! Are you there?"), "Hey! Are you there?");
    }

    #[test]
    fn caseless_sources_start_with_a_capital() {
        assert_eq!(capitalise_like("ありがとう！", "thank you!".into()), "Thank you!");
        assert_eq!(capitalise_like("iPhone kaputt", "iPhone broken".into()), "iPhone broken");
    }

    #[test]
    fn full_width_stops_gain_a_space() {
        assert_eq!(space_sentences("戻ります。迎えに来て？"), "戻ります。 迎えに来て？");
        assert_eq!(space_sentences("Hallo. Welt"), "Hallo. Welt");
    }

    #[test]
    fn chinese_script_picks_the_model() {
        assert_eq!(model_lang("zh", "这是我们的国家"), "zh-Hans");
        assert_eq!(model_lang("zh", "這是我們的國家"), "zh-Hant");
        assert_eq!(model_lang("no", "hei"), "nb");
        assert_eq!(model_lang("de", "hallo"), "de");
    }
}

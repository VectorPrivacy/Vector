//! On-device message translation: language identification, Firefox Translations models run by
//! fxtranslate, and the folder they live in. Nothing here touches the network; a client fetches
//! the files a [`Need`] names into the [`store::Store`], and translation runs on one worker thread
//! that owns the loaded models.

pub mod abbrev;
pub mod catalog;
#[cfg(feature = "hy")]
pub mod hy;
pub mod lid;
pub mod mask;
pub mod store;
pub mod text;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;
// std's clock panics on wasm32.
#[cfg(not(target_family = "wasm"))]
use std::time::Instant;
#[cfg(target_family = "wasm")]
use web_time::Instant;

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

static IDLE_SHARE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);

/// How long an unused engine stays loaded, as a share of its own default in percent: a client
/// trading memory against reload time.
pub fn set_idle_share(percent: u32) {
    IDLE_SHARE.store(percent.max(1), std::sync::atomic::Ordering::Relaxed);
}

/// `default` scaled by [`set_idle_share`].
pub fn idle_after(default: Duration) -> Duration {
    default * IDLE_SHARE.load(std::sync::atomic::Ordering::Relaxed) / 100
}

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

/// Which models made a translation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    Firefox,
    Hy,
}

#[derive(Debug, Clone)]
pub enum Outcome {
    Done { text: String, from: String, engine: Engine },
    /// Already in the language asked for.
    Same(String),
    /// No language could be told with confidence.
    Unknown,
    /// The language has no model.
    Unsupported(String),
    Missing { from: Option<String>, need: Need },
    /// The model chosen has no free memory to run in now, and nothing else here reads this.
    NoRoom,
    Failed(String),
    /// The models gave back the text still in its own script: nothing to show as a translation.
    NoTranslation(String),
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

/// Han characters written only in traditional, or only in simplified, Chinese: derived from
/// OpenCC's character tables (Apache-2.0), each sorted.
fn variant_only(traditional: bool) -> &'static [char] {
    static T: std::sync::OnceLock<Vec<char>> = std::sync::OnceLock::new();
    static S: std::sync::OnceLock<Vec<char>> = std::sync::OnceLock::new();
    if traditional {
        T.get_or_init(|| include_str!("data/hanzi-traditional.txt").chars().collect())
    } else {
        S.get_or_init(|| include_str!("data/hanzi-simplified.txt").chars().collect())
    }
}

fn script_counts(text: &str) -> (u32, u32) {
    let (t, s) = (variant_only(true), variant_only(false));
    text.chars().filter(|c| *c >= '\u{3400}').fold((0, 0), |(nt, ns), c| (nt + t.binary_search(&c).is_ok() as u32, ns + s.binary_search(&c).is_ok() as u32))
}

/// Whether Chinese text uses traditional characters, by its characters only one variant has.
fn traditional(text: &str) -> bool {
    let (t, s) = script_counts(text);
    t > s
}

fn simplified(text: &str) -> bool {
    let (t, s) = script_counts(text);
    s > t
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

/// Whether a message has words to translate, rather than only emoji, links or punctuation.
pub fn has_words(text: &str) -> bool {
    text::split(text).iter().any(|p| matches!(p, text::Piece::Prose(s) if s.chars().any(char::is_alphabetic)))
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
/// greetings mostly in lower case. In a script many languages share, a guess resting on few of the
/// model's words and n-grams is flattened in proportion, and one resting on none is flat: what's
/// left is the label tree's own lean (English, the commonest), not the text's. A script of one or
/// two languages is evidence enough on its own, and rules out languages not written in it.
fn weigh(id: &lid::Identifier, text: &str) -> Option<Vec<f32>> {
    let flat = squeeze(text).replace(['\n', '\r'], " ");
    if !flat.chars().any(char::is_alphabetic) {
        return None;
    }
    let (mut p, mut n) = id.probabilities_and_evidence(&flat);
    let lower = flat.to_lowercase();
    if lower != flat {
        let (q, m) = id.probabilities_and_evidence(&lower);
        for (a, b) in p.iter_mut().zip(q) {
            *a = (*a + b) / 2.;
        }
        n = n.max(m);
    }
    let sum: f32 = p.iter().sum();
    if sum <= 0. {
        return None;
    }
    if let Some(i) = main_script(&flat).filter(|&i| distinctive(i)) {
        if n == 0 {
            return None;
        }
        for (a, l) in p.iter_mut().zip(id.labels()) {
            if !written_in(i, &model_lang(l, "")) {
                *a = 0.;
            }
        }
        let sum: f32 = p.iter().sum();
        if sum <= 0. {
            return None;
        }
        p.iter_mut().for_each(|a| *a /= sum);
        return Some(p);
    }
    let (n, k, even) = (n as f32, EVIDENCE_HALF, 1. / p.len() as f32);
    p.iter_mut().for_each(|a| *a = (n * *a / sum + k * even) / (n + k));
    Some(p)
}

/// Rows of evidence at which a guess keeps half its weight.
const EVIDENCE_HALF: f32 = 4.;

/// A message of a word or two: the identifier, trained on sentences, guesses these with a
/// confidence they don't earn ("wait" reads as French at 0.89).
pub fn short(text: &str) -> bool {
    prose(text).split_whitespace().filter(|w| w.chars().any(char::is_alphabetic)).count() <= 2
}

/// Whether the identifier holds few of `text`'s words and n-grams, however many words it has.
fn thin(id: &lid::Identifier, text: &str) -> bool {
    !main_script(text).is_some_and(distinctive) && id.evidence(text).max(id.evidence(&text.to_lowercase())) <= THIN
}

/// Evidence rows at or below which a line is read as thin.
const THIN: usize = 6;

/// How much `text` alone leans to `lang`, 0 to 1.
pub fn lean(id: &lid::Identifier, text: &str, lang: &str) -> f32 {
    let prose = prose(text);
    weigh(id, &prose).map_or(0., |p| id.labels().iter().zip(&p).filter(|(l, _)| model_lang(l, &prose) == lang).map(|(_, w)| *w).sum())
}

/// Whether a short message translated without being asked is best left as the reader's own:
/// their language is a fair reading of it, so a guess at another isn't worth a translation.
/// Weighed with its writer's languages, so "beleza" from someone who writes Portuguese isn't left
/// as English for the English its letters could pass for.
pub fn readers_own(id: &lid::Identifier, text: &str, reader: &str, prior: Option<&[f32]>) -> bool {
    const FAIR: f32 = 0.05;
    let prose = prose(text);
    if !short(&prose) {
        return false;
    }
    let Some(mut p) = weigh(id, &prose) else { return false };
    if let Some(prior) = prior {
        lean_on(id, &prose, &mut p, prior);
    }
    id.labels().iter().zip(&p).filter(|(l, _)| model_lang(l, &prose) == reader).map(|(_, w)| *w).sum::<f32>() >= FAIR
}

/// `p` weighed by its writer's languages, normalised. A line the identifier holds little of is
/// guessed with confidence it doesn't earn: the writer's habits weigh twice as much against it.
fn lean_on(id: &lid::Identifier, prose: &str, p: &mut [f32], prior: &[f32]) {
    let unread = if short(prose) { unread_share(id, prose) } else { 0. };
    let short = short(prose) || thin(id, prose);
    for (a, b) in p.iter_mut().zip(prior) {
        let w = PRIOR_FLOOR + b;
        *a *= if short { w * w } else { w };
    }
    let sum: f32 = p.iter().sum();
    if sum > 0. {
        p.iter_mut().for_each(|a| *a /= sum);
    }
    if unread > 0. {
        for (a, b) in p.iter_mut().zip(prior) {
            *a = (1. - unread) * *a + unread * b;
        }
    }
}

/// Words of short lines, read together, that count as one clear message's vote.
const POOLED_VOTE_WORDS: usize = 8;

/// The least weight a language needs, in short lines read together, to take a share of a vote.
const POOLED_SHARE: f32 = 0.1;

/// The share of `prose`'s words the identifier holds nothing of: its guess rests on the rest
/// alone, so each such word is, for all it knows, in its writer's usual language.
fn unread_share(id: &lid::Identifier, prose: &str) -> f32 {
    let (mut words, mut unread) = (0u32, 0u32);
    for w in prose.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric())).filter(|w| w.chars().any(char::is_alphabetic)) {
        words += 1;
        if id.evidence(w) == 0 && id.evidence(&w.to_lowercase()) == 0 {
            unread += 1;
        }
    }
    if words == 0 { 0. } else { unread as f32 / words as f32 }
}

/// The languages someone writes, from their other messages: each one clear on its own is a
/// vote. `None` when none is clear.
pub fn prior<'a>(id: &lid::Identifier, messages: impl IntoIterator<Item = &'a str>) -> Option<Vec<f32>> {
    let mut votes = vec![0f32; id.labels().len()];
    let top = |p: &[f32]| p.iter().copied().enumerate().max_by(|a, b| a.1.total_cmp(&b.1));
    // Lines too short to vote alone are read together: someone who writes only short lines
    // still writes a language.
    let mut pooled = String::new();
    for m in messages {
        let prose = prose(m);
        match weigh(id, &prose).as_deref().and_then(top) {
            Some((i, p)) if p >= VOTE => votes[i] += 1.,
            _ => {
                pooled.push_str(&prose);
                pooled.push('\n');
            }
        }
    }
    // Read together they vote by their weights, a share per language they could be; only for
    // someone with no clear line, as blurred votes beside clear ones only blur them.
    let words = pooled.split_whitespace().count();
    if words >= POOLED_VOTE_WORDS
        && votes.iter().all(|v| *v == 0.)
        && let Some(p) = weigh(id, &pooled)
    {
        let n = (words / POOLED_VOTE_WORDS) as f32;
        for (v, p) in votes.iter_mut().zip(p) {
            if p >= POOLED_SHARE {
                *v += n * p;
            }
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
    detect_among(id, text, prior, reader, &catalog::known)
}

/// [`detect`], naming only languages `known` says some engine here reads.
pub fn detect_among(id: &lid::Identifier, text: &str, prior: Option<&[f32]>, reader: Option<&str>, known: &dyn Fn(&str) -> bool) -> Detected {
    let prose = prose(text);
    let Some(mut p) = weigh(id, &prose) else { return Detected::Unknown };
    let lang = |i: usize| model_lang(&id.labels()[i], &prose);
    let alone_top = (0..p.len()).max_by(|&a, &b| p[a].total_cmp(&p[b]));
    let theirs = |i: usize| reader.is_some_and(|r| lang(i) == r);
    let reader_alone: f32 = (0..p.len()).filter(|&i| theirs(i)).map(|i| p[i]).sum();
    let readers_own = alone_top.is_some_and(theirs) || reader_alone >= SURE;
    if let Some(prior) = prior {
        lean_on(id, &prose, &mut p, prior);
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
    let ours = best(&|i| known(&lang(i)));
    match ours {
        Some(i) if i == top || p[top] < SURE => {
            if p[i] >= MIN_CONFIDENCE { Detected::Lang(lang(i), p[i]) } else { Detected::Unknown }
        }
        _ if p[top] >= SURE => Detected::Unsupported(lang(top)),
        _ => Detected::Unknown,
    }
}

/// What a short line's script says, where the identifier had nothing: Hangul is Korean, kana
/// Japanese, Han alone Chinese (in the variant its writer uses), and so on. A script several
/// languages share names one only when its writer's other messages do.
pub fn by_script(labels: &[String], text: &str, prior: Option<&[f32]>, hant: bool, known: &dyn Fn(&str) -> bool) -> Detected {
    let prose = prose(text);
    let mut counts = [0u32; SCRIPTS.len()];
    let mut letters = 0u32;
    let mut kana = false;
    for c in prose.chars().filter(|c| c.is_alphabetic()) {
        letters += 1;
        kana |= matches!(c, '\u{3040}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9f}');
        if let Some(i) = SCRIPTS.iter().position(|s| s.0.iter().any(|r| r.contains(&c))) {
            counts[i] += 1;
        }
    }
    if kana {
        counts[1] += std::mem::take(&mut counts[2]);
    }
    let Some((i, &n)) = counts.iter().enumerate().max_by_key(|(_, n)| **n) else { return Detected::Unknown };
    if n == 0 || n * 5 < letters * 3 {
        return Detected::Unknown;
    }
    let (_, langs, default) = SCRIPTS[i];
    let resolve = |l: &str| -> String {
        match l {
            "zh" if hant || traditional(&prose) => "zh-Hant".into(),
            "zh" => "zh-Hans".into(),
            l => l.into(),
        }
    };
    let from_prior = prior.and_then(|p| {
        langs
            .iter()
            .filter_map(|l| {
                let w: f32 = labels.iter().zip(p).filter(|(lab, _)| model_lang(lab, "").split('-').next() == Some(l)).map(|(_, w)| *w).sum();
                (w > 0.).then_some((*l, w))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(l, _)| l)
    });
    let Some(lang) = from_prior.or((default || langs.len() == 1).then(|| langs[0])) else { return Detected::Unknown };
    let lang = resolve(lang);
    if known(&lang) { Detected::Lang(lang, SURE) } else { Detected::Unsupported(lang) }
}

/// Scripts by their letters, the languages written in each (most likely first), and whether the
/// first stands for the script without a writer's history.
type Script = (&'static [std::ops::RangeInclusive<char>], &'static [&'static str], bool);
const SCRIPTS: &[Script] = &[
    (&['\u{ac00}'..='\u{d7af}', '\u{1100}'..='\u{11ff}', '\u{3130}'..='\u{318f}'], &["ko"], true),
    (&['\u{3040}'..='\u{30ff}', '\u{31f0}'..='\u{31ff}', '\u{ff66}'..='\u{ff9f}'], &["ja"], true),
    (&['\u{4e00}'..='\u{9fff}', '\u{3400}'..='\u{4dbf}', '\u{f900}'..='\u{faff}', '\u{20000}'..='\u{2ffff}'], &["zh", "ja"], true),
    (&['\u{0e00}'..='\u{0e7f}'], &["th"], true),
    (&['\u{0590}'..='\u{05ff}'], &["he", "yi"], true),
    (&['\u{0370}'..='\u{03ff}', '\u{1f00}'..='\u{1fff}'], &["el"], true),
    (&['\u{10a0}'..='\u{10ff}'], &["ka"], true),
    (&['\u{0530}'..='\u{058f}'], &["hy"], true),
    (&['\u{1780}'..='\u{17ff}'], &["km"], true),
    (&['\u{0e80}'..='\u{0eff}'], &["lo"], true),
    (&['\u{1000}'..='\u{109f}'], &["my"], true),
    (&['\u{0f00}'..='\u{0fff}'], &["bo"], true),
    (&['\u{0d80}'..='\u{0dff}'], &["si"], true),
    (&['\u{1200}'..='\u{139f}'], &["am"], true),
    (&['\u{0a80}'..='\u{0aff}'], &["gu"], true),
    (&['\u{0a00}'..='\u{0a7f}'], &["pa"], true),
    (&['\u{0b80}'..='\u{0bff}'], &["ta"], true),
    (&['\u{0c00}'..='\u{0c7f}'], &["te"], true),
    (&['\u{0c80}'..='\u{0cff}'], &["kn"], true),
    (&['\u{0d00}'..='\u{0d7f}'], &["ml"], true),
    (&['\u{0b00}'..='\u{0b7f}'], &["or"], true),
    (&['\u{0980}'..='\u{09ff}'], &["bn", "as"], true),
    (&['\u{0900}'..='\u{097f}'], &["hi", "mr", "ne"], false),
    (&['\u{0600}'..='\u{06ff}', '\u{0750}'..='\u{077f}'], &["ar", "fa", "ur", "ps", "ckb", "ug", "sd", "kk-Arab"], false),
    (&['\u{0400}'..='\u{04ff}'], &["ru", "uk", "bg", "sr", "be", "mk", "kk", "ky", "tg", "mn", "tt", "ba"], false),
];

/// The script most of `text`'s letters are in, as an index of [`SCRIPTS`]; Latin and other
/// scripts it doesn't list count against all.
fn main_script(text: &str) -> Option<usize> {
    let mut counts = [0u32; SCRIPTS.len()];
    let mut letters = 0u32;
    for c in text.chars().filter(|c| c.is_alphabetic()) {
        letters += 1;
        if let Some(i) = SCRIPTS.iter().position(|s| s.0.iter().any(|r| r.contains(&c))) {
            counts[i] += 1;
        }
    }
    // Japanese mixes kana and kanji, often neither a majority alone.
    if counts[KANA] > 0 && (counts[KANA] + counts[HAN]) * 2 > letters {
        return Some(KANA);
    }
    let (i, &n) = counts.iter().enumerate().max_by_key(|(_, n)| **n)?;
    (n > 0 && n * 2 > letters).then_some(i)
}

/// [`SCRIPTS`] rows for kana and Han.
const KANA: usize = 1;
const HAN: usize = 2;

/// Whether `out` is no translation of `src`: still in its script (see [`untranslated`]), its words
/// handed back unchanged, empty, or stuck repeating a word. The models do each with words they
/// don't know, which chat abbreviations mostly are.
pub fn failed_output(src: &str, out: &str, to: &str) -> bool {
    let words = |t: &str| -> Vec<String> { prose(t).split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().any(char::is_alphabetic)).map(str::to_lowercase).collect() };
    let (sw, ow) = (words(src), words(out));
    if sw.is_empty() {
        return false;
    }
    let stuck = |w: &[String]| w.windows(3).any(|x| x[0] == x[1] && x[1] == x[2]);
    untranslated(src, out, to) || ow.is_empty() || sw == ow || (stuck(&ow) && !stuck(&sw))
}

/// Whether a third or more of `src`'s letters in its own script are still in `out`, though `to`
/// isn't written in it: a model that couldn't read its input copies it through, whole or in part.
/// Letters, not shares of `out`, since one Han character carries a word.
pub fn untranslated(src: &str, out: &str, to: &str) -> bool {
    let Some(s) = main_script(src) else { return false };
    !written_in(s, to) && script_letters(out, s) * 3 >= script_letters(src, s)
}

/// Whether `lang` is written in [`SCRIPTS`]`[script]`; Japanese is written in Han and kana.
fn written_in(script: usize, lang: &str) -> bool {
    // These two name a script their base language isn't usually written in.
    let base = if matches!(lang, "kk-Arab" | "mn-Mong") { lang } else { lang.split('-').next().unwrap_or(lang) };
    SCRIPTS[script].1.contains(&base) || (base == "ja" && matches!(script, KANA | HAN))
}

/// A script of one or two languages, which names its language without the identifier.
fn distinctive(script: usize) -> bool {
    SCRIPTS[script].1.len() <= 2
}

fn script_letters(text: &str, script: usize) -> u32 {
    text.chars().filter(|c| c.is_alphabetic() && SCRIPTS[script].0.iter().any(|r| r.contains(c))).count() as u32
}

/// Whether a writer's Chinese is traditional, from their other messages.
pub fn writes_traditional<'a>(messages: impl IntoIterator<Item = &'a str> + Clone) -> bool {
    messages.clone().into_iter().any(traditional) && !messages.into_iter().any(simplified)
}

/// Everything the worker makes of a message: [`detect_among`], with its writer's Chinese
/// variant (`hant`, see [`writes_traditional`]) and [`by_script`] where it has nothing.
pub fn detect_for(id: &lid::Identifier, text: &str, prior: Option<&[f32]>, hant: bool, reader: Option<&str>, known: &dyn Fn(&str) -> bool) -> Detected {
    match detect_among(id, text, prior, reader, known) {
        Detected::Unknown => by_script(id.labels(), text, prior, hant, known),
        Detected::Lang(l, p) => match han_writing(text) {
            Some(Han { kana: true, .. }) if l.starts_with("zh") => Detected::Lang("ja".into(), p),
            Some(Han { kana: false, han }) if l == "ja" && han >= JA_WITHOUT_KANA => Detected::Lang(chinese(text, hant), p),
            _ if l == "zh-Hans" && hant && !simplified(text) => Detected::Lang("zh-Hant".into(), p),
            _ => Detected::Lang(l, p),
        },
        d => d,
    }
}

/// Japanese prose this long always carries kana; the identifier, trained on longer text, still
/// calls kana-free Chinese Japanese.
const JA_WITHOUT_KANA: u32 = 4;

struct Han {
    han: u32,
    kana: bool,
}

/// Han characters in `text`'s prose and whether kana is among them; `None` without Han.
fn han_writing(text: &str) -> Option<Han> {
    let mut w = Han { han: 0, kana: false };
    for c in prose(text).chars() {
        w.kana |= matches!(c, '\u{3040}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9f}');
        w.han += matches!(c, '\u{4e00}'..='\u{9fff}' | '\u{3400}'..='\u{4dbf}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{2ffff}') as u32;
    }
    (w.han > 0).then_some(w)
}

/// Chinese text's variant: its own characters first, then what its writer usually writes.
fn chinese(text: &str, hant: bool) -> String {
    if traditional(text) || (hant && !simplified(text)) { "zh-Hant".into() } else { "zh-Hans".into() }
}

pub type Reply = Box<dyn FnOnce(Outcome) + Send>;

/// A message's writer's other messages, newest first, which [`prior`] reads. Messages of one
/// writer share it, and the worker reads it once for them all.
pub type Writer = std::sync::Arc<Vec<String>>;

/// Which engines a job may still go to.
#[derive(Clone, Copy, PartialEq)]
#[cfg_attr(not(feature = "hy"), allow(dead_code))]
enum Engines {
    Either,
    /// Hy already failed this one.
    Firefox,
    /// Hy had no memory for it: Firefox with what is here, and nothing to download.
    FirefoxHere,
    /// Firefox, standing in for a Hy run that failed: only with what is installed.
    AfterHy,
}

enum Job {
    Translate { text: String, writer: Writer, asked: bool, from: Option<String>, to: String, reply: Reply, engines: Engines },
    Detect { text: String, writer: Writer, reply: Box<dyn FnOnce(Detected) + Send> },
    Languages { writer: Writer, reply: Box<dyn FnOnce(Vec<(String, f32)>) + Send> },
    Forget(String),
}

/// The translation worker: one thread, holding at most `cap` models and the identifier, all
/// dropped after a few minutes idle.
#[derive(Clone)]
pub struct Translator {
    tx: mpsc::Sender<Job>,
    store: Store,
    phone: bool,
    #[cfg(feature = "hy")]
    hy: hy::service::Service,
    prefer_hy: Arc<AtomicBool>,
}

impl Translator {
    /// `phone` picks Firefox's Android builds where they exist and keeps one pair loaded.
    pub fn spawn(store: Store, phone: bool) -> Translator {
        Self::spawn_with(store, phone, |work| {
            std::thread::Builder::new().name("translate".into()).spawn(work).expect("the translation thread starts");
        })
    }

    /// [`Translator::spawn`] on a thread `start` makes: a browser's comes from its own workers.
    pub fn spawn_with(store: Store, phone: bool, start: impl FnOnce(Box<dyn FnOnce() + Send>)) -> Translator {
        let (tx, rx) = mpsc::channel();
        let at = store.clone();
        #[cfg(feature = "hy")]
        let hy = hy::service::Service::default();
        #[cfg(feature = "hy")]
        let hy_at = hy.clone();
        let prefer_hy = Arc::new(AtomicBool::new(false));
        let (prefer_at, again) = (prefer_hy.clone(), tx.clone());
        start(Box::new(move || {
                Worker {
                    store: at,
                    phone,
                    lid: None,
                    priors: Vec::new(),
                    loaded: Vec::new(),
                    cap: if phone { 2 } else { 4 },
                    #[cfg(feature = "hy")]
                    hy: hy_at,
                    prefer_hy: prefer_at,
                    again,
                }
                .run(rx)
            }));
        Translator {
            tx,
            store,
            phone,
            #[cfg(feature = "hy")]
            hy,
            prefer_hy,
        }
    }

    /// Which engine translates where both can: the other is only the fallback.
    pub fn set_prefer_hy(&self, on: bool) {
        self.prefer_hy.store(on, Ordering::Relaxed);
    }

    pub fn prefers_hy(&self) -> bool {
        self.prefer_hy.load(Ordering::Relaxed)
    }

    /// Whether `from` into `to` goes to Hy: it's chosen, on, and reads both.
    pub fn hy_translates(&self, from: &str, to: &str) -> bool {
        self.hy() && self.prefers_hy() && hy_reads(from) && hy_reads(to)
    }

    /// Hy on, with its model and where it runs, or off.
    #[cfg(feature = "hy")]
    pub fn set_hy(&self, config: Option<hy::service::Config>) {
        self.hy.configure(config);
    }

    /// At quit: Hy stops at its next token, takes no more work, and frees its model.
    #[cfg(feature = "hy")]
    pub fn stop_hy(&self) {
        hy::stop();
        self.hy.close();
    }

    /// After [`Translator::stop_hy`]: whether every Hy model is freed by `deadline`.
    #[cfg(feature = "hy")]
    pub fn hy_freed_by(&self, deadline: Instant) -> bool {
        while hy::live_models() > 0 {
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        true
    }

    /// Whether Hy is on.
    pub fn hy(&self) -> bool {
        #[cfg(feature = "hy")]
        return self.hy.active();
        #[cfg(not(feature = "hy"))]
        false
    }

    /// Whether some engine here can translate `from` into `to`, given its models.
    pub fn supported(&self, from: &str, to: &str) -> bool {
        from != to && (catalog::route(from, to, self.phone).is_some() || (self.hy() && hy_reads(from) && hy_reads(to)))
    }

    /// Whether some engine here reads `lang`.
    pub fn known(&self, lang: &str) -> bool {
        catalog::known(lang) || (self.hy() && hy_reads(lang))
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
        let _ = self.tx.send(Job::Translate { text, writer, asked, from, to, reply, engines: Engines::Either });
    }

    pub fn detect(&self, text: String, writer: Writer, reply: Box<dyn FnOnce(Detected) + Send>) {
        let _ = self.tx.send(Job::Detect { text, writer, reply });
    }

    /// The shares of the languages `writer` writes: empty where no message of theirs is clear.
    pub fn languages(&self, writer: Writer, reply: Box<dyn FnOnce(Vec<(String, f32)>) + Send>) {
        let _ = self.tx.send(Job::Languages { writer, reply });
    }

    /// Unloads a direction about to be removed.
    pub fn forget(&self, d: &Direction) {
        let _ = self.tx.send(Job::Forget(d.id()));
    }
}

/// What the Firefox worker made of a job.
enum Step {
    Now(Outcome),
    /// Hy's, from this language, of this text.
    Hy(String, String),
}

/// A translation routed to Firefox's models, waiting to run.
struct Turn {
    text: String,
    from: String,
    route: Vec<&'static Direction>,
    hy_can: bool,
}

struct Ready {
    turn: Turn,
    writer: Writer,
    to: String,
    /// Taken by whichever thread has the answer.
    reply: std::sync::Mutex<Option<Reply>>,
}

enum Routed {
    Now(Step),
    Firefox(Turn),
}

/// `work`, its panic made an error: one bad message doesn't take the worker with it.
fn caught<T>(work: impl FnOnce() -> T) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).map_err(|_| "the translation engine stopped".into())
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
    /// The writers read lately, most recent last, what [`prior`] made of each, and whether their
    /// Chinese is traditional.
    priors: Vec<(Writer, Option<Vec<f32>>, bool)>,
    loaded: Vec<Loaded>,
    cap: usize,
    #[cfg(feature = "hy")]
    hy: hy::service::Service,
    prefer_hy: Arc<AtomicBool>,
    /// Back to this worker: Firefox's turn when Hy fails.
    again: mpsc::Sender<Job>,
}

fn hy_reads(lang: &str) -> bool {
    #[cfg(feature = "hy")]
    return hy::knows(lang);
    #[cfg(not(feature = "hy"))]
    {
        let _ = lang;
        false
    }
}

/// How a translation will be made, given what's installed and whether Hy is on.
#[derive(Debug)]
enum Plan {
    Firefox(Vec<&'static Direction>),
    Hy,
    Missing(Vec<&'static Direction>),
    Unsupported(String),
}

/// One engine per translation: the preferred one where it can, else whichever can.
fn plan(store: &Store, from: &str, to: &str, phone: bool, hy: bool, prefer_hy: bool) -> Plan {
    let hy_can = hy && hy_reads(from) && hy_reads(to);
    let route = if catalog::known(from) { catalog::route(from, to, phone) } else { None };
    match route {
        Some(r) => {
            let missing: Vec<_> = r.iter().copied().filter(|d| !store.installed(d)).collect();
            if hy_can && (prefer_hy || !missing.is_empty()) {
                Plan::Hy
            } else if missing.is_empty() {
                Plan::Firefox(r)
            } else {
                Plan::Missing(missing)
            }
        }
        None if hy_can => Plan::Hy,
        None if !catalog::known(from) && !hy_reads(from) => Plan::Unsupported(from.to_string()),
        None if !catalog::known(from) && !hy => Plan::Unsupported(from.to_string()),
        None => Plan::Unsupported(to.to_string()),
    }
}

#[cfg(not(target_family = "wasm"))]
fn recv_timeout(rx: &mpsc::Receiver<Job>, wait: Duration) -> Result<Job, mpsc::RecvTimeoutError> {
    rx.recv_timeout(wait)
}

/// std's timed wait reads the clock wasm32 lacks: there the worker looks in on a short sleep.
#[cfg(target_family = "wasm")]
fn recv_timeout(rx: &mpsc::Receiver<Job>, wait: Duration) -> Result<Job, mpsc::RecvTimeoutError> {
    let until = Instant::now() + wait;
    loop {
        match rx.try_recv() {
            Ok(j) => return Ok(j),
            Err(mpsc::TryRecvError::Disconnected) => return Err(mpsc::RecvTimeoutError::Disconnected),
            Err(mpsc::TryRecvError::Empty) if Instant::now() >= until => return Err(mpsc::RecvTimeoutError::Timeout),
            Err(mpsc::TryRecvError::Empty) => std::thread::sleep(Duration::from_millis(25)),
        }
    }
}

impl Worker {
    fn run(mut self, rx: mpsc::Receiver<Job>) {
        // What arrived while a batch was being gathered, taken before anything newer.
        let mut held = std::collections::VecDeque::new();
        loop {
            let job = if let Some(j) = held.pop_front() {
                j
            } else if self.lid.is_none() && self.loaded.is_empty() {
                match rx.recv() {
                    Ok(j) => j,
                    Err(_) => return,
                }
            } else {
                match recv_timeout(&rx, idle_after(IDLE)) {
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
                job @ Job::Translate { .. } => {
                    // Messages already waiting are translated together, one to a core.
                    let mut batch = vec![job];
                    while batch.len() < cores() {
                        match held.pop_front().or_else(|| rx.try_recv().ok()) {
                            Some(j @ Job::Translate { .. }) => batch.push(j),
                            Some(other) => {
                                held.push_front(other);
                                break;
                            }
                            None => break,
                        }
                    }
                    self.translate_all(batch);
                }
                Job::Detect { text, writer, reply } => {
                    let hy = self.hy_on();
                    let got = self.detect(&text, &writer, None, hy).unwrap_or(Detected::Unknown);
                    reply(got);
                }
                Job::Languages { writer, reply } => reply(self.shares(&writer)),
                Job::Forget(id) => self.loaded.retain(|l| l.id != id),
            }
        }
    }

    fn identifier(&mut self) -> Result<&lid::Identifier, String> {
        if self.lid.is_none() {
            let bytes = self.store.disk().read(&self.store.lid_path()).map_err(|e| e.to_string())?;
            self.lid = Some(lid::Identifier::from_bytes(&bytes).map_err(|e| e.to_string())?);
        }
        Ok(self.lid.as_ref().unwrap())
    }

    fn detect(&mut self, text: &str, writer: &Writer, reader: Option<&str>, hy: bool) -> Result<Detected, String> {
        let at = self.writer(writer)?;
        let id = self.lid.as_ref().unwrap();
        let known = |l: &str| catalog::known(l) || (hy && hy_reads(l));
        let (_, prior, hant) = &self.priors[at];
        Ok(detect_for(id, text, prior.as_deref(), *hant, reader, &known))
    }

    fn shares(&mut self, writer: &Writer) -> Vec<(String, f32)> {
        let Ok(at) = self.writer(writer) else { return Vec::new() };
        let (Some(id), Some(prior)) = (self.lid.as_ref(), self.priors[at].1.as_ref()) else { return Vec::new() };
        id.labels().iter().zip(prior).filter(|(_, p)| **p > 0.).map(|(l, p)| (model_lang(l, ""), *p)).collect()
    }

    /// Where `writer`'s prior is in [`Worker::priors`], read now if it isn't.
    fn writer(&mut self, writer: &Writer) -> Result<usize, String> {
        self.identifier()?;
        let id = self.lid.as_ref().unwrap();
        const KEEP: usize = 16;
        let at = match self.priors.iter().position(|(w, ..)| std::sync::Arc::ptr_eq(w, writer) || **w == **writer) {
            Some(i) => i,
            None => {
                if self.priors.len() >= KEEP {
                    self.priors.remove(0);
                }
                let hant = writes_traditional(writer.iter().map(String::as_str));
                self.priors.push((writer.clone(), prior(id, writer.iter().map(String::as_str)), hant));
                self.priors.len() - 1
            }
        };
        Ok(at)
    }

    fn hy_on(&self) -> bool {
        #[cfg(feature = "hy")]
        return self.hy.active();
        #[cfg(not(feature = "hy"))]
        false
    }

    /// Hy's translation, or on any failure (copied through untranslated included) Firefox's.
    #[cfg(feature = "hy")]
    fn hy_job(&self, text: String, writer: Writer, from: String, to: String, reply: Reply) {
        let (lang, src, target, again) = (from.clone(), text.clone(), to.clone(), self.again.clone());
        self.hy.submit(from, to, text, Box::new(move |r| match r {
            Ok(text) if !failed_output(&src, &text, &target) => reply(Outcome::Done { text, from: lang, engine: Engine::Hy }),
            r => {
                let engines = match r {
                    Err(e) if e == hy::NO_ROOM => Engines::FirefoxHere,
                    Err(e) if e == "off" => Engines::Firefox,
                    _ => Engines::AfterHy,
                };
                let _ = again.send(Job::Translate { text: src, writer, asked: true, from: Some(lang), to: target, reply, engines });
            }
        }));
    }

    #[cfg(not(feature = "hy"))]
    fn hy_job(&self, _: String, _: Writer, _: String, _: String, reply: Reply) {
        reply(Outcome::Failed("Hy is not in this build".into()));
    }

    fn translate_all(&mut self, batch: Vec<Job>) {
        let mut ready: Vec<Ready> = Vec::new();
        for job in batch {
            let Job::Translate { text, writer, asked, from, to, reply, engines } = job else { continue };
            let routed = caught(|| self.route(&text, &writer, asked, from, &to, engines));
            let turn = match routed {
                Ok(Routed::Firefox(turn)) => turn,
                Ok(Routed::Now(step)) => {
                    self.deliver(step, writer, to, reply);
                    continue;
                }
                Err(e) => {
                    reply(Outcome::Failed(e));
                    continue;
                }
            };
            // Only as many models at once as stay loaded.
            let mut wanted: Vec<String> = ready.iter().flat_map(|r| &r.turn.route).chain(&turn.route).map(|d| d.id()).collect();
            wanted.sort_unstable();
            wanted.dedup();
            if wanted.len() > self.cap {
                self.run_ready(&mut ready);
            }
            match turn.route.iter().try_for_each(|d| self.engine(d).map(drop)) {
                Ok(()) => ready.push(Ready { turn, writer, to, reply: Some(reply).into() }),
                Err(e) => {
                    let step = self.settle(turn, &to, Err(e));
                    self.deliver(step, writer, to, reply);
                }
            }
        }
        self.run_ready(&mut ready);
    }

    fn run_ready(&mut self, ready: &mut Vec<Ready>) {
        let turns: Vec<(&Ready, Vec<(&fxtranslate::engine::Engine, &'static str)>)> = ready
            .iter()
            .map(|r| (r, r.turn.route.iter().filter_map(|d| self.loaded_engine(d).map(|e| (e, d.to))).collect()))
            .collect();
        let outs = side_by_side(&turns, |(ready, engines)| {
            let Turn { text, from, .. } = &ready.turn;
            let out = caught(|| engines.iter().fold(text.clone(), |text, (engine, to)| translate_marked(engine, &text, to)));
            match out {
                // A good answer goes out at once, the rest of the batch still running.
                Ok(out) if !failed_output(text, &out, &ready.to) => {
                    if let Some(reply) = ready.reply.lock().unwrap_or_else(|e| e.into_inner()).take() {
                        reply(Outcome::Done { text: out, from: from.clone(), engine: Engine::Firefox });
                    }
                    None
                }
                out => Some(out),
            }
        });
        drop(turns);
        for (r, out) in ready.drain(..).zip(outs) {
            let (Some(out), Some(reply)) = (out, r.reply.into_inner().unwrap_or_else(|e| e.into_inner())) else { continue };
            let step = caught(|| self.settle(r.turn, &r.to, out)).unwrap_or_else(|e| Step::Now(Outcome::Failed(e)));
            self.deliver(step, r.writer, r.to, reply);
        }
    }

    fn deliver(&self, step: Step, writer: Writer, to: String, reply: Reply) {
        match step {
            Step::Now(o) => reply(o),
            Step::Hy(from, text) => self.hy_job(text, writer, from, to, reply),
        }
    }

    /// Everything about a translation up to running its models.
    fn route(&mut self, text: &str, writer: &Writer, asked: bool, from: Option<String>, to: &str, engines: Engines) -> Routed {
        let hy = self.hy_on() && engines == Engines::Either;
        let prefer_hy = self.prefer_hy.load(Ordering::Relaxed);
        let mut sure = true;
        let from = match from {
            Some(f) => f,
            None => {
                if !self.store.has_lid() {
                    return Routed::Now(Step::Now(Outcome::Missing { from: None, need: Need { lid: true, directions: vec![] } }));
                }
                if !asked
                    && let Ok(at) = self.writer(writer)
                    && readers_own(self.lid.as_ref().unwrap(), text, to, self.priors[at].1.as_deref())
                {
                    return Routed::Now(Step::Now(Outcome::Same(to.to_string())));
                }
                match self.detect(text, writer, asked.then_some(to), hy) {
                    Ok(Detected::Lang(lang, p)) => {
                        if p < SURE && matches!(plan(&self.store, &lang, to, self.phone, hy, prefer_hy), Plan::Missing(_)) {
                            return Routed::Now(Step::Now(Outcome::Unknown));
                        }
                        sure = p >= SURE;
                        lang
                    }
                    Ok(Detected::Unknown) => return Routed::Now(Step::Now(Outcome::Unknown)),
                    Ok(Detected::Unsupported(lang)) => return Routed::Now(Step::Now(Outcome::Unsupported(lang))),
                    Err(e) => return Routed::Now(Step::Now(Outcome::Failed(e))),
                }
            }
        };
        if from == to {
            return Routed::Now(Step::Now(Outcome::Same(from)));
        }
        // Shorthand is another language's word, or none: written out only when the language is
        // certain, or the written-out line reads as that language for certain.
        let mut expanded = abbrev::expand(&from, text);
        if !sure
            && expanded != text
            && !matches!(self.detect(&expanded, writer, asked.then_some(to), hy), Ok(Detected::Lang(ref l, p)) if *l == from && p >= SURE)
        {
            expanded = text.into();
        }
        let text = expanded.as_ref();
        let hy_step = |from: String| Step::Hy(from, text.to_string());
        let hy_can = hy && hy_reads(&from) && hy_reads(to);
        let route = match plan(&self.store, &from, to, self.phone, hy, prefer_hy) {
            Plan::Firefox(r) => r,
            Plan::Hy => return Routed::Now(hy_step(from)),
            Plan::Missing(_) | Plan::Unsupported(_) if engines == Engines::FirefoxHere => return Routed::Now(Step::Now(Outcome::NoRoom)),
            // Hy was asked and gave nothing: a download is no answer to that.
            Plan::Missing(_) | Plan::Unsupported(_) if engines == Engines::AfterHy => return Routed::Now(Step::Now(Outcome::NoTranslation(from))),
            Plan::Missing(missing) => return Routed::Now(Step::Now(Outcome::Missing { from: Some(from), need: Need { lid: false, directions: missing } })),
            Plan::Unsupported(l) => return Routed::Now(Step::Now(Outcome::Unsupported(l))),
        };
        Routed::Firefox(Turn { text: text.to_string(), from, route, hy_can })
    }

    /// What a route's models made of a turn: that, or whatever else can be tried.
    fn settle(&mut self, turn: Turn, to: &str, out: Result<String, String>) -> Step {
        let Turn { text, from, hy_can, .. } = turn;
        let text = text.as_str();
        let hy_step = |from: String| Step::Hy(from, text.to_string());
        let out = match out {
            Ok(out) => out,
            Err(_) if hy_can => return hy_step(from),
            Err(e) => return Step::Now(Outcome::Failed(e)),
        };
        if failed_output(text, &out, to) {
            if hy_can {
                return hy_step(from);
            }
            // Chinese read as the wrong variant passes through its model unread.
            let other = match from.as_str() {
                "zh-Hans" => Some("zh-Hant"),
                "zh-Hant" => Some("zh-Hans"),
                _ => None,
            };
            if let Some(other) = other
                && let Plan::Firefox(r) = plan(&self.store, other, to, self.phone, false, false)
                && let Ok(out) = self.run_route(&r, text)
                && !failed_output(text, &out, to)
            {
                return Step::Now(Outcome::Done { text: out, from: other.into(), engine: Engine::Firefox });
            }
            return Step::Now(Outcome::NoTranslation(from));
        }
        Step::Now(Outcome::Done { text: out, from, engine: Engine::Firefox })
    }

    fn run_route(&mut self, route: &[&'static Direction], text: &str) -> Result<String, String> {
        let mut out = text.to_string();
        for d in route {
            out = translate_marked(self.engine(d)?, &out, d.to);
        }
        Ok(out)
    }

    fn loaded_engine(&self, d: &Direction) -> Option<&fxtranslate::engine::Engine> {
        let id = d.id();
        self.loaded.iter().find(|l| l.id == id).map(|l| &l.engine)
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
    let disk = store.disk();
    let read = |p: std::path::PathBuf| disk.read(&p).map_err(|e| e.to_string());
    let lex = fxtranslate::shortlist::Shortlist::from_bytes(&read(path(FileKind::Lex)?)?);
    if disk.maps() {
        return Ok(fxtranslate::engine::Engine::load_mmapped(path(FileKind::Model)?, src, trg)?.with_shortlist(lex));
    }
    let shared = src == trg;
    let src = read(src)?;
    let trg = if shared { src.clone() } else { read(trg)? };
    Ok(fxtranslate::engine::Engine::from_bytes(&read(path(FileKind::Model)?)?, &src, &trg)?.with_shortlist(lex))
}

/// The text through the model, line by line; see [`mask`].
fn translate_marked(engine: &fxtranslate::engine::Engine, text: &str, to: &str) -> String {
    let run = |s: &str| {
        Ok(if unspaced(to) { translate_prose(engine, s) } else { translate_prose(engine, &space_sentences(s)) })
    };
    mask::translate(text, to, run).unwrap_or_else(|_| text.to_string())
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
    let outs = side_by_side(&units, |u| {
        let src = squeeze(u.of(s));
        let src = src.as_ref();
        let out = if engine.src_ids(src).len() > fxtranslate::segment::CONTEXT_WINDOW {
            engine.translate_long(src)
        } else {
            best_cased(engine, src)
        };
        capitalise_like(src, drop_repeats(src, &without_emoji(&out)))
    });
    fxtranslate::segment::reassemble(s, &units, &outs)
}

/// Cores to translate on.
fn cores() -> usize {
    static CORES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *CORES.get_or_init(|| if cfg!(target_family = "wasm") { 1 } else { std::thread::available_parallelism().map_or(1, |n| n.get()) })
}

thread_local! {
    /// Set on a thread that already has its core to itself: nothing under it fans out again.
    static FANNED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `make` over each of `items`, in order, on as many threads as there are cores for.
fn side_by_side<T: Sync, R: Send>(items: &[T], make: impl Fn(&T) -> R + Sync) -> Vec<R> {
    #[cfg(not(target_family = "wasm"))]
    {
        let threads = cores().min(items.len());
        if threads > 1 && !FANNED.get() {
            let next = std::sync::atomic::AtomicUsize::new(0);
            // With a thread to every core, each is left to its own work.
            let full = threads == cores();
            let work = || {
                let was = FANNED.replace(full);
                let mut done = Vec::new();
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    done.push((std::ptr::from_ref(item).addr(), make(item)));
                }
                FANNED.set(was);
                done
            };
            let mut done = std::thread::scope(|s| {
                let others: Vec<_> = (1..threads).map(|_| s.spawn(work)).collect();
                let mut done = work();
                for other in others {
                    done.extend(other.join().unwrap_or_else(|e| std::panic::resume_unwind(e)));
                }
                done
            });
            done.sort_unstable_by_key(|(at, _)| *at);
            return done.into_iter().map(|(_, out)| out).collect();
        }
    }
    items.iter().map(make).collect()
}

/// Letters held for emphasis ("holaaaa", "siiiim") said once: the models read the stretched word
/// as a new one. Runs of four or more only, so a word's own triple letters stay; a word of one
/// letter repeated ("kkkk") is left as it is.
pub fn squeeze(s: &str) -> std::borrow::Cow<'_, str> {
    let run = |w: &str| {
        let mut it = w.chars().peekable();
        let mut longest = 0;
        while let Some(c) = it.next() {
            let mut n = 1;
            while it.peek() == Some(&c) {
                it.next();
                n += 1;
            }
            if c.is_alphabetic() {
                longest = longest.max(n);
            }
        }
        longest
    };
    let one_letter = |w: &str| w.chars().filter(|c| c.is_alphabetic()).collect::<std::collections::BTreeSet<_>>().len() <= 1;
    if !s.split_whitespace().any(|w| run(w) >= 4 && !one_letter(w)) {
        return s.into();
    }
    let mut out = String::with_capacity(s.len());
    for (i, w) in s.split(' ').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        if run(w) < 4 || one_letter(w) {
            out.push_str(w);
            continue;
        }
        let chars: Vec<char> = w.chars().collect();
        let mut j = 0;
        while j < chars.len() {
            let c = chars[j];
            let mut k = j;
            while k < chars.len() && chars[k] == c {
                k += 1;
            }
            let n = if c.is_alphabetic() && k - j >= 4 { 1 } else { k - j };
            out.extend(std::iter::repeat_n(c, n));
            j = k;
        }
    }
    out.into()
}

/// A short line typed in lower case, translated as written and with a sentence's capital, keeping
/// whichever the model is surer of: the models learned from edited text, and read "gute nacht" or
/// "привіт" worse than "Gute nacht" or "Привіт", though not always.
fn best_cased(engine: &fxtranslate::engine::Engine, src: &str) -> String {
    const SHORT: usize = 8;
    let mut c = src.chars();
    let Some(first) = c.next().filter(|f| f.is_lowercase() && src.split_whitespace().count() <= SHORT) else {
        return engine.translate_scored(src).0;
    };
    let capital: String = first.to_uppercase().chain(c).collect();
    let ((out, score), (out2, score2)) = both(|| engine.translate_scored(src), || engine.translate_scored(&capital));
    if score2 > score { out2 } else { out }
}

/// `a` and `b` at once, where a second core can take one.
fn both<T: Send>(a: impl FnOnce() -> T, b: impl FnOnce() -> T + Send) -> (T, T) {
    #[cfg(not(target_family = "wasm"))]
    if cores() > 1 && !FANNED.get() {
        return std::thread::scope(|s| {
            let other = s.spawn(b);
            let a = a();
            (a, other.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
        });
    }
    (a(), b())
}

/// `out` without the emoji `src` doesn't have: a model that sees the whole message invents them.
pub(crate) fn drop_new_emoji(src: &str, out: &str) -> String {
    let pict = |c: &char| matches!(*c as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF);
    let mut have: Vec<char> = src.chars().filter(pict).collect();
    if out.chars().filter(pict).all(|c| have.contains(&c)) {
        return out.to_string();
    }
    let mut kept = String::with_capacity(out.len());
    let mut chars = out.chars().peekable();
    while let Some(c) = chars.next() {
        if pict(&c) {
            if let Some(i) = have.iter().position(|h| *h == c) {
                have.swap_remove(i);
            } else {
                while chars.peek().is_some_and(|n| matches!(*n as u32, 0xFE0F | 0x200D | 0x1F3FB..=0x1F3FF)) {
                    chars.next();
                }
                continue;
            }
        }
        kept.push(c);
    }
    kept.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// `out` without emoji: prose reaches the models without any, so each one is invented.
fn without_emoji(out: &str) -> std::borrow::Cow<'_, str> {
    let pict = |c: char| matches!(c as u32, 0x1F000..=0x1FAFF | 0x2600..=0x27BF | 0xFE0F | 0x200D);
    if !out.chars().any(pict) {
        return out.into();
    }
    out.chars().filter(|&c| !pict(c)).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").into()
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
    fn stretched_words_are_said_once() {
        assert_eq!(squeeze("holaaaaaa q tal"), "hola q tal");
        assert_eq!(squeeze("siiiim claroooo"), "sim claro");
        assert_eq!(squeeze("Schifffahrt kkkkkk"), "Schifffahrt kkkkkk");
        assert_eq!(squeeze("ㅋㅋㅋㅋ 555555"), "ㅋㅋㅋㅋ 555555");
    }

    #[test]
    fn copies_and_stutters_are_no_translation() {
        assert!(failed_output("vlw mano tmj", "vlw mano tmj", "en"));
        assert!(failed_output("Tkt", "tkt", "en"));
        assert!(failed_output("eyvallah", "ey ey ey ey", "en"));
        assert!(failed_output("ừ", "", "en"));
        assert!(!failed_output("Ja ja ja!", "Yes yes yes!", "en"));
        assert!(!failed_output("haha ja ja ja", "haha ja ja ja ok", "en"));
        assert!(!failed_output("Tom kommt", "Tom is coming", "en"));
        assert!(!failed_output("🎉", "🎉", "en"), "nothing to translate");
    }

    #[test]
    fn emoji_the_source_lacks_are_dropped() {
        assert_eq!(drop_new_emoji("好的～明天见", "Alright~ See you tomorrow ❤️"), "Alright~ See you tomorrow");
        assert_eq!(drop_new_emoji("Danke 🎉", "Thanks 🎉"), "Thanks 🎉");
        assert_eq!(drop_new_emoji("Hallo\nWelt", "Hello\nWorld"), "Hello\nWorld");
    }

    #[test]
    fn invented_emoji_are_dropped() {
        assert_eq!(without_emoji("😊😊"), "");
        assert_eq!(without_emoji("See you tomorrow. 🙂 Bye"), "See you tomorrow. Bye");
        assert_eq!(without_emoji("Fine"), "Fine");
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

    /// A store with `pairs` installed, as sparse files of the pinned sizes.
    fn store_with(pairs: &[(&str, &str)]) -> Store {
        let root = std::env::temp_dir().join(format!("vt-plan-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&root);
        let store = Store::new(&root);
        for (f, t) in pairs {
            let d = catalog::direction(f, t, false).unwrap();
            std::fs::create_dir_all(store.dir(d)).unwrap();
            for file in d.files {
                std::fs::File::create(store.path(d, file)).unwrap().set_len(file.size).unwrap();
            }
            store.seal(d).unwrap();
        }
        store
    }

    #[test]
    fn firefox_alone_without_hy() {
        let store = store_with(&[("de", "en")]);
        assert!(matches!(plan(&store, "de", "en", false, false, false), Plan::Firefox(_)));
        assert!(matches!(plan(&store, "it", "en", false, false, false), Plan::Missing(m) if m.len() == 1));
        assert!(matches!(plan(&store, "sw", "en", false, false, false), Plan::Unsupported(l) if l == "sw"));
        let _ = std::fs::remove_dir_all(store.root());
    }

    #[cfg(feature = "hy")]
    #[test]
    fn one_engine_translates_and_the_other_only_stands_in() {
        let store = store_with(&[("de", "en"), ("it", "en")]);
        assert!(matches!(plan(&store, "de", "en", false, true, false), Plan::Firefox(_)), "Firefox chosen");
        assert!(matches!(plan(&store, "de", "en", false, true, true), Plan::Hy), "Hy chosen");
        assert!(matches!(plan(&store, "pl", "en", false, true, false), Plan::Hy), "Firefox's not downloaded: Hy stands in");
        assert!(matches!(plan(&store, "sw", "en", false, true, false), Plan::Hy), "Hy only");
        assert!(matches!(plan(&store, "bs", "en", false, true, true), Plan::Missing(_)), "Firefox only");
        assert!(matches!(plan(&store, "en", "xx", false, true, true), Plan::Unsupported(l) if l == "xx"));
        assert!(matches!(plan(&store, "de", "en", false, false, true), Plan::Firefox(_)), "Hy chosen but unable");
        let _ = std::fs::remove_dir_all(store.root());
    }

    #[cfg(feature = "hy")]
    #[test]
    fn with_no_memory_and_nothing_to_stand_in_it_says_so() {
        let store = store_with(&[]);
        let t = Translator::spawn(store.clone(), false);
        // A service with no model to run answers as one whose only model has no room.
        t.set_hy(Some(hy::service::Config { path: None, device: hy::Device::Gpu, best: None }));
        t.set_prefer_hy(true);
        let (tx, rx) = mpsc::channel();
        t.translate("Guten Morgen".into(), Default::default(), true, Some("de".into()), "en".into(), Box::new(move |o| tx.send(o).unwrap()));
        assert!(matches!(rx.recv().unwrap(), Outcome::NoRoom));
        t.stop_hy();
        let _ = std::fs::remove_dir_all(store.root());
    }

    #[test]
    fn a_translation_still_in_its_source_script_is_none() {
        assert!(untranslated("圓周率裡的大貓", "圓周周 裡裡", "en"));
        assert!(!untranslated("圓周率裡的大貓", "The big cat in pi", "en"));
        assert!(!untranslated("圓周率裡的大貓", "圆周率里的大猫", "zh-Hans"));
        assert!(!untranslated("Hello", "Hello", "de"), "Latin to Latin can't be told by script");
        assert!(untranslated("안녕하세요", "안녕하세요", "en"));
        assert!(!untranslated("猫", "ねこ", "ja"));
        assert!(untranslated("貓說，抱歉英語不好。", "貓說, 抱歉 English unfavorable.", "en"), "half copied through");
        assert!(!untranslated("我住在東京，很喜歡。", "I live in Tokyo and love it.", "en"));
        assert!(!untranslated("Я живу в Москве и работаю в Яндексе.", "I live in Moscow and work at Яндекс.", "en"), "a name kept");
    }

    #[test]
    fn short_lines_fall_back_to_their_script() {
        let labels: Vec<String> = ["zh", "ja", "ko", "ru", "uk"].iter().map(|s| s.to_string()).collect();
        let all = |_: &str| true;
        let lang = |d: Detected| match d {
            Detected::Lang(l, _) => l,
            other => panic!("{other:?}"),
        };
        assert_eq!(lang(by_script(&labels, "喵?", None, false, &all)), "zh-Hans");
        assert_eq!(lang(by_script(&labels, "喵?", None, true, &all)), "zh-Hant", "the writer's own variant");
        assert_eq!(lang(by_script(&labels, "猫だ", None, false, &all)), "ja");
        assert_eq!(lang(by_script(&labels, "ㅋㅋ", None, false, &all)), "ko");
        assert_eq!(lang(by_script(&labels, "猫", Some(&[0.1, 0.9, 0., 0., 0.]), false, &all)), "ja", "a Japanese writer's kanji");
        assert_eq!(by_script(&labels, "ага", None, false, &all), Detected::Unknown, "Cyrillic alone names no one language");
        assert_eq!(lang(by_script(&labels, "ага", Some(&[0., 0., 0., 0.2, 0.8]), false, &all)), "uk");
        assert_eq!(by_script(&labels, "🐱❤️", None, false, &all), Detected::Unknown);
        assert_eq!(by_script(&labels, "喵?", None, false, &|_| false), Detected::Unsupported("zh-Hans".into()));
    }

    #[test]
    fn chinese_script_picks_the_model() {
        assert_eq!(model_lang("zh", "这是我们的国家"), "zh-Hans");
        assert_eq!(model_lang("zh", "這是我們的國家"), "zh-Hant");
        assert_eq!(model_lang("zh", "圓周率裡的大貓"), "zh-Hant");
        assert_eq!(model_lang("zh", "圆周率里的大猫"), "zh-Hans");
        assert_eq!(model_lang("no", "hei"), "nb");
        assert_eq!(model_lang("de", "hallo"), "de");
    }
}

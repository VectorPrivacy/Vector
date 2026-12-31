//! Live captions for video: the clip's own sound read by Whisper a window at a time, a little
//! ahead of the playhead and never past it by more than half a minute, and (when asked) put
//! into the reader's language before a line is shown, never after.
//!
//! One worker per playing clip hears windows off the UI thread; the cues it makes live in a
//! per-account cache keyed by attachment, so a clip heard once is never heard twice.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::transcript::Section;

/// A window's length, and the first one after a start or seek: shorter, so the first line comes
/// sooner.
const CHUNK_MS: u64 = 20_000;
const FIRST_MS: u64 = 12_000;
/// Hearing goes on while less than this is covered ahead of the playhead (times the speed), and
/// never covers more than [`MAX_AHEAD_MS`].
const AHEAD_MS: u64 = 10_000;
const MAX_AHEAD_MS: u64 = 30_000;
/// A window opened at a seek starts this far before it, so the sentence under way is whole.
const BACKOFF_MS: u64 = 1_000;
/// A gap shorter than this is not worth a pass.
const MIN_WINDOW_MS: u64 = 1_500;
/// The widest cue, in columns (a wide character takes two): two lines of 42.
const CUE_COLUMNS: usize = 84;
const SHORTEST_CUE_MS: u64 = 1_000;
const LONGEST_CUE_MS: u64 = 7_000;
/// Sound quieter than this over a whole window (peak of 50 ms means) holds no speech.
const SILENCE_RMS: f32 = 0.002;
/// A paused clip's worker leaves once it has nothing left to do for this long.
const PAUSED_EXIT: Duration = Duration::from_secs(20);
const TRACKS_KEPT: usize = 12;

/// Whether this build can make captions: Whisper and a decoder for the clip's sound.
pub const fn available() -> bool {
    cfg!(all(feature = "video", speech, not(target_family = "wasm")))
}

// ── Preferences ─────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    Small,
    Medium,
    Large,
    Huge,
}

impl Size {
    pub const ALL: [Size; 4] = [Size::Small, Size::Medium, Size::Large, Size::Huge];

    pub fn scale(self) -> f32 {
        match self {
            Size::Small => 0.75,
            Size::Medium => 1.,
            Size::Large => 1.5,
            Size::Huge => 2.,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Size::Small => "small",
            Size::Medium => "medium",
            Size::Large => "large",
            Size::Huge => "huge",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Background {
    Clear,
    Shaded,
    Solid,
}

impl Background {
    pub const ALL: [Background; 3] = [Background::Clear, Background::Shaded, Background::Solid];

    /// The box's opacity behind the text.
    pub fn alpha(self) -> f32 {
        match self {
            Background::Clear => 0.,
            Background::Shaded => 0.62,
            Background::Solid => 0.92,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Background::Clear => "clear",
            Background::Shaded => "shaded",
            Background::Solid => "solid",
        }
    }
}

/// How this device wants captions: kept across clips and launches.
#[derive(Clone, PartialEq, Debug)]
pub struct Prefs {
    pub on: bool,
    pub size: Size,
    pub background: Background,
    /// Read into the reader's language (Settings › Translation) rather than shown as spoken.
    pub translate: bool,
    /// The language spoken when it isn't left to Whisper, as its code.
    pub spoken: Option<String>,
    /// Sound effects, such as `[Applause]`, written into the captions.
    pub sounds: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self { on: false, size: Size::Medium, background: Background::Shaded, translate: false, spoken: None, sounds: false }
    }
}

const KEY_ON: &str = "captions_on";
const KEY_SIZE: &str = "captions_size";
const KEY_BACKGROUND: &str = "captions_background";
const KEY_TRANSLATE: &str = "captions_translate";
const KEY_SPOKEN: &str = "captions_spoken";
const KEY_SOUNDS: &str = "captions_sounds";

static PREFS: Mutex<Option<Prefs>> = Mutex::new(None);
/// Counts changes, so a window drawing captions knows to look again.
static SEQ: AtomicU32 = AtomicU32::new(0);

fn load() -> Prefs {
    use crate::backend::device::get;
    let on = get(KEY_ON).as_deref() == Some("1");
    let size = Size::ALL.into_iter().find(|s| get(KEY_SIZE).as_deref() == Some(s.key())).unwrap_or(Size::Medium);
    let background = Background::ALL.into_iter().find(|b| get(KEY_BACKGROUND).as_deref() == Some(b.key())).unwrap_or(Background::Shaded);
    let translate = get(KEY_TRANSLATE).as_deref() == Some("1");
    let spoken = get(KEY_SPOKEN).filter(|l| SPOKEN.contains(&l.as_str()));
    let sounds = get(KEY_SOUNDS).as_deref() == Some("1");
    Prefs { on, size, background, translate, spoken, sounds }
}

pub fn prefs() -> Prefs {
    PREFS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(load).clone()
}

/// Changes since launch, for what caches by the preferences.
pub fn seq() -> u32 {
    SEQ.load(Relaxed)
}

pub fn set(change: impl FnOnce(&mut Prefs)) {
    let mut guard = PREFS.lock().unwrap_or_else(|e| e.into_inner());
    let p = guard.get_or_insert_with(load);
    let before = p.clone();
    change(p);
    if *p == before {
        return;
    }
    use crate::backend::device::set;
    set(KEY_ON, if p.on { "1" } else { "0" });
    set(KEY_SIZE, p.size.key());
    set(KEY_BACKGROUND, p.background.key());
    set(KEY_TRANSLATE, if p.translate { "1" } else { "0" });
    set(KEY_SOUNDS, if p.sounds { "1" } else { "0" });
    set(KEY_SPOKEN, p.spoken.clone().unwrap_or_default());
    SEQ.fetch_add(1, Relaxed);
}

/// The languages Whisper hears, as its codes.
pub const SPOKEN: [&str; 99] = [
    "en", "zh", "de", "es", "ru", "ko", "fr", "ja", "pt", "tr", "pl", "ca", "nl", "ar", "sv", "it", "id", "hi", "fi", "vi", "he", "uk", "el", "ms", "cs", "ro", "da", "hu", "ta", "no", "th", "ur", "hr", "bg", "lt", "la",
    "mi", "ml", "cy", "sk", "te", "fa", "lv", "bn", "sr", "az", "sl", "kn", "et", "mk", "br", "eu", "is", "hy", "ne", "mn", "bs", "kk", "sq", "sw", "gl", "mr", "pa", "si", "km", "sn", "yo", "so", "af", "oc", "ka", "be",
    "tg", "sd", "gu", "am", "yi", "lo", "uz", "fo", "ht", "ps", "tk", "nn", "mt", "sa", "lb", "my", "bo", "tl", "mg", "as", "tt", "haw", "ln", "ha", "ba", "jw", "su",
];

/// The speech model's download as the events report it, for the clips waiting on it.
static MODEL_PCT: AtomicU32 = AtomicU32::new(0);

pub fn model_progress(pct: u32) {
    MODEL_PCT.store(pct.min(100), Relaxed);
}

/// The speech models this device could not keep up with, remembered until the reader clears
/// them (Advanced Mode).
static SLOW: Mutex<Option<Vec<String>>> = Mutex::new(None);
const KEY_SLOW: &str = "captions_slow";

fn slow_models() -> Vec<String> {
    SLOW.lock()
        .unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(|| crate::backend::device::get(KEY_SLOW).map(|v| v.split(',').filter(|m| !m.is_empty()).map(String::from).collect()).unwrap_or_default())
        .clone()
}

fn store_slow(list: Vec<String>) {
    crate::backend::device::set(KEY_SLOW, list.join(","));
    *SLOW.lock().unwrap_or_else(|e| e.into_inner()) = Some(list);
    SEQ.fetch_add(1, Relaxed);
}

pub fn mark_slow(model: &str) {
    let mut list = slow_models();
    if !list.iter().any(|m| m == model) {
        list.push(model.to_string());
        store_slow(list);
    }
}

pub fn clear_slow() {
    store_slow(Vec::new());
}

/// The model captions are heard with: the chosen one, or a smaller one already on disk where the
/// device fell behind on it. None when every model it could use fell behind.
pub fn effective_model(chosen: &str) -> Option<String> {
    let slow = slow_models();
    if !slow.iter().any(|m| m == chosen) {
        return Some(chosen.to_string());
    }
    let all = crate::backend::transcribe::models();
    let at = all.iter().position(|m| m.name == chosen)?;
    all[..at].iter().rev().find(|m| m.downloaded && !slow.iter().any(|s| s == m.name)).map(|m| m.name.to_string())
}

pub fn model_percent() -> u32 {
    MODEL_PCT.load(Relaxed)
}

/// Tells every clip showing captions that the translation language changed.
pub fn touch() {
    SEQ.fetch_add(1, Relaxed);
}

// ── Cues ────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub start: u64,
    pub end: u64,
    /// As spoken (or Whisper's English where the language reads better through it).
    pub text: String,
    /// The reader's language, once the translation models have it.
    pub shown: Option<String>,
}

fn columns(s: &str) -> usize {
    s.chars().map(|c| if (c as u32) >= 0x2E80 { 2 } else { 1 }).sum()
}

/// The ms a byte of a section's text was said at.
fn said_at(s: &Section, byte: usize) -> u64 {
    let i = s.times.partition_point(|t| t.off as usize <= byte);
    match i {
        0 => s.times.first().map_or(s.at, |t| t.ms),
        i => s.times[i - 1].ms,
    }
}

/// Where a line of `text` may break: after a space or a mark of punctuation, and between wide
/// characters. Byte offsets and whether the break follows punctuation.
fn breaks(text: &str) -> Vec<(usize, bool)> {
    let is_punct = |c: char| matches!(c, ',' | ';' | ':' | '.' | '!' | '?' | '、' | '，' | '。' | '！' | '？' | '；' | '：' | '،' | '؛' | '؟');
    let wide = |c: char| (c as u32) >= 0x2E80;
    let mut out = Vec::new();
    let (mut prev, mut before): (Option<char>, Option<char>) = (None, None);
    for (i, c) in text.char_indices() {
        if let Some(p) = prev {
            if p.is_whitespace() {
                out.push((i, before.is_some_and(is_punct)));
            } else if wide(p) && wide(c) || is_punct(p) && !c.is_whitespace() {
                out.push((i, is_punct(p)));
            }
        }
        before = prev;
        prev = Some(c);
    }
    out
}

/// A sentence cut into cues of at most [`CUE_COLUMNS`], at the breaks nearest an even share.
fn cut(text: &str) -> Vec<(usize, usize)> {
    let total = columns(text);
    if total <= CUE_COLUMNS {
        return vec![(0, text.len())];
    }
    let n = total.div_ceil(CUE_COLUMNS);
    let target = total as f32 / n as f32;
    let cands = breaks(text);
    let mut out = Vec::new();
    let mut from = 0;
    for part in 1..n {
        let want = target * part as f32;
        let best = cands
            .iter()
            .filter(|(i, _)| *i > from)
            .map(|&(i, punct)| {
                let w = columns(&text[..i]) as f32;
                (i, (w - want).abs() - if punct { target * 0.2 } else { 0. }, columns(&text[from..i]))
            })
            .filter(|&(_, _, w)| w <= CUE_COLUMNS)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _, _)| i);
        let at = best.unwrap_or_else(|| {
            // No break in reach: cut where the columns run out, on a character.
            let mut w = 0;
            let mut at = text.len();
            for (i, c) in text[from..].char_indices() {
                w += if (c as u32) >= 0x2E80 { 2 } else { 1 };
                if w > CUE_COLUMNS {
                    at = from + i;
                    break;
                }
            }
            at
        });
        if at <= from || at >= text.len() {
            break;
        }
        out.push((from, at));
        from = at;
    }
    out.push((from, text.len()));
    out
}

/// A window's sentences as cues, `offset` ms into the clip. Each cue starts when its first word
/// was said and holds until the next, or a beat past its last word.
pub fn cues(sections: &[Section], offset: u64) -> Vec<Cue> {
    let mut out: Vec<Cue> = Vec::new();
    for (n, s) in sections.iter().enumerate() {
        let text = s.text.trim();
        if text.is_empty() {
            continue;
        }
        let lead = s.text.len() - s.text.trim_start().len();
        let parts = cut(text);
        let next_sentence = sections.get(n + 1).map(|x| x.at);
        for (k, &(a, b)) in parts.iter().enumerate() {
            let piece = text[a..b].trim();
            if piece.is_empty() {
                continue;
            }
            let start = if s.times.is_empty() {
                // No word times: the sentence's share of the way to the next.
                let span = next_sentence.unwrap_or(s.at + 4_000).saturating_sub(s.at);
                s.at + span * a as u64 / text.len().max(1) as u64
            } else {
                said_at(s, lead + a + (text[a..b].len() - text[a..b].trim_start().len()))
            };
            let last = k + 1 == parts.len();
            let spoken_to = if last {
                let tail = s.times.last().map_or(start, |t| t.ms.max(start));
                tail + 900
            } else {
                // Held until the next part begins.
                let (na, nb) = parts[k + 1];
                let _ = nb;
                if s.times.is_empty() {
                    let span = next_sentence.unwrap_or(s.at + 4_000).saturating_sub(s.at);
                    s.at + span * na as u64 / text.len().max(1) as u64
                } else {
                    said_at(s, lead + na + (text[na..].len() - text[na..].trim_start().len()))
                }
            };
            let wanted = (columns(piece) as u64 * 55).clamp(SHORTEST_CUE_MS, LONGEST_CUE_MS);
            let end = spoken_to.max(start + wanted).min(start + LONGEST_CUE_MS);
            out.push(Cue { start: offset + start, end: offset + end, text: piece.to_string(), shown: None });
        }
    }
    // Cues never overlap: one gives way where the next begins.
    for i in 1..out.len() {
        let next = out[i].start;
        if out[i - 1].end > next {
            out[i - 1].end = next.max(out[i - 1].start + 1);
        }
    }
    out
}

/// Where the sentence under way at the end of a full window starts, which the window gives up so
/// the next one hears it whole: the last cue, when it runs to the end of a window that began
/// `from` and it started well after that (else giving it up would hear nothing).
pub fn cut_point(cues: &[Cue], from: u64, window_end: u64, whole: bool) -> u64 {
    if whole {
        return window_end;
    }
    match cues.last() {
        Some(last) if last.end + 1_500 >= window_end && last.start >= from + MIN_WINDOW_MS => last.start,
        _ => window_end,
    }
}

/// Words as compared across a window join: lower case, no punctuation.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()).filter(|w| !w.is_empty()).collect()
}

/// Whether `next`, the first cue of a window, only says again the end of `prev`, the cue before the
/// join: a word the last window was cut in the middle of, heard again from the other side.
fn repeats_tail(prev: &Cue, next: &Cue, join: u64) -> bool {
    let (a, b) = (words(&prev.text), words(&next.text));
    next.start <= prev.end + 800 && next.start < join + 800 && !b.is_empty() && b.len() <= a.len() && a.ends_with(&b)
}

// ── Coverage ────────────────────────────────────────────────────────────────────────────

/// Sorted, merged ranges of the clip that have been heard.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Covered(Vec<(u64, u64)>);

impl Covered {
    pub fn add(&mut self, a: u64, b: u64) {
        if b <= a {
            return;
        }
        let mut merged = (a, b);
        let mut out = Vec::with_capacity(self.0.len() + 1);
        let mut placed = false;
        for &(x, y) in &self.0 {
            if y < merged.0 {
                out.push((x, y));
            } else if x > merged.1 {
                if !placed {
                    out.push(merged);
                    placed = true;
                }
                out.push((x, y));
            } else {
                merged = (merged.0.min(x), merged.1.max(y));
            }
        }
        if !placed {
            out.push(merged);
        }
        self.0 = out;
    }

    /// The first moment at or after `at` not heard.
    pub fn gap(&self, at: u64) -> u64 {
        let mut at = at;
        for &(a, b) in &self.0 {
            if a <= at && at < b {
                at = b;
            }
        }
        at
    }

    /// Where the next heard range after `at` begins.
    pub fn next_start(&self, at: u64) -> Option<u64> {
        self.0.iter().map(|r| r.0).find(|&a| a > at)
    }

    pub fn ends_at_or_before(&self, at: u64) -> u64 {
        self.0.iter().map(|r| r.1).filter(|&b| b <= at).max().unwrap_or(0)
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn total(&self) -> u64 {
        self.0.iter().map(|r| r.1 - r.0).sum()
    }
}

/// The next window to hear, or None while enough is in hand. `speed`: the playback rate, since a
/// fast clip eats its lead faster.
pub fn next_window(covered: &Covered, playhead: u64, speed: f32, duration: u64) -> Option<(u64, u64)> {
    let ahead = ((AHEAD_MS as f32 * speed.max(1.)) as u64).min(MAX_AHEAD_MS);
    let goal = (playhead + ahead).min(duration);
    let at = covered.gap(playhead);
    if at >= goal {
        return None;
    }
    let fresh = at == playhead;
    let start = if fresh { playhead.saturating_sub(BACKOFF_MS).max(covered.ends_at_or_before(playhead)) } else { at };
    let first = covered.ends_at_or_before(playhead) + MAX_AHEAD_MS < playhead || covered.ends_at_or_before(playhead) == 0;
    let len = if fresh && first { FIRST_MS } else { CHUNK_MS };
    let mut end = (start + len).min(duration);
    if let Some(next) = covered.next_start(start) {
        end = end.min(next);
    }
    (end > start).then_some((start, end))
}

// ── The track ───────────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Idle,
    /// Hearing a window.
    Working,
    /// The speech model is coming down.
    Model,
    /// The translation models are coming down.
    Fetching,
    /// The device hears slower than the clip plays.
    TooSlow,
    /// A message for the reader, until the next window works.
    Failed(String),
}

#[derive(Default)]
struct Inner {
    cues: Vec<Cue>,
    covered: Covered,
    /// The language heard, pinned once a window of speech has named it (or chosen by the reader).
    language: Option<String>,
    forced: bool,
    sounds: bool,
    /// What the latest window with words in it was taken for, before it is sure enough to pin.
    detected: Option<String>,
    /// The cues are Whisper's English, for a language it reads better through it.
    english: bool,
    /// The language `Cue::shown` is in.
    target: Option<String>,
    /// A translation that failed for this pair (from, to) is not tried again.
    failed_pair: Option<(String, String)>,
    phase: Option<Phase>,
}

/// One clip's cues, shared by the worker making them and the player showing them.
#[derive(Default)]
pub struct Track {
    inner: Mutex<Inner>,
    /// Bumped whenever what is shown could change.
    seq: AtomicU32,
}

impl Inner {
    fn clear(&mut self) {
        self.cues.clear();
        self.covered.clear();
        self.target = None;
        self.failed_pair = None;
    }
}

impl Track {
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn touch(&self) {
        self.seq.fetch_add(1, Relaxed);
    }

    pub fn seq(&self) -> u32 {
        self.seq.load(Relaxed)
    }

    pub fn phase(&self) -> Phase {
        self.lock().phase.clone().unwrap_or(Phase::Idle)
    }

    /// The language heard, once known.
    pub fn language(&self) -> Option<String> {
        self.lock().language.clone()
    }

    /// The line to show at `ms`: the translation when one is wanted (nothing until it is there),
    /// else what was said.
    pub fn at(&self, ms: u64, translating: bool) -> Option<String> {
        let g = self.lock();
        let i = g.cues.partition_point(|c| c.end <= ms);
        let cue = g.cues.get(i).filter(|c| c.start <= ms)?;
        if translating {
            cue.shown.clone()
        } else {
            Some(cue.text.clone())
        }
    }

    /// Whether `ms` is in ground already heard.
    pub fn covers(&self, ms: u64) -> bool {
        self.lock().covered.gap(ms) != ms
    }

    #[cfg(test)]
    pub fn heard(&self) -> u64 {
        self.lock().covered.total()
    }

    #[cfg(test)]
    pub fn cue_count(&self) -> usize {
        self.lock().cues.len()
    }

    fn set_phase(&self, p: Phase) {
        let mut g = self.lock();
        if g.phase.as_ref() != Some(&p) {
            g.phase = Some(p);
            drop(g);
            self.touch();
        }
    }

    /// Cues from a window heard over `from..to` replace any there.
    fn put(&self, from: u64, to: u64, new: Vec<Cue>) {
        let mut g = self.lock();
        g.cues.retain(|c| c.start >= to || c.end <= from);
        let at = g.cues.partition_point(|c| c.start < from);
        let tail = g.cues.split_off(at);
        let first = g.cues.len();
        let mut new = new;
        if let (Some(prev), Some(head)) = (g.cues.last_mut(), new.first())
            && repeats_tail(prev, head, from)
        {
            prev.end = prev.end.max(head.end);
            new.remove(0);
        }
        g.cues.extend(new);
        g.cues.extend(tail);
        // A cue never runs into the next one, whichever window made it.
        for i in first.saturating_sub(1)..g.cues.len().saturating_sub(1) {
            let next = g.cues[i + 1].start;
            if g.cues[i].end > next {
                g.cues[i].end = next.max(g.cues[i].start + 1);
            }
        }
        g.covered.add(from, to);
        drop(g);
        self.touch();
    }

    /// Forgets what was heard, for a change in how it is heard.
    #[allow(dead_code)]
    fn reset(&self) {
        self.lock().clear();
        self.touch();
    }
}

// ── The worker ──────────────────────────────────────────────────────────────────────────

/// What a window of sound turned into.
pub struct Heard {
    pub sections: Vec<Section>,
    pub language: String,
    pub confidence: f32,
}

/// The clip's sound, 16 kHz mono, from any moment.
pub trait Sound: Send {
    fn read(&mut self, from: u64, to: u64) -> Vec<f32>;
}

/// Hearing and translating, as the app does them; a test gives its own.
pub trait Ear: Send {
    /// Whisper's own English instead of the language spoken, for the languages it reads better.
    fn hear(&mut self, pcm: Vec<f32>, language: Option<&str>, english: bool, cancel: &Arc<AtomicBool>) -> Result<Heard, String>;
    /// Whether non-speech sounds are kept from now on.
    fn sounds(&mut self, _on: bool) {}
    /// The speech model hearing now, for the verdict on its speed; empty where none is left.
    fn model(&self) -> String {
        String::new()
    }
    /// Whether the speech model still has to come down before a window can be heard.
    fn needs_model(&self) -> bool {
        false
    }
    /// Whether this language into `to` goes through Whisper's English.
    fn via_english(&self, language: &str, to: &str) -> bool;
    /// `lines` from `from` into `to`, a line each; None where one cannot be made.
    fn translate(&mut self, lines: &[String], from: &str, to: &str, track: &Track) -> Vec<Option<String>>;
}

/// What the player tells the worker, a tick at a time.
pub struct Shared {
    playhead: AtomicU64,
    speed_milli: AtomicU32,
    playing: AtomicBool,
    stop: AtomicBool,
    cancel: Arc<AtomicBool>,
    /// The range being heard, so a seek into it isn't thrown away.
    window: Mutex<Option<(u64, u64)>>,
    /// What the player wants: the target language and the language spoken, as asked.
    ask: Mutex<Ask>,
    wake: (Mutex<bool>, Condvar),
}

#[derive(Clone, Default, PartialEq)]
pub struct Ask {
    pub target: Option<String>,
    pub spoken: Option<String>,
    pub sounds: bool,
}

impl Shared {
    fn new() -> Self {
        Self {
            playhead: AtomicU64::new(0),
            speed_milli: AtomicU32::new(1000),
            playing: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            cancel: Arc::new(AtomicBool::new(false)),
            window: Mutex::new(None),
            ask: Mutex::new(Ask::default()),
            wake: (Mutex::new(false), Condvar::new()),
        }
    }

    fn nudge(&self) {
        *self.wake.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
        self.wake.1.notify_all();
    }

    fn sleep(&self, d: Duration) {
        let mut flag = self.wake.0.lock().unwrap_or_else(|e| e.into_inner());
        if !*flag {
            flag = self.wake.1.wait_timeout(flag, d).unwrap_or_else(|e| e.into_inner()).0;
        }
        *flag = false;
    }
}

pub struct Worker {
    shared: Arc<Shared>,
    done: Arc<AtomicBool>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.shared.stop.store(true, Relaxed);
        self.shared.cancel.store(true, Relaxed);
        self.shared.nudge();
    }
}

impl Worker {
    pub fn start(track: Arc<Track>, duration: u64, sound: impl FnOnce() -> Result<Box<dyn Sound>, String> + Send + 'static, ear: impl Ear + 'static) -> Self {
        let shared = Arc::new(Shared::new());
        let done = Arc::new(AtomicBool::new(false));
        let w = Worker { shared: shared.clone(), done: done.clone() };
        // spawn-detached: reads one clip's sound and answers only through its track.
        crate::thread::Builder::new()
            .name("captions".into())
            .spawn(move || {
                let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match sound() {
                    Ok(sound) => run(&track, &shared, duration, sound, ear),
                    Err(e) => track.set_phase(Phase::Failed(e)),
                }));
                if ran.is_err() {
                    track.set_phase(Phase::Failed(String::new()));
                }
                done.store(true, Relaxed);
            })
            .ok();
        w
    }

    /// The player's view of the clip, each tick: where it is, how fast, and whether it plays.
    pub fn feed(&self, playhead: u64, speed: f32, playing: bool, ask: Ask) {
        let s = &self.shared;
        let before = s.playhead.swap(playhead, Relaxed);
        s.speed_milli.store((speed * 1000.) as u32, Relaxed);
        let was = s.playing.swap(playing, Relaxed);
        let jumped = playhead.abs_diff(before) > 1_500;
        if jumped {
            let inside = s.window.lock().unwrap_or_else(|e| e.into_inner()).is_some_and(|(a, b)| playhead >= a && playhead <= b);
            if !inside {
                s.cancel.store(true, Relaxed);
            }
        }
        let mut cur = s.ask.lock().unwrap_or_else(|e| e.into_inner());
        let changed = *cur != ask;
        if changed {
            *cur = ask;
        }
        drop(cur);
        if jumped || changed || was != playing {
            s.nudge();
        }
    }

    pub fn finished(&self) -> bool {
        self.done.load(Relaxed)
    }
}

fn run(track: &Track, shared: &Shared, duration: u64, mut sound: Box<dyn Sound>, mut ear: impl Ear) {
    let mut idle_since: Option<Instant> = None;
    let mut errors = 0u32;
    let (mut windows, mut slow_run) = (0u32, 0u32);
    let started = Instant::now();
    let mut first = true;
    loop {
        if shared.stop.load(Relaxed) {
            break;
        }
        let ask = shared.ask.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let playhead = shared.playhead.load(Relaxed);
        let speed = shared.speed_milli.load(Relaxed) as f32 / 1000.;
        let playing = shared.playing.load(Relaxed);
        shared.cancel.store(false, Relaxed);

        // The language the reader chose is the language heard; Auto hands it back to Whisper.
        {
            let mut g = track.lock();
            match &ask.spoken {
                Some(sp) if !g.forced || g.language.as_deref() != Some(sp) => {
                    g.clear();
                    g.language = Some(sp.clone());
                    g.forced = true;
                }
                None if g.forced => {
                    g.clear();
                    g.language = None;
                    g.forced = false;
                }
                _ => {}
            }
        }
        // Tags for sounds are only in what was heard with them asked for.
        {
            let mut g = track.lock();
            if g.sounds != ask.sounds {
                g.clear();
                g.sounds = ask.sounds;
            }
        }
        ear.sounds(ask.sounds);
        // How the clip is heard decides what a heard range is worth.
        let language = track.lock().language.clone();
        let english = ask.target.as_deref().zip(language.as_deref()).is_some_and(|(to, from)| ear.via_english(from, to));
        {
            let mut g = track.lock();
            if g.english != english {
                g.clear();
                g.english = english;
            }
        }
        // The translation follows the language the reader asks for.
        {
            let mut g = track.lock();
            if g.target != ask.target {
                g.target = ask.target.clone();
                g.failed_pair = None;
                for c in &mut g.cues {
                    c.shown = None;
                }
                drop(g);
                track.touch();
            }
        }

        if let Some(to) = ask.target.as_deref()
            && translate_pending(track, &mut ear, to, playhead)
        {
            idle_since = None;
            continue;
        }

        let window = {
            let g = track.lock();
            next_window(&g.covered, playhead, speed, duration)
        };
        let Some((from, to)) = window else {
            let since = *idle_since.get_or_insert_with(Instant::now);
            track.set_phase(Phase::Idle);
            if !playing && since.elapsed() >= PAUSED_EXIT {
                break;
            }
            shared.sleep(Duration::from_millis(400));
            continue;
        };
        idle_since = None;
        if to - from < MIN_WINDOW_MS {
            track.put(from, to, Vec::new());
            continue;
        }
        *shared.window.lock().unwrap_or_else(|e| e.into_inner()) = Some((from, to));
        let outcome = hear_window(track, shared, &mut *sound, &mut ear, from, to, duration, language.as_deref(), english);
        *shared.window.lock().unwrap_or_else(|e| e.into_inner()) = None;
        match outcome {
            Ok(took) => {
                errors = 0;
                if first && track.lock().cues.iter().any(|c| c.end > playhead) {
                    first = false;
                    log::info!("[captions] first line {} ms after the worker started", started.elapsed().as_millis());
                }
                if took > 0 && shared.playing.load(Relaxed) {
                    let audio = (to - from) as f32;
                    let behind = took as f32 * speed.max(1.) > audio * 0.85;
                    // A first window also carries the model's load: only a hopeless one counts.
                    let counts = windows > 0 || took as f32 * speed.max(1.) > audio * 2.;
                    if counts {
                        slow_run = if behind { slow_run + 1 } else { 0 };
                    }
                    windows += 1;
                    if slow_run >= 2 {
                        let model = ear.model();
                        if !model.is_empty() {
                            mark_slow(&model);
                        }
                        // A smaller model already on disk takes over; with none left, captions stop.
                        if ear.model().is_empty() {
                            track.set_phase(Phase::TooSlow);
                            break;
                        }
                        (windows, slow_run) = (0, 0);
                    }
                }
            }
            Err(_) if shared.cancel.load(Relaxed) || shared.stop.load(Relaxed) => {}
            Err(e) => {
                errors += 1;
                track.set_phase(Phase::Failed(e));
                if errors >= 3 {
                    shared.sleep(Duration::from_secs(8));
                    errors = 0;
                } else {
                    shared.sleep(Duration::from_secs(1));
                }
            }
        }
    }
}

/// `[Applause]` however Whisper wrote it: brackets, capitals only on the first letter.
pub fn sound_tag(text: &str) -> String {
    let inner = text.trim().trim_matches(|c| "[]()*♪♫. ".contains(c));
    let inner = if inner.chars().any(char::is_lowercase) { inner.to_string() } else { inner.to_lowercase() };
    let mut chars = inner.chars();
    let head: String = chars.next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    format!("[{head}{}]", chars.as_str())
}

/// Whether a section is a sound tag rather than speech.
fn is_tag(text: &str) -> bool {
    text.starts_with('[') && text.ends_with(']')
}

/// Hears `from..to`, and puts what was said in the track.
#[allow(clippy::too_many_arguments)]
fn hear_window(track: &Track, shared: &Shared, sound: &mut dyn Sound, ear: &mut impl Ear, from: u64, to: u64, duration: u64, language: Option<&str>, english: bool) -> Result<u64, String> {
    let t0 = Instant::now();
    let pcm = sound.read(from, to);
    let read = t0.elapsed();
    if shared.cancel.load(Relaxed) {
        return Err("seek".into()); // i18n-exempt: never shown
    }
    if silent(&pcm) {
        track.put(from, to, Vec::new());
        return Ok(0);
    }
    track.set_phase(if ear.needs_model() { Phase::Model } else { Phase::Working });
    let t1 = Instant::now();
    let heard = ear.hear(pcm, language, english, &shared.cancel)?;
    let took = (t1.elapsed().as_millis() as u64).max(1);
    log::info!("[captions] {from}-{to} ms: read {} ms, heard in {} ms ({} sentences)", read.as_millis(), t1.elapsed().as_millis(), heard.sections.len());
    if shared.cancel.load(Relaxed) {
        return Err("seek".into()); // i18n-exempt: never shown
    }
    // A window with speech in it names the language; one of music or noise doesn't.
    let words: usize = heard.sections.iter().filter(|s| !is_tag(&s.text)).map(|s| s.text.split_whitespace().count()).sum();
    if language.is_none() && !heard.language.is_empty() && words >= 2 {
        let mut g = track.lock();
        g.detected = Some(heard.language.clone());
        if words >= 4 && heard.confidence >= 0.5 && !g.forced {
            g.language = Some(heard.language.clone());
        }
    }
    let new = cues(&heard.sections, from);
    let cut = cut_point(&new, from, to, to >= duration);
    let new: Vec<Cue> = new.into_iter().filter(|c| c.start < cut).collect();
    track.put(from, cut.max(from + 1), new);
    Ok(took)
}

/// Whether a window holds no speech at all: its loudest 50 ms stay under the floor.
pub fn silent(pcm: &[f32]) -> bool {
    pcm.chunks(800).all(|c| (c.iter().map(|s| s * s).sum::<f32>() / c.len().max(1) as f32).sqrt() < SILENCE_RMS)
}

/// Translates the cues nearest the playhead still lacking it; true when it did some.
fn translate_pending(track: &Track, ear: &mut impl Ear, to: &str, playhead: u64) -> bool {
    let (idx, lines, from, failed) = {
        let g = track.lock();
        let Some(lang) = g.language.clone().or_else(|| g.detected.clone()) else { return false };
        let from = if g.english { "en".to_string() } else { vector_translate::model_lang(&lang, "") };
        let failed = g.failed_pair.as_ref() == Some(&(from.clone(), to.to_string()));
        let mut idx: Vec<usize> = (0..g.cues.len()).filter(|&i| g.cues[i].shown.is_none() && g.cues[i].end + 2_000 >= playhead).collect();
        idx.truncate(16);
        let lines = idx.iter().map(|&i| g.cues[i].text.clone()).collect::<Vec<_>>();
        (idx, lines, from, failed)
    };
    if idx.is_empty() {
        return false;
    }
    let out = if from == to || failed { lines.iter().map(|l| Some(l.clone())).collect() } else { ear.translate(&lines, &from, to, track) };
    let mut g = track.lock();
    if g.target.as_deref() != Some(to) {
        return true;
    }
    let broke = out.iter().all(Option::is_none);
    if broke && !failed {
        g.failed_pair = Some((from, to.to_string()));
    }
    for (k, &i) in idx.iter().enumerate() {
        // Where a line can't be put into the language asked for, what was said stands in.
        let text = out.get(k).cloned().flatten().unwrap_or_else(|| lines[k].clone());
        if let Some(c) = g.cues.get_mut(i)
            && c.text == lines[k]
        {
            c.shown = Some(text);
        }
    }
    drop(g);
    track.touch();
    true
}

// ── The cache ───────────────────────────────────────────────────────────────────────────

struct Tracks;
type Registry = Mutex<Vec<(String, Arc<Track>)>>;

fn registry() -> Arc<Registry> {
    vector_core::db::current_session().scoped::<Tracks, Registry>()
}

/// The cues of attachment `att`, kept for the clips used last.
pub fn track(att: &str) -> Arc<Track> {
    let reg = registry();
    let mut g = reg.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = g.iter().position(|(a, _)| a == att) {
        let entry = g.remove(i);
        let t = entry.1.clone();
        g.push(entry);
        return t;
    }
    let t = Arc::new(Track::default());
    g.push((att.to_string(), t.clone()));
    let over = g.len().saturating_sub(TRACKS_KEPT);
    g.drain(..over);
    t
}

/// What each clip's track holds, for the dev console.
#[cfg(feature = "devctl")]
pub fn dev_state() -> serde_json::Value {
    let reg = registry();
    let g = reg.lock().unwrap_or_else(|e| e.into_inner());
    serde_json::json!(g
        .iter()
        .map(|(att, t)| {
            let i = t.lock();
            serde_json::json!({
                "att": att, "cues": i.cues.len(), "heard_ms": i.covered.total(), "language": i.language, "english": i.english,
                "target": i.target, "phase": format!("{:?}", i.phase.clone().unwrap_or(Phase::Idle)),
                "first": i.cues.iter().take(6).map(|c| format!("{}-{} {} | {}", c.start, c.end, c.text, c.shown.clone().unwrap_or_default())).collect::<Vec<_>>(),
            })
        })
        .collect::<Vec<_>>())
}

// ── The app's ears ──────────────────────────────────────────────────────────────────────

/// Whisper and the translation models.
#[cfg(not(target_family = "wasm"))]
#[derive(Default)]
pub struct Models {
    sounds: bool,
}

#[cfg(not(target_family = "wasm"))]
impl Ear for Models {
    fn hear(&mut self, pcm: Vec<f32>, language: Option<&str>, english: bool, cancel: &Arc<AtomicBool>) -> Result<Heard, String> {
        use crate::backend::transcribe;
        let model = self.model();
        if model.is_empty() {
            return Err("no model".into()); // i18n-exempt: never shown
        }
        if !transcribe::downloaded(&model) {
            MODEL_PCT.store(0, Relaxed);
        }
        let r = tauri::async_runtime::block_on(transcribe::window(model, pcm, language.map(String::from), english, self.sounds, cancel.clone()))?;
        let language = r.language.clone();
        let mut sections = transcribe::sentences_in(&r, if english { "en" } else { &language });
        if self.sounds {
            for s in &mut sections {
                if transcribe::is_sound_tag(&s.text) {
                    s.text = sound_tag(&s.text);
                    s.times.clear();
                }
            }
        }
        Ok(Heard { sections, language, confidence: r.confidence })
    }

    fn sounds(&mut self, on: bool) {
        self.sounds = on;
    }

    fn model(&self) -> String {
        effective_model(&crate::backend::transcribe::choice().0).unwrap_or_default()
    }

    fn needs_model(&self) -> bool {
        !crate::backend::transcribe::downloaded(&self.model())
    }

    fn via_english(&self, language: &str, to: &str) -> bool {
        crate::backend::transcribe::whisper_first(&self.model(), language, to)
    }

    fn translate(&mut self, lines: &[String], from: &str, to: &str, track: &Track) -> Vec<Option<String>> {
        use crate::backend::translate;
        use vector_translate::Outcome;
        let one = |text: String, from: &str| -> Outcome {
            tauri::async_runtime::block_on(translate::translate(text, Default::default(), true, Some(from.to_string()), to.to_string())).unwrap_or(Outcome::Failed(String::new()))
        };
        let mut first = one(lines.join("\n"), from);
        // The models the pair needs come down once, as the reader asked for translation.
        if let Outcome::Missing { need, .. } = &first {
            track.set_phase(Phase::Fetching);
            let progress = Arc::new(AtomicU32::new(0));
            if tauri::async_runtime::block_on(translate::download(need.clone(), progress)).is_ok() {
                first = one(lines.join("\n"), from);
            }
        }
        match first {
            Outcome::Done { text, .. } => {
                let parts: Vec<&str> = text.split('\n').collect();
                if parts.len() == lines.len() {
                    return parts.into_iter().map(|p| Some(p.trim().to_string()).filter(|p| !p.is_empty())).collect();
                }
                // The lines came back joined or split differently: a line at a time.
                lines
                    .iter()
                    .map(|l| match one(l.clone(), from) {
                        Outcome::Done { text, .. } => Some(text),
                        _ => None,
                    })
                    .collect()
            }
            Outcome::Same(_) => lines.iter().map(|l| Some(l.clone())).collect(),
            _ => vec![None; lines.len()],
        }
    }
}

// ── What the player shows ───────────────────────────────────────────────────────────────

/// The caption's text size for a clip drawn `h` high, which scales with its picture the way a
/// player's does.
pub fn text_size(h: f32, size: Size) -> f32 {
    let scale = size.scale();
    (h * 0.04 * scale).clamp(10. + 3. * scale, 64.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcript::Timed;

    fn sentence(text: &str, at: u64, step: u64) -> Section {
        // One timed piece per word, `step` ms apart.
        let mut times = Vec::new();
        let mut off = 0;
        for (i, w) in text.split(' ').enumerate() {
            times.push(Timed { off: off as u32, len: w.len() as u32, ms: at + i as u64 * step });
            off += w.len() + 1;
        }
        Section { text: text.to_string(), at, times }
    }

    #[test]
    fn a_short_sentence_is_one_cue_timed_by_its_words() {
        let s = sentence("Hello there my friend", 500, 300);
        let c = cues(&[s], 10_000);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].start, 10_500);
        assert!(c[0].end >= c[0].start + SHORTEST_CUE_MS && c[0].end <= c[0].start + LONGEST_CUE_MS);
    }

    #[test]
    fn a_long_sentence_is_cut_evenly_at_breaks() {
        let words: Vec<String> = (0..40).map(|i| format!("word{i:02}")).collect();
        let text = words.join(" ");
        let c = cues(&[sentence(&text, 0, 250)], 0);
        assert!(c.len() >= 3, "{c:?}");
        for cue in &c {
            assert!(columns(&cue.text) <= CUE_COLUMNS, "{cue:?}");
        }
        assert!(c.windows(2).all(|w| w[0].end <= w[1].start && w[0].start < w[1].start), "{c:?}");
        let rejoined: Vec<&str> = c.iter().map(|c| c.text.as_str()).collect();
        assert_eq!(rejoined.join(" "), text);
    }

    #[test]
    fn a_clause_break_beats_a_plain_space_near_the_middle() {
        let a = "the quick brown fox jumps over the lazy dog and then keeps on running"; // 69
        let b = "far past the river, into the hills beyond where nobody follows"; // 62
        let text = format!("{a}, {b}");
        let parts = cut(&text);
        assert_eq!(parts.len(), 2);
        assert!(text[..parts[0].1].ends_with(", "), "{:?}", &text[..parts[0].1]);
    }

    #[test]
    fn wide_text_cuts_by_columns_not_bytes() {
        let text = "这是一个很长的句子需要被分成几个部分来显示因为它超过了每行可以容纳的最大字符数所以必须在合适的位置断开否则会显得太长不便阅读而且观众来不及看完整个句子";
        let c = cues(&[Section { text: text.into(), at: 0, times: Vec::new() }], 0);
        assert!(c.len() >= 2);
        assert!(c.iter().all(|c| columns(&c.text) <= CUE_COLUMNS));
        assert_eq!(c.iter().map(|c| c.text.as_str()).collect::<String>(), text);
    }

    #[test]
    fn untimed_sentences_share_the_way_to_the_next() {
        let a = Section { text: "First.".into(), at: 0, times: Vec::new() };
        let b = Section { text: "Second.".into(), at: 3_000, times: Vec::new() };
        let c = cues(&[a, b], 0);
        assert_eq!((c[0].start, c[1].start), (0, 3_000));
        assert!(c[0].end <= 3_000);
    }

    #[test]
    fn coverage_merges_and_finds_gaps() {
        let mut c = Covered::default();
        c.add(0, 10_000);
        c.add(20_000, 30_000);
        c.add(10_000, 12_000);
        assert_eq!(c.gap(5_000), 12_000);
        assert_eq!(c.gap(15_000), 15_000);
        assert_eq!(c.next_start(12_000), Some(20_000));
        c.add(12_000, 20_000);
        assert_eq!(c.gap(0), 30_000);
        assert_eq!(c.total(), 30_000);
    }

    #[test]
    fn hearing_stays_between_ten_and_thirty_seconds_ahead() {
        let mut c = Covered::default();
        // Nothing heard: the first window opens at the start.
        assert_eq!(next_window(&c, 0, 1., 600_000), Some((0, FIRST_MS)));
        c.add(0, FIRST_MS);
        // 12 s in hand at 0 is enough.
        assert_eq!(next_window(&c, 0, 1., 600_000), None);
        // Played to 3 s: 9 s ahead is under 10, so the next window continues at 12 s.
        assert_eq!(next_window(&c, 3_000, 1., 600_000), Some((FIRST_MS, FIRST_MS + CHUNK_MS)));
        c.add(FIRST_MS, FIRST_MS + CHUNK_MS);
        // 32 s heard: never more than 30 s past the playhead, so nothing more until it moves.
        assert_eq!(next_window(&c, 3_000, 1., 600_000), None);
        assert_eq!(next_window(&c, 23_000, 1., 600_000), Some((32_000, 52_000)));
    }

    #[test]
    fn a_fast_clip_wants_more_in_hand() {
        let mut c = Covered::default();
        c.add(0, 15_000);
        assert_eq!(next_window(&c, 0, 1., 600_000), None);
        assert!(next_window(&c, 0, 2., 600_000).is_some());
    }

    #[test]
    fn a_seek_opens_a_window_just_before_it_and_never_into_heard_ground() {
        let mut c = Covered::default();
        c.add(0, 32_000);
        assert_eq!(next_window(&c, 100_000, 1., 600_000), Some((99_000, 111_000)));
        c.add(99_000, 111_000);
        // Back behind the heard range's start: the window stops where heard ground begins.
        let w = next_window(&c, 90_000, 1., 600_000).unwrap();
        assert_eq!(w.0, 89_000);
        assert!(w.1 <= 99_000, "{w:?}");
    }

    #[test]
    fn the_end_of_the_clip_ends_the_work() {
        let mut c = Covered::default();
        c.add(0, 95_000);
        assert_eq!(next_window(&c, 90_000, 1., 100_000), Some((95_000, 100_000)));
        c.add(95_000, 100_000);
        assert_eq!(next_window(&c, 90_000, 1., 100_000), None);
    }

    #[test]
    fn a_window_gives_up_the_sentence_cut_off_at_its_end() {
        let mk = |s, e| Cue { start: s, end: e, text: "x".into(), shown: None };
        let cs = [mk(0, 3_000), mk(8_000, 20_000)];
        assert_eq!(cut_point(&cs, 0, 20_000, false), 8_000);
        assert_eq!(cut_point(&cs, 0, 20_000, true), 20_000);
        assert_eq!(cut_point(&[mk(0, 20_000)], 0, 20_000, false), 20_000);
        assert_eq!(cut_point(&[mk(0, 3_000), mk(5_000, 8_000)], 0, 20_000, false), 20_000);
    }

    #[test]
    fn a_lone_sentence_at_the_end_of_a_window_is_heard_whole_by_the_next() {
        let mk = |s, e| Cue { start: s, end: e, text: "Well, it's about fucking time.".into(), shown: None };
        assert_eq!(cut_point(&[mk(9_000, 11_800)], 0, 12_000, false), 9_000);
        // Right at the start of the window there is nothing earlier to hear it from.
        assert_eq!(cut_point(&[mk(500, 11_800)], 0, 12_000, false), 12_000);
    }

    #[test]
    fn a_word_cut_by_the_join_is_not_captioned_twice() {
        let cue = |s, e, t: &str| Cue { start: s, end: e, text: t.into(), shown: None };
        let t = Track::default();
        t.put(0, 12_000, vec![cue(9_000, 11_800, "Well, it's about fucking time.")]);
        t.put(12_000, 24_000, vec![cue(12_000, 13_000, "Time!"), cue(15_000, 17_000, "Not bad.")]);
        assert_eq!(t.cue_count(), 2);
        assert_eq!(t.at(12_500, false).as_deref(), Some("Well, it's about fucking time."));
        assert_eq!(t.at(15_500, false).as_deref(), Some("Not bad."));
        // A real repeat after a pause, or a different word, is kept.
        let t = Track::default();
        t.put(0, 12_000, vec![cue(9_000, 10_000, "No.")]);
        t.put(12_000, 24_000, vec![cue(13_500, 14_500, "No."), cue(15_000, 16_000, "Never.")]);
        assert_eq!(t.cue_count(), 3);
    }

    #[test]
    fn a_track_shows_the_cue_under_the_playhead() {
        let t = Track::default();
        t.put(0, 10_000, vec![Cue { start: 1_000, end: 3_000, text: "a".into(), shown: None }, Cue { start: 4_000, end: 6_000, text: "b".into(), shown: Some("B".into()) }]);
        assert_eq!(t.at(500, false), None);
        assert_eq!(t.at(1_000, false).as_deref(), Some("a"));
        assert_eq!(t.at(3_000, false), None);
        assert_eq!(t.at(5_000, false).as_deref(), Some("b"));
        // Translating shows only what is translated.
        assert_eq!(t.at(1_500, true), None);
        assert_eq!(t.at(5_000, true).as_deref(), Some("B"));
    }

    #[test]
    fn a_new_window_replaces_the_cues_it_covers() {
        let t = Track::default();
        let cue = |s, e, x: &str| Cue { start: s, end: e, text: x.into(), shown: None };
        t.put(0, 10_000, vec![cue(1_000, 2_000, "old"), cue(8_000, 9_000, "keep")]);
        t.put(0, 5_000, vec![cue(1_000, 2_500, "new")]);
        assert_eq!(t.at(1_500, false).as_deref(), Some("new"));
        assert_eq!(t.at(8_500, false).as_deref(), Some("keep"));
        assert_eq!(t.cue_count(), 2);
    }

    #[test]
    fn silence_is_not_heard() {
        assert!(silent(&vec![0.0005; 16_000]));
        let mut loud = vec![0.0; 16_000];
        for s in loud.iter_mut().skip(8_000).take(800) {
            *s = 0.2;
        }
        assert!(!silent(&loud));
    }

    // A scripted ear and a clip of fixed length, to drive the worker through play, a seek and
    // a pause without a model.
    struct Tape;
    impl Sound for Tape {
        fn read(&mut self, from: u64, to: u64) -> Vec<f32> {
            // 16 samples a ms would be 16 kHz; a tone keeps it from being silence.
            (0..(to - from) * 16).map(|i| ((i + from * 16) as f32 * 0.05).sin() * 0.2).collect()
        }
    }

    struct Script {
        windows: Arc<Mutex<Vec<usize>>>,
        english: bool,
    }

    impl Ear for Script {
        fn hear(&mut self, pcm: Vec<f32>, _: Option<&str>, _: bool, _: &Arc<AtomicBool>) -> Result<Heard, String> {
            self.windows.lock().unwrap().push(pcm.len() / 16);
            // A sentence every four seconds of the window.
            let secs = pcm.len() / 16_000;
            let sections = (0..secs / 4).map(|i| sentence(&format!("This is line number {i} of the window"), i as u64 * 4_000, 300)).collect();
            Ok(Heard { sections, language: "en".into(), confidence: 0.9 })
        }
        fn via_english(&self, _: &str, _: &str) -> bool {
            self.english
        }
        fn translate(&mut self, lines: &[String], _: &str, _: &str, _: &Track) -> Vec<Option<String>> {
            lines.iter().map(|l| Some(format!("«{l}»"))).collect()
        }
    }

    fn until(what: &str, mut f: impl FnMut() -> bool) {
        let t = Instant::now();
        while !f() {
            assert!(t.elapsed() < Duration::from_secs(10), "timed out: {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn the_worker_hears_ahead_of_the_playhead_and_follows_a_seek() {
        let track = Arc::new(Track::default());
        let windows = Arc::new(Mutex::new(Vec::new()));
        let w = Worker::start(track.clone(), 600_000, || Ok(Box::new(Tape)), Script { windows: windows.clone(), english: false });
        w.feed(0, 1., true, Ask::default());
        until("the first line", || track.at(500, false).is_some() || track.at(1_000, false).is_some());
        until("the lead", || track.heard() >= AHEAD_MS);
        std::thread::sleep(Duration::from_millis(300));
        let n = windows.lock().unwrap().len();
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(windows.lock().unwrap().len(), n, "nothing more is heard once the lead is in hand");
        w.feed(5_000, 1., true, Ask::default());
        until("the lead after the move", || track.covers(5_000 + AHEAD_MS - 1_000));
        std::thread::sleep(Duration::from_millis(300));
        assert!(track.heard() <= 5_000 + MAX_AHEAD_MS + CHUNK_MS, "heard {} ms with the playhead at 5 s", track.heard());
        // A seek far away: what is there gets heard, and the heard ground before is kept.
        w.feed(300_000, 1., true, Ask::default());
        until("the seek", || track.at(301_000, false).is_some() || track.at(302_000, false).is_some() || track.at(300_500, false).is_some());
        let n = windows.lock().unwrap().len();
        w.feed(0, 1., true, Ask::default());
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(windows.lock().unwrap().len(), n, "back at 0 everything is in hand already");
    }

    #[test]
    fn a_translation_shows_only_when_it_is_whole() {
        let track = Arc::new(Track::default());
        let w = Worker::start(track.clone(), 600_000, || Ok(Box::new(Tape)), Script { windows: Arc::default(), english: false });
        let ask = Ask { target: Some("de".into()), ..Ask::default() };
        w.feed(0, 1., true, ask);
        until("a translated line", || (0..40).any(|s| track.at(s * 500, true).is_some()));
        for s in 0..40 {
            if let Some(t) = track.at(s * 500, true) {
                assert!(t.starts_with('«'), "{t}");
                assert_eq!(track.at(s * 500, false).map(|x| format!("«{x}»")), Some(t));
            }
        }
    }

    #[cfg(speech)]
    #[test]
    fn sound_tags_read_alike_however_whisper_wrote_them() {
        use crate::backend::transcribe::is_sound_tag;
        for (raw, want) in [("[APPLAUSE]", "[Applause]"), ("(banging)", "[Banging]"), ("*dog barks*", "[Dog barks]"), ("(Applause).", "[Applause]"), ("[Dogs barking]", "[Dogs barking]")] {
            assert!(is_sound_tag(raw), "{raw}");
            assert_eq!(sound_tag(raw), want);
        }
        for speech in ["Hello (there) friend", "I said [this] and that", "Fine."] {
            assert!(!is_sound_tag(speech), "{speech}");
        }
    }

    #[test]
    fn a_device_slower_than_the_clip_gives_captions_up() {
        struct Slow;
        impl Ear for Slow {
            fn model(&self) -> String {
                if slow_models().iter().any(|m| m == "tiny") { String::new() } else { "tiny".into() }
            }
            fn hear(&mut self, pcm: Vec<f32>, _: Option<&str>, _: bool, _: &Arc<AtomicBool>) -> Result<Heard, String> {
                // Takes longer than the audio it was given lasts, scaled down so the test is quick.
                std::thread::sleep(Duration::from_millis(pcm.len() as u64 / 16 / 20));
                Ok(Heard { sections: vec![sentence("Some words are said here", 0, 300)], language: "en".into(), confidence: 0.9 })
            }
            fn via_english(&self, _: &str, _: &str) -> bool {
                false
            }
            fn translate(&mut self, lines: &[String], _: &str, _: &str, _: &Track) -> Vec<Option<String>> {
                lines.iter().map(|_| None).collect()
            }
        }
        // 12 s windows heard in 600 ms are fast; to be "slow" the clip must outrun them, so play it
        // at 40x.
        let track = Arc::new(Track::default());
        let w = Worker::start(track.clone(), 6_000_000, || Ok(Box::new(Tape)), Slow);
        let mut at = 0;
        let t = Instant::now();
        while track.phase() != Phase::TooSlow && t.elapsed() < Duration::from_secs(10) {
            at += 1_000;
            w.feed(at, 40., true, Ask::default());
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(track.phase(), Phase::TooSlow);
        clear_slow();
    }
}

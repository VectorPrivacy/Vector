//! Message search: one field where free words and `key:value` filters mix (`from:`, `mentions:`,
//! `has:`, `in:`, `before:`, `after:`, `during:`), suggestions for the filter being typed, and
//! results that open the message in its chat. The scan is `vector_core::search`'s.

use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use chrono::{Datelike, Local, NaiveDate, TimeZone};
use gpui::prelude::*;
use crate::kit::Tipped as _;
use gpui::{AnyElement, App, Entity, FontWeight, HighlightStyle, SharedString, StyledText, Window, div, px, svg};
use vector_core::search::{Corpus, Filter, Found, Has, Query, Record};

use crate::composer::TextInput;
use crate::inline::{Atom, Kind, Look};
use crate::markdown::Block;
use crate::data::Store;
use crate::t;
use crate::theme::*;

/// Results listed at once; the count still covers every match.
pub const LIMIT: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    From,
    Mentions,
    Has,
    In,
    Before,
    After,
    During,
}

pub const KEYS: [Key; 7] = [Key::From, Key::Mentions, Key::Has, Key::In, Key::Before, Key::After, Key::During];

impl Key {
    /// The syntax word, the same in every language.
    pub fn word(self) -> &'static str {
        // i18n-exempt: search syntax
        match self {
            Key::From => "from",
            Key::Mentions => "mentions",
            Key::Has => "has",
            Key::In => "in",
            Key::Before => "before",
            Key::After => "after",
            Key::During => "during",
        }
    }

    /// Whether a second filter of this kind narrows further: a message can hold an image and
    /// a video, or mention two people, but it has one author, one chat and one date.
    pub fn stacks(self) -> bool {
        matches!(self, Key::Has | Key::Mentions)
    }

    fn parse(word: &str) -> Option<Key> {
        KEYS.into_iter().find(|k| k.word().eq_ignore_ascii_case(word))
    }

    fn label(self) -> SharedString {
        match self {
            Key::From => t::search_opt_from(),
            Key::Mentions => t::search_opt_mentions(),
            Key::Has => t::search_opt_has(),
            Key::In => t::search_opt_in(),
            Key::Before => t::search_opt_before(),
            Key::After => t::search_opt_after(),
            Key::During => t::search_opt_during(),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Key::From | Key::Mentions => "icons/user-circle.svg",
            Key::Has => "icons/attachment.svg",
            Key::In => "icons/channel-hash.svg",
            Key::Before | Key::After | Key::During => "icons/clock.svg",
        }
    }
}

/// `has:` values: the syntax word and what it asks for.
const HAS: [(&str, Has); 12] = [
    ("link", Has::LINK),       // i18n-exempt: search syntax
    ("image", Has::IMAGE),     // i18n-exempt: search syntax
    ("video", Has::VIDEO),     // i18n-exempt: search syntax
    ("audio", Has::AUDIO),     // i18n-exempt: search syntax
    ("file", Has::FILE),       // i18n-exempt: search syntax
    ("sound", Has::AUDIO),     // i18n-exempt: search syntax
    ("img", Has::IMAGE),       // i18n-exempt: search syntax
    ("photo", Has::IMAGE),     // i18n-exempt: search syntax
    ("picture", Has::IMAGE),   // i18n-exempt: search syntax
    ("vid", Has::VIDEO),       // i18n-exempt: search syntax
    ("url", Has::LINK),        // i18n-exempt: search syntax
    ("attachment", Has::FILE), // i18n-exempt: search syntax
];

fn has_icon(h: Has) -> &'static str {
    if h == Has::LINK {
        "icons/globe.svg"
    } else if h == Has::IMAGE {
        "icons/image.svg"
    } else if h == Has::VIDEO {
        "icons/video.svg"
    } else if h == Has::AUDIO {
        "icons/volume-max.svg"
    } else {
        "icons/file.svg"
    }
}

fn has_label(h: Has) -> SharedString {
    if h == Has::LINK {
        t::search_has_link()
    } else if h == Has::IMAGE {
        t::search_has_image()
    } else if h == Has::VIDEO {
        t::search_has_video()
    } else if h == Has::AUDIO {
        t::search_has_audio()
    } else {
        t::search_has_file()
    }
}

/// A filter as typed: where it sits in the field, and what it reads as.
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub key: Key,
    pub value: String,
    pub range: Range<usize>,
}

/// The field split into filters and the words left over.
#[derive(Debug, Default, PartialEq)]
pub struct Parsed {
    pub tokens: Vec<Token>,
    pub words: String,
}

/// Splits `text` on whitespace (a `"quoted value"` stays whole) into filters and free words.
pub fn parse(text: &str) -> Parsed {
    let mut out = Parsed::default();
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        let mut quoted = false;
        while i < b.len() && (quoted || !b[i].is_ascii_whitespace()) {
            if b[i] == b'"' {
                quoted = !quoted;
            }
            i += 1;
        }
        let word = &text[start..i];
        let filter = word.split_once(':').and_then(|(k, v)| Some((Key::parse(k)?, v)));
        match filter {
            Some((key, v)) => out.tokens.push(Token { key, value: v.trim_matches('"').to_string(), range: start..i }),
            None => {
                if !out.words.is_empty() {
                    out.words.push(' ');
                }
                out.words.push_str(word);
            }
        }
    }
    out
}

/// A person, chat or Community a filter value may name.
#[derive(Clone, Debug)]
pub struct Named {
    pub id: String,
    /// `#general` for a channel, a person's or a Community's name otherwise.
    pub name: String,
    /// The Community a channel is in.
    pub sub: Option<String>,
    /// That Community's id, for its picture; for a Community entry, its own.
    pub group: Option<String>,
    /// A whole Community: every channel in it.
    pub whole: bool,
    folded: String,
}

impl Named {
    fn new(id: String, name: String, sub: Option<String>, group: Option<String>, whole: bool) -> Self {
        let folded = match &sub {
            Some(s) => vector_core::search::fold(&format!("{name} {s}")),
            None => vector_core::search::fold(&name),
        };
        Self { id, name, sub, group, whole, folded }
    }
}

/// The people and chats filters resolve against, read from the store as search opens, each
/// list most relevant first.
#[derive(Clone, Default)]
pub struct Directory {
    pub me: String,
    pub people: Vec<Named>,
    pub chats: Vec<Named>,
    /// What the store says of each person before any message is read: DMs and recent posts.
    base: std::collections::HashMap<String, f32>,
    /// The chats the people order was last ranked for, and whether messages were read for it.
    ranked: Option<(Vec<String>, bool)>,
    /// `base` with every message's evidence added, once the messages are read.
    wide: Option<std::collections::HashMap<String, f32>>,
}

fn channel_name(ch: &crate::data::Channel) -> String {
    // i18n-exempt: channel sigil
    if ch.is_voice() { ch.name.clone() } else { format!("#{}", ch.name) }
}

/// `chats` as a restriction: none of them left still restricts.
pub fn within(chats: Vec<String>) -> Vec<String> {
    if chats.is_empty() { vec![NOBODY.into()] } else { chats }
}

/// How much a moment counts towards relevance: 1 now, halving every fortnight, never quite
/// nothing.
fn recency(at: u64, now: u64) -> f32 {
    if at == 0 {
        return 0.;
    }
    let days = now.saturating_sub(at) as f32 / 86_400_000.;
    0.5f32.powf(days / 14.).max(0.03)
}

impl Directory {
    /// Everyone and every chat, most relevant first: the open chat's Community's channels, then
    /// chats by their last activity.
    pub fn read(store: &Store, open: Option<&str>) -> Self {
        let now = store.now_ms();
        let mut base: std::collections::HashMap<String, f32> = std::collections::HashMap::new();
        let mut chats = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut dms = 0usize;
        // The chat list's order: newest activity first.
        for chat in &store.chats {
            let last = crate::data::last_activity(chat);
            for m in chat.messages.iter().rev().take(20) {
                if let Some(n) = m.npub.as_ref().filter(|n| !m.mine && **n != store.my_npub) {
                    *base.entry(n.clone()).or_default() += 0.5 * recency(m.at, now);
                }
            }
            if chat.chat_type == vector_core::ChatType::DirectMessage {
                if store.listed(chat) || chat.id == store.my_npub {
                    if chat.id != store.my_npub {
                        // The chat list's own order counts too: whom you just spoke with leads.
                        let place = 2. / (1. + dms as f32);
                        dms += 1;
                        *base.entry(chat.id.clone()).or_default() += 3. * recency(last, now) + place;
                    }
                    chats.push(Named::new(chat.id.clone(), store.name(&chat.id), None, None, false));
                }
            } else if let Some(com) = store.community_of(&chat.id)
                && let Some(ch) = com.channel(&chat.id).filter(|c| c.visible())
            {
                seen.insert(ch.channel_id.clone());
                chats.push(Named::new(ch.channel_id.clone(), channel_name(ch), Some(com.name.clone()), Some(com.community_id.clone()), false));
            }
        }
        for com in &store.communities {
            for ch in com.channels.iter().filter(|c| c.visible() && !seen.contains(&c.channel_id)) {
                chats.push(Named::new(ch.channel_id.clone(), channel_name(ch), Some(com.name.clone()), Some(com.community_id.clone()), false));
            }
        }
        for com in &store.communities {
            chats.push(Named::new(com.community_id.clone(), com.name.clone(), None, Some(com.community_id.clone()), true));
        }
        if let Some(here) = open.and_then(|id| store.community_of(id)).map(|c| c.community_id.clone()) {
            // Stable: within each half, activity order holds.
            chats.sort_by_key(|n| n.group.as_deref() != Some(here.as_str()) || n.whole);
        }
        let people: Vec<Named> =
            store.profiles.keys().filter(|n| **n != store.my_npub).map(|n| Named::new(n.clone(), store.name(n), None, None, false)).collect();
        let mut dir = Self { me: store.my_npub.clone(), people, chats, base, ranked: None, wide: None };
        dir.rank(None, &[], now);
        dir
    }

    /// A Community's members and channels, named as the Community names them.
    pub fn community(store: &Store, com: &crate::data::Community, members: impl Iterator<Item = String>) -> Self {
        let mut people: Vec<Named> = members
            .filter(|n| *n != store.my_npub)
            .map(|n| {
                let name = store.name_in(&n, Some(&com.community_id));
                Named::new(n, name, None, None, false)
            })
            .collect();
        people.sort_by(|a, b| a.id.cmp(&b.id));
        people.dedup_by(|a, b| a.id == b.id);
        let chats = com
            .channels
            .iter()
            .filter(|c| c.visible())
            .map(|ch| Named::new(ch.channel_id.clone(), channel_name(ch), None, None, false))
            .collect();
        let mut dir = Self { me: store.my_npub.clone(), people, chats, ..Default::default() };
        dir.rank(None, &[], store.now_ms());
        dir
    }

    /// Orders people by how likely they are the one meant: whom this account talks to and
    /// mentions, who wrote lately, and above all who wrote in `scope` (the chats searched).
    /// Ranks again only when the scope or the messages read change.
    pub fn rank(&mut self, corpus: Option<&Corpus>, scope: &[String], now: u64) {
        let key = (scope.to_vec(), corpus.is_some());
        if self.ranked.as_ref() == Some(&key) {
            return;
        }
        let weight = |n: u32| 0.5 + 0.5 * ((1. + n as f32).ln() / 100f32.ln()).min(1.);
        let mut score = match (corpus, &self.wide) {
            (Some(_), Some(wide)) => wide.clone(),
            (Some(c), None) => {
                let mut wide = self.base.clone();
                for a in c.activity(&[]) {
                    *wide.entry(a.npub).or_default() += 1.5 * recency(a.wrote, now) * weight(a.messages) + 2. * recency(a.mentioned, now);
                }
                self.wide = Some(wide.clone());
                wide
            }
            (None, _) => self.base.clone(),
        };
        if let Some(c) = corpus
            && !scope.is_empty()
        {
            for a in c.activity(scope).into_iter().filter(|a| a.messages > 0) {
                *score.entry(a.npub).or_default() += 1. + 4. * recency(a.wrote, now) * weight(a.messages);
            }
        }
        let of = |n: &Named| score.get(&n.id).copied().unwrap_or(0.);
        self.people.sort_by(|a, b| of(b).total_cmp(&of(a)).then_with(|| a.folded.cmp(&b.folded)));
        self.ranked = Some(key);
    }

    /// A Community entry's channels, else the chat itself. Never empty: a filter reads an
    /// empty list as every chat.
    fn expand(&self, id: &str) -> Vec<String> {
        match self.chats.iter().find(|n| n.id == id && n.whole) {
            Some(com) => within(self.chats.iter().filter(|n| !n.whole && n.group == com.group).map(|n| n.id.clone()).collect()),
            None => vec![id.to_string()],
        }
    }

    /// How well `n` answers `v` (folded): 0 is its exact name, 1 its name's start, 2 the start
    /// of a word of it for every word typed, 3 anywhere in it.
    fn tier(n: &Named, v: &str, raw: &str) -> Option<u8> {
        let bare = n.folded.trim_start_matches(['#', '@']);
        let name = vector_core::search::fold(n.name.trim_start_matches(['#', '@']));
        // Channels dress their names (`☕︱general`): the words are what's meant.
        let core = name.trim_matches(|c: char| !c.is_alphanumeric());
        if name == v || core == v || n.id == raw {
            return Some(0);
        }
        if bare.starts_with(v) || core.starts_with(v) {
            return Some(1);
        }
        let words: Vec<&str> = bare.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
        if v.split_whitespace().all(|t| words.iter().any(|w| w.starts_with(t))) {
            return Some(2);
        }
        n.folded.contains(v).then_some(3)
    }

    /// Everything `value` could name, best first; ties keep the list's own order.
    fn ranked_matches<'a>(list: &'a [Named], value: &str) -> Vec<(u8, &'a Named)> {
        let v = vector_core::search::fold(value.trim_start_matches(['@', '#']));
        if v.trim().is_empty() {
            return Vec::new();
        }
        let mut out: Vec<(u8, &Named)> = list.iter().filter_map(|n| Self::tier(n, &v, value).map(|t| (t, n))).collect();
        out.sort_by_key(|(t, _)| *t);
        out
    }

    /// What a typed filter names: only its best matches.
    fn matches<'a>(list: &'a [Named], value: &str) -> Vec<&'a Named> {
        let all = Self::ranked_matches(list, value);
        let best = all.first().map(|(t, _)| *t);
        all.into_iter().take_while(|(t, _)| Some(*t) == best).map(|(_, n)| n).collect()
    }

    fn is_me(value: &str) -> bool {
        let v = vector_core::search::fold(value);
        // i18n-exempt: search syntax
        v == "me" || v == vector_core::search::fold(&t::search_me())
    }

    pub fn chat(&self, id: &str) -> Option<&Named> {
        self.chats.iter().find(|n| n.id == id)
    }
}

/// A filter picked from a list rather than typed: it names exactly what was picked, so two
/// channels called `#general` never blur together.
#[derive(Clone, Debug, PartialEq)]
pub enum Pin {
    From(String),
    Mentions(String),
    /// A chat, a channel or a whole Community.
    In(String),
    Has(Has),
    /// Whole days, both ends included.
    Days(NaiveDate, NaiveDate),
}

impl Pin {
    pub fn key(&self) -> Key {
        match self {
            Pin::From(_) => Key::From,
            Pin::Mentions(_) => Key::Mentions,
            Pin::In(_) => Key::In,
            Pin::Has(_) => Key::Has,
            Pin::Days(..) => Key::During,
        }
    }
}

/// Local ms from the start of `a` to the end of `b`.
pub fn days_ms(a: NaiveDate, b: NaiveDate) -> Option<(u64, u64)> {
    let start = Local.from_local_datetime(&a.and_hms_opt(0, 0, 0)?).earliest()?.timestamp_millis();
    let end = Local.from_local_datetime(&b.and_hms_milli_opt(23, 59, 59, 999)?).latest()?.timestamp_millis();
    Some((start.max(0) as u64, end.max(0) as u64))
}

/// Day bounds in local ms for `2026-11-18`, `2026-11`, `2026`, `today` or `yesterday`, or a
/// span of them, `2026-11-02..2026-11-08`: the first's start to the last's end.
pub fn day_span(value: &str, now_ms: u64) -> Option<(u64, u64)> {
    let (a, b) = day_range(value, now_ms)?;
    days_ms(a, b)
}

/// The days `value` names, as [`day_span`] reads it.
pub fn day_range(value: &str, now_ms: u64) -> Option<(NaiveDate, NaiveDate)> {
    if let Some((a, b)) = value.split_once("..") {
        let (start, _) = day_range(a, now_ms)?;
        let (_, end) = day_range(b, now_ms)?;
        return (start <= end).then_some((start, end));
    }
    let v = value.trim().to_ascii_lowercase();
    let today = Local.timestamp_millis_opt(now_ms as i64).single()?.date_naive();
    Some(match v.as_str() {
        // i18n-exempt: search syntax
        "today" => (today, today),
        // i18n-exempt: search syntax
        "yesterday" => (today.pred_opt()?, today.pred_opt()?),
        _ => {
            let parts: Vec<&str> = v.split(['-', '/', '.']).collect();
            let num = |i: usize| parts.get(i).and_then(|p| p.parse::<u32>().ok());
            let year = num(0).filter(|y| (1970..=9999).contains(y))? as i32;
            match parts.len() {
                1 => (NaiveDate::from_ymd_opt(year, 1, 1)?, NaiveDate::from_ymd_opt(year, 12, 31)?),
                2 => {
                    let m = num(1)?;
                    let first = NaiveDate::from_ymd_opt(year, m, 1)?;
                    let next = if m == 12 { NaiveDate::from_ymd_opt(year + 1, 1, 1)? } else { NaiveDate::from_ymd_opt(year, m + 1, 1)? };
                    (first, next.pred_opt()?)
                }
                3 => {
                    let d = NaiveDate::from_ymd_opt(year, num(1)?, num(2)?)?;
                    (d, d)
                }
                _ => return None,
            }
        }
    })
}

/// Matches nothing: a filter whose value names no one.
const NOBODY: &str = "\u{0}";

fn narrow(f: &mut Filter, start: u64, end: u64) {
    f.after = Some(f.after.map_or(start, |a| a.max(start)));
    f.before = Some(f.before.map_or(end, |b| b.min(end)));
}

/// What the empty field says, naming the one place the search is limited to.
pub fn placeholder(pins: &[Pin], dir: &Directory, docked: bool) -> SharedString {
    let mut places = pins.iter().filter_map(|p| match p {
        Pin::In(id) => Some(id),
        _ => None,
    });
    match (places.next(), places.next()) {
        (Some(id), None) => dir.chat(id).map_or_else(t::search_placeholder, |n| t::search_placeholder_in(n.name.clone())),
        (None, _) if docked => t::search_placeholder_everything(),
        _ => t::search_placeholder(),
    }
}

/// The filter the typed tokens and the picked pins ask for together. An empty value (still
/// being typed) asks for nothing.
pub fn filter_of(tokens: &[Token], pins: &[Pin], dir: &Directory, now_ms: u64, oldest: bool) -> Filter {
    let mut f = Filter { oldest, ..Default::default() };
    for pin in pins {
        match pin {
            Pin::From(n) if *n == dir.me => f.from_me = true,
            Pin::From(n) => f.from.push(n.clone()),
            Pin::Mentions(n) => f.mentions.push(n.clone()),
            Pin::In(id) => f.chats.extend(dir.expand(id)),
            Pin::Has(h) => f.has |= *h,
            Pin::Days(a, b) => match days_ms(*a, *b) {
                Some((s, e)) => narrow(&mut f, s, e),
                None => f.chats.push(NOBODY.into()),
            },
        }
    }
    for tok in tokens.iter().filter(|t| !t.value.is_empty()) {
        match tok.key {
            Key::From | Key::Mentions => {
                let mut ids: Vec<String> = Directory::matches(&dir.people, &tok.value).into_iter().map(|n| n.id.clone()).collect();
                let me = Directory::is_me(&tok.value);
                if tok.key == Key::From && me {
                    f.from_me = true;
                } else if me {
                    ids.push(dir.me.clone());
                }
                if ids.is_empty() && !me {
                    ids.push(NOBODY.into());
                }
                if tok.key == Key::From {
                    f.from.extend(ids);
                } else {
                    f.mentions.extend(ids);
                }
            }
            Key::Has => {
                let v = tok.value.to_ascii_lowercase();
                match HAS.iter().find(|(w, _)| *w == v || (v.len() >= 2 && w.starts_with(&v))) {
                    Some((_, h)) => f.has |= *h,
                    None => f.chats.push(NOBODY.into()),
                }
            }
            Key::In => {
                let found = Directory::matches(&dir.chats, &tok.value);
                if found.is_empty() {
                    f.chats.push(NOBODY.into());
                }
                for n in found {
                    f.chats.extend(dir.expand(&n.id));
                }
            }
            Key::Before | Key::After | Key::During => match day_span(&tok.value, now_ms) {
                Some((start, end)) => match tok.key {
                    Key::Before => f.before = Some(f.before.map_or(start - 1, |b| b.min(start - 1))),
                    Key::After => f.after = Some(f.after.map_or(end + 1, |a| a.max(end + 1))),
                    _ => narrow(&mut f, start, end),
                },
                None => f.chats.push(NOBODY.into()),
            },
        }
    }
    f
}

/// `text` with `key:` started at its end: a filter left without a value gives way, and a kind
/// that can't stack drops the one already typed.
pub fn start_key(text: &str, key: Key) -> String {
    let mut out = String::with_capacity(text.len() + 12);
    let mut keep = |piece: &str| {
        let piece = piece.trim();
        if !piece.is_empty() {
            out.push_str(piece);
            out.push(' ');
        }
    };
    let mut at = 0;
    for tok in parse(text).tokens.iter().filter(|t| t.value.is_empty() || t.key == key && !key.stacks()) {
        keep(&text[at..tok.range.start]);
        at = tok.range.end;
    }
    keep(&text[at..]);
    out.push_str(key.word());
    out.push(':');
    out
}

/// What the suggestion list offers for the word at the caret.
#[derive(Clone, Debug, PartialEq)]
pub enum Suggest {
    Key(Key),
    /// The calendar.
    Dates,
    Value {
        key: Key,
        /// What completing it types, where it can't be picked as a [`Pin`].
        value: String,
        label: SharedString,
        hint: Option<SharedString>,
        npub: Option<String>,
        /// A Community whose picture leads the row.
        group: Option<String>,
        pin: Option<Pin>,
    },
}

/// The word under the caret, when the caret ends it.
fn word_at(text: &str, caret: usize) -> (Range<usize>, &str) {
    let caret = caret.min(text.len());
    let head = &text[..caret];
    let mut quotes = 0;
    let mut start = 0;
    for (i, ch) in head.char_indices() {
        if ch == '"' {
            quotes += 1;
        } else if ch.is_whitespace() && quotes % 2 == 0 {
            start = i + ch.len_utf8();
        }
    }
    (start..caret, &text[start..caret])
}

/// The filter key being typed at the caret, if any.
pub fn typing_key(text: &str, caret: usize) -> Option<Key> {
    let (_, word) = word_at(text, caret);
    word.split_once(':').and_then(|(k, _)| Key::parse(k))
}

/// People a suggestion list shows at most; chats are all listed, as names repeat across
/// Communities.
const SHOWN: usize = 50;

/// Chats and people offered before anything is typed.
const RECENT_PICKS: usize = 4;

fn in_value(n: &Named) -> Suggest {
    Suggest::Value {
        key: Key::In,
        value: n.name.clone(),
        label: n.name.clone().into(),
        hint: if n.whole { Some(t::search_all_channels()) } else { n.sub.clone().map(Into::into) },
        npub: (n.group.is_none() && n.id.starts_with("npub1")).then(|| n.id.clone()),
        group: n.group.clone(),
        pin: Some(Pin::In(n.id.clone())),
    }
}

pub fn suggestions(text: &str, caret: usize, dir: &Directory, now_ms: u64) -> (Range<usize>, Vec<Suggest>) {
    let (range, word) = word_at(text, caret);
    if text.trim().is_empty() {
        // Where you've just been and who you've just heard from: one tap narrows to them.
        let chats = dir.chats.iter().filter(|n| !n.whole).take(RECENT_PICKS).map(|n| in_value(n));
        let people = dir.people.iter().take(RECENT_PICKS).map(|n| Suggest::Value {
            key: Key::From,
            value: n.name.clone(),
            label: n.name.clone().into(),
            hint: None,
            npub: Some(n.id.clone()),
            group: None,
            pin: Some(Pin::From(n.id.clone())),
        });
        return (range, chats.chain(people).collect());
    }
    let Some((k, partial)) = word.split_once(':') else {
        // `in:general soap`: a word after a chat narrows it to the Communities it names.
        if !word.is_empty() && range.start > 0 {
            let (before, prev) = word_at(text, range.start - 1);
            if let Some((k, chat)) = prev.split_once(':')
                && Key::parse(k) == Some(Key::In)
                && !chat.is_empty()
                && !chat.starts_with('"')
            {
                let narrowed: Vec<Suggest> =
                    Directory::ranked_matches(&dir.chats, &format!("{chat} {word}")).into_iter().map(|(_, n)| in_value(n)).collect();
                if !narrowed.is_empty() {
                    return (before.start..range.end, narrowed);
                }
            }
        }
        // A filter word half typed, such as `fr`.
        let keys: Vec<Suggest> = if word.len() >= 2 {
            KEYS.into_iter().filter(|k| k.word().starts_with(&word.to_ascii_lowercase())).map(Suggest::Key).collect()
        } else {
            Vec::new()
        };
        return (range, keys);
    };
    let Some(key) = Key::parse(k) else { return (range, Vec::new()) };
    let partial = partial.trim_start_matches('"').trim_end_matches('"');
    let list = match key {
        Key::From | Key::Mentions => {
            let mut out = Vec::new();
            let me = t::search_me();
            let pin = |n: &str| Some(if key == Key::From { Pin::From(n.to_string()) } else { Pin::Mentions(n.to_string()) });
            if partial.is_empty() || vector_core::search::fold(&me).starts_with(&vector_core::search::fold(partial)) {
                // i18n-exempt: search syntax
                out.push(Suggest::Value { key, value: "me".into(), label: me, hint: None, npub: Some(dir.me.clone()), group: None, pin: pin(&dir.me) });
            }
            let people: Vec<&Named> = if partial.is_empty() {
                dir.people.iter().collect()
            } else {
                Directory::ranked_matches(&dir.people, partial).into_iter().map(|(_, n)| n).collect()
            };
            out.extend(people.into_iter().take(SHOWN).map(|n| Suggest::Value {
                key,
                value: n.name.clone(),
                label: n.name.clone().into(),
                hint: None,
                npub: Some(n.id.clone()),
                group: None,
                pin: pin(&n.id),
            }));
            out
        }
        Key::In => {
            let chats: Vec<&Named> = if partial.is_empty() {
                dir.chats.iter().collect()
            } else {
                Directory::ranked_matches(&dir.chats, partial).into_iter().map(|(_, n)| n).collect()
            };
            chats.into_iter().map(in_value).collect()
        }
        Key::Has => HAS[..5]
            .iter()
            .filter(|(w, _)| w.starts_with(&partial.to_ascii_lowercase()))
            .map(|(w, h)| Suggest::Value { key, value: w.to_string(), label: has_label(*h), hint: None, npub: None, group: None, pin: Some(Pin::Has(*h)) })
            .collect(),
        Key::Before | Key::After | Key::During => {
            let during = key == Key::During;
            let day = |value: String, label: SharedString| {
                let pin = during.then(|| day_range(&value, now_ms).map(|(a, b)| Pin::Days(a, b))).flatten();
                Suggest::Value { key, value, label, hint: None, npub: None, group: None, pin }
            };
            let mut out = vec![
                // i18n-exempt: search syntax
                day("today".into(), t::search_today()),
                // i18n-exempt: search syntax
                day("yesterday".into(), t::search_yesterday()),
            ];
            out.retain(|s| matches!(s, Suggest::Value { value, .. } if value.starts_with(&partial.to_ascii_lowercase())));
            if let Some(d) = Local.timestamp_millis_opt(now_ms as i64).single() {
                let iso = format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day());
                if iso.starts_with(partial) && !partial.is_empty() {
                    out.push(day(iso.clone(), iso.into()));
                }
            }
            if day_span(partial, now_ms).is_some() && !out.iter().any(|s| matches!(s, Suggest::Value { value, .. } if value == partial)) {
                out.insert(0, day(partial.to_string(), partial.to_string().into()));
            }
            out.push(Suggest::Dates);
            out
        }
    };
    (range, list)
}

/// What picking a suggestion writes in place of the word at the caret, where it is typed
/// rather than pinned.
pub fn completion(s: &Suggest) -> String {
    match s {
        Suggest::Key(k) => format!("{}:", k.word()),
        Suggest::Dates => String::new(),
        Suggest::Value { key, value, .. } if value.contains(' ') => format!("{}:\"{}\" ", key.word(), value),
        Suggest::Value { key, value, .. } => format!("{}:{} ", key.word(), value),
    }
}

/// The corpus for the fixtures: the messages the store holds.
pub fn fixture_corpus(store: &Store) -> Corpus {
    let mut records: Vec<Record> = Vec::new();
    for chat in &store.chats {
        for m in &chat.messages {
            records.push(Record {
                chat: chat.id.clone(),
                id: m.id.clone(),
                author: if m.mine { Some(store.my_npub.clone()) } else { m.npub.clone().or_else(|| Some(chat.id.clone())) },
                mine: m.mine,
                at: m.at,
                text: m.content.clone(),
                files: m.attachments.iter().map(|a| (a.extension.clone(), a.name.clone())).collect(),
                emoji: m.emoji_tags.clone(),
                spans: m.text_spans.clone(),
            });
        }
    }
    records.sort_by_key(|r| std::cmp::Reverse(r.at));
    let mut b = Builder::new(store);
    records.into_iter().for_each(|r| b.push(r));
    b.finish()
}

/// Builds a corpus a record at a time, so the plaintext is never held twice: mentions named,
/// blocked people left out. DMs carry no author on their side's messages, so a DM's own id
/// stands in.
pub struct Builder {
    corpus: Corpus,
    names: std::collections::HashMap<String, String>,
    blocked: std::collections::HashSet<String>,
    hidden: std::collections::HashSet<String>,
}

impl Builder {
    /// Names and blocks as the store holds them now; the builder can then go to another thread.
    pub fn new(store: &Store) -> Self {
        Self {
            corpus: Corpus::new(),
            names: store.profiles.keys().map(|n| (n.clone(), store.name(n))).collect(),
            blocked: store.profiles.iter().filter(|(_, p)| p.is_blocked).map(|(n, _)| n.clone()).collect(),
            hidden: store.communities.iter().flat_map(|c| &c.channels).filter(|c| !c.visible()).map(|c| c.channel_id.clone()).collect(),
        }
    }

    pub fn push(&mut self, mut r: Record) {
        if r.author.is_none() && r.chat.starts_with("npub1") && !r.mine {
            r.author = Some(r.chat.clone());
        }
        if self.hidden.contains(&r.chat) || r.author.as_ref().is_some_and(|a| self.blocked.contains(a)) {
            return;
        }
        let shown = vector_core::search::name_mentions(&r.text, |n| self.names.get(n).cloned());
        self.corpus.push(&r, &shown);
    }

    pub fn finish(mut self) -> Corpus {
        self.corpus.shrink();
        self.corpus
    }
}

pub struct Search {
    pub input: Entity<TextInput>,
    pub dir: Directory,
    /// `None` while the messages are read.
    pub corpus: Option<Arc<Corpus>>,
    /// How far reading the messages is, in ten-thousandths.
    pub progress: Arc<std::sync::atomic::AtomicU32>,
    /// The share of the ring drawn last, easing towards `progress`.
    fill: std::cell::Cell<f32>,
    pub found: Found,
    pub parsed: Parsed,
    /// Filters picked from the bar or the suggestions.
    pub pins: Vec<Pin>,
    /// The date picker, while it is open.
    pub calendar: Option<crate::rangepick::RangePick>,
    pub suggest: Vec<Suggest>,
    /// Where the word being completed sits in the field.
    pub suggest_at: Range<usize>,
    /// The filter key being typed, for the bar to mark.
    pub typing: Option<Key>,
    /// The highlighted row: of the suggestions while they show, else of the results.
    pub sel: usize,
    pub oldest: bool,
    pub scroll: gpui::ScrollHandle,
    pub bar: Rc<crate::listbar::ListBar>,
    /// How long the last scan took, in µs.
    pub took: u128,
    /// The chats searched when no `in:` names one; empty is every chat.
    pub scope: Vec<String>,
    pub loading: bool,
    /// Drawn snippets by corpus doc, for the query on screen.
    drawn: std::cell::RefCell<std::collections::HashMap<u32, Rc<[Atom]>>>,
    /// Attachments of results the open chats don't hold, by message: None while read.
    pub atts: std::collections::HashMap<String, Option<Vec<vector_core::types::Attachment>>>,
    /// Docked in a slim window's header, whose field it takes over: no field of its own, and
    /// chats named by the words listed above the messages.
    pub docked: bool,
    /// The docked sheet's way in (1) and out (0).
    pub shown: crate::pull::Eased,
    pub closing: bool,
    /// Chats and Communities whose names the words match, best first.
    pub places: Vec<Place>,
    /// Every match listed, not just the first few.
    pub all_places: bool,
}

/// A chat or Community the docked search lists by name.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    Chat(String),
    Community(String),
}

/// Places listed before "See all".
pub const PLACES: usize = 3;

/// The places whose names `words` match: the exact name, then its start, then the start of a
/// word for every word typed, then anywhere; the most recently active first within each.
pub fn rank_places(candidates: impl IntoIterator<Item = (Place, String, u64)>, words: &str) -> Vec<Place> {
    let q = vector_core::search::fold(words.trim());
    if q.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<(u8, u64, Place)> = candidates
        .into_iter()
        .filter_map(|(place, name, at)| {
            let name = vector_core::search::fold(&name);
            let core = name.trim_matches(|c: char| !c.is_alphanumeric());
            let tier = if name == q || core == q {
                0
            } else if name.starts_with(&q) || core.starts_with(&q) {
                1
            } else {
                let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
                if q.split_whitespace().all(|t| words.iter().any(|w| w.starts_with(t))) {
                    2
                } else if name.contains(&q) {
                    3
                } else {
                    return None;
                }
            };
            Some((tier, at, place))
        })
        .collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    hits.into_iter().map(|(_, _, p)| p).collect()
}

/// A result's picture or video still, as its row shows it.
#[derive(Clone)]
pub struct Thumb {
    pub image: Arc<gpui::RenderImage>,
    pub w: u32,
    pub h: u32,
    /// What a click opens; a video, or a picture not yet downloaded, opens its message instead.
    pub open: Option<crate::viewer::Open>,
    pub video: bool,
    /// A spoiler not yet tapped open in the chat: only its blur.
    pub veiled: bool,
}

/// A thumbnail's height; widths follow each picture, within these.
pub const THUMB_H: f32 = 72.;
pub const THUMB_W: (f32, f32) = (48., 160.);
/// Thumbnails a row shows before counting the rest.
pub const THUMBS: usize = 3;

impl Search {
    pub fn new(input: Entity<TextInput>, dir: Directory) -> Self {
        Self {
            input,
            dir,
            corpus: None,
            progress: Default::default(),
            fill: std::cell::Cell::new(0.),
            found: Found::default(),
            parsed: Parsed::default(),
            pins: Vec::new(),
            calendar: None,
            suggest: Vec::new(),
            suggest_at: 0..0,
            typing: None,
            sel: 0,
            oldest: false,
            scroll: gpui::ScrollHandle::new(),
            bar: Default::default(),
            took: 0,
            scope: Vec::new(),
            loading: false,
            drawn: Default::default(),
            atts: Default::default(),
            docked: false,
            shown: crate::pull::Eased::at(1.),
            closing: false,
            places: Vec::new(),
            all_places: false,
        }
    }

    /// Re-reads the field: filters, suggestions and results.
    pub fn refresh(&mut self, text: &str, caret: usize, now_ms: u64) {
        self.parsed = parse(text);
        let mut filter = filter_of(&self.parsed.tokens, &self.pins, &self.dir, now_ms, self.oldest);
        if filter.chats.is_empty() {
            filter.chats = self.scope.clone();
        }
        // People who wrote where the search looks come first.
        let scope: Vec<String> = filter.chats.iter().filter(|c| c.as_str() != NOBODY).cloned().collect();
        self.dir.rank(self.corpus.as_deref(), &scope, now_ms);
        let (at, mut list) = suggestions(text, caret, &self.dir, now_ms);
        if text.trim().is_empty() && !self.pins.is_empty() {
            list.clear();
        }
        self.suggest_at = at;
        self.suggest = list;
        self.typing = typing_key(text, caret);
        let query = Query::parse(&self.parsed.words);
        let t0 = web_time::Instant::now();
        self.found = match &self.corpus {
            Some(c) => c.search(&query, &filter, LIMIT),
            None => Found::default(),
        };
        self.took = t0.elapsed().as_micros();
        self.mark_days(&filter);
        self.drawn.borrow_mut().clear();
        self.sel = 0;
        self.scroll.scroll_to_item(0);
    }

    /// The months the date picker shows, given how wide the panel is.
    pub fn months(slim: bool) -> usize {
        if slim { 1 } else { 2 }
    }

    /// Lights the picker's days that hold messages the other filters let through.
    fn mark_days(&mut self, filter: &Filter) {
        let (Some(cal), Some(corpus)) = (self.calendar.as_mut(), self.corpus.as_ref()) else { return };
        let (first, after) = cal.days(2);
        let days = (after - first).num_days().max(0) as usize;
        let bounds: Option<Vec<u64>> = (0..=days).map(|i| { let d = first + chrono::Duration::days(i as i64); days_ms(d, d) }.map(|(s, _)| s)).collect();
        if let Some(bounds) = bounds {
            let unbounded = Filter { after: None, before: None, ..filter.clone() };
            cal.set_marks(first, corpus.histogram(&unbounded, &bounds));
        }
    }

    /// The days pinned, if any.
    pub fn days(&self) -> Option<(NaiveDate, NaiveDate)> {
        self.pins.iter().find_map(|p| match p {
            Pin::Days(a, b) => Some((*a, *b)),
            _ => None,
        })
    }

    /// Pins `pin`; one of a kind that can't stack replaces the one before it, and a pin
    /// already there stays one.
    pub fn pin(&mut self, pin: Pin) {
        let key = pin.key();
        if !key.stacks() {
            self.pins.retain(|p| p.key() != key);
        }
        if !self.pins.contains(&pin) {
            self.pins.push(pin);
        }
    }

    /// The ring's share for this frame: eased towards what has been read, never quite empty.
    pub fn ring_fill(&self) -> f32 {
        let target = self.progress.load(std::sync::atomic::Ordering::Relaxed) as f32 / 10_000.;
        let shown = self.fill.get();
        let next = if target < shown { target } else { shown + (target - shown) * 0.25 };
        self.fill.set(next);
        next.max(0.04)
    }

    /// `hit`'s snippet drawn as its message is, or `None` for the plain one.
    fn drawn(&self, hit: &vector_core::search::Hit, store: &Store, look: &Look) -> Option<Rc<[Atom]>> {
        if let Some(atoms) = self.drawn.borrow().get(&hit.doc) {
            return Some(atoms.clone());
        }
        let source = self.corpus.as_ref()?.source(hit.doc)?;
        let pending = std::cell::Cell::new(false);
        let atoms: Rc<[Atom]> = drawn(source, Query::parse(&self.parsed.words).terms(), look, store, &hit.chat, &pending)?.into();
        // A custom emoji still loading draws again once it lands.
        if !pending.get() {
            self.drawn.borrow_mut().insert(hit.doc, atoms.clone());
        }
        Some(atoms)
    }

    pub fn showing_suggestions(&self) -> bool {
        !self.suggest.is_empty()
    }

    fn rows(&self) -> usize {
        if self.showing_suggestions() { self.suggest.len() } else { self.found.hits.len() }
    }

    pub fn step(&mut self, down: bool) {
        let n = self.rows();
        if n == 0 {
            return;
        }
        self.sel = if down { (self.sel + 1) % n } else { (self.sel + n - 1) % n };
        let ix = if self.showing_suggestions() { self.suggest_row(self.sel) } else { self.result_row(self.sel) };
        self.scroll.scroll_to_item(ix);
    }

    /// The list child index of suggestion `i`, counting the date hint or recent headings above it.
    fn suggest_row(&self, i: usize) -> usize {
        let key = |sg: &Suggest| match sg {
            Suggest::Value { key, .. } => Some(*key),
            _ => None,
        };
        let first = self.suggest.first().and_then(key);
        if matches!(first, Some(Key::Before | Key::After | Key::During)) {
            return i + 1;
        }
        if !self.parsed.tokens.is_empty() || !self.parsed.words.trim().is_empty() {
            return i;
        }
        let headings = (0..=i.min(self.suggest.len().saturating_sub(1))).filter(|&j| j == 0 || key(&self.suggest[j]) != key(&self.suggest[j - 1])).count();
        i + headings
    }

    /// The list child index of result `i`, counting the chat headers and places above it.
    fn result_row(&self, i: usize) -> usize {
        let hits = &self.found.hits;
        let headers = (0..=i.min(hits.len().saturating_sub(1))).filter(|&j| j == 0 || hits[j].chat != hits[j - 1].chat).count();
        self.places_rows() + i + headers
    }

    /// The places listed now.
    pub fn places_shown(&self) -> usize {
        if self.all_places { self.places.len() } else { self.places.len().min(PLACES) }
    }

    /// Rows the places take above the messages: a heading, the places, "See all", and the
    /// messages' heading.
    fn places_rows(&self) -> usize {
        if self.places.is_empty() {
            return 0;
        }
        2 + self.places_shown() + usize::from(self.places_shown() < self.places.len())
    }
}

pub enum Act {
    Close,
    Pick(usize),
    /// A result's picture, full screen.
    View(crate::viewer::Open),
    Hover(usize),
    Suggest(usize),
    Sort,
    Unfilter(Range<usize>),
    /// A filter bar button: start typing that filter.
    Key(Key),
    /// Opens or closes the date picker.
    Dates,
    Calendar(crate::rangepick::PickAct),
    Unpin(usize),
    /// A listed chat or Community, opened.
    Place(usize),
    /// Every matching place listed.
    AllPlaces,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

fn click(on: &OnAct, act: impl Fn() -> Act + 'static) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let on = on.clone();
    move |_, w, cx| {
        cx.stop_propagation();
        on(act(), w, cx)
    }
}

/// The header's magnifier: search the open chat.
pub fn button(on: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static) -> impl IntoElement {
    // i18n-exempt: key names
    let keys = if cfg!(target_os = "macos") { "\u{2318}F" } else { "Ctrl+F" };
    div()
        .id("search-btn")
        .tip(if crate::pad::in_use() { t::search() } else { t::search_button_tip(keys.to_string()) })
        .size(px(40.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .on_click(on)
        .child(svg().path("icons/search.svg").size(px(19.)).text_color(c(ICON_MUTED)))
}

/// Where a chat is: its name, and the picture that stands for it.
fn place(store: &Store, chat: &str) -> (String, Option<std::path::PathBuf>, bool) {
    if let Some(com) = store.community_of(chat) {
        let ch = com.channel(chat).map(channel_name).unwrap_or_default();
        return (format!("{ch} · {}", com.name), store.icon(&com.community_id), false);
    }
    (store.name(chat), store.avatar_path(chat), true)
}

fn when(ms: u64, now_ms: u64) -> String {
    use crate::dates::{Clock, DateStyle};
    let Some(d) = crate::dates::at_ms(ms as i64) else { return String::new() };
    let now = crate::dates::at_ms(now_ms as i64);
    if now.is_some_and(|n| n.date_naive() == d.date_naive()) {
        return crate::dates::time(&d, Clock::default());
    }
    crate::dates::date_time(&d, DateStyle::Medium, Clock::default())
}

/// Characters of a snippet before its first match; twice as many follow it.
const CONTEXT: usize = 60;

/// A message drawn as the timeline draws it, with headers in bold and its blocks run into one
/// paragraph, cut to about [`CONTEXT`] characters around its first match and every match marked.
/// `None` when it shows nothing, as a file's message.
fn drawn(source: vector_core::search::Source, terms: &[String], look: &Look, store: &Store, chat: &str, pending: &std::cell::Cell<bool>) -> Option<Vec<Atom>> {
    let (text, colors) = crate::timeline::effects(source.text, source.spans);
    let text = demote_headers(&text);
    let media = crate::media::shared();
    let custom = crate::timeline::custom_emoji(store, &media, source.emoji);
    let custom = custom.as_ref().map(|f| {
        move |code: &str, pt: f32| {
            let got = f(code, pt);
            pending.set(pending.get() || matches!(got, Some(crate::media::Custom::Pending)));
            got
        }
    });
    let revealed = std::collections::HashSet::new();
    let here = store.community_of(chat).map(|c| c.community_id.clone());
    let blocks = crate::markdown::parse(
        text.trim(),
        &crate::markdown::Ctx {
            base: look.clone(),
            revealed: &revealed,
            custom: custom.as_ref().map(|f| f as &dyn Fn(&str, f32) -> Option<crate::media::Custom>),
            now: store.now_ms() as f64 / 1000.,
            mention: Some(&|npub: &str| store.chat_name(npub, chat)),
            tags: &[],
            mask: Some(&|t: &str| store.stream_mask(t)),
            colors: &colors,
            go: Some(&|url: &str, look: &Look| crate::golinks::pill(store, url, here.as_deref(), look)),
        },
    );
    let mut atoms = Vec::new();
    flatten(&blocks, look, &mut atoms);
    (!atoms.is_empty()).then(|| window(atoms, terms, look, !colors.is_empty()))
}

/// Headers as bold lines and subtext as plain ones, as a chat's preview shows them. Colour marks
/// before a line's `#` stay where they are.
fn demote_headers(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let rest = line.trim_start_matches(|c: char| crate::textcolor::is_sentinel(c) || c == ' ' || c == '\t');
        let lead = &line[..line.len() - rest.len()];
        let hashes = rest.chars().take_while(|&c| c == '#').count();
        if let Some(sub) = rest.strip_prefix("-# ") {
            out.push_str(lead);
            out.push_str(sub);
        } else if (1..=6).contains(&hashes) && rest[hashes..].starts_with([' ', '\t']) && !rest[hashes..].trim().is_empty() {
            out.push_str(lead);
            out.push_str("**");
            out.push_str(rest[hashes..].trim());
            out.push_str("**");
        } else {
            out.push_str(line);
        }
    }
    out
}

/// Blocks as one run of inline atoms: paragraphs, list items, quotes and table cells a space
/// apart, a code block as a code chip.
fn flatten(blocks: &[Block], look: &Look, out: &mut Vec<Atom>) {
    let gap = |out: &mut Vec<Atom>| {
        if !out.is_empty() {
            out.push(Atom::Text { text: " ".into(), look: look.clone(), kind: Kind::Plain });
        }
    };
    let para = |p: &crate::markdown::Para, out: &mut Vec<Atom>| {
        gap(out);
        out.extend(p.atoms.iter().map(|a| match a {
            Atom::Break => Atom::Text { text: " ".into(), look: look.clone(), kind: Kind::Plain },
            a => a.clone(),
        }));
    };
    for b in blocks {
        match b {
            Block::Para(p) => para(p, out),
            Block::Code { text, .. } => {
                let one: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
                if !one.is_empty() {
                    gap(out);
                    out.push(Atom::Text { text: one.into(), look: look.clone(), kind: Kind::Code });
                }
            }
            Block::Quote(inner) => flatten(inner, look, out),
            Block::List { items, .. } => items.iter().for_each(|item| flatten(item, look, out)),
            Block::Table { head, rows, .. } => head.iter().chain(rows.iter().flatten()).for_each(|p| para(p, out)),
            Block::Rule => {}
        }
    }
}

/// `atoms` cut to the window around the first match of `terms` in what they show, matches
/// marked: in the accent where the text is uncoloured, and bold.
fn window(atoms: Vec<Atom>, terms: &[String], look: &Look, coloured: bool) -> Vec<Atom> {
    // What each atom shows, end to end; a picture is one character that matches nothing.
    let mut shown = String::new();
    let mut at: Vec<Range<usize>> = Vec::with_capacity(atoms.len());
    for a in &atoms {
        let start = shown.len();
        match a {
            Atom::Text { text, .. } => shown.push_str(text),
            Atom::Image { .. } | Atom::Pill(_) | Atom::Maths(_) => shown.push('\u{FFFC}'),
            _ => {}
        }
        at.push(start..shown.len());
    }
    let marks = vector_core::search::marks(&shown, terms);
    let (start, stop) = match marks.first() {
        Some(m) => (word_before(&shown, m.start, CONTEXT), chars_after(&shown, m.end, CONTEXT * 2)),
        None => (0, chars_after(&shown, 0, CONTEXT * 3)),
    };
    let ellipsis = |out: &mut Vec<Atom>| out.push(Atom::Text { text: "…".into(), look: look.clone(), kind: Kind::Plain });
    let mut out = Vec::with_capacity(atoms.len() + 2 * marks.len() + 2);
    if start > 0 {
        ellipsis(&mut out);
    }
    for (a, r) in atoms.into_iter().zip(at) {
        let (lo, hi) = (r.start.max(start), r.end.min(stop));
        if lo >= hi && !(r.is_empty() && r.start > start && r.start < stop) {
            continue;
        }
        let Atom::Text { text, look: l, kind } = a else {
            out.push(a);
            continue;
        };
        let mut cut = lo;
        for m in marks.iter().filter(|m| m.end > lo && m.start < hi) {
            let (ms, me) = (m.start.max(lo), m.end.min(hi));
            if ms > cut {
                out.push(Atom::Text { text: text[cut - r.start..ms - r.start].to_string().into(), look: l.clone(), kind: kind.clone() });
            }
            let mut hl = l.clone();
            hl.weight = FontWeight::SEMIBOLD;
            let effect = coloured && kind == Kind::Plain && hl.color != look.color;
            if !effect {
                hl.color = c(ACCENT);
            }
            out.push(Atom::Text { text: text[ms - r.start..me - r.start].to_string().into(), look: hl, kind: kind.clone() });
            cut = me;
        }
        if cut < hi {
            out.push(Atom::Text { text: text[cut - r.start..hi - r.start].to_string().into(), look: l, kind });
        }
    }
    if stop < shown.len() {
        ellipsis(&mut out);
    }
    out
}

/// About `n` characters before byte `at` of `text`, starting on a word when one starts nearby.
fn word_before(text: &str, at: usize, n: usize) -> usize {
    let head = &text[..at];
    let cut = head.char_indices().rev().nth(n.saturating_sub(1)).map_or(0, |(i, _)| i);
    if cut == 0 {
        return 0;
    }
    head[cut..].find(char::is_whitespace).filter(|&w| w < 16).map_or(cut, |w| cut + w + 1).min(at)
}

fn chars_after(text: &str, at: usize, n: usize) -> usize {
    text[at..].char_indices().nth(n).map_or(text.len(), |(i, _)| at + i)
}

fn snippet(text: &str, marks: &[Range<usize>]) -> StyledText {
    let mark = HighlightStyle {
        color: Some(c(ACCENT)),
        font_weight: Some(FontWeight::SEMIBOLD),
        ..Default::default()
    };
    StyledText::new(text.to_string()).with_highlights(marks.iter().map(|r| (r.clone(), mark)))
}

fn chip(tok: &Token, store: &Store, dir: &Directory, on: &OnAct) -> AnyElement {
    let shown: String = match tok.key {
        Key::From | Key::Mentions if Directory::is_me(&tok.value) => t::search_you().to_string(),
        Key::From | Key::Mentions => {
            let m = Directory::matches(&dir.people, &tok.value);
            match m.as_slice() {
                [one] => store.name(&one.id),
                _ => tok.value.clone(),
            }
        }
        Key::Has => HAS.iter().find(|(w, _)| *w == tok.value.to_ascii_lowercase()).map_or(tok.value.clone(), |(_, h)| has_label(*h).to_string()),
        Key::Before | Key::After | Key::During => {
            let now = store.now_ms();
            let today = Local.timestamp_millis_opt(now as i64).single().map(|d| d.date_naive());
            match (day_range(&tok.value, now), today) {
                (Some((a, b)), Some(today)) => crate::rangepick::label(a, b, today),
                _ => tok.value.clone(),
            }
        }
        _ => tok.value.clone(),
    };
    let range = tok.range.clone();
    div()
        .id(SharedString::from(format!("search-chip-{}", tok.range.start)))
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(26.))
        .pl(px(10.))
        .pr(px(4.))
        .rounded(px(13.))
        .bg(white_a(0.06))
        .border_1()
        .border_color(white_a(0.12))
        .text_size(px(13.))
        .child(div().text_color(c(ICON_MUTED)).font_weight(FontWeight::SEMIBOLD).child(format!("{}:", tok.key.word())))
        .child(div().text_color(c(TEXT)).max_w(px(180.)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(shown))
        .child(
            div()
                .id(SharedString::from(format!("search-chip-x-{}", tok.range.start)))
                .tip(t::search_remove_filter())
                .size(px(18.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(white_a(0.12)))
                .on_click(click(on, move || Act::Unfilter(range.clone())))
                .child(svg().path("icons/x.svg").size(px(10.)).text_color(white_a(0.7))),
        )
        .into_any_element()
}

/// A Community's picture, small and rounded square, or the channel sigil without one.
fn group_pic(store: &Store, group: &str, size: f32) -> AnyElement {
    match store.icon(group) {
        Some(p) => crate::pic::img_face(p, size).object_fit(gpui::ObjectFit::Cover).size(px(size)).rounded(px(size / 3.6)).into_any_element(),
        None => div()
            .size(px(size))
            .rounded(px(size / 3.6))
            .bg(white_a(0.08))
            .flex()
            .items_center()
            .justify_center()
            .child(svg().path("icons/channel-hash.svg").size(px(size * 0.6)).text_color(c(ICON_MUTED)))
            .into_any_element(),
    }
}

fn bar_label(key: Key) -> SharedString {
    match key {
        Key::From => t::search_filter_from(),
        Key::Mentions => t::search_filter_mentions(),
        Key::Has => t::search_filter_has(),
        Key::In => t::search_filter_in(),
        Key::Before | Key::After | Key::During => t::search_filter_date(),
    }
}

fn bar_icon(key: Key) -> &'static str {
    match key {
        Key::From => "icons/user-circle.svg",
        Key::Mentions => "icons/at.svg",
        Key::Has => "icons/attachment.svg",
        Key::In => "icons/channel-hash.svg",
        Key::Before | Key::After | Key::During => "ui/calendar.svg",
    }
}

fn pill() -> gpui::Div {
    div().flex().flex_shrink_0().items_center().gap(px(6.)).h(px(28.)).rounded(px(14.)).text_size(px(13.)).whitespace_nowrap()
}

/// A picked filter: what it is, what it names, and a way to take it off.
fn pin_chip(i: usize, pin: &Pin, s: &Search, store: &Store, on: &OnAct) -> AnyElement {
    let face = |n: &str| crate::ui::avatar(store, n, 18.);
    let (lead, name, sub): (AnyElement, String, Option<String>) = match pin {
        Pin::From(n) | Pin::Mentions(n) if *n == s.dir.me => (face(n), t::search_you().to_string(), None),
        Pin::From(n) | Pin::Mentions(n) => (face(n), store.name(n), None),
        Pin::In(id) => match s.dir.chat(id) {
            Some(n) if n.group.is_some() => (group_pic(store, n.group.as_deref().unwrap_or_default(), 18.), n.name.clone(), n.sub.clone()),
            Some(n) => (face(&n.id), n.name.clone(), None),
            None => (face(id), store.name(id), None),
        },
        Pin::Has(h) => (svg().path(has_icon(*h)).size(px(14.)).text_color(c(ICON_MUTED)).into_any_element(), has_label(*h).to_string(), None),
        Pin::Days(a, b) => {
            let today = Local.timestamp_millis_opt(store.now_ms() as i64).single().map_or(*b, |d| d.date_naive());
            (svg().path("ui/calendar.svg").size(px(14.)).text_color(c(ICON_MUTED)).into_any_element(), crate::rangepick::label(*a, *b, today), None)
        }
    };
    let days = matches!(pin, Pin::Days(..));
    pill()
        .id(SharedString::from(format!("search-pin-{i}")))
        .pl(px(5.))
        .pr(px(4.))
        .bg(white_a(0.09))
        .border_1()
        .border_color(white_a(0.14))
        .when(days, |d| d.cursor_pointer().hover(|d| d.bg(white_a(0.12))).on_click(click(on, || Act::Dates)))
        .child(lead)
        .child(div().text_color(c(LIST_TIME)).child(bar_label(pin.key())))
        .child(div().text_color(c(TEXT)).font_weight(FontWeight::SEMIBOLD).max_w(px(180.)).overflow_hidden().text_ellipsis().child(name))
        .children(sub.map(|sub| div().text_color(c(LIST_TIME)).max_w(px(140.)).overflow_hidden().text_ellipsis().child(sub)))
        .child(
            div()
                .id(SharedString::from(format!("search-unpin-{i}")))
                .tip(t::search_remove_filter())
                .size(px(20.))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(white_a(0.14)))
                .on_click(click(on, move || Act::Unpin(i)))
                .child(svg().path("icons/x.svg").size(px(10.)).text_color(white_a(0.7))),
        )
        .into_any_element()
}

/// A filter to add: one click starts it, its list or calendar follows.
fn bar_button(key: Key, on_now: bool, on: &OnAct) -> AnyElement {
    let dates = matches!(key, Key::During);
    pill()
        .id(SharedString::from(format!("search-bar-{}", key.word())))
        .px(px(10.))
        .border_1()
        .border_color(if on_now { white_a(0.3) } else { white_a(0.1) })
        .when(on_now, |d| d.bg(white_a(0.08)))
        .text_color(if on_now { c(TEXT) } else { white_a(0.72) })
        .cursor_pointer()
        .hover(|d| d.bg(white_a(0.06)).text_color(c(TEXT)))
        .on_click(click(on, move || if dates { Act::Dates } else { Act::Key(key) }))
        .child(svg().path(bar_icon(key)).size(px(13.)).text_color(c(ICON_MUTED)))
        .child(bar_label(key))
        .child(svg().path("icons/chevron-down.svg").size(px(10.)).text_color(white_a(0.4)))
        .into_any_element()
}

/// The minimal loading state: a ring that fills as the messages are read.
fn reading(s: &Search, size: f32) -> AnyElement {
    let fill = s.ring_fill();
    div()
        .id("search-reading")
        .tip(t::search_indexing())
        .size(px(size))
        .child(crate::attachments::spinner(size, (size / 14.).max(2.), 0.9, fill, white_a(0.1), c(ACCENT)))
        .into_any_element()
}

fn suggestion_row(i: usize, s: &Suggest, sel: bool, store: &Store, compact: bool, on: &OnAct) -> AnyElement {
    let (lead_px, glyph) = if compact { (22., 12.) } else { (28., 15.) };
    let (lead, title, hint): (AnyElement, SharedString, Option<SharedString>) = match s {
        Suggest::Key(k) => (
            div()
                .size(px(lead_px))
                .rounded(px(lead_px / 4.))
                .bg(white_a(0.06))
                .flex()
                .items_center()
                .justify_center()
                .child(svg().path(k.icon()).size(px(glyph)).text_color(c(ICON_MUTED)))
                .into_any_element(),
            format!("{}:", k.word()).into(),
            Some(k.label()),
        ),
        Suggest::Dates => (
            div()
                .size(px(lead_px))
                .rounded(px(lead_px / 4.))
                .bg(white_a(0.06))
                .flex()
                .items_center()
                .justify_center()
                .child(svg().path("ui/calendar.svg").size(px(glyph)).text_color(c(ICON_MUTED)))
                .into_any_element(),
            t::search_pick_dates(),
            None,
        ),
        Suggest::Value { key, label, npub, group, hint, .. } => {
            let lead = match (npub, group, key) {
                (_, Some(g), _) => group_pic(store, g, lead_px),
                (Some(n), _, _) => crate::ui::avatar(store, n, lead_px),
                (None, None, k) => {
                    let path = match (k, s) {
                        (Key::Has, Suggest::Value { value, .. }) => HAS.iter().find(|(w, _)| w == value).map_or(k.icon(), |(_, h)| has_icon(*h)),
                        _ => k.icon(),
                    };
                    div()
                        .size(px(lead_px))
                        .rounded(px(lead_px / 4.))
                        .bg(white_a(0.06))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(svg().path(path).size(px(glyph)).text_color(c(ICON_MUTED)))
                        .into_any_element()
                }
            };
            (lead, label.clone(), hint.clone())
        }
    };
    div()
        .id(SharedString::from(format!("search-suggest-{i}")))
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(if compact { 8. } else { 12. }))
        .h(px(if compact { 34. } else { 44. }))
        .px(px(if compact { 8. } else { 12. }))
        .when(!compact, |d| d.mx(px(8.)))
        .rounded(px(if compact { 6. } else { 8. }))
        .cursor_pointer()
        .when(sel, |d| d.bg(white_a(0.07)))
        .hover(|d| d.bg(white_a(0.05)))
        .on_mouse_move({
            let on = on.clone();
            move |_, w, cx| on(Act::Hover(i), w, cx)
        })
        .on_click(click(on, move || Act::Suggest(i)))
        .child(lead)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_baseline()
                .gap(px(10.))
                .child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(if compact { 13. } else { 15. })).whitespace_nowrap().child(title))
                .children(hint.map(|h| div().min_w_0().text_size(px(if compact { 11. } else { 13. })).text_color(c(LIST_TIME)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(h))),
        )
        .into_any_element()
}

fn header(store: &Store, chat: &str) -> AnyElement {
    let (name, pic, dm) = place(store, chat);
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(20.))
        .pt(px(14.))
        .pb(px(6.))
        .child(match pic {
            Some(p) => crate::pic::img_face(p, 18.).object_fit(gpui::ObjectFit::Cover).size(px(18.)).when(dm, |i| i.rounded_full()).when(!dm, |i| i.rounded(px(5.))).into_any_element(),
            None => svg().path(if dm { "icons/user-circle.svg" } else { "icons/chats.svg" }).size(px(14.)).text_color(c(LIST_TIME)).into_any_element(),
        })
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::BOLD)
                .text_color(c(LIST_TIME))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .child(name.to_uppercase()),
        )
        .into_any_element()
}

fn row_look() -> Look {
    Look::new(RUBIK, 14., 20., white_a(0.82))
}

fn mini_look() -> Look {
    Look::new(RUBIK, 12.5, 17., white_a(0.82))
}

/// A result's pictures: the first few shown, and how many more the message holds.
pub struct Strip {
    pub thumbs: Vec<Thumb>,
    pub more: usize,
}

fn thumb_strip(i: usize, strip: &Strip, on: &OnAct) -> AnyElement {
    let (thumbs, more) = (&strip.thumbs, strip.more);
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .mt(px(6.))
        .children(thumbs.iter().take(THUMBS).enumerate().map(|(k, t)| {
            let w = (THUMB_H * t.w as f32 / t.h.max(1) as f32).clamp(THUMB_W.0, THUMB_W.1);
            let act = t.open.clone();
            div()
                .id(SharedString::from(format!("search-thumb-{i}-{k}")))
                .relative()
                .w(px(w))
                .h(px(THUMB_H))
                .rounded(px(6.))
                .overflow_hidden()
                .bg(white_a(0.04))
                .cursor_pointer()
                .on_click(click(on, move || match &act {
                    Some(open) => Act::View(open.clone()),
                    None => Act::Pick(i),
                }))
                .child(crate::pic::img(t.image.clone()).size_full().object_fit(gpui::ObjectFit::Cover))
                .when(t.veiled, |d| {
                    d.child(crate::kit::lit(div().absolute().inset_0().flex().items_center().justify_center().child(svg().path("icons/eye-off.svg").size(px(18.)).text_color(gpui::white()))))
                })
                .when(t.video && !t.veiled, |d| {
                    d.child(
                        crate::kit::lit(div().absolute().inset_0().flex().items_center().justify_center().child(
                            div()
                                .size(px(26.))
                                .rounded_full()
                                .bg(gpui::black().opacity(0.5))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(svg().path("icons/play.svg").size(px(12.)).text_color(gpui::white())),
                        )),
                    )
                })
        }))
        .when(more > 0, |d| {
            d.child(div().text_size(px(12.)).font_weight(FontWeight::SEMIBOLD).text_color(c(LIST_TIME)).child(format!("+{}", crate::lang::num(more)))) // i18n-exempt: a count
        })
        .into_any_element()
}

/// An icon has no baseline, so the line places it by an edge: shifted by this much, its middle
/// meets the 12 px digits'.
const ICON_DROP: f32 = -5.5;

fn kind_icon(path: &'static str) -> impl IntoElement {
    svg().path(path).flex_none().size(px(13.)).relative().top(px(ICON_DROP)).text_color(c(LIST_TIME))
}

fn result_row(i: usize, hit: &vector_core::search::Hit, drawn: Option<Rc<[Atom]>>, thumbs: Option<&Strip>, sel: bool, store: &Store, now_ms: u64, on: &OnAct) -> AnyElement {
    let who = if hit.mine { store.my_npub.clone() } else { hit.author.clone().unwrap_or_else(|| hit.chat.clone()) };
    let name = if hit.mine { t::search_you().to_string() } else { store.chat_name(&who, &hit.chat) };
    let badges: Vec<&str> = [(Has::IMAGE, "icons/image.svg"), (Has::VIDEO, "icons/video.svg"), (Has::AUDIO, "icons/volume-max.svg")]
        .into_iter()
        .filter(|(h, _)| hit.has.contains(*h))
        .map(|(_, p)| p)
        .collect();
    let file_only = hit.has.contains(Has::FILE) && badges.is_empty();
    div()
        .id(SharedString::from(format!("search-hit-{i}")))
        .flex()
        .gap(px(12.))
        .px(px(12.))
        .py(px(10.))
        .mx(px(8.))
        .rounded(px(8.))
        .cursor_pointer()
        .border_1()
        .border_color(if sel { white_a(0.14) } else { gpui::transparent_black() })
        .bg(if sel { white_a(0.06) } else { white_a(0.025) })
        .hover(|d| d.bg(white_a(0.05)))
        .on_mouse_move({
            let on = on.clone();
            move |_, w, cx| on(Act::Hover(i), w, cx)
        })
        .on_click(click(on, move || Act::Pick(i)))
        .child(crate::ui::avatar(store, &who, 36.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(8.))
                        .child(div().font_weight(FontWeight::SEMIBOLD).text_size(px(15.)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(name))
                        .child(div().text_size(px(12.)).text_color(c(LIST_TIME)).whitespace_nowrap().child(when(hit.at, now_ms)))
                        .children(badges.into_iter().map(kind_icon))
                        .when(file_only, |d| d.child(kind_icon("icons/attachment.svg"))),
                )
                .map(|d| {
                    if hit.snippet.is_empty() && thumbs.is_some() {
                        d
                    } else if hit.snippet.is_empty() {
                        let kind = [Has::IMAGE, Has::VIDEO, Has::AUDIO, Has::FILE].into_iter().find(|h| hit.has.contains(*h)).unwrap_or(Has::FILE);
                        d.child(div().text_size(px(14.)).line_height(px(20.)).italic().text_color(c(LIST_TIME)).child(has_label(kind)))
                    } else if let Some(atoms) = drawn {
                        d.child(crate::inline::inline(atoms, row_look()).held())
                    } else {
                        d.child(div().text_size(px(14.)).line_height(px(20.)).text_color(white_a(0.82)).child(snippet(&hit.snippet, &hit.marks)))
                    }
                })
                .children(thumbs.map(|t| thumb_strip(i, t, on))),
        )
        .into_any_element()
}

fn mini_label(text: SharedString, count: Option<usize>) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .h(px(28.))
        .px(px(8.))
        .text_size(px(11.))
        .font_weight(FontWeight::BOLD)
        .text_color(c(0x8a8a8a))
        .child(text.to_uppercase())
        .children(count.map(|n| div().text_color(white_a(0.32)).child(crate::lang::num(n))))
        .into_any_element()
}

fn mini_row(i: usize, hit: &vector_core::search::Hit, drawn: Option<Rc<[Atom]>>, sel: bool, open: &str, store: &Store, now_ms: u64, on: &OnAct) -> AnyElement {
    let who = if hit.mine { store.my_npub.clone() } else { hit.author.clone().unwrap_or_else(|| hit.chat.clone()) };
    let name = if hit.mine { t::search_you().to_string() } else { store.chat_name(&who, &hit.chat) };
    let channel = (hit.chat != open)
        .then(|| store.community_of(&hit.chat).and_then(|com| com.channel(&hit.chat)).map(|ch| format!("#{}", ch.name))) // i18n-exempt: channel sigil
        .flatten();
    div()
        .id(SharedString::from(format!("mini-hit-{i}")))
        .flex()
        .flex_col()
        .gap(px(2.))
        .px(px(8.))
        .py(px(6.))
        .rounded(px(6.))
        .cursor_pointer()
        .when(sel, |d| d.bg(white_a(0.06)))
        .hover(|d| d.bg(white_a(0.04)))
        .on_mouse_move({
            let on = on.clone();
            move |_, w, cx| on(Act::Hover(i), w, cx)
        })
        .on_click(click(on, move || Act::Pick(i)))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(crate::ui::avatar(store, &who, 18.))
                .child(div().flex_shrink(1.).min_w_0().font_weight(FontWeight::SEMIBOLD).text_size(px(13.)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(name))
                .children(channel.map(|ch| div().flex_shrink(1.).min_w_0().text_size(px(11.)).text_color(c(LIST_TIME)).overflow_hidden().text_ellipsis().whitespace_nowrap().child(ch)))
                .child(div().flex_1())
                .child(div().flex_shrink_0().text_size(px(11.)).text_color(c(LIST_TIME)).whitespace_nowrap().child(when(hit.at, now_ms))),
        )
        .map(|d| {
            if hit.snippet.is_empty() {
                let kind = [Has::IMAGE, Has::VIDEO, Has::AUDIO, Has::FILE].into_iter().find(|h| hit.has.contains(*h)).unwrap_or(Has::FILE);
                d.child(div().pl(px(24.)).text_size(px(12.5)).line_height(px(17.)).italic().text_color(c(LIST_TIME)).child(has_label(kind)))
            } else if let Some(atoms) = drawn {
                d.child(div().pl(px(24.)).child(crate::inline::inline(atoms, mini_look()).clamp(3).held()))
            } else {
                d.child(div().pl(px(24.)).text_size(px(12.5)).line_height(px(17.)).line_clamp(3).text_color(white_a(0.82)).child(snippet(&hit.snippet, &hit.marks)))
            }
        })
        .into_any_element()
}

/// The compact search in a Community's member pane: suggestions for the filter being typed,
/// else the members whose names match and the messages that do.
pub fn mini(s: &Search, store: &Store, open: &str, members: Vec<AnyElement>, matched: usize, on: &OnAct) -> Vec<AnyElement> {
    if s.showing_suggestions() {
        return s.suggest.iter().enumerate().filter(|(_, sg)| **sg != Suggest::Dates).map(|(i, sg)| suggestion_row(i, sg, i == s.sel, store, true, on)).collect();
    }
    let now = store.now_ms();
    let mut out = Vec::new();
    if !members.is_empty() {
        out.push(mini_label(t::community_section_members(), Some(matched)));
        out.extend(members);
    }
    let read = s.corpus.is_some() && !s.loading;
    if read && s.found.hits.is_empty() {
        if out.is_empty() {
            out.push(div().px(px(8.)).py(px(6.)).text_size(px(12.5)).italic().text_color(c(LIST_TIME)).child(t::search_none()).into_any_element());
        }
        return out;
    }
    out.push(div().when(!out.is_empty(), |d| d.mt(px(10.))).child(mini_label(t::search_mini_messages(), read.then_some(s.found.total))).into_any_element());
    if read {
        out.extend(s.found.hits.iter().enumerate().map(|(i, hit)| mini_row(i, hit, s.drawn(hit, store, &mini_look()), i == s.sel, open, store, now, on)));
    } else {
        out.push(div().px(px(8.)).py(px(8.)).child(reading(s, 18.)).into_any_element());
    }
    out
}

/// The panel: a centred card on a wide window, the whole window on a slim one.
/// Docked, it fills the window below `top`, where the header holding its field ends, and
/// lists `places` (rendered by the caller) above the messages.
pub fn view(
    s: &Search,
    store: &Store,
    thumbs: &std::collections::HashMap<usize, Strip>,
    vp: (f32, f32),
    slim: bool,
    docked: Option<(f32, f32, Vec<AnyElement>)>,
    cx: &App,
    on: &OnAct,
) -> AnyElement {
    let now = store.now_ms();
    let text_empty = s.input.read(cx).text().trim().is_empty();
    let sort = || {
        div()
            .id("search-sort")
            .tip(t::search_sort())
            .flex()
            .items_center()
            .gap(px(6.))
            .h(px(28.))
            .px(px(10.))
            .rounded(px(14.))
            .border_1()
            .border_color(white_a(0.12))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(white_a(0.75))
            .cursor_pointer()
            .hover(|d| d.bg(white_a(0.06)))
            .on_click(click(on, || Act::Sort))
            .child(if s.oldest { t::search_oldest() } else { t::search_newest() })
    };
    let (dock, places) = match docked {
        Some((top, below, places)) => (Some((top, below)), places),
        None => (None, Vec::new()),
    };
    let top = dock.map(|(top, _)| top);
    let field = top.is_none().then(|| {
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(52.))
            .px(px(16.))
            .child(svg().path("icons/search.svg").size(px(18.)).text_color(c(ICON_MUTED)))
            .child(div().flex_1().min_w_0().child(s.input.clone()))
            .child(sort())
            .child(
                div()
                    .id("search-close")
                    .tip(t::search_close())
                    .size(px(28.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .hover(|d| d.bg(white_a(0.08)))
                    .on_click(click(on, || Act::Close))
                    .child(svg().path("icons/x.svg").size(px(13.)).text_color(white_a(0.7))),
            )
    });
    // Picked filters, typed ones, then a button per filter to add: one row that wraps.
    let set: Vec<&Token> = s.parsed.tokens.iter().filter(|t| !t.value.is_empty()).collect();
    let dated = s.calendar.is_some() || s.days().is_some();
    let bar = div()
        .id("search-bar")
        .flex()
        .gap(px(6.))
        .px(px(16.))
        .py(px(10.))
        .flex_wrap()
        .children(s.pins.iter().enumerate().map(|(i, p)| pin_chip(i, p, s, store, on)))
        .children(set.iter().map(|tok| chip(tok, store, &s.dir, on)))
        .children([Key::From, Key::In, Key::Has, Key::Mentions].into_iter().map(|k| bar_button(k, s.typing == Some(k), on)))
        .when(s.days().is_none(), |d| d.child(bar_button(Key::During, dated, on)))
        .when(top.is_some(), |d| d.child(div().flex_1()).child(sort()));

    let mut list = div().id("search-list").flex_1().min_h_0().overflow_y_scroll().track_scroll(&s.scroll).flex().flex_col().pb(px(8.));
    let mut status: Option<AnyElement> = None;
    let heading = |t: SharedString| div().flex_shrink_0().px(px(20.)).pt(px(12.)).pb(px(6.)).text_size(px(12.)).font_weight(FontWeight::BOLD).text_color(c(LIST_TIME)).child(t.to_uppercase()).into_any_element();
    // Docked: the chats the words name, over their messages.
    let mut lead: Vec<AnyElement> = Vec::new();
    if !places.is_empty() && s.calendar.is_none() && !s.showing_suggestions() {
        let shown = s.places_shown();
        lead.push(heading(t::search_places()));
        lead.extend(places.into_iter().take(shown).map(|row| div().flex_shrink_0().px(px(8.)).child(row).into_any_element()));
        if shown < s.places.len() {
            lead.push(
                div()
                    .id("search-all-places")
                    .flex_shrink_0()
                    .mx(px(8.))
                    .px(px(12.))
                    .h(px(40.))
                    .flex()
                    .items_center()
                    .rounded(px(9.))
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c(ACCENT))
                    .cursor_pointer()
                    .hover(|d| d.bg(white_a(0.05)))
                    .on_click(click(on, || Act::AllPlaces))
                    .child(t::search_see_all(s.places.len()))
                    .into_any_element(),
            );
        }
        lead.push(heading(t::search_messages()));
    }
    if let Some(cal) = &s.calendar {
        let on = on.clone();
        let pick: crate::rangepick::OnPick = Rc::new(move |act, w, cx| on(Act::Calendar(act), w, cx));
        status = Some(div().flex().justify_center().px(px(16.)).py(px(18.)).child(crate::rangepick::view(cal, Search::months(slim), slim, &pick)).into_any_element());
    } else if s.showing_suggestions() {
        let dated = matches!(s.suggest.first(), Some(Suggest::Value { key: Key::Before | Key::After | Key::During, .. }));
        let mut rows: Vec<AnyElement> = Vec::with_capacity(s.suggest.len() + 2);
        if dated {
            rows.push(div().flex_shrink_0().px(px(20.)).pt(px(12.)).pb(px(6.)).text_size(px(12.)).text_color(c(LIST_TIME)).child(t::search_date_hint()).into_any_element());
        }
        let mut group = None;
        for (i, sg) in s.suggest.iter().enumerate() {
            // Before anything is typed: recent chats, then people, each under its heading.
            if text_empty
                && let Suggest::Value { key, .. } = sg
                && group != Some(*key)
            {
                group = Some(*key);
                rows.push(heading(if *key == Key::In { t::search_recent_chats() } else { t::search_recent_people() }));
            }
            rows.push(suggestion_row(i, sg, i == s.sel, store, false, on));
        }
        list = list.children(rows);
    } else if s.corpus.is_none() {
        status = Some(div().flex().justify_center().py(px(64.)).child(reading(s, 34.)).into_any_element());
    } else if s.found.hits.is_empty() && s.pins.is_empty() && set.is_empty() && s.parsed.words.trim().is_empty() {
        // Everything filtered away by hand: nothing to say.
    } else if s.found.hits.is_empty() {
        status = Some(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.))
                .py(px(40.))
                .child(svg().path("icons/file-search.svg").size(px(40.)).text_color(white_a(0.25)))
                .child(div().font_weight(FontWeight::SEMIBOLD).child(t::search_none()))
                .child(div().text_size(px(13.)).text_color(c(LIST_TIME)).child(t::search_none_hint()))
                .into_any_element(),
        );
    } else {
        let hits = &s.found.hits;
        let mut rows: Vec<AnyElement> = Vec::with_capacity(lead.len() + hits.len() * 2);
        rows.append(&mut lead);
        for (i, hit) in hits.iter().enumerate() {
            if i == 0 || hits[i - 1].chat != hit.chat {
                rows.push(header(store, &hit.chat));
            }
            rows.push(result_row(i, hit, s.drawn(hit, store, &row_look()), thumbs.get(&i), i == s.sel, store, now, on));
        }
        list = list.children(rows);
    }
    if !lead.is_empty() {
        list = list.children(lead).children(status.take());
    }
    let count = (s.calendar.is_none() && !s.showing_suggestions() && s.corpus.is_some() && !s.found.hits.is_empty()).then(|| {
        let shown = s.found.hits.len();
        let label = if shown < s.found.total {
            // Catalog arguments run alphabetically: count, then shown.
            if s.oldest { t::search_results_capped_oldest(s.found.total, shown) } else { t::search_results_capped(s.found.total, shown) }
        } else {
            t::search_results(s.found.total)
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(20.))
            .py(px(8.))
            .border_t_1()
            .border_color(c(DIVIDER))
            .text_size(px(12.))
            .text_color(c(LIST_TIME))
            .child(label)
            .child(div().text_color(white_a(0.3)).child(format!("{:.1} ms", s.took as f32 / 1000.))) // i18n-exempt: unit
    });
    let body = div()
        .flex()
        .flex_col()
        .size_full()
        .children(field)
        .when(top.is_none(), |d| d.child(div().h(px(1.)).bg(c(DIVIDER))))
        .child(bar)
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .children(status)
                // The bar measures the list alone, not what may sit above it.
                .child(div().relative().flex_1().min_h_0().flex().flex_col().child(list).child(crate::listbar::list_bar("search-bar-thumb", &s.scroll, &s.bar))),
        )
        .children(count);

    let (w, h) = vp;
    if let Some((top, below)) = dock {
        // Below the header, which stays put while its field becomes this one's: the sheet
        // rises into place under it.
        let p = s.shown.value();
        let rise = (24. * (1. - p)).round();
        // `top` is the window's: anchored, so whatever holds the panel can't shift it. The anchor
        // itself has no size: fitted above the navigation bar or keyboard, the sheet would slide
        // up over the header and its field.
        return gpui::deferred(gpui::anchored().position(gpui::point(px(0.), px(top + rise))).child(
            div().size_0().child(
                div()
                    .id("search-card")
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(px(w))
                    .h(px((h - top - rise).max(0.)))
                    .pb(px(below))
                    .opacity(p)
                    .bg(c(APP_BG))
                    .occlude()
                    .font_family(INTER)
                    .text_color(c(TEXT))
                    .child(body),
            ),
        ))
        .with_priority(11)
        .into_any_element();
    }
    let card = if slim {
        div().absolute().inset_0().bg(c(APP_BG)).pt(px(28.)).child(body)
    } else {
        let width = (w - 48.).min(680.);
        let height = (h * 0.72).clamp(320., 640.);
        div()
            .absolute()
            .top(px((h * 0.1).max(36.)))
            .left(px((w - width) / 2.))
            .w(px(width))
            .h(px(height))
            .rounded(px(12.))
            .border_1()
            .border_color(c(0x262626))
            .bg(c(APP_BG))
            .overflow_hidden()
            .shadow(vec![gpui::BoxShadow {
                color: ca(0, 0, 0, 0.6),
                offset: gpui::point(px(0.), px(8.)),
                blur_radius: px(32.),
                spread_radius: px(0.),
                inset: false,
            }])
            .child(body)
    };
    gpui::deferred(
        div()
            .id("search-backdrop")
            .absolute()
            .inset_0()
            .bg(ca(0, 0, 0, if slim { 1. } else { 0.6 }))
            .occlude()
            .on_click(click(on, || Act::Close))
            .child(
                card.id("search-card")
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .font_family(INTER)
                    .text_color(c(TEXT)),
            ),
    )
    .with_priority(11)
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir() -> Directory {
        let n = |id: &str, name: &str| Named::new(id.into(), name.into(), None, None, false);
        let ch = |id: &str, name: &str, com: &str| Named::new(id.into(), name.into(), Some(com.into()), Some(format!("com-{com}")), false);
        Directory {
            me: "npub1me".into(),
            people: vec![n("npub1al", "Alice"), n("npub1ali", "Alicia Keys"), n("npub1bo", "Bob")],
            chats: vec![
                n("npub1bo", "Bob"),
                ch("chan1", "#general", "Vector"),
                ch("chan2", "#dev", "Vector"),
                ch("chan3", "#general", "Nostr Cafe"),
                Named::new("com-Vector".into(), "Vector".into(), None, Some("com-Vector".into()), true),
            ],
            ..Default::default()
        }
    }

    #[test]
    fn places_rank_by_how_well_the_name_matches_then_by_activity() {
        let chat = |id: &str| Place::Chat(id.into());
        let got = rank_places(
            [
                (chat("a"), "Bobby Tables".to_string(), 5),
                (chat("b"), "bob".to_string(), 1),
                (Place::Community("c".into()), "The Bob Club".to_string(), 9),
                (chat("d"), "Kebob".to_string(), 7),
                (chat("e"), "Alice".to_string(), 8),
                (chat("f"), "Bobcat".to_string(), 6),
            ],
            " Bob ",
        );
        assert_eq!(got, vec![chat("b"), chat("f"), chat("a"), Place::Community("c".into()), chat("d")]);
        assert!(rank_places([(chat("a"), "Bob".to_string(), 1)], "  ").is_empty());
    }

    #[test]
    fn dressed_channel_names_rank_with_plain_ones() {
        let ch = |id: &str, name: &str| Named::new(id.into(), name.into(), Some("C".into()), Some("com".into()), false);
        let list = [ch("here", "#☕︱General"), ch("a", "#general"), ch("b", "#general-chat")];
        let ids: Vec<&str> = Directory::ranked_matches(&list, "general").into_iter().map(|(_, n)| n.id.as_str()).collect();
        assert_eq!(ids, ["here", "a", "b"]);
    }

    #[test]
    fn filter_buttons_start_one_key_at_a_time() {
        assert_eq!(start_key("", Key::From), "from:");
        assert_eq!(start_key("from:", Key::From), "from:");
        assert_eq!(start_key("cats from:", Key::In), "cats in:");
        assert_eq!(start_key("from:alice cats", Key::From), "cats from:");
        assert_eq!(start_key("in:\"a  b\" cats", Key::In), "cats in:");
        assert_eq!(start_key("has:image cats", Key::Has), "has:image cats has:");
        assert_eq!(start_key("mentions:bob", Key::Mentions), "mentions:bob mentions:");
        assert_eq!(start_key("has:image has:", Key::Has), "has:image has:");
    }

    #[test]
    fn splits_filters_from_words() {
        let p = parse("hello from:alice has:image  world in:\"Alicia Keys\"");
        assert_eq!(p.words, "hello world");
        let keys: Vec<(Key, &str)> = p.tokens.iter().map(|t| (t.key, t.value.as_str())).collect();
        assert_eq!(keys, [(Key::From, "alice"), (Key::Has, "image"), (Key::In, "Alicia Keys")]);
        assert_eq!(&"hello from:alice has:image  world in:\"Alicia Keys\""[p.tokens[2].range.clone()], "in:\"Alicia Keys\"");
        // An unknown key is just a word.
        assert_eq!(parse("ratio:2").words, "ratio:2");
    }

    #[test]
    fn names_resolve_exact_first() {
        let d = dir();
        let f = filter_of(&parse("from:alice").tokens, &[], &d, 0, false);
        assert_eq!(f.from, ["npub1al"]);
        let f = filter_of(&parse("from:ali").tokens, &[], &d, 0, false);
        assert_eq!(f.from, ["npub1al", "npub1ali"]);
        let f = filter_of(&parse("from:me").tokens, &[], &d, 0, false);
        assert!(f.from_me && f.from.is_empty());
        let f = filter_of(&parse("mentions:me").tokens, &[], &d, 0, false);
        assert_eq!(f.mentions, ["npub1me"]);
        let f = filter_of(&parse("from:zed").tokens, &[], &d, 0, false);
        assert_eq!(f.from, [NOBODY]);
    }

    #[test]
    fn chats_and_kinds() {
        let d = dir();
        let f = filter_of(&parse("in:#general has:img").tokens, &[], &d, 0, false);
        assert_eq!(f.chats, ["chan1", "chan3"]);
        assert_eq!(f.has, Has::IMAGE);
        let f = filter_of(&parse("in:vector").tokens, &[], &d, 0, false);
        assert_eq!(f.chats, ["chan1", "chan2"]);
    }

    #[test]
    fn dates_bound_whole_days() {
        let now = Local.with_ymd_and_hms(2026, 11, 19, 12, 0, 0).unwrap().timestamp_millis() as u64;
        let (s, e) = day_span("2026-11-18", now).unwrap();
        assert_eq!(e - s, 86_400_000 - 1);
        let (ts, _) = day_span("today", now).unwrap();
        assert_eq!(ts, e + 1);
        let (ms, me) = day_span("2026-02", now).unwrap();
        assert_eq!((me + 1 - ms) / 86_400_000, 28);
        assert!(day_span("2026-13-01", now).is_none());
        assert!(day_span("soon", now).is_none());
        let f = filter_of(&parse("during:2026-11-18").tokens, &[], &dir(), now, false);
        assert_eq!((f.after, f.before), (Some(s), Some(e)));
        let f = filter_of(&parse("before:2026-11-18").tokens, &[], &dir(), now, false);
        assert_eq!(f.before, Some(s - 1));
    }

    #[test]
    fn suggests_for_the_word_at_the_caret() {
        let d = dir();
        // Nothing typed: the most recent chats, then people, in the directory's order.
        let (_, s) = suggestions("", 0, &d, 0);
        let keys: Vec<(Key, String)> = s.iter().map(|s| match s { Suggest::Value { key, value, .. } => (*key, value.clone()), _ => (Key::Has, String::new()) }).collect();
        assert_eq!(keys[..2], [(Key::In, "Bob".to_string()), (Key::In, "#general".to_string())]);
        assert_eq!(keys.len(), 4 + 3);
        assert_eq!(keys.last(), Some(&(Key::From, "Bob".to_string())));
        let (r, s) = suggestions("hi fr", 5, &d, 0);
        assert_eq!(r, 3..5);
        assert_eq!(s, [Suggest::Key(Key::From)]);
        let (r, s) = suggestions("hi from:al", 10, &d, 0);
        assert_eq!(r, 3..10);
        let names: Vec<String> = s.iter().map(|s| match s { Suggest::Value { value, .. } => value.clone(), _ => String::new() }).collect();
        assert_eq!(names, ["Alice", "Alicia Keys"]);
        assert_eq!(completion(&s[1]), "from:\"Alicia Keys\" ");
        let (_, s) = suggestions("has:v", 5, &d, 0);
        assert_eq!(s.len(), 1);
        // Ordinary words offer nothing.
        assert!(suggestions("hello", 5, &d, 0).1.is_empty());
    }


    #[test]
    fn picked_filters_name_exactly_what_was_picked() {
        let d = dir();
        let day = |m, n| NaiveDate::from_ymd_opt(2026, m, n).unwrap();
        let pins = [Pin::In("chan3".into()), Pin::From("npub1me".into()), Pin::Mentions("npub1bo".into()), Pin::Has(Has::LINK)];
        let f = filter_of(&[], &pins, &d, 0, false);
        assert_eq!(f.chats, ["chan3"]);
        assert!(f.from_me && f.from.is_empty());
        assert_eq!((f.mentions.as_slice(), f.has), (&["npub1bo".to_string()][..], Has::LINK));
        let f = filter_of(&[], &[Pin::In("com-Vector".into())], &d, 0, false);
        assert_eq!(f.chats, ["chan1", "chan2"]);
        let f = filter_of(&parse("during:2026-11").tokens, &[Pin::Days(day(11, 3), day(12, 9))], &d, 0, false);
        let (start, _) = days_ms(day(11, 3), day(11, 3)).unwrap();
        let (_, end) = days_ms(day(11, 30), day(11, 30)).unwrap();
        assert_eq!((f.after, f.before), (Some(start), Some(end)));
    }

    #[test]
    fn a_community_with_nothing_to_search_matches_nothing() {
        let mut d = dir();
        d.chats.push(Named::new("com-Empty".into(), "Roger's Hangout".into(), None, Some("com-Empty".into()), true));
        let pinned = filter_of(&[], &[Pin::In("com-Empty".into())], &d, 0, false);
        let typed = filter_of(&parse("in:\"roger's hangout\"").tokens, &[], &d, 0, false);
        for f in [pinned, typed] {
            assert_eq!(f.chats, [NOBODY]);
        }
        let f = filter_of(&[], &[Pin::In("com-Empty".into()), Pin::In("chan1".into())], &d, 0, false);
        assert!(f.chats.iter().any(|c| c == "chan1"));
    }

    #[test]
    fn placeholder_follows_the_picked_place() {
        let d = dir();
        let pin = |id: &str| Pin::In(id.into());
        let named = |id: &str| t::search_placeholder_in(d.chat(id).unwrap().name.clone());
        assert_eq!(placeholder(&[pin("chan1")], &d, false), named("chan1"));
        assert_eq!(placeholder(&[pin("com-Vector")], &d, false), named("com-Vector"));
        assert_eq!(placeholder(&[], &d, false), t::search_placeholder());
        assert_eq!(placeholder(&[], &d, true), t::search_placeholder_everything());
    }

    #[test]
    fn channels_say_which_community_they_are_in() {
        let d = dir();
        let (_, s) = suggestions("in:gen", 6, &d, 0);
        let rows: Vec<(SharedString, Option<SharedString>, Option<Pin>)> = s
            .into_iter()
            .map(|s| match s {
                Suggest::Value { label, hint, pin, .. } => (label, hint, pin),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], ("#general".into(), Some("Vector".into()), Some(Pin::In("chan1".into()))));
        assert_eq!(rows[1].2, Some(Pin::In("chan3".into())));
        // Words of the channel and its Community, in any mix.
        let (_, s) = suggestions("in:\"gen caf\"", 13, &d, 0);
        assert!(matches!(s.as_slice(), [Suggest::Value { pin: Some(Pin::In(id)), .. }] if id == "chan3"));
        let (at, s) = suggestions("in:gen caf", 10, &d, 0);
        assert_eq!(at, 0..10);
        assert!(matches!(s.as_slice(), [Suggest::Value { pin: Some(Pin::In(id)), .. }] if id == "chan3"));
        let (_, s) = suggestions("in:vect", 7, &d, 0);
        assert!(s.iter().any(|s| matches!(s, Suggest::Value { pin: Some(Pin::In(id)), hint: Some(_), .. } if id == "com-Vector")));
    }

    #[test]
    fn people_who_wrote_where_you_search_come_first() {
        let mut d = dir();
        let mut c = Corpus::new();
        let rec = |chat: &str, id: &str, author: &str, at: u64| Record { chat: chat.into(), id: id.into(), author: Some(author.into()), at, text: "hi".into(), ..Default::default() };
        c.push(&rec("chan1", "a", "npub1bo", 9_000), "hi");
        c.push(&rec("chan2", "b", "npub1ali", 8_000), "hi");
        c.push(&rec("chan2", "c", "npub1ali", 7_000), "hi");
        d.rank(Some(&c), &[], 10_000);
        let order: Vec<&str> = d.people.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(order, ["npub1ali", "npub1bo", "npub1al"]);
        d.rank(Some(&c), &["chan1".into()], 10_000);
        assert_eq!(d.people[0].id, "npub1bo");
        // Typing still prefers the name's own start.
        let (_, s) = suggestions("from:ali", 8, &d, 0);
        assert!(matches!(&s[0], Suggest::Value { npub: Some(n), .. } if n == "npub1al" || n == "npub1ali"));
    }

    #[test]
    fn a_span_of_days_reads_as_one_filter() {
        let now = Local.with_ymd_and_hms(2026, 12, 1, 12, 0, 0).unwrap().timestamp_millis() as u64;
        let (a, b) = day_span("2026-11-02..2026-11-08", now).unwrap();
        assert_eq!((a, b), (day_span("2026-11-02", now).unwrap().0, day_span("2026-11-08", now).unwrap().1));
        assert!(day_span("2026-11-08..2026-11-02", now).is_none(), "backwards");
        let (_, s) = suggestions("during:to", 9, &dir(), now);
        let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        assert!(matches!(&s[0], Suggest::Value { pin: Some(Pin::Days(a, b)), .. } if *a == today && *b == today));
        assert_eq!(s.last(), Some(&Suggest::Dates));
    }

    #[test]
    fn headers_show_bold_and_subtext_plain() {
        assert_eq!(demote_headers("# Release notes\nbody"), "**Release notes**\nbody");
        assert_eq!(demote_headers("###   spaced  \n-# small print"), "**spaced**\nsmall print");
        assert_eq!(demote_headers("#hashtag\n# \n####### seven"), "#hashtag\n# \n####### seven");
        let mark = char::from_u32(0xF0000).unwrap();
        assert_eq!(demote_headers(&format!("{mark}# Coloured")), format!("{mark}**Coloured**"));
    }

    fn text(a: &[Atom]) -> String {
        a.iter()
            .map(|a| match a {
                Atom::Text { text, .. } => text.to_string(),
                Atom::Image { .. } => "<img>".into(),
                _ => String::new(),
            })
            .collect()
    }

    fn plain(t: &str, look: &Look) -> Atom {
        Atom::Text { text: t.to_string().into(), look: look.clone(), kind: Kind::Plain }
    }

    #[test]
    fn windows_the_first_match_and_marks_every_one() {
        let look = row_look();
        let long = format!("{}needle here and Needle again{}", "lorem ipsum ".repeat(20), " dolor".repeat(40));
        let atoms = window(vec![plain(&long, &look)], &["needle".into()], &look, false);
        let shown = text(&atoms);
        assert!(shown.starts_with('…') && shown.ends_with('…'), "{shown}");
        assert!(shown.contains("needle here and Needle again"));
        let marked: Vec<String> = atoms
            .iter()
            .filter_map(|a| match a {
                Atom::Text { text, look: l, .. } if l.weight == FontWeight::SEMIBOLD => Some(text.to_string()),
                _ => None,
            })
            .collect();
        assert_eq!(marked, ["needle", "Needle"]);
    }

    #[test]
    fn a_match_across_atoms_is_marked_in_each() {
        let look = row_look();
        let mut bold = look.clone();
        bold.weight = FontWeight::BOLD;
        let atoms = vec![
            plain("say ", &look),
            Atom::Text { text: "hel".into(), look: bold, kind: Kind::Plain },
            plain("lo world", &look),
            Atom::Image { src: gpui::ImageSource::from(std::path::PathBuf::from("x.png")), size: 14., drop: 2., tip: None, alt: ":x:".into(), emoji: false, veil: None },
        ];
        let out = window(atoms, &["hello".into()], &look, false);
        assert_eq!(text(&out), "say hello world<img>");
        let accent: String = out
            .iter()
            .filter_map(|a| match a {
                Atom::Text { text, look: l, .. } if l.color == c(ACCENT) => Some(text.to_string()),
                _ => None,
            })
            .collect();
        assert_eq!(accent, "hello");
    }

    #[test]
    fn coloured_matches_keep_their_colour() {
        let look = row_look();
        let mut red = look.clone();
        red.color = gpui::red();
        let out = window(vec![Atom::Text { text: "rainbow".into(), look: red, kind: Kind::Plain }], &["rain".into()], &look, true);
        let Atom::Text { look: l, .. } = &out[0] else { panic!() };
        assert_eq!((l.color, l.weight), (gpui::red(), FontWeight::SEMIBOLD));
    }
}

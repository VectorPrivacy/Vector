//! On-device message search: every chat's text folded into one buffer and scanned with
//! `memchr::memmem`, so a query is a single SIMD pass with nothing sent anywhere.
//!
//! A [`Corpus`] holds plaintext, so it lives only as long as the search surface that built it.

use crate::db::pack::Packed;
use std::ops::Range;

use memchr::memmem;

/// One searchable message.
struct Doc {
    /// The event id's bytes; an id that isn't 64 lowercase hex is kept in `Corpus::odd_ids`,
    /// its index in the first four bytes.
    id: [u8; 32],
    odd_id: bool,
    mine: bool,
    has: Has,
    chat: u32,
    /// Into `Corpus::people`; [`NO_ONE`] when the author isn't known.
    author: u32,
    at: u64,
    /// Into `Corpus::people`.
    mentions: Box<[u32]>,
    /// Span in `Corpus::text`: the message, then its file names.
    text: Range<u32>,
    /// Where the message ends in `Corpus::text`, before its file names.
    body: u32,
    /// What renders the message as the timeline does, for the few that carry it.
    look: Option<Box<Look>>,
    /// Span in `Corpus::folded`.
    folded: Range<u32>,
}

const NO_ONE: u32 = u32::MAX;

/// A message's custom emoji and text spans, with the text the spans count in when that is not
/// the searched text.
#[derive(Debug)]
struct Look {
    written: Option<Box<str>>,
    emoji: Box<[crate::types::EmojiTag]>,
    spans: Box<[crate::text_spans::TextSpan]>,
}

/// A hit's message as it was written, for drawing it as the timeline would.
#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    /// The message, with mentions named unless `spans` count in the text as sent.
    pub text: &'a str,
    pub emoji: &'a [crate::types::EmojiTag],
    /// Color and time spans, in bytes of `text`.
    pub spans: &'a [crate::text_spans::TextSpan],
}

/// Messages to search, newest first.
#[derive(Default)]
pub struct Corpus {
    chats: Vec<Box<str>>,
    chat_ix: std::collections::HashMap<Box<str>, u32>,
    /// Authors and mentioned people, each npub once.
    people: Vec<Box<str>>,
    people_ix: std::collections::HashMap<Box<str>, u32>,
    odd_ids: Vec<Box<str>>,
    docs: Vec<Doc>,
    /// Whether every doc is no newer than the one before it, so time bounds can bisect.
    sorted: bool,
    text: String,
    /// Each doc folded by [`fold`], NUL-separated so a match never spans two.
    folded: String,
}

/// What one person did in the messages a [`Corpus::activity`] looked at.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Activity {
    pub npub: String,
    /// Their newest message, in ms; 0 when they wrote none.
    pub wrote: u64,
    pub messages: u32,
    /// When this account last mentioned them, in ms; 0 for never.
    pub mentioned: u64,
}

/// What [`Corpus::search`] found.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Found {
    /// The newest `limit` matches.
    pub hits: Vec<Hit>,
    /// Every match, including those past `limit`.
    pub total: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub id: String,
    pub chat: String,
    pub author: Option<String>,
    pub mine: bool,
    pub at: u64,
    pub has: Has,
    /// The message's place in the corpus, for [`Corpus::source`].
    pub doc: u32,
    /// A window of the message around its first match, on one line.
    pub snippet: String,
    /// Each term's occurrences within `snippet`, in order.
    pub marks: Vec<Range<usize>>,
}

/// What a message carries, for `has:` filters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Has(u8);

impl Has {
    pub const LINK: Has = Has(1);
    pub const IMAGE: Has = Has(2);
    pub const VIDEO: Has = Has(4);
    pub const AUDIO: Has = Has(8);
    /// Any attachment, media included.
    pub const FILE: Has = Has(16);

    pub fn contains(self, other: Has) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// From a message's text and its attachments' extensions.
    pub fn of<'a>(text: &str, extensions: impl IntoIterator<Item = &'a str>) -> Has {
        let mut has = Has::default();
        if memmem::find(text.as_bytes(), b"https://").is_some() || memmem::find(text.as_bytes(), b"http://").is_some() {
            has |= Has::LINK;
        }
        for ext in extensions {
            has |= Has::FILE;
            let mime = crate::crypto::mime_from_extension(ext);
            if mime.starts_with("image/") {
                has |= Has::IMAGE;
            } else if mime.starts_with("video/") {
                has |= Has::VIDEO;
            } else if mime.starts_with("audio/") {
                has |= Has::AUDIO;
            }
        }
        has
    }
}

impl std::ops::BitOr for Has {
    type Output = Has;
    fn bitor(self, rhs: Has) -> Has {
        Has(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Has {
    fn bitor_assign(&mut self, rhs: Has) {
        self.0 |= rhs.0;
    }
}

/// Narrows a search. Each list matches any of its entries; the lists all have to match.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Filter {
    /// Authors by npub. `from_me` counts this account's own messages too.
    pub from: Vec<String>,
    pub from_me: bool,
    /// Mentioned npubs.
    pub mentions: Vec<String>,
    pub has: Has,
    /// Chat ids: DM npubs or channel ids.
    pub chats: Vec<String>,
    /// Inclusive bounds in ms.
    pub after: Option<u64>,
    pub before: Option<u64>,
    /// Oldest first instead of newest.
    pub oldest: bool,
}

impl Filter {
    pub fn is_empty(&self) -> bool {
        self.from.is_empty()
            && !self.from_me
            && self.mentions.is_empty()
            && self.has.is_empty()
            && self.chats.is_empty()
            && self.after.is_none()
            && self.before.is_none()
    }
}

/// One message as [`load`] reads it, before it joins a [`Corpus`].
#[derive(Debug, Clone, Default)]
pub struct Record {
    pub chat: String,
    pub id: String,
    pub author: Option<String>,
    pub mine: bool,
    pub at: u64,
    pub text: String,
    /// Attachments' `(extension, file name)`.
    pub files: Vec<(String, String)>,
    pub emoji: Vec<crate::types::EmojiTag>,
    /// Color and time spans, in bytes of `text`.
    pub spans: Vec<crate::text_spans::TextSpan>,
}

/// A parsed query: whitespace-separated terms that must all appear, `"quoted phrases"` kept whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Query {
    terms: Vec<String>,
}

impl Query {
    /// The terms, folded.
    pub fn terms(&self) -> &[String] {
        &self.terms
    }

    pub fn parse(input: &str) -> Self {
        let mut terms = Vec::new();
        let mut rest = input;
        while let Some(start) = rest.find(|c: char| !c.is_whitespace()) {
            rest = &rest[start..];
            let (raw, next) = if let Some(body) = rest.strip_prefix('"') {
                match body.find('"') {
                    Some(end) => (&body[..end], &body[end + 1..]),
                    None => (body, ""),
                }
            } else {
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                (&rest[..end], &rest[end..])
            };
            let mut folded = String::new();
            fold_into(raw, &mut folded, None);
            if !folded.trim().is_empty() && !terms.contains(&folded) {
                terms.push(folded);
            }
            rest = next;
        }
        // The longest term scans the buffer; the rest only confirm its candidates.
        terms.sort_by_key(|t| std::cmp::Reverse(t.len()));
        Self { terms }
    }

    pub fn is_empty(&self) -> bool {
        self.terms.is_empty()
    }
}

/// Case and accent folding: `É` and `e` match, as do `ß`/`ss`-free lowercase forms. Scripts
/// without case (CJK, Arabic) pass through, so substring matching needs no word breaks.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    fold_into(text, &mut out, None);
    out
}

/// Full-width Latin, digits and the ideographic space as their ASCII forms: CJK keyboards type both.
fn full_width_ascii(ch: char) -> Option<char> {
    match ch {
        '\u{3000}' => Some(' '),
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(ch as u32 - 0xFEE0),
        _ => None,
    }
}

/// [`fold`], appending to `out`; `map` gets, per folded byte, the source byte it came from.
fn fold_into(text: &str, out: &mut String, mut map: Option<&mut Vec<u32>>) {
    for (at, ch) in text.char_indices() {
        let before = out.len();
        if ch.is_ascii() {
            // NUL separates documents.
            out.push(if ch == '\0' { ' ' } else { ch.to_ascii_lowercase() });
        } else if let Some(narrow) = full_width_ascii(ch) {
            out.push(narrow.to_ascii_lowercase());
        } else if ('\u{3040}'..='\u{30FF}').contains(&ch) {
            // Kana voicing marks change the word (か/が), unlike an accent.
            out.push(ch);
        } else {
            unicode_normalization::char::decompose_canonical(ch, |d| {
                if !unicode_normalization::char::is_combining_mark(d) {
                    out.extend(d.to_lowercase());
                }
            });
        }
        if let Some(m) = map.as_deref_mut() {
            m.extend(std::iter::repeat_n(at as u32, out.len() - before));
        }
    }
    if let Some(m) = map {
        m.push(text.len() as u32);
    }
}

impl Corpus {
    pub fn new() -> Self {
        Self { sorted: true, ..Default::default() }
    }

    pub fn len(&self) -> usize {
        self.docs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.docs.is_empty()
    }

    /// Gives back what building over-reserved, and the lookup tables only building needs.
    pub fn shrink(&mut self) {
        self.text.shrink_to_fit();
        self.folded.shrink_to_fit();
        self.docs.shrink_to_fit();
        self.chat_ix = Default::default();
        self.people_ix = Default::default();
    }

    fn person(&mut self, npub: &str) -> u32 {
        if let Some(&ix) = self.people_ix.get(npub) {
            return ix;
        }
        if self.people_ix.is_empty() && !self.people.is_empty() {
            self.people_ix = self.people.iter().enumerate().map(|(i, p)| (p.clone(), i as u32)).collect();
            if let Some(&ix) = self.people_ix.get(npub) {
                return ix;
            }
        }
        let ix = self.people.len() as u32;
        self.people.push(npub.into());
        self.people_ix.insert(npub.into(), ix);
        ix
    }

    fn chat(&mut self, chat: &str) -> u32 {
        if let Some(&ix) = self.chat_ix.get(chat) {
            return ix;
        }
        if self.chat_ix.is_empty() && !self.chats.is_empty() {
            self.chat_ix = self.chats.iter().enumerate().map(|(i, c)| (c.clone(), i as u32)).collect();
            if let Some(&ix) = self.chat_ix.get(chat) {
                return ix;
            }
        }
        let ix = self.chats.len() as u32;
        self.chats.push(chat.into());
        self.chat_ix.insert(chat.into(), ix);
        ix
    }

    fn id_of(&self, d: &Doc) -> String {
        if d.odd_id {
            let ix = u32::from_le_bytes([d.id[0], d.id[1], d.id[2], d.id[3]]);
            self.odd_ids[ix as usize].to_string()
        } else {
            crate::simd::hex::bytes_to_hex_32(&d.id)
        }
    }

    /// Adds a message as `shown`: its text with mentions already named. Push newest first.
    pub fn push(&mut self, record: &Record, shown: &str) {
        let names = record.files.iter().map(|(_, n)| n.as_str()).filter(|n| !n.is_empty());
        let has = Has::of(&record.text, record.files.iter().map(|(e, _)| e.as_str()));
        if shown.trim().is_empty() && has.is_empty() {
            return;
        }
        let chat = self.chat(&record.chat);
        let author = record.author.as_deref().map_or(NO_ONE, |a| self.person(a));
        let mentions: Box<[u32]> = crate::types::extract_mentions(&record.text).into_iter().map(|m| self.person(m)).collect();
        let (id, odd_id) = match crate::simd::hex::hex_to_bytes_32_checked(&record.id) {
            Some(b) if record.id.bytes().all(|c| !c.is_ascii_uppercase()) => (b, false),
            _ => {
                let mut b = [0u8; 32];
                b[..4].copy_from_slice(&(self.odd_ids.len() as u32).to_le_bytes());
                self.odd_ids.push(record.id.as_str().into());
                (b, true)
            }
        };
        let t0 = self.text.len() as u32;
        self.text.push_str(shown.trim());
        let body = self.text.len() as u32;
        for name in names {
            if self.text.len() as u32 > t0 {
                self.text.push('\n');
            }
            self.text.push_str(name);
        }
        let t1 = self.text.len() as u32;
        let f0 = self.folded.len() as u32;
        fold_into(&self.text[t0 as usize..], &mut self.folded, None);
        let f1 = self.folded.len() as u32;
        self.folded.push('\0');
        if self.docs.last().is_some_and(|last| last.at < record.at) {
            self.sorted = false;
        }
        self.docs.push(Doc {
            id,
            odd_id,
            chat,
            author,
            mine: record.mine,
            at: record.at,
            has,
            mentions,
            text: t0..t1,
            body,
            look: (!record.emoji.is_empty() || !record.spans.is_empty()).then(|| {
                Box::new(Look {
                    written: (!record.spans.is_empty()).then(|| record.text.as_str().into()),
                    emoji: record.emoji.clone().into_boxed_slice(),
                    spans: record.spans.clone().into_boxed_slice(),
                })
            }),
            folded: f0..f1,
        });
    }

    /// The docs between `after` and `before` (inclusive ms): a bisection when the corpus is in
    /// time order, else every doc.
    fn window(&self, after: Option<u64>, before: Option<u64>) -> Range<usize> {
        if !self.sorted {
            return 0..self.docs.len();
        }
        let lo = before.map_or(0, |b| self.docs.partition_point(|d| d.at > b));
        let hi = after.map_or(self.docs.len(), |a| self.docs.partition_point(|d| d.at >= a));
        lo..hi.max(lo)
    }

    fn people_of(&self, npubs: &[String]) -> Vec<u32> {
        npubs.iter().filter_map(|n| self.people.iter().position(|p| **p == **n).map(|i| i as u32)).collect()
    }

    fn chats_of(&self, ids: &[String]) -> Vec<u32> {
        ids.iter().filter_map(|c| self.chats.iter().position(|x| **x == **c).map(|i| i as u32)).collect()
    }

    /// Who wrote in `chats` (every chat when empty), newest writer first, with when this
    /// account last mentioned each of them anywhere. One pass over the docs.
    pub fn activity(&self, chats: &[String]) -> Vec<Activity> {
        let want = self.chats_of(chats);
        if !chats.is_empty() && want.is_empty() {
            return Vec::new();
        }
        let mut seen: Vec<(u64, u32, u64)> = vec![(0, 0, 0); self.people.len()];
        for d in &self.docs {
            if d.mine {
                for &m in d.mentions.iter() {
                    let slot = &mut seen[m as usize].2;
                    *slot = (*slot).max(d.at);
                }
            }
            if d.author == NO_ONE || d.mine || !(want.is_empty() || want.contains(&d.chat)) {
                continue;
            }
            let slot = &mut seen[d.author as usize];
            slot.0 = slot.0.max(d.at);
            slot.1 += 1;
        }
        let mut out: Vec<Activity> = seen
            .into_iter()
            .enumerate()
            .filter(|(_, s)| s.1 > 0 || s.2 > 0)
            .map(|(i, (wrote, messages, mentioned))| Activity { npub: self.people[i].to_string(), wrote, messages, mentioned })
            .collect();
        out.sort_by_key(|a| std::cmp::Reverse(a.wrote.max(a.mentioned)));
        out
    }

    /// How many messages passing `filter` (its time bounds aside) fall in each span between
    /// consecutive `bounds` (ascending ms): `bounds.len() - 1` counts.
    pub fn histogram(&self, filter: &Filter, bounds: &[u64]) -> Vec<u32> {
        let mut out = vec![0u32; bounds.len().saturating_sub(1)];
        let (Some(&first), Some(&last)) = (bounds.first(), bounds.last()) else { return out };
        let Some(passes) = self.passes(filter) else { return out };
        for d in &self.docs[self.window(Some(first), Some(last.saturating_sub(1)))] {
            if d.at < first || d.at >= last || !passes(d) {
                continue;
            }
            let slot = bounds.partition_point(|&b| b <= d.at) - 1;
            out[slot] += 1;
        }
        out
    }

    /// A doc test for `filter` without its time bounds, or `None` when nothing can pass.
    fn passes<'a>(&'a self, filter: &'a Filter) -> Option<impl Fn(&Doc) -> bool + 'a> {
        let chats = self.chats_of(&filter.chats);
        let from = self.people_of(&filter.from);
        let mentions = self.people_of(&filter.mentions);
        if !filter.chats.is_empty() && chats.is_empty()
            || !filter.from.is_empty() && from.is_empty() && !filter.from_me
            || !filter.mentions.is_empty() && mentions.is_empty()
        {
            return None;
        }
        let anyone = filter.from.is_empty() && !filter.from_me;
        Some(move |d: &Doc| {
            (chats.is_empty() || chats.contains(&d.chat))
                && (anyone || filter.from_me && d.mine || from.contains(&d.author))
                && (mentions.is_empty() || d.mentions.iter().any(|m| mentions.contains(m)))
                && d.has.contains(filter.has)
        })
    }

    /// Messages holding every term and passing `filter`. A query with no terms lists every
    /// message the filter passes.
    pub fn search(&self, query: &Query, filter: &Filter, limit: usize) -> Found {
        let mut found = Found::default();
        if query.is_empty() && filter.is_empty() {
            return found;
        }
        let Some(passes) = self.passes(filter) else { return found };
        let span = self.window(filter.after, filter.before);
        let passes = |d: &Doc| passes(d) && filter.after.is_none_or(|a| d.at >= a) && filter.before.is_none_or(|b| d.at <= b);
        let narrow = !filter.chats.is_empty() || !filter.from.is_empty() || span.len() < self.docs.len() / 4;
        // Matches as doc indices, newest first; hits are built only for those listed.
        let mut matched: Vec<u32> = Vec::new();
        let mut note = |ix: usize| {
            found.total += 1;
            if filter.oldest || matched.len() < limit {
                matched.push(ix as u32);
            }
        };
        let hay = self.folded.as_bytes();
        match query.terms.split_first() {
            None => {
                for (ix, d) in self.docs[span.clone()].iter().enumerate() {
                    if passes(d) {
                        note(span.start + ix);
                    }
                }
            }
            // Few docs to look at: test each one rather than scanning the whole buffer.
            Some(_) if narrow => {
                let finders: Vec<memmem::Finder> = query.terms.iter().map(|t| memmem::Finder::new(t.as_bytes())).collect();
                for (ix, d) in self.docs[span.clone()].iter().enumerate() {
                    if passes(d) {
                        let body = &hay[d.folded.start as usize..d.folded.end as usize];
                        if finders.iter().all(|f| f.find(body).is_some()) {
                            note(span.start + ix);
                        }
                    }
                }
            }
            Some((lead, rest)) => {
                let finders: Vec<memmem::Finder> = rest.iter().map(|t| memmem::Finder::new(t.as_bytes())).collect();
                let lead = memmem::Finder::new(lead.as_bytes());
                let docs = &self.docs[span.clone()];
                let (Some(first), Some(last)) = (docs.first(), docs.last()) else { return found };
                let stop = last.folded.end as usize;
                let mut cursor = first.folded.start as usize;
                let mut doc_ix = 0usize;
                while cursor < stop {
                    let Some(pos) = lead.find(&hay[cursor..stop]).map(|p| p + cursor) else { break };
                    // Docs are laid out in order, so the owner is at or after the last one found.
                    doc_ix += docs[doc_ix..].partition_point(|d| (d.folded.end as usize) < pos);
                    let Some(doc) = docs.get(doc_ix) else { break };
                    cursor = doc.folded.end as usize + 1;
                    let body = &hay[doc.folded.start as usize..doc.folded.end as usize];
                    if passes(doc) && finders.iter().all(|f| f.find(body).is_some()) {
                        note(span.start + doc_ix);
                    }
                    doc_ix += 1;
                }
            }
        }
        if filter.oldest {
            let skip = matched.len().saturating_sub(limit);
            matched.drain(..skip);
            matched.reverse();
        }
        found.hits = matched.into_iter().map(|ix| self.hit(ix, query)).collect();
        found
    }

    /// The message `doc` names, as written.
    pub fn source(&self, doc: u32) -> Option<Source<'_>> {
        let d = self.docs.get(doc as usize)?;
        let body = &self.text[d.text.start as usize..d.body as usize];
        Some(match d.look.as_deref() {
            Some(l) => Source { text: l.written.as_deref().unwrap_or(body), emoji: &l.emoji, spans: &l.spans },
            None => Source { text: body, emoji: &[], spans: &[] },
        })
    }

    fn hit(&self, ix: u32, query: &Query) -> Hit {
        let doc = &self.docs[ix as usize];
        let text = &self.text[doc.text.start as usize..doc.text.end as usize];
        let (snippet, marks) = snippet(text, &query.terms, 60);
        Hit {
            doc: ix,
            id: self.id_of(doc),
            chat: self.chats[doc.chat as usize].to_string(),
            author: (doc.author != NO_ONE).then(|| self.people[doc.author as usize].to_string()),
            mine: doc.mine,
            at: doc.at,
            has: doc.has,
            snippet,
            marks,
        }
    }
}

/// `text` cut to about `context` characters either side of its first match, whitespace runs
/// collapsed, with every term's occurrences marked in the result.
fn snippet(text: &str, terms: &[String], context: usize) -> (String, Vec<Range<usize>>) {
    let merged = marks(text, terms);
    let first = merged.first().map_or(0, |r| r.start);
    let start = back_chars(text, first, context);
    let end = merged.first().map_or(0, |r| r.end);
    let stop = fwd_chars(text, end, context * 2);

    let mut out = String::with_capacity(stop - start + 8);
    let mut marks = Vec::new();
    if start > 0 {
        out.push('…');
    }
    let mut open: Option<usize> = None;
    let mut spans = merged.iter().peekable();
    let mut space = false;
    for (i, ch) in text[start..stop].char_indices() {
        let at = start + i;
        while spans.peek().is_some_and(|s| s.end <= at) {
            let s = spans.next().unwrap();
            if let Some(o) = open.take() {
                marks.push(o..out.len());
            }
            let _ = s;
        }
        if open.is_none() && spans.peek().is_some_and(|s| s.start <= at) {
            if space {
                out.push(' ');
                space = false;
            }
            open = Some(out.len());
        }
        if ch.is_whitespace() {
            space = !out.is_empty() && !out.ends_with('…');
            continue;
        }
        if space {
            out.push(' ');
            space = false;
        }
        out.push(ch);
    }
    if let Some(o) = open.take() {
        marks.push(o..out.len());
    }
    if stop < text.len() {
        out.push('…');
    }
    (out, marks)
}

/// Every occurrence of each folded term in `text`, as byte ranges of `text`, overlaps merged.
pub fn marks(text: &str, terms: &[String]) -> Vec<Range<usize>> {
    let mut folded = String::with_capacity(text.len());
    let mut map = Vec::with_capacity(text.len() + 1);
    fold_into(text, &mut folded, Some(&mut map));
    let mut spans: Vec<Range<usize>> = Vec::new();
    for term in terms.iter().filter(|t| !t.is_empty()) {
        let mut from = 0;
        while let Some(at) = memmem::find(&folded.as_bytes()[from..], term.as_bytes()).map(|p| p + from) {
            let end = at + term.len();
            spans.push(map[at] as usize..source_end(&map, end, text));
            from = end;
        }
    }
    spans.sort_by_key(|r| (r.start, std::cmp::Reverse(r.end)));
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(spans.len());
    for s in spans {
        match merged.last_mut() {
            Some(last) if s.start <= last.end => last.end = last.end.max(s.end),
            _ => merged.push(s),
        }
    }
    merged
}

/// The source byte after folded byte `end - 1`: the end of the character it came from.
fn source_end(map: &[u32], end: usize, text: &str) -> usize {
    let src = map[end - 1] as usize;
    src + text[src..].chars().next().map_or(0, char::len_utf8)
}

fn back_chars(text: &str, from: usize, n: usize) -> usize {
    let head = &text[..from];
    let cut = head.char_indices().rev().nth(n.saturating_sub(1)).map_or(0, |(i, _)| i);
    if cut == 0 {
        return 0;
    }
    // Start on a word where one is near.
    let word = head[cut..].char_indices().find(|(_, c)| c.is_whitespace()).filter(|&(w, _)| w < 16);
    word.map_or(cut, |(w, c)| cut + w + c.len_utf8()).min(from)
}

fn fwd_chars(text: &str, from: usize, n: usize) -> usize {
    text[from..].char_indices().nth(n).map_or(text.len(), |(i, _)| from + i)
}

/// `text` with each mentioned npub (`@npub1…`, `nostr:npub1…` or bare) shown as `@name`,
/// so a search for the name finds the mention.
pub fn name_mentions(text: &str, name: impl Fn(&str) -> Option<String>) -> String {
    let mentions = crate::types::extract_mentions(text);
    if mentions.is_empty() {
        return text.to_string();
    }
    let base = text.as_ptr() as usize;
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for m in mentions {
        let mut start = m.as_ptr() as usize - base;
        let end = start + m.len();
        if text[..start].ends_with("nostr:") {
            start -= 6;
        }
        if text[..start].ends_with('@') {
            start -= 1;
        }
        if start < last {
            continue;
        }
        out.push_str(&text[last..start]);
        match name(m) {
            Some(n) => {
                out.push('@');
                out.push_str(&n);
            }
            None => out.push_str(&text[start..end]),
        }
        last = end;
    }
    out.push_str(&text[last..]);
    out
}

/// Every stored message's current text (edits applied), newest first, for the account the
/// caller is bound to. Banned authors' posts are left out, as the timeline leaves them out.
pub fn load() -> Result<Vec<Record>, String> {
    let mut out = Vec::new();
    load_into(&|_| {}, |r| out.push(r))?;
    Ok(out)
}

/// [`load`], handing each record to `sink` as it is opened rather than holding them all, and
/// telling `progress` how far it is, from 0 to 1.
pub fn load_into(progress: &dyn Fn(f32), mut sink: impl FnMut(Record)) -> Result<(), String> {
    use std::collections::HashMap;
    use crate::stored_event::event_kind;

    struct Row {
        id: String,
        kind: u16,
        chat: u32,
        content: String,
        reference: Option<String>,
        at: u64,
        received: u64,
        mine: bool,
        npub: Option<String>,
        emoji: Vec<crate::types::EmojiTag>,
        /// Color and time span tags, checked against the content once it is open.
        span_tags: Vec<Vec<String>>,
    }
    /// The share of the work reading rows takes; opening them is the rest.
    const READ: f32 = 0.5;

    progress(0.);
    let (rows, chats, communities, files) = {
        let conn = crate::db::get_db_connection_guard_static()?;
        let mut names: Vec<String> = Vec::new();
        let chats: HashMap<i64, u32> = conn
            .prepare("SELECT id, show(chat_identifier) FROM chats")
            .and_then(|mut s| {
                s.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))).map(|it| {
                    it.filter_map(Result::ok)
                        .map(|(id, name)| {
                            names.push(name);
                            (id, names.len() as u32 - 1)
                        })
                        .collect()
                })
            })
            .map_err(|e| format!("Failed to run search query: {e}"))?;
        let top: i64 = conn.query_row("SELECT IFNULL(MAX(rowid), 0) FROM events", [], |r| r.get(0)).unwrap_or(0);
        // A table scan in rowid order: progress is the rowid reached, and every row is read
        // anyway, so the kind index would only add lookups.
        let mut stmt = conn
            .prepare(
                "SELECT rowid, id, kind, chat_id, content, reference_id, created_at, received_at, show_tags(tags), mine, show(npub) \
                 FROM events NOT INDEXED WHERE kind IN (?1, ?2, ?3, ?4)",
            )
            .map_err(|e| format!("Failed to prepare search query: {e}"))?;
        let styled = ["emoji", crate::text_color::TAG, crate::text_time::TAG].map(|n| format!("[\"{n}\""));
        let mut tick = 0u32;
        let mut rows: Vec<Row> = stmt
            .query_map(
                rusqlite::params![
                    event_kind::CHAT_MESSAGE as i32,
                    event_kind::PRIVATE_DIRECT_MESSAGE as i32,
                    event_kind::FILE_ATTACHMENT as i32,
                    event_kind::MESSAGE_EDIT as i32,
                ],
                |r| {
                    tick += 1;
                    if tick % 2048 == 0 && top > 0 {
                        progress(READ * (r.get::<_, i64>(0)? as f32 / top as f32).min(1.));
                    }
                    let tags: String = r.get(8)?;
                    let secs = r.get::<_, i64>(6)? as u64;
                    // Only the few rows naming emoji or spans pay for parsing their tags.
                    let parsed: Vec<Vec<String>> = if styled.iter().any(|n| tags.contains(n.as_str())) {
                        serde_json::from_str(&tags).unwrap_or_default()
                    } else {
                        Vec::new()
                    };
                    let emoji = crate::types::EmojiTag::extract_from_stored(&parsed);
                    let span_tags = parsed
                        .into_iter()
                        .filter(|t| matches!(t.first().map(String::as_str), Some(crate::text_color::TAG | crate::text_time::TAG)))
                        .collect();
                    let chat_id: i64 = r.get(3)?;
                    Ok(Row {
                        id: r.get::<_, Packed>(1)?.0,
                        kind: r.get::<_, i32>(2)? as u16,
                        chat: chats.get(&chat_id).copied().unwrap_or(u32::MAX),
                        content: r.get::<_, Packed>(4)?.0,
                        reference: r.get::<_, Option<Packed>>(5)?.map(|p| p.0),
                        at: secs * 1000 + ms_of(&tags),
                        received: r.get::<_, Option<i64>>(7)?.unwrap_or(0) as u64,
                        mine: r.get::<_, i32>(9)? != 0,
                        npub: r.get(10)?,
                        emoji,
                        span_tags,
                    })
                },
            )
            .map_err(|e| format!("Failed to run search query: {e}"))?
            .filter_map(Result::ok)
            .filter(|r| r.chat != u32::MAX)
            .collect();
        rows.sort_unstable_by(|a, b| (b.at, b.received).cmp(&(a.at, a.received)));
        let communities: HashMap<String, String> = conn
            .prepare("SELECT channel_id, community_id FROM community_channels")
            .and_then(|mut s| {
                s.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
                    .map(|it| it.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        let files: Vec<(String, String, String)> = conn
            .prepare("SELECT unpack(event_id), extension, unpack(name) FROM attachments ORDER BY event_id, att_index")
            .and_then(|mut s| {
                s.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
                    .map(|it| it.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        (rows, names, communities, files)
    };
    progress(READ);

    let mut banned: HashMap<&str, std::collections::HashSet<String>> = HashMap::new();
    for community in communities.values() {
        banned.entry(community.as_str()).or_insert_with(|| {
            use nostr_sdk::prelude::ToBech32;
            crate::db::community::banned_set(community)
                .iter()
                .filter_map(|b| nostr_sdk::prelude::PublicKey::from_slice(b).ok()?.to_bech32().ok())
                .collect()
        });
    }
    let community_of: Vec<Option<&str>> = chats.iter().map(|c| communities.get(c).map(String::as_str)).collect();

    crate::crypto::open_batch(|at_rest| {
        let mut by_event: HashMap<String, Vec<(String, String)>> = HashMap::new();
        for (event, ext, name) in files {
            by_event.entry(event).or_default().push((ext, at_rest.open_or_keep(name)));
        }
        // Newest edit per message: rows arrive newest first, so the first seen wins.
        let mut edits: HashMap<String, (String, Vec<crate::types::EmojiTag>, Vec<Vec<String>>)> = HashMap::new();
        for row in rows.iter().filter(|r| r.kind == event_kind::MESSAGE_EDIT) {
            let Some(target) = &row.reference else { continue };
            if !edits.contains_key(target) {
                if let Ok(text) = at_rest.open(row.content.clone()) {
                    edits.insert(target.clone(), (text, row.emoji.clone(), row.span_tags.clone()));
                }
            }
        }
        let total = rows.len().max(1) as f32;
        for (i, row) in rows.into_iter().enumerate() {
            if i % 2048 == 0 {
                progress(READ + (1. - READ) * i as f32 / total);
            }
            if row.kind == event_kind::MESSAGE_EDIT {
                continue;
            }
            let is_banned = match (&row.npub, community_of[row.chat as usize]) {
                (Some(author), Some(community)) => banned.get(community).is_some_and(|b| b.contains(author)),
                _ => false,
            };
            if is_banned {
                continue;
            }
            let files = by_event.remove(&row.id).unwrap_or_default();
            let (text, emoji, span_tags) = match edits.remove(&row.id) {
                Some(edited) => edited,
                // A file event's content is its URL, not words.
                None if row.kind == event_kind::FILE_ATTACHMENT => Default::default(),
                None => match at_rest.open(row.content) {
                    Ok(t) => (t, row.emoji, row.span_tags),
                    Err(_) => continue,
                },
            };
            let spans = if span_tags.is_empty() { Vec::new() } else { crate::text_spans::from_stored(&span_tags, &text) };
            sink(Record { chat: chats[row.chat as usize].clone(), id: row.id, author: row.npub, mine: row.mine, at: row.at, text, files, emoji, spans });
        }
        progress(1.);
        Ok(())
    })
}

fn ms_of(tags: &str) -> u64 {
    // `["ms","123"]` without parsing every row's whole tag list.
    let Some(at) = tags.find("[\"ms\",\"") else { return 0 };
    let digits = &tags[at + 7..];
    digits[..digits.find('"').unwrap_or(0)].parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snippet_start_after_multibyte_whitespace() {
        let text = format!("{}{}needle tail", "x".repeat(58), "\u{3000}\u{a0}");
        let (out, marks) = snippet(&text, &["needle".to_string()], 60);
        assert!(out.contains("needle"));
        assert_eq!(&out[marks[0].clone()], "needle");
        let lead = format!("{}\u{3000}needle", "é".repeat(70));
        let (out, _) = snippet(&lead, &["needle".to_string()], 60);
        assert!(out.contains("needle"));
    }

    fn rec(chat: &str, id: &str, author: Option<&str>, mine: bool, at: u64, text: &str) -> Record {
        Record { chat: chat.into(), id: id.into(), author: author.map(Into::into), mine, at, text: text.into(), ..Default::default() }
    }

    fn add(c: &mut Corpus, r: Record) {
        let shown = r.text.clone();
        c.push(&r, &shown);
    }

    fn corpus() -> Corpus {
        let mut c = Corpus::new();
        add(&mut c, rec("npub1a", "m4", Some("npub1a"), false, 4000, "Café at nine? Bring the BLUEPRINTS https://x.io"));
        add(&mut c, rec("chan", "m3", Some("npub1b"), false, 3000, "the blueprints are in the shared folder"));
        add(&mut c, rec("npub1a", "m2", None, true, 2000, "see you at the café"));
        add(&mut c, rec("chan", "m1", Some("npub1c"), false, 1000, "東京で会いましょう"));
        let mut pic = rec("chan", "m0", Some("npub1b"), false, 500, "");
        pic.files.push(("png".into(), "harbour.png".into()));
        add(&mut c, pic);
        c
    }

    fn find(c: &Corpus, q: &str) -> Found {
        c.search(&Query::parse(q), &Filter::default(), 10)
    }

    fn ids(f: &Found) -> Vec<&str> {
        f.hits.iter().map(|h| h.id.as_str()).collect()
    }

    #[test]
    fn folds_case_and_accents() {
        let c = corpus();
        assert_eq!(ids(&find(&c, "CAFE")), ["m4", "m2"]);
        assert_eq!(ids(&find(&c, "blueprints")), ["m4", "m3"]);
    }

    #[test]
    fn cjk_folds_width_but_keeps_kana_voicing() {
        assert_eq!(fold("ｉＰｈｏｎｅ　１５"), "iphone 15");
        assert_eq!(fold("がっこう"), "がっこう");
        assert_ne!(fold("がいこく"), fold("かいこく"));
        assert_eq!(fold("東京タワー"), "東京タワー");
        let mut c = Corpus::new();
        add(&mut c, rec("chan", "j1", Some("npub1b"), false, 1000, "新しいｉＰｈｏｎｅを買った"));
        add(&mut c, rec("chan", "j2", Some("npub1b"), false, 2000, "我们明天去北京"));
        assert_eq!(ids(&find(&c, "iphone")), ["j1"]);
        assert_eq!(ids(&find(&c, "新しい")), ["j1"]);
        assert_eq!(ids(&find(&c, "北京")), ["j2"]);
        assert!(find(&c, "新しぃ").hits.is_empty());
    }

    #[test]
    fn every_term_must_match_in_any_order() {
        let c = corpus();
        assert_eq!(ids(&find(&c, "folder blueprints")), ["m3"]);
        assert!(find(&c, "folder café").hits.is_empty());
    }

    #[test]
    fn a_hit_names_its_source() {
        let mut c = corpus();
        let mut styled = rec("chan", "m5", Some("npub1b"), false, 5000, "  rainbow :grin: here ");
        styled.emoji.push(crate::types::EmojiTag { shortcode: "grin".into(), url: "https://x.io/g.png".into() });
        styled.spans.push(crate::text_spans::TextSpan::Color(crate::text_color::ColorSpan {
            from: 2,
            to: 9,
            effect: crate::text_color::Effect::Rainbow,
            colors: Vec::new(),
        }));
        add(&mut c, styled);
        let hit = &find(&c, "rainbow").hits[0];
        let src = c.source(hit.doc).unwrap();
        assert_eq!((src.text, src.emoji.len(), src.spans.len()), ("  rainbow :grin: here ", 1, 1));
        let hit = &find(&c, "harbour").hits[0];
        let src = c.source(hit.doc).unwrap();
        assert_eq!((src.text, src.emoji.len()), ("", 0));
        let hit = &find(&c, "folder").hits[0];
        assert_eq!(c.source(hit.doc).unwrap().text, "the blueprints are in the shared folder");
    }

    #[test]
    fn marks_fold_and_merge() {
        let terms = vec!["cafe".to_string(), "fe a".to_string()];
        assert_eq!(marks("Café at nine, CAFE", &terms), [0..7, 15..19]);
        assert!(marks("nothing", &["".to_string()]).is_empty());
    }

    #[test]
    fn phrases_stay_whole() {
        let c = corpus();
        assert_eq!(ids(&find(&c, "\"at the\"")), ["m2"]);
        assert_eq!(ids(&find(&c, "at the")), ["m4", "m2"]);
    }

    #[test]
    fn cjk_matches_without_word_breaks() {
        let c = corpus();
        assert_eq!(ids(&find(&c, "会い")), ["m1"]);
    }

    fn chat(id: &str) -> Filter {
        Filter { chats: vec![id.into()], ..Default::default() }
    }

    #[test]
    fn scope_and_limit() {
        let c = corpus();
        assert_eq!(ids(&c.search(&Query::parse("the"), &chat("chan"), 10)), ["m3"]);
        let f = c.search(&Query::parse("e"), &Filter::default(), 2);
        assert_eq!(ids(&f), ["m4", "m3"]);
        assert_eq!(f.total, 3);
        assert!(c.search(&Query::parse("the"), &chat("nowhere"), 10).hits.is_empty());
    }

    #[test]
    fn oldest_first_keeps_the_oldest() {
        let c = corpus();
        let f = c.search(&Query::parse("e"), &Filter { oldest: true, ..Default::default() }, 2);
        assert_eq!(ids(&f), ["m2", "m3"]);
        assert_eq!(f.total, 3);
    }

    #[test]
    fn filters_alone_list_messages() {
        let c = corpus();
        let from = Filter { from: vec!["npub1b".into()], ..Default::default() };
        assert_eq!(ids(&c.search(&Query::parse(""), &from, 10)), ["m3", "m0"]);
        let me = Filter { from_me: true, ..Default::default() };
        assert_eq!(ids(&c.search(&Query::parse("cafe"), &me, 10)), ["m2"]);
        let image = Filter { has: Has::IMAGE, ..Default::default() };
        assert_eq!(ids(&c.search(&Query::parse(""), &image, 10)), ["m0"]);
        let link = Filter { has: Has::LINK, ..Default::default() };
        assert_eq!(ids(&c.search(&Query::parse(""), &link, 10)), ["m4"]);
        let span = Filter { after: Some(1000), before: Some(3000), ..Default::default() };
        assert_eq!(ids(&c.search(&Query::parse(""), &span, 10)), ["m3", "m2", "m1"]);
    }

    #[test]
    fn file_names_are_searchable() {
        let c = corpus();
        assert_eq!(ids(&find(&c, "harbour")), ["m0"]);
    }

    #[test]
    fn mentions_filter_and_names() {
        let npub = "npub1sg6plzptd64u62a878hep2kev88swjh3tw00gjsfl8f237lmu63q0uf63m";
        let mut c = Corpus::new();
        let r = rec("chan", "a", Some("npub1x"), false, 2, &format!("ping @{npub} about lunch"));
        let shown = name_mentions(&r.text, |n| (n == npub).then(|| "Alice".to_string()));
        assert_eq!(shown, "ping @Alice about lunch");
        c.push(&r, &shown);
        add(&mut c, rec("chan", "b", Some("npub1x"), false, 1, "lunch?"));
        let f = Filter { mentions: vec![npub.into()], ..Default::default() };
        assert_eq!(ids(&c.search(&Query::parse("lunch"), &f, 10)), ["a"]);
        assert_eq!(ids(&find(&c, "alice")), ["a"]);
    }

    #[test]
    fn no_match_across_messages() {
        let mut c = Corpus::new();
        add(&mut c, rec("x", "a", None, true, 2, "end"));
        add(&mut c, rec("x", "b", None, true, 1, "start"));
        assert!(find(&c, "endstart").hits.is_empty());
        assert!(find(&c, "dst").hits.is_empty());
    }

    #[test]
    fn marks_point_at_the_original_text() {
        let c = corpus();
        let hit = &find(&c, "cafe blueprints").hits[0];
        let marked: Vec<&str> = hit.marks.iter().map(|r| &hit.snippet[r.clone()]).collect();
        assert_eq!(marked, ["Café", "BLUEPRINTS"]);
    }

    #[test]
    fn long_text_is_cut_around_the_match() {
        let mut c = Corpus::new();
        let long = format!("{} needle {}", "lorem ipsum ".repeat(40), "dolor sit ".repeat(40));
        add(&mut c, rec("x", "a", None, true, 1, &long));
        let hit = &find(&c, "needle").hits[0];
        assert!(hit.snippet.starts_with('…') && hit.snippet.ends_with('…'), "{}", hit.snippet);
        assert!(hit.snippet.chars().count() < 200);
        assert_eq!(&hit.snippet[hit.marks[0].clone()], "needle");
    }

    #[test]
    fn whitespace_collapses_in_snippets() {
        let mut c = Corpus::new();
        add(&mut c, rec("x", "a", None, true, 1, "line one\n\n  line   two"));
        let hit = &find(&c, "two").hits[0];
        assert_eq!(hit.snippet, "line one line two");
        assert_eq!(&hit.snippet[hit.marks[0].clone()], "two");
    }

    #[test]
    fn blank_queries_find_nothing() {
        let c = corpus();
        assert!(Query::parse("   ").is_empty());
        assert!(Query::parse("\"\"").is_empty());
        assert_eq!(find(&c, ""), Found::default());
    }

    #[test]
    fn ids_and_authors_come_back_as_pushed() {
        let hex = "ab".repeat(32);
        let mut c = Corpus::new();
        add(&mut c, rec("chan", &hex, Some("npub1b"), false, 3, "hex id"));
        add(&mut c, rec("chan", &"AB".repeat(32), Some("npub1b"), false, 2, "upper id"));
        add(&mut c, rec("chan", "short", None, true, 1, "odd id"));
        c.shrink();
        let f = find(&c, "id");
        assert_eq!(ids(&f), [hex.as_str(), &"AB".repeat(32), "short"]);
        assert_eq!(f.hits[0].author.as_deref(), Some("npub1b"));
        assert_eq!(f.hits[2].author, None);
        // Building on after a shrink still interns.
        add(&mut c, rec("chan", "late", Some("npub1b"), false, 0, "late id"));
        let from = Filter { from: vec!["npub1b".into()], ..Default::default() };
        assert_eq!(ids(&c.search(&Query::parse("id"), &from, 10)).len(), 3);
    }

    #[test]
    fn time_bounds_bisect_and_still_scan_unsorted() {
        let c = corpus();
        let span = Filter { after: Some(1000), before: Some(3000), ..Default::default() };
        assert_eq!(ids(&c.search(&Query::parse("the"), &span, 10)), ["m3", "m2"]);
        let mut u = Corpus::new();
        add(&mut u, rec("x", "a", None, true, 1000, "the one"));
        add(&mut u, rec("x", "b", None, true, 5000, "the two"));
        assert!(!u.sorted);
        let span = Filter { after: Some(4000), ..Default::default() };
        assert_eq!(ids(&u.search(&Query::parse("the"), &span, 10)), ["b"]);
    }

    #[test]
    fn activity_ranks_writers_and_my_mentions() {
        let npub = "npub1sg6plzptd64u62a878hep2kev88swjh3tw00gjsfl8f237lmu63q0uf63m";
        let mut c = corpus();
        add(&mut c, rec("chan", "m9", None, true, 100, &format!("hey @{npub}")));
        let all = c.activity(&[]);
        let who: Vec<(&str, u64, u32, u64)> = all.iter().map(|a| (a.npub.as_str(), a.wrote, a.messages, a.mentioned)).collect();
        assert_eq!(who, [("npub1a", 4000, 1, 0), ("npub1b", 3000, 2, 0), ("npub1c", 1000, 1, 0), (npub, 0, 0, 100)]);
        let dm: Vec<String> = c.activity(&["npub1a".into()]).into_iter().filter(|a| a.messages > 0).map(|a| a.npub).collect();
        assert_eq!(dm, ["npub1a"]);
        assert!(c.activity(&["nowhere".into()]).is_empty());
    }

    #[test]
    fn histogram_counts_per_span_under_the_filter() {
        let c = corpus();
        assert_eq!(c.histogram(&Filter::default(), &[0, 1000, 3000, 5000]), [1, 2, 2]);
        let chan = Filter { chats: vec!["chan".into()], after: Some(4000), ..Default::default() };
        assert_eq!(c.histogram(&chan, &[0, 1000, 3000, 5000]), [1, 1, 1]);
        assert_eq!(c.histogram(&Filter::default(), &[7]), Vec::<u32>::new());
    }

    #[test]
    fn ms_tag_is_read() {
        assert_eq!(ms_of(r#"[["p","x"],["ms","417"]]"#), 417);
        assert_eq!(ms_of("[]"), 0);
    }
}

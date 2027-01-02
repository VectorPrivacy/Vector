//! Message markdown, as `js/markdown.js` configures Marked: GFM with single newlines as breaks,
//! `||spoilers||`, `-# subtext`, `-`/`*` lists only, strict blockquotes, no setext headings,
//! no images, no autolinked bare text beyond Vector's own linkify, and only http(s)/mailto
//! links whose text doesn't claim another site.

use std::collections::HashSet;
use std::rc::Rc;

use gpui::{FontWeight, Hsla, SharedString};
use pulldown_cmark::{Alignment, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd, TextMergeStream};
use unicode_segmentation::UnicodeSegmentation;

use crate::emoji;
use crate::inline::{Atom, Kind, Look};
use crate::maths::Typeset;
use vector_maths::delimit;

pub const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo" // i18n-exempt: font name
} else if cfg!(target_os = "windows") {
    "Consolas" // i18n-exempt: font name
} else if cfg!(target_os = "android") {
    "Droid Sans Mono" // i18n-exempt: font name
} else {
    "DejaVu Sans Mono" // i18n-exempt: font name
};

/// First code point of the markers standing in for spoilers and shrugs while Marked's grammar
/// parses around them (Supplementary Private Use Area-A: never typed).
const MARK: u32 = 0xF8000;

#[derive(Clone, Copy, PartialEq)]
pub enum ParaKind {
    Text,
    Heading(u8),
    Sub,
}

#[derive(Clone)]
pub struct Para {
    pub atoms: Rc<[Atom]>,
    pub base: Look,
    pub kind: ParaKind,
}

#[derive(Clone)]
pub enum Block {
    Para(Para),
    Code {
        lang: SharedString,
        text: SharedString,
    },
    Quote(Vec<Block>),
    List {
        start: Option<u64>,
        items: Vec<Vec<Block>>,
    },
    Rule,
    Table {
        align: Vec<Alignment>,
        head: Vec<Para>,
        rows: Vec<Vec<Para>>,
    },
}

/// What the text is set in, and what has been revealed.
pub struct Ctx<'a> {
    pub base: Look,
    pub revealed: &'a HashSet<u32>,
    /// NIP-30 custom emoji: what a `:shortcode:` draws as, when the message names it.
    pub custom: Option<&'a dyn Fn(&str, f32) -> Option<crate::media::Custom>>,
    /// Unix seconds, for times shown relative to now.
    pub now: f64,
    /// A tagged npub's name; `None` leaves npubs as text.
    pub mention: Option<&'a dyn Fn(&str) -> String>,
    /// `@everyone` and the Roles that may show as chips, with each Role's colour.
    pub tags: &'a [(String, Option<u32>)],
    /// Streamer Mode: text with hidden people's npubs and nprofiles masked, when any are.
    pub mask: Option<&'a dyn Fn(&str) -> Option<String>>,
    /// Colour spans, indexed by the sentinels `textcolor::mark` put in the source.
    pub colors: &'a [vector_core::text_color::ColorSpan],
    /// A Vector link as the pill naming its place; `None` leaves them as links.
    pub go: Option<&'a dyn Fn(&str, &Look) -> Option<std::rc::Rc<crate::inline::Pill>>>,
}

/// Colour painting state: pass one counts each span's glyphs, pass two paints them.
#[derive(Default)]
struct Tc {
    active: Vec<usize>,
    seen: usize,
    first: std::collections::HashMap<usize, usize>,
    last: std::collections::HashMap<usize, usize>,
    painting: HashSet<usize>,
    palettes: Option<std::collections::HashMap<usize, crate::textcolor::Palette>>,
    glyph: usize,
}

enum Swap {
    Spoiler(String),
    Shrug,
    Time(i64, char),
    /// A formula and the source it came from.
    Maths(Typeset, String),
    /// Source that reads as maths but doesn't typeset: shown as written.
    Raw(String),
}

/// Source lines rewritten so CommonMark reads them as Marked's configuration does, with
/// spoilers and shrugs swapped for markers. Returns the chunks (`true` = a subtext line).
fn prepare(src: &str, swaps: &mut Vec<Swap>) -> Vec<(bool, String)> {
    let mut chunks: Vec<(bool, String)> = Vec::new();
    let mut fence: Option<String> = None;
    let mut prev_blank = true;
    let mut prev_quote = false;
    let mut lines = src.split('\n').peekable();
    while let Some(line) = lines.next() {
        let joined = match fence {
            None => gather_display(line, &mut lines),
            Some(_) => None,
        };
        let line = joined.as_deref().unwrap_or(line);
        let trimmed = line.trim_start_matches(' ');
        let indent = line.len() - trimmed.len();
        if let Some(f) = &fence {
            if trimmed.starts_with(f.as_str()) && indent <= 3 {
                fence = None;
            }
            push_line(&mut chunks, false, line.to_string());
            continue;
        }
        if indent <= 3 && (trimmed.starts_with("```") || trimmed.starts_with("~~~")) {
            let ch = trimmed.chars().next().unwrap();
            fence = Some(trimmed.chars().take_while(|&c| c == ch).collect());
            push_line(&mut chunks, false, line.to_string());
            prev_blank = false;
            prev_quote = false;
            continue;
        }
        let hoisted = (indent <= 3).then(|| hoist(trimmed)).flatten().map(|h| format!("{}{h}", &line[..indent]));
        let line = hoisted.as_deref().unwrap_or(line);
        let trimmed = line.trim_start_matches(' ');
        let blank = trimmed.trim().is_empty();
        if let Some(rest) = line.strip_prefix("-# ") {
            chunks.push((true, swap_inline(rest, swaps)));
            prev_blank = true;
            prev_quote = false;
            continue;
        }
        let mut out = String::new();
        let quote = indent <= 3 && trimmed.starts_with('>');
        // Strict blockquotes: a line without `>` ends the quote.
        if prev_quote && !quote && !blank {
            out.push('\n');
        }
        let body = trimmed.trim_end();
        if indent <= 3 && !prev_blank && !body.is_empty() {
            if body.chars().all(|c| c == '=') {
                // Not a setext heading: literal text.
                out.push_str(&" ".repeat(indent));
                out.push('\\');
                out.push_str(trimmed);
                push_line(&mut chunks, false, out);
                prev_blank = false;
                prev_quote = false;
                continue;
            }
            if body.chars().all(|c| c == '-') {
                if body.len() >= 3 {
                    // A divider under text, not a heading.
                    out.push('\n');
                    out.push_str(line);
                } else {
                    out.push_str(&" ".repeat(indent));
                    out.push('\\');
                    out.push_str(trimmed);
                }
                push_line(&mut chunks, false, out);
                prev_blank = false;
                prev_quote = false;
                continue;
            }
        }
        // Only `-` and `*` open a list.
        if indent <= 3 && (trimmed.starts_with("+ ") || trimmed == "+") {
            out.push_str(&" ".repeat(indent));
            out.push('\\');
            out.push_str(&swap_inline(trimmed, swaps));
        } else {
            out.push_str(&swap_inline(line, swaps));
        }
        push_line(&mut chunks, false, out);
        prev_blank = blank;
        prev_quote = quote;
    }
    chunks
}

/// A line that is one spoiler opening on a block marker (`||> words||`), with the marker
/// moved outside it (`> ||words||`).
fn hoist(line: &str) -> Option<String> {
    let inner = line.trim_end().strip_prefix("||")?;
    let end = spoiler_end(inner)?;
    if &inner[end..] != "||" {
        return None;
    }
    let body = &inner[..end];
    let hashes = body.bytes().take_while(|&b| b == b'#').count();
    let marker = match body.as_bytes().first()? {
        b'>' => 1,
        b'#' if hashes <= 6 && body[hashes..].starts_with(' ') => hashes + 1,
        b'-' if body.starts_with("-# ") => 3,
        b'-' | b'*' if body[1..].starts_with(' ') => 2,
        _ => return None,
    };
    let words = body[marker..].trim_start();
    (!words.is_empty()).then(|| format!("{} ||{words}||", body[..marker].trim_end()))
}

/// A `$$` left open on its line, joined with the lines up to the one that closes it, so the
/// formula is read whole. A blank line, or too much of it, means it never was one.
fn gather_display<'a>(line: &'a str, rest: &mut std::iter::Peekable<std::str::Split<'a, char>>) -> Option<String> {
    if line.matches("$$").count() % 2 == 0 || line.contains('`') || line.trim_start().starts_with("~~~") {
        return None;
    }
    let quoted = line.trim_start().starts_with('>');
    let mut ahead = rest.clone();
    let mut joined = line.to_string();
    let mut taken = 0;
    for next in ahead.by_ref() {
        let next = if quoted { next.trim_start().trim_start_matches('>') } else { next };
        taken += 1;
        if next.trim().is_empty() || joined.len() + next.len() > vector_maths::MAX_SOURCE {
            return None;
        }
        joined.push('\n');
        joined.push_str(next);
        if next.contains("$$") {
            rest.nth(taken - 1);
            return Some(joined);
        }
    }
    None
}

fn push_line(chunks: &mut Vec<(bool, String)>, sub: bool, line: String) {
    match chunks.last_mut() {
        Some((false, s)) if !sub => {
            s.push('\n');
            s.push_str(&line);
        }
        _ => chunks.push((sub, line)),
    }
}

fn marker(i: usize) -> char {
    char::from_u32(MARK + i as u32).unwrap_or('\u{fffd}')
}

/// Where a spoiler's words stop: the first `|` outside a formula, whose bars are its own.
fn spoiler_end(inner: &str) -> Option<usize> {
    let mut i = 0;
    let mut before = Some('|');
    while i < inner.len() {
        let rest = &inner[i..];
        if rest.starts_with(['$', '\\'])
            && let Some(f) = delimit::formula(rest, before)
        {
            i += f.len;
            before = Some('$');
            continue;
        }
        let c = rest.chars().next()?;
        if c == '|' {
            return Some(i);
        }
        before = Some(c);
        i += c.len_utf8();
    }
    None
}

/// Colour edges are not part of the formula they fall in.
fn typeset(body: &str, display: bool) -> Option<Typeset> {
    if body.contains(crate::textcolor::is_sentinel) {
        Typeset::new(&body.replace(crate::textcolor::is_sentinel, ""), display)
    } else {
        Typeset::new(body, display)
    }
}

/// Spoilers, shrugs, times and formulas outside code spans become markers.
fn swap_inline(line: &str, swaps: &mut Vec<Swap>) -> String {
    let mut out = String::with_capacity(line.len());
    let b = line.as_bytes();
    let mut i = 0;
    while i < line.len() {
        if b[i] == b'`' {
            let run = b[i..].iter().take_while(|&&c| c == b'`').count();
            let ticks = &line[i..i + run];
            if let Some(close) = find_run(&line[i + run..], ticks) {
                let end = i + run + close + run;
                out.push_str(&line[i..end]);
                i = end;
            } else {
                out.push_str(ticks);
                i += run;
            }
            continue;
        }
        let rest = &line[i..];
        // A link's `$`, `_`, `*` and `~` belong to its address.
        if let Some(end) = url_run(rest) {
            let url = mask_url(&rest[..end], &out);
            out.push_str(&url);
            i += end;
            continue;
        }
        if matches!(b[i], b'$' | b'\\')
            && let Some(found) = delimit::formula(rest, line[..i].chars().next_back())
        {
            let formulas = swaps.iter().filter(|s| matches!(s, Swap::Maths(..))).count();
            let typeset = (formulas < crate::maths::MAX_PER_MESSAGE as usize).then(|| typeset(found.body, found.display)).flatten();
            if typeset.is_some() || delimit::looks_like_maths(found.body) {
                out.push(marker(swaps.len()));
                let source = rest[..found.len].to_string();
                swaps.push(match typeset {
                    Some(t) => Swap::Maths(t, source),
                    None => Swap::Raw(source),
                });
                i += found.len;
                continue;
            }
        }
        if b[i] == b'\\' && matches!(b.get(i + 1), Some(b'$' | b'\\')) {
            out.push_str(&rest[..2]);
            i += 2;
            continue;
        }
        if let Some(inner) = rest.strip_prefix("||") {
            if let Some(end) = spoiler_end(inner) {
                if end > 0 && inner[end..].starts_with("||") {
                    let words = swap_inline(&inner[..end], swaps);
                    out.push(marker(swaps.len()));
                    swaps.push(Swap::Spoiler(words));
                    i += 2 + end + 2;
                    continue;
                }
            }
        }
        if let Some((len, unix, style)) = crate::texttime::code_at(rest) {
            out.push(marker(swaps.len()));
            swaps.push(Swap::Time(unix, style));
            i += len;
            continue;
        }
        if let Some(len) = tilde_shortcode(rest) {
            out.extend(rest[..len].chars().map(|c| if c == '~' { TILDE } else { c }));
            i += len;
            continue;
        }
        for shrug in ["¯\\\\_(ツ)_/¯", "¯\\_(ツ)_/¯"] {
            if rest.starts_with(shrug) {
                out.push(marker(swaps.len()));
                swaps.push(Swap::Shrug);
                i += shrug.len();
                break;
            }
        }
        if i < line.len() && line[i..].as_ptr() == rest.as_ptr() {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// A pack emoji's disambiguating `~` (`:love~2:`) and a URL's `~` ride through markdown as
/// this, not strikethrough; its `_` and `*` likewise, not emphasis.
const TILDE: char = '\u{F0220}';
const UNDERSCORE: char = '\u{F0221}';
const STAR: char = '\u{F0222}';

/// The length of the http(s) address opening `s`, up to where markup or space ends it.
fn url_run(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    let scheme = |p: &str| b.get(..p.len()).is_some_and(|h| h.eq_ignore_ascii_case(p.as_bytes()));
    (scheme("http://") || scheme("https://"))
        .then(|| s.find(|c: char| c.is_whitespace() || matches!(c, '<' | '`' | '|')).unwrap_or(s.len()))
}

/// `url` with its delimiters hidden from markdown. Those it ends on may close emphasis opened
/// `before` it, as may a `*` or `~` anywhere in it.
fn mask_url<'a>(url: &'a str, before: &str) -> std::borrow::Cow<'a, str> {
    let body = url.trim_end_matches(['_', '*', '~', '.', ',', ';', ':', '!', '?', ')', '"', '\'']).len();
    let (star, tilde) = (!before.contains('*'), !before.contains('~'));
    let mask = |c: char| match c {
        '_' => Some(UNDERSCORE),
        '*' if star => Some(STAR),
        '~' if tilde => Some(TILDE),
        _ => None,
    };
    if !url[..body].chars().any(|c| mask(c).is_some()) {
        return url.into();
    }
    let mut out: String = url[..body].chars().map(|c| mask(c).unwrap_or(c)).collect();
    out.push_str(&url[body..]);
    out.into()
}

/// [`mask_url`] over every address in `src`.
pub fn mask_urls(src: &str) -> std::borrow::Cow<'_, str> {
    let (mut out, mut kept, mut from) = (String::new(), 0, 0);
    while let Some(off) = src[from..].find(['h', 'H']) {
        let at = from + off;
        let Some(len) = url_run(&src[at..]) else {
            from = at + 1;
            continue;
        };
        out.push_str(&src[kept..at]);
        let line = out.rfind('\n').map_or(0, |i| i + 1);
        let url = mask_url(&src[at..at + len], &out[line..]);
        out.push_str(&url);
        kept = at + len;
        from = kept;
    }
    if kept == 0 {
        return src.into();
    }
    out.push_str(&src[kept..]);
    out.into()
}

/// The length of a `:name~n:` shortcode opening `s`.
fn tilde_shortcode(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    if b.first() != Some(&b':') {
        return None;
    }
    let word = |c: &u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-');
    let mut i = 1;
    let mut parts = 0;
    loop {
        let n = b[i..].iter().take_while(|c| word(c)).count();
        if n == 0 {
            return None;
        }
        i += n;
        parts += 1;
        match b.get(i) {
            Some(b'~') => i += 1,
            Some(b':') if parts > 1 => return Some(i + 1),
            _ => return None,
        }
    }
}

fn unmask(t: &str) -> std::borrow::Cow<'_, str> {
    let real = |c: char| match c {
        TILDE => '~',
        UNDERSCORE => '_',
        STAR => '*',
        c => c,
    };
    if t.contains([TILDE, UNDERSCORE, STAR]) { t.chars().map(real).collect::<String>().into() } else { t.into() }
}

/// Where a backtick run exactly `ticks` long next starts.
fn find_run(s: &str, ticks: &str) -> Option<usize> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'`' {
            let run = b[i..].iter().take_while(|&&c| c == b'`').count();
            if run == ticks.len() {
                return Some(i);
            }
            i += run;
        } else {
            i += 1;
        }
    }
    None
}

/// Where inline content goes while it is being collected.
#[derive(Default, Clone)]
struct Flags {
    bold: u32,
    italic: u32,
    strike: u32,
    underline: u32,
    small: u32,
    sub: u32,
    sup: u32,
    link: Vec<Option<SharedString>>,
    image: Option<(String, String)>,
}

enum Frame {
    Root(Vec<Block>),
    Quote(Vec<Block>),
    List {
        start: Option<u64>,
        items: Vec<Vec<Block>>,
    },
    Item(Vec<Block>),
    Table {
        align: Vec<Alignment>,
        head: Vec<Para>,
        rows: Vec<Vec<Para>>,
        row: Vec<Para>,
        in_head: bool,
    },
}

impl Frame {
    fn blocks(&mut self) -> Option<&mut Vec<Block>> {
        match self {
            Frame::Root(b) | Frame::Quote(b) | Frame::Item(b) => Some(b),
            _ => None,
        }
    }
}

/// Nesting deeper than any message means to: every level is a frame here and a box on screen,
/// so a few bytes of `> > > …` would otherwise run the stack out.
const MAX_NEST: usize = 32;

struct Builder<'a> {
    ctx: &'a Ctx<'a>,
    swaps: &'a [Swap],
    stack: Vec<Frame>,
    atoms: Vec<Atom>,
    para: Option<ParaKind>,
    flags: Flags,
    code: Option<(SharedString, String)>,
    quote_depth: u32,
    /// Quotes, lists and items opened past [`MAX_NEST`], whose content joins the deepest kept.
    beyond: u32,
    spoilers: u32,
    /// Reading a spoiler's words: no block may open and no pill may stand under its cover.
    covering: bool,
    /// Runs before this one are never added to.
    floor: usize,
    tc: Option<Tc>,
    /// Inside a `<details>`: the spoiler its body shows as, once its summary closed.
    details: Option<Option<u32>>,
}

/// The block tags the desktop lets through (`safeHtmlTags`): their text shows, the tags don't.
const BLOCK_TAGS: &[&str] = &[
    "details", "summary", "div", "p", "blockquote", "pre", "h1", "h2", "h3", "h4", "h5", "h6", "hr", "ol", "ul", "li", "table", "tbody", "thead", "tr", "td", "th",
];

impl Builder<'_> {
    /// The block's own look, before inline styling.
    fn block_look(&self, kind: ParaKind) -> Look {
        let mut l = self.ctx.base.clone();
        if self.quote_depth > 0 {
            l.color = gpui::white().opacity(0.8);
            l.italic = true;
        }
        match kind {
            ParaKind::Text => {}
            ParaKind::Heading(n) => {
                let f = [2.0, 1.5, 1.17, 1.0, 0.83, 0.67][(n as usize).clamp(1, 6) - 1];
                l.size *= f;
                l.line_height = l.size * 1.2;
                l.weight = FontWeight::BOLD;
            }
            ParaKind::Sub => {
                l.size *= 0.8;
                l.line_height = l.size * 1.4;
                l.color = l.color.opacity(l.color.a * 0.7);
            }
        }
        l
    }

    fn look(&self) -> Look {
        let mut l = self.block_look(self.para.unwrap_or(ParaKind::Text));
        if self.flags.bold > 0 {
            l.weight = FontWeight::BOLD;
        }
        if self.flags.italic > 0 {
            l.italic = true;
            l.color = l.color.opacity(l.color.a * 0.7);
        }
        if self.flags.strike > 0 {
            l.strike = true;
        }
        if self.flags.underline > 0 {
            l.underline = true;
        }
        if self.flags.small > 0 {
            l.size *= 0.85;
        }
        // `<sub>` and `<sup>` as a browser draws them: smaller, off the baseline.
        if self.flags.sub + self.flags.sup > 0 {
            let full = l.size;
            l.size *= 0.75;
            l.rise = if self.flags.sup > 0 { full * 0.35 } else { -full * 0.2 };
        }
        l
    }

    fn link(&self) -> Option<SharedString> {
        self.flags.link.last().cloned().flatten()
    }

    fn open_para(&mut self, kind: ParaKind) {
        self.flush_para();
        self.para = Some(kind);
    }

    /// Text outside a paragraph (a tight list item, a table cell) opens one.
    fn ensure_para(&mut self) {
        if self.para.is_none() {
            self.para = Some(ParaKind::Text);
        }
    }

    fn flush_para(&mut self) {
        let Some(kind) = self.para.take() else { return };
        let atoms = std::mem::take(&mut self.atoms);
        self.floor = 0;
        if atoms.is_empty() {
            return;
        }
        let base = self.block_look(kind);
        let para = Para {
            atoms: atoms.into(),
            base,
            kind,
        };
        match self.stack.last_mut() {
            Some(Frame::Table { row, .. }) => row.push(para),
            Some(f) => {
                if let Some(blocks) = f.blocks() {
                    blocks.push(Block::Para(para));
                }
            }
            None => {}
        }
    }

    fn push_block(&mut self, b: Block) {
        self.flush_para();
        if let Some(blocks) = self.stack.last_mut().and_then(Frame::blocks) {
            blocks.push(b);
        }
    }

    fn text(&mut self, t: &str) {
        if let Some((_, alt)) = &mut self.flags.image {
            alt.push_str(t);
            return;
        }
        self.ensure_para();
        let mut rest = t;
        while !rest.is_empty() {
            let at = rest
                .char_indices()
                .find(|(_, c)| (*c as u32) >= MARK && (*c as u32) < MARK + self.swaps.len() as u32);
            let Some((i, ch)) = at else {
                self.prose(rest);
                break;
            };
            self.prose(&rest[..i]);
            match &self.swaps[(ch as u32 - MARK) as usize] {
                Swap::Shrug => self.styled("¯\\_(ツ)_/¯", Kind::Plain),
                &Swap::Time(unix, style) => {
                    if style == 'R' {
                        gpui::keyed_for(crate::texttime::relative_holds(unix, self.ctx.now));
                    }
                    let text = crate::texttime::format(unix, style, self.ctx.now);
                    let hint = crate::texttime::hint(unix, style, self.ctx.now);
                    self.styled(&text, Kind::Time(hint.into()));
                }
                Swap::Raw(source) => self.styled(source, Kind::Plain),
                Swap::Maths(typeset, source) => {
                    let kind = match self.link() {
                        Some(url) => Kind::Link(url),
                        None => Kind::Plain,
                    };
                    self.maths(typeset.clone(), source, kind);
                    if source.starts_with("$$") || source.starts_with("\\[") {
                        rest = rest[i + ch.len_utf8()..].trim_start();
                        continue;
                    }
                }
                Swap::Spoiler(s) => {
                    let s = s.clone();
                    self.spoiled(&s);
                }
            }
            rest = &rest[i + ch.len_utf8()..];
        }
    }

    /// `t` with each spoiler marker as its words: what a link's label claims to a reader.
    fn uncovered<'t>(&self, t: &'t str) -> std::borrow::Cow<'t, str> {
        let held = |c: char| match self.swaps.get((c as u32).checked_sub(MARK)? as usize)? {
            Swap::Spoiler(words) => Some(words.as_str()),
            _ => None,
        };
        if !t.chars().any(|c| held(c).is_some()) {
            return t.into();
        }
        t.chars().map(|c| held(c).map_or_else(|| c.to_string(), str::to_string)).collect::<String>().into()
    }

    /// A spoiler's words, read as markdown like any other, then put under one cover.
    fn spoiled(&mut self, s: &str) {
        let id = self.spoilers;
        self.spoilers += 1;
        let start = self.atoms.len();
        if s.trim().is_empty() {
            self.floor = start;
            self.styled(s, Kind::Plain);
        } else {
            let flags = self.flags.clone();
            let (floor, covering) = (self.floor, self.covering);
            (self.floor, self.covering) = (start, true);
            // A leading word keeps the parser inside a paragraph, whatever the words open with.
            let text = format!("{LEAD}{s}");
            let mut first = true;
            let events = TextMergeStream::new(Parser::new_ext(&text, OPTIONS)).filter_map(|ev| match ev {
                Event::Start(Tag::Paragraph) | Event::End(TagEnd::Paragraph) => None,
                Event::Text(t) if std::mem::take(&mut first) => Some(Event::Text(t.strip_prefix(LEAD).unwrap_or(&t).to_string().into())),
                ev => Some(ev),
            });
            feed(self, events);
            // A tag left open ends with the cover.
            self.flags = flags;
            (self.floor, self.covering) = (floor, covering);
        }
        self.cover(start, id);
        self.floor = self.atoms.len();
    }

    /// Every run from `start` on goes under spoiler `id`, keeping its own look.
    fn cover(&mut self, start: usize, id: u32) {
        let revealed = self.ctx.revealed.contains(&id);
        let spoil = |kind: &Kind| Kind::Spoiler {
            id,
            revealed,
            under: (*kind != Kind::Plain).then(|| Box::new(kind.clone())),
        };
        for atom in self.atoms.iter_mut().skip(start) {
            match atom {
                Atom::Text { kind, .. } => *kind = spoil(kind),
                Atom::Image { veil, .. } => *veil = Some((id, revealed)),
                Atom::Maths(run) => {
                    let run = std::rc::Rc::make_mut(run);
                    run.kind = spoil(&run.kind);
                }
                _ => {}
            }
        }
    }

    /// A formula's runs as atoms, painted by any colour span it sits in or holds.
    fn maths(&mut self, typeset: Typeset, source: &str, kind: Kind) {
        let mut look = self.look();
        if matches!(kind, Kind::Link(_)) {
            look.color = crate::theme::c(crate::theme::PRIMARY);
        }
        // Edges inside the formula colour all of it: it can't be cut at one.
        let edges: Vec<_> = source.chars().filter_map(crate::textcolor::edge).collect();
        if let Some(tc) = &mut self.tc {
            tc.active.extend(edges.iter().filter_map(|e| match e {
                crate::textcolor::Edge::Open(n) => Some(*n),
                crate::textcolor::Edge::Shut(_) => None,
            }));
        }
        let colors = self.maths_colors(typeset.glyphs(), &kind);
        if let Some(tc) = &mut self.tc {
            for e in &edges {
                if let crate::textcolor::Edge::Shut(n) = e
                    && let Some(k) = tc.active.iter().rposition(|x| x == n)
                {
                    tc.active.remove(k);
                }
            }
        }
        let source = source.replace(crate::textcolor::is_sentinel, "");
        self.atoms.extend(typeset.atoms(&source, &look, &kind, colors.as_deref()));
    }

    /// `painted` for a formula of `glyphs` glyphs, each taking its place in the span.
    fn maths_colors(&mut self, glyphs: usize, kind: &Kind) -> Option<Vec<Hsla>> {
        let tc = self.tc.as_mut()?;
        let top = *tc.active.iter().max().filter(|_| *kind == Kind::Plain)?;
        let Some(palettes) = &tc.palettes else {
            for &i in &tc.active {
                tc.first.entry(i).or_insert(tc.seen);
            }
            tc.seen += glyphs;
            for &i in &tc.active {
                tc.last.insert(i, tc.seen);
            }
            tc.painting.insert(top);
            return None;
        };
        let start = tc.first.get(&top).copied().unwrap_or(0);
        let from = tc.glyph;
        tc.glyph += glyphs;
        let palette = palettes.get(&top)?;
        Some((from..from + glyphs).map(|g| palette.at(g.saturating_sub(start))).collect())
    }

    /// Markers that landed in code, back as the source they stood for.
    fn restored<'t>(&self, t: &'t str) -> std::borrow::Cow<'t, str> {
        let held = |c: char| {
            let i = (c as u32).checked_sub(MARK)? as usize;
            match self.swaps.get(i)? {
                Swap::Maths(_, source) | Swap::Raw(source) => Some(source.as_str()),
                _ => None,
            }
        };
        if !t.chars().any(|c| held(c).is_some()) {
            return t.into();
        }
        t.chars().map(|c| held(c).map_or_else(|| c.to_string(), str::to_string)).collect::<String>().into()
    }

    /// Plain prose: bare http(s) URLs become links (`linkifyUrls`).
    fn prose(&mut self, t: &str) {
        if t.is_empty() {
            return;
        }
        let go = self.ctx.go.filter(|_| !self.covering);
        if let Some(url) = self.link() {
            if let Some(pill) = go.and_then(|go| go(&url, &self.look())) {
                let dup = matches!(self.atoms.last(), Some(Atom::Pill(p)) if matches!(&p.target, crate::inline::Target::Link(u) if *u == url));
                if !dup {
                    self.atoms.push(Atom::Pill(pill));
                }
                return;
            }
            let bare = |u: &str| u.trim().trim_end_matches('/').to_string();
            let kind = if bare(t) == bare(&url) || !url.starts_with("http") {
                Kind::Link(url)
            } else {
                let shown = self.ctx.mask.and_then(|m| m(&url)).unwrap_or_else(|| url.to_string());
                let tip = match shown.char_indices().nth(140) {
                    Some((i, _)) => format!("{}…", &shown[..i]),
                    None => shown,
                };
                Kind::LinkTip(url, tip.into())
            };
            self.emoji_text(t, kind);
            return;
        }
        let mut last = 0;
        let mut spans = find_urls(t);
        if go.is_some() {
            let mut from = 0;
            while let Some(off) = t[from..].find("vector://") {
                let start = from + off;
                let end = start + t[start..].find(char::is_whitespace).unwrap_or(t.len() - start);
                let end = start + t[start..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')']).len();
                spans.push((start, end));
                from = end.max(start + 9);
            }
            spans.sort();
        }
        for (start, end) in spans {
            if start < last {
                continue;
            }
            if let Some(pill) = go.and_then(|go| go(&t[start..end], &self.look())) {
                self.tagged(&t[last..start]);
                self.atoms.push(Atom::Pill(pill));
                last = end;
                continue;
            }
            if !t[start..end].starts_with("http") {
                continue;
            }
            self.tagged(&t[last..start]);
            match profile_link(&t[start..end]).filter(|_| self.ctx.mention.is_some()) {
                Some(npub) => self.pill(npub),
                None => {
                    let clean = crate::untrack::shown(&t[start..end]);
                    self.styled(&glued(&clean), Kind::Link(clean.into()));
                }
            }
            last = end;
        }
        self.tagged(&t[last..]);
    }

    /// Text with each tagged npub as a pill: `renderMentions` with `allowBare`.
    fn tagged(&mut self, t: &str) {
        if self.ctx.mention.is_none() {
            return self.emoji_text(t, Kind::Plain);
        }
        let mut last = 0;
        for (start, end, npub) in find_npubs(t) {
            self.role_tagged(&t[last..start]);
            self.pill(npub);
            last = end;
        }
        self.role_tagged(&t[last..]);
    }

    /// `@everyone` and Role names as chips, longest name first.
    fn role_tagged(&mut self, t: &str) {
        let tags = self.ctx.tags;
        if tags.is_empty() {
            return self.emoji_text(t, Kind::Plain);
        }
        let mut last = 0;
        let mut i = 0;
        while let Some(off) = t[i..].find('@') {
            let at = i + off;
            let rest = &t[at + 1..];
            let hit = tags
                .iter()
                .filter(|(name, _)| {
                    rest.starts_with(name.as_str())
                        && !rest[name.len()..].chars().next().is_some_and(|c| c.is_alphanumeric() || c == '_')
                })
                .max_by_key(|(name, _)| name.len());
            match hit {
                Some((name, color)) => {
                    self.emoji_text(&t[last..at], Kind::Plain);
                    let end = at + 1 + name.len();
                    self.styled(&t[at..end], Kind::Tag(*color));
                    last = end;
                    i = end;
                }
                None => i = at + 1,
            }
        }
        self.emoji_text(&t[last..], Kind::Plain);
    }

    fn pill(&mut self, npub: &str) {
        let Some(name) = self.ctx.mention else { return };
        let text = format!("@{}", name(npub));
        self.styled(&text, Kind::Mention(npub.to_string().into()));
    }

    /// Text with its `:shortcode:`s swapped for the custom emoji the message carries.
    fn emoji_text(&mut self, t: &str, kind: Kind) {
        let masked = self.ctx.mask.and_then(|m| m(t));
        let t = masked.as_deref().unwrap_or(t);
        let Some(custom) = self.ctx.custom else {
            return self.twemoji_text(t, kind);
        };
        let mut last = 0;
        for (start, end) in shortcodes(t) {
            let code = &t[start + 1..end - 1];
            let size = self.look().size;
            let pt = crate::media::text_box(size * 1.15);
            let Some(c) = custom(code, pt) else { continue };
            match c {
                crate::media::Custom::Missing(why) => {
                    self.twemoji_text(&t[last..start], kind.clone());
                    self.missing_emoji(&t[start..end], &why);
                }
                crate::media::Custom::Ready(image) => {
                    self.twemoji_text(&t[last..start], kind.clone());
                    // Grown or shrunk to whole device pixels about its centre.
                    self.atoms.push(Atom::Image {
                        src: image.into(),
                        size: pt,
                        drop: size * 0.2 + (pt - size * 1.15) / 2., tip: None,
                        alt: t[start..end].to_string().into(),
                        emoji: true, veil: None,
                    });
                }
                crate::media::Custom::Pending => {
                    self.twemoji_text(&t[last..start], kind.clone());
                    self.atoms.push(Atom::Gap(pt));
                }
            }
            last = end;
        }
        self.twemoji_text(&t[last..], kind);
    }

    /// `.emoji-unavailable`: the `:shortcode:` itself, dimmed, telling why when clicked.
    fn missing_emoji(&mut self, code: &str, why: &str) {
        let mut look = self.look();
        look.color.a *= 0.6;
        look.underline = true;
        self.atoms.push(Atom::Text {
            text: code.to_string().into(),
            look,
            kind: crate::inline::Kind::Action(format!("{}{why}", crate::inline::EMOJI_MISSING).into()),
        });
    }

    /// Text with its emoji swapped for twemoji images.
    fn twemoji_text(&mut self, t: &str, kind: Kind) {
        let t = &*emoji::plain_text_symbols(t);
        let mut run_start = 0;
        for (i, g) in t.grapheme_indices(true) {
            if let Some(src) = emoji::twemoji(g) {
                self.styled(&t[run_start..i], kind.clone());
                let size = self.look().size;
                self.atoms.push(Atom::Image {
                    src: src.into(),
                    size: size * crate::timeline::EMOJI_EM,
                    drop: size * 0.2, tip: None,
                    alt: g.to_string().into(),
                    emoji: true, veil: None,
                });
                run_start = i + g.len();
            }
        }
        self.styled(&t[run_start..], kind);
    }

    fn styled(&mut self, t: &str, kind: Kind) {
        if self.tc.is_none() {
            return self.styled_as(t, kind, None);
        }
        let mut rest = t;
        loop {
            let at = rest.char_indices().find_map(|(i, c)| crate::textcolor::edge(c).map(|e| (i, c.len_utf8(), e)));
            let chunk = at.as_ref().map_or(rest, |&(i, ..)| &rest[..i]);
            self.painted(chunk, kind.clone());
            let Some((i, len, e)) = at else { break };
            let tc = self.tc.as_mut().expect("tc");
            match e {
                crate::textcolor::Edge::Open(n) => tc.active.push(n),
                crate::textcolor::Edge::Shut(n) => {
                    if let Some(k) = tc.active.iter().rposition(|&x| x == n) {
                        tc.active.remove(k);
                    }
                }
            }
            rest = &rest[i + len..];
        }
    }

    /// `tcPaint`: plain text under a span gets the top span's colour per glyph; an outer
    /// gradient flows on under an inner span.
    fn painted(&mut self, t: &str, kind: Kind) {
        if t.is_empty() {
            return;
        }
        let tc = self.tc.as_mut().expect("tc");
        let Some(&top) = tc.active.iter().max().filter(|_| kind == Kind::Plain) else {
            return self.styled_as(t, kind, None);
        };
        let shows = |g: &str| !g.chars().all(char::is_whitespace);
        let Some(palettes) = &tc.palettes else {
            for &i in &tc.active {
                tc.first.entry(i).or_insert(tc.seen);
            }
            tc.seen += t.graphemes(true).filter(|g| shows(g)).count();
            for &i in &tc.active {
                tc.last.insert(i, tc.seen);
            }
            tc.painting.insert(top);
            return self.styled_as(t, kind, None);
        };
        let Some(palette) = palettes.get(&top) else {
            tc.glyph += t.graphemes(true).filter(|g| shows(g)).count();
            return self.styled_as(t, kind, None);
        };
        let start = tc.first.get(&top).copied().unwrap_or(0);
        let mut colors = Vec::new();
        let mut run = None;
        for g in t.graphemes(true) {
            if shows(g) {
                run = Some(palette.at(tc.glyph.saturating_sub(start)));
                tc.glyph += 1;
            }
            colors.push((g, run));
        }
        for (g, c) in colors {
            self.styled_as(g, kind.clone(), c);
        }
    }

    fn styled_as(&mut self, t: &str, kind: Kind, paint: Option<Hsla>) {
        if t.is_empty() {
            return;
        }
        let mut look = self.look();
        if let Some(c) = paint {
            look.color = Hsla { a: look.color.a, ..c };
        }
        match kind {
            Kind::Link(_) | Kind::LinkTip(..) => {
                look.color = crate::theme::c(crate::theme::PRIMARY);
                if look.weight < gpui::FontWeight::MEDIUM {
                    look.weight = gpui::FontWeight::MEDIUM;
                }
                // Paper writes mint in black, so a link needs another mark.
                look.underline |= crate::theme::on_paper();
            }
            Kind::Mention(_) | Kind::Tag(None) => {
                look.color = crate::theme::c(crate::theme::PRIMARY);
                look.weight = gpui::FontWeight::MEDIUM;
            }
            Kind::Tag(Some(color)) => {
                look.color = crate::theme::c(color);
                look.weight = gpui::FontWeight::MEDIUM;
            }
            _ => {}
        }
        // Merge into the previous run when nothing differs.
        if let Some(Atom::Text {
            text,
            look: l,
            kind: k,
        }) = self.atoms.get_mut(self.floor..).and_then(<[Atom]>::last_mut)
        {
            if *l == look && *k == kind && !matches!(kind, Kind::Code | Kind::Mention(_) | Kind::Tag(_)) {
                *text = format!("{text}{t}").into();
                return;
            }
        }
        self.atoms.push(Atom::Text {
            text: t.to_string().into(),
            look,
            kind,
        });
    }

    fn code_span(&mut self, t: &str) {
        self.ensure_para();
        let mut look = self.look();
        look.family = MONO.into();
        look.size *= 0.9;
        look.line_height = look.size * 1.4;
        self.atoms.push(Atom::Text {
            text: t.replace('\n', " ").into(),
            look,
            kind: Kind::Code,
        });
    }

    fn inline_html(&mut self, html: &str) {
        let tag = html.trim_start_matches('<').trim_start_matches('/');
        let name: String = tag
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        let closing = html.starts_with("</");
        let delta = |n: &mut u32| {
            if closing {
                *n = n.saturating_sub(1)
            } else {
                *n += 1
            }
        };
        match name.as_str() {
            "b" | "strong" => delta(&mut self.flags.bold),
            "i" | "em" => delta(&mut self.flags.italic),
            "s" | "del" => delta(&mut self.flags.strike),
            "br" => {
                self.ensure_para();
                self.atoms.push(Atom::Break);
            }
            "u" => delta(&mut self.flags.underline),
            "sub" => delta(&mut self.flags.sub),
            "sup" => delta(&mut self.flags.sup),
            "small" => delta(&mut self.flags.small),
            "span" | "abbr" | "code" => {}
            _ if BLOCK_TAGS.contains(&name.as_str()) && !self.covering => self.html_block(html),
            _ => self.text(html),
        }
    }

    /// Raw HTML, a chunk at a time: the safe tags the desktop passes through shape the text
    /// (a `<details>` body hidden behind a tap, as the closed element is), anything else stays
    /// literal, as the desktop escapes it.
    fn html_block(&mut self, html: &str) {
        let mut rest = html;
        while !rest.is_empty() {
            let Some(open) = rest.find('<') else {
                self.html_text(rest);
                break;
            };
            self.html_text(&rest[..open]);
            let Some(close) = rest[open..].find('>') else {
                self.html_text(&rest[open..]);
                break;
            };
            let tag = &rest[open..open + close + 1];
            rest = &rest[open + close + 1..];
            let closing = tag.starts_with("</");
            let name = tag.trim_start_matches('<').trim_start_matches('/');
            let name: String = name.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
            match name.as_str() {
                "details" if !closing => self.details = Some(None),
                "details" => self.details = None,
                "summary" if !closing => self.flags.bold += 1,
                "summary" => {
                    self.flags.bold = self.flags.bold.saturating_sub(1);
                    // The body after it is one spoiler: a tap shows it all.
                    if let Some(slot) = self.details.as_mut() {
                        let id = self.spoilers;
                        self.spoilers += 1;
                        *slot = Some(id);
                    }
                    self.html_break();
                }
                "br" => self.html_break(),
                "p" | "div" | "li" | "tr" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "blockquote" | "pre" if closing => self.html_break(),
                "b" | "strong" | "i" | "em" | "s" | "del" | "u" | "sub" | "sup" | "small" | "span" | "abbr" | "code" => self.inline_html(tag),
                n if BLOCK_TAGS.contains(&n) => {}
                _ => self.html_text(tag),
            }
        }
    }

    fn html_break(&mut self) {
        if self.para.is_some() && !matches!(self.atoms.last(), None | Some(Atom::Break)) {
            self.atoms.push(Atom::Break);
        }
    }

    /// Text inside raw HTML: its line breaks are the source's, not the reader's.
    fn html_text(&mut self, t: &str) {
        let t = t.trim_matches(|c: char| c == '\n' || c == '\r');
        if t.trim().is_empty() {
            return;
        }
        self.ensure_para();
        match self.details {
            Some(Some(id)) => {
                let start = self.atoms.len();
                self.floor = start;
                self.emoji_text(t, Kind::Plain);
                self.cover(start, id);
                self.floor = self.atoms.len();
            }
            _ => self.text(t),
        }
    }

    fn event(&mut self, ev: Event) {
        match ev {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(t) => {
                let t = unmask(&t);
                if self.code.is_some() {
                    let t = self.restored(&t).into_owned();
                    if let Some((_, code)) = &mut self.code {
                        code.push_str(&t);
                    }
                } else {
                    self.text(&t);
                }
            }
            Event::Code(t) => {
                let t = self.restored(&unmask(&t)).into_owned();
                self.code_span(&t)
            }
            Event::InlineHtml(h) => self.inline_html(&unmask(&h)),
            Event::Html(h) => self.html_block(&unmask(&h)),
            Event::SoftBreak | Event::HardBreak => {
                self.ensure_para();
                self.atoms.push(Atom::Break);
            }
            Event::Rule => self.push_block(Block::Rule),
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag) {
        if matches!(tag, Tag::BlockQuote(_) | Tag::List(_) | Tag::Item) && (self.beyond > 0 || self.stack.len() > MAX_NEST) {
            self.flush_para();
            self.beyond += 1;
            return;
        }
        match tag {
            Tag::Paragraph => self.open_para(ParaKind::Text),
            Tag::Heading { level, .. } => {
                let n = match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                };
                self.open_para(ParaKind::Heading(n));
            }
            Tag::BlockQuote(_) => {
                self.flush_para();
                self.quote_depth += 1;
                self.stack.push(Frame::Quote(Vec::new()));
            }
            Tag::CodeBlock(kind) => {
                self.flush_para();
                let lang = match kind {
                    CodeBlockKind::Fenced(info) => info
                        .split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_ascii_lowercase(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((lang.into(), String::new()));
            }
            Tag::List(start) => {
                self.flush_para();
                self.stack.push(Frame::List {
                    start,
                    items: Vec::new(),
                });
            }
            Tag::Item => {
                self.flush_para();
                self.stack.push(Frame::Item(Vec::new()));
            }
            Tag::Emphasis => self.flags.italic += 1,
            Tag::Strong => self.flags.bold += 1,
            Tag::Strikethrough => self.flags.strike += 1,
            Tag::Link { dest_url, .. } => self.flags.link.push(Some(unmask(&dest_url).into_owned().into())),
            Tag::Image { dest_url, .. } => {
                self.flags.image = Some((unmask(&dest_url).into_owned(), String::new()))
            }
            Tag::Table(align) => {
                self.flush_para();
                self.stack.push(Frame::Table {
                    align,
                    head: Vec::new(),
                    rows: Vec::new(),
                    row: Vec::new(),
                    in_head: false,
                });
            }
            Tag::TableHead => {
                if let Some(Frame::Table { in_head, .. }) = self.stack.last_mut() {
                    *in_head = true;
                }
            }
            Tag::TableCell => self.para = Some(ParaKind::Text),
            Tag::HtmlBlock => self.ensure_para(),
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        if matches!(tag, TagEnd::BlockQuote(_) | TagEnd::List(_) | TagEnd::Item) && self.beyond > 0 {
            self.flush_para();
            self.beyond -= 1;
            return;
        }
        match tag {
            TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::HtmlBlock => self.flush_para(),
            TagEnd::BlockQuote(_) => {
                self.flush_para();
                self.quote_depth -= 1;
                if let Some(Frame::Quote(blocks)) = self.stack.pop() {
                    self.push_block(Block::Quote(blocks));
                }
            }
            TagEnd::CodeBlock => {
                if let Some((lang, mut text)) = self.code.take() {
                    if text.ends_with('\n') {
                        text.pop();
                    }
                    self.push_block(Block::Code {
                        lang,
                        text: text.into(),
                    });
                }
            }
            TagEnd::Item => {
                self.flush_para();
                if let Some(Frame::Item(blocks)) = self.stack.pop() {
                    if let Some(Frame::List { items, .. }) = self.stack.last_mut() {
                        items.push(blocks);
                    }
                }
            }
            TagEnd::List(_) => {
                self.flush_para();
                if let Some(Frame::List { start, items }) = self.stack.pop() {
                    self.push_block(Block::List { start, items });
                }
            }
            TagEnd::Emphasis => self.flags.italic = self.flags.italic.saturating_sub(1),
            TagEnd::Strong => self.flags.bold = self.flags.bold.saturating_sub(1),
            TagEnd::Strikethrough => self.flags.strike = self.flags.strike.saturating_sub(1),
            TagEnd::Link => {
                self.flags.link.pop();
            }
            TagEnd::Image => {
                if let Some((url, alt)) = self.flags.image.take() {
                    self.text(&format!("![{alt}]({url})"));
                }
            }
            TagEnd::TableCell => {
                self.ensure_para();
                if self.atoms.is_empty() {
                    self.atoms.push(Atom::Text {
                        text: "".into(),
                        look: self.look(),
                        kind: Kind::Plain,
                    });
                }
                self.flush_para();
            }
            TagEnd::TableHead | TagEnd::TableRow => {
                if let Some(Frame::Table {
                    head,
                    rows,
                    row,
                    in_head,
                    ..
                }) = self.stack.last_mut()
                {
                    let cells = std::mem::take(row);
                    if *in_head {
                        *head = cells;
                        *in_head = false;
                    } else {
                        rows.push(cells);
                    }
                }
            }
            TagEnd::Table => {
                if let Some(Frame::Table {
                    align, head, rows, ..
                }) = self.stack.pop()
                {
                    self.push_block(Block::Table { align, head, rows });
                }
            }
            _ => {}
        }
    }
}

/// A markdown link renders as one only to http(s)/mailto, and only when its text claims no
/// other site (`mdLinkTextSpoofsHref`); otherwise its source shows.
fn link_allowed(text: &str, href: &str) -> bool {
    let lower = href.trim().to_ascii_lowercase();
    if !(lower.starts_with("http:") || lower.starts_with("https:") || lower.starts_with("mailto:"))
    {
        return false;
    }
    let actual = if lower.starts_with("mailto:") {
        lower[7..]
            .split(['?', '#'])
            .next()
            .and_then(|a| a.rsplit_once('@'))
            .map(|(_, d)| d.to_string())
    } else {
        host_of(&lower)
    };
    for frag in text.split(|c: char| c.is_whitespace() || "<>\"'()[]\\".contains(c)) {
        let f = frag.to_ascii_lowercase();
        let claimed = if f.starts_with("http://") || f.starts_with("https://") {
            host_of(&f)
        } else if f.starts_with("www.") || bare_domain(&f) {
            host_of(&format!("https://{f}"))
        } else {
            continue;
        };
        let (Some(c), Some(a)) = (claimed, actual.as_deref()) else {
            return false;
        };
        if !(c == a || c.ends_with(&format!(".{a}")) || a.ends_with(&format!(".{c}"))) {
            return false;
        }
    }
    true
}

const BARE_TLDS: &[&str] = &[
    "com",
    "net",
    "org",
    "io",
    "app",
    "dev",
    "co",
    "me",
    "ai",
    "gg",
    "xyz",
    "info",
    "to",
    "tv",
    "is",
    "fi",
    "de",
    "uk",
    "us",
    "ca",
    "au",
    "fr",
    "it",
    "nl",
    "es",
    "jp",
    "cn",
    "in",
    "br",
    "ch",
    "at",
    "se",
    "no",
    "dk",
    "pl",
    "eu",
    "online",
    "site",
    "store",
    "cash",
    "social",
    "chat",
    "link",
    "click",
    "download",
    "live",
    "news",
    "space",
    "world",
    "pro",
    "cloud",
    "tech",
    "money",
    "vip",
    "win",
    "top",
    "club",
    "zone",
    "fund",
    "gold",
    "trade",
    "page",
    "land",
    "life",
    "network",
    "digital",
    "finance",
    "exchange",
    "foundation",
];

fn bare_domain(f: &str) -> bool {
    let host = f.split(['/', ':']).next().unwrap_or("");
    let mut parts = host.rsplit('.');
    let Some(tld) = parts.next() else {
        return false;
    };
    parts.next().is_some_and(|p| !p.is_empty()) && BARE_TLDS.contains(&tld)
}

fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let host = rest.split(['/', '?', '#']).next()?;
    let host = host.rsplit_once('@').map_or(host, |(_, h)| h);
    let host = host.split(':').next()?.trim_end_matches('.');
    let host = host.strip_prefix("www.").unwrap_or(host);
    (!host.is_empty()).then(|| host.to_string())
}

/// Bare http(s) URLs (`linkifyUrls`): to whitespace or a delimiter, less trailing prose
/// punctuation and unbalanced closing parentheses.
/// Our own `vectorapp.io/profile/<npub>` link, which reads as a tag.
pub fn profile_link(url: &str) -> Option<&str> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let (host, path) = rest.split_at(rest.find('/')?);
    if !host.eq_ignore_ascii_case("vectorapp.io") || !path.get(..9).is_some_and(|p| p.eq_ignore_ascii_case("/profile/")) {
        return None;
    }
    let npub = path[9..].strip_suffix('/').unwrap_or(&path[9..]);
    (npub.len() == 63 && is_npub(&npub.to_ascii_lowercase())).then_some(npub)
}

fn is_npub(s: &str) -> bool {
    s.len() == 63 && s.starts_with("npub1") && s[5..].bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// Bare npubs, `@` or `nostr:` prefixed or not, that no word or `/` runs into: (start, end, npub).
pub fn find_npubs(t: &str) -> Vec<(usize, usize, &str)> {
    find_npubs_where(t, |c| c.is_ascii_alphanumeric() || c == '_' || c == '/')
}

/// As [`find_npubs`], with `stop` naming what may not run into one from the left.
pub fn find_npubs_where(t: &str, stop: impl Fn(char) -> bool) -> Vec<(usize, usize, &str)> {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(off) = t[from..].find("npub1") {
        let at = from + off;
        from = at + 5;
        let Some(npub) = t.get(at..at + 63).filter(|n| is_npub(n)) else { continue };
        if t[at + 63..].chars().next().is_some_and(word) {
            continue;
        }
        let clear = |i: usize| !t[..i].chars().next_back().is_some_and(&stop);
        let prefixed = if t[..at].ends_with("nostr:") {
            Some(at - 6)
        } else if t[..at].ends_with('@') {
            Some(at - 1)
        } else {
            None
        };
        let Some(start) = prefixed.filter(|&i| clear(i)).or_else(|| clear(at).then_some(at)) else {
            continue;
        };
        out.push((start, at + 63, npub));
        from = at + 63;
    }
    out
}

pub fn find_urls(t: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let lower = t.to_ascii_lowercase();
    let mut from = 0;
    while let Some(off) = lower[from..].find("http") {
        let start = from + off;
        let rest = &lower[start..];
        let scheme = if rest.starts_with("https://") {
            8
        } else if rest.starts_with("http://") {
            7
        } else {
            from = start + 4;
            continue;
        };
        let mut end = start
            + t[start..]
                .find(|c: char| c.is_whitespace() || "<>\"{}|\\^`[]".contains(c))
                .unwrap_or(t.len() - start);
        let trim = |end: &mut usize| {
            while *end > start && t[..*end].ends_with(['.', ',', ';', ':', '!', '?']) {
                *end -= 1;
            }
        };
        // Vector's own links hold no apostrophe, so one is the prose's: `<link>'s`.
        if ["vectorapp.io/", "www.vectorapp.io/", "web.vectorapp.io/"].iter().any(|h| rest[scheme..].starts_with(h))
            && let Some(cut) = t[start..end].find(['\'', '\u{2019}'])
        {
            end = start + cut;
        }
        trim(&mut end);
        let opens = t[start..end].matches('(').count();
        let mut closes = t[start..end].matches(')').count();
        let mut strips = 0;
        while strips < 8 && t[..end].ends_with(')') && closes > opens {
            end -= 1;
            trim(&mut end);
            closes -= 1;
            strips += 1;
        }
        if end > start + scheme {
            out.push((start, end));
        }
        from = end.max(start + scheme);
    }
    out
}

/// Parses a message's text into blocks.
/// Where `:shortcode:`s sit in `t` (`~` is the disambiguation separator); a clock's
/// `21:20:30` is not one.
pub fn shortcodes(t: &str) -> Vec<(usize, usize)> {
    let b = t.as_bytes();
    let ok = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'~' | b'-');
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b':' {
            i += 1;
            continue;
        }
        let len = b[i + 1..].iter().take_while(|c| ok(**c)).count();
        let end = i + 1 + len;
        if len == 0 || b.get(end) != Some(&b':') {
            i += 1;
            continue;
        }
        let digits = b[i + 1..end].iter().all(u8::is_ascii_digit);
        if digits && i > 0 && b[i - 1].is_ascii_digit() {
            i += 1;
            continue;
        }
        out.push((i, end + 1));
        i = end + 1;
    }
    out
}

/// Text that isn't markdown (a bio, a status) as `renderMentions(.., { allowBare })` leaves it:
/// npubs and our own profile links as pills, emoji and `:shortcode:`s drawn, lines kept. With
/// `ctx.go`, URLs are also links and Vector links pills, as in a message.
pub fn plain(src: &str, ctx: &Ctx) -> Vec<Atom> {
    let mut b = Builder {
        ctx,
        swaps: &[],
        stack: vec![Frame::Root(Vec::new())],
        atoms: Vec::new(),
        para: None,
        flags: Flags::default(),
        code: None,
        quote_depth: 0,
        beyond: 0,
        spoilers: 0,
        covering: false,
        floor: 0,
        details: None,
        tc: None,
    };
    for (i, line) in src.split('\n').enumerate() {
        if i > 0 {
            b.atoms.push(Atom::Break);
        }
        if ctx.go.is_some() {
            b.prose(line);
            continue;
        }
        let mut hits: Vec<(usize, usize, String)> = find_urls(line)
            .into_iter()
            .filter_map(|(a, e)| profile_link(&line[a..e]).map(|n| (a, e, n.to_ascii_lowercase())))
            .collect();
        for (a, e, n) in find_npubs(line) {
            if !hits.iter().any(|&(ha, he, _)| a < he && e > ha) {
                hits.push((a, e, n.to_string()));
            }
        }
        hits.sort_by_key(|h| h.0);
        let mut last = 0;
        for (a, e, npub) in hits {
            b.emoji_text(&line[last..a], Kind::Plain);
            if ctx.mention.is_some() {
                b.pill(&npub);
            } else {
                b.emoji_text(&line[a..e], Kind::Plain);
            }
            last = e;
        }
        b.emoji_text(&line[last..], Kind::Plain);
    }
    b.atoms
}

pub fn parse(src: &str, ctx: &Ctx) -> Vec<Block> {
    parse_timed(src, ctx).0
}

/// The blocks, and whether they show a time relative to `ctx.now`.
fn parse_timed(src: &str, ctx: &Ctx) -> (Vec<Block>, bool) {
    let began = web_time::Instant::now();
    let mut swaps = Vec::new();
    let chunks = prepare(src, &mut swaps);
    let timed = swaps.iter().any(|s| matches!(s, Swap::Time(..)));
    let builder = |tc| Builder {
        ctx,
        swaps: &swaps,
        stack: vec![Frame::Root(Vec::new())],
        atoms: Vec::new(),
        para: None,
        flags: Flags::default(),
        code: None,
        quote_depth: 0,
        beyond: 0,
        spoilers: 0,
        covering: false,
        floor: 0,
        details: None,
        tc,
    };
    let colored = !ctx.colors.is_empty() && src.chars().any(crate::textcolor::is_sentinel);
    let mut tc = None;
    if colored {
        let mut b = builder(Some(Tc::default()));
        run(&mut b, &chunks);
        let mut t = b.tc.take().unwrap_or_default();
        t.palettes = Some(
            t.painting
                .iter()
                .filter_map(|&i| {
                    let n = t.last.get(&i)? - t.first.get(&i)?;
                    Some((i, crate::textcolor::Palette::new(ctx.colors.get(i)?, n)))
                })
                .collect(),
        );
        t.active.clear();
        tc = Some(t);
    }
    let mut b = builder(tc);
    run(&mut b, &chunks);
    let blocks = match b.stack.into_iter().next() {
        Some(Frame::Root(blocks)) => blocks,
        _ => Vec::new(),
    };
    cache::parsed(began.elapsed());
    (blocks, timed)
}

/// Parsed messages kept for the chats opened most recently, so a row built again (a switch back,
/// a scroll, a redraw) costs a check of what its parse read rather than a parse.
pub mod cache {
    use super::{Block, Ctx, Look, parse_timed};
    use std::cell::{Cell, RefCell};
    use std::collections::HashMap;
    use std::rc::Rc;
    use std::time::Duration;

    /// Parsed blocks held across every chat; the least recently opened go first past it.
    pub const BUDGET: usize = 4 << 20;

    /// What a parse read beyond its text: each lookup's question and answer, asked again
    /// before the blocks are reused.
    #[derive(Default, PartialEq)]
    struct Read {
        mention: Vec<(Box<str>, String)>,
        mask: Vec<(Box<str>, Option<String>)>,
        custom: Vec<(Box<str>, f32, Custom)>,
        go: Vec<Box<str>>,
    }

    /// A custom emoji's state as far as drawing it goes: its picture by identity.
    #[derive(PartialEq)]
    enum Custom {
        None,
        Ready(usize),
        Pending,
        Missing(String),
    }

    impl From<&Option<crate::media::Custom>> for Custom {
        fn from(c: &Option<crate::media::Custom>) -> Self {
            match c {
                None => Custom::None,
                Some(crate::media::Custom::Ready(image)) => Custom::Ready(std::sync::Arc::as_ptr(image) as usize),
                Some(crate::media::Custom::Pending) => Custom::Pending,
                Some(crate::media::Custom::Missing(why)) => Custom::Missing(why.clone()),
            }
        }
    }

    struct Entry {
        src: Box<str>,
        base: Look,
        tags: Vec<(String, Option<u32>)>,
        revealed: Vec<u32>,
        theme: u32,
        read: Read,
        blocks: Vec<Block>,
        bytes: usize,
    }

    #[derive(Default)]
    struct Chat {
        used: u64,
        bytes: usize,
        messages: HashMap<Box<str>, Entry>,
    }

    #[derive(Default)]
    struct Cache {
        tick: u64,
        bytes: usize,
        chats: HashMap<Box<str>, Chat>,
    }

    thread_local! {
        static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
        static STATS: Cell<(u64, u64, Duration)> = const { Cell::new((0, 0, Duration::ZERO)) };
    }

    pub(super) fn parsed(took: Duration) {
        STATS.with(|s| {
            let (p, h, t) = s.get();
            s.set((p + 1, h, t + took));
        });
    }

    /// Parses since the last call, rows that reused a parse, the parses' time, and the bytes
    /// and chats held now.
    pub fn take() -> (u64, u64, Duration, usize, usize) {
        let (p, h, t) = STATS.with(|s| s.replace((0, 0, Duration::ZERO)));
        let (bytes, chats) = CACHE.with(|c| {
            let c = c.borrow();
            (c.bytes, c.chats.len())
        });
        (p, h, t, bytes, chats)
    }

    /// The bytes and chats the parse cache holds now.
    pub fn held() -> (usize, usize) {
        CACHE.with(|c| {
            let c = c.borrow();
            (c.bytes, c.chats.len())
        })
    }

    fn sorted(revealed: &std::collections::HashSet<u32>) -> Vec<u32> {
        let mut v: Vec<u32> = revealed.iter().copied().collect();
        v.sort_unstable();
        v
    }

    /// Whether `read`'s lookups still answer as they did.
    fn holds(read: &Read, ctx: &Ctx) -> bool {
        read.mention.iter().all(|(q, a)| ctx.mention.is_some_and(|f| f(q) == *a))
            && read.mask.iter().all(|(q, a)| ctx.mask.is_some_and(|f| f(q) == *a))
            && read.custom.iter().all(|(q, pt, a)| ctx.custom.is_some_and(|f| Custom::from(&f(q, *pt)) == *a))
    }

    /// `src` as `parse` gives it for message `id` of chat `chat`, reused while nothing it read
    /// has changed.
    pub fn parse(chat: &str, id: &str, src: &str, ctx: &Ctx) -> Vec<Block> {
        let theme = crate::theme::generation();
        let reused = CACHE.with(|c| {
            let mut c = c.borrow_mut();
            c.tick += 1;
            let tick = c.tick;
            let chat = c.chats.get_mut(chat)?;
            chat.used = tick;
            let e = chat.messages.get(id)?;
            (&*e.src == src
                && e.theme == theme
                && e.base == ctx.base
                && e.tags == ctx.tags
                && e.revealed == sorted(ctx.revealed)
                && holds(&e.read, ctx))
            .then(|| e.blocks.clone())
        });
        if let Some(blocks) = reused {
            STATS.with(|s| {
                let (p, h, t) = s.get();
                s.set((p, h + 1, t));
            });
            return blocks;
        }
        let read = RefCell::new(Read::default());
        let mention = |q: &str| {
            let a = ctx.mention.map(|f| f(q)).unwrap_or_default();
            read.borrow_mut().mention.push((q.into(), a.clone()));
            a
        };
        let mask = |q: &str| {
            let a = ctx.mask.and_then(|f| f(q));
            read.borrow_mut().mask.push((q.into(), a.clone()));
            a
        };
        let custom = |q: &str, pt: f32| {
            let a = ctx.custom.and_then(|f| f(q, pt));
            read.borrow_mut().custom.push((q.into(), pt, Custom::from(&a)));
            a
        };
        let go = |q: &str, look: &Look| {
            let a = ctx.go.and_then(|f| f(q, look));
            if a.is_some() {
                read.borrow_mut().go.push(q.into());
            }
            a
        };
        let watched = Ctx {
            base: ctx.base.clone(),
            revealed: ctx.revealed,
            custom: ctx.custom.map(|_| &custom as &dyn Fn(&str, f32) -> Option<crate::media::Custom>),
            now: ctx.now,
            mention: ctx.mention.map(|_| &mention as &dyn Fn(&str) -> String),
            tags: ctx.tags,
            mask: ctx.mask.map(|_| &mask as &dyn Fn(&str) -> Option<String>),
            colors: ctx.colors,
            go: ctx.go.map(|_| &go as &dyn Fn(&str, &Look) -> Option<Rc<crate::inline::Pill>>),
        };
        let (blocks, timed) = parse_timed(src, &watched);
        drop(watched);
        let read = read.into_inner();
        // A relative time ages, a Vector link's pill reads the whole store, and colour spans
        // come from outside the text: those messages are parsed every time.
        if timed || !read.go.is_empty() || !ctx.colors.is_empty() {
            return blocks;
        }
        let bytes = src.len() + blocks.iter().map(size).sum::<usize>() + 256;
        let entry = Entry {
            src: src.into(),
            base: ctx.base.clone(),
            tags: ctx.tags.to_vec(),
            revealed: sorted(ctx.revealed),
            theme,
            read,
            blocks: blocks.clone(),
            bytes,
        };
        CACHE.with(|c| {
            let mut c = c.borrow_mut();
            let tick = c.tick;
            let held = c.chats.entry(chat.into()).or_default();
            held.used = tick;
            let was = held.messages.insert(id.into(), entry).map_or(0, |e| e.bytes);
            held.bytes = held.bytes + bytes - was;
            c.bytes = c.bytes + bytes - was;
            evict(&mut c, chat);
        });
        blocks
    }

    struct Plain {
        src: Box<str>,
        base: Look,
        theme: u32,
        read: Read,
        go: Vec<(Box<str>, Look, Rc<crate::inline::Pill>)>,
        atoms: Rc<[super::Atom]>,
    }

    /// Profiles whose bio parses are held; past it the lot is dropped.
    const PLAIN_HELD: usize = 64;

    thread_local! {
        static PLAIN: RefCell<HashMap<Box<str>, Vec<Plain>>> = RefCell::new(HashMap::new());
    }

    /// `super::plain` for `key` (one profile's bio) in `ctx.base`, reused while the text and every
    /// lookup it made answer as they did. A Vector link's pill is resolved again and compared, as it reads
    /// the store.
    pub fn plain(key: &str, src: &str, ctx: &Ctx) -> Rc<[super::Atom]> {
        let theme = crate::theme::generation();
        let reused = PLAIN.with(|c| {
            let c = c.borrow();
            let e = c.get(key)?.iter().find(|e| e.base == ctx.base)?;
            (&*e.src == src
                && e.theme == theme
                && holds(&e.read, ctx)
                && e.go.iter().all(|(q, look, was)| ctx.go.and_then(|f| f(q, look)).is_some_and(|now| same_pill(&now, was))))
            .then(|| e.atoms.clone())
        });
        if let Some(atoms) = reused {
            return atoms;
        }
        let read = RefCell::new(Read::default());
        let pills = RefCell::new(Vec::new());
        let mention = |q: &str| {
            let a = ctx.mention.map(|f| f(q)).unwrap_or_default();
            read.borrow_mut().mention.push((q.into(), a.clone()));
            a
        };
        let mask = |q: &str| {
            let a = ctx.mask.and_then(|f| f(q));
            read.borrow_mut().mask.push((q.into(), a.clone()));
            a
        };
        let custom = |q: &str, pt: f32| {
            let a = ctx.custom.and_then(|f| f(q, pt));
            read.borrow_mut().custom.push((q.into(), pt, Custom::from(&a)));
            a
        };
        let go = |q: &str, look: &Look| {
            let a = ctx.go.and_then(|f| f(q, look));
            if let Some(p) = &a {
                pills.borrow_mut().push((q.into(), look.clone(), p.clone()));
            }
            a
        };
        let watched = Ctx {
            base: ctx.base.clone(),
            revealed: ctx.revealed,
            custom: ctx.custom.map(|_| &custom as &dyn Fn(&str, f32) -> Option<crate::media::Custom>),
            now: ctx.now,
            mention: ctx.mention.map(|_| &mention as &dyn Fn(&str) -> String),
            tags: ctx.tags,
            mask: ctx.mask.map(|_| &mask as &dyn Fn(&str) -> Option<String>),
            colors: ctx.colors,
            go: ctx.go.map(|_| &go as &dyn Fn(&str, &Look) -> Option<Rc<crate::inline::Pill>>),
        };
        let atoms: Rc<[super::Atom]> = super::plain(src, &watched).into();
        drop(watched);
        let entry = Plain {
            src: src.into(),
            base: ctx.base.clone(),
            theme,
            read: read.into_inner(),
            go: pills.into_inner(),
            atoms: atoms.clone(),
        };
        PLAIN.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() >= PLAIN_HELD && !c.contains_key(key) {
                c.clear();
            }
            let looks = c.entry(key.into()).or_default();
            looks.retain(|e| e.base != entry.base);
            looks.push(entry);
        });
        atoms
    }

    fn same_pill(a: &crate::inline::Pill, b: &crate::inline::Pill) -> bool {
        use crate::inline::Part;
        a.look == b.look
            && a.tip == b.tip
            && a.parts.len() == b.parts.len()
            && a.parts.iter().zip(&b.parts).all(|pair| match pair {
                (Part::Icon(x), Part::Icon(y)) => x == y,
                (Part::Text { text: t1, alpha: a1, strike: s1 }, Part::Text { text: t2, alpha: a2, strike: s2 }) => {
                    t1 == t2 && a1 == a2 && s1 == s2
                }
                (Part::Avatar(gpui::ImageSource::Resource(x)), Part::Avatar(gpui::ImageSource::Resource(y))) => x == y,
                _ => false,
            })
    }

    /// The least recently opened chats dropped until the rest fit; the chat being drawn stays.
    fn evict(c: &mut Cache, keep: &str) {
        while c.bytes > BUDGET {
            let Some(oldest) = c.chats.iter().filter(|(id, _)| &***id != keep).min_by_key(|(_, h)| h.used).map(|(id, _)| id.clone()) else {
                return;
            };
            if let Some(gone) = c.chats.remove(&oldest) {
                c.bytes -= gone.bytes;
            }
        }
    }

    fn size(b: &Block) -> usize {
        let para = |p: &super::Para| {
            p.atoms
                .iter()
                .map(|a| {
                    std::mem::size_of_val(a)
                        + match a {
                            super::Atom::Text { text, .. } => text.len(),
                            super::Atom::Maths(m) => m.bytes(),
                            _ => 0,
                        }
                })
                .sum::<usize>()
        };
        std::mem::size_of::<Block>()
            + match b {
                Block::Para(p) => para(p),
                Block::Code { text, lang } => text.len() + lang.len(),
                Block::Quote(inner) => inner.iter().map(size).sum(),
                Block::List { items, .. } => items.iter().flatten().map(size).sum(),
                Block::Rule => 0,
                Block::Table { head, rows, .. } => head.iter().chain(rows.iter().flatten()).map(para).sum(),
            }
    }

    #[cfg(test)]
    pub(super) fn clear() {
        CACHE.with(|c| *c.borrow_mut() = Cache::default());
        STATS.with(|s| s.set((0, 0, Duration::ZERO)));
    }
}

fn run(b: &mut Builder, chunks: &[(bool, String)]) {
    for (sub, text) in chunks {
        if *sub {
            b.open_para(ParaKind::Sub);
            for ev in TextMergeStream::new(Parser::new_ext(text, OPTIONS)) {
                match ev {
                    Event::Start(Tag::Paragraph) | Event::End(TagEnd::Paragraph) => {}
                    ev => b.event(ev),
                }
            }
            b.flush_para();
            continue;
        }
        // Merged: the parser splits text at every `_` or `*` it might have used, which cut bare URLs.
        feed(b, TextMergeStream::new(Parser::new_ext(text, OPTIONS)));
        b.flush_para();
    }
    b.flush_para();
}

const OPTIONS: Options = Options::ENABLE_STRIKETHROUGH.union(Options::ENABLE_TABLES);

/// Opens a spoiler's words as the paragraph's second word.
const LEAD: &str = "a ";

fn feed<'e>(b: &mut Builder, events: impl Iterator<Item = Event<'e>>) {
    let mut events = events;
    while let Some(ev) = events.next() {
        // A markdown link that may not render as one shows its source.
        if let Event::Start(Tag::Link {
            dest_url,
            link_type,
            ..
        }) = &ev
        {
            let mut inner = Vec::new();
            for e in events.by_ref() {
                if matches!(e, Event::End(TagEnd::Link)) {
                    break;
                }
                inner.push(e);
            }
            let text: String = inner
                .iter()
                .filter_map(|e| {
                    if let Event::Text(t) | Event::Code(t) = e {
                        Some(t.as_ref())
                    } else {
                        None
                    }
                })
                .collect();
            let (text, dest) = (unmask(&text), unmask(dest_url));
            let autolink = matches!(
                link_type,
                pulldown_cmark::LinkType::Autolink | pulldown_cmark::LinkType::Email
            );
            if autolink || link_allowed(&unmask(&b.uncovered(&text)), &dest) {
                let url = dest.into_owned();
                b.flags.link.push(Some(url.into()));
                for e in inner {
                    b.event(e);
                }
                b.flags.link.pop();
            } else if text == dest {
                b.text(&text);
            } else {
                b.text(&format!("[{text}]({dest})"));
            }
            continue;
        }
        b.event(ev);
    }
}

/// Plain text for a one-line preview: markdown and markers dropped (the reply quote's snippet).
pub fn flatten(src: &str) -> String {
    // Formulas go through as numbered private-use marks, so markdown can't eat their `_` and `*`.
    let formulas = vector_maths::delimit::spans(src);
    let held = formulas.len().min(crate::maths::MAX_PER_MESSAGE as usize);
    let mark = |i: usize| char::from_u32(0x10F000 + i as u32).unwrap_or('\u{FFFD}');
    let mut masked = String::with_capacity(src.len());
    let mut at = 0;
    for (i, r) in formulas[..held].iter().enumerate() {
        masked.push_str(&src[at..r.start]);
        masked.push(mark(i));
        at = r.end;
    }
    masked.push_str(&src[at..]);
    let masked = mask_urls(&masked);
    let opts = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES;
    let mut out = String::new();
    for ev in Parser::new_ext(&masked, opts) {
        match ev {
            Event::Text(t) | Event::Code(t) => unmask(&t).chars().for_each(|c| match (c as u32).checked_sub(0x10F000).map(|i| i as usize) {
                Some(i) if i < held => out.push_str(&src[formulas[i].clone()]),
                _ => out.push(c),
            }),
            Event::SoftBreak
            | Event::HardBreak
            | Event::End(TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item) => {
                if !out.ends_with(' ') {
                    out.push(' ');
                }
            }
            _ => {}
        }
    }
    out.trim().to_string()
}

#[allow(dead_code)]
pub fn base_color(l: &Look) -> Hsla {
    l.color
}

/// A bare URL as a webview wraps it: whole onto the next line, then split anywhere only when
/// it overflows that. Word joiners hold it together at the punctuation UAX #14 breaks after.
fn glued(url: &str) -> String {
    let mut out = String::with_capacity(url.len() + url.len() / 4);
    let mut chars = url.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if !c.is_alphanumeric() && chars.peek().is_some() {
            out.push('\u{2060}');
        }
    }
    out
}

#[cfg(test)]
mod custom_tests {
    use super::*;

    #[test]
    fn tags_only_free_standing_npubs() {
        let n = "npub10j7vkrzv4t0elnd4rmj902pge3e2gkresvd4h9u2ut3valzyjuzsz7ad26";
        let hits = |t: &str| find_npubs(t).into_iter().map(|(a, b, _)| t[a..b].to_string()).collect::<Vec<_>>();
        assert_eq!(hits(&format!("hi @{n}!")), vec![format!("@{n}")]);
        assert_eq!(hits(&format!("nostr:{n}")), vec![format!("nostr:{n}")]);
        assert_eq!(hits(&format!("x@{n}")), vec![n.to_string()]);
        assert!(hits(&format!("https://x.com/{n}")).is_empty());
        assert!(hits(&format!("{n}x")).is_empty());
        assert_eq!(profile_link(&format!("https://vectorapp.io/profile/{n}/")), Some(n));
        assert_eq!(profile_link(&format!("https://evil.io/profile/{n}")), None);
    }

    #[test]
    fn shortcodes_become_images() {
        let revealed = HashSet::new();
        let pic = std::sync::Arc::new(gpui::RenderImage::new(Vec::new()));
        let f = |c: &str, _: f32| (c == "grin").then(|| crate::media::Custom::Ready(pic.clone()));
        let ctx = Ctx {
            base: Look::new("Rubik", 15., 21., gpui::white()), // i18n-exempt: font name
            revealed: &revealed,
            custom: Some(&f),
            now: 0.,
            mention: None,
            tags: &[],
            mask: None,
            colors: &[],
            go: None,
        };
        let blocks = parse("Have you seen this? :grin: and 21:20:30", &ctx); // i18n-exempt: fixture
        let Block::Para(p) = &blocks[0] else { panic!() };
        assert!(p.atoms.iter().any(|a| matches!(
            a,
            Atom::Image {
                src: gpui::ImageSource::Render(_),
                ..
            }
        )));
        assert_eq!(shortcodes("21:20:30"), vec![]);
    }

    #[test]
    fn tilde_pack_emoji_are_not_strikethrough() {
        let revealed = HashSet::new();
        let pic = std::sync::Arc::new(gpui::RenderImage::new(Vec::new()));
        let f = |c: &str, _: f32| c.starts_with("love~").then(|| crate::media::Custom::Ready(pic.clone()));
        let ctx = Ctx {
            base: Look::new("Rubik", 15., 21., gpui::white()), // i18n-exempt: font name
            revealed: &revealed,
            custom: Some(&f),
            now: 0.,
            mention: None,
            tags: &[],
            mask: None,
            colors: &[],
            go: None,
        };
        let blocks = parse(":love~2: and :love~3: but ~gone~", &ctx); // i18n-exempt: fixture
        let Block::Para(p) = &blocks[0] else { panic!() };
        let images = p.atoms.iter().filter(|a| matches!(a, Atom::Image { .. })).count();
        assert_eq!(images, 2);
        assert_eq!(tilde_shortcode(":a~b:"), Some(5));
        assert_eq!(tilde_shortcode(":ab:"), None);
        assert_eq!(tilde_shortcode(":a~:"), None);
    }

    #[test]
    fn labelled_links_show_their_destination_masked() {
        let revealed = HashSet::new();
        let mask = |t: &str| t.contains("npub1").then(|| t.replace("npub1", "•••"));
        let ctx = Ctx {
            base: Look::new("Rubik", 15., 21., gpui::white()), // i18n-exempt: font name
            revealed: &revealed,
            custom: None,
            now: 0.,
            mention: None,
            tags: &[],
            mask: Some(&mask),
            colors: &[],
            go: None,
        };
        let kinds = |src: &str| -> Vec<Kind> {
            let blocks = parse(src, &ctx);
            let Block::Para(p) = &blocks[0] else { panic!() };
            p.atoms
                .iter()
                .filter_map(|a| match a {
                    Atom::Text { kind, .. } => Some(kind.clone()),
                    _ => None,
                })
                .collect()
        };
        assert!(kinds("[docs](https://evil.io/npub1x)").iter().any(|k| matches!(
            k,
            Kind::LinkTip(url, tip) if url.as_ref() == "https://evil.io/npub1x" && tip.as_ref() == "https://evil.io/•••x"
        )));
        assert!(kinds("[https://a.io/](https://a.io)").iter().all(|k| !matches!(k, Kind::LinkTip(..))));
        let url = "https://yakihonne.com/article/s/_@nostrcompass.org/76fa9c6ade9c73f6";
        assert!(kinds(url).iter().all(|k| matches!(k, Kind::Link(u) if u.as_ref() == url)), "an underscore stays inside a bare URL");
    }
}

#[cfg(test)]
mod spoiler_tests {
    use super::html_tests::atoms;
    use std::collections::HashSet;
    use crate::inline::{Atom, Kind};

    /// Each run as (words, look, what it is under a cover, if it is under one).
    fn runs(src: &str) -> Vec<(String, crate::inline::Look, Option<(u32, Option<Kind>)>)> {
        atoms(src)
            .into_iter()
            .filter_map(|a| match a {
                Atom::Text { text, look, kind } => {
                    let under = match kind {
                        Kind::Spoiler { id, under, .. } => Some((id, under.map(|k| *k))),
                        _ => None,
                    };
                    Some((text.to_string(), look, under))
                }
                _ => None,
            })
            .collect()
    }

    fn one(src: &str) -> (String, crate::inline::Look) {
        let all = runs(src);
        assert_eq!(all.len(), 1, "{src}");
        assert!(all[0].2.is_some(), "{src} is covered");
        (all[0].0.clone(), all[0].1.clone())
    }

    #[test]
    fn styles_work_under_the_cover() {
        let (text, look) = one("||**bold**||");
        assert_eq!((text.as_str(), look.weight), ("bold", gpui::FontWeight::BOLD));
        assert!(one("||*italic*||").1.italic);
        assert!(one("||<u>under</u>||").1.underline);
        assert!(one("||~~struck~~||").1.strike);
        assert!(one("**||bold||**").1.weight == gpui::FontWeight::BOLD);
        assert_eq!(one("||**\"quoted\"**||").0, "\"quoted\"");
    }

    #[test]
    fn nothing_leaks_out_of_the_cover() {
        let all = runs("a ||b **c** d|| e");
        let open: String = all.iter().filter(|r| r.2.is_none()).map(|r| r.0.as_str()).collect();
        assert_eq!(open, "a  e");
        assert!(all.iter().filter(|r| r.2.is_some()).all(|r| r.2.as_ref().unwrap().0 == 0));
        let after = runs("||<u>open|| after");
        assert!(!after.last().unwrap().1.underline, "an unclosed tag ends with the cover");
    }

    #[test]
    fn links_and_code_stay_covered_and_keep_what_they_are() {
        let under = |src: &str| runs(src).remove(0).2.expect("covered").1;
        assert!(matches!(under("||https://example.com/a_b_c||"), Some(Kind::Link(u)) if u == "https://example.com/a_b_c"));
        assert!(matches!(under("||`x`||"), Some(Kind::Code)));
        assert!(matches!(under("||[here](https://example.com)||"), Some(Kind::LinkTip(..))));
    }

    #[test]
    fn a_covered_label_cannot_claim_another_site() {
        let all = runs("[||paypal.com||](https://evil.example)");
        assert!(all.iter().all(|r| !matches!(r.2, Some((_, Some(Kind::Link(_) | Kind::LinkTip(..)))))));
        let shown: String = all.iter().map(|r| r.0.as_str()).collect();
        assert_eq!(shown.replace('\u{2060}', ""), "[paypal.com](https://evil.example)", "shown as written");
    }

    #[test]
    fn colour_paints_under_the_cover() {
        let src = "||red||";
        let spans = [vector_core::text_color::ColorSpan { from: 0, to: src.len() as u32, effect: vector_core::text_color::Effect::Rainbow, colors: Vec::new() }];
        let (marked, _) = crate::textcolor::mark(src, &spans, &[]).expect("marked"); // i18n-exempt: fixture
        let revealed = HashSet::new();
        let base = crate::inline::Look::new("Rubik", 15., 21., gpui::white()); // i18n-exempt: font name
        let ctx = crate::markdown::Ctx { base, revealed: &revealed, custom: None, now: 0., mention: None, tags: &[], mask: None, colors: &spans, go: None };
        let blocks = crate::markdown::parse(&marked, &ctx);
        let [crate::markdown::Block::Para(p)] = &blocks[..] else { panic!("a paragraph") };
        assert!(p.atoms.len() > 1 && p.atoms.iter().all(|a| matches!(a, Atom::Text { look, kind: Kind::Spoiler { id: 0, .. }, .. } if look.color != gpui::white())));
    }

    #[test]
    fn a_quote_inside_a_spoiler_is_a_covered_quote() {
        let revealed = HashSet::new();
        let ctx = crate::markdown::Ctx {
            base: crate::inline::Look::new("Rubik", 15., 21., gpui::white()), // i18n-exempt: font name
            revealed: &revealed,
            custom: None,
            now: 0.,
            mention: None,
            tags: &[],
            mask: None,
            colors: &[],
            go: None,
        };
        let blocks = crate::markdown::parse("||>quote in spoiler||", &ctx);
        let [crate::markdown::Block::Quote(inner)] = &blocks[..] else { panic!("a quote") };
        let [crate::markdown::Block::Para(p)] = &inner[..] else { panic!("a paragraph") };
        assert!(matches!(&p.atoms[0], Atom::Text { text, kind: Kind::Spoiler { .. }, .. } if text == "quote in spoiler"));
    }
}

#[cfg(test)]
mod html_tests {
    use super::*;

    pub(super) fn atoms(src: &str) -> Vec<Atom> {
        let revealed = HashSet::new();
        let ctx = Ctx {
            base: Look::new("Rubik", 15., 21., gpui::white()), // i18n-exempt: font name
            revealed: &revealed,
            custom: None,
            now: 0.,
            mention: None,
            tags: &[],
            mask: None,
            colors: &[],
            go: None,
        };
        parse(src, &ctx)
            .into_iter()
            .flat_map(|b| match b {
                Block::Para(p) => p.atoms.to_vec(),
                _ => Vec::new(),
            })
            .collect()
    }

    fn look_of<'a>(atoms: &'a [Atom], text: &str) -> &'a Look {
        atoms
            .iter()
            .find_map(|a| match a {
                Atom::Text { text: t, look, .. } if t.as_ref() == text => Some(look),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no run {text:?}"))
    }

    #[test]
    fn addresses_keep_their_underscores_stars_and_tildes() {
        let links = |src: &str| -> Vec<(String, String, bool)> {
            atoms(src)
                .into_iter()
                .filter_map(|a| match a {
                    Atom::Text { text, look, kind: Kind::Link(u) | Kind::LinkTip(u, _) } => {
                        Some((text.replace('\u{2060}', ""), u.to_string(), look.italic))
                    }
                    _ => None,
                })
                .collect()
        };
        for url in [
            "https://x.com/_BarboDoll_/status/2139005319078359199", // i18n-exempt: fixture
            "https://x.com/__init__", // i18n-exempt: fixture
            "https://x.com/BarboDoll_", // i18n-exempt: fixture
            "https://a.io/*b*/~c~/~~d~~/**e**", // i18n-exempt: fixture
        ] {
            let want = vec![(url.to_string(), url.to_string(), false)];
            let found = links(&format!("see {url} now"));
            assert_eq!(found.iter().map(|l| l.1.clone()).collect::<Vec<_>>(), [url.to_string()], "{url}");
            assert_eq!(found, want, "{url}");
            assert_eq!(links(url), want, "{url}");
            assert_eq!(links(&format!("<{url}>")), want, "{url}");
            assert_eq!(flatten(url), url);
        }
        let url = "https://a.io/x_y_"; // i18n-exempt: fixture
        assert_eq!(links(&format!("[here]({url})"))[0].1, url);
        // Marks opened before an address still close after it.
        for (open, shut) in [("_", "_"), ("*", "*"), ("**", "**"), ("~~", "~~")] {
            let found = links(&format!("{open}see https://a.io/a_b{shut}")); // i18n-exempt: fixture
            assert_eq!(found[0].1, "https://a.io/a_b", "{open}");
        }
        assert!(links("_https://a.io/a_b_")[0].2); // i18n-exempt: fixture
        let code = atoms("`https://a.io/_b_`"); // i18n-exempt: fixture
        assert!(code.iter().any(|a| matches!(a, Atom::Text { text, kind: Kind::Code, .. } if text.as_ref() == "https://a.io/_b_")));
    }

    #[test]
    fn inline_tags_style_the_text() {
        let a = atoms("a <u>line</u> H<sub>2</sub>O x<sup>2</sup> <small>fine</small>"); // i18n-exempt: fixture
        assert!(look_of(&a, "line").underline);
        assert!(look_of(&a, "2").rise != 0.);
        assert!(look_of(&a, "fine").size < 15.);
        assert!(!look_of(&a, "a ").underline);
    }

    #[test]
    fn details_hide_their_body_behind_a_tap() {
        let a = atoms("<details>\n<summary>Plot</summary>\nThe butler did it.\n</details>"); // i18n-exempt: fixture
        assert_eq!(look_of(&a, "Plot").weight, FontWeight::BOLD);
        let body = a.iter().any(|x| matches!(x, Atom::Text { text, kind: Kind::Spoiler { revealed: false, .. }, .. } if text.contains("butler")));
        assert!(body, "the body is a closed spoiler");
        assert!(!a.iter().any(|x| matches!(x, Atom::Text { text, .. } if text.contains('<'))), "no tags show");
    }

    #[test]
    fn unknown_tags_stay_as_written() {
        let a = atoms("Fill in <insert name here> please"); // i18n-exempt: fixture
        assert!(a.iter().any(|x| matches!(x, Atom::Text { text, .. } if text.contains("<insert name here>"))));
    }
}

#[cfg(test)]
mod cache_tests {
    use super::*;
    use std::cell::RefCell;

    const NPUB: &str = "npub10j7vkrzv4t0elnd4rmj902pge3e2gkresvd4h9u2ut3valzyjuzsz7ad26"; // i18n-exempt: fixture

    fn text(blocks: &[Block]) -> String {
        blocks
            .iter()
            .filter_map(|b| match b {
                Block::Para(p) => Some(p.atoms.iter().filter_map(|a| match a {
                    Atom::Text { text, .. } => Some(text.to_string()),
                    _ => None,
                })),
                _ => None,
            })
            .flatten()
            .collect()
    }

    fn base() -> Look {
        Look::new("Rubik", 15., 21., gpui::white()) // i18n-exempt: font name
    }

    fn counts() -> (u64, u64) {
        let (parses, reused, ..) = cache::take();
        (parses, reused)
    }

    #[test]
    fn a_possessive_after_a_vector_link_stays_out_of_it() {
        let url = format!("https://vectorapp.io/go#c/{0}/{0}", "a".repeat(64));
        for tail in ["'s", "\u{2019}s", "'"] {
            let t = format!("in {url}{tail} chat");
            assert_eq!(find_urls(&t), vec![(3, 3 + url.len())]);
        }
        let other = "https://en.wikipedia.org/wiki/Ohm's_law";
        assert_eq!(find_urls(other), vec![(0, other.len())]);
    }

    #[test]
    fn a_bio_links_its_urls_and_pills_its_vector_links_until_a_place_is_renamed() {
        use crate::inline::{Part, Pill, Target};
        let revealed = HashSet::new();
        let place = RefCell::new(String::from("Lounge")); // i18n-exempt: fixture
        let go = |url: &str, look: &Look| {
            url.contains("/go#").then(|| {
                Rc::new(Pill {
                    parts: vec![Part::Text { text: place.borrow().clone().into(), alpha: 1., strike: false }],
                    look: look.clone(),
                    tip: None,
                    target: Target::Link(url.to_string().into()),
                })
            })
        };
        let ctx = Ctx { base: base(), revealed: &revealed, custom: None, now: 0., mention: None, tags: &[], mask: None, colors: &[], go: Some(&go) };
        let src = "Join https://vectorapp.io/go#c/ab/cd or see https://example.com/x."; // i18n-exempt: fixture
        let pill = |atoms: &[Atom]| {
            atoms.iter().find_map(|a| match a {
                Atom::Pill(p) => match &p.parts[0] {
                    Part::Text { text, .. } => Some(text.to_string()),
                    _ => None,
                },
                _ => None,
            })
        };
        let a = cache::plain("npub-a", src, &ctx); // i18n-exempt: fixture
        assert_eq!(pill(&a).as_deref(), Some("Lounge")); // i18n-exempt: fixture
        assert!(a.iter().any(|x| matches!(x, Atom::Text { kind: Kind::Link(u), .. } if &**u == "https://example.com/x"))); // i18n-exempt: fixture
        assert!(Rc::ptr_eq(&a, &cache::plain("npub-a", src, &ctx))); // i18n-exempt: fixture
        *place.borrow_mut() = String::from("Hall"); // i18n-exempt: fixture
        assert_eq!(pill(&cache::plain("npub-a", src, &ctx)).as_deref(), Some("Hall")); // i18n-exempt: fixture
    }

    #[test]
    fn a_row_built_again_reuses_its_parse() {
        cache::clear();
        let revealed = HashSet::new();
        let ctx = Ctx { base: base(), revealed: &revealed, custom: None, now: 0., mention: None, tags: &[], mask: None, colors: &[], go: None };
        let a = cache::parse("c", "m", "**hi** there", &ctx); // i18n-exempt: fixture
        let b = cache::parse("c", "m", "**hi** there", &ctx); // i18n-exempt: fixture
        assert_eq!(text(&a), text(&b));
        assert_eq!(counts(), (1, 1));
    }

    #[test]
    fn a_rename_shows_in_a_parsed_mention() {
        cache::clear();
        let revealed = HashSet::new();
        let name = RefCell::new(String::from("alice")); // i18n-exempt: fixture
        let mention = |_: &str| name.borrow().clone();
        let ctx = Ctx { base: base(), revealed: &revealed, custom: None, now: 0., mention: Some(&mention), tags: &[], mask: None, colors: &[], go: None };
        let src = format!("hey nostr:{NPUB}"); // i18n-exempt: fixture
        assert!(text(&cache::parse("c", "m", &src, &ctx)).contains("@alice")); // i18n-exempt: fixture
        assert!(text(&cache::parse("c", "m", &src, &ctx)).contains("@alice")); // i18n-exempt: fixture
        *name.borrow_mut() = String::from("bob"); // i18n-exempt: fixture
        assert!(text(&cache::parse("c", "m", &src, &ctx)).contains("@bob")); // i18n-exempt: fixture
        assert_eq!(counts(), (2, 1));
    }

    #[test]
    fn a_custom_emoji_that_loads_replaces_its_placeholder() {
        cache::clear();
        let revealed = HashSet::new();
        let pic = std::sync::Arc::new(gpui::RenderImage::new(Vec::new()));
        let ready = RefCell::new(false);
        let custom = |c: &str, _: f32| (c == "grin").then(|| if *ready.borrow() { crate::media::Custom::Ready(pic.clone()) } else { crate::media::Custom::Pending });
        let ctx = Ctx { base: base(), revealed: &revealed, custom: Some(&custom), now: 0., mention: None, tags: &[], mask: None, colors: &[], go: None };
        let image = |blocks: &[Block]| {
            blocks.iter().any(|b| matches!(b, Block::Para(p) if p.atoms.iter().any(|a| matches!(a, Atom::Image { src: gpui::ImageSource::Render(_), .. }))))
        };
        assert!(!image(&cache::parse("c", "m", "look :grin:", &ctx))); // i18n-exempt: fixture
        *ready.borrow_mut() = true;
        assert!(image(&cache::parse("c", "m", "look :grin:", &ctx))); // i18n-exempt: fixture
        assert_eq!(counts(), (2, 0));
    }

    #[test]
    fn a_revealed_spoiler_shows_revealed() {
        cache::clear();
        let spoiler = |blocks: &[Block]| {
            blocks.iter().find_map(|b| match b {
                Block::Para(p) => p.atoms.iter().find_map(|a| match a {
                    Atom::Text { kind: Kind::Spoiler { id, revealed, .. }, .. } => Some((*id, *revealed)),
                    _ => None,
                }),
                _ => None,
            })
        };
        let hidden = HashSet::new();
        let ctx = Ctx { base: base(), revealed: &hidden, custom: None, now: 0., mention: None, tags: &[], mask: None, colors: &[], go: None };
        let (id, shown) = spoiler(&cache::parse("c", "m", "a ||secret|| b", &ctx)).expect("a spoiler"); // i18n-exempt: fixture
        assert!(!shown);
        let revealed: HashSet<u32> = [id].into();
        let ctx = Ctx { revealed: &revealed, ..ctx };
        assert_eq!(spoiler(&cache::parse("c", "m", "a ||secret|| b", &ctx)), Some((id, true))); // i18n-exempt: fixture
        assert_eq!(counts(), (2, 0));
    }

    #[test]
    fn an_edit_or_a_new_theme_parses_again() {
        cache::clear();
        let revealed = HashSet::new();
        let ctx = Ctx { base: base(), revealed: &revealed, custom: None, now: 0., mention: None, tags: &[], mask: None, colors: &[], go: None };
        cache::parse("c", "m", "first", &ctx); // i18n-exempt: fixture
        assert_eq!(text(&cache::parse("c", "m", "second", &ctx)), "second"); // i18n-exempt: fixture
        crate::theme::bump_generation();
        cache::parse("c", "m", "second", &ctx); // i18n-exempt: fixture
        assert_eq!(counts(), (3, 0));
    }

    #[test]
    fn the_least_recently_opened_chats_go_past_the_budget() {
        cache::clear();
        let revealed = HashSet::new();
        let ctx = Ctx { base: base(), revealed: &revealed, custom: None, now: 0., mention: None, tags: &[], mask: None, colors: &[], go: None };
        let long = "x".repeat(64 << 10);
        let chats = cache::BUDGET / (64 << 10) + 4;
        for c in 0..chats {
            cache::parse(&c.to_string(), "m", &long, &ctx);
        }
        let (.., held, kept) = cache::take();
        assert!(held <= cache::BUDGET && kept < chats);
        cache::parse(&(chats - 1).to_string(), "m", &long, &ctx);
        cache::parse("0", "m", &long, &ctx);
        assert_eq!(counts(), (1, 1));
    }
}

//! The message composer's text field: GPUI's own input (zed `crates/gpui/examples/input.rs`,
//! Apache-2.0), grown to wrap and take newlines, restyled as `#chat-input.rich-composer` and
//! wired to send on Enter.

use std::ops::Range;

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, EventEmitter, FocusHandle, Focusable, GlobalElementId, KeyBinding,
    LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point,
    ScrollHandle, SharedString, Style, TextRun, UTF16Selection, UnderlineStyle, Window,
    WrappedLine, actions, div, fill, point, prelude::*, px, relative, size,
};
use unicode_segmentation::*;
use zeroize::Zeroizing;

use gpui::Hsla;

use crate::theme::*;

use crate::fieldtext::FieldText;
use crate::hidetags::Hidden;

#[path = "fmtbar.rs"]
mod fmtbar;

/// What a keystroke edit was, for joining it to the undo step before.
#[derive(Clone, Copy, PartialEq)]
enum Keyed {
    Type,
    Delete,
}

/// The undo step a run of keystrokes is filling.
#[derive(Clone, Copy)]
struct Run {
    kind: Keyed,
    from: usize,
    end: usize,
    at: web_time::Instant,
    spaced: bool,
}

actions!(
    text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        ShowCharacterPalette,
        Paste,
        Cut,
        Copy,
        Send,
        Cancel,
        Newline,
        Up,
        Down,
        SelectUp,
        SelectDown,
        Tab,
        TabBack,
        Undo,
        Redo,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        DeleteWordLeft,
        DeleteWordRight,
        SelectHome,
        SelectEnd,
        Bold,
        Italic,
        Code,
        Strike,
        SendNow,
    ]
);

thread_local!(static TEXT_PRESSES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) });

/// Counts a press on something that takes typing.
pub fn pressed_text_field() {
    TEXT_PRESSES.with(|n| n.set(n.get() + 1));
}

/// Presses that have landed on a text field, ever: what an on-screen keyboard is raised for.
pub fn text_presses() -> u64 {
    TEXT_PRESSES.with(|n| n.get())
}

/// How close inside a field's edge a selecting drag starts to scroll it.
const DRAG_EDGE: Pixels = px(4.);

pub struct TextInput {
    focus_handle: FocusHandle,
    content: FieldText,
    placeholder: SharedString,
    /// Re-resolved when the language changes; `placeholder` is the fallback.
    placeholder_src: Option<(fn() -> SharedString, std::cell::RefCell<(u64, SharedString)>)>,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<Layout>,
    /// The content `last_layout` was drawn for.
    last_content: FieldText,
    last_bounds: Option<Bounds<Pixels>>,
    /// Where this frame drew the selection's edges, for a finger's handles: their bottoms, the
    /// line height and the field's visible box.
    sel_ends: Option<(Point<Pixels>, Point<Pixels>, Pixels, Bounds<Pixels>)>,
    /// Wraps and takes newlines, scrolling past this height.
    multiline: Option<Pixels>,
    center: bool,
    right: bool,
    scroll: ScrollHandle,
    /// How far a one-line field's text is scrolled left to keep the caret in view.
    hscroll: std::cell::Cell<Pixels>,
    /// The caret moved: scroll it into view on the next paint.
    reveal: bool,
    /// The keyboard's height and the caret when the page last scrolled the caret clear of it.
    clear_of: std::cell::Cell<(Pixels, usize)>,
    is_selecting: bool,
    /// Where the pointer selecting text was last seen.
    drag_at: Point<Pixels>,
    /// When the text last scrolled after it, while it is held past an edge.
    drag_tick: Option<web_time::Instant>,
    /// A word the right-click picked for its menu: nobody selected it to style it.
    menu_picked: Option<Range<usize>>,
    /// The right-click edit menu, open at this window point.
    menu: Option<Point<Pixels>>,
    /// The edit menu is drawn above everything, for a field inside a floating card.
    lift_menu: bool,
    look: Look,
    /// Submitting empties the field: message composers only.
    clear_on_submit: bool,
    submit_empty: bool,
    /// Enter submits this multiline field rather than breaking the line.
    enter_submits: bool,
    /// A paste too long to send as words is handed over as [`Pasted::LongText`].
    takes_files: bool,
    /// A message is being edited, which takes no new pictures.
    pub editing: bool,
    /// Draws stock emoji as Twemoji art, as the rich composer does.
    twemoji: bool,
    /// Typing and pasting stop at this many characters.
    max_chars: Option<usize>,
    /// What typed or pasted text is reduced to. It must only ever remove.
    keeps: Option<fn(&str) -> String>,
    /// The emoji drawn as art, for the content they were found in.
    subs: std::cell::RefCell<(SharedString, std::rc::Rc<[Sub]>)>,
    /// The time labels on screen: the language they are in, and when the next one reads differently.
    times: std::cell::Cell<Option<(u64, Option<web_time::Instant>)>>,
    /// The redraw due then.
    time_tick: Option<(web_time::Instant, gpui::Task<()>)>,
    code: std::cell::RefCell<(SharedString, std::rc::Rc<Fenced>)>,
    /// An autocomplete is open: its keys go to it as `Nav`.
    nav: bool,
    /// A tap outside leaves it focused: its frame decides instead.
    held: bool,
    edges: bool,
    colors: Option<bool>,
    chip: bool,
    /// Markdown and tags styled in place, with the names a tag may carry.
    decorated: Option<Vec<String>>,
    /// Names and place links drawn as a bio shows them: no markdown, and a bare npub is a name.
    bio: bool,
    /// The name a pasted `@npub1…` shows as.
    npub_label: Option<std::rc::Rc<dyn Fn(&str) -> String>>,
    /// What a pasted channel link shows as, seen from the Community named by `here`.
    link_label: Option<std::rc::Rc<LinkLabeller>>,
    here: Option<String>,
    /// Pack emoji by shortcode, drawn as their art.
    customs: std::rc::Rc<std::collections::HashMap<String, String>>,
    /// The decorated spans drawn on a chip, in display offsets: (range, fill, radius, side pad).
    chips: std::cell::RefCell<Vec<(Range<usize>, Hsla, f32, f32)>>,
    /// Earlier states for Undo, and what Undo took back for Redo.
    undo: Vec<(FieldText, Range<usize>)>,
    redo: Vec<(FieldText, Range<usize>)>,
    /// The last edit was typing a word character, and when.
    typed: Option<web_time::Instant>,
    /// The open undo step that the next keystroke may join.
    run: Option<Run>,
    /// The edit under way is a Backspace or Delete keystroke.
    deleting: bool,
    /// The edit under way is the app's own (a paste, an emoji, a mention): a step of its own.
    alone: bool,
    /// Checked for spelling, as the webview's `spellcheck` does.
    spell: Option<Spelling>,
    /// See [`assisted`](Self::assisted).
    assisted: bool,
    /// The bar over a selection, for the inputs that opt in.
    fmt: Option<fmtbar::Bar>,
    colors_unlocked: bool,
    hidden: std::cell::RefCell<(SharedString, std::rc::Rc<Hidden>)>,
}

/// The misspelled words, for the content they were found in.
#[derive(Default)]
struct Spelling {
    text: SharedString,
    words: Vec<Range<usize>>,
    /// When the text next gets checked, and whether a wait for it is running.
    due: Option<web_time::Instant>,
    waiting: bool,
    /// The word being typed at this caret was left unmarked, until the caret leaves it.
    held: Option<usize>,
    /// A translation put in the box: its words aren't in the dictionary's language.
    foreign: Option<SharedString>,
    /// The misspelled word the edit menu opened on, and its guesses.
    menu: Option<(Range<usize>, Vec<String>)>,
    /// Guesses still being worked out, for a menu that opens when they arrive.
    asking: Option<gpui::Task<()>>,
    /// Corrects a misspelled word as a space or punctuation ends it (the Autocorrect setting).
    autocorrect: bool,
    /// The text a correction left, and the word it replaced: undoing it keeps that word.
    corrected: Option<(SharedString, String)>,
    /// Words whose correction was undone, left alone from then on, as macOS does.
    kept: std::collections::HashSet<String>,
}

/// How far back autocorrect reads to judge a draft's language.
const CONTEXT_BYTES: usize = 160;

/// Whether to let the checker put `fix` where `typed` was. It corrects any language's words to
/// its own, so anything short of clear evidence leaves the text as typed. `unknown` is the
/// misspelled words in `before`, the draft up to the word.
fn trust_correction(typed: &str, fix: &str, before: &str, unknown: &[Range<usize>]) -> bool {
    // Accents and the like are typed on purpose: a fix that drops one is another language's word.
    let mut left: Vec<char> = fix.to_lowercase().chars().collect();
    for c in typed.to_lowercase().chars().filter(|c| c.is_alphabetic() && !c.is_ascii()) {
        match left.iter().position(|&f| f == c) {
            Some(i) => drop(left.swap_remove(i)),
            None => return false,
        }
    }
    let (mut words, mut known) = (0, 0);
    for w in before.split_whitespace() {
        // Mentions, links, tags and emoji names say nothing about the language.
        if w.starts_with(['@', '#', ':']) || w.contains("://") || !w.chars().any(char::is_alphabetic) {
            continue;
        }
        let at = w.as_ptr() as usize - before.as_ptr() as usize;
        words += 1;
        known += usize::from(!unknown.iter().any(|r| r.start < at + w.len() && at < r.end));
    }
    if words > 0 {
        return known * 2 > words;
    }
    // Nothing to go by: only the slips no other language explains, swapped letters (teh) and a
    // missing capital or apostrophe (im).
    let letters = |s: &str| {
        let mut v: Vec<char> = s.to_lowercase().chars().filter(|&c| c != '\'' && c != '’').collect();
        v.sort_unstable();
        v
    };
    letters(typed) == letters(fix)
}

/// Whether `c` belongs to a word autocorrect looks at.
fn wordy(c: char) -> bool {
    c.is_alphanumeric() || c == '\'' || c == '\u{2019}'
}

/// The word `ended` closes in `text`, when a correction may touch it: plain prose, not a link,
/// tag, mention, shortcode or number.
fn word_before(text: &str, ended: usize) -> Option<Range<usize>> {
    let head = &text[..ended];
    let start = head.char_indices().rev().take_while(|&(_, c)| wordy(c)).last().map(|(i, _)| i)?;
    let word = &text[start..ended];
    let token_start = head.char_indices().rev().find(|(_, c)| c.is_whitespace()).map_or(0, |(i, c)| i + c.len_utf8());
    let lead = &text[token_start..start];
    let plain = word.chars().any(char::is_alphabetic) && !word.chars().any(|c| c.is_ascii_digit());
    let opener = lead.chars().all(|c| matches!(c, '(' | '[' | '"' | '\'' | '\u{201C}' | '\u{2018}' | '*' | '_' | '~'));
    (plain && opener).then_some(start..ended)
}

/// The best guesses only, so the menu stays short.
const SPELL_GUESSES: usize = 6;

/// How long typing pauses before the text is checked.
const SPELL_WAIT: std::time::Duration = std::time::Duration::from_millis(300);

/// The words still standing after `old` became `new`: those clear of the edit, shifted past it.
/// A word the edit touches goes, and comes back when the text is checked.
fn carry_words(old: &str, new: &str, words: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut pre = old.bytes().zip(new.bytes()).take_while(|(a, b)| a == b).count();
    while !old.is_char_boundary(pre) || !new.is_char_boundary(pre) {
        pre -= 1;
    }
    let room = old.len().min(new.len()) - pre;
    let mut suf = old.bytes().rev().zip(new.bytes().rev()).take(room).take_while(|(a, b)| a == b).count();
    while !old.is_char_boundary(old.len() - suf) || !new.is_char_boundary(new.len() - suf) {
        suf -= 1;
    }
    let (old_end, new_end) = (old.len() - suf, new.len() - suf);
    let wordy = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '\'');
    let joins_before = wordy(new[pre..].chars().next());
    let joins_after = wordy(new[..new_end].chars().next_back());
    words
        .iter()
        .filter_map(|r| {
            if r.end < pre || (r.end == pre && !joins_before) {
                Some(r.clone())
            } else if r.start > old_end || (r.start == old_end && !joins_after) {
                Some(r.start - old_end + new_end..r.end - old_end + new_end)
            } else {
                None
            }
        })
        .collect()
}

/// Dots along `x0..x1`, as WebKit draws a misspelling: whole dots only, centred, the gap at
/// its 9.457/13.247 of a dot.
fn spell_dots(x0: Pixels, x1: Pixels) -> impl Iterator<Item = Pixels> {
    const DOT: f32 = 3.;
    let gap = DOT * 9.457 / 13.247;
    let w = f32::from(x1 - x0);
    let n = ((w + gap) / (DOT + gap)).floor().max(0.) as usize;
    let lead = (w - (n as f32 * DOT + n.saturating_sub(1) as f32 * gap)) / 2.;
    (0..n).map(move |i| x0 + px(lead + i as f32 * (DOT + gap)))
}

/// A key an open autocomplete takes from the field.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Up,
    Down,
    Pick,
    Close,
}

/// A link drawn as the place it names, after `icon` when it has one.
pub struct LinkLabel {
    pub text: String,
    pub icon: Option<&'static str>,
}

/// Names a link for the field, given the Community it is being written in.
pub type LinkLabeller = dyn Fn(&str, Option<&str>) -> Option<LinkLabel>;

/// Content drawn as something else: an emoji as art (`src`) over a placeholder, or a pasted
/// `@npub1…`, link or `<t:…>` as what a sent message shows, which the caret steps over whole.
struct Sub {
    content: Range<usize>,
    display: Range<usize>,
    src: Option<gpui::ImageSource>,
    label: Option<SharedString>,
    /// Drawn in a slot at the label's start.
    icon: Option<&'static str>,
    /// A `<t:…>` time: it keeps the styles around it rather than reading as a name.
    time: bool,
}

/// How many leading bytes `a` and `b` share, at a char boundary.
fn common_prefix(a: &str, b: &str) -> usize {
    let n = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
    (0..=n).rev().find(|&i| a.is_char_boundary(i) && b.is_char_boundary(i)).unwrap_or(0)
}

/// Where the word ending `s` starts, past any spaces after it.
fn word_start_in(s: &str) -> usize {
    let mut it = s.char_indices().rev().skip_while(|(_, c)| c.is_whitespace()).peekable();
    let Some(&(mut at, first)) = it.peek() else { return 0 };
    let word = crate::select::word_class(first);
    for (i, c) in it {
        if c.is_whitespace() || crate::select::word_class(c) != word {
            break;
        }
        at = i;
    }
    at
}

/// Where the word starting `s` ends, past any spaces before it.
fn word_end_in(s: &str) -> usize {
    let mut it = s.char_indices().skip_while(|(_, c)| c.is_whitespace()).peekable();
    let Some(&(_, first)) = it.peek() else { return s.len() };
    let word = crate::select::word_class(first);
    it.find(|&(_, c)| c.is_whitespace() || crate::select::word_class(c) != word).map_or(s.len(), |(i, _)| i)
}

/// The run under `offset`: one line's word characters, punctuation or spaces.
fn word_around_in(s: &str, offset: usize) -> Range<usize> {
    let class = crate::select::word_class;
    let here = s[offset..].chars().next().filter(|&c| c != '\n').or_else(|| s[..offset].chars().next_back()).map(class);
    let Some(want) = here else { return offset..offset };
    let start = s[..offset].char_indices().rev().take_while(|&(_, c)| c != '\n' && class(c) == want).last().map_or(offset, |(i, _)| i);
    let end = s[offset..].char_indices().find(|&(_, c)| c == '\n' || class(c) != want).map_or(s.len(), |(i, _)| offset + i);
    start..end
}

/// Where `text` reads literally.
fn code_spans(text: &str) -> Vec<Range<usize>> {
    crate::decorate::tokenize(text, &[])
        .into_iter()
        .filter(|(_, d)| matches!(d, crate::decorate::Deco::Code | crate::decorate::Deco::CodeMark | crate::decorate::Deco::Block))
        .map(|(r, _)| r)
        .collect()
}

/// Bare links outside code, one a markdown link points at excluded.
fn bare_links(text: &str) -> Vec<Range<usize>> {
    let found = crate::markdown::find_urls(text);
    if found.is_empty() {
        return Vec::new();
    }
    let code = code_spans(text);
    found
        .into_iter()
        .filter(|&(a, _)| !text[..a].ends_with("](") && !code.iter().any(|r| r.start <= a && a < r.end))
        .map(|(a, b)| a..b)
        .collect()
}

fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        !text[..at].ends_with(char::is_alphanumeric) && !text[at + word.len()..].starts_with(char::is_alphanumeric)
    })
}

/// Drops the words inside a link or an address, which no dictionary has.
fn outside_links(text: &str, words: &mut Vec<Range<usize>>) {
    words.retain(|w| {
        let start = text[..w.start].char_indices().rev().find(|(_, c)| c.is_whitespace()).map_or(0, |(i, c)| i + c.len_utf8());
        let end = text[w.end..].find(char::is_whitespace).map_or(text.len(), |i| w.end + i);
        let token = &text[start..end];
        !(token.contains("://") || token.contains("www."))
    });
}

/// Each `@npub1…` mention outside code, as `cmpTokenize` finds them.
fn npub_mentions(text: &str) -> Vec<Range<usize>> {
    const BECH: &[u8] = b"023456789acdefghjklmnpqrstuvwxyz";
    let code = code_spans(text);
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(at) = text[i..].find("@npub1").map(|o| i + o) {
        let end = at + 6 + 58;
        let ok = b.len() >= end && b[at + 6..end].iter().all(|c| BECH.contains(c));
        if ok && !code.iter().any(|r| r.start <= at && at < r.end) {
            out.push(at..end);
            i = end;
        } else {
            i = at + 1;
        }
    }
    out
}

/// The npubs a bio draws as names: bare, `@` or `nostr:`, and none inside a link.
fn bio_mentions(text: &str) -> Vec<Range<usize>> {
    let links = crate::markdown::find_urls(text);
    crate::markdown::find_npubs(text)
        .into_iter()
        .filter(|&(start, end, _)| !links.iter().any(|&(a, b)| start < b && end > a))
        .map(|(start, end, _)| start..end)
        .collect()
}

/// What an emoji's art occupies in the drawn text: 1.25em (`.cmp-twemoji`), an em space and a quarter-em.
const EMOJI_SLOT: &str = "\u{2003}\u{2005}";

/// Rubik has no em or quarter-em space, so a fallback font would pick the slot's width and lift the
/// line; `assets/fonts/VectorSlot.ttf` has only those two, at exactly 1em and 0.25em, on Rubik's metrics.
const SLOT_FAMILY: &str = "Vector Slot"; // i18n-exempt: font name

/// A span of content to draw as something else: its art, its label and the label's icon.
type Found = (Range<usize>, Option<gpui::ImageSource>, Option<String>, Option<&'static str>);

#[derive(Default)]
struct Fenced {
    fences: Vec<crate::decorate::Fence>,
    colors: Vec<(Range<usize>, Hsla)>,
}

impl Fenced {
    fn of(text: &str) -> Self {
        let fences = crate::decorate::fences(text);
        let mut colors = Vec::new();
        for f in fences.iter().filter(|f| !f.body.is_empty()) {
            let mut at = f.body.start;
            let body = &text[f.body.clone()];
            for (line, pieces) in body.split('\n').zip(crate::highlight::colored(body, &text[f.lang.clone()])) {
                // An ANSI line's pieces leave its escapes out, so they index nothing here.
                if pieces.iter().map(|p| p.0.len()).sum::<usize>() == line.len() {
                    let mut from = at;
                    for (piece, color) in pieces {
                        colors.push((from..from + piece.len(), color));
                        from += piece.len();
                    }
                }
                at += line.len() + 1;
            }
        }
        Self { fences, colors }
    }
}

/// Splits `runs` at every edge of `spans` and styles each piece with every span over it. Spans
/// may nest or overlap (`**<color=red>x</color>**`), so cutting at each edge keeps every piece
/// covered once and the lengths summing to the text.
fn deco_runs(runs: Vec<TextRun>, spans: &[(Range<usize>, crate::decorate::Deco)]) -> Vec<TextRun> {
    use crate::decorate::Deco;
    let mut cuts: Vec<usize> = spans.iter().flat_map(|(r, _)| [r.start, r.end]).collect();
    cuts.sort_unstable();
    cuts.dedup();
    let mut out = Vec::with_capacity(runs.len() + spans.len() * 2);
    let mut at = 0;
    for run in runs {
        let end = at + run.len;
        let mut from = at;
        let first = cuts.partition_point(|&c| c <= at);
        for &cut in cuts[first..].iter().take_while(|&&c| c < end).chain(std::iter::once(&end)) {
            if cut > from {
                let mut styled = TextRun { len: cut - from, ..run.clone() };
                let base = run.color;
                for (_, d) in spans.iter().filter(|(r, _)| r.start <= from && cut <= r.end) {
                    match d {
                        Deco::Mark => styled.color = base.opacity(0.4),
                        Deco::CodeMark => {
                            styled.color = base.opacity(0.4);
                            styled.font.family = crate::markdown::MONO.into();
                        }
                        Deco::Bold | Deco::Header => styled.font.weight = gpui::FontWeight::BOLD,
                        Deco::Italic => {
                            styled.font.style = gpui::FontStyle::Italic;
                            styled.color = base.opacity(0.7);
                        }
                        Deco::BoldItalic => {
                            styled.font.weight = gpui::FontWeight::BOLD;
                            styled.font.style = gpui::FontStyle::Italic;
                        }
                        Deco::Strike => {
                            styled.strikethrough = Some(gpui::StrikethroughStyle {
                                thickness: px(1.),
                                color: Some(base),
                            })
                        }
                        Deco::Spoiler => {}
                        Deco::Code | Deco::Block => styled.font.family = crate::markdown::MONO.into(),
                        Deco::Mention => {
                            styled.color = crate::theme::c(crate::theme::PRIMARY);
                            styled.font.weight = gpui::FontWeight::MEDIUM;
                        }
                        Deco::Subtext => styled.color = base.opacity(0.75),
                    }
                }
                out.push(styled);
                from = cut;
            }
        }
        at = end;
    }
    out
}

/// Recolours the parts of `runs` under `paint`, keeping each run's alpha.
fn paint_runs(runs: Vec<TextRun>, paint: &[(Range<usize>, Hsla)]) -> Vec<TextRun> {
    if paint.is_empty() {
        return runs;
    }
    let mut painted = Vec::with_capacity(runs.len() + paint.len() * 2);
    let mut at = 0;
    for run in runs {
        let end = at + run.len;
        let mut from = at;
        for (r, color) in paint.iter().filter(|(r, _)| r.start < end && r.end > at) {
            let (s, e) = (r.start.max(at).max(from), r.end.min(end));
            if e <= s {
                continue;
            }
            if s > from {
                painted.push(TextRun { len: s - from, ..run.clone() });
            }
            painted.push(TextRun { len: e - s, color: Hsla { a: run.color.a, ..*color }, ..run.clone() });
            from = e;
        }
        if end > from {
            painted.push(TextRun { len: end - from, ..run });
        }
        at = end;
    }
    painted
}

/// Shapes each emoji slot in [`SLOT_FAMILY`].
fn slot_runs(runs: Vec<TextRun>, slots: &[Range<usize>]) -> Vec<TextRun> {
    if slots.is_empty() {
        return runs;
    }
    let mut out = Vec::with_capacity(runs.len() + slots.len() * 2);
    let mut at = 0;
    for run in runs {
        let end = at + run.len;
        let mut from = at;
        for s in slots.iter().filter(|s| s.start < end && s.end > at) {
            let (a, b) = (s.start.max(at), s.end.min(end));
            if a > from {
                out.push(TextRun { len: a - from, ..run.clone() });
            }
            let mut slot = TextRun { len: b - a, ..run.clone() };
            slot.font.family = SLOT_FAMILY.into();
            slot.font.weight = gpui::FontWeight::NORMAL;
            slot.font.style = gpui::FontStyle::Normal;
            out.push(slot);
            from = b;
        }
        if end > from {
            out.push(TextRun { len: end - from, ..run });
        }
        at = end;
    }
    out
}

/// How a field draws: the composer's, or a login field's.
#[derive(Clone)]
pub struct Look {
    pub family: &'static str,
    pub weight: gpui::FontWeight,
    pub size: Pixels,
    pub line_height: Pixels,
    pub color: Hsla,
    pub placeholder: Hsla,
    /// Shows a bullet per character, as a password field does.
    pub masked: bool,
    /// The size bullets take once something is typed.
    pub masked_size: Option<Pixels>,
    /// Holds a password or key, also while it is shown: a phone's keyboard mustn't learn it.
    pub secret: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            family: RUBIK,
            weight: gpui::FontWeight::NORMAL,
            size: px(15.),
            line_height: px(21.),
            color: white_a(0.85),
            placeholder: white_a(0.38),
            masked: false,
            masked_size: None,
            secret: false,
        }
    }
}

/// How far a code block's panel reaches past the text on each side.
const CODE_BLEED: Pixels = px(6.);

const BULLET: &str = "\u{2022}";

/// The drawn text as shaped: each hard line with its byte start and top.
struct Layout {
    text: SharedString,
    lines: Vec<(usize, Pixels, Para)>,
    line_height: Pixels,
    /// The field's width, which a right-to-left paragraph's rows are set against.
    width: Pixels,
    /// Centred within this width, each visual row on its own.
    align: Option<Pixels>,
    right: bool,
}

/// A hard line as shaped.
enum Para {
    /// GPUI's own wrapping, which keeps glyphs in byte order: text with no right-to-left run.
    Plain(WrappedLine),
    Bidi(BidiPara),
}

/// A line broken into rows in reading order, each shaped behind a mark that fixes the
/// paragraph's direction, so every row is reordered on its own as a browser does.
struct BidiPara {
    rows: Vec<Row>,
    rtl: bool,
    len: usize,
}

struct Row {
    /// Bytes of the hard line.
    range: Range<usize>,
    line: gpui::ShapedLine,
    /// Glyph clusters left to right.
    cells: Vec<Cell>,
}

/// A glyph cluster: the row bytes it draws, where, and which way its text runs.
#[derive(Clone)]
struct Cell {
    range: Range<usize>,
    x: Pixels,
    w: Pixels,
    rtl: bool,
}

const LRM: &str = "\u{200e}";
const RLM: &str = "\u{200f}";

/// `dir="auto"` while the UI reads right to left; left to right otherwise, as Tauri's textarea.
fn para_rtl(line: &str) -> bool {
    gpui::layout_rtl()
        && line
            .chars()
            .find_map(|ch| match unicode_bidi::bidi_class(ch) {
                unicode_bidi::BidiClass::L => Some(false),
                unicode_bidi::BidiClass::R | unicode_bidi::BidiClass::AL => Some(true),
                _ => None,
            })
            .unwrap_or(true)
}

fn needs_bidi(line: &str) -> bool {
    crate::inline::has_rtl(line) || para_rtl(line)
}

/// `runs` cut to `range`, the first widened over a `lead`-byte mark.
fn clip_runs(runs: &[TextRun], range: Range<usize>, lead: usize) -> Vec<TextRun> {
    let mut out = Vec::new();
    let mut at = 0;
    for run in runs {
        let (s, e) = (at.max(range.start), (at + run.len).min(range.end));
        at += run.len;
        if s < e {
            out.push(TextRun { len: e - s, ..run.clone() });
        }
    }
    match out.first_mut() {
        Some(first) => first.len += lead,
        None => {
            if let Some(run) = runs.last() {
                out.push(TextRun { len: lead, ..run.clone() });
            }
        }
    }
    out
}

/// The clusters of a line shaped behind a `lead`-byte mark, left to right, in its own bytes.
fn cells(line: &gpui::ShapedLine, lead: usize) -> Vec<Cell> {
    let text = line.text.as_str();
    let levels = unicode_bidi::BidiInfo::new(text, None).levels;
    let glyphs: Vec<(usize, Pixels)> = line
        .runs
        .iter()
        .flat_map(|r| r.glyphs.iter().map(|g| (g.index, g.position.x)))
        .collect();
    let mut starts: Vec<usize> = glyphs.iter().map(|g| g.0).filter(|&i| i >= lead).collect();
    starts.sort_unstable();
    starts.dedup();
    // A shaper may fold the mark into the first letter's cluster.
    let mark_alone = starts.first() == Some(&lead);
    // Glyphs come in either visual order, so each cluster starts at its leftmost glyph.
    let mut left: std::collections::BTreeMap<usize, Pixels> = std::collections::BTreeMap::new();
    for &(raw, x) in &glyphs {
        let index = if raw < lead && !mark_alone { lead } else { raw };
        if index >= lead && index < text.len() {
            left.entry(index).and_modify(|l| *l = (*l).min(x)).or_insert(x);
        }
    }
    let mut out: Vec<Cell> = left
        .into_iter()
        .map(|(index, x)| {
            let end = starts.get(starts.partition_point(|&s| s <= index)).copied().unwrap_or(text.len());
            Cell {
                range: index - lead..end - lead,
                x,
                w: px(0.),
                rtl: levels.get(index).is_some_and(|l| l.is_rtl()),
            }
        })
        .collect();
    out.sort_by(|a, b| f32::from(a.x).total_cmp(&f32::from(b.x)));
    for k in 0..out.len() {
        let next = out.get(k + 1).map_or(line.width, |n| n.x);
        out[k].w = (next - out[k].x).max(px(0.));
    }
    out
}

impl Row {
    fn width(&self) -> Pixels {
        self.line.width
    }

    /// Where the caret before row byte `k` sits: the leading edge of what follows it, else the
    /// trailing edge of what precedes it.
    fn caret_x(&self, k: usize) -> Pixels {
        if let Some(c) = self.cells.iter().find(|c| c.range.start == k) {
            return if c.rtl { c.x + c.w } else { c.x };
        }
        if let Some(c) = self.cells.iter().find(|c| c.range.contains(&k)) {
            let f = (k - c.range.start) as f32 / c.range.len() as f32;
            return if c.rtl { c.x + c.w * (1. - f) } else { c.x + c.w * f };
        }
        if let Some(c) = self.cells.iter().find(|c| c.range.end == k) {
            return if c.rtl { c.x } else { c.x + c.w };
        }
        px(0.)
    }

    /// The row byte nearest `x`: the cluster under it, before or after by which half.
    fn index_at(&self, x: Pixels) -> usize {
        let Some(c) = self.cells.iter().find(|c| x < c.x + c.w).or(self.cells.last()) else {
            return 0;
        };
        if c.rtl == (x < c.x + c.w / 2.) { c.range.end } else { c.range.start }
    }

    /// The stretches `range` (row bytes) covers, left to right.
    fn spans(&self, range: Range<usize>) -> Vec<(Pixels, Pixels)> {
        let mut hit: Vec<(Pixels, Pixels)> = self
            .cells
            .iter()
            .filter(|c| c.range.start < range.end && range.start < c.range.end)
            .map(|c| (c.x, c.x + c.w))
            .collect();
        hit.sort_by(|a, b| f32::from(a.0).total_cmp(&f32::from(b.0)));
        let mut out: Vec<(Pixels, Pixels)> = Vec::with_capacity(hit.len());
        for (a, b) in hit {
            match out.last_mut() {
                Some(last) if a <= last.1 + px(0.5) => last.1 = last.1.max(b),
                _ => out.push((a, b)),
            }
        }
        out
    }
}

impl BidiPara {
    fn shape(text: &str, runs: &[TextRun], font_size: Pixels, wrap: Option<Pixels>, window: &Window) -> Self {
        let rtl = para_rtl(text);
        let mark = if rtl { RLM } else { LRM };
        let shape = |range: Range<usize>| {
            let line = window.text_system().shape_line(
                format!("{mark}{}", &text[range.clone()]).into(),
                font_size,
                &clip_runs(runs, range.clone(), mark.len()),
                None,
            );
            let cells = cells(&line, mark.len());
            Row { range, line, cells }
        };
        let whole = shape(0..text.len());
        let Some(wrap) = wrap.filter(|w| whole.width() > *w) else {
            return Self { rows: vec![whole], rtl, len: text.len() };
        };
        // Break in reading order: after the last space that fits, else before the cluster
        // that overflows.
        let mut order = whole.cells.clone();
        order.sort_by_key(|c| c.range.start);
        let mut breaks = Vec::new();
        let (mut row_start, mut w, mut last_space) = (0, px(0.), None::<(usize, Pixels)>);
        for c in &order {
            let space = text[c.range.clone()].chars().all(char::is_whitespace);
            if !space && w + c.w > wrap && c.range.start > row_start {
                match last_space.take().filter(|(b, _)| *b > row_start) {
                    Some((b, wb)) => {
                        breaks.push(b);
                        row_start = b;
                        w -= wb;
                    }
                    None => {
                        breaks.push(c.range.start);
                        row_start = c.range.start;
                        w = px(0.);
                    }
                }
            }
            w += c.w;
            if space {
                last_space = Some((c.range.end, w));
            }
        }
        let mut rows = Vec::with_capacity(breaks.len() + 1);
        let mut at = 0;
        for b in breaks.into_iter().chain([text.len()]) {
            rows.push(shape(at..b));
            at = b;
        }
        Self { rows, rtl, len: text.len() }
    }

    /// The row a caret before line byte `k` sits on: a break starts the next row.
    fn row_of(&self, k: usize) -> usize {
        self.rows
            .iter()
            .position(|r| k < r.range.end)
            .unwrap_or(self.rows.len().saturating_sub(1))
    }
}

impl Para {
    fn len(&self) -> usize {
        match self {
            Para::Plain(l) => l.len(),
            Para::Bidi(b) => b.len,
        }
    }

    fn height(&self, line_height: Pixels) -> Pixels {
        match self {
            Para::Plain(l) => l.size(line_height).height,
            Para::Bidi(b) => line_height * b.rows.len().max(1) as f32,
        }
    }

    fn width(&self) -> Pixels {
        match self {
            Para::Plain(l) => l.width(),
            Para::Bidi(b) => b.rows.iter().map(Row::width).fold(px(0.), Pixels::max),
        }
    }
}

impl Layout {
    fn shape(
        text: SharedString,
        runs: &[TextRun],
        font_size: Pixels,
        wrap: Option<Pixels>,
        width: Pixels,
        line_height: Pixels,
        window: &Window,
    ) -> Self {
        let shaped = window
            .text_system()
            .shape_text(text.clone(), font_size, runs, wrap, None)
            .unwrap_or_default();
        let mut lines = Vec::with_capacity(shaped.len());
        let (mut start, mut y) = (0, px(0.));
        for line in shaped {
            let len = line.len();
            let hard = &text[start..start + len];
            let para = if needs_bidi(hard) {
                let runs = clip_runs(runs, start..start + len, 0);
                Para::Bidi(BidiPara::shape(hard, &runs, font_size, wrap, window))
            } else {
                Para::Plain(line)
            };
            let h = para.height(line_height);
            lines.push((start, y, para));
            start += len + 1;
            y += h;
        }
        Self {
            text,
            lines,
            line_height,
            width,
            align: None,
            right: false,
        }
    }

    fn has_bidi(&self) -> bool {
        self.lines.iter().any(|(_, _, p)| matches!(p, Para::Bidi(_)))
    }

    /// Whether the hard line holding `index` reads right to left.
    fn rtl_at(&self, index: usize) -> bool {
        matches!(self.line_at(index), Some((_, _, Para::Bidi(b))) if b.rtl)
    }

    /// How far a centred row sits right of the left edge.
    fn shift(&self, line: &WrappedLine, row: usize) -> Pixels {
        let Some(aw) = self.align else { return px(0.) };
        let x = |b: &gpui::WrapBoundary| {
            line.unwrapped_layout.runs[b.run_ix].glyphs[b.glyph_ix]
                .position
                .x
        };
        let start = if row == 0 {
            px(0.)
        } else {
            line.wrap_boundaries.get(row - 1).map(x).unwrap_or(px(0.))
        };
        let end = line
            .wrap_boundaries
            .get(row)
            .map(x)
            .unwrap_or(line.unwrapped_layout.width);
        let room = (aw - (end - start)).max(px(0.));
        if self.right { room } else { room / 2. }
    }

    /// How far a reordered row sits right of the left edge.
    fn row_x(&self, para: &BidiPara, row: &Row) -> Pixels {
        let room = (self.align.unwrap_or(self.width) - row.width()).max(px(0.));
        match self.align {
            Some(_) if self.right => room,
            Some(_) => room / 2.,
            None if para.rtl => room,
            None => px(0.),
        }
    }

    fn height(&self) -> Pixels {
        self.lines
            .last()
            .map(|(_, y, l)| *y + l.height(self.line_height))
            .unwrap_or(self.line_height)
            .max(self.line_height)
    }

    fn first_width(&self) -> Pixels {
        self.lines.first().map(|(_, _, l)| l.width()).unwrap_or_default()
    }

    fn line_at(&self, index: usize) -> Option<&(usize, Pixels, Para)> {
        self.lines
            .iter()
            .rev()
            .find(|(start, _, _)| *start <= index)
    }

    /// The char boundary after `index`.
    fn after(&self, index: usize) -> usize {
        index + self.text.get(index..).and_then(|t| t.chars().next()).map_or(0, char::len_utf8)
    }

    /// Where something opening at `index` is drawn: at a soft wrap `position` answers with the
    /// end of the row above.
    fn opening(&self, index: usize, end: usize) -> Point<Pixels> {
        let at = self.position(index);
        let second = self.after(index);
        if second <= end {
            let y = self.position(second).y;
            if y > at.y {
                return point(px(0.), y);
            }
        }
        at
    }

    /// Where `index` sits, from the text's top left.
    fn position(&self, index: usize) -> Point<Pixels> {
        let Some((start, y, para)) = self.line_at(index) else {
            return point(px(0.), px(0.));
        };
        let local = index.saturating_sub(*start).min(para.len());
        match para {
            Para::Plain(line) => {
                let p = line
                    .position_for_index(local, self.line_height)
                    .unwrap_or(point(line.width(), px(0.)));
                let row = (p.y / self.line_height).floor() as usize;
                point(p.x + self.shift(line, row), p.y + *y)
            }
            Para::Bidi(b) => {
                let r = b.row_of(local);
                let Some(row) = b.rows.get(r) else {
                    return point(self.row_x(b, &b.rows[0]), *y);
                };
                let x = self.row_x(b, row) + row.caret_x(local - row.range.start);
                point(x, *y + self.line_height * r as f32)
            }
        }
    }

    fn index_at(&self, p: Point<Pixels>) -> usize {
        let Some((start, y, para)) = self
            .lines
            .iter()
            .rev()
            .find(|(_, y, _)| *y <= p.y)
            .or(self.lines.first())
        else {
            return 0;
        };
        let h = para.height(self.line_height);
        let ly = (p.y - *y).clamp(px(0.), (h - px(1.)).max(px(0.)));
        match para {
            Para::Plain(line) => {
                let shift = self.shift(line, (ly / self.line_height).floor() as usize);
                let local = point((p.x - shift).max(px(0.)), ly);
                let i = match line.closest_index_for_position(local, self.line_height) {
                    Ok(i) | Err(i) => i,
                };
                start + i.min(line.len())
            }
            Para::Bidi(b) => {
                let r = ((ly / self.line_height).floor() as usize).min(b.rows.len().saturating_sub(1));
                let Some(row) = b.rows.get(r) else { return *start };
                start + row.range.start + row.index_at(p.x - self.row_x(b, row))
            }
        }
    }

    /// The stretches `range` covers, `(left, right, top)` row by row. A range running on past
    /// a row's end fills it to `full`, as a selection across lines does.
    fn spans(&self, range: Range<usize>, full: Pixels) -> Vec<(Pixels, Pixels, Pixels)> {
        let mut out = Vec::new();
        if range.is_empty() {
            return out;
        }
        for (start, y, para) in &self.lines {
            let end = start + para.len();
            if range.end <= *start || range.start > end {
                continue;
            }
            let (a, b) = (range.start.max(*start), range.end.min(end));
            match para {
                Para::Plain(_) => {
                    let (pa, pb) = (self.position(a), self.position(b));
                    let on = range.end > end;
                    let row = |p: Point<Pixels>| ((p.y - *y) / self.line_height).round() as usize;
                    for r in row(pa)..=row(pb) {
                        let top = *y + self.line_height * r as f32;
                        let x0 = if r == row(pa) { pa.x } else { px(0.) };
                        let x1 = if r == row(pb) && !on { pb.x } else { full };
                        if x1 > x0 {
                            out.push((x0, x1, top));
                        }
                    }
                }
                Para::Bidi(bp) => {
                    for (r, row) in bp.rows.iter().enumerate() {
                        let (ra, rb) = (row.range.start + start, row.range.end + start);
                        if b <= ra || a >= rb {
                            continue;
                        }
                        let x = self.row_x(bp, row);
                        let top = *y + self.line_height * r as f32;
                        for (x0, x1) in row.spans(a.max(ra) - ra..b.min(rb) - ra) {
                            out.push((x + x0, x + x1, top));
                        }
                    }
                }
            }
        }
        out
    }
}

impl TextInput {
    /// Whether the caret's line reads right to left, where ← and → swap meaning.
    fn rtl_caret(&self) -> bool {
        self.last_layout.as_ref().is_some_and(|l| l.rtl_at(self.to_display(self.cursor_offset())))
    }

    fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.rtl_caret() { self.forth(window, cx) } else { self.back(window, cx) }
    }

    fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.rtl_caret() { self.back(window, cx) } else { self.forth(window, cx) }
    }

    fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edges && self.selected_range == (0..0) {
            return cx.emit(Edge::Start);
        }
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx)
        }
    }

    fn forth(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let end = self.content.len();
        if self.edges && self.selected_range == (end..end) {
            return cx.emit(Edge::End);
        }
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx)
        }
    }

    fn select_left(&mut self, _: &SelectLeft, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.cursor_offset();
        let to = if self.rtl_caret() { self.next_boundary(at) } else { self.previous_boundary(at) };
        self.select_to(to, window, cx);
    }

    fn select_right(&mut self, _: &SelectRight, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.cursor_offset();
        let to = if self.rtl_caret() { self.previous_boundary(at) } else { self.next_boundary(at) };
        self.select_to(to, window, cx);
    }

    fn select_all(&mut self, _: &SelectAll, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx)
    }

    fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, window, cx);
    }

    fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), window, cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.edges && self.content.is_empty() {
            return cx.emit(Edge::Empty);
        }
        if self.selected_range.is_empty() {
            self.deleting = true;
            let from = self.beside_hidden(self.cursor_offset(), false);
            let prev = self.previous_boundary(from);
            if from == prev {
                window.play_system_bell();
                return;
            }
            self.select_to(prev, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.edges && self.content.is_empty() {
            return cx.emit(Edge::Empty);
        }
        if self.selected_range.is_empty() {
            self.deleting = true;
            let from = self.beside_hidden(self.cursor_offset(), true);
            let next = self.next_boundary(from);
            if from == next {
                window.play_system_bell();
                return;
            }
            self.select_to(next, window, cx)
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    /// A press in the padding around the field: as a press on its nearest line. Whether it was.
    pub fn press_beside(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(b) = self.last_bounds else { return false };
        if b.contains(&event.position) {
            return false;
        }
        let mut e = event.clone();
        e.position.x = e.position.x.clamp(b.left(), b.right() - px(1.));
        e.position.y = e.position.y.clamp(b.top() + px(1.), b.bottom() - px(1.));
        window.focus(&self.focus_handle, cx);
        // A card around the field must not take the focus back.
        window.prevent_default();
        self.on_mouse_down(&e, window, cx);
        true
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        pressed_text_field();
        self.is_selecting = true;
        self.menu = None;
        self.menu_picked = None;
        if crate::touchsel::touch() {
            // One selection at a time under the finger.
            crate::select::clear();
        }
        crate::keyboard::raise(window, cx);
        let at = self.index_for_mouse_position(event.position);
        if event.modifiers.shift {
            self.select_to(at, window, cx);
            return;
        }
        let span = match event.click_count {
            0 | 1 => return self.move_to(at, window, cx),
            2 if !self.look.masked => self.word_around(at),
            2 => 0..self.content.len(),
            _ => self.line_around(at),
        };
        // A word or line stays picked: a drag after the press doesn't fold it back to a caret.
        self.is_selecting = false;
        self.marked_range = None;
        self.selected_range = span;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    #[cfg(test)]
    pub(crate) fn fmt_stands_for_test(&self) -> Option<Bounds<Pixels>> {
        self.fmt.as_ref()?.stands
    }

    /// The colours the text is drawn in, and how far each goes.
    #[cfg(test)]
    pub(crate) fn drawn_for_test(&self) -> Vec<(usize, Hsla)> {
        let len = self.to_display(self.content.len());
        let run = TextRun { len, font: gpui::font(crate::theme::INTER), color: gpui::white(), background_color: None, underline: None, strikethrough: None };
        let mut out: Vec<(usize, Hsla)> = Vec::new();
        for r in self.decorate(vec![run], &[]) {
            match out.last_mut().filter(|l| l.1 == r.color) {
                Some(l) => l.0 += r.len,
                None => out.push((r.len, r.color)),
            }
        }
        out
    }

    #[cfg(test)]
    pub(crate) fn fmt_strayed_for_test(&self) -> bool {
        self.fmt_strayed()
    }

    #[cfg(test)]
    pub(crate) fn words_for_test(&self) -> String {
        self.content[self.picked_words()].to_string()
    }

    #[cfg(test)]
    pub(crate) fn selection_for_test(&self) -> String {
        self.content[self.selected_range.clone()].to_string()
    }

    /// The middle of the character at `offset`, on screen.
    #[cfg(test)]
    pub(crate) fn point_for_test(&self, offset: usize) -> Point<Pixels> {
        let (bounds, layout) = (self.last_bounds.unwrap(), self.last_layout.as_ref().unwrap());
        bounds.origin + layout.position(offset) + point(px(1.), layout.line_height / 2.)
    }

    #[cfg(test)]
    pub(crate) fn start_for_test(&self) -> (Point<Pixels>, Pixels) {
        self.sel_ends.map(|e| (e.0, e.2)).unwrap()
    }

    #[cfg(test)]
    pub(crate) fn end_for_test(&self) -> (Point<Pixels>, Pixels) {
        self.sel_ends.map(|e| (e.1, e.2)).unwrap()
    }

    /// Whether a press at `at`, outside the field, is still the field's own: on its menu, which
    /// covers the window, or on the bar over its selection.
    pub(crate) fn keeps_keyboard(&self, at: Point<Pixels>) -> bool {
        self.menu.is_some() || !self.selected_range.is_empty() && (crate::touchsel::covers("field-sel", at) || self.fmt_covers(at))
    }

    /// A step back: the style editor into its bar, else a selection to a caret at its end. False
    /// without either.
    pub(crate) fn collapse_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.fmt_fold(window, cx) {
            return true;
        }
        if self.selected_range.is_empty() {
            return false;
        }
        self.move_to(self.selected_range.end, window, cx);
        true
    }

    /// What the bar over a finger's selection offers, and the way into the style editor.
    fn touch_actions(&self, cx: &mut Context<Self>) -> crate::touchsel::Actions {
        use crate::touchsel::Act;
        let entity = cx.entity();
        let act = |label: SharedString, run: fn(&mut Self, &mut Window, &mut Context<Self>)| {
            let entity = entity.clone();
            let act: Act = std::rc::Rc::new(move |window, cx| entity.update(cx, |this, cx| run(this, window, cx)));
            (label, act)
        };
        let mut plain = Vec::new();
        if !self.look.masked {
            plain.push(act(crate::t::composer_cut(), |this, w, cx| this.cut(&Cut, w, cx)));
            plain.push(act(crate::t::composer_copy(), |this, w, cx| {
                this.copy(&Copy, w, cx);
                this.move_to(this.selected_range.end, w, cx);
            }));
        }
        plain.push(act(crate::t::composer_paste(), |this, w, cx| this.paste(&Paste, w, cx)));
        if self.selected_range != (0..self.content.len()) {
            plain.push(act(crate::t::composer_select_all(), |this, w, cx| this.select_all(&SelectAll, w, cx)));
        }
        let style = self.fmt_offered().then(|| act(crate::t::composer_fmt_style(), |this, _, cx| this.fmt_unfold(cx)));
        crate::touchsel::Actions { plain, style }
    }

    /// The handles and the bar over a selection made by finger.
    fn touch_selection(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        use crate::touchsel::{Drag, Grip};
        let entity = cx.entity();
        let actions = self.touch_actions(cx);
        let unfolded = self.fmt_unfolded();
        let drag: Drag = {
            let entity = entity.clone();
            std::rc::Rc::new(move |grip, phase, at, window, cx| {
                entity.update(cx, |this, cx| match phase {
                    gpui::TouchPhase::Started => this.selection_reversed = grip == Grip::Start,
                    gpui::TouchPhase::Moved => {
                        let to = this.index_for_mouse_position(at);
                        let held = if this.selection_reversed { this.selected_range.end } else { this.selected_range.start };
                        // A handle never closes the selection to a caret.
                        let hidden = this.hidden();
                        if hidden.to_view(to) != hidden.to_view(held) {
                            this.select_to(to, window, cx);
                        }
                    }
                    _ => cx.notify(),
                })
            })
        };
        let read = cx.entity();
        crate::touchsel::overlay(
            "field-sel",
            move |_, window, cx| {
                let (a, b, line, within) = read.read(cx).sel_ends?;
                let top = a.y.min(b.y) - line;
                let (left, right) = if a.y == b.y { (a.x.min(b.x), a.x.max(b.x)) } else { (within.left(), within.right()) };
                let safe = crate::kit::safe_size(window);
                let insets = window.insets().effective();
                Some(crate::touchsel::Ends {
                    start: Some(a),
                    end: Some(b),
                    line,
                    area: Bounds::from_corners(point(left, top), point(right, a.y.max(b.y))),
                    within,
                    space: Bounds::new(point(insets.left, insets.top), safe),
                })
            },
            actions,
            !unfolded,
            Some(drag),
        )
    }

    /// The run under `offset`: word characters, punctuation or spaces, as a double-click picks.
    fn word_around(&self, offset: usize) -> Range<usize> {
        let hidden = self.hidden();
        if !hidden.is_empty() {
            let r = hidden.span(word_around_in(&hidden.read(&self.content, 0..self.content.len()), hidden.to_view(offset)));
            return self.out_of_sub(r.start, false)..self.out_of_sub(r.end, true);
        }
        let r = word_around_in(&self.content, offset);
        self.out_of_sub(r.start, false)..self.out_of_sub(r.end, true)
    }

    /// The line holding `offset`, without its break.
    fn line_around(&self, offset: usize) -> Range<usize> {
        let start = self.content[..offset].rfind('\n').map_or(0, |i| i + 1);
        let end = self.content[offset..].find('\n').map_or(self.content.len(), |i| offset + i);
        start..end
    }

    /// Right-click: the edit menu at the press, with the caret moved there unless it lands in
    /// the selection.
    fn on_right_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        let at = self.index_for_mouse_position(event.position);
        let word = self
            .spell
            .as_ref()
            .filter(|s| *s.text == *self.content)
            .and_then(|s| s.words.iter().find(|r| r.start <= at && at <= r.end).cloned());
        if let Some(word) = word {
            if self.selected_range != word {
                self.menu_picked = Some(word.clone());
            }
            // A misspelled word is picked whole, as WebKit does, so a guess replaces it.
            let checker = crate::spell::backend();
            let later = self.content.get(word.clone()).and_then(|w| checker.guess_later(w));
            self.selected_range = word.clone();
            self.selection_reversed = false;
            self.marked_range = None;
            window.notify_text_selection_changed(&self.focus_handle);
            if let Some(job) = later {
                self.guess_then_menu(word, job, event.position, window, cx);
                cx.stop_propagation();
                cx.notify();
                return;
            }
            let guesses = checker.guesses(&self.content, word.clone()).into_iter().take(SPELL_GUESSES).collect();
            if let Some(sp) = self.spell.as_mut() {
                sp.menu = Some((word, guesses));
                sp.asking = None;
            }
        } else {
            if let Some(sp) = self.spell.as_mut() {
                sp.menu = None;
                sp.asking = None;
            }
            if !(self.selected_range.start <= at && at <= self.selected_range.end) {
                self.move_to(at, window, cx);
            }
        }
        self.menu = Some(event.position);
        cx.stop_propagation();
        cx.notify();
    }

    /// Opens the edit menu once `job` has the word's guesses, unless the field moved on.
    fn guess_then_menu(&mut self, word: Range<usize>, job: crate::spell::Guesses, at: gpui::Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        let text = self.content.shared();
        let job = cx.background_executor().spawn(async move { job() });
        let asking = cx.spawn_in(window, async move |this, cx| {
            let mut guesses = job.await;
            guesses.truncate(SPELL_GUESSES);
            this.update_in(cx, |t, window, cx| {
                if *t.content != *text || t.selected_range != word || !t.focus_handle.is_focused(window) {
                    return;
                }
                if let Some(sp) = t.spell.as_mut() {
                    sp.menu = Some((word, guesses));
                    t.menu = Some(at);
                    cx.notify();
                }
            })
            .ok();
        });
        if let Some(sp) = self.spell.as_mut() {
            sp.menu = None;
            sp.asking = Some(asking);
        }
    }

    /// The browser's menu over the field (Vector Web): the field takes the caret as for its own.
    fn native_menu<E: gpui::InteractiveElement>(&self, el: E, cx: &mut Context<Self>) -> E {
        #[cfg(target_family = "wasm")]
        {
            el.on_mouse_down(
                crate::nativemenu::PROBE,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    this.on_right_down(event, window, cx);
                    this.menu = None;
                    if let Some(spell) = this.spell.as_mut() {
                        spell.menu = None;
                        spell.asking = None;
                    }
                    crate::nativemenu::offer(crate::nativemenu::Under::Field);
                }),
            )
        }
        #[cfg(not(target_family = "wasm"))]
        {
            let _ = cx;
            el
        }
    }

    fn edit_menu(&self) -> Vec<crate::kit::MenuItem> {
        use crate::kit::MenuItem;
        let picked = !self.selected_range.is_empty() && !self.look.masked;
        let mut items = Vec::new();
        if let Some((_, guesses)) = self.spell.as_ref().and_then(|s| s.menu.as_ref()) {
            if guesses.is_empty() {
                items.push(MenuItem::new(crate::t::composer_spell_no_guesses(), "").disabled(true));
            }
            items.extend(guesses.iter().map(|g| MenuItem::new(g.clone(), "")));
            items.push(MenuItem::divider());
            items.push(MenuItem::new(crate::t::composer_spell_ignore(), ""));
            items.push(MenuItem::new(crate::t::composer_spell_learn(), ""));
            items.push(MenuItem::divider());
        }
        items.extend([
            MenuItem::new(crate::t::composer_cut(), "").disabled(!picked),
            MenuItem::new(crate::t::composer_copy(), "").disabled(!picked),
            MenuItem::new(crate::t::composer_paste(), ""),
            MenuItem::divider(),
            MenuItem::new(crate::t::composer_select_all(), "").disabled(self.content.is_empty()),
        ]);
        items
    }

    fn on_edit_menu(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        let spell = self.spell.as_mut().and_then(|s| s.menu.take());
        let ix = match spell {
            Some((word, guesses)) => {
                // Guesses (or the one "No Guesses Found"), a divider, Ignore, Learn, a divider.
                let shown = guesses.len().max(1);
                let still = self.content.get(word.clone()).is_some();
                match ix.checked_sub(shown) {
                    None if still && ix < guesses.len() => {
                        self.marked_range = None;
                        self.selected_range = word;
                        self.write(&guesses[ix], window, cx);
                        return;
                    }
                    Some(1) | Some(2) if still => {
                        let w = self.content[word].to_string();
                        if ix - shown == 1 {
                            crate::spell::backend().ignore(&w);
                        } else {
                            crate::spell::backend().learn(&w);
                        }
                        let caret = self.selected_range.end;
                        self.selected_range = caret..caret;
                        self.spell_check();
                        cx.notify();
                        return;
                    }
                    Some(n) if n >= 4 => n - 4,
                    _ => return cx.notify(),
                }
            }
            None => ix,
        };
        match ix {
            0 => self.cut(&Cut, window, cx),
            1 => self.copy(&Copy, window, cx),
            2 => self.paste(&Paste, window, cx),
            4 => self.select_all(&SelectAll, window, cx),
            _ => {}
        }
        cx.notify();
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.is_selecting) && self.fmt.is_some() {
            cx.notify();
        }
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse_position(event.position), window, cx);
        }
    }

    /// A pointer selecting text, followed wherever it goes.
    fn drag_to(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_selecting {
            return;
        }
        // The release can be lost to another window.
        if event.pressed_button != Some(MouseButton::Left) {
            self.is_selecting = false;
            return cx.notify();
        }
        self.drag_at = event.position;
        self.drag_select(px(0.), window, cx);
        if self.drag_tick.is_none() && self.drag_push().is_some() {
            self.drag_tick = Some(web_time::Instant::now());
            Self::drag_frame(window, cx);
        }
    }

    /// The box the text shows in.
    fn drag_view(&self) -> Option<Bounds<Pixels>> {
        if self.multiline.is_some() {
            return Some(self.scroll.bounds());
        }
        let mut view = self.last_bounds?;
        view.origin.x += self.hscroll.get();
        view.size.width -= self.hscroll.get();
        Some(view)
    }

    /// How far past an edge the pointer is (negative: the top or left), and how much text is
    /// still out of view that way. A multiline field scrolls down, a one-line one sideways.
    fn drag_push(&self) -> Option<(Pixels, Pixels)> {
        let view = self.drag_view()?;
        let (at, lo, hi, scrolled, max) = if self.multiline.is_some() {
            (self.drag_at.y, view.top(), view.bottom(), -self.scroll.offset().y, self.scroll.max_offset().y)
        } else {
            let text = self.last_layout.as_ref()?.first_width();
            let sx = self.hscroll.get();
            (self.drag_at.x, view.left(), view.right(), sx, text - (view.size.width - px(2.)))
        };
        let (lo, hi) = (lo + DRAG_EDGE, hi - DRAG_EDGE);
        if at < lo && scrolled > px(0.5) {
            Some((at - lo, scrolled))
        } else if at > hi && max - scrolled > px(0.5) {
            Some((at - hi, max - scrolled))
        } else {
            None
        }
    }

    /// Selects to the pointer. While there is more text past the edge it is held beyond, that
    /// is the line at the edge; `moved` is what has scrolled since the text was last drawn.
    fn drag_select(&mut self, moved: Pixels, window: &Window, cx: &mut Context<Self>) {
        let mut at = self.drag_at;
        let held = self.drag_push().is_some() || moved != px(0.);
        if held && let Some(view) = self.drag_view() {
            at.y = at.y.min(view.bottom() - px(1.)).max(view.top() + px(1.));
            if self.multiline.is_some() {
                at.y += moved;
            } else {
                at.x = at.x.min(view.right() - px(2.)).max(view.left()) + moved;
            }
        }
        self.select_to(self.index_for_mouse_position(at), window, cx);
        // The drag sets the pace; snapping the caret's line into view would jump ahead of it.
        if held {
            self.reveal = false;
        }
    }

    /// Scrolls toward a held pointer for `dt` seconds, faster the further out it is. Whether
    /// there is more to go.
    fn drag_scroll(&mut self, dt: f32, window: &Window, cx: &mut Context<Self>) -> bool {
        if !self.is_selecting {
            return false;
        }
        let Some((past, room)) = self.drag_push() else { return false };
        let speed = (60. + f32::from(past).abs() * 12.).min(2400.);
        let step = px(speed * dt).min(room);
        let step = if past < px(0.) { -step } else { step };
        if self.multiline.is_some() {
            let mut offset = self.scroll.offset();
            offset.y -= step;
            self.scroll.set_offset(offset);
        } else {
            self.hscroll.set(self.hscroll.get() + step);
        }
        self.drag_select(step, window, cx);
        true
    }

    fn drag_frame(window: &Window, cx: &mut Context<Self>) {
        let this = cx.weak_entity();
        window.on_next_frame(move |window, cx| {
            this.update(cx, |this, cx| {
                let Some(last) = this.drag_tick.take() else { return };
                let now = web_time::Instant::now();
                // A stalled frame must not leap.
                if this.drag_scroll((now - last).as_secs_f32().min(0.05), window, cx) {
                    this.drag_tick = Some(now);
                    Self::drag_frame(window, cx);
                }
            })
            .ok();
        });
    }

    fn show_character_palette(
        &mut self,
        _: &ShowCharacterPalette,
        window: &mut Window,
        _: &mut Context<Self>,
    ) {
        window.show_character_palette();
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        // The selection is what's replaced, not a word the keyboard is still composing.
        self.marked_range = None;
        if let Some((bytes, name)) = crate::fileclip::read_private(cx) {
            cx.emit(Pasted::Held { bytes, name });
            return;
        }
        #[cfg(target_os = "android")]
        if crate::android::clipboard_has_files() {
            cx.emit(Pasted::Clipboard);
            return;
        }
        let files = crate::fileclip::read(cx);
        if !files.is_empty() {
            cx.emit(Pasted::Paths(files));
            return;
        }
        let item = cx.read_from_clipboard();
        // A Paste picked from Vector's own menu or keys: the page has to ask the browser.
        #[cfg(target_family = "wasm")]
        if item.is_none() {
            let read = cx.read_from_clipboard_async();
            return cx
                .spawn_in(window, async move |this, cx| match read.await {
                    Ok(item) => {
                        this.update_in(cx, |this, window, cx| this.paste_item(item, window, cx)).ok();
                    }
                    Err(e) => log::warn!("clipboard read: {e}"),
                })
                .detach();
        }
        self.paste_item(item, window, cx);
    }

    /// What a paste brings: a picture or files go to the composer's attachments, text is typed.
    fn paste_item(&mut self, item: Option<gpui::ClipboardItem>, window: &mut Window, cx: &mut Context<Self>) {
        let item = match item {
            Some(item) if self.secret() && item.entries().iter().any(|e| matches!(e, gpui::ClipboardEntry::String(_))) => {
                return self.write(&secret_paste(item), window, cx);
            }
            item => item,
        };
        if item.as_ref().and_then(|i| i.text()).is_none() {
            for entry in item.iter().flat_map(|i| i.entries()) {
                match entry {
                    gpui::ClipboardEntry::Image(img) => {
                        cx.emit(Pasted::Image {
                            bytes: img.bytes.clone(),
                            ext: img.format.extension(),
                        });
                        return;
                    }
                    gpui::ClipboardEntry::ExternalPaths(paths) => {
                        if !paths.paths().is_empty() {
                            cx.emit(Pasted::Paths(paths.paths().to_vec()));
                            return;
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(text) = item.and_then(|item| item.text()) {
            let text = if self.multiline.is_some() {
                let text = text.replace("\r\n", "\n");
                if self.takes_files && !vector_core::event_size::text_fits(&text) {
                    cx.emit(Pasted::LongText(text));
                    return;
                }
                // Styled copies keep their styling as markdown, so what shows here is what sends.
                crate::paste_md::clipboard_html()
                    .and_then(|html| crate::paste_md::html_to_markdown(&html, &text))
                    .unwrap_or(text)
            } else {
                self.one_line(&text).into_owned()
            };
            self.write(&text, window, cx);
        }
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            // Nothing picked here: a selection in the messages may want it.
            return cx.propagate();
        }
        cx.write_to_clipboard(ClipboardItem::new_string(
            self.copied(),
        ));
    }

    fn copied(&self) -> String {
        let hidden = self.hidden();
        if hidden.is_empty() { self.content[self.selected_range.clone()].to_string() } else { hidden.copied(&self.content, self.selected_range.clone()) }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        // The selection is what's replaced, not a word the keyboard is still composing.
        self.marked_range = None;
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.copied(),
            ));
            self.replace_text_in_range(None, "", window, cx)
        }
    }

    fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        self.menu_picked = None;
        let offset = self.settled(offset);
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        self.reveal = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }

        let (Some(bounds), Some(layout)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return 0;
        };
        if position.y < bounds.top() {
            return 0;
        }
        if position.y > bounds.bottom() {
            return self.content.len();
        }
        self.from_display(layout.index_at(position - bounds.origin))
    }

    fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        // An edit goes to the composing word while there is one, not to the selection.
        self.marked_range = None;
        self.menu_picked = None;
        self.reveal = true;
        if self.selection_reversed {
            self.selected_range.start = offset
        } else {
            self.selected_range.end = offset
        };
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify()
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let hidden = self.hidden();
        if !hidden.is_empty() {
            let text = hidden.read(&self.content, 0..self.content.len());
            let mut units = 0;
            let at = text.char_indices().find(|(_, c)| {
                let here = units >= offset;
                units += c.len_utf16();
                here
            });
            return hidden.caret(at.map_or(text.len(), |(i, _)| i));
        }
        let mut utf8_offset = 0;
        let mut utf16_count = 0;

        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }

        utf8_offset
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let hidden = self.hidden();
        if !hidden.is_empty() {
            return hidden.read(&self.content, 0..offset).encode_utf16().count();
        }
        let mut utf16_offset = 0;
        let mut utf8_count = 0;

        for ch in self.content.chars() {
            if utf8_count >= offset {
                break;
            }
            utf8_count += ch.len_utf8();
            utf16_offset += ch.len_utf16();
        }

        utf16_offset
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        let range = self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end);
        let hidden = self.hidden();
        if hidden.is_empty() { range } else { hidden.span(hidden.to_view(range.start)..hidden.to_view(range.end)) }
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        let offset = self.beside_hidden(offset, false);
        let at = self
            .content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0);
        self.out_of_sub(at, false)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        let offset = self.beside_hidden(offset, true);
        let at = self
            .content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len());
        self.out_of_sub(at, true)
    }

    /// `offset` moved over the hidden tags beside it, so the character past them is the next one.
    fn beside_hidden(&self, offset: usize, forward: bool) -> usize {
        let hidden = self.hidden();
        if hidden.is_empty() {
            return offset;
        }
        let (at, len) = (hidden.to_view(offset), hidden.to_view(self.content.len()));
        if forward {
            if at == len { self.content.len() } else { hidden.span(at..len).start }
        } else if at == 0 {
            0
        } else {
            hidden.span(0..at).end
        }
    }

    /// Keep the state before an edit for Undo. Typing joins while it runs on from the same spot,
    /// until a space after a word; deleting joins while it eats on from where it was.
    fn remember(&mut self, keyed: Option<(Keyed, Range<usize>, &str)>) {
        let now = web_time::Instant::now();
        let joins = match (&keyed, self.run) {
            (Some((kind, range, text)), Some(run)) if run.kind == *kind && now.duration_since(run.at).as_millis() < 1000 => match kind {
                Keyed::Type => range.is_empty() && range.start == run.end && !(text.starts_with(char::is_whitespace) && !run.spaced),
                Keyed::Delete => range.end == run.from || range.start == run.from,
            },
            _ => false,
        };
        if !joins {
            self.undo.push((self.content.clone(), self.selected_range.clone()));
            if self.undo.len() > 200 {
                self.undo.remove(0);
            }
        }
        self.run = keyed.as_ref().map(|(kind, range, text)| Run {
            kind: *kind,
            from: range.start,
            end: range.start + text.len(),
            at: now,
            spaced: text.ends_with(char::is_whitespace),
        });
        self.typed = matches!(&keyed, Some((Keyed::Type, _, text)) if !text.chars().any(char::is_whitespace)).then_some(now);
        self.redo.clear();
    }

    /// Line breaks as spaces in a field without lines; anything else as given.
    fn one_line<'a>(&self, text: &'a str) -> std::borrow::Cow<'a, str> {
        if self.multiline.is_some() { text.into() } else { flatten(text) }
    }

    /// Text the app puts in, an undo step of its own.
    pub fn write(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.alone = true;
        self.replace_text_in_range(None, text, window, cx);
    }

    fn forget(&mut self) {
        self.undo.clear();
        self.redo.clear();
        self.typed = None;
        self.run = None;
    }

    fn restore(&mut self, (content, sel): (FieldText, Range<usize>), window: &Window, cx: &mut Context<Self>) {
        self.content = content;
        self.selected_range = sel.start.min(self.content.len())..sel.end.min(self.content.len());
        self.selection_reversed = false;
        self.marked_range = None;
        self.typed = None;
        self.run = None;
        self.reveal = true;
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputChanged);
        cx.notify();
    }

    fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(sp) = self.spell.as_mut()
            && let Some((after, word)) = sp.corrected.take()
            && *after == *self.content
        {
            sp.kept.insert(word);
        }
        if let Some(prev) = self.undo.pop() {
            self.redo.push((self.content.clone(), self.selected_range.clone()));
            self.restore(prev, window, cx);
        }
    }

    fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(next) = self.redo.pop() {
            self.undo.push((self.content.clone(), self.selected_range.clone()));
            self.restore(next, window, cx);
        }
    }

    /// Where the word before `offset` starts: past spaces, then a run of word characters or
    /// of punctuation.
    fn word_start(&self, offset: usize) -> usize {
        let hidden = self.hidden();
        if !hidden.is_empty() {
            let at = word_start_in(&hidden.read(&self.content, 0..offset));
            return self.out_of_sub(hidden.caret(at), false);
        }
        self.out_of_sub(word_start_in(&self.content[..offset]), false)
    }

    fn word_end(&self, offset: usize) -> usize {
        let hidden = self.hidden();
        if !hidden.is_empty() {
            let at = hidden.to_view(offset) + word_end_in(&hidden.read(&self.content, offset..self.content.len()));
            return self.out_of_sub(hidden.caret(at), true);
        }
        self.out_of_sub(offset + word_end_in(&self.content[offset..]), true)
    }

    /// The next word edge leftward on screen: back in the text, forward on a right-to-left line.
    fn word_leftward(&self) -> usize {
        let at = self.cursor_offset();
        if self.rtl_caret() { self.word_end(at) } else { self.word_start(at) }
    }

    fn word_rightward(&self) -> usize {
        let at = self.cursor_offset();
        if self.rtl_caret() { self.word_start(at) } else { self.word_end(at) }
    }

    fn word_left(&mut self, _: &WordLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.word_leftward(), window, cx);
    }

    fn word_right(&mut self, _: &WordRight, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.word_rightward(), window, cx);
    }

    fn select_word_left(&mut self, _: &SelectWordLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.word_leftward(), window, cx);
    }

    fn select_word_right(&mut self, _: &SelectWordRight, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.word_rightward(), window, cx);
    }

    fn delete_word_left(&mut self, _: &DeleteWordLeft, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.deleting = true;
            self.select_to(self.word_start(self.cursor_offset()), window, cx);
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn delete_word_right(&mut self, _: &DeleteWordRight, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.deleting = true;
            self.select_to(self.word_end(self.cursor_offset()), window, cx);
        }
        self.replace_text_in_range(None, "", window, cx)
    }

    fn select_home(&mut self, _: &SelectHome, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(0, window, cx);
    }

    fn select_end(&mut self, _: &SelectEnd, window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.content.len(), window, cx);
    }

    /// A formatting shortcut: markdown written into the composer's text, as on desktop.
    fn mark(&mut self, mark: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.decorated.is_none() || self.marked_range.is_some() {
            return cx.propagate();
        }
        let (text, sel) = crate::marks::toggle(&self.content, self.selected_range.clone(), mark);
        self.remember(None);
        self.restore((FieldText::of(self.secret(), &text), sel), window, cx);
    }

    fn reset(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.forget();
        self.content = FieldText::default();
        self.selected_range = 0..0;
        self.selection_reversed = false;
        self.marked_range = None;
        self.is_selecting = false;
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputChanged);
        cx.notify();
    }
}

impl EntityInputHandler for TextInput {
    /// A one-line field's keyboard shows an action key, so it never offers a line break.
    fn text_input_configuration(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> gpui::TextInputConfiguration {
        use gpui::TextInputAction as A;
        let (secret, assisted) = (self.secret(), self.holds_words());
        gpui::TextInputConfiguration {
            autocorrect: assisted && self.spell.as_ref().is_none_or(|s| s.autocorrect),
            autocapitalize: if assisted { gpui::Autocapitalize::Sentences } else { gpui::Autocapitalize::None },
            suggestions: assisted,
            input_action: match (self.multiline.is_some(), self.nav) {
                (true, _) => A::Unspecified,
                (false, true) => A::Search,
                (false, false) => A::Done,
            },
            secret,
            pictures: self.takes_files && !self.editing,
            ..Default::default()
        }
    }

    /// The browser's own paste, which carries pictures as well as text.
    fn paste(&mut self, item: gpui::ClipboardItem, window: &mut Window, cx: &mut Context<Self>) {
        // On Android only a keyboard's picture comes this way: Paste is an action.
        #[cfg(target_os = "android")]
        if let Some(gpui::ClipboardEntry::Image(img)) = item.entries().first() {
            return cx.emit(Pasted::Picked { bytes: img.bytes.clone(), ext: img.format.extension() });
        }
        self.paste_item(Some(item), window, cx);
    }

    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        let hidden = self.hidden();
        if !hidden.is_empty() {
            // A keyboard asks for everything: tags it can't see would be typed into and broken.
            return Some(hidden.read(&self.content, range));
        }
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range_utf16: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut range = self.range_from_utf16(&range_utf16);
        if range.is_empty() {
            // One step into a chip or a hidden tag carries on to its far side.
            let forward = range.start > self.cursor_offset();
            let at = self.settled(self.out_of_sub(range.start, forward));
            range = at..at;
        }
        self.selected_range = range;
        self.selection_reversed = false;
        self.reveal = true;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.offset_to_utf16(self.content.len()))
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.multiline.is_none() && is_breaks(new_text) {
            // A keyboard's Return committed as text: Enter, as on a hardware key.
            if self.marked_range.take().is_some() {
                window.notify_text_input_changed(&self.focus_handle);
            }
            return self.send(&Send, window, cx);
        }
        let flat = self.one_line(new_text);
        let new_text = flat.as_ref();
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());
        // A phone keyboard deletes by range: what is drawn in place of its text goes whole.
        let range = match new_text.is_empty() {
            true => self.out_of_sub(range.start, false)..self.out_of_sub(range.end, true),
            false => range,
        };
        let new_text = match self.max_chars {
            Some(max) => {
                let kept = self.content[..range.start].chars().count()
                    + self.content[range.end..].chars().count();
                let room = max.saturating_sub(kept);
                new_text
                    .char_indices()
                    .nth(room)
                    .map_or(new_text, |(at, _)| &new_text[..at])
            }
            None => new_text,
        };
        let (deleting, alone) = (std::mem::take(&mut self.deleting), std::mem::take(&mut self.alone));
        let keyed = if alone || self.marked_range.is_some() {
            None
        } else if new_text.is_empty() {
            deleting.then_some(Keyed::Delete)
        } else {
            (new_text.graphemes(true).count() == 1).then_some(Keyed::Type)
        };
        self.remember(keyed.map(|k| (k, range.clone(), new_text)));

        let (text, wrote) = self.spliced(&range, new_text);
        self.content = text;
        let mut caret = self.settled(wrote.end);
        if let Some(keeps) = self.keeps {
            let kept = keeps(&self.content);
            if kept != *self.content {
                caret = keeps(&self.content[..caret]).len().min(kept.len());
                self.content = FieldText::of(self.secret(), &kept);
            }
        }
        self.selected_range = caret..caret;
        self.selection_reversed = false;
        let composing = self.marked_range.take().is_some();
        self.reveal = true;
        if range.is_empty() && !composing {
            self.autocorrect(range.start, new_text);
        }
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputChanged);
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let flat = self.one_line(new_text);
        let new_text = flat.as_ref();
        let range = range_utf16
            .as_ref()
            .map(|range_utf16| self.range_from_utf16(range_utf16))
            .or(self.marked_range.clone())
            .unwrap_or(self.selected_range.clone());

        let (text, wrote) = self.spliced(&range, new_text);
        self.content = text;
        self.marked_range = (!new_text.is_empty()).then(|| wrote.clone());
        let insertion_start_utf16 = self.offset_to_utf16(wrote.start);
        let inserted_length_utf16 = new_text.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|selected| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + selected.start.min(inserted_length_utf16)
                        ..insertion_start_utf16 + selected.end.min(inserted_length_utf16)),
                )
            })
            .unwrap_or_else(|| {
                let caret = self.settled(wrote.end);
                caret..caret
            });
        self.selection_reversed = false;
        self.reveal = true;

        window.notify_text_input_changed(&self.focus_handle);
        // Phone keyboards hold the word being typed as marked text until a space or Enter.
        cx.emit(InputChanged);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.last_layout.as_ref()?;
        if self.look.masked {
            return None;
        }
        let range = self.range_from_utf16(&range_utf16);
        // An IME asks as soon as it marks text, before the next paint: what precedes the edit
        // is drawn where it was, so the composition's start can still be placed.
        let range = if self.last_content == self.content {
            range
        } else if range.start <= common_prefix(&self.last_content, &self.content) {
            range.start..range.start
        } else {
            return None;
        };
        let origin = self.last_bounds.map_or(bounds.origin, |b| b.origin);
        let range = self.to_display(range.start)..self.to_display(range.end);
        if layout.has_bidi() {
            let spans = layout.spans(range.clone(), px(0.));
            let (x0, x1, y) = match (spans.first(), spans.iter().rfind(|s| s.2 == spans[0].2)) {
                (Some(f), Some(l)) => (f.0, l.1, f.2),
                _ => {
                    let p = layout.position(range.start);
                    (p.x, p.x, p.y)
                }
            };
            return Some(Bounds::from_corners(origin + point(x0, y), origin + point(x1, y + layout.line_height)));
        }
        let (a, b) = (layout.position(range.start), layout.position(range.end));
        let b = if b.y == a.y { b } else { point(a.x, a.y) };
        Some(Bounds::from_corners(
            origin + a,
            origin + point(b.x, a.y + layout.line_height),
        ))
    }

    fn selection_bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Bounds<Pixels>> {
        self.bounds_for_range(range_utf16, bounds, window, cx)
            .into_iter()
            .collect()
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let local = self.last_bounds?.localize(&point)?;
        let layout = self.last_layout.as_ref()?;
        if self.last_content != self.content || self.look.masked {
            return None;
        }
        Some(self.offset_to_utf16(self.from_display(layout.index_at(local))))
    }
}

struct TextElement {
    input: Entity<TextInput>,
}

struct PrepaintState {
    /// The text's box, shifted left by a one-line field's scroll.
    text: Bounds<Pixels>,
    layout: Option<Layout>,
    emoji: Vec<gpui::AnyElement>,
    cursor: Option<PaintQuad>,
    selections: Vec<PaintQuad>,
    /// The panel behind each fenced code block.
    blocks: Vec<PaintQuad>,
    /// Each misspelled word's run on a row: its left and right, and the row's top.
    spelling: Vec<(Pixels, Pixels, Pixels)>,
}

impl TextInput {
    /// What is drawn (placeholder, bullets or the text) and its runs, in the element's style.
    fn display(&self, window: &Window) -> (SharedString, Vec<TextRun>, Pixels) {
        let mut style = window.text_style();
        let content = self.content.clone();
        let (text, color) = if content.is_empty() {
            (self.placeholder_text(), self.look.placeholder)
        } else if self.look.masked {
            if let Some(size) = self.look.masked_size {
                style.font_size = size.into();
            }
            (
                BULLET.repeat(content.graphemes(true).count()).into(),
                style.color,
            )
        } else {
            let subs = self.subs();
            if subs.is_empty() {
                (content.shared(), style.color)
            } else {
                let mut text = String::with_capacity(content.len());
                let mut at = 0;
                for sub in subs.iter() {
                    text.push_str(&content[at..sub.content.start]);
                    text.push_str(sub.label.as_deref().unwrap_or(EMOJI_SLOT));
                    at = sub.content.end;
                }
                text.push_str(&content[at..]);
                (text.into(), style.color)
            }
        };
        let run = TextRun {
            len: text.len(),
            font: style.font(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let marked = self
            .marked_range
            .as_ref()
            .filter(|_| !self.look.masked && !self.content.is_empty())
            .map(|m| self.to_display(m.start)..self.to_display(m.end));
        let runs = match marked.as_ref() {
            Some(m) => [
                TextRun {
                    len: m.start,
                    ..run.clone()
                },
                TextRun {
                    len: m.end - m.start,
                    underline: Some(UnderlineStyle {
                        color: Some(run.color),
                        thickness: px(1.0),
                        wavy: false,
                    }),
                    ..run.clone()
                },
                TextRun {
                    len: text.len() - m.end,
                    ..run
                },
            ]
            .into_iter()
            .filter(|r| r.len > 0)
            .collect(),
            None => vec![run],
        };
        self.chips.borrow_mut().clear();
        let names = self.decorated.as_deref().or(self.bio.then_some(&[]));
        let runs = match names.filter(|_| !self.content.is_empty() && !self.look.masked) {
            Some(names) => self.decorate(runs, names),
            None => runs,
        };
        let slots: Vec<Range<usize>> = self
            .subs()
            .iter()
            .filter_map(|s| match (&s.label, s.icon) {
                (None, _) => Some(s.display.clone()),
                (Some(_), Some(_)) => Some(s.display.start..s.display.start + EMOJI_SLOT.len()),
                _ => None,
            })
            .collect();
        let runs = slot_runs(runs, &slots);
        (text, runs, style.font_size.to_pixels(window.rem_size()))
    }

    /// Splits `runs` at each decorated span and styles what falls inside.
    fn decorate(&self, runs: Vec<TextRun>, names: &[String]) -> Vec<TextRun> {
        use crate::decorate::Deco;
        let subs = self.subs();
        let labels: Vec<&Sub> = subs.iter().filter(|s| s.label.as_ref().is_some_and(|l| !l.is_empty())).collect();
        let tokens = if self.bio { Vec::new() } else { crate::decorate::tokenize(&self.content, names) };
        let tokens: Vec<(std::ops::Range<usize>, Deco)> = tokens
            .into_iter()
            .filter(|(r, _)| {
                // Markdown around a time still styles it, as in the sent message.
                !labels.iter().any(|s| r.start < s.content.end && s.content.start < r.end && !(s.time && r.start <= s.content.start && s.content.end <= r.end))
            })
            .collect();
        let (marks, paint) = match self.colors {
            Some(owned) => {
                let skip: Vec<std::ops::Range<usize>> = tokens
                    .iter()
                    .filter(|(_, d)| matches!(d, Deco::Code | Deco::CodeMark | Deco::Block | Deco::Mention | Deco::Spoiler))
                    .map(|(r, _)| r.clone())
                    .chain(labels.iter().map(|s| s.content.clone()))
                    .collect();
                crate::textcolor::composer_paint(&self.content, owned, &skip)
            }
            None => Default::default(),
        };
        let disp = |r: &std::ops::Range<usize>| self.to_display(r.start)..self.to_display(r.end);
        let mut paint: Vec<(std::ops::Range<usize>, Hsla)> = paint.iter().map(|(r, c)| (disp(r), *c)).collect();
        let code = self.code();
        if !code.colors.is_empty() {
            paint.extend(code.colors.iter().map(|(r, c)| (disp(r), *c)));
            paint.sort_by_key(|(r, _)| r.start);
        }
        let mut spans: Vec<(std::ops::Range<usize>, Deco)> = tokens
            .iter()
            .map(|(r, d)| (disp(r), *d))
            .chain(labels.iter().filter(|s| !s.time).map(|s| (s.display.clone(), Deco::Mention)))
            .chain(marks.iter().map(|r| (disp(r), Deco::Mark)))
            .filter(|(r, _)| !r.is_empty())
            .collect();
        let times = labels.iter().filter(|s| s.time).map(|s| (s.display.clone(), gpui::hsla(0., 0., 1., 0.09), 4., 2.));
        if spans.is_empty() && paint.is_empty() {
            self.chips.borrow_mut().extend(times);
            return runs;
        }
        spans.sort_by_key(|(r, _)| r.start);
        *self.chips.borrow_mut() = spans
            .iter()
            .filter_map(|(r, d)| match d {
                Deco::Mention => Some((r.clone(), crate::theme::ta(crate::theme::ACCENT, 0.13), 4., 2.)),
                Deco::Code => Some((r.clone(), gpui::hsla(0., 0., 1., 0.08), 3., 2.)),
                Deco::Spoiler => Some((r.clone(), gpui::hsla(0., 0., 1., 0.16), 3., 0.)),
                _ => None,
            })
            .chain(times)
            .collect();
        paint_runs(deco_runs(runs, &spans), &paint)
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let input = self.input.read(cx);
        let line_height = window.line_height();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        if input.multiline.is_none() {
            style.size.height = line_height.into();
            return (window.request_layout(style, [], cx), ());
        }
        // Unstretched: a stretched child is clamped to the field's max height and never overflows it to scroll.
        style.align_self = Some(gpui::AlignSelf::FlexStart);
        let (text, runs, font_size) = input.display(window);
        let id = window.request_measured_layout(style, move |known, available, window, _| {
            let width = known.width.or(match available.width {
                gpui::AvailableSpace::Definite(w) => Some(w),
                _ => None,
            });
            let layout = Layout::shape(text.clone(), &runs, font_size, width, width.unwrap_or_default(), line_height, window);
            size(width.unwrap_or(px(0.)), layout.height())
        });
        (id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        tab_order::place(&self.input, bounds, window);
        let input = self.input.read(cx);
        if !input.look.masked {
            let r = input.selected_range.clone();
            let hidden = input.hidden();
            let r = hidden.to_view(r.start)..hidden.to_view(r.end);
            let (anchor, focus) = if input.selection_reversed { (r.end, r.start) } else { (r.start, r.end) };
            if hidden.is_empty() {
                window.report_a11y_editable_text(&input.content, anchor, focus, bounds);
            } else {
                window.report_a11y_editable_text(&hidden.read(&input.content, 0..input.content.len()), anchor, focus, bounds);
            }
        }
        let (text, runs, font_size) = input.display(window);
        let line_height = window.line_height();
        let wrap = input.multiline.map(|_| bounds.size.width);
        let mut layout = Layout::shape(text, &runs, font_size, wrap, bounds.size.width, line_height, window);
        // A one-line text wider than the field scrolls to its caret instead of aligning.
        let fits = input.multiline.is_some() || layout.first_width() <= bounds.size.width - px(2.);
        layout.align = ((input.center || input.right) && fits).then_some(bounds.size.width);
        layout.right = input.right && fits;
        let (start, end) = if input.content.is_empty() {
            (0, 0)
        } else {
            (
                input.to_display(input.selected_range.start),
                input.to_display(input.selected_range.end),
            )
        };
        let caret = if input.content.is_empty() {
            0
        } else {
            input.to_display(input.cursor_offset())
        };
        let field = bounds;
        let bounds = if input.multiline.is_none() && layout.align.is_none() {
            let w = bounds.size.width - px(2.);
            let text_w = layout.first_width();
            let x = layout.position(caret).x;
            let mut sx = input.hscroll.get();
            if x - sx > w {
                sx = x - w;
            } else if x < sx {
                sx = x;
            }
            sx = sx.min((text_w - w).max(px(0.))).max(px(0.));
            input.hscroll.set(sx);
            Bounds::new(field.origin - point(sx, px(0.)), size(field.size.width + sx, field.size.height))
        } else {
            field
        };
        let o = bounds.origin;
        let clear_of = (window.insets().ime.bottom, caret);
        if clear_of.0 > px(0.) && input.focus_handle.is_focused(window) && input.clear_of.replace(clear_of) != clear_of {
            let mut line = Bounds::new(o + layout.position(caret), size(px(0.), line_height));
            line.origin.x = field.origin.x;
            // Its own scroller brings the caret in; the page then only has that much to show.
            if input.multiline.is_some() {
                let view = input.scroll.bounds();
                line.origin.y = line.origin.y.min(view.bottom() - line_height).max(view.top());
            }
            // The box around the line comes along, not only its text.
            window.reveal_within(line.dilate(px(8.)), usize::from(input.multiline.is_some()));
        }
        let (cursor, selections) = if start == end {
            let p = layout.position(caret);
            (
                Some(fill(
                    Bounds::new(o + p, size(px(2.), line_height)),
                    c(ACCENT),
                )),
                Vec::new(),
            )
        } else if layout.has_bidi() {
            let tint = crate::theme::selection();
            let rects = layout.spans(start..end, bounds.size.width).into_iter().map(|(x0, x1, y)| {
                fill(Bounds::from_corners(o + point(x0, y), o + point(x1, y + line_height)), tint)
            });
            (None, rects.collect())
        } else {
            let (a, b) = (layout.position(start), layout.position(end));
            let tint = crate::theme::selection();
            let mut rects = Vec::new();
            if a.y == b.y {
                rects.push(Bounds::from_corners(
                    o + a,
                    o + point(b.x, b.y + line_height),
                ));
            } else {
                rects.push(Bounds::from_corners(
                    o + a,
                    o + point(bounds.size.width, a.y + line_height),
                ));
                if b.y > a.y + line_height {
                    rects.push(Bounds::from_corners(
                        o + point(px(0.), a.y + line_height),
                        o + point(bounds.size.width, b.y),
                    ));
                }
                rects.push(Bounds::from_corners(
                    o + point(px(0.), b.y),
                    o + point(b.x, b.y + line_height),
                ));
            }
            (None, rects.into_iter().map(|r| fill(r, tint)).collect())
        };
        let ends = (crate::touchsel::touch() && start != end).then(|| {
            let under = |at| o + layout.position(at) + point(px(0.), line_height);
            (under(start), under(end), line_height, field)
        });
        let spelling = match input.spell.as_ref().filter(|s| *s.text == *input.content && !input.look.masked) {
            Some(sp) => sp
                .words
                .iter()
                .flat_map(|r| {
                    let (start, end) = (input.to_display(r.start), input.to_display(r.end));
                    if layout.has_bidi() {
                        return layout.spans(start..end, px(0.)).into_iter().map(|(x0, x1, y)| (o.x + x0, o.x + x1, o.y + y)).collect();
                    }
                    let (a, b) = (layout.position(start), layout.position(end));
                    if a.y == b.y {
                        vec![(o.x + a.x, o.x + b.x, o.y + a.y)]
                    } else {
                        vec![(o.x + a.x, o.x + bounds.size.width, o.y + a.y), (o.x, o.x + b.x, o.y + b.y)]
                    }
                })
                .collect(),
            None => Vec::new(),
        };
        let blocks = input
            .code()
            .fences
            .iter()
            .map(|f| {
                let top = layout.position(input.to_display(f.span.start)).y;
                let bottom = layout.position(input.to_display(f.span.end)).y + line_height;
                let panel = Bounds::new(field.origin + point(-CODE_BLEED, top), size(field.size.width + CODE_BLEED * 2., bottom - top));
                gpui::quad(panel, px(6.), c(0x0d1117), px(1.), white_a(0.1), gpui::BorderStyle::default())
            })
            .collect();
        let side = font_size * 1.25;
        let emoji = input
            .subs()
            .iter()
            .filter(|sub| sub.src.is_some() || sub.icon.is_some())
            .map(|sub| {
                let p = match layout.has_bidi() {
                    true => layout.spans(sub.display.clone(), px(0.)).first().map_or_else(|| layout.position(sub.display.start), |s| point(s.0, s.2)),
                    false => layout.opening(sub.display.start, sub.display.end),
                };
                let (mut art, side) = match (sub.src.clone(), sub.icon) {
                    (Some(src), _) => (crate::pic::img(src).size(side).into_any_element(), side),
                    (None, icon) => {
                        let glyph = font_size;
                        let tint = crate::theme::c(crate::theme::PRIMARY);
                        (gpui::svg().path(icon.unwrap_or_default()).size(glyph).text_color(tint).into_any_element(), glyph)
                    }
                };
                let at = o + point(p.x, p.y + (line_height - side) / 2.);
                art.prepaint_as_root(
                    at,
                    size(side, side).map(gpui::AvailableSpace::Definite),
                    window,
                    cx,
                );
                art
            })
            .collect();
        let ends = ends.map(|(a, b, line, field)| (a, b, line, window.content_mask().bounds.intersect(&field)));
        self.input.update(cx, |input, _| input.sel_ends = ends);
        PrepaintState {
            text: bounds,
            layout: Some(layout),
            emoji,
            cursor,
            selections,
            blocks,
            spelling,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        crate::keyboard::field(&focus_handle, window, cx, || crate::keyboard::Field::Text(self.input.downgrade()));
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        if !crate::touchsel::touch() {
            // Heard outside the field too, where a selecting drag goes to scroll it.
            let input = self.input.downgrade();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Bubble {
                    input.update(cx, |input, cx| input.drag_to(e, window, cx)).ok();
                }
            });
        }
        let field = bounds;
        let bounds = prepaint.text;
        let bleed = if prepaint.blocks.is_empty() { px(0.) } else { CODE_BLEED };
        let mask = gpui::ContentMask::new(Bounds::new(field.origin - point(bleed, px(40.)), size(field.size.width + bleed * 2., field.size.height + px(80.))));
        let (layout, caret) = window.with_content_mask(Some(mask), |window| {
            for quad in prepaint.blocks.drain(..) {
                window.paint_quad(quad);
            }
            for quad in prepaint.selections.drain(..) {
                window.paint_quad(quad);
            }
            let layout = prepaint.layout.take().unwrap();
            // A chip spans the text's 18px content box, not the 21px line.
            let inset = ((layout.line_height - px(18.)) / 2.).max(px(0.));
            for (range, fill, radius, pad) in self.input.read(cx).chips.borrow().iter() {
                if layout.has_bidi() {
                    for (x0, x1, y) in layout.spans(range.clone(), px(0.)) {
                        let quad = Bounds::new(
                            bounds.origin + point(x0 - px(*pad), y + inset),
                            gpui::size(x1 - x0 + px(2. * pad), layout.line_height - inset * 2.),
                        );
                        window.paint_quad(gpui::fill(quad, *fill).corner_radii(gpui::Corners::all(px(*radius))));
                    }
                    continue;
                }
                let (a, b) = (layout.opening(range.start, range.end), layout.position(range.end));
                let rows = if a.y == b.y {
                    vec![(a.x, b.x, a.y)]
                } else {
                    vec![(a.x, bounds.size.width, a.y), (px(0.), b.x, b.y)]
                };
                for (x0, x1, y) in rows.into_iter().filter(|(x0, x1, _)| x1 > x0) {
                    let quad = Bounds::new(
                        bounds.origin + point(x0 - px(*pad), y + inset),
                        gpui::size(x1 - x0 + px(2. * pad), layout.line_height - inset * 2.),
                    );
                    window.paint_quad(gpui::fill(quad, *fill).corner_radii(gpui::Corners::all(px(*radius))));
                }
            }
            for (_, y, para) in &layout.lines {
                let line = match para {
                    Para::Plain(line) => line,
                    Para::Bidi(b) => {
                        for (r, row) in b.rows.iter().enumerate() {
                            let at = point(layout.row_x(b, row), *y + layout.line_height * r as f32);
                            row.line.paint(bounds.origin + at, layout.line_height, gpui::TextAlign::Left, None, window, cx).ok();
                        }
                        continue;
                    }
                };
                let align = if layout.right {
                    gpui::TextAlign::Right
                } else if layout.align.is_some() {
                    gpui::TextAlign::Center
                } else {
                    gpui::TextAlign::Left
                };
                line.paint(
                    bounds.origin + point(px(0.), *y),
                    layout.line_height,
                    align,
                    layout.align.map(|_| bounds),
                    window,
                    cx,
                )
                .ok();
            }
            for art in &mut prepaint.emoji {
                art.paint(window, cx);
            }
            let dot = px(3.);
            for (x0, x1, y) in prepaint.spelling.drain(..) {
                let top = y + layout.line_height - px(4.5);
                for x in spell_dots(x0, x1) {
                    window.paint_quad(
                        gpui::fill(Bounds::new(point(x, top), size(dot, dot)), ca(255, 69, 58, 1.))
                            .corner_radii(gpui::Corners::all(dot / 2.)),
                    );
                }
            }
            let caret = prepaint.cursor.take();
            let focused = focus_handle.is_focused(window);
            if focused && let Some(cursor) = caret.clone() {
                window.paint_quad(cursor);
            }
            (layout, caret)
        });
        let scrolled = self.input.update(cx, |input, _| {
            input.last_layout = Some(layout);
            input.last_content = input.content.clone();
            input.last_bounds = Some(bounds);
            // Keep the caret in view of a scrolled field.
            if input.reveal && input.multiline.is_some() {
                input.reveal = false;
                if let Some(cursor) = caret {
                    let view = input.scroll.bounds();
                    let mut offset = input.scroll.offset();
                    let (top, bottom) = (cursor.bounds.top(), cursor.bounds.bottom());
                    if top < view.top() {
                        offset.y += view.top() - top;
                    } else if bottom > view.bottom() {
                        offset.y -= bottom - view.bottom();
                    } else {
                        return input.fmt_strayed();
                    }
                    input.scroll.set_offset(offset);
                    return true;
                }
            }
            input.fmt_strayed()
        });
        // A notify mid-draw is dropped, so the new offset or card place would wait for an unrelated repaint.
        if scrolled {
            window.request_animation_frame();
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.spell_follow(cx);
        self.follow_times(cx);
        let menu = self.menu.map(|at| {
            let (pick, close) = (cx.entity().downgrade(), cx.entity().downgrade());
            // Laid over the whole window, so a press anywhere outside the rows closes it.
            let menu = gpui::anchored().position(point(px(0.), px(0.))).child(
                div().relative().w(window.viewport_size().width).h(window.viewport_size().height).child(crate::kit::context_menu(
                    at,
                    &self.edit_menu(),
                    move |ix, window, cx| {
                        pick.update(cx, |this, cx| this.on_edit_menu(ix, window, cx)).ok();
                    },
                    |_, _, _, _| {},
                    Default::default(),
                    None,
                    crate::kit::safe_size(window).height,
                    move |_, cx| {
                        close
                            .update(cx, |this, cx| {
                                this.menu = None;
                                if let Some(s) = this.spell.as_mut() {
                                    s.menu = None;
                                }
                                cx.notify();
                            })
                            .ok();
                    },
                )),
            );
            if self.lift_menu { gpui::deferred(menu).with_priority(4).into_any_element() } else { menu.into_any_element() }
        });
        let bar = self.fmt_bar(window, cx);
        let fingers = (crate::touchsel::touch() && !self.selected_range.is_empty() && self.menu.is_none() && self.focus_handle.is_focused(window))
            .then(|| gpui::deferred(self.touch_selection(cx)).with_priority(5));
        let role = if self.look.masked {
            gpui::accesskit::Role::PasswordInput
        } else if self.multiline.is_some() {
            gpui::accesskit::Role::MultilineTextInput
        } else {
            gpui::accesskit::Role::TextInput
        };
        div()
            .id("text-input")
            .role(role)
            .aria_placeholder(self.placeholder_text())
            .when(crate::touchsel::touch() && !self.held, |d| {
                // A tap elsewhere drops the keyboard, as a page blurs its field.
                d.on_mouse_down_out(cx.listener(|this, e: &MouseDownEvent, window, cx| {
                    if this.focus_handle.is_focused(window) && !this.keeps_keyboard(e.position) {
                        window.move_focus(None, cx);
                    }
                }))
            })
            .when(!self.look.masked, |d| d.aria_value(self.content.shared()))
            .flex()
            .key_context("TextInput")
            .track_focus(&self.focus_handle(cx))
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::show_character_palette))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::newline))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_action(cx.listener(Self::word_left))
            .on_action(cx.listener(Self::word_right))
            .on_action(cx.listener(Self::select_word_left))
            .on_action(cx.listener(Self::select_word_right))
            .on_action(cx.listener(Self::delete_word_left))
            .on_action(cx.listener(Self::delete_word_right))
            .on_action(cx.listener(Self::select_home))
            .on_action(cx.listener(Self::select_end))
            .on_action(cx.listener(|this, _: &Bold, w, cx| this.mark("**", w, cx)))
            .on_action(cx.listener(|this, _: &Italic, w, cx| this.mark("*", w, cx)))
            .on_action(cx.listener(|this, _: &Code, w, cx| this.mark("`", w, cx)))
            .on_action(cx.listener(|this, _: &Strike, w, cx| this.mark("~~", w, cx)))
            .on_action(cx.listener(Self::send_now))
            .on_action(cx.listener(|this, _: &Up, w, cx| {
                if this.nav {
                    return cx.emit(Nav::Up);
                }
                if this.content.is_empty() {
                    return cx.emit(RecallUp);
                }
                this.vertical(-1., false, w, cx)
            }))
            .on_action(cx.listener(|this, _: &Down, w, cx| {
                if this.nav {
                    return cx.emit(Nav::Down);
                }
                this.vertical(1., false, w, cx)
            }))
            .on_action(cx.listener(|this, _: &Tab, w, cx| {
                if this.nav || this.chip {
                    cx.emit(Nav::Pick);
                } else if !tab_order::step(cx.entity_id(), false, w, cx) {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|_, _: &TabBack, w, cx| {
                if !tab_order::step(cx.entity_id(), true, w, cx) {
                    cx.propagate();
                }
            }))
            .on_action(cx.listener(|this, _: &SelectUp, w, cx| this.vertical(-1., true, w, cx)))
            .on_action(cx.listener(|this, _: &SelectDown, w, cx| this.vertical(1., true, w, cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_down(MouseButton::Right, cx.listener(Self::on_right_down))
            .map(|d| self.native_menu(d, cx))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            // A finger selects by its handles, and drags past the field to scroll the page.
            .when(crate::touchsel::touch(), |d| d.on_mouse_move(cx.listener(Self::on_mouse_move)))
            .on_action(cx.listener(Self::send))
            .on_action(cx.listener(Self::cancel))
            // The clip widens by a code panel's bleed; the text stays where it was.
            .map(|d| match self.code().fences.is_empty() {
                true => d.w_full(),
                false => d.mx(-CODE_BLEED).px(CODE_BLEED),
            })
            .when_some(self.multiline, |d, max| {
                d.max_h(max).overflow_y_scroll().track_scroll(&self.scroll)
            })
            .font_family(self.look.family)
            .font_weight(self.look.weight)
            .line_height(self.look.line_height)
            .text_size(self.look.size)
            .text_color(self.look.color)
            .child(TextElement { input: cx.entity() })
            .children(menu)
            .children(bar)
            .children(fingers)
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

pub struct SendText(pub String);
/// The text changed.
pub struct InputChanged;

fn is_break(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

fn flatten(text: &str) -> std::borrow::Cow<'_, str> {
    if !text.contains(is_break) {
        return text.into();
    }
    text.replace("\r\n", " ").replace(is_break, " ").into()
}

/// A pasted password or key as one line, the clipboard's own copy wiped.
fn secret_paste(item: gpui::ClipboardItem) -> Zeroizing<String> {
    let parts: Vec<Zeroizing<String>> = item
        .into_entries()
        .filter_map(|e| match e {
            gpui::ClipboardEntry::String(s) => Some(Zeroizing::new(s.into_text())),
            _ => None,
        })
        .collect();
    let mut out = Zeroizing::new(String::with_capacity(parts.iter().map(|p| p.len()).sum()));
    for part in &parts {
        let mut chars = part.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\r' && chars.peek() == Some(&'\n') {
                continue;
            }
            out.push(if is_break(ch) { ' ' } else { ch });
        }
    }
    out
}

/// Only line breaks: a keyboard's Return, not text.
fn is_breaks(text: &str) -> bool {
    !text.is_empty() && text.chars().all(is_break)
}
impl EventEmitter<InputChanged> for TextInput {}

/// A key that would leave the field: Left at its start, Right at its end, Backspace or
/// Delete when empty. Only emitted with `edges`, for a row of fields walked as one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Start,
    End,
    Empty,
}
impl EventEmitter<Edge> for TextInput {}
/// Escape in the field.
pub struct CancelInput;
/// Up in an empty field.
pub struct RecallUp;
impl EventEmitter<RecallUp> for TextInput {}

/// A paste that carried no text but a picture or a file.
pub enum Pasted {
    Image { bytes: Vec<u8>, ext: &'static str },
    /// A GIF, sticker or other picture picked on the keyboard.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    Picked { bytes: Vec<u8>, ext: &'static str },
    Paths(Vec<std::path::PathBuf>),
    /// A file copied under Private Clipboard, straight from memory.
    Held { bytes: Vec<u8>, name: String },
    /// Text too long for one message, to go as a file.
    LongText(String),
    /// Files on an Android clipboard: their bytes are read off the UI thread.
    Clipboard,
}

impl EventEmitter<SendText> for TextInput {}
impl EventEmitter<Nav> for TextInput {}
impl EventEmitter<CancelInput> for TextInput {}
impl EventEmitter<Pasted> for TextInput {}

impl TextInput {
    /// A field whose placeholder follows the app's language.
    pub fn localised(text: fn() -> SharedString, cx: &mut Context<Self>) -> Self {
        let mut t = Self::new(text(), cx);
        t.placeholder_src = Some((text, std::cell::RefCell::new((vector_i18n::generation(), t.placeholder.clone()))));
        t
    }

    fn placeholder_text(&self) -> SharedString {
        let Some((text, cache)) = &self.placeholder_src else { return self.placeholder.clone() };
        let generation = vector_i18n::generation();
        let mut c = cache.borrow_mut();
        if c.0 != generation {
            *c = (generation, text());
        }
        c.1.clone()
    }

    pub fn new(placeholder: impl Into<SharedString>, cx: &mut Context<Self>) -> Self {
        Self {
            focus_handle: cx.focus_handle().tab_stop(true),
            content: FieldText::default(),
            placeholder: placeholder.into(),
            placeholder_src: None,
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_content: FieldText::default(),
            last_bounds: None,
            sel_ends: None,
            hscroll: Default::default(),
            multiline: None,
            center: false,
            right: false,
            scroll: ScrollHandle::new(),
            reveal: false,
            clear_of: Default::default(),
            is_selecting: false,
            drag_at: Point::default(),
            drag_tick: None,
            menu_picked: None,
            menu: None,
            lift_menu: false,
            look: Look::default(),
            clear_on_submit: false,
            submit_empty: false,
            enter_submits: false,
            takes_files: false,
            editing: false,
            twemoji: false,
            max_chars: None,
            keeps: None,
            subs: Default::default(),
            times: Default::default(),
            time_tick: None,
            code: Default::default(),
            nav: false,
            held: false,
            edges: false,
            colors: None,
            chip: false,
            decorated: None,
            bio: false,
            npub_label: None,
            link_label: None,
            here: None,
            customs: Default::default(),
            chips: Default::default(),
            undo: Vec::new(),
            redo: Vec::new(),
            typed: None,
            run: None,
            deleting: false,
            alone: false,
            spell: None,
            assisted: false,
            fmt: None,
            colors_unlocked: false,
            hidden: Default::default(),
        }
    }

    /// Holds words, so a phone's keyboard capitalises, suggests and corrects them. Message boxes
    /// have this without asking.
    pub fn assisted(mut self) -> Self {
        self.assisted = true;
        self
    }

    /// Marks misspelled words, as the chat box does.
    pub fn spellchecked(mut self) -> Self {
        // A checker that loads starts now, so the first word typed can be corrected.
        crate::spell::backend().pending();
        self.spell = Some(Spelling { autocorrect: true, ..Default::default() });
        self
    }

    /// Follows the text with the words already found, and checks it again once typing pauses.
    fn spell_follow(&mut self, cx: &mut Context<Self>) {
        let caret = self.cursor_offset();
        let Some(sp) = self.spell.as_mut() else { return };
        let changed = *sp.text != *self.content;
        if changed {
            sp.words = carry_words(&sp.text, &self.content, &sp.words);
            sp.text = self.content.shared();
        }
        if !changed && !sp.held.is_some_and(|at| at != caret) {
            return;
        }
        sp.held = None;
        sp.due = Some(web_time::Instant::now() + SPELL_WAIT);
        if std::mem::replace(&mut sp.waiting, true) {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(Some(due)) = this.update(cx, |t, _| t.spell.as_ref().and_then(|s| s.due)) else { return };
                let now = web_time::Instant::now();
                if due <= now {
                    break;
                }
                cx.background_executor().timer(due - now).await;
            }
            // The first text a checker sees is what sets it loading.
            while crate::spell::backend().pending() {
                cx.background_executor().timer(SPELL_WAIT).await;
            }
            this.update(cx, |t, cx| {
                t.spell_check();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Turns autocorrect on or off, from the setting.
    pub fn set_autocorrect(&mut self, on: bool) {
        if let Some(sp) = self.spell.as_mut() {
            sp.autocorrect = on;
        }
    }

    /// `typed` went in at `at`: when it is a space or punctuation that ends a misspelled word,
    /// the word becomes the system's correction, in its own undo step.
    fn autocorrect(&mut self, at: usize, typed: &str) {
        let mut chars = typed.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else { return };
        if !(c.is_whitespace() || c.is_ascii_punctuation()) || matches!(c, '\'' | '_' | '@' | '#' | '/' | ':' | '-' | '`' | '*' | '~') {
            return;
        }
        let Some(sp) = self.spell.as_ref().filter(|s| s.autocorrect) else { return };
        if self.look.masked {
            return;
        }
        let Some(word) = word_before(&self.content, at) else { return };
        let original = self.content[word.clone()].to_string();
        if sp.kept.contains(&original) {
            return;
        }
        // Never inside code, a mention or an emoji.
        let code = crate::decorate::tokenize(&self.content, &[])
            .into_iter()
            .any(|(r, d)| matches!(d, crate::decorate::Deco::Code | crate::decorate::Deco::CodeMark | crate::decorate::Deco::Block) && r.start < word.end && word.start < r.end);
        let maths = vector_maths::delimit::spans(&self.content).iter().any(|r| r.start < word.end && word.start < r.end);
        if code || maths || self.subs().iter().any(|s| s.content.start < word.end && word.start < s.content.end) {
            return;
        }
        let checker = crate::spell::backend();
        let Some(fix) = checker.correction(&self.content, word.clone()).filter(|f| *f != original) else { return };
        // The words before it say whether this is the checker's language at all.
        let from = self.content.floor_char_boundary(word.start.saturating_sub(CONTEXT_BYTES));
        let before = &self.content[from..word.start];
        if !trust_correction(&original, &fix, before, &checker.misspelled(before)) {
            return;
        }
        self.undo.push((self.content.clone(), self.selected_range.clone()));
        self.redo.clear();
        self.typed = None;
        self.run = None;
        let caret = self.selected_range.end + fix.len() - original.len();
        self.content = FieldText::join(self.secret(), &self.content[..word.start], &fix, &self.content[word.end..]);
        self.selected_range = caret..caret;
        if let Some(sp) = self.spell.as_mut() {
            sp.corrected = Some((self.content.shared(), original));
        }
    }

    fn spell_check(&mut self) {
        let caret = self.cursor_offset();
        let typing = self.typed.is_some() && self.selected_range.is_empty();
        let subs = self.subs();
        let code = self.code();
        let masked = self.look.masked;
        let Some(sp) = self.spell.as_mut() else { return };
        sp.due = None;
        sp.waiting = false;
        sp.held = None;
        sp.text = self.content.shared();
        if masked {
            sp.words.clear();
            return;
        }
        let mut words = crate::spell::backend().misspelled(&self.content);
        words.retain(|r| !subs.iter().any(|s| s.content.start < r.end && r.start < s.content.end));
        words.retain(|r| !code.fences.iter().any(|f| f.span.start < r.end && r.start < f.span.end));
        outside_links(&self.content, &mut words);
        let formulas = vector_maths::delimit::spans(&self.content);
        words.retain(|r| !formulas.iter().any(|f| f.start < r.end && r.start < f.end));
        if self.content.is_empty() {
            sp.foreign = None;
        }
        if let Some(foreign) = &sp.foreign {
            words.retain(|r| !has_word(foreign, &self.content[r.clone()]));
        }
        if typing && let Some(i) = words.iter().position(|r| r.end == caret) {
            words.remove(i);
            sp.held = Some(caret);
        }
        sp.words = words;
    }

    /// Styles markdown, headers and tags in place, as the rich composer does.
    pub fn decorated(mut self) -> Self {
        self.decorated = Some(Vec::new());
        self
    }

    /// Styles names and place links as a bio shows them, markdown left as typed.
    pub fn as_bio(mut self) -> Self {
        self.bio = true;
        self
    }

    /// The names a picked tag shows as, so `@Name` pills.
    pub fn set_mentions(&mut self, names: Vec<String>, cx: &mut Context<Self>) {
        if self.decorated.as_ref() != Some(&names) {
            self.decorated = Some(names);
            cx.notify();
        }
    }

    /// Draws stock emoji as Twemoji art.
    pub fn twemoji(mut self) -> Self {
        self.twemoji = true;
        self
    }

    /// Draws the edit menu above what would otherwise clip it.
    pub fn lifted(mut self) -> Self {
        self.lift_menu = true;
        self
    }

    /// A tap outside doesn't blur it; the frame around it decides.
    pub fn held(mut self) -> Self {
        self.held = true;
        self
    }

    /// The text's fenced code, coloured as the sent block will be; kept until the text changes.
    fn code(&self) -> std::rc::Rc<Fenced> {
        if self.decorated.is_none() || self.look.masked {
            return Default::default();
        }
        let mut cache = self.code.borrow_mut();
        if *cache.0 != *self.content {
            *cache = (self.content.shared(), std::rc::Rc::new(Fenced::of(&self.content)));
        }
        cache.1.clone()
    }

    /// The colour tags this field keeps out of sight: by finger, where they would fill the box.
    fn hidden(&self) -> std::rc::Rc<Hidden> {
        if !crate::touchsel::touch() || self.fmt.is_none() || self.colors.is_none() || self.look.masked || !self.content.contains('<') {
            return Default::default();
        }
        let mut cache = self.hidden.borrow_mut();
        if *cache.0 != *self.content {
            *cache = (self.content.shared(), std::rc::Rc::new(Hidden::of(&self.content)));
        }
        cache.1.clone()
    }

    /// `offset` clear of any hidden tag it touches.
    fn settled(&self, offset: usize) -> usize {
        let hidden = self.hidden();
        if hidden.is_empty() { offset } else { hidden.caret(hidden.to_view(offset)) }
    }

    /// The selection on its own words, without the hidden tags at its edges.
    fn picked_words(&self) -> Range<usize> {
        let (hidden, sel) = (self.hidden(), self.selected_range.clone());
        if hidden.is_empty() { sel } else { hidden.span(hidden.to_view(sel.start)..hidden.to_view(sel.end)) }
    }

    /// Writes `new` over `range`, leaving hidden tags paired. The new text and where `new` ends.
    fn spliced(&self, range: &Range<usize>, new: &str) -> (FieldText, Range<usize>) {
        let hidden = self.hidden();
        if hidden.is_empty() {
            let text = FieldText::join(self.secret(), &self.content[..range.start], new, &self.content[range.end..]);
            return (text, range.start..range.start + new.len());
        }
        let view = hidden.to_view(range.start)..hidden.to_view(range.end);
        let text = hidden.replace(&self.content, view.clone(), new);
        let after = Hidden::of(&text);
        // Tags typed or pasted in read as nothing once paired.
        let end = after.to_view(text.len()) - (hidden.to_view(self.content.len()) - view.end);
        let wrote = if new.is_empty() { after.span(end..end) } else { after.span(view.start.min(end)..end) };
        (FieldText::of(self.secret(), &text), wrote)
    }

    fn subs(&self) -> std::rc::Rc<[Sub]> {
        let plain = !self.twemoji && self.decorated.is_none() && self.npub_label.is_none() && self.link_label.is_none();
        if plain && self.hidden().is_empty() || self.look.masked {
            return std::rc::Rc::from([]);
        }
        let mut cache = self.subs.borrow_mut();
        // Names can change under the same text, so a draft holding an npub or our link resolves each time.
        let npubs_named = self.npub_label.is_some() && self.content.contains(if self.bio { "npub1" } else { "@npub1" });
        let links_named = (self.npub_label.is_some() || self.link_label.is_some()) && self.content.contains("vectorapp.io/");
        if *cache.0 != *self.content || npubs_named || links_named {
            let mut found: Vec<Found> = Vec::new();
            // Where `found` holds times, by their start.
            let mut timed: Vec<usize> = Vec::new();
            self.times.set(None);
            if self.decorated.is_some() && self.content.contains("<t:") {
                let now = vector_core::clock::now_ms() as f64 / 1000.;
                let mut holds: Option<std::time::Duration> = None;
                for (a, b, unix, style) in crate::texttime::codes(&self.content) {
                    if style == 'R' {
                        let h = crate::texttime::relative_holds(unix, now);
                        holds = Some(holds.map_or(h, |was| was.min(h)));
                    }
                    timed.push(a);
                    found.push((a..b, None, Some(crate::texttime::format(unix, style, now)), None));
                }
                self.times.set(Some((vector_i18n::generation(), holds.map(|h| web_time::Instant::now() + h))));
            }
            if let Some(label) = self.npub_label.as_ref().filter(|_| npubs_named) {
                let mentions = if self.bio { bio_mentions(&self.content) } else { npub_mentions(&self.content) };
                found.extend(mentions.into_iter().map(|r| {
                    let name = label(&self.content[r.end - 63..r.end]);
                    // A centred field's chip can't follow a name over two rows.
                    let name = if self.bio { name.replace(' ', "\u{a0}") } else { name };
                    (r, None, Some(format!("@{name}")), None)
                }));
            }
            if links_named {
                let links = if self.bio {
                    crate::markdown::find_urls(&self.content).into_iter().map(|(a, b)| a..b).collect()
                } else {
                    bare_links(&self.content)
                };
                for r in links {
                    let url = &self.content[r.clone()];
                    if let Some(npub) = crate::markdown::profile_link(url) {
                        if let Some(label) = self.npub_label.as_ref() {
                            let name = label(&npub.to_ascii_lowercase());
                            found.push((r, None, Some(format!("@{name}")), None));
                        }
                    } else if let Some(l) = self.link_label.as_ref().and_then(|label| label(url, self.here.as_deref())) {
                        // The word joiner keeps the icon on the same row as its name.
                        let shown = match l.icon {
                            Some(_) => format!("{EMOJI_SLOT}\u{2060}{}", l.text),
                            None => l.text,
                        };
                        found.push((r, None, Some(shown), l.icon));
                    }
                }
            }
            found.extend(self.hidden().ranges().map(|r| (r, None, Some(String::new()), None)));
            // Nothing inside a name already drawn is drawn again.
            let named: Vec<Range<usize>> = found.iter().map(|f| f.0.clone()).collect();
            let free = |r: &Range<usize>| !named.iter().any(|n| n.start < r.end && r.start < n.end);
            let mut settled = true;
            if self.twemoji {
                for (i, g) in self.content.grapheme_indices(true) {
                    if let Some(src) = crate::emoji::twemoji(g) {
                        if free(&(i..i + g.len())) {
                            found.push((i..i + g.len(), Some(src.into()), None, None));
                        }
                    }
                }
                if !self.customs.is_empty() && self.content.contains(':') {
                    let media = crate::media::shared();
                    for (a, b) in crate::markdown::shortcodes(&self.content) {
                        let Some(url) = self.customs.get(&self.content[a + 1..b - 1]) else { continue };
                        if !free(&(a..b)) {
                            continue;
                        }
                        match media.borrow_mut().custom_small(url) {
                            crate::media::Custom::Ready(image) => found.push((a..b, Some(gpui::ImageSource::Render(image)), None, None)),
                            // Held as a blank slot until it lands, then drawn.
                            crate::media::Custom::Pending => {
                                settled = false;
                                found.push((a..b, None, None, None));
                            }
                            crate::media::Custom::Missing(_) => {}
                        }
                    }
                }
            }
            found.sort_by_key(|f| f.0.start);
            let code = self.code();
            found.retain(|(r, ..)| !code.fences.iter().any(|f| f.span.start < r.end && r.start < f.span.end));
            let mut subs = Vec::new();
            let mut shift = 0isize;
            for (content, src, label, icon) in found {
                let shown = label.as_deref().unwrap_or(EMOJI_SLOT).len();
                let start = (content.start as isize + shift) as usize;
                shift += shown as isize - content.len() as isize;
                subs.push(Sub {
                    time: timed.contains(&content.start),
                    content,
                    display: start..start + shown,
                    src,
                    label: label.map(Into::into),
                    icon,
                });
            }
            *cache = (if settled { self.content.shared() } else { SharedString::default() }, subs.into());
        }
        cache.1.clone()
    }

    /// Retires time labels that now read differently and books the redraw for the next turn.
    /// Only between frames' layouts: offsets must not move under a drawn one.
    fn follow_times(&mut self, cx: &mut Context<Self>) {
        // An emptied field asks for no subs, so it would keep the last draft's clock.
        if !self.content.contains("<t:") {
            self.times.set(None);
        } else {
            self.subs();
        }
        let Some((language, due)) = self.times.get() else {
            self.time_tick = None;
            return;
        };
        if language != vector_i18n::generation() || due.is_some_and(|due| due <= web_time::Instant::now()) {
            self.subs.borrow_mut().0 = SharedString::default();
            self.subs();
        }
        let due = self.times.get().and_then(|(_, due)| due);
        if due == self.time_tick.as_ref().map(|(at, _)| *at) {
            return;
        }
        self.time_tick = due.map(|due| {
            let task = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(due.saturating_duration_since(web_time::Instant::now())).await;
                this.update(cx, |_, cx| cx.notify()).ok();
            });
            (due, task)
        });
    }

    /// The pack emoji this field draws as art, by shortcode.
    pub fn set_customs(&mut self, customs: std::rc::Rc<std::collections::HashMap<String, String>>, cx: &mut Context<Self>) {
        if !std::rc::Rc::ptr_eq(&self.customs, &customs) && *self.customs != *customs {
            self.customs = customs;
            self.subs.borrow_mut().0 = SharedString::default();
            cx.notify();
        }
    }

    /// Shows a pasted `@npub1…` as `@` and what `label` names it.
    pub fn set_npub_labels(&mut self, label: std::rc::Rc<dyn Fn(&str) -> String>) {
        self.npub_label = Some(label);
        self.subs.borrow_mut().0 = SharedString::default();
    }

    /// Shows a pasted channel link as what `label` names it; a profile link reads as its npub does.
    pub fn set_link_labels(&mut self, label: std::rc::Rc<LinkLabeller>) {
        self.link_label = Some(label);
        self.subs.borrow_mut().0 = SharedString::default();
    }

    /// The Community the field writes into, which link names are read from.
    pub fn set_here(&mut self, community: Option<String>, cx: &mut Context<Self>) {
        if self.here != community {
            self.here = community;
            self.subs.borrow_mut().0 = SharedString::default();
            cx.notify();
        }
    }

    /// `offset` moved out of anything drawn in place of its text (a name over an npub or a link, a custom
    /// emoji over its shortcode), toward `forward`'s side: the caret steps over it whole.
    fn out_of_sub(&self, offset: usize, forward: bool) -> usize {
        self.subs()
            .iter()
            .find(|s| s.content.start < offset && offset < s.content.end)
            .map_or(offset, |s| if forward { s.content.end } else { s.content.start })
    }

    /// `text-align: center`.
    pub fn centered(mut self) -> Self {
        self.center = true;
        self
    }

    /// `text-align: right`.
    pub fn right_aligned(mut self) -> Self {
        self.right = true;
        self
    }

    /// Wraps, and scrolls once taller than `max_height`. Enter breaks the line unless the field
    /// sends: see [`enter_submits`](Self::enter_submits) and [`decorated`](Self::decorated).
    pub fn multiline(mut self, max_height: Pixels) -> Self {
        self.multiline = Some(max_height);
        self
    }

    /// A multiline field's tallest before it scrolls, changed after it is built; true if it moved.
    pub fn set_max_height(&mut self, max_height: Pixels) -> bool {
        let moved = self.multiline.is_some_and(|m| (f32::from(m) - f32::from(max_height)).abs() > 0.5);
        if moved {
            self.multiline = Some(max_height);
        }
        moved
    }

    /// The field's height as last laid out.
    pub fn laid_out_height(&self) -> Option<Pixels> {
        let b = self.scroll.bounds();
        (b.size.height > px(0.)).then_some(b.size.height)
    }

    /// Types `text` at the caret, spaced from the words either side (`insertAtCursor`).
    pub fn insert_spaced(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let (start, end) = (self.selected_range.start, self.selected_range.end);
        let before = self.content[..start].chars().next_back();
        let after = self.content[end..].chars().next();
        let mut t = String::new();
        if before.is_some_and(|c| !c.is_whitespace()) {
            t.push(' ');
        }
        t.push_str(text);
        if after.is_some_and(|c| !c.is_whitespace()) {
            t.push(' ');
        }
        self.write(&t, window, cx);
    }

    /// Types `text` at the caret, replacing a selection.
    pub fn type_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.write(text, window, cx);
    }

    fn newline(&mut self, _: &Newline, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline.is_some() {
            self.replace_text_in_range(None, "\n", window, cx);
        }
    }

    /// Up or down a visual line, keeping the caret's x.
    fn vertical(&mut self, dir: f32, select: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(layout) = self
            .last_layout
            .as_ref()
            .filter(|_| self.multiline.is_some())
        else {
            return;
        };
        let p = layout.position(self.to_display(self.cursor_offset()));
        let y = p.y + layout.line_height * dir + layout.line_height / 2.;
        let target = if y < px(0.) {
            0
        } else if y >= layout.height() {
            self.content.len()
        } else {
            self.from_display(layout.index_at(point(p.x, y)))
        };
        if select {
            self.select_to(target, window, cx);
        } else {
            self.move_to(target, window, cx);
        }
    }

    /// Enter submits an empty field too.
    pub fn edges(mut self) -> Self {
        self.edges = true;
        self
    }

    pub fn submit_empty(mut self) -> Self {
        self.submit_empty = true;
        self
    }

    pub fn enter_submits(mut self) -> Self {
        self.enter_submits = true;
        self
    }

    pub fn takes_files(mut self) -> Self {
        self.takes_files = true;
        self
    }

    /// Enter sends with no text: something else (staged files) is the message.
    pub fn set_submit_empty(&mut self, on: bool) {
        self.submit_empty = on;
    }

    pub fn clear_on_submit(mut self) -> Self {
        self.clear_on_submit = true;
        self
    }

    pub fn max_chars(mut self, n: usize) -> Self {
        self.max_chars = Some(n);
        self
    }

    pub fn keeps(mut self, keeps: fn(&str) -> String) -> Self {
        self.keeps = Some(keeps);
        self
    }

    /// Lifts the right-click menu out of a parent that clips, as a scrolling page does.
    pub fn menu_on_top(mut self) -> Self {
        self.lift_menu = true;
        self
    }

    pub fn with_look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn look(&self) -> &Look {
        &self.look
    }

    pub fn set_look(&mut self, look: Look, cx: &mut Context<Self>) {
        self.look = look;
        cx.notify();
    }

    pub fn text(&self) -> &str {
        &self.content
    }

    pub fn set_masked(&mut self, masked: bool, cx: &mut Context<Self>) {
        self.look.masked = masked;
        cx.notify();
    }

    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.placeholder = placeholder.into();
        self.placeholder_src = None;
        cx.notify();
    }

    /// [`set_placeholder`](Self::set_placeholder) for text that follows the app's language.
    pub fn set_localised_placeholder(&mut self, text: fn() -> SharedString, cx: &mut Context<Self>) {
        self.placeholder = text();
        self.placeholder_src = Some((text, std::cell::RefCell::new((vector_i18n::generation(), self.placeholder.clone()))));
        cx.notify();
    }

    pub fn clear(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.reset(window, cx);
    }

    /// Replaces the text, caret at the end.
    pub fn set_caret(&mut self, at: usize, cx: &mut Context<Self>) {
        let at = at.min(self.content.len());
        self.selected_range = at..at;
        self.reveal = true;
        cx.notify();
    }

    /// Everything selected, as a field opened to edit what it holds starts.
    pub fn select_everything(&mut self, cx: &mut Context<Self>) {
        self.selected_range = 0..self.content.len();
        self.selection_reversed = false;
        cx.notify();
    }

    pub fn set_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.forget();
        self.content = FieldText::of(self.secret(), text);
        self.selected_range = self.content.len()..self.content.len();
        self.marked_range = None;
        self.reveal = true;
        cx.notify();
    }

    /// [`Self::set_text`] for a translation, whose own words go unmarked.
    pub fn set_translation(&mut self, text: &str, cx: &mut Context<Self>) {
        self.set_text(text, cx);
        if let Some(sp) = self.spell.as_mut() {
            sp.foreign = Some(self.content.shared());
        }
    }

    fn cancel(&mut self, _: &Cancel, _: &mut Window, cx: &mut Context<Self>) {
        if self.nav || self.chip {
            return cx.emit(Nav::Close);
        }
        cx.emit(CancelInput);
    }

    /// Up, Down, Enter, Tab and Escape go to an open autocomplete.
    pub fn set_nav(&mut self, on: bool) {
        self.nav = on;
    }

    /// Tab and Escape (not Enter or the arrows) go to a suggestion chip.
    /// Colour markup previews as it will send; `Some(true)` when a leading colour command
    /// is Vector's own here.
    pub fn set_colors(&mut self, colors: Option<bool>) -> bool {
        self.colors_unlocked = colors.is_some();
        let changed = std::mem::replace(&mut self.colors, colors) != colors;
        if changed {
            self.hidden.borrow_mut().0 = SharedString::default();
            self.subs.borrow_mut().0 = SharedString::default();
        }
        changed
    }

    pub fn set_chip(&mut self, on: bool) {
        self.chip = on;
    }

    pub fn has_selection(&self) -> bool {
        !self.selected_range.is_empty()
    }

    /// Closes the field's menu or lets go of its selection; false if it had neither.
    pub(crate) fn drop_selection(&mut self, cx: &mut Context<Self>) -> bool {
        if self.menu.take().is_none() {
            if self.selected_range.is_empty() {
                return false;
            }
            let at = self.cursor_offset();
            self.selected_range = at..at;
        }
        cx.notify();
        true
    }

    /// Where a content offset is drawn, in window coordinates, as of the last paint.
    pub fn x_at(&self, offset: usize) -> Option<Pixels> {
        let (bounds, layout) = (self.last_bounds?, self.last_layout.as_ref()?);
        if self.last_content != self.content || self.content.is_empty() {
            return None;
        }
        Some(bounds.origin.x + layout.position(self.to_display(offset)).x)
    }

    /// Its text is never to be suggested, remembered or shown.
    pub fn secret(&self) -> bool {
        self.look.secret || self.look.masked
    }

    /// Holds sentences, not an address, a search or a key.
    pub fn holds_words(&self) -> bool {
        !self.secret() && (self.assisted || self.decorated.is_some())
    }

    /// The caret's byte offset.
    pub fn caret(&self) -> usize {
        self.cursor_offset()
    }

    /// Replaces a byte range, the caret after what went in.
    pub fn replace(
        &mut self,
        range: Range<usize>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range.start.min(self.content.len())..range.end.min(self.content.len());
        self.selected_range = range;
        self.marked_range = None;
        self.write(text, window, cx);
    }

    /// A content offset as an offset into what is drawn.
    fn to_display(&self, offset: usize) -> usize {
        if !self.look.masked {
            let mut shift = 0isize;
            for sub in self.subs().iter() {
                if offset <= sub.content.start {
                    break;
                }
                if offset < sub.content.end {
                    return sub.display.start;
                }
                shift = sub.display.end as isize - sub.content.end as isize;
            }
            return (offset as isize + shift) as usize;
        }
        self.content[..offset.min(self.content.len())]
            .graphemes(true)
            .count()
            * BULLET.len()
    }

    /// An offset into what is drawn as a content offset.
    fn from_display(&self, offset: usize) -> usize {
        if !self.look.masked {
            let mut shift = 0isize;
            for sub in self.subs().iter() {
                if offset <= sub.display.start {
                    break;
                }
                if offset < sub.display.end {
                    // A slot's one inner boundary sits at 1em of its 1.25em, past the art's middle.
                    let past = offset - sub.display.start;
                    let after = if sub.label.is_none() { past * 2 >= sub.display.len() } else { past > sub.display.len() / 2 };
                    return if after {
                        sub.content.end
                    } else {
                        sub.content.start
                    };
                }
                shift = sub.content.end as isize - sub.display.end as isize;
            }
            // The last painted layout can be longer than the text now is.
            return self.content.floor_char_boundary((offset as isize + shift).max(0) as usize);
        }
        let n = offset / BULLET.len();
        self.content
            .grapheme_indices(true)
            .nth(n)
            .map(|(i, _)| i)
            .unwrap_or(self.content.len())
    }

    /// A multiline field that sends nothing: submitting it would only wipe what was typed.
    fn is_prose(&self) -> bool {
        self.multiline.is_some() && !self.enter_submits && self.decorated.is_none()
    }

    /// A tapped Send, which Send on Enter doesn't govern. Keeps the word a keyboard is still composing.
    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked_range.take().is_some() {
            window.notify_text_input_changed(&self.focus_handle);
        }
        self.send_now(&SendNow, window, cx);
    }

    fn send(&mut self, _: &Send, window: &mut Window, cx: &mut Context<Self>) {
        // Enter mid-composition commits the IME text rather than sending it.
        if self.marked_range.is_some() {
            return;
        }
        if self.nav {
            return cx.emit(Nav::Pick);
        }
        let send_off = || {
            self.decorated.is_some() && crate::backend::device::get("send_on_enter").as_deref() == Some("false")
        };
        if self.is_prose() || (self.multiline.is_some() && send_off()) {
            return self.replace_text_in_range(None, "\n", window, cx);
        }
        self.send_now(&SendNow, window, cx);
    }

    /// Ctrl/Cmd + Enter sends whatever Send on Enter says.
    fn send_now(&mut self, _: &SendNow, window: &mut Window, cx: &mut Context<Self>) {
        if self.marked_range.is_some() || self.is_prose() {
            return;
        }
        if self.nav {
            return cx.emit(Nav::Pick);
        }
        let text = self.content.trim().to_string();
        if text.is_empty() && !self.submit_empty {
            return;
        }
        if self.clear_on_submit {
            self.reset(window, cx);
        }
        cx.emit(SendText(text));
    }
}

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, None),
        KeyBinding::new("delete", Delete, None),
        KeyBinding::new("left", Left, None),
        KeyBinding::new("right", Right, None),
        KeyBinding::new("shift-left", SelectLeft, None),
        KeyBinding::new("shift-right", SelectRight, None),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-a"
            } else {
                "ctrl-a"
            },
            SelectAll,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-v"
            } else {
                "ctrl-v"
            },
            Paste,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-c"
            } else {
                "ctrl-c"
            },
            Copy,
            None,
        ),
        KeyBinding::new(
            if cfg!(target_os = "macos") {
                "cmd-x"
            } else {
                "ctrl-x"
            },
            Cut,
            None,
        ),
        KeyBinding::new("home", Home, None),
        KeyBinding::new("end", End, None),
        KeyBinding::new("ctrl-cmd-space", ShowCharacterPalette, None),
        KeyBinding::new("enter", Send, Some("TextInput")),
        KeyBinding::new("shift-enter", Newline, Some("TextInput")),
        KeyBinding::new("up", Up, Some("TextInput")),
        KeyBinding::new("down", Down, Some("TextInput")),
        KeyBinding::new("shift-up", SelectUp, Some("TextInput")),
        KeyBinding::new("shift-down", SelectDown, Some("TextInput")),
        KeyBinding::new("escape", Cancel, Some("TextInput")),
        KeyBinding::new("tab", Tab, Some("TextInput")),
        KeyBinding::new("shift-tab", TabBack, Some("TextInput")),
        KeyBinding::new("tab", Tab, None),
        KeyBinding::new("shift-tab", TabBack, None),
        KeyBinding::new("shift-home", SelectHome, None),
        KeyBinding::new("shift-end", SelectEnd, None),
    ]);
    // macOS moves by word on Option and to the ends on Cmd, where Ctrl B and E move the caret.
    macro_rules! os {
        ($mac:literal, $other:literal) => {
            if cfg!(target_os = "macos") { $mac } else { $other }
        };
    }
    cx.bind_keys([
        KeyBinding::new(os!("cmd-z", "ctrl-z"), Undo, None),
        KeyBinding::new(os!("cmd-shift-z", "ctrl-shift-z"), Redo, None),
        KeyBinding::new(os!("alt-left", "ctrl-left"), WordLeft, None),
        KeyBinding::new(os!("alt-right", "ctrl-right"), WordRight, None),
        KeyBinding::new(os!("alt-shift-left", "ctrl-shift-left"), SelectWordLeft, None),
        KeyBinding::new(os!("alt-shift-right", "ctrl-shift-right"), SelectWordRight, None),
        KeyBinding::new(os!("alt-backspace", "ctrl-backspace"), DeleteWordLeft, None),
        KeyBinding::new(os!("alt-delete", "ctrl-delete"), DeleteWordRight, None),
        KeyBinding::new(os!("cmd-b", "ctrl-b"), Bold, Some("TextInput")),
        KeyBinding::new(os!("cmd-i", "ctrl-i"), Italic, Some("TextInput")),
        KeyBinding::new(os!("cmd-e", "ctrl-e"), Code, Some("TextInput")),
        KeyBinding::new(os!("cmd-shift-x", "ctrl-shift-x"), Strike, Some("TextInput")),
        KeyBinding::new(os!("cmd-enter", "ctrl-enter"), SendNow, Some("TextInput")),
    ]);
    if cfg!(target_os = "macos") {
        cx.bind_keys([
            KeyBinding::new("cmd-left", Home, None),
            KeyBinding::new("cmd-right", End, None),
            KeyBinding::new("cmd-shift-left", SelectHome, None),
            KeyBinding::new("cmd-shift-right", SelectEnd, None),
        ]);
    } else {
        cx.bind_keys([KeyBinding::new("ctrl-y", Redo, None)]);
    }
}

#[cfg(test)]
mod npub_tests {
    use super::{bare_links, bio_mentions, npub_mentions, outside_links};

    #[test]
    fn links_are_found_outside_code_and_markdown_targets() {
        let link = "https://vectorapp.io/go#c/ab/cd";
        let text = format!("( {link} / `{link}` [x]({link}) ```\n{link}\n``` {link}.");
        let found: Vec<&str> = bare_links(&text).into_iter().map(|r| &text[r]).collect();
        assert_eq!(found, [link, link]);
    }

    #[test]
    fn spelling_leaves_links_alone() {
        let text = "teh (https://vectorapp.io/go#c/abcd) www.exmaple.com wrod";
        let word = |w: &str| {
            let at = text.find(w).unwrap();
            at..at + w.len()
        };
        let mut words = vec![word("teh"), word("vectorapp"), word("abcd"), word("exmaple"), word("wrod")];
        outside_links(text, &mut words);
        assert_eq!(words, [word("teh"), word("wrod")]);
    }

    #[test]
    fn pasted_npub_mentions_outside_code() {
        let n = "npub1v84qsqlcs56j8dmh6s22eccnpn2d87fdutxhl7rftseh67wzamhqfv9ft6";
        let text = format!("hi @{n} and `@{n}` and @npub1bad"); // i18n-exempt: fixture
        let found = npub_mentions(&text);
        assert_eq!(found.len(), 1);
        assert_eq!(&text[found[0].clone()], format!("@{n}"));
    }

    #[test]
    fn a_bio_names_npubs_however_written_but_not_inside_links() {
        let n = "npub1v84qsqlcs56j8dmh6s22eccnpn2d87fdutxhl7rftseh67wzamhqfv9ft6";
        let text = format!("of {n}, @{n}, nostr:{n} https://njump.me/{n} and x{n}"); // i18n-exempt: fixture
        let found: Vec<&str> = bio_mentions(&text).into_iter().map(|r| &text[r]).collect();
        assert_eq!(found, [n.to_string(), format!("@{n}"), format!("nostr:{n}")]);
    }
}

/// Tab and Shift-Tab between the text fields on screen, in reading order. A field counts only
/// where a press would reach it, so a dialog's fields cycle among themselves, not out to the
/// composer it covers.
mod tab_order {
    use std::cell::RefCell;

    use gpui::{App, Bounds, Entity, EntityId, Hitbox, HitboxBehavior, Pixels, Point, WeakEntity, Window};

    use super::TextInput;

    struct Placed {
        input: WeakEntity<TextInput>,
        hitbox: Hitbox,
        probe: Point<Pixels>,
    }

    thread_local! {
        static PLACED: RefCell<Vec<(EntityId, Placed)>> = const { RefCell::new(Vec::new()) };
    }

    /// Where a field was laid out this frame, and the point a press would take to reach it.
    pub fn place(input: &Entity<TextInput>, bounds: Bounds<Pixels>, window: &mut Window) {
        let seen = bounds.intersect(&window.content_mask().bounds);
        if seen.size.width <= Pixels::ZERO || seen.size.height <= Pixels::ZERO {
            return;
        }
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let id = input.entity_id();
        let placed = Placed { input: input.downgrade(), hitbox, probe: seen.center() };
        PLACED.with(|p| {
            let mut p = p.borrow_mut();
            p.retain(|(_, e)| e.input.upgrade().is_some());
            match p.iter_mut().find(|(at, _)| *at == id) {
                Some(slot) => slot.1 = placed,
                None => p.push((id, placed)),
            }
        });
    }

    /// Focus the next field (or the previous one) from `from`, with its text selected. False
    /// when there is no other. `from` is mid-update, so it is only compared, never read.
    pub fn step(from: EntityId, back: bool, window: &mut Window, cx: &mut App) -> bool {
        let mut open: Vec<(Bounds<Pixels>, Entity<TextInput>)> = PLACED.with(|p| {
            p.borrow()
                .iter()
                .filter(|(_, e)| e.hitbox.is_hovered_at(e.probe, window))
                .filter_map(|(_, e)| Some((e.hitbox.bounds, e.input.upgrade()?)))
                .collect()
        });
        // Rows a few points apart still read as one line.
        open.sort_by(|(a, _), (b, _)| {
            let (ay, by) = ((f32::from(a.top()) / 8.).round(), (f32::from(b.top()) / 8.).round());
            ay.total_cmp(&by).then(f32::from(a.left()).total_cmp(&f32::from(b.left())))
        });
        let Some(here) = open.iter().position(|(_, e)| e.entity_id() == from) else {
            return false;
        };
        if open.len() < 2 {
            return false;
        }
        let next = if back { (here + open.len() - 1) % open.len() } else { (here + 1) % open.len() };
        let target = open[next].1.clone();
        let handle = target.read(cx).focus_handle.clone();
        target.update(cx, |t, cx| {
            t.selected_range = 0..t.content.len();
            t.selection_reversed = false;
            cx.notify();
        });
        window.focus(&handle, cx);
        true
    }
}

#[cfg(test)]
mod spell_tests {
    use super::{carry_words, flatten, is_breaks, px, spell_dots, word_before};

    #[test]
    fn one_line_fields_take_no_breaks() {
        assert!(is_breaks("\n") && is_breaks("\r\n") && is_breaks("\u{2028}"));
        assert!(!is_breaks("") && !is_breaks("a\n"));
        assert_eq!(flatten("one\r\ntwo\nthree\u{2029}four"), "one two three four");
        assert!(matches!(flatten("plain"), std::borrow::Cow::Borrowed("plain")));
    }

    #[test]
    fn autocorrect_touches_prose_only() {
        let at = |t: &str| word_before(t, t.len()).map(|r| t[r].to_string());
        assert_eq!(at("I said teh").as_deref(), Some("teh"));
        assert_eq!(at("(teh").as_deref(), Some("teh"));
        assert_eq!(at("don't").as_deref(), Some("don't"));
        assert_eq!(at("see example.cmo"), None);
        assert_eq!(at("@jskity"), None);
        assert_eq!(at("#tagg"), None);
        assert_eq!(at(":smiel"), None);
        assert_eq!(at("abc123"), None);
        assert_eq!(at("hi "), None);
        assert_eq!(at("\u{3000}teh").as_deref(), Some("teh"));
        assert_eq!(at("a\u{a0}teh").as_deref(), Some("teh"));
        assert_eq!(at("x\u{2028}(teh").as_deref(), Some("teh"));
    }

    #[test]
    fn autocorrect_leaves_another_language_alone() {
        use super::trust_correction as trust;
        // Accented words are never turned into plain ones.
        for (typed, fix) in [("tôi", "toilet"), ("yêu", "you"), ("mãi", "mail")] {
            assert!(!trust(typed, fix, "", &[]), "{typed}");
            assert!(!trust(typed, fix, "I said ", &[]), "{typed}");
        }
        // With nothing before, only the unmistakable slips.
        assert!(trust("teh", "the", "", &[]));
        assert!(trust("im", "I'm", "", &[]));
        assert!(!trust("toi", "to", "", &[]));
        assert!(!trust("saya", "say", "", &[]));
        // Words the checker knows vouch for any fix; words it doesn't, for none.
        assert!(trust("wrold", "world", "hello big ", &[]));
        assert!(trust("helo", "hello", "@ann https://x.y I said ", &[0..4, 5..16]));
        assert!(!trust("yeu", "you", "toi ", &[0..3]));
        assert!(!trust("makan", "making", "saya mau ", &[0..4, 5..8]));
        assert!(!trust("teh", "the", "xin chao ", &[0..3, 4..8]));
    }

    #[test]
    fn words_clear_of_an_edit_follow_it() {
        let old = "teh cat hsa ran"; // i18n-exempt: fixture
        let words = [0..3, 8..11];
        // Typing in the middle shifts the word after it.
        assert_eq!(carry_words(old, "teh big cat hsa ran", &words), [0..3, 12..15]);
        // A letter joined onto a word drops it until the next check.
        assert_eq!(carry_words(old, "tehx cat hsa ran", &words), [9..12]);
        // A space after it keeps it.
        assert_eq!(carry_words("teh", "teh ", &[0..3]), [0..3]);
        // Wide characters before don't split a boundary.
        assert_eq!(carry_words("👋 teh", "👋👋 teh", &[5..8]), [9..12]);
    }

    #[test]
    fn dots_fit_whole_and_centred() {
        let xs: Vec<f32> = spell_dots(px(0.), px(20.)).map(f32::from).collect();
        assert_eq!(xs.len(), 4);
        let last = xs[3] + 3.;
        assert!((xs[0] - (20. - last)).abs() < 0.01);
        assert_eq!(spell_dots(px(0.), px(2.)).count(), 0);
    }
}

#[cfg(test)]
mod deco_tests {
    use std::ops::Range;

    use gpui::{FontStyle, FontWeight, TextRun, font, hsla};

    use super::{deco_runs, paint_runs};
    use crate::decorate::{Deco, tokenize};

    /// Plain runs over `text`, cut at `splits` the way IME marked text cuts the composer's runs.
    fn plain(text: &str, splits: &[usize]) -> Vec<TextRun> {
        let mut edges = vec![0];
        edges.extend_from_slice(splits);
        edges.push(text.len());
        edges
            .windows(2)
            .map(|w| TextRun {
                len: w[1] - w[0],
                font: font("Test"), // i18n-exempt: fixture
                color: hsla(0., 0., 1., 1.),
                background_color: None,
                underline: None,
                strikethrough: None,
            })
            .collect()
    }

    /// The composer's span list: markdown tokens plus colour-tag marks, with the colour paint.
    fn spans(text: &str) -> (Vec<(Range<usize>, Deco)>, Vec<(Range<usize>, gpui::Hsla)>) {
        let tokens = tokenize(text, &[]);
        let (marks, paint) = crate::textcolor::composer_paint(text, false, &[]);
        let mut spans: Vec<_> = tokens.into_iter().chain(marks.into_iter().map(|r| (r, Deco::Mark))).collect();
        spans.sort_by_key(|(r, _)| r.start);
        (spans, paint)
    }

    /// Lengths sum to the text, no run is empty and every edge is a char boundary: anything else
    /// makes layout_line slice out of range and abort.
    fn check(text: &str, runs: &[TextRun]) {
        assert_eq!(runs.iter().map(|r| r.len).sum::<usize>(), text.len(), "{text:?}");
        let mut at = 0;
        for r in runs {
            assert!(r.len > 0, "{text:?}: empty run");
            at += r.len;
            assert!(text.is_char_boundary(at), "{text:?}: run edge {at} inside a char");
        }
    }

    fn run_at(runs: &[TextRun], byte: usize) -> &TextRun {
        let mut at = 0;
        runs.iter()
            .find(|r| {
                at += r.len;
                byte < at
            })
            .unwrap()
    }

    #[test]
    fn bold_around_colour_tag_keeps_lengths() {
        for text in [
            "**<color=red>hi</color>**",
            "a **<color=red>hi</color>** b",
            "*<color=red>hi</color>*",
            "***<color=#0f0>h\u{e9}llo</color>***",
            "**<color=red>a</color> <color=blue>b</color>**",
        ] {
            let (spans, paint) = spans(text);
            for splits in [vec![], vec![text.len() / 2], vec![1, text.len() - 1]] {
                let splits: Vec<usize> = splits.into_iter().filter(|&s| s > 0 && s < text.len() && text.is_char_boundary(s)).collect();
                let runs = paint_runs(deco_runs(plain(text, &splits), &spans), &paint);
                check(text, &runs);
            }
        }
        let text = "**<color=red>hi</color>**";
        let (spans, paint) = spans(text);
        let runs = paint_runs(deco_runs(plain(text, &[]), &spans), &paint);
        let hi = text.find("hi").unwrap();
        assert_eq!(run_at(&runs, hi).font.weight, FontWeight::BOLD, "bold reaches inside the tag");
        assert!(run_at(&runs, 2).color.a < 1., "the tag itself is dimmed");
    }

    /// The crash site itself: the macOS shaper slices the text by each run's length, so the old
    /// runs for `**<color=red>hi</color>**` aborted inside layout_line.
    #[cfg(target_os = "macos")]
    #[test]
    fn the_platform_shaper_takes_bold_around_colour() {
        use gpui::PlatformTextSystem;
        let ts = gpui_apple::AppleTextSystem::new();
        ts.add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Rubik-Regular.ttf"))]).unwrap();
        let fallback = ts.font_id(&font("Rubik")).unwrap(); // i18n-exempt: font name
        for text in ["**<color=red>hi</color>**", "_**<color=#f0f>x</color> y**_"] {
            let (spans, paint) = spans(text);
            let runs = paint_runs(deco_runs(plain(text, &[]), &spans), &paint);
            let font_runs: Vec<gpui::FontRun> = runs
                .iter()
                .map(|r| gpui::FontRun { len: r.len, font_id: ts.font_id(&r.font).unwrap_or(fallback) })
                .collect();
            let line = ts.layout_line(text, gpui::px(16.), &font_runs);
            assert_eq!(line.len, text.len(), "{text:?}");
        }
    }

    #[test]
    fn nested_and_overlapping_spans_keep_lengths() {
        for text in ["**bold _it_ bold**", "***both*** and *one **two** one*", "~~**x**~~ `c` **a `b` c**"] {
            let (spans, paint) = spans(text);
            check(text, &paint_runs(deco_runs(plain(text, &[3]), &spans), &paint));
        }
        // Spans that cross rather than nest, over runs cut mid-span.
        let text = "abcdefghij";
        let spans = vec![(0..6, Deco::Bold), (3..9, Deco::Italic), (4..5, Deco::Mark)];
        let runs = deco_runs(plain(text, &[2, 7]), &spans);
        check(text, &runs);
        let r = run_at(&runs, 4);
        assert!(r.font.weight == FontWeight::BOLD && r.font.style == FontStyle::Italic);
        assert_eq!(run_at(&runs, 7).font.weight, FontWeight::NORMAL);
        assert_eq!(run_at(&runs, 9).font.style, FontStyle::Normal);
        // Overlapping paint keeps lengths too.
        let paint = vec![(1..6, hsla(0., 1., 0.5, 1.)), (4..8, hsla(0.5, 1., 0.5, 1.))];
        check(text, &paint_runs(runs, &paint));
    }
}

#[cfg(test)]
mod fuzz_tests {
    use std::ops::Range;

    use gpui::{TextRun, font, hsla};

    use super::{carry_words, clip_runs, deco_runs, npub_mentions, paint_runs, slot_runs, word_before};
    use crate::decorate::{Deco, tokenize};
    use crate::textfuzz::Rng;

    const DECOS: [Deco; 11] = [
        Deco::Mark, Deco::CodeMark, Deco::Bold, Deco::Header, Deco::Italic, Deco::BoldItalic, Deco::Strike, Deco::Spoiler,
        Deco::Code, Deco::Mention, Deco::Subtext,
    ];

    fn plain(text: &str, r: &mut Rng) -> Vec<TextRun> {
        let mut edges: Vec<usize> = (0..r.below(4)).map(|_| r.boundary(text)).chain([0, text.len()]).collect();
        edges.sort_unstable();
        edges.dedup();
        edges
            .windows(2)
            .map(|w| TextRun {
                len: w[1] - w[0],
                font: font("Test"), // i18n-exempt: fixture
                color: hsla(0., 0., 1., 1.),
                background_color: None,
                underline: None,
                strikethrough: None,
            })
            .collect()
    }

    fn span(text: &str, r: &mut Rng) -> Range<usize> {
        let (a, b) = (r.boundary(text), r.boundary(text));
        a.min(b)..a.max(b)
    }

    /// Lengths sum to the text and every edge is a char boundary: the shapers slice by them.
    fn check(text: &str, runs: &[TextRun], what: &str) {
        assert_eq!(runs.iter().map(|r| r.len).sum::<usize>(), text.len(), "{what}: {text:?}");
        let mut at = 0;
        for r in runs {
            at += r.len;
            assert!(text.is_char_boundary(at), "{what}: {text:?}: edge {at} inside a char");
        }
    }

    fn in_text(text: &str, r: &Range<usize>, what: &str) {
        assert!(r.start <= r.end && r.end <= text.len(), "{what}: {r:?} out of {text:?}");
        assert!(text.is_char_boundary(r.start) && text.is_char_boundary(r.end), "{what}: {r:?} splits a char in {text:?}");
    }

    fn env(name: &str, default: u64) -> u64 {
        std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
    }

    #[test]
    fn composer_runs_always_cover_the_text() {
        cover(env("TEXTFUZZ_ITERS", 3000) as usize, env("TEXTFUZZ_SEED", 0x517c_c1b7_2722_0a95), &mut |_, _| {});
    }

    /// Every stage of the composer's run building over random text, spans and splits; `done` sees the finished runs.
    fn cover(iters: usize, seed: u64, done: &mut dyn FnMut(&str, &[TextRun])) {
        let mut r = Rng(seed);
        for _ in 0..iters {
            let text = r.text();
            let mut spans: Vec<(Range<usize>, Deco)> = tokenize(&text, &["alice".into(), "\u{6771}\u{4eac}".into()]);
            for (range, _) in &spans {
                in_text(&text, range, "tokenize");
            }
            let skip: Vec<Range<usize>> = (0..r.below(3)).map(|_| span(&text, &mut r)).collect();
            let (marks, mut paint) = crate::textcolor::composer_paint(&text, r.below(2) == 0, &skip);
            for range in &marks {
                in_text(&text, range, "colour marks");
            }
            for (range, _) in &paint {
                in_text(&text, range, "colour paint");
            }
            spans.extend(marks.into_iter().map(|m| (m, Deco::Mark)));
            for _ in 0..r.below(4) {
                spans.push((span(&text, &mut r), DECOS[r.below(DECOS.len())]));
            }
            for _ in 0..r.below(3) {
                paint.push((span(&text, &mut r), hsla(0.3, 1., 0.5, 1.)));
            }
            spans.sort_by_key(|(range, _)| range.start);
            let runs = plain(&text, &mut r);
            check(&text, &runs, "plain");
            let runs = deco_runs(runs, &spans);
            check(&text, &runs, "deco_runs");
            let runs = paint_runs(runs, &paint);
            check(&text, &runs, "paint_runs");
            let mut slots: Vec<Range<usize>> = (0..r.below(3)).map(|_| span(&text, &mut r)).collect();
            slots.sort_by_key(|s| s.start);
            let mut last = 0;
            slots.retain(|s| s.start >= last && s.start < s.end && {
                last = s.end;
                true
            });
            let runs = slot_runs(runs, &slots);
            check(&text, &runs, "slot_runs");
            done(&text, &runs);
            let range = span(&text, &mut r);
            let clipped = clip_runs(&runs, range.clone(), 3);
            if !runs.is_empty() {
                assert_eq!(clipped.iter().map(|c| c.len).sum::<usize>(), range.len() + 3, "clip_runs: {text:?} {range:?}");
            }
            for found in npub_mentions(&text) {
                in_text(&text, &found, "npub_mentions");
            }
            if let Some(word) = word_before(&text, r.boundary(&text)) {
                in_text(&text, &word, "word_before");
            }
            let new = r.text();
            let words: Vec<Range<usize>> = (0..r.below(3)).map(|_| span(&text, &mut r)).collect();
            for word in carry_words(&text, &new, &words) {
                in_text(&new, &word, "carry_words");
            }
        }
    }

    /// The platform shaper slices text by run length; it must take whatever the stages produce.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_platform_shaper_takes_fuzzed_runs() {
        use gpui::PlatformTextSystem;
        let ts = gpui_wgpu::CosmicTextSystem::new("Rubik"); // i18n-exempt: font name
        ts.add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Rubik-Regular.ttf"))]).unwrap();
        let fallback = ts.font_id(&font("Rubik")).unwrap(); // i18n-exempt: font name
        cover(env("SHAPEFUZZ_ITERS", 600) as usize, env("TEXTFUZZ_SEED", 0x2545_f491_4f6c_dd1d), &mut |text, runs| {
            let flat = text.replace(['\n', '\r'], " ");
            let font_runs: Vec<gpui::FontRun> = runs.iter().map(|r| gpui::FontRun { len: r.len, font_id: fallback }).collect();
            let line = ts.layout_line(&flat, gpui::px(16.), &font_runs);
            assert_eq!(line.len, flat.len(), "{text:?}");
        });
    }
}

#[cfg(test)]
mod enter_tests {
    use super::*;

    fn press(cx: &mut gpui::TestAppContext, build: fn(TextInput) -> TextInput, keys: &str) -> String {
        cx.update(bind_keys);
        let (input, cx) = cx.add_window_view(|_, cx| build(TextInput::new("", cx)));
        cx.update(|window, cx| window.focus(&input.focus_handle(cx), cx));
        cx.run_until_parked();
        cx.simulate_keystrokes(keys);
        input.read_with(cx, |i, _| i.text().to_string())
    }

    #[gpui::test]
    fn only_fields_of_words_ask_for_a_keyboards_help(cx: &mut gpui::TestAppContext) {
        let mut asked = |build: fn(TextInput) -> TextInput| {
            let (input, cx) = cx.add_window_view(|_, cx| build(TextInput::new("", cx)));
            cx.update(|window, cx| input.update(cx, |t, cx| t.text_input_configuration(window, cx)))
        };
        let message = asked(|t| t.decorated().spellchecked());
        assert_eq!(message.autocapitalize, gpui::Autocapitalize::Sentences);
        assert!(message.autocorrect && message.suggestions);
        assert!(asked(|t| t.assisted()).suggestions);
        let search = asked(|t| t);
        assert_eq!(search.autocapitalize, gpui::Autocapitalize::None);
        assert!(!search.autocorrect && !search.suggestions);
        let password = asked(|t| t.assisted().with_look(Look { masked: true, ..Look::default() }));
        assert!(password.secret && !password.suggestions);
        let corrections_off = asked(|t| {
            let mut t = t.decorated().spellchecked();
            t.set_autocorrect(false);
            t
        });
        assert!(!corrections_off.autocorrect && corrections_off.suggestions);
    }

    #[gpui::test]
    fn enter_breaks_the_line_in_a_prose_field(cx: &mut gpui::TestAppContext) {
        assert_eq!(press(cx, |i| i.multiline(px(100.)), "a enter b shift-enter c"), "a\nb\nc");
    }

    #[gpui::test]
    fn ctrl_enter_keeps_a_prose_fields_text(cx: &mut gpui::TestAppContext) {
        let keys = if cfg!(target_os = "macos") { "a cmd-enter" } else { "a ctrl-enter" };
        assert_eq!(press(cx, |i| i.multiline(px(100.)), keys), "a");
    }

    #[gpui::test]
    fn enter_still_submits_where_asked(cx: &mut gpui::TestAppContext) {
        assert_eq!(press(cx, |i| i.multiline(px(100.)).enter_submits().clear_on_submit(), "a enter"), "");
    }

    #[gpui::test]
    fn enter_keeps_what_a_field_holds(cx: &mut gpui::TestAppContext) {
        assert_eq!(press(cx, |i| i, "a enter b"), "ab");
    }

    #[gpui::test]
    fn the_send_button_sends_with_send_on_enter_off(cx: &mut gpui::TestAppContext) {
        cx.update(bind_keys);
        crate::backend::device::set("send_on_enter", "false");
        let (input, cx) = cx.add_window_view(|_, cx| TextInput::new("", cx).multiline(px(100.)).decorated().clear_on_submit());
        cx.update(|window, cx| window.focus(&input.focus_handle(cx), cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("a enter b");
        assert_eq!(input.read_with(cx, |i, _| i.text().to_string()), "a\nb");
        cx.update(|window, cx| input.update(cx, |i, cx| i.submit(window, cx)));
        assert_eq!(input.read_with(cx, |i, _| i.text().to_string()), "");
        crate::backend::device::set("send_on_enter", "true");
    }

    #[gpui::test]
    fn a_selection_dragged_past_the_edge_scrolls_the_field(cx: &mut gpui::TestAppContext) {
        let (input, cx) = cx.add_window_view(|_, cx| TextInput::new("", cx).multiline(px(100.)));
        cx.simulate_resize(gpui::size(px(400.), px(300.)));
        let text = (0..40).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
        input.update(cx, |i, cx| i.set_text(&text, cx));
        cx.update(|window, cx| input.update(cx, |i, cx| i.move_to(0, window, cx)));
        cx.run_until_parked();
        // The caret's reveal scrolls as it paints; the press needs the frame after.
        input.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let view = input.read_with(cx, |i, _| i.scroll.bounds());
        let press = view.origin + point(px(1.), px(5.));
        let none = gpui::Modifiers::none();
        cx.simulate_mouse_down(press, MouseButton::Left, none);
        cx.simulate_mouse_move(point(px(200.), view.bottom() + px(30.)), MouseButton::Left, none);
        cx.run_until_parked();
        let scroll_frames = |cx: &mut gpui::VisualTestContext, frames: usize| {
            for _ in 0..frames {
                cx.update(|window, cx| input.update(cx, |i, cx| i.drag_scroll(0.016, window, cx)));
                cx.run_until_parked();
            }
        };
        let first = input.read_with(cx, |i, _| (i.scroll.offset().y, i.selected_range.end));
        assert!(first.1 < text.len(), "the line at the edge, not the whole text");
        scroll_frames(cx, 10);
        let later = input.read_with(cx, |i, _| (i.scroll.offset().y, i.selected_range.end));
        assert!(later.0 < first.0 && later.1 > first.1, "{first:?} {later:?}");
        scroll_frames(cx, 400);
        input.read_with(cx, |i, _| {
            assert_eq!(i.selected_range, 0..text.len());
            assert_eq!(i.scroll.offset().y, -i.scroll.max_offset().y);
        });
        // And back up past the top.
        cx.simulate_mouse_move(point(px(1.), view.top() - px(30.)), MouseButton::Left, none);
        scroll_frames(cx, 400);
        input.read_with(cx, |i, _| {
            assert_eq!(i.scroll.offset().y, px(0.));
            assert_eq!(i.selected_range, 0..0);
        });
        cx.simulate_mouse_up(point(px(1.), view.top() - px(30.)), MouseButton::Left, none);
        cx.simulate_mouse_move(point(px(200.), view.bottom() + px(30.)), None, none);
        scroll_frames(cx, 10);
        input.read_with(cx, |i, _| assert_eq!((i.scroll.offset().y, i.selected_range.clone()), (px(0.), 0..0)));
    }

    #[gpui::test]
    fn a_selection_dragged_past_a_one_line_field_scrolls_it(cx: &mut gpui::TestAppContext) {
        let (input, cx) = cx.add_window_view(|_, cx| TextInput::new("", cx));
        cx.simulate_resize(gpui::size(px(200.), px(100.)));
        let text = "word ".repeat(80);
        input.update(cx, |i, cx| i.set_text(&text, cx));
        cx.update(|window, cx| input.update(cx, |i, cx| i.move_to(0, window, cx)));
        cx.run_until_parked();
        let view = input.read_with(cx, |i, _| i.last_bounds.unwrap());
        let y = view.center().y;
        let none = gpui::Modifiers::none();
        cx.simulate_mouse_down(point(view.left() + px(1.), y), MouseButton::Left, none);
        cx.simulate_mouse_move(point(px(230.), y), MouseButton::Left, none);
        cx.run_until_parked();
        let first = input.read_with(cx, |i, _| i.selected_range.end);
        for _ in 0..600 {
            cx.update(|window, cx| input.update(cx, |i, cx| i.drag_scroll(0.016, window, cx)));
            cx.run_until_parked();
        }
        let last = input.read_with(cx, |i, _| i.selected_range.end);
        assert!(first < last, "{first} {last}");
        assert_eq!(last, text.len());
    }

    #[gpui::test]
    fn the_spelling_menus_pick_opens_no_format_bar(cx: &mut gpui::TestAppContext) {
        let (input, cx) = cx.add_window_view(|_, cx| TextInput::new("", cx).multiline(px(100.)).spellchecked().format_bar());
        cx.simulate_resize(gpui::size(px(400.), px(300.)));
        cx.update(|window, cx| window.focus(&input.focus_handle(cx), cx));
        input.update(cx, |i, cx| i.set_text("a mispeled word", cx));
        cx.run_until_parked();
        input.update(cx, |i, _| {
            let sp = i.spell.as_mut().unwrap();
            (sp.text, sp.words) = (i.content.shared(), vec![2..10]);
        });
        let at = input.read_with(cx, |i, _| i.point_for_test(5));
        let shown = |cx: &mut gpui::VisualTestContext| cx.update(|window, cx| input.read(cx).fmt_shown(window));
        cx.simulate_mouse_down(at, MouseButton::Right, gpui::Modifiers::none());
        assert_eq!(input.read_with(cx, |i, _| i.selected_range.clone()), 2..10);
        assert!(!shown(cx), "not behind the menu");
        input.update(cx, |i, _| i.menu = None);
        assert!(!shown(cx), "nor once it closes");
        cx.update(|window, cx| input.update(cx, |i, cx| i.select_all(&SelectAll, window, cx)));
        assert!(shown(cx), "a selection made on purpose still has it");
    }

    #[gpui::test]
    fn a_time_draws_in_every_style_as_one_piece(cx: &mut gpui::TestAppContext) {
        let (input, cx) = cx.add_window_view(|_, cx| TextInput::new("", cx).multiline(px(100.)).decorated());
        let styles = crate::texttime::STYLES.chars().map(|s| format!("<t:1798459200:{s}>"));
        for code in styles.chain(["<t:1798459200>".to_string()]) {
            let typed = format!("**at {code}** `{code}`");
            input.update(cx, |i, cx| i.set_text(&typed, cx));
            cx.run_until_parked();
            input.read_with(cx, |i, _| {
                let subs = i.subs();
                assert_eq!(subs.len(), 1, "{code}: the one outside code");
                assert_eq!(&i.content[subs[0].content.clone()], code);
                assert!(subs[0].label.as_ref().is_some_and(|l| !l.is_empty() && !l.contains("<t:")));
                let inside = subs[0].content.start + 2;
                assert_eq!(i.out_of_sub(inside, true), subs[0].content.end);
                assert_eq!(i.from_display(i.to_display(i.content.len())), i.content.len());
            });
        }
        // Only a countdown books a redraw, and it goes with the text.
        input.update(cx, |i, cx| i.set_text("<t:1798459200:D>", cx));
        cx.run_until_parked();
        assert!(input.read_with(cx, |i, _| i.time_tick.is_none()));
        input.update(cx, |i, cx| i.set_text("<t:1798459200:R>", cx));
        cx.run_until_parked();
        assert!(input.read_with(cx, |i, _| i.time_tick.is_some()));
        input.update(cx, |i, cx| i.set_text("", cx));
        cx.run_until_parked();
        assert!(input.read_with(cx, |i, _| i.time_tick.is_none()));
    }

    #[gpui::test]
    fn a_keyboards_delete_takes_a_time_whole(cx: &mut gpui::TestAppContext) {
        let (input, cx) = cx.add_window_view(|_, cx| TextInput::new("", cx).multiline(px(100.)).decorated());
        cx.update(|window, cx| {
            input.update(cx, |i, cx| {
                i.set_text("a <t:1798459200:D>", cx);
                let end = i.content.len();
                EntityInputHandler::replace_text_in_range(i, Some(end - 1..end), "", window, cx);
                assert_eq!(i.text(), "a ");
            })
        });
    }

    #[gpui::test]
    fn a_double_click_before_shorter_text_is_painted(cx: &mut gpui::TestAppContext) {
        let (input, cx) = cx.add_window_view(|_, cx| TextInput::new("", cx));
        cx.simulate_resize(gpui::size(px(400.), px(100.)));
        input.update(cx, |i, cx| i.set_text("a long line of text here", cx));
        cx.run_until_parked();
        let far = input.read_with(cx, |i, _| i.point_for_test(20));
        cx.update(|window, cx| {
            input.update(cx, |i, cx| {
                i.set_text("né", cx);
                let press = gpui::MouseDownEvent { button: gpui::MouseButton::Left, position: far, modifiers: Default::default(), click_count: 2, first_mouse: false };
                i.on_mouse_down(&press, window, cx);
                assert_eq!(i.selection_for_test(), "né");
            })
        });
    }
}

#[cfg(test)]
mod secret_tests {
    use super::*;
    use gpui::EntityInputHandler;

    fn masked(cx: &mut gpui::TestAppContext) -> (gpui::Entity<TextInput>, &mut gpui::VisualTestContext) {
        cx.add_window_view(|_, cx| TextInput::new("", cx).with_look(Look { masked: true, secret: true, ..Look::default() }))
    }

    #[gpui::test]
    fn a_password_field_still_edits_undoes_and_takes_a_paste(cx: &mut gpui::TestAppContext) {
        cx.update(bind_keys);
        let (input, cx) = masked(cx);
        cx.update(|window, cx| {
            input.update(cx, |i, cx| {
                i.write("correct horse", window, cx);
                i.replace_text_in_range(None, "!", window, cx);
                assert_eq!(i.text(), "correct horse!");
                i.undo(&Undo, window, cx);
                assert_eq!(i.text(), "correct horse");
                i.redo(&Redo, window, cx);
                assert_eq!(i.text(), "correct horse!");
                i.clear(window, cx);
                assert!(i.undo.is_empty() && i.redo.is_empty());
                i.paste_item(Some(ClipboardItem::new_string("battery\r\nstaple\n".into())), window, cx);
                assert_eq!(i.text(), "battery staple ");
            });
        });
    }

    /// Every place `secret` (given XORed with `MASK`, so the test holds no copy) sits in this
    /// process's writable memory.
    #[cfg(target_os = "linux")]
    fn copies(secret: &[u8]) -> usize {
        use std::os::unix::fs::FileExt as _;
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
        let mem = std::fs::File::open("/proc/self/mem").unwrap();
        let mut buf = vec![0u8; 1 << 20];
        let own = buf.as_ptr() as usize..buf.as_ptr() as usize + buf.len();
        let mut found = 0;
        for line in maps.lines() {
            let mut parts = line.split_whitespace();
            let (Some(range), Some(perms)) = (parts.next(), parts.next()) else { continue };
            if !perms.starts_with("rw") {
                continue;
            }
            let (start, end) = range.split_once('-').unwrap();
            let (mut at, end) = (usize::from_str_radix(start, 16).unwrap(), usize::from_str_radix(end, 16).unwrap());
            while at < end {
                let want = buf.len().min(end - at);
                let Ok(read) = mem.read_at(&mut buf[..want], at as u64) else { break };
                for (i, window) in buf[..read].windows(secret.len()).enumerate() {
                    if window.iter().zip(secret).all(|(a, b)| a ^ MASK == *b) && !own.contains(&(at + i)) {
                        found += 1;
                    }
                }
                buf[..read].fill(0);
                // Overlap, so a copy across two reads is still seen.
                at += if read > secret.len() { read - secret.len() + 1 } else { want };
            }
        }
        found
    }

    #[cfg(target_os = "linux")]
    const MASK: u8 = 0x5a;

    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn a_cleared_password_field_leaves_no_copy_in_memory(cx: &mut gpui::TestAppContext) {
        let (input, cx) = masked(cx);
        let mut secret = Zeroizing::new(String::with_capacity(32));
        for byte in rand::random::<[u8; 16]>() {
            secret.push(char::from(b'a' + (byte >> 4)));
            secret.push(char::from(b'a' + (byte & 15)));
        }
        let hidden: Vec<u8> = secret.bytes().map(|b| b ^ MASK).collect();
        cx.update(|window, cx| {
            input.update(cx, |i, cx| {
                i.replace_text_in_range(None, &secret[..20], window, cx);
                i.replace_text_in_range(None, &secret[20..], window, cx);
            });
        });
        drop(secret);
        cx.run_until_parked();
        assert!(copies(&hidden[..20]) > 0, "the field holds it while it is typed");
        cx.update(|window, cx| input.update(cx, |i, cx| i.clear(window, cx)));
        cx.run_until_parked();
        assert_eq!(copies(&hidden[..20]), 0);
    }
}

//! Selecting message text, across messages, as a page selects it. Each paragraph a message draws
//! says where it was laid out; a press, drag or multi-click picks a span over them, and a copy
//! writes the text between in reading order.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;

use gpui::{App, Bounds, IntoElement, Pixels, Point, TouchPhase, Window, px};

use crate::inline::{Atom, Laid};

/// A paragraph's place in reading order: its message's time, then the message, then where in
/// the message's blocks it sits (each step one more than its index, so a parent sorts first).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub at: u64,
    /// The message id's hash: built per paragraph per draw, so nothing is allocated.
    pub msg: u64,
    pub path: [u16; 4],
}

/// `Key::at` of a paragraph selected on its own, outside the message list (a bio).
const ALONE: u64 = u64::MAX;

impl Key {
    /// `surface` is where it shows: one paragraph each, whoever's it is.
    pub fn alone(surface: u16, id: &str) -> Self {
        Key { at: ALONE, msg: msg_hash(id), path: [surface, 0, 0, 0] }
    }

    pub fn is_alone(&self) -> bool {
        self.at == ALONE
    }
}

pub(crate) fn msg_hash(id: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    id.hash(&mut h);
    h.finish()
}

impl Key {
    /// From a block's element key, `<message id>-<i>[-<j>…]`; None for any other key.
    #[cfg(test)]
    fn of_block(at: u64, msg: &str, block_key: &str) -> Option<Self> {
        let mut path = [0u16; 4];
        let rest = block_key.strip_prefix(msg)?.strip_prefix('-')?;
        for (slot, part) in path.iter_mut().zip(rest.split('-')) {
            *slot = part.parse::<u16>().ok()?.saturating_add(1);
        }
        Some(Key { at, msg: msg_hash(msg), path })
    }
}

thread_local! {
    static SCOPE: RefCell<Option<(u64, u64, usize)>> = const { RefCell::new(None) };
}

/// While alive, paragraphs built for this message's body are selectable.
pub struct Scope;

impl Scope {
    pub fn enter(at: u64, msg: &str) -> Scope {
        SCOPE.with(|s| *s.borrow_mut() = Some((at, msg_hash(msg), msg.len())));
        Scope
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        SCOPE.with(|s| *s.borrow_mut() = None);
    }
}

/// The key a body paragraph built now is selected by.
pub fn key_for(block_key: &str) -> Option<Key> {
    SCOPE.with(|s| {
        let s = s.borrow();
        let &(at, msg, len) = s.as_ref()?;
        let rest = block_key.get(len..)?.strip_prefix('-')?;
        if msg_hash(&block_key[..len]) != msg {
            return None;
        }
        let mut path = [0u16; 4];
        for (slot, part) in path.iter_mut().zip(rest.split('-')) {
            *slot = part.parse::<u16>().ok()?.saturating_add(1);
        }
        Some(Key { at, msg, path })
    })
}

struct Placed {
    atoms: Rc<[Atom]>,
    laid: Rc<RefCell<Laid>>,
    bounds: Bounds<Pixels>,
    /// The draw this paragraph was last laid out in.
    pass: u64,
}

#[derive(Default)]
struct State {
    placed: BTreeMap<Key, Placed>,
    /// Bumped each time the timeline draws: paragraphs laid out since are the ones on screen.
    pass: u64,
    anchor: Option<(Key, usize)>,
    head: Option<(Key, usize)>,
    dragging: bool,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// The timeline is drawing again: what it lays out now is what's on screen. Paragraphs that
/// left the screen are let go, unless the selection still spans them.
pub fn next_pass() {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let span = ordered(&s).map(|(lo, hi)| (lo.0, hi.0));
        let pass = s.pass;
        s.placed.retain(|k, p| p.pass == pass || k.is_alone() || span.as_ref().is_some_and(|(lo, hi)| k >= lo && k <= hi));
        s.pass += 1;
    });
}

/// A paragraph was laid out at `bounds`.
pub fn place(key: &Key, atoms: &Rc<[Atom]>, laid: &Rc<RefCell<Laid>>, bounds: Bounds<Pixels>) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let pass = s.pass;
        let selected = key.is_alone() && s.anchor.as_ref().is_some_and(|a| a.0 == *key);
        let mut reworded = false;
        match s.placed.get_mut(key) {
            Some(p) => {
                if !Rc::ptr_eq(&p.atoms, atoms) {
                    // Offsets into the old text mean nothing in a translation of it.
                    reworded = selected && crate::inline::plain(&p.atoms) != crate::inline::plain(atoms);
                    p.atoms = atoms.clone();
                }
                if !Rc::ptr_eq(&p.laid, laid) {
                    p.laid = laid.clone();
                }
                p.bounds = bounds;
                p.pass = pass;
            }
            None => {
                if key.is_alone() {
                    s.placed.retain(|k, _| !k.is_alone() || k.path != key.path);
                }
                s.placed.insert(key.clone(), Placed { atoms: atoms.clone(), laid: laid.clone(), bounds, pass });
            }
        }
        if reworded {
            drop_selection(&mut s);
        }
    });
}

fn drop_selection(s: &mut State) {
    s.anchor = None;
    s.head = None;
    s.dragging = false;
}

/// Forget every paragraph and the selection: another chat opened.
pub fn reset() {
    STATE.with(|s| *s.borrow_mut() = State::default());
}

pub fn selected() -> bool {
    STATE.with(|s| ordered(&s.borrow()).is_some())
}

pub fn dragging() -> bool {
    STATE.with(|s| s.borrow().dragging)
}

/// A selection is being dragged over the messages, which scroll to follow it.
pub fn dragging_messages() -> bool {
    STATE.with(|s| {
        let s = s.borrow();
        s.dragging && s.anchor.as_ref().is_some_and(|a| !a.0.is_alone())
    })
}

/// The span selected in this paragraph, if any of it is.
pub fn range_in(key: &Key, len: impl FnOnce() -> usize) -> Option<Range<usize>> {
    STATE.with(|s| {
        let s = s.borrow();
        let (lo, hi) = ordered(&s)?;
        if *key < lo.0 || *key > hi.0 {
            return None;
        }
        let start = if *key == lo.0 { lo.1 } else { 0 };
        let end = if *key == hi.0 { hi.1 } else { len() };
        (start < end).then_some(start..end)
    })
}

fn ordered(s: &State) -> Option<((Key, usize), (Key, usize))> {
    let (a, h) = (s.anchor.clone()?, s.head.clone()?);
    if a == h {
        return None;
    }
    Some(if (&a.0, a.1) <= (&h.0, h.1) { (a, h) } else { (h, a) })
}

/// The on-screen paragraph under `pos`, or failing that the nearest one.
fn under(s: &State, pos: Point<Pixels>, nearest: bool) -> Option<Key> {
    let on_screen = s.placed.iter().filter(|(k, p)| p.pass == s.pass && !k.is_alone());
    if let Some((k, _)) = on_screen.clone().find(|(_, p)| p.bounds.contains(&pos)) {
        return Some(k.clone());
    }
    if !nearest {
        return None;
    }
    let dist = |b: &Bounds<Pixels>| {
        let dy = (f32::from(b.top()) - f32::from(pos.y)).max(f32::from(pos.y) - f32::from(b.bottom())).max(0.);
        let dx = (f32::from(b.left()) - f32::from(pos.x)).max(f32::from(pos.x) - f32::from(b.right())).max(0.);
        dy * 1000. + dx
    };
    on_screen.min_by(|a, b| dist(&a.1.bounds).total_cmp(&dist(&b.1.bounds))).map(|(k, _)| k.clone())
}

fn offset_at(p: &Placed, pos: Point<Pixels>, window: &Window) -> usize {
    crate::inline::hit(&p.atoms, &p.laid.borrow(), pos - p.bounds.origin, window)
}

/// A press at `pos`, the `clicks`th of a run. Some(changed) when the timeline should redraw:
/// a press starts a selection at the nearest text (a word on a double, the line on a
/// triple), dropping any before it.
pub fn press(pos: Point<Pixels>, clicks: usize, window: &Window) -> Option<bool> {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let Some(key) = under(&s, pos, true) else {
            let had = ordered(&s).is_some();
            drop_selection(&mut s);
            return had.then_some(true);
        };
        Some(begin(&mut s, key, pos, clicks, window))
    })
}

/// A press on a paragraph that is selected on its own. True when it should redraw.
pub fn press_alone(key: &Key, pos: Point<Pixels>, clicks: usize, window: &Window) -> bool {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.placed.contains_key(key) && begin(&mut s, key.clone(), pos, clicks, window)
    })
}

/// A press outside `key`'s paragraph drops the selection it holds. True when it did.
pub fn dismiss(key: &Key) -> bool {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let had = ordered(&s).is_some_and(|(lo, _)| lo.0 == *key);
        if had {
            drop_selection(&mut s);
        }
        had
    })
}

fn begin(s: &mut State, key: Key, pos: Point<Pixels>, clicks: usize, window: &Window) -> bool {
    let p = &s.placed[&key];
    let at = offset_at(p, pos, window);
    let (start, end) = match clicks {
        0 | 1 => (at, at),
        2 => {
            let text = crate::inline::plain(&p.atoms);
            let r = word_around(&text, at);
            (r.start, r.end)
        }
        _ => {
            let r = line_around(&crate::inline::plain(&p.atoms), at);
            (r.start, r.end)
        }
    };
    let had = ordered(s).is_some();
    s.anchor = Some((key.clone(), start));
    s.head = Some((key, end));
    s.dragging = clicks <= 1;
    had || start != end
}

/// The pointer moved with the button held: the selection's free end follows it. True when it
/// changed.
pub fn drag(pos: Point<Pixels>, window: &Window) -> bool {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if !s.dragging {
            return false;
        }
        let alone = s.anchor.as_ref().filter(|a| a.0.is_alone()).map(|a| a.0.clone());
        let Some(key) = alone.filter(|k| s.placed.contains_key(k)).or_else(|| under(&s, pos, true)) else { return false };
        let at = offset_at(&s.placed[&key], pos, window);
        let head = Some((key, at));
        if s.head == head || (crate::touchsel::touch() && head == s.anchor) {
            return false;
        }
        s.head = head;
        true
    })
}

/// For devctl: the paragraphs on screen and the selection's ends.
#[cfg(feature = "devctl")]
pub fn debug() -> serde_json::Value {
    STATE.with(|s| {
        let s = s.borrow();
        let on: Vec<_> = s
            .placed
            .iter()
            .filter(|(_, p)| p.pass == s.pass)
            .map(|(k, p)| serde_json::json!({ "msg": k.msg, "path": k.path, "bounds": format!("{:?}", p.bounds) }))
            .collect();
        serde_json::json!({ "pass": s.pass, "placed": s.placed.len(), "on_screen": on, "anchor": format!("{:?}", s.anchor), "head": format!("{:?}", s.head), "text": text() })
    })
}

/// The handles and the bar over message text selected by finger, laid over the list: `redraw`
/// after a change, `scroll` the list when a handle is held past its top or bottom.
pub fn fingers<R: Fn(&mut App) + 'static, S: Fn(Pixels) + 'static>(redraw: R, scroll: S) -> impl IntoElement + use<R, S> {
    use crate::touchsel::{Act, Drag, Grip};
    let redraw = Rc::new(redraw);
    let copy: Act = {
        let redraw = redraw.clone();
        Rc::new(move |_, cx| {
            if let Some(text) = text() {
                cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
            }
            clear();
            redraw(cx);
        })
    };
    let all: Act = {
        let redraw = redraw.clone();
        Rc::new(move |_, cx| {
            select_message();
            redraw(cx);
        })
    };
    let within = Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default()));
    let drag: Drag = {
        let within = within.clone();
        Rc::new(move |grip, phase, at, window, cx| match phase {
            TouchPhase::Started => grab(grip == Grip::Start),
            TouchPhase::Moved => {
                let (bounds, edge) = (within.get(), px(24.));
                if at.y < bounds.top() + edge {
                    scroll(at.y - bounds.top() - edge);
                } else if at.y > bounds.bottom() - edge {
                    scroll(at.y - bounds.bottom() + edge);
                }
                if self::drag(at, window) {
                    redraw(cx);
                }
            }
            _ => {
                release();
                redraw(cx);
            }
        })
    };
    crate::touchsel::overlay(
        "message-sel",
        move |bounds, window, _| {
            within.set(bounds);
            let (start, end, line, area) = edges(window)?;
            Some(crate::touchsel::Ends { start, end, line, area, within: bounds, space: bounds })
        },
        crate::touchsel::Actions { plain: vec![(crate::t::composer_copy(), copy), (crate::t::composer_select_all(), all)], style: None },
        true,
        Some(drag),
    )
}

/// Where a selection's start and end handles hang, a line's height, and the box around it all.
type Edges = (Option<Point<Pixels>>, Option<Point<Pixels>>, Pixels, Bounds<Pixels>);

/// The selection's edges over the message list, for a finger's handles: None without one, or for
/// a paragraph selected on its own.
pub fn edges(window: &Window) -> Option<Edges> {
    edges_where(window, |k| !k.is_alone())
}

fn edges_where(window: &Window, wanted: impl Fn(&Key) -> bool) -> Option<Edges> {
    STATE.with(|s| {
        let s = s.borrow();
        let (lo, hi) = ordered(&s)?;
        if !wanted(&lo.0) {
            return None;
        }
        let (mut start, mut end, mut area) = (None, None, None::<Bounds<Pixels>>);
        let mut line = Pixels::ZERO;
        for (key, p) in s.placed.range(lo.0.clone()..=hi.0.clone()).filter(|(_, p)| p.pass == s.pass) {
            let from = if *key == lo.0 { lo.1 } else { 0 };
            let to = if *key == hi.0 { hi.1 } else { crate::inline::plain(&p.atoms).len() };
            let rects = crate::inline::rects(&p.atoms, &p.laid.borrow(), from..to, window);
            for r in &rects {
                let r = Bounds::new(p.bounds.origin + r.origin, r.size);
                area = Some(area.map_or(r, |a| a.union(&r)));
            }
            if *key == lo.0
                && let Some(r) = rects.first()
            {
                start = Some(p.bounds.origin + gpui::point(r.left(), r.bottom()));
                line = r.size.height;
            }
            if *key == hi.0
                && let Some(r) = rects.last()
            {
                end = Some(p.bounds.origin + gpui::point(r.right(), r.bottom()));
                line = r.size.height;
            }
        }
        Some((start, end, line, area?))
    })
}

/// Whether the selection is in this paragraph, selected on its own.
pub fn holds(key: &Key) -> bool {
    STATE.with(|s| ordered(&s.borrow()).is_some_and(|(lo, _)| lo.0 == *key))
}

/// Selects the whole of a paragraph selected on its own. False when it was never laid out.
pub fn select_alone(key: &Key) -> bool {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let Some(len) = s.placed.get(key).map(|p| crate::inline::plain_body(&p.atoms).len()) else { return false };
        s.anchor = Some((key.clone(), 0));
        s.head = Some((key.clone(), len));
        s.dragging = false;
        true
    })
}

/// The bar [`alone_fingers`] draws.
pub const ALONE_BAR: &str = "alone-sel";

/// The handles and the bar over a paragraph selected on its own, drawn above everything in a box
/// the window's size: `shown` is where its text shows, `view` draws the paragraph.
pub fn alone_fingers(key: Key, shown: Bounds<Pixels>, view: gpui::EntityId) -> impl IntoElement {
    use crate::touchsel::{Act, Drag, Grip};
    let copy: Act = Rc::new(move |_, cx| {
        if let Some(text) = text() {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        }
        clear();
        cx.notify(view);
    });
    let all: Act = {
        let key = key.clone();
        Rc::new(move |_, cx| {
            select_alone(&key);
            cx.notify(view);
        })
    };
    let drag: Drag = Rc::new(move |grip, phase, at, window, cx| match phase {
        TouchPhase::Started => grab(grip == Grip::Start),
        TouchPhase::Moved => {
            if self::drag(at, window) {
                cx.notify(view);
            }
        }
        _ => {
            release();
            cx.notify(view);
        }
    });
    crate::touchsel::overlay(
        ALONE_BAR,
        move |bounds, window, _| {
            let (start, end, line, area) = edges_where(window, |k| *k == key)?;
            let safe = window.insets().effective();
            let space = Bounds::from_corners(
                gpui::point(bounds.left() + safe.left, bounds.top() + safe.top),
                gpui::point(bounds.right() - safe.right, bounds.bottom() - safe.bottom),
            );
            Some(crate::touchsel::Ends { start, end, line, area, within: shown, space })
        },
        crate::touchsel::Actions { plain: vec![(crate::t::composer_copy(), copy), (crate::t::composer_select_all(), all)], style: None },
        true,
        Some(drag),
    )
}

/// A finger takes the handle at one end: that end follows it from here, the other holds.
pub fn grab(start: bool) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let Some((lo, hi)) = ordered(&s) else { return };
        let (anchor, head) = if start { (hi, lo) } else { (lo, hi) };
        s.anchor = Some(anchor);
        s.head = Some(head);
        s.dragging = true;
    });
}

/// Selects the whole of the message the selection began in.
pub fn select_message() {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let Some((lo, _)) = ordered(&s) else { return };
        let mut own = s.placed.iter().filter(|(k, _)| k.msg == lo.0.msg && !k.is_alone());
        let Some(first) = own.next() else { return };
        let last = own.next_back().unwrap_or(first);
        let (anchor, head) = ((first.0.clone(), 0), (last.0.clone(), crate::inline::plain(&last.1.atoms).len()));
        s.anchor = Some(anchor);
        s.head = Some(head);
    });
}

pub fn clear() {
    STATE.with(|s| drop_selection(&mut s.borrow_mut()));
}

pub fn release() {
    STATE.with(|s| s.borrow_mut().dragging = false);
}

/// The selected text in reading order: paragraphs of one message a line apart, messages a blank
/// line apart. Messages never drawn while the selection spanned them are left out.
pub fn text() -> Option<String> {
    STATE.with(|s| {
        let s = s.borrow();
        let (lo, hi) = ordered(&s)?;
        let mut out = String::new();
        let mut last: Option<u64> = None;
        for (key, p) in s.placed.range(lo.0.clone()..=hi.0.clone()) {
            let text = if key.is_alone() { crate::inline::plain_body(&p.atoms) } else { crate::inline::plain(&p.atoms) };
            let start = if *key == lo.0 { lo.1.min(text.len()) } else { 0 };
            let end = if *key == hi.0 { hi.1.min(text.len()) } else { text.len() };
            let (Some(start), Some(end)) = (floor_char(&text, start), floor_char(&text, end)) else { continue };
            // The layout's break hints in long URLs are invisible and don't belong in a copy.
            let piece: String = text[start..end.max(start)].chars().filter(|c| !matches!(c, '\u{2060}' | '\u{200B}' | '\u{00AD}')).collect();
            // An empty end contributes nothing; an empty line inside (a blank code line) keeps
            // its place.
            if piece.is_empty() && (*key == lo.0 || *key == hi.0) {
                continue;
            }
            if let Some(prev) = last {
                out.push_str(if prev == key.msg { "\n" } else { "\n\n" });
            }
            out.push_str(&piece);
            last = Some(key.msg);
        }
        (!out.is_empty()).then_some(out)
    })
}

fn floor_char(text: &str, mut at: usize) -> Option<usize> {
    while at > 0 && !text.is_char_boundary(at) {
        at -= 1;
    }
    Some(at)
}

/// The line `offset` is on, between line breaks: a wrapped line is one line.
fn line_around(text: &str, offset: usize) -> Range<usize> {
    let offset = floor_char(text, offset.min(text.len())).unwrap_or(0);
    let start = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    let end = text[offset..].find('\n').map_or(text.len(), |i| offset + i);
    start..end
}

/// What a double-click or a word jump keeps together: letters, spaces, punctuation. Japanese and
/// Chinese write without spaces, so kanji, hiragana and katakana each make their own runs:
/// 東京|で|カフェ|を rather than the whole sentence.
pub fn word_class(c: char) -> u8 {
    match c {
        '_' => 0,
        '\u{3005}' | '\u{3006}' | '\u{3007}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '\u{20000}'..='\u{3134f}' => 3,
        '\u{3041}'..='\u{309f}' => 4,
        '\u{30a0}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9f}' => 5,
        c if c.is_alphanumeric() => 0,
        c if c.is_whitespace() => 1,
        _ => 2,
    }
}

/// The run under `offset`: word characters, punctuation or spaces, as a double-click picks.
fn word_around(text: &str, offset: usize) -> Range<usize> {
    let offset = floor_char(text, offset.min(text.len())).unwrap_or(0);
    let class = word_class;
    let here = text[offset..]
        .chars()
        .next()
        .filter(|&c| c != '\n')
        .or_else(|| text[..offset].chars().next_back())
        .map(class);
    let Some(want) = here else { return offset..offset };
    let start = text[..offset]
        .char_indices()
        .rev()
        .take_while(|&(_, c)| c != '\n' && class(c) == want)
        .last()
        .map_or(offset, |(i, _)| i);
    let end = text[offset..]
        .char_indices()
        .find(|&(_, c)| c == '\n' || class(c) != want)
        .map_or(text.len(), |(i, _)| offset + i);
    start..end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_sort_in_reading_order() {
        let k = |at, m, b| Key::of_block(at, m, b).unwrap();
        let (a, b, b0, c) = (k(5, "m1", "m1-0"), k(5, "m1", "m1-1"), k(5, "m1", "m1-1-0"), k(6, "m0", "m0-0"));
        assert!(a < b && b < b0 && b0 < c);
        assert!(k(5, "m1", "m1-2") < k(5, "m1", "m1-10"));
        assert!(Key::of_block(5, "m1", "embed-m1-0").is_none());
        assert!(Key::of_block(5, "m1", "m1-copy").is_none());
        let _s = Scope::enter(5, "m1");
        assert_eq!(key_for("m1-1-0"), Some(b0));
        assert_eq!(key_for("m2-1"), None);
    }

    #[test]
    fn an_attachments_text_reads_after_its_messages_text() {
        let body = Key::of_block(5, "m1", "m1-9-3").unwrap();
        let transcript = Key { at: 5, msg: msg_hash("m1"), path: [u16::MAX, 1, 0, 0] };
        let second = Key { at: 5, msg: msg_hash("m1"), path: [u16::MAX, 2, 0, 0] };
        assert!(body < transcript && transcript < second);
        assert!(second < Key::of_block(6, "m0", "m0-0").unwrap());
    }

    #[test]
    fn a_double_click_picks_the_word() {
        let t = "hello brave world";
        assert_eq!(&t[word_around(t, 8)], "brave");
        assert_eq!(&t[word_around(t, 5)], " ");
        assert_eq!(&t[word_around(t, t.len())], "world");
    }

    #[test]
    fn a_triple_click_picks_the_line() {
        let t = "first line\nsecond one\n\nlast";
        assert_eq!(&t[line_around(t, 3)], "first line");
        assert_eq!(&t[line_around(t, 10)], "first line");
        assert_eq!(&t[line_around(t, 11)], "second one");
        assert_eq!(&t[line_around(t, 22)], "");
        assert_eq!(&t[line_around(t, t.len())], "last");
    }

    #[test]
    fn japanese_words_split_by_script() {
        let t = "今日は東京でカフェを見つけました。";
        let at = |s: &str| t.find(s).unwrap();
        assert_eq!(&t[word_around(t, at("東京"))], "東京");
        assert_eq!(&t[word_around(t, at("で"))], "で");
        assert_eq!(&t[word_around(t, at("フェ"))], "カフェ");
        assert_eq!(&t[word_around(t, at("つけ"))], "つけました");
        assert_eq!(&t[word_around(t, at("。"))], "。");
        assert_eq!(&t[word_around(t, 0)], "今日");
    }
}

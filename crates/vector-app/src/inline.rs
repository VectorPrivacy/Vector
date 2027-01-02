//! Inline formatting as CSS lays it out: runs at mixed sizes and weights, emoji images and
//! boxed spans (inline code, spoilers, mention pills) filled into lines that break after
//! spaces (UAX #14), anywhere inside a word too wide for a line (`overflow-wrap: anywhere`),
//! with baselines aligned and each line as tall as its tallest box.
//!
//! GPUI's own text shapes one size per layout and has no inline boxes, which a chat message
//! needs on every line: `(edited)` at 10px after 15px text, a bordered code chip, a twemoji.

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use gpui::{AnyElement, Point, App, Bounds, Corners, CursorStyle, Edges, Element, ElementId, Font, FontStyle, FontWeight, GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, IntoElement, LayoutId, MouseButton, MouseDownEvent, MouseUpEvent, Pixels, ShapedLine, SharedString, Size, StrikethroughStyle, Style, Styled, TextAlign, TextRun, Window, fill, outline, point, px, size, div, InteractiveElement, StatefulInteractiveElement, ParentElement, prelude::FluentBuilder};
use crate::pic::img;
use unicode_segmentation::UnicodeSegmentation;

use crate::theme::*;

/// How a run of text looks.
#[derive(Clone, PartialEq)]
pub struct Look {
    pub family: SharedString,
    pub size: f32,
    pub line_height: f32,
    pub weight: FontWeight,
    pub italic: bool,
    pub color: Hsla,
    pub strike: bool,
    pub underline: bool,
    /// A highlight behind the glyphs.
    pub bg: Option<Hsla>,
    /// Raised off the line's baseline (`<sup>`), or lowered when negative (`<sub>`).
    pub rise: f32,
}

impl Look {
    /// `new` at the chat's text size.
    pub fn chat(family: &'static str, size: f32, line_height: f32, color: Hsla) -> Self {
        Self::new(family, crate::scale::chat_f(size), crate::scale::chat_f(line_height), color)
    }

    pub fn new(family: &'static str, size: f32, line_height: f32, color: Hsla) -> Self {
        Self {
            family: family.into(),
            size,
            line_height,
            weight: FontWeight::NORMAL,
            italic: false,
            color,
            strike: false,
            underline: false,
            bg: None,
            rise: 0.,
        }
    }

    fn font(&self) -> Font {
        Font {
            family: self.family.clone(),
            features: Default::default(),
            fallbacks: crate::lang::fallbacks(),
            weight: self.weight,
            style: if self.italic {
                FontStyle::Italic
            } else {
                FontStyle::Normal
            },
        }
    }

    fn run(&self, len: usize, color: Hsla) -> TextRun {
        TextRun {
            len,
            font: self.font(),
            color,
            background_color: None,
            underline: self.underline.then(|| gpui::UnderlineStyle {
                thickness: px(1.),
                color: Some(color),
                wavy: false,
            }),
            strikethrough: self.strike.then(|| StrikethroughStyle {
                thickness: px(1.),
                color: Some(color),
            }),
        }
    }
}

const RING: f32 = 16.;
const RING_GAP: f32 = 6.;
/// `vertical-align: middle` for a 16px box beside 15px text.
const RING_DROP: f32 = 4.5;

/// `Kind::Action` for an emoji that couldn't load; the reason follows.
pub const EMOJI_MISSING: &str = "emoji-missing:";

/// What a run is, beyond its look: what clicking it does and the box drawn behind it.
#[derive(Clone, PartialEq)]
pub enum Kind {
    Plain,
    Link(SharedString),
    /// A link whose text isn't its destination: the destination shows on hover.
    LinkTip(SharedString, SharedString),
    /// `code`: a bordered chip, copied on click.
    Code,
    /// `||spoiler||`, hidden until clicked; the id is its index in the message.
    Spoiler {
        id: u32,
        revealed: bool,
        /// What the words are under the cover, if more than prose.
        under: Option<Box<Kind>>,
    },
    /// A profile pill.
    Mention(SharedString),
    /// `@everyone`, or a Role in its colour: a chip that goes nowhere.
    Tag(Option<u32>),
    /// `.vt-time`: a time in the reader's zone, never broken across lines; its hover hint.
    Time(SharedString),
    /// Quiet text that does something when clicked, brightening under the pointer.
    Action(SharedString),
    /// A transcript's section: a click plays from its start.
    Seek(u32),
}

/// What hovering an atom says.
#[derive(Clone, PartialEq, Debug)]
pub enum Tip {
    Text(SharedString),
    /// `.dmsg-selfdestruct`: the countdown to a NIP-40 expiry, read when shown.
    Dissolve(i64),
}

impl Tip {
    fn text(&self) -> String {
        match self {
            Tip::Text(t) => t.to_string(),
            Tip::Dissolve(at) => {
                let left = at - vector_core::clock::now_secs() as i64;
                if left > 0 {
                    crate::t::msg_dissolves_in(crate::timeline::countdown(left as u64)).to_string()
                } else {
                    crate::t::msg_dissolving().into()
                }
            }
        }
    }
}

impl Kind {
    /// What the words are, cover or not.
    fn under(&self) -> &Kind {
        match self {
            Kind::Spoiler { under: Some(k), .. } => k,
            _ => self,
        }
    }

    /// What the words act as: a closed cover is only a cover.
    fn open(&self) -> &Kind {
        match self {
            Kind::Spoiler { revealed: true, .. } => self.under(),
            _ => self,
        }
    }

    /// Horizontal padding plus border, each side.
    fn pad(&self) -> f32 {
        match self {
            Kind::Code => 7.,
            Kind::Spoiler { .. } => 4.,
            Kind::Mention(_) | Kind::Tag(_) | Kind::Time(_) => 4.,
            _ => 0.,
        }
    }

    fn target(&self, text: &str) -> Option<Target> {
        match self.open() {
            Kind::Plain | Kind::Time(_) | Kind::Tag(_) => None,
            Kind::Link(url) | Kind::LinkTip(url, _) => Some(Target::Link(url.clone())),
            Kind::Code => Some(Target::Code(text.to_string().into())),
            Kind::Spoiler {
                id,
                revealed: false,
                ..
            } => Some(Target::Spoiler(*id)),
            Kind::Spoiler { .. } => None,
            Kind::Mention(npub) => Some(Target::Mention(npub.clone())),
            Kind::Action(a) => Some(Target::Action(a.clone())),
            Kind::Seek(i) => Some(Target::Seek(*i)),
        }
    }
}

#[derive(Clone)]
pub enum Atom {
    Text {
        text: SharedString,
        look: Look,
        kind: Kind,
    },
    /// A square image (a twemoji or custom emoji), `vertical-align` below the baseline by `drop`.
    Image {
        src: gpui::ImageSource,
        size: f32,
        drop: f32,
        /// Shown at 40%, whole on hover, with this hint.
        tip: Option<Tip>,
        /// What a copy of the selection writes in its place: the emoji or its `:shortcode:`.
        alt: SharedString,
        /// An emoji in a message: named on hover, and a press opens its card.
        emoji: bool,
        /// Under a spoiler: its id and whether it is open.
        veil: Option<(u32, bool)>,
    },
    /// Fixed space that never breaks from what follows (an inline box's margin).
    Gap(f32),
    /// A linked picture's fetch (`.inline-image-loading`): 6px off the text, a 16px ring.
    Ring(Option<f32>),
    /// A forced line break.
    Break,
    /// `.mention.go-link`: a Vector link as the place it names, one unbreakable box.
    Pill(Rc<Pill>),
    /// A run of a LaTeX formula.
    Maths(Rc<crate::maths::Run>),
}

pub struct Pill {
    pub parts: Vec<Part>,
    pub look: Look,
    pub tip: Option<SharedString>,
    pub target: Target,
}

pub enum Part {
    Icon(&'static str),
    Avatar(gpui::ImageSource),
    Text { text: SharedString, alpha: f32, strike: bool },
}

const PILL_PAD: f32 = 4.;
const PILL_GAP: f32 = 3.;

impl Pill {
    fn width(&self, window: &Window) -> f32 {
        let em = self.look.size;
        let parts: f32 = self
            .parts
            .iter()
            .map(|p| match p {
                Part::Icon(_) => 0.95 * em,
                Part::Avatar(_) => 1.15 * em + 1.,
                Part::Text { text, .. } => f32::from(shape(text, &self.look, self.look.color, window).width),
            })
            .sum();
        parts + PILL_GAP * self.parts.len().saturating_sub(1) as f32 + 2. * PILL_PAD
    }

    fn element(&self, id: ElementId, h: f32, live: bool) -> AnyElement {
        let em = self.look.size;
        let tip = self.tip.clone();
        div()
            .id(id)
            .h(px(h))
            .px(px(PILL_PAD))
            .flex()
            .items_center()
            .gap(px(PILL_GAP))
            .rounded(px(4.))
            .bg(white_a(0.08))
            .when(live, |d| d.hover(|s| s.bg(white_a(0.12))))
            .when_some(tip, |d, tip| d.tooltip(move |w, cx| crate::kit::tooltip(tip.clone())(w, cx)))
            .font_family(self.look.family.clone())
            .text_size(px(em))
            .line_height(px(self.look.line_height))
            .font_weight(self.look.weight)
            .text_color(self.look.color)
            .whitespace_nowrap()
            .children(self.parts.iter().map(|p| match p {
                Part::Icon(path) => gpui::svg()
                    .path(*path)
                    .size(px(0.95 * em))
                    .flex_shrink_0()
                    .text_color(self.look.color)
                    .into_any_element(),
                Part::Avatar(src) => gpui::StyledImage::object_fit(img(src.clone()), gpui::ObjectFit::Cover)
                    .size(px(1.15 * em))
                    .mr(px(1.))
                    .flex_shrink_0()
                    .rounded_full()
                    .into_any_element(),
                Part::Text { text, alpha, strike } => div()
                    .opacity(*alpha)
                    .when(*strike, |d| d.line_through())
                    .child(text.clone())
                    .into_any_element(),
            }))
            .into_any_element()
    }
}

/// What a click landed on.
#[derive(Clone, Debug)]
pub enum Target {
    Link(SharedString),
    Code(SharedString),
    Spoiler(u32),
    Mention(SharedString),
    Action(SharedString),
    Seek(u32),
    /// An emoji in a message: its `:shortcode:` or the character.
    Emoji(SharedString),
}

pub type OnClick = Rc<dyn Fn(Target, &mut Window, &mut App)>;

thread_local! {
    static INERT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// While alive, paragraphs built show mention and emoji tooltips but take no click on them.
pub struct InertPeople(bool);

impl InertPeople {
    pub fn enter(on: bool) -> InertPeople {
        InertPeople(INERT.replace(on))
    }
}

impl Drop for InertPeople {
    fn drop(&mut self) {
        INERT.set(self.0);
    }
}

/// A paragraph of atoms; `base` is the block's own font, whose strut every line keeps.
pub struct Inline {
    id: Option<ElementId>,
    atoms: Rc<[Atom]>,
    base: Look,
    on_click: Option<OnClick>,
    /// At most this many lines, the last cut with `…`; 0 wraps freely.
    clamp: usize,
    /// Told whether the one line was cut, as laid out.
    clipped: Option<Rc<std::cell::Cell<bool>>>,
    /// A message's paragraph, which a drag can select.
    select: Option<crate::select::Key>,
    /// Never wraps, however narrow its box (`white-space: pre`).
    nowrap: bool,
    /// Paragraphs start left to right even in a right-to-left UI.
    ltr: bool,
    /// Each paragraph sits at its own start edge rather than the UI's (`dir=auto`).
    dir_auto: bool,
    /// Each line centred in the box (`text-align: center`).
    centre: bool,
    /// Its pictures hold their first frame until their row is hovered (`data-motion="hover"`).
    held: bool,
    /// Plain text takes this colour while the pointer is over the named group.
    hover: Option<(SharedString, Hsla)>,
    /// Mentions and emoji keep their tooltips but take no click.
    inert_people: bool,
    /// Told where this atom's lines sit as painted.
    mark: Option<(usize, Rc<std::cell::Cell<Option<Mark>>>)>,
    /// A letter somewhere in it needs the fuller Arabic face, so every piece takes it.
    arabic: bool,
    /// A highlight gliding to this atom, painted under the text in this colour.
    glide: Option<(Option<usize>, Rc<RefCell<crate::spring::Glide>>, Hsla)>,
    /// Draws afresh this long after it paints (zero: next frame), even where its row replays.
    again: Option<std::time::Duration>,
}

/// Where an atom's lines and the whole paragraph were painted, in window pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub top: f32,
    pub bottom: f32,
    pub box_top: f32,
    pub box_bottom: f32,
}

pub fn inline(atoms: impl Into<Rc<[Atom]>>, base: Look) -> Inline {
    let atoms = atoms.into();
    Inline {
        arabic: needs_arabic_face(&atoms),
        id: None,
        atoms,
        base,
        on_click: None,
        clamp: 0,
        clipped: None,
        select: None,
        nowrap: false,
        ltr: false,
        dir_auto: false,
        centre: false,
        held: false,
        hover: None,
        inert_people: INERT.get(),
        mark: None,
        glide: None,
        again: None,
    }
}

impl Inline {
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn on_click(mut self, f: OnClick) -> Self {
        self.on_click = Some(f);
        self
    }

    /// One line, cut with `…` (`white-space: nowrap; text-overflow: ellipsis`).
    pub fn single_line(mut self) -> Self {
        self.clamp = 1;
        self
    }

    /// Wraps to at most `lines`, the last cut with `…` (`-webkit-line-clamp`).
    pub fn clamp(mut self, lines: usize) -> Self {
        self.clamp = lines;
        self
    }

    /// A one-line cut repaints the next frame when it changes.
    pub fn report_clip(mut self, cell: Rc<std::cell::Cell<bool>>) -> Self {
        self.clipped = Some(cell);
        self
    }

    /// One line however wide: a code line, clipped by its box rather than wrapped.
    pub fn nowrap(mut self) -> Self {
        self.nowrap = true;
        self
    }

    /// Code: its lines run left to right whatever the UI's direction.
    pub fn ltr(mut self) -> Self {
        self.ltr = true;
        self
    }

    /// Message text: a paragraph that reads left to right stays left in a right-to-left UI,
    /// where a label sits against the UI's start edge whatever its script.
    pub fn centre(mut self) -> Self {
        self.centre = true;
        self
    }

    pub fn dir_auto(mut self) -> Self {
        self.dir_auto = true;
        self
    }

    /// Animated pictures in it move only while the nearest motion host is hovered: names,
    /// statuses and previews in a list row, as `motion.js` holds them.
    pub fn held(mut self) -> Self {
        self.held = true;
        self
    }

    pub fn hover_color(mut self, group: SharedString, color: Hsla) -> Self {
        self.hover = Some((group, color));
        self
    }

    fn takes(&self, target: &Target) -> bool {
        !(self.inert_people && matches!(target, Target::Mention(_) | Target::Emoji(_)))
    }

    /// Selectable, as this paragraph of a message.
    pub fn selectable(mut self, key: crate::select::Key) -> Self {
        self.select = Some(key);
        self
    }

    /// Selectable by itself, outside the message list: it takes its own presses and drags.
    pub fn selectable_alone(self, surface: u16, id: &str) -> Self {
        self.selectable(crate::select::Key::alone(surface, id))
    }

    /// `cell` learns where atom `atom` is each time this paints.
    pub fn report_mark(mut self, atom: usize, cell: Rc<std::cell::Cell<Option<Mark>>>) -> Self {
        self.mark = Some((atom, cell));
        self
    }

    /// `glide` slides behind atom `atom` (fading out on `None`), a pill of `color`.
    pub fn glide(mut self, atom: Option<usize>, glide: Rc<RefCell<crate::spring::Glide>>, color: Hsla) -> Self {
        self.glide = Some((atom, glide, color));
        self
    }

    pub fn again_in(mut self, due: Option<std::time::Duration>) -> Self {
        self.again = due;
        self
    }

}

/// A piece of one atom placed on a line.
struct Placed {
    atom: usize,
    /// Byte range of a text atom.
    range: Range<usize>,
    x: f32,
    width: f32,
    /// Box padding before and after the glyphs (a chip's first and last piece).
    lead: f32,
    tail: f32,
    /// Brackets in a right-to-left run with no letter to tell the shaper so: drawn mirrored.
    mirror: bool,
}

struct Line {
    top: f32,
    height: f32,
    baseline: f32,
    /// How far the glyphs' own baseline sits above `baseline`: GPUI reports descent negative.
    sink: f32,
    items: Vec<Placed>,
    /// Set against the right edge: a right-to-left paragraph's line, or a label's in a
    /// mirrored UI.
    right: bool,
}

#[derive(Default)]
pub struct Laid {
    width: Option<f32>,
    lines: Vec<Line>,
    /// The width the right-set lines currently end at.
    flush: f32,
    /// Where a cut line's `…` goes, in which atom's look.
    ellipsis: Option<(f32, usize)>,
    size: Size<Pixels>,
}

#[cfg(test)]
impl Laid {
    pub(crate) fn size(&self) -> Size<Pixels> {
        self.size
    }
}

/// A breakable unit: a span of one atom that ends where a line may break.
struct Seg {
    atom: usize,
    range: Range<usize>,
    width: f32,
    /// Width of the trailing spaces, which hang past the line's end.
    hang: f32,
    lead: f32,
    tail: f32,
    /// A line may break after this segment.
    brk: bool,
    /// Forced line break after.
    hard: bool,
}

struct Metrics {
    ascent: f32,
    descent: f32,
}

fn metrics(look: &Look, window: &Window) -> Metrics {
    let ts = window.text_system();
    let id = ts.resolve_font(&look.font());
    let s = px(look.size);
    Metrics {
        ascent: ts.ascent(id, s).into(),
        // CoreText and DirectWrite report it below the baseline as negative.
        descent: f32::from(ts.descent(id, s)).abs(),
    }
}

fn shape(text: &str, look: &Look, color: Hsla, window: &Window) -> ShapedLine {
    // A line break inside a text atom is white space, as in HTML; the same length keeps offsets.
    let text: SharedString = if text.contains(['\n', '\r']) {
        text.replace(['\n', '\r'], " ").into()
    } else {
        text.to_string().into()
    };
    window.text_system().shape_line(
        text.clone(),
        px(look.size),
        &[look.run(text.len(), color)],
        None,
    )
}

/// How wide `text` runs on one line in `look`.
pub(crate) fn text_width(text: &str, look: &Look, window: &Window) -> f32 {
    f32::from(shape(text, look, look.color, window).width)
}

/// [`ShapedLine::x_for_index`] for indices asked in rising order, in one pass over the glyphs:
/// asked afresh, each lookup rescans from the line's start, quadratic over a long message.
struct Xs<'a> {
    line: &'a ShapedLine,
    run: usize,
    glyph: usize,
}

impl<'a> Xs<'a> {
    fn new(line: &'a ShapedLine) -> Self {
        Self { line, run: 0, glyph: 0 }
    }

    /// No lower than the index asked last: the glyphs before it can't answer a later one.
    fn at(&mut self, index: usize) -> f32 {
        while let Some(run) = self.line.runs.get(self.run) {
            while let Some(g) = run.glyphs.get(self.glyph) {
                if g.index >= index {
                    return g.position.x.into();
                }
                self.glyph += 1;
            }
            self.run += 1;
            self.glyph = 0;
        }
        self.line.width.into()
    }
}

/// A very long paragraph's layout, kept across frames: re-wrapping a megabyte of text for every
/// redraw is what a scroll or a hover would otherwise cost.
mod huge {
    use super::{Atom, Laid, Look};
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Text this long (bytes) is worth keeping its lines.
    const MIN: usize = 8 << 10;
    const KEEP: usize = 3;

    type Key = (Rc<[Atom]>, Look, [usize; 6]);

    thread_local! {
        static KEPT: RefCell<Vec<(Key, Rc<RefCell<Laid>>)>> = const { RefCell::new(Vec::new()) };
    }

    pub fn shared(atoms: &Rc<[Atom]>, base: &Look, flags: [usize; 6]) -> Rc<RefCell<Laid>> {
        let long = atoms.iter().map(|a| if let Atom::Text { text, .. } = a { text.len() } else { 0 }).sum::<usize>() >= MIN;
        if !long {
            return Rc::default();
        }
        KEPT.with_borrow_mut(|kept| {
            if let Some(i) = kept.iter().position(|(k, _)| Rc::ptr_eq(&k.0, atoms) && k.1 == *base && k.2 == flags) {
                let hit = kept.remove(i);
                let laid = hit.1.clone();
                kept.push(hit);
                return laid;
            }
            let laid: Rc<RefCell<Laid>> = Rc::default();
            if kept.len() == KEEP {
                kept.remove(0);
            }
            kept.push(((atoms.clone(), base.clone(), flags), laid.clone()));
            laid
        })
    }
}

/// One text atom shaped once for a layout: every later cut and piece reads this, not a reshape.
struct Shaped {
    rtl: bool,
    /// (byte index, x) per glyph, ascending; empty when `rtl`.
    xs: Vec<(usize, f32)>,
    width: f32,
}

impl Shaped {
    fn at(&self, index: usize) -> f32 {
        let k = self.xs.partition_point(|g| g.0 < index);
        self.xs.get(k).map_or(self.width, |g| g.1)
    }
}

type ShapeCache = std::collections::HashMap<usize, Shaped>;

fn shaped<'c>(cache: &'c mut ShapeCache, atoms: &[Atom], atom: usize, window: &Window) -> Option<&'c Shaped> {
    let Atom::Text { text, look, .. } = &atoms[atom] else {
        return None;
    };
    Some(cache.entry(atom).or_insert_with(|| {
        if has_rtl(text) {
            return Shaped { rtl: true, xs: Vec::new(), width: 0. };
        }
        let line = shape(text, look, look.color, window);
        let xs = line.runs.iter().flat_map(|r| r.glyphs.iter()).map(|g| (g.index, f32::from(g.position.x))).collect();
        Shaped { rtl: false, xs, width: line.width.into() }
    }))
}

fn segments(atoms: &[Atom], window: &Window) -> Vec<Seg> {
    let mut segs = Vec::new();
    for (i, atom) in atoms.iter().enumerate() {
        match atom {
            Atom::Break => {
                if let Some(last) = segs.last_mut() {
                    let last: &mut Seg = last;
                    last.hard = true;
                    last.brk = true;
                } else {
                    segs.push(Seg {
                        atom: i,
                        range: 0..0,
                        width: 0.,
                        hang: 0.,
                        lead: 0.,
                        tail: 0.,
                        brk: true,
                        hard: true,
                    });
                }
            }
            Atom::Gap(w) => {
                segs.push(Seg {
                    atom: i,
                    range: 0..0,
                    width: *w,
                    hang: 0.,
                    lead: 0.,
                    tail: 0.,
                    brk: false,
                    hard: false,
                });
            }
            Atom::Image { size, .. } => {
                // A replaced element breaks on either side.
                if let Some(last) = segs.last_mut() {
                    last.brk = true;
                }
                segs.push(Seg {
                    atom: i,
                    range: 0..0,
                    width: *size,
                    hang: 0.,
                    lead: 0.,
                    tail: 0.,
                    brk: true,
                    hard: false,
                });
            }
            Atom::Pill(p) => {
                if let Some(last) = segs.last_mut() {
                    last.brk = true;
                }
                segs.push(Seg {
                    atom: i,
                    range: 0..0,
                    width: p.width(window),
                    hang: 0.,
                    lead: 0.,
                    tail: 0.,
                    brk: true,
                    hard: false,
                });
            }
            Atom::Maths(m) => {
                // A formula breaks after its relations and operators, their space hanging
                // as a word's does.
                if !m.first()
                    && let Some(last) = segs.last_mut()
                {
                    let last: &mut Seg = last;
                    last.tail += m.space();
                    last.hang += m.space();
                    last.brk = true;
                }
                let spoiler = veiled(atom);
                let pad = |other: Option<&Atom>| match spoiler {
                    Some((id, _)) if other.and_then(veiled).is_none_or(|v| v.0 != id) => m.kind.pad(),
                    _ => 0.,
                };
                segs.push(Seg {
                    atom: i,
                    range: 0..0,
                    width: m.width(),
                    hang: 0.,
                    lead: pad(i.checked_sub(1).map(|j| &atoms[j])),
                    tail: pad(atoms.get(i + 1)),
                    brk: false,
                    hard: false,
                });
            }
            Atom::Ring(_) => {
                if let Some(last) = segs.last_mut() {
                    last.brk = true;
                }
                segs.push(Seg {
                    atom: i,
                    range: 0..0,
                    width: RING + RING_GAP,
                    hang: 0.,
                    lead: 0.,
                    tail: 0.,
                    brk: true,
                    hard: false,
                });
            }
            Atom::Text { text, look, kind } => {
                if text.is_empty() {
                    continue;
                }
                let line = shape(text, look, look.color, window);
                let mut xs = Xs::new(&line);
                // The shaper lays right-to-left runs out visually, so offsets into the whole
                // line don't measure a piece of one: such text is measured piece by piece.
                let rtl = has_rtl(text);
                let pad = kind.pad();
                let joins = |other: Option<&Atom>| match (kind, other) {
                    (Kind::Spoiler { id, .. }, Some(a)) => veiled(a).is_some_and(|v| v.0 == *id),
                    _ => false,
                };
                let (open, close) = (!joins(i.checked_sub(1).map(|j| &atoms[j])), !joins(atoms.get(i + 1)));
                let mut start = 0;
                let first = segs.len();
                let ends: Vec<usize> = if matches!(kind.under(), Kind::Time(_)) {
                    vec![text.len()]
                } else {
                    unicode_linebreak::linebreaks(text).map(|(e, _)| e).collect()
                };
                for end in ends {
                    let piece = &text[start..end];
                    let trimmed = piece.trim_end();
                    let (full, body) = if rtl {
                        let full = f32::from(shape(piece, look, look.color, window).width);
                        let body = if trimmed.len() == piece.len() { full } else { f32::from(shape(trimmed, look, look.color, window).width) };
                        (full, body)
                    } else {
                        let x0 = xs.at(start);
                        let body = xs.at(start + trimmed.len()) - x0;
                        (xs.at(end) - x0, body)
                    };
                    let at_end = end == text.len();
                    segs.push(Seg {
                        atom: i,
                        range: start..end,
                        width: full,
                        hang: full - body,
                        lead: 0.,
                        tail: 0.,
                        // The text's end breaks only on a space either side of it.
                        brk: !at_end || piece.ends_with(char::is_whitespace),
                        hard: false,
                    });
                    start = end;
                }
                if pad > 0. && segs.len() > first {
                    segs[first].lead = if open { pad } else { 0. };
                    segs.last_mut().unwrap().tail = if close { pad } else { 0. };
                }
            }
        }
    }
    // A display formula has its lines to itself.
    for k in 0..segs.len() {
        let Atom::Maths(m) = &atoms[segs[k].atom] else { continue };
        let (display, last) = m.display();
        if !display {
            continue;
        }
        if m.first() && k > 0 {
            (segs[k - 1].brk, segs[k - 1].hard) = (true, true);
        }
        if last && k + 1 < segs.len() {
            (segs[k].brk, segs[k].hard) = (true, true);
        }
    }
    // A text atom that opens with a space lets the previous segment break, and so does a join
    // UAX #14 breaks without one: between ideographs, kana and most CJK punctuation.
    for k in 1..segs.len() {
        if let Atom::Text { text, kind, .. } = &atoms[segs[k].atom] {
            if segs[k].range.start != 0 {
                continue;
            }
            if text.starts_with(char::is_whitespace) {
                segs[k - 1].brk = true;
            } else if let Atom::Text { text: before, kind: was, .. } = &atoms[segs[k - 1].atom]
                && !matches!(kind.under(), Kind::Time(_))
                && !matches!(was.under(), Kind::Time(_))
                && segs[k - 1].range.end == before.len()
                && breaks_between(before, text)
            {
                segs[k - 1].brk = true;
            }
        }
    }
    segs
}

/// Whether UAX #14 breaks where `before` meets `after`, from the characters either side.
fn breaks_between(before: &str, after: &str) -> bool {
    let tail = before.char_indices().rev().nth(1).map_or(0, |(i, _)| i);
    let head = after.char_indices().nth(2).map_or(after.len(), |(i, _)| i);
    let joined = [&before[tail..], &after[..head]].concat();
    let join = before.len() - tail;
    unicode_linebreak::linebreaks(&joined).any(|(at, _)| at == join)
}

/// `segs[a..b]`, split where it overflows `limit`: graphemes, as `overflow-wrap: anywhere`.
fn split_word(atoms: &[Atom], seg: &Seg, room: f32, cache: &mut ShapeCache, window: &Window) -> Option<usize> {
    let Atom::Text { text, look, .. } = &atoms[seg.atom] else {
        return None;
    };
    let sh = shaped(cache, atoms, seg.atom, window)?;
    let base = if sh.rtl { 0. } else { sh.at(seg.range.start) };
    let mut cut = None;
    for (off, g) in text[seg.range.clone()].grapheme_indices(true) {
        let end = seg.range.start + off + g.len();
        if end == seg.range.end {
            break;
        }
        let w = if sh.rtl {
            f32::from(shape(&text[seg.range.start..end], look, look.color, window).width)
        } else {
            sh.at(end) - base
        };
        if w + seg.lead <= room {
            cut = Some(end);
        } else {
            break;
        }
    }
    // At least one grapheme per line.
    cut.or_else(|| {
        text[seg.range.clone()]
            .graphemes(true)
            .next()
            .map(|g| seg.range.start + g.len())
            .filter(|&e| e < seg.range.end)
    })
}

fn piece_width(atoms: &[Atom], atom: usize, range: Range<usize>, cache: &mut ShapeCache, window: &Window) -> f32 {
    let Atom::Text { text, look, .. } = &atoms[atom] else {
        return 0.;
    };
    let Some(sh) = shaped(cache, atoms, atom, window) else {
        return 0.;
    };
    if sh.rtl {
        return text.get(range).map_or(0., |t| f32::from(shape(t, look, look.color, window).width));
    }
    sh.at(range.end) - sh.at(range.start)
}

fn needs_arabic_face(atoms: &[Atom]) -> bool {
    atoms.iter().any(|a| matches!(a, Atom::Text { text, .. } if crate::lang::needs_arabic_face(text)))
}

pub fn has_rtl(text: &str) -> bool {
    use unicode_bidi::{BidiClass, bidi_class};
    // No right-to-left character comes before U+0590, whose UTF-8 starts with 0xD6.
    text.bytes().fold(false, |any, b| any | (b >= 0xD6))
        && text.chars().any(|c| c >= '\u{590}' && matches!(bidi_class(c), BidiClass::R | BidiClass::AL))
}

pub(crate) fn layout(atoms: &[Atom], base: &Look, width: f32, ltr: bool, window: &Window) -> Laid {
    layout_upto(atoms, base, width, usize::MAX, ltr, window)
}

/// Wraps until a line past `limit` begins, which a clamp needs only to know there is more.
fn layout_upto(atoms: &[Atom], base: &Look, width: f32, limit: usize, ltr: bool, window: &Window) -> Laid {
    let _face = gpui::force_text_face(needs_arabic_face(atoms));
    let mut segs = segments(atoms, window);
    // A run wider than the whole line is scaled down to it. Narrower than this is a
    // min-content probe, not a line.
    if width.is_finite() && width > 40. {
        for s in &mut segs {
            if matches!(atoms[s.atom], Atom::Maths(_)) {
                s.width = s.width.min(width - s.lead - (s.tail - s.hang));
            }
        }
    }
    let mut cache = ShapeCache::new();
    let mut lines: Vec<Vec<Placed>> = vec![Vec::new()];
    let mut x = 0f32;
    let mut i = 0;
    while i < segs.len() && lines.len() <= limit {
        // The word: segments up to and including the next break opportunity.
        let mut j = i;
        let mut w = 0f32;
        while j < segs.len() {
            w += segs[j].lead + segs[j].width + segs[j].tail;
            if segs[j].brk {
                break;
            }
            j += 1;
        }
        let j = j.min(segs.len() - 1);
        let visible = w - segs[j].hang;
        if x > 0. && x + visible > width {
            lines.push(Vec::new());
            x = 0.;
        }
        if visible > width && x == 0. {
            // Too wide for any line: place what fits, split the segment that overflows.
            let mut k = i;
            while k <= j && lines.len() <= limit {
                let s = &segs[k];
                let sw = s.lead + s.width + s.tail;
                if x + sw - s.hang <= width
                    || matches!(atoms[s.atom], Atom::Image { .. }) && x == 0.
                {
                    place(&mut lines, &mut x, s, atoms);
                    k += 1;
                    continue;
                }
                match split_word(atoms, s, width - x, &mut cache, window) {
                    Some(cut) if x == 0. || cut > s.range.start => {
                        let head_w = piece_width(atoms, s.atom, s.range.start..cut, &mut cache, window);
                        let head = Seg {
                            atom: s.atom,
                            range: s.range.start..cut,
                            width: head_w,
                            hang: 0.,
                            lead: s.lead,
                            tail: 0.,
                            brk: true,
                            hard: false,
                        };
                        place(&mut lines, &mut x, &head, atoms);
                        let rest_w = piece_width(atoms, s.atom, cut..s.range.end, &mut cache, window);
                        let (end, hang, tail, brk, hard) =
                            (s.range.end, s.hang, s.tail, s.brk, s.hard);
                        segs[k] = Seg {
                            atom: s.atom,
                            range: cut..end,
                            width: rest_w,
                            hang,
                            lead: 0.,
                            tail,
                            brk,
                            hard,
                        };
                    }
                    _ if x > 0. => {}
                    _ => {
                        place(&mut lines, &mut x, s, atoms);
                        k += 1;
                        continue;
                    }
                }
                lines.push(Vec::new());
                x = 0.;
            }
        } else {
            for k in i..=j {
                place(&mut lines, &mut x, &segs[k], atoms);
            }
        }
        if segs[j].hard {
            lines.push(Vec::new());
            x = 0.;
        }
        i = j + 1;
    }
    if lines.len() > 1
        && lines.len() <= limit
        && lines.last().is_some_and(|l| l.is_empty())
        && !segs
            .last()
            .is_some_and(|s| s.hard && matches!(atoms[s.atom], Atom::Break))
    {
        lines.pop();
    }
    let bidi = bidi(atoms, ltr || !gpui::layout_rtl());
    let mut flush_right = vec![false; lines.len()];
    if let Some(b) = &bidi {
        for (line, right) in lines.iter_mut().zip(&mut flush_right) {
            *right = line.first().is_some_and(|p| b.para_level(b.starts[p.atom] + p.range.start) == 1);
            reorder(line, atoms, b, window);
        }
    }

    // Vertical: every line holds the block's strut, then each box by its own line-height.
    let strut = metrics(base, window);
    let half = |m: &Metrics, lh: f32| (lh - (m.ascent + m.descent)) / 2.;
    let strut_above = strut.ascent + half(&strut, base.line_height);
    let strut_below = strut.descent + half(&strut, base.line_height);
    let sink = (-strut.descent).max(0.);
    let mut out = Vec::with_capacity(lines.len());
    let mut top = 0f32;
    let mut widest = 0f32;
    for items in lines {
        let (mut above, mut below) = (strut_above, strut_below);
        for p in &items {
            match &atoms[p.atom] {
                Atom::Text { look, .. } if look != base => {
                    let m = metrics(look, window);
                    let h = half(&m, look.line_height);
                    above = above.max(m.ascent + h);
                    below = below.max(m.descent + h);
                }
                Atom::Image { size, drop, .. } => {
                    above = above.max(size - drop + sink);
                    below = below.max(drop - sink);
                }
                Atom::Maths(m) => {
                    let (a, b) = m.extent(m.fit(p.width));
                    above = above.max(a);
                    below = below.max(b);
                }
                Atom::Ring(_) => {
                    above = above.max(RING - RING_DROP);
                    below = below.max(RING_DROP);
                }
                Atom::Pill(pill) => {
                    let m = metrics(&pill.look, window);
                    let h = half(&m, pill.look.line_height) + 1.;
                    above = above.max(m.ascent + h);
                    below = below.max(m.descent + h);
                }
                _ => {}
            }
        }
        let end = items
            .iter()
            .map(|p| p.x + p.lead + p.width + p.tail)
            .fold(0., f32::max);
        widest = widest.max(end);
        let height = above + below;
        out.push(Line {
            top,
            height,
            baseline: top + above,
            sink,
            items,
            right: false,
        });
        top += height;
    }
    // A right-to-left paragraph's lines sit against the block's right edge.
    let block = widest.min(width).ceil();
    for (line, right) in out.iter_mut().zip(flush_right) {
        line.right = right;
        if right {
            let end = line_end(line);
            for p in &mut line.items {
                p.x += block - end;
            }
        }
    }
    Laid {
        width: Some(width),
        lines: out,
        flush: block,
        ellipsis: None,
        size: size(px(block), px(top)),
    }
}

fn line_end(line: &Line) -> f32 {
    line.items.iter().map(|p| p.x + p.lead + p.width + p.tail).fold(0., f32::max)
}

/// Sets every line against the right edge, where a mirrored UI starts. A cut line fills its box.
fn to_start(laid: &mut Laid) {
    if laid.ellipsis.is_some() {
        return;
    }
    let flush = laid.flush;
    for line in laid.lines.iter_mut().filter(|l| !l.right) {
        let shift = flush - line_end(line);
        for p in &mut line.items {
            p.x += shift;
        }
        line.right = true;
    }
}

/// Centres each line in a box `width` wide; the last carries the cut's `…`, `ell` wide.
fn centre_lines(laid: &mut Laid, width: f32, ell: f32) {
    let count = laid.lines.len();
    let mut cut = laid.ellipsis;
    for (i, line) in laid.lines.iter_mut().enumerate() {
        let mut start = line.items.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
        if !start.is_finite() {
            continue;
        }
        let mut end = line_end(line);
        if i + 1 == count
            && let Some((x, _)) = cut
        {
            start = start.min(x);
            end = end.max(x + ell);
        }
        let shift = ((width - (end - start)) / 2.).floor() - start;
        for p in &mut line.items {
            p.x += shift;
        }
        if i + 1 == count
            && let Some((x, _)) = &mut cut
        {
            *x += shift;
        }
    }
    laid.ellipsis = cut;
}

/// Moves the right-set lines to the edge of the box the paragraph was given, which a stretched
/// layout makes wider than its text.
fn flush_to(laid: &mut Laid, edge: f32) {
    let shift = edge - laid.flush;
    if shift.abs() < 0.5 || !laid.lines.iter().any(|l| l.right) {
        return;
    }
    for line in laid.lines.iter_mut().filter(|l| l.right) {
        for p in &mut line.items {
            p.x += shift;
        }
    }
    laid.flush = edge;
}

/// Wrapped at `width`, kept to `lines` when that is not 0.
fn layout_clamped(atoms: &[Atom], base: &Look, width: f32, lines: usize, ltr: bool, window: &Window) -> Laid {
    let _face = gpui::force_text_face(needs_arabic_face(atoms));
    match lines {
        0 => layout(atoms, base, width, ltr, window),
        // A clamped box clips, so it asks no room of its own (`min-width: auto` is 0).
        1 => layout_cut(atoms, base, width, ltr, false, window),
        _ if width <= 0. => layout_cut(atoms, base, width, ltr, false, window),
        n => layout_clamp(atoms, base, width, n, ltr, window),
    }
}

/// `n` lines wrapped at `width`: the last holds everything after the ones before, cut with `…`.
fn layout_clamp(atoms: &[Atom], base: &Look, width: f32, n: usize, ltr: bool, window: &Window) -> Laid {
    let mut laid = layout_upto(atoms, base, width, n, ltr, window);
    if laid.lines.len() <= n {
        return laid;
    }
    let Some((from, at)) = laid.lines[n - 1].items.iter().map(|p| (p.atom, p.range.start)).min() else {
        laid.lines.truncate(n);
        laid.size.height = laid.lines.last().map_or(px(0.), |l| px(l.top + l.height));
        return laid;
    };
    let mut rest: Vec<Atom> = atoms[from..].to_vec();
    if let Some(Atom::Text { text, .. }) = rest.first_mut() {
        *text = text[at..].to_string().into();
    }
    let mut tail = layout_cut(&rest, base, width, ltr, true, window);
    let Some(mut last) = tail.lines.pop() else {
        return laid;
    };
    for p in &mut last.items {
        if p.atom == 0 && matches!(rest[0], Atom::Text { .. }) {
            p.range = p.range.start + at..p.range.end + at;
        }
        p.atom += from;
    }
    let edge = if width.is_finite() { width } else { laid.flush.max(f32::from(tail.size.width)) };
    // Right-set lines all end at the box's edge, where the cut line's mirror image ends.
    let shift = edge - laid.flush;
    for line in laid.lines.iter_mut().filter(|l| l.right) {
        for p in &mut line.items {
            p.x += shift;
        }
    }
    laid.lines.truncate(n - 1);
    let top = laid.lines.last().map_or(0., |l| l.top + l.height);
    last.top += top;
    last.baseline += top;
    laid.size = size(px(edge), px(last.top + last.height));
    laid.lines.push(last);
    laid.ellipsis = tail.ellipsis.take().map(|(x, atom)| (x, atom + from));
    laid.flush = edge;
    laid.width = Some(width);
    laid
}

/// One line at most `width` wide, cut at a grapheme with `…` after; also when the text goes on
/// past it (`more`).
fn layout_cut(atoms: &[Atom], base: &Look, width: f32, ltr: bool, more: bool, window: &Window) -> Laid {
    let mut laid = layout(atoms, base, f32::INFINITY, ltr, window);
    laid.lines.truncate(1);
    let Some(line) = laid.lines.first_mut() else {
        return laid;
    };
    let end = line
        .items
        .last()
        .map(|p| p.x + p.lead + p.width + p.tail)
        .unwrap_or(0.);
    if end <= width && !more {
        laid.width = Some(width);
        laid.size.width = px(end.min(width).ceil());
        return laid;
    }
    // Measured at max-content: the box is the line plus its `…`, never an infinite one.
    let given = width;
    let width = if width.is_finite() {
        width
    } else {
        let look = match line.items.last().map(|p| &atoms[p.atom]) {
            Some(Atom::Text { look, .. }) => look.clone(),
            _ => base.clone(),
        };
        (end + f32::from(shape("…", &look, look.color, window).width)).ceil()
    };
    // A right-to-left line keeps its start, on the right: cut it as its mirror image.
    let rtl_line = line.right;
    if rtl_line {
        mirror_items(&mut line.items, end);
    }
    let look_of = |i: usize| match &atoms[i] {
        Atom::Text { look, .. } => look.clone(),
        _ => base.clone(),
    };
    let mut keep = Vec::new();
    let mut cut_at = None;
    for p in line.items.drain(..) {
        let look = look_of(p.atom);
        let ell = f32::from(shape("…", &look, look.color, window).width);
        let room = width - ell;
        if p.x + p.lead + p.width + p.tail <= room {
            keep.push(p);
            continue;
        }
        if let Atom::Text { text, .. } = &atoms[p.atom] {
            let line = shape(text, &look, look.color, window);
            let mut xs = Xs::new(&line);
            let base_x = xs.at(p.range.start);
            // Right-to-left text is laid out visually on the whole line: measure each cut alone.
            let rtl = has_rtl(text);
            let mut upto = |e: usize| {
                if rtl {
                    f32::from(shape(&text[p.range.start..e], &look, look.color, window).width)
                } else {
                    xs.at(e) - base_x
                }
            };
            let mut end = p.range.start;
            for (off, g) in text[p.range.clone()].grapheme_indices(true) {
                let e = p.range.start + off + g.len();
                if p.x + p.lead + upto(e) > room {
                    break;
                }
                end = e;
            }
            let trimmed = text[p.range.start..end].trim_end().len() + p.range.start;
            if trimmed > p.range.start {
                let w = if rtl {
                    f32::from(shape(&text[p.range.start..trimmed], &look, look.color, window).width)
                } else {
                    Xs::new(&line).at(trimmed) - base_x
                };
                let x = p.x;
                let lead = p.lead;
                keep.push(Placed {
                    atom: p.atom,
                    range: p.range.start..trimmed,
                    x,
                    width: w,
                    lead,
                    tail: 0.,
                    mirror: false,
                });
                cut_at = Some((x + lead + w, p.atom));
                break;
            }
        }
        cut_at = Some((p.x, p.atom));
        break;
    }
    let cut = cut_at.unwrap_or_else(|| {
        keep.last().map_or((0., 0), |p| (p.x + p.lead + p.width + p.tail, p.atom))
    });
    let cut = if rtl_line {
        mirror_items(&mut keep, width);
        let look = look_of(cut.1);
        let ell = f32::from(shape("…", &look, look.color, window).width);
        laid.flush = width;
        (width - cut.0 - ell, cut.1)
    } else {
        cut
    };
    line.items = keep;
    laid.ellipsis = Some(cut);
    laid.width = Some(given);
    laid.size.width = px(width);
    laid
}

/// Reflects a line's pieces within `width`, keeping them in left-to-right order.
fn mirror_items(items: &mut [Placed], width: f32) {
    for p in items.iter_mut() {
        p.x = width - (p.x + p.lead + p.width + p.tail);
        std::mem::swap(&mut p.lead, &mut p.tail);
    }
    items.reverse();
}

fn place(lines: &mut [Vec<Placed>], x: &mut f32, s: &Seg, atoms: &[Atom]) {
    let line = lines.last_mut().unwrap();
    if matches!(atoms[s.atom], Atom::Break) {
        return;
    }
    line.push(Placed {
        atom: s.atom,
        range: s.range.clone(),
        x: *x,
        width: s.width,
        lead: s.lead,
        tail: s.tail,
        mirror: false,
    });
    *x += s.lead + s.width + s.tail;
}

/// The text a screen reader reads: emoji as their characters or `:shortcode:`, a pill as its words.
fn spoken(atoms: &[Atom]) -> String {
    let mut out = String::new();
    for atom in atoms {
        match atom {
            Atom::Text { text, .. } => out.push_str(text),
            Atom::Image { alt, .. } => out.push_str(alt),
            Atom::Maths(m) => out.push_str(&m.alt),
            Atom::Break => out.push('\n'),
            Atom::Pill(pill) => {
                for part in &pill.parts {
                    if let Part::Text { text, .. } = part {
                        out.push_str(text);
                    }
                }
            }
            Atom::Gap(_) | Atom::Ring(_) => {}
        }
    }
    out
}

pub struct Prepainted {
    hits: Vec<(Hitbox, Target)>,
    /// The whole paragraph, when it takes its own selection presses.
    body: Option<Hitbox>,
    /// Selectable text, for the browser's own menu to ask after (Vector Web).
    paragraph: Option<Hitbox>,
    /// Each selectable line's text, which the pointer shows an I-beam over.
    lines: Vec<Hitbox>,
    images: Vec<AnyElement>,
    /// Hover layers under the text: a tag's lift, a time's hint.
    under: Vec<AnyElement>,
}

impl Element for Inline {
    type RequestLayoutState = Rc<RefCell<Laid>>;
    type PrepaintState = Prepainted;

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        _: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let laid = huge::shared(&self.atoms, &self.base, [self.clamp, self.nowrap as usize, self.ltr as usize, self.dir_auto as usize, self.centre as usize, window.mirrored() as usize]);
        let (atoms, base, state, cut, nowrap, ltr) = (
            self.atoms.clone(),
            self.base.clone(),
            laid.clone(),
            self.clamp,
            self.nowrap,
            self.ltr,
        );
        let id =
            window.request_measured_layout(Style::default(), move |known, available, window, _| {
                let width = if nowrap {
                    f32::INFINITY
                } else {
                    known.width.map(f32::from).unwrap_or(match available.width {
                        gpui::AvailableSpace::Definite(w) => w.into(),
                        gpui::AvailableSpace::MinContent => 0.,
                        gpui::AvailableSpace::MaxContent => f32::INFINITY,
                    })
                };
                let mut s = state.borrow_mut();
                if s.width != Some(width) {
                    *s = layout_clamped(&atoms, &base, width, cut, ltr, window);
                }
                s.size
            });
        (id, laid)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Prepainted {
        {
            let w = f32::from(bounds.size.width);
            let mut s = laid.borrow_mut();
            if !self.nowrap && s.width.is_none_or(|lw| {
                (lw - w).abs() > 0.5 && (self.clamp > 0 || f32::from(s.size.width) > w)
            }) {
                *s = layout_clamped(&self.atoms, &self.base, w, self.clamp, self.ltr, window);
            }
            if !self.dir_auto && window.mirrored() {
                to_start(&mut s);
            }
            flush_to(&mut s, w);
            if self.centre {
                let ell = s.ellipsis.map(|(_, atom)| {
                    let look = match &self.atoms[atom] {
                        Atom::Text { look, .. } => look,
                        _ => &self.base,
                    };
                    f32::from(shape("…", look, look.color, window).width)
                });
                centre_lines(&mut s, w, ell.unwrap_or(0.));
            }
        }
        if let Some(key) = &self.select {
            let (key, atoms, laid) = (key.clone(), self.atoms.clone(), laid.clone());
            window.place(bounds, Rc::new(move |bounds| crate::select::place(&key, &atoms, &laid, bounds)));
        }
        if window.is_a11y_active() {
            window.report_a11y_text(&spoken(&self.atoms), bounds);
        }
        let s = laid.borrow();
        if let Some(cell) = &self.clipped
            && cell.replace(s.ellipsis.is_some()) != s.ellipsis.is_some()
        {
            window.request_animation_frame();
        }
        let mask = window.content_mask().bounds;
        let shown = |line: &Line| {
            let top = bounds.origin.y + px(line.top);
            top + px(line.height) >= mask.top() && top <= mask.bottom()
        };
        if let Some(key) = self.select.as_ref().filter(|k| k.is_alone() && crate::touchsel::touch() && crate::select::holds(k)) {
            let size = window.viewport_size();
            let bar = crate::select::alone_fingers(key.clone(), window.content_mask().bounds, window.current_view());
            let mut over = div().relative().w(size.width).h(size.height).child(bar).into_any_element();
            over.layout_as_root(size.map(gpui::AvailableSpace::Definite), window, cx);
            // The paragraph may be dimmed; its bar is not.
            window.out_of_fades(|window| window.defer_draw(over, Point::default(), 20, None));
        }
        // Under the links' hit areas, which are inserted after it.
        let body = self.select.as_ref().filter(|k| k.is_alone()).map(|_| window.insert_hitbox(bounds, HitboxBehavior::Normal));
        let paragraph = (cfg!(target_family = "wasm") && self.select.is_some()).then(|| window.insert_hitbox(bounds, HitboxBehavior::Normal));
        let mut hits = Vec::new();
        let mut images = Vec::new();
        let mut under = Vec::new();
        let mut lines = Vec::new();
        let beam = self.select.as_ref().is_some_and(|k| !k.is_alone()) && !crate::touchsel::touch();
        // Hover and tooltip state outlive a frame, so their ids must too.
        let salt = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            format!("{:?}", self.id).hash(&mut h);
            for a in self.atoms.iter() {
                if let Atom::Text { text, .. } = a {
                    text.hash(&mut h);
                }
            }
            h.finish()
        };
        for (li, line) in s.lines.iter().enumerate() {
            // A line off screen gets no hit areas or boxes: a long message lays out many.
            if !shown(line) {
                continue;
            }
            if beam && let Some(start) = line.items.iter().map(|p| p.x).reduce(f32::min) {
                let at = bounds.origin + gpui::point(px(start), px(line.top));
                let across = gpui::size(px(line_end(line) - start), px(line.height));
                lines.push(window.insert_hitbox(Bounds::new(at, across), HitboxBehavior::Normal));
            }
            for run in veil_runs(&self.atoms, &line.items) {
                let target = Target::Spoiler(run.id);
                if !run.revealed && self.takes(&target) {
                    let rect = self.veil_box(line, &run, window);
                    let rect = Bounds::new(bounds.origin + rect.origin, rect.size);
                    hits.push((window.insert_hitbox(rect, HitboxBehavior::Normal), target));
                }
            }
            // A box run (a chip) is one hit area per line.
            let mut k = 0;
            while k < line.items.len() {
                let p = &line.items[k];
                match &self.atoms[p.atom] {
                    Atom::Text { text, look, kind } => {
                        let mut end = k;
                        let mut range = p.range.clone();
                        while end + 1 < line.items.len() && line.items[end + 1].atom == p.atom {
                            end += 1;
                            range.end = line.items[end].range.end;
                        }
                        let last = &line.items[end];
                        let m = metrics(look, window);
                        let x0 = p.x;
                        let x1 = last.x + last.lead + last.width + last.tail;
                        let rect = Bounds::new(
                            bounds.origin + point(px(x0), px(line.baseline - m.ascent - 2.)),
                            size(px(x1 - x0), px(m.ascent + m.descent + 4.)),
                        );
                        if let Some(target) = kind.target(&text[..]).filter(|t| !matches!(t, Target::Spoiler(_)) && self.takes(t)) {
                            hits.push((window.insert_hitbox(rect, HitboxBehavior::Normal), target));
                        }
                        let (lift, hint) = match kind.open() {
                            Kind::Mention(_) => (!self.inert_people, None),
                            Kind::Time(hint) if !hint.is_empty() => (false, Some(hint.clone())),
                            Kind::LinkTip(_, tip) => (false, Some(tip.clone())),
                            Kind::Action(a) if a.as_ref() == "edited" => (false, Some(crate::t::msg_edited_tip().into())),
                            Kind::Action(a) if a.starts_with(EMOJI_MISSING) => (false, Some(crate::t::msg_emoji_missing_tip().into())),
                            _ => (false, None),
                        };
                        if lift || hint.is_some() {
                            let sz = size(rect.size.width, rect.size.height - px(2.));
                            let mut el = div()
                                .id(ElementId::Name(format!("inline-{salt}-{li}-{k}").into()))
                                .w(sz.width)
                                .h(sz.height)
                                .rounded(px(4.))
                                .when(lift, |d| d.hover(|s| s.bg(white_a(0.05))))
                                .when_some(hint, |d, hint| {
                                    d.tooltip(move |w, cx| crate::kit::tooltip(hint.clone())(w, cx))
                                })
                                .into_any_element();
                            el.prepaint_as_root(
                                rect.origin + point(px(0.), px(1.)),
                                sz.map(Into::into),
                                window,
                                cx,
                            );
                            under.push(el);
                        }
                        let _ = range;
                        k = end + 1;
                        continue;
                    }
                    Atom::Image {
                        src,
                        size: sz,
                        drop,
                        tip,
                        alt,
                        emoji,
                        veil,
                    } => {
                        if matches!(veil, Some((_, false))) {
                            k += 1;
                            continue;
                        }
                        let clearing = veil.and_then(|(id, _)| {
                            let at = bounds.origin + point(px(p.x + sz / 2.), px(line.baseline - line.sink + drop - sz / 2.));
                            let run = veil_runs(&self.atoms, &line.items).into_iter().find(|r| r.id == id)?;
                            let rect = self.veil_box(line, &run, window);
                            let open = revealing(self.select.as_ref()?.msg, id)?;
                            Some(open.cleared(Bounds::new(bounds.origin + rect.origin, rect.size), at))
                        });
                        let pic = img(src.clone());
                        let pic = if self.held { pic.face() } else { pic };
                        let pic = gpui::StyledImage::object_fit(pic.size(px(*sz)).aspect_ratio(1.), gpui::ObjectFit::Contain);
                        let named = *emoji && !alt.is_empty();
                        let mut el = match tip.clone() {
                            Some(tip) => div()
                                .id(ElementId::Name(format!("inline-{salt}-tip-{li}-{k}").into()))
                                .size(px(*sz))
                                .opacity(0.4)
                                .hover(|s| s.opacity(1.))
                                .tooltip(move |w, cx| crate::kit::tooltip(tip.text())(w, cx))
                                .child(pic)
                                .into_any_element(),
                            None if named => {
                                let alt = alt.clone();
                                div()
                                    .id(ElementId::Name(format!("inline-{salt}-emoji-{li}-{k}").into()))
                                    .size(px(*sz))
                                    .tooltip(crate::kit::tooltip_lazy(move || crate::emoji::hover_name(&alt).unwrap_or_default()))
                                    .child(pic)
                                    .into_any_element()
                            }
                            None => pic.into_any_element(),
                        };
                        let origin = bounds.origin + point(px(p.x), px(line.baseline - line.sink + drop - sz));
                        if named && self.on_click.is_some() && !self.inert_people {
                            hits.push((
                                window.insert_hitbox(Bounds::new(origin, size(px(*sz), px(*sz))), HitboxBehavior::Normal),
                                Target::Emoji(alt.clone()),
                            ));
                        }
                        if let Some(c) = clearing {
                            el = div().size(px(*sz)).opacity(c).child(el).into_any_element();
                        }
                        el.prepaint_as_root(
                            origin,
                            size(px(*sz), px(*sz)).map(Into::into),
                            window,
                            cx,
                        );
                        images.push(el);
                    }
                    Atom::Ring(pct) => {
                        let fill = pct.unwrap_or(5.).max(5.) / 100.;
                        let mut el = crate::attachments::spinner(
                            RING,
                            2.,
                            2.,
                            fill,
                            white_a(0.25),
                            white_a(0.85),
                        );
                        let origin = bounds.origin
                            + point(px(p.x + RING_GAP), px(line.baseline + RING_DROP - RING));
                        el.prepaint_as_root(
                            origin,
                            size(px(RING), px(RING)).map(Into::into),
                            window,
                            cx,
                        );
                        images.push(el);
                    }
                    Atom::Pill(pill) => {
                        let m = metrics(&pill.look, window);
                        let h = pill.look.line_height + 2.;
                        let lead = (pill.look.line_height - (m.ascent + m.descent)) / 2.;
                        let origin = bounds.origin + point(px(p.x), px(line.baseline - m.ascent - lead - 1.));
                        let sz = size(px(p.width), px(h));
                        let live = self.takes(&pill.target);
                        if live {
                            hits.push((
                                window.insert_hitbox(Bounds::new(origin, sz), HitboxBehavior::Normal),
                                pill.target.clone(),
                            ));
                        }
                        let mut el = pill.element(
                            ElementId::Name(format!("inline-{salt}-pill-{li}-{k}").into()),
                            h,
                            live,
                        );
                        el.prepaint_as_root(origin, sz.map(Into::into), window, cx);
                        images.push(el);
                    }
                    Atom::Maths(m) => {
                        let at = bounds.origin + point(px(p.x + p.lead), px(line.baseline));
                        if let Some(target) = m.kind.target("").filter(|t| !matches!(t, Target::Spoiler(_)) && self.takes(t)) {
                            hits.push((window.insert_hitbox(m.bounds(at, m.fit(p.width)), HitboxBehavior::Normal), target));
                        }
                    }
                    Atom::Break | Atom::Gap(_) => {}
                }
                k += 1;
            }
        }
        Prepainted { hits, body, paragraph, lines, images, under }
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Self::RequestLayoutState,
        pre: &mut Prepainted,
        window: &mut Window,
        cx: &mut App,
    ) {
        let _face = gpui::force_text_face(self.arabic);
        let s = laid.borrow();
        if let Some((atom, cell)) = &self.mark {
            let y0 = f32::from(bounds.origin.y);
            let mut hit = s.lines.iter().filter(|l| l.items.iter().any(|p| p.atom == *atom));
            if let Some(first) = hit.next() {
                let last = hit.last().unwrap_or(first);
                cell.set(Some(Mark {
                    top: y0 + first.top,
                    bottom: y0 + last.top + last.height,
                    box_top: y0,
                    box_bottom: f32::from(bounds.bottom()),
                }));
            }
        }
        let mask = window.content_mask().bounds;
        let shown = |line: &Line| {
            let top = bounds.origin.y + px(line.top);
            top + px(line.height) >= mask.top() && top <= mask.bottom()
        };
        for el in &mut pre.under {
            el.paint(window, cx);
        }
        let hot = match &self.hover {
            Some((group, color)) if gpui::group_hovered(group, window, cx) => Some(*color),
            _ => None,
        };
        let action_hot = pre.hits.iter().any(|(h, t)| matches!(t, Target::Action(_)) && h.is_hovered(window));
        if let Some(key) = &self.select
            && let Some(picked) = crate::select::range_in(key, || plain_len(&self.atoms))
        {
            for r in rects(&self.atoms, &s, picked, window) {
                window.paint_quad(fill(Bounds::new(bounds.origin + r.origin, r.size), crate::theme::selection()));
            }
        }
        if let Some((atom, glide, color)) = &self.glide {
            paint_glide(&self.atoms, &s, *atom, glide, *color, bounds, window);
        }
        match self.again {
            Some(d) if d.is_zero() => window.request_animation_frame(),
            Some(d) => gpui::wake_window_in(window, cx, d),
            None => {}
        }
        for line in s.lines.iter().filter(|l| shown(l)) {
            // Boxes first, so text paints over them.
            let mut k = 0;
            while k < line.items.len() {
                let p = &line.items[k];
                if let Atom::Text { look, kind, .. } = &self.atoms[p.atom] {
                    let mut end = k;
                    while end + 1 < line.items.len() && line.items[end + 1].atom == p.atom {
                        end += 1;
                    }
                    let last = &line.items[end];
                    let x0 = p.x;
                    let x1 = last.x + last.lead + last.width + last.tail;
                    let m = metrics(look, window);
                    let boxed = |pad_y: f32| {
                        Bounds::new(
                            bounds.origin + point(px(x0), px(line.baseline - m.ascent - pad_y)),
                            size(px(x1 - x0), px(m.ascent + m.descent + pad_y * 2.)),
                        )
                    };
                    if let Some(bg) = look.bg {
                        window.paint_quad(fill(boxed(1.), bg).corner_radii(Corners::all(px(3.))));
                    }
                    match kind.open() {
                        Kind::Code => {
                            let b = boxed(3.);
                            window.paint_quad(
                                fill(b, crate::theme::ta(crate::theme::ACCENT, 0.05)).corner_radii(Corners::all(px(3.))),
                            );
                            window.paint_quad(
                                outline(b, crate::theme::ta(crate::theme::ACCENT, 0.45), gpui::BorderStyle::Solid)
                                    .corner_radii(Corners::all(px(3.)))
                                    .border_widths(Edges::all(px(1.))),
                            );
                        }
                        Kind::Mention(_) | Kind::Tag(None) => {
                            window.paint_quad(
                                fill(boxed(1.), white_a(0.075)).corner_radii(Corners::all(px(4.))),
                            );
                        }
                        Kind::Tag(Some(color)) => {
                            let tint = crate::theme::c(*color);
                            window.paint_quad(
                                fill(boxed(1.), tint.opacity(0.16)).corner_radii(Corners::all(px(4.))),
                            );
                        }
                        Kind::Time(_) => {
                            window.paint_quad(
                                fill(boxed(0.), white_a(0.09)).corner_radii(Corners::all(px(4.))),
                            );
                        }
                        _ => {}
                    }
                    k = end + 1;
                    continue;
                }
                k += 1;
            }
            for p in &line.items {
                if let Atom::Maths(m) = &self.atoms[p.atom] {
                    // Under a closed spoiler the cover is all there is.
                    if !matches!(veiled(&self.atoms[p.atom]), Some((_, false))) {
                        let at = bounds.origin + point(px(p.x + p.lead), px(line.baseline));
                        let fit = m.fit(p.width);
                        let opacity = veiled(&self.atoms[p.atom])
                            .and_then(|(id, _)| {
                                let open = revealing(self.select.as_ref()?.msg, id)?;
                                let run = veil_runs(&self.atoms, &line.items).into_iter().find(|r| r.id == id)?;
                                let rect = self.veil_box(line, &run, window);
                                let middle = at + point(px(m.width() * fit / 2.), px(0.));
                                Some(open.cleared(Bounds::new(bounds.origin + rect.origin, rect.size), middle))
                            })
                            .unwrap_or(1.);
                        m.paint(at, fit, hot, opacity, window, cx);
                    }
                    continue;
                }
                let Atom::Text { text, look, kind } = &self.atoms[p.atom] else {
                    continue;
                };
                let m = metrics(look, window);
                let lh = look.line_height;
                let top = line.baseline - m.ascent - (lh - (m.ascent + m.descent)) / 2. - look.rise;
                let origin = bounds.origin + point(px(p.x + p.lead), px(top));
                let mirrored: String;
                let piece = if p.mirror {
                    mirrored = text[p.range.clone()].chars().map(|c| unicode_bidi_mirroring::get_mirrored(c).unwrap_or(c)).collect();
                    mirrored.as_str()
                } else {
                    &text[p.range.clone()]
                };
                match kind {
                    Kind::Spoiler { revealed: false, .. } => {}
                    Kind::Spoiler { id, revealed: true, .. } if let Some(open) = self.select.as_ref().and_then(|k| revealing(k.msg, *id)) => {
                        // The words come back sharp from where the cover was pressed, glyph by glyph.
                        let Some(run) = veil_runs(&self.atoms, &line.items).into_iter().find(|r| r.id == *id) else { continue };
                        let rect = self.veil_box(line, &run, window);
                        let rect = Bounds::new(bounds.origin + rect.origin, rect.size);
                        let accent = mix(c(ACCENT), c(0x04110d), 0.2);
                        let shaped = shape(piece, look, look.color, window);
                        let base = point(origin.x, bounds.origin.y + px(line.baseline - look.rise));
                        for run in &shaped.runs {
                            for g in &run.glyphs {
                                let at = base + g.position;
                                let cleared = open.cleared(rect, at);
                                if cleared > 0. && !g.is_emoji {
                                    let color = mix(accent, look.color, cleared).opacity(look.color.a * cleared);
                                    let _ = window.paint_glyph(at, run.font_id, g.id, px(look.size), color);
                                }
                            }
                        }
                    }
                    Kind::Action(_) if action_hot => {
                        let line = shape(piece, look, white_a(0.7), window);
                        let _ = line.paint(origin, px(lh), TextAlign::Left, None, window, cx);
                    }
                    _ => {
                        let line = shape(piece, look, hot.unwrap_or(look.color), window);
                        let _ = line.paint(origin, px(lh), TextAlign::Left, None, window, cx);
                    }
                }
            }
            for run in veil_runs(&self.atoms, &line.items) {
                let open = self.select.as_ref().and_then(|k| revealing(k.msg, run.id));
                if !run.revealed || open.is_some() {
                    self.paint_veil(line, &run, open, bounds, window, cx);
                }
            }
        }
        if let (Some((x, atom)), Some(line)) = (s.ellipsis, s.lines.last()) {
            let look = match &self.atoms[atom] {
                Atom::Text { look, .. } => look.clone(),
                _ => self.base.clone(),
            };
            let m = metrics(&look, window);
            let top = line.baseline - m.ascent - (look.line_height - (m.ascent + m.descent)) / 2.;
            let _ = shape("…", &look, look.color, window).paint(
                bounds.origin + point(px(x), px(top)),
                px(look.line_height),
                TextAlign::Left,
                None,
                window,
                cx,
            );
        }
        for el in &mut pre.images {
            el.paint(window, cx);
        }

        // Before the links, whose pointing hand wins.
        for line in &pre.lines {
            window.set_cursor_style(CursorStyle::IBeam, line);
        }
        if let (Some(key), Some(body)) = (&self.select, &pre.body) {
            take_selection(key.clone(), body.clone(), window);
        }
        #[cfg(target_family = "wasm")]
        offer_native_menu(&pre.hits, pre.paragraph.take().zip(self.select.clone()), window);
        if pre.hits.is_empty() {
            return;
        }
        for (hitbox, target) in &pre.hits {
            let cursor = if matches!(target, Target::Seek(_)) { CursorStyle::IBeam } else { CursorStyle::PointingHand };
            window.set_cursor_style(cursor, hitbox);
        }
        let hits: Rc<Vec<(Hitbox, Target)>> = Rc::new(std::mem::take(&mut pre.hits));
        let Some(on_click) = self.on_click.clone() else {
            return;
        };
        let selectable = self.select.is_some();
        let pressed: Rc<Cell<Option<usize>>> = match id {
            Some(id) => {
                window.with_element_state(id, |state: Option<Rc<Cell<Option<usize>>>>, _| {
                    let state = state.unwrap_or_default();
                    (state.clone(), state)
                })
            }
            None => Rc::default(),
        };
        {
            let (hits, pressed) = (hits.clone(), pressed.clone());
            window.on_mouse_event(move |e: &MouseDownEvent, phase, window, _| {
                if phase.bubble() && e.button == MouseButton::Left {
                    pressed.set(hits.iter().position(|(h, _)| h.is_hovered(window)));
                }
            });
        }
        window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx| {
            if !phase.bubble() || e.button != MouseButton::Left {
                return;
            }
            // The press may have landed in an earlier frame, whose hit areas this one need not have.
            let Some((hitbox, target)) = pressed.take().and_then(|i| hits.get(i)) else { return };
            // A press that ends having selected text was a selection, not a click.
            if hitbox.is_hovered(window) && !(selectable && crate::select::selected()) {
                on_click(target.clone(), window, cx);
            }
        });
    }
}

/// Tells the browser's own menu what a paragraph holds under the pointer: the selection over a
/// selected one, else a link.
#[cfg(target_family = "wasm")]
fn offer_native_menu(hits: &[(Hitbox, Target)], paragraph: Option<(Hitbox, crate::select::Key)>, window: &mut Window) {
    let links: Vec<(Hitbox, SharedString)> = hits
        .iter()
        .filter_map(|(h, target)| match target {
            Target::Link(url) => Some((h.clone(), url.clone())),
            _ => None,
        })
        .collect();
    if links.is_empty() && paragraph.is_none() {
        return;
    }
    window.on_mouse_event(move |e: &MouseDownEvent, phase, window, _| {
        if !phase.bubble() || e.button != crate::nativemenu::PROBE {
            return;
        }
        let selected = paragraph.as_ref().filter(|(h, key)| h.is_hovered(window) && crate::select::range_in(key, || usize::MAX).is_some());
        if let Some(text) = selected.and_then(|_| crate::select::text()) {
            return crate::nativemenu::offer(crate::nativemenu::Under::Text(text));
        }
        if let Some((_, url)) = links.iter().find(|(h, _)| h.is_hovered(window)) {
            crate::nativemenu::offer(crate::nativemenu::Under::Link(url.to_string()));
        }
    });
}

/// The presses and drags of a paragraph selected on its own; the message list runs its own.
fn take_selection(key: crate::select::Key, body: Hitbox, window: &mut Window) {
    let view = window.current_view();
    if crate::touchsel::touch() {
        let (key, body) = (key.clone(), body.clone());
        window.on_mouse_event(move |e: &gpui::LongPressEvent, phase, window, cx| {
            if phase.bubble() && e.phase == gpui::TouchPhase::Started && body.is_hovered(window) && crate::select::select_alone(&key) {
                window.prevent_default();
                cx.stop_propagation();
                cx.notify(view);
            }
        });
    }
    // Set first, so a link's pointing hand wins over it.
    window.set_cursor_style(CursorStyle::IBeam, &body);
    window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
        if e.button != MouseButton::Left {
            return;
        }
        // A press elsewhere may be stopped before it bubbles here, so it is seen on the way down.
        let changed = match (body.is_hovered(window), phase.bubble()) {
            (true, true) => crate::select::press_alone(&key, e.position, e.click_count, window),
            // The bar over a finger's selection is not elsewhere.
            (false, false) if !crate::touchsel::covers(crate::select::ALONE_BAR, e.position) => crate::select::dismiss(&key),
            _ => false,
        };
        if changed {
            cx.notify(view);
        }
    });
    window.on_hover_change(move |e, phase, window, cx| {
        if phase.bubble() && crate::select::dragging() {
            if e.pressed_button != Some(MouseButton::Left) {
                crate::select::release();
            } else if crate::select::drag(e.position, window) {
                cx.notify(view);
            }
        }
    });
    window.on_mouse_event(|e: &MouseUpEvent, phase, _, _| {
        if phase.bubble() && e.button == MouseButton::Left {
            crate::select::release();
        }
    });
}

/// How far the glide reaches past each side of its word, and its height, in ems.
const GLIDE_PAD: f32 = 0.16;
const GLIDE_H: f32 = 1.3;
const GLIDE_RADIUS: f32 = 0.34;

fn paint_glide(
    atoms: &[Atom],
    s: &Laid,
    atom: Option<usize>,
    glide: &RefCell<crate::spring::Glide>,
    color: Hsla,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let aim = atom.and_then(|a| {
        let Atom::Text { look, .. } = atoms.get(a)? else {
            return None;
        };
        let line = s.lines.iter().find(|l| l.items.iter().any(|p| p.atom == a))?;
        let (x0, x1) = line
            .items
            .iter()
            .filter(|p| p.atom == a)
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(x0, x1), p| (x0.min(p.x), x1.max(p.x + p.lead + p.width + p.tail)));
        let m = metrics(look, window);
        let mid = line.baseline - look.rise - (m.ascent - m.descent) / 2.;
        let em = look.size;
        Some((em, [x0 - em * GLIDE_PAD, x1 + em * GLIDE_PAD, mid - em * GLIDE_H / 2.]))
    });
    let mut g = glide.borrow_mut();
    if let Some((em, _)) = aim {
        g.em = em;
    }
    g.aim(aim.map(|(_, b)| b));
    if g.advance(web_time::Instant::now()) {
        window.request_animation_frame();
    }
    let shown = g.shown();
    let (x, y, w) = g.rect();
    if shown > 0.001 && w > 0. {
        let em = g.em;
        window.paint_quad(
            fill(Bounds::new(bounds.origin + point(px(x), px(y)), size(px(w), px(em * GLIDE_H))), color.opacity(shown))
                .corner_radii(Corners::all(px(em * GLIDE_RADIUS))),
        );
    }
}

thread_local!(static REVEALS: RefCell<std::collections::HashMap<(u64, u32), (web_time::Instant, gpui::Point<Pixels>)>> = RefCell::default());

/// A spoiler just pressed open at `at` in message `msg`: its cover clears outwards from there.
pub fn reveal(msg: &str, id: u32, at: gpui::Point<Pixels>) {
    REVEALS.with_borrow_mut(|r| {
        r.retain(|_, (since, _)| since.elapsed().as_secs_f32() < 1.);
        r.insert((crate::select::msg_hash(msg), id), (web_time::Instant::now(), at));
    });
}

#[derive(Clone, Copy)]
struct Clearing {
    /// How far through, 0 to 1.
    t: f32,
    from: gpui::Point<Pixels>,
}

impl Clearing {
    /// How revealed `point` of the cover over `rect` is: a soft edge running out from the press.
    fn cleared(&self, rect: Bounds<Pixels>, point: gpui::Point<Pixels>) -> f32 {
        const EDGE: f32 = 70.;
        let away = |p: gpui::Point<Pixels>| f32::from(p.x - self.from.x).hypot(f32::from(p.y - self.from.y));
        let far = [rect.origin, rect.top_right(), rect.bottom_left(), rect.bottom_right()].map(away).into_iter().fold(0., f32::max);
        let e = 1. - (1. - self.t).powi(3);
        ((e * (far + EDGE) - away(point)) / EDGE).clamp(0., 1.)
    }
}

/// How far a spoiler's reveal has run, while it runs.
fn revealing(msg: u64, id: u32) -> Option<Clearing> {
    let (since, from) = REVEALS.with_borrow(|r| r.get(&(msg, id)).copied())?;
    let t = since.elapsed().as_secs_f32() / crate::veil::REVEAL;
    (t < 1.).then_some(Clearing { t, from })
}

/// The spoiler an atom lies under, and whether it is open.
fn veiled(a: &Atom) -> Option<(u32, bool)> {
    match a {
        Atom::Text { kind: Kind::Spoiler { id, revealed, .. }, .. } => Some((*id, *revealed)),
        Atom::Image { veil, .. } => *veil,
        Atom::Maths(m) => match m.kind {
            Kind::Spoiler { id, revealed, .. } => Some((id, revealed)),
            _ => None,
        },
        _ => None,
    }
}

/// The pieces of one spoiler side by side on a line.
struct VeilRun {
    items: Range<usize>,
    id: u32,
    revealed: bool,
}

fn veil_runs(atoms: &[Atom], items: &[Placed]) -> Vec<VeilRun> {
    let mut runs: Vec<VeilRun> = Vec::new();
    for (k, p) in items.iter().enumerate() {
        let Some((id, revealed)) = veiled(&atoms[p.atom]) else { continue };
        match runs.last_mut() {
            Some(r) if r.id == id && r.items.end == k => r.items.end = k + 1,
            _ => runs.push(VeilRun { items: k..k + 1, id, revealed }),
        }
    }
    runs
}

impl Inline {
    /// The text look a spoiler run is measured by: its own words', or the block's.
    fn veil_look<'a>(&'a self, line: &Line, run: &VeilRun) -> &'a Look {
        line.items[run.items.clone()]
            .iter()
            .find_map(|p| match &self.atoms[p.atom] {
                Atom::Text { look, .. } => Some(look),
                _ => None,
            })
            .unwrap_or(&self.base)
    }

    /// The box a spoiler run covers, from the block's top left. Right-to-left runs place
    /// their pieces out of order.
    fn veil_box(&self, line: &Line, run: &VeilRun, window: &Window) -> Bounds<Pixels> {
        let m = metrics(self.veil_look(line, run), window);
        let (x0, x1) = line.items[run.items.clone()]
            .iter()
            .fold((f32::MAX, f32::MIN), |(x0, x1), p| (x0.min(p.x), x1.max(p.x + p.lead + p.width + p.tail)));
        let (mut top, mut bottom) = (line.baseline - m.ascent - 2., line.baseline + m.descent + 2.);
        for p in &line.items[run.items.clone()] {
            match &self.atoms[p.atom] {
                Atom::Image { size, drop, .. } => {
                    let at = line.baseline - line.sink + drop - size;
                    (top, bottom) = (top.min(at), bottom.max(at + size));
                }
                Atom::Maths(m) => {
                    let (a, b) = m.extent(m.fit(p.width));
                    (top, bottom) = (top.min(line.baseline - a), bottom.max(line.baseline + b));
                }
                _ => {}
            }
        }
        Bounds::new(point(px(x0), px(top)), size(px(x1 - x0), px(bottom - top)))
    }

    fn paint_veil(&self, line: &Line, run: &VeilRun, open: Option<Clearing>, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        use std::hash::{Hash, Hasher};
        let rect = self.veil_box(line, run, window);
        let font = self.veil_look(line, run).size;
        let top = f32::from(rect.origin.y);
        let left = f32::from(rect.origin.x);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (f32::from(rect.size.width).to_bits(), f32::from(rect.size.height).to_bits()).hash(&mut h);
        let mut pictures = Vec::new();
        for p in &line.items[run.items.clone()] {
            ((p.x - left).to_bits(), p.lead.to_bits()).hash(&mut h);
            match &self.atoms[p.atom] {
                Atom::Text { text, look, .. } => {
                    (&text[p.range.clone()], look.size.to_bits(), look.font()).hash(&mut h);
                }
                Atom::Image { src, size, drop, .. } => {
                    let image = window.image_pixels(src, cx);
                    (image.as_ref().map(|i| i.id.0), size.to_bits()).hash(&mut h);
                    if let Some(image) = image {
                        let y = line.baseline - line.sink + drop - size - top;
                        pictures.push(crate::veil::Piece::Picture { image, x: p.x - left, y, size: *size });
                    }
                }
                Atom::Maths(_) => p.width.to_bits().hash(&mut h),
                _ => {}
            }
        }
        let key = h.finish();
        let build = |window: &Window| {
            // Dust for a formula is that of stand-in letters as wide as it, never its own shapes.
            let look = self.veil_look(line, run);
            let filler: Vec<(String, f32)> = line.items[run.items.clone()]
                .iter()
                .filter(|p| matches!(self.atoms[p.atom], Atom::Maths(_)))
                .map(|p| {
                    let letters = (p.width / (look.size * 0.5)).round().clamp(1., 200.) as usize;
                    (crate::veil::STAND_INS.chars().cycle().skip(p.atom % 11).take(letters).collect(), p.x + p.lead - left)
                })
                .collect();
            let words: Vec<_> = line.items[run.items.clone()]
                .iter()
                .filter_map(|p| match &self.atoms[p.atom] {
                    Atom::Text { text, look, .. } => {
                        let text = &text[p.range.clone()];
                        Some((shape(text, look, look.color, window), text, look, p.x + p.lead - left, line.baseline - look.rise - top))
                    }
                    _ => None,
                })
                .collect();
            let filled: Vec<_> = filler.iter().map(|(text, x)| (shape(text, look, look.color, window), text, *x, line.baseline - top)).collect();
            let mut pieces = pictures;
            pieces.extend(words.iter().map(|(line, text, look, x, baseline)| {
                let stand_ins = shape(crate::veil::STAND_INS, look, look.color, window);
                crate::veil::Piece::Text { line, text, stand_ins, x: *x, baseline: *baseline, size: look.size }
            }));
            pieces.extend(filled.iter().map(|(line, text, x, baseline)| {
                let stand_ins = shape(crate::veil::STAND_INS, look, look.color, window);
                crate::veil::Piece::Text { line, text, stand_ins, x: *x, baseline: *baseline, size: look.size }
            }));
            crate::veil::Layers::new(f32::from(rect.size.width), f32::from(rect.size.height), font, &pieces, window)
        };
        let at = bounds.origin + rect.origin;
        match open {
            None => crate::veil::paint(key, at, build, window),
            Some(open) => {
                window.request_animation_frame();
                let area = Bounds::new(at, rect.size);
                crate::veil::paint_clearing(key, at, build, &|x, y| open.cleared(area, at + point(px(x), px(y))), window);
            }
        }
    }
}

fn mix(a: Hsla, b: Hsla, t: f32) -> Hsla {
    let (a, b) = (a.to_rgb(), b.to_rgb());
    gpui::Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: 1.,
    }
    .into()
}

/// Plain text with its emoji drawn as twemoji at `emoji` px, on one line cut with `…`.
pub fn emoji_line(text: &str, look: Look, emoji: f32, drop: f32) -> Inline {
    let text = &*crate::emoji::plain_text_symbols(text);
    let mut atoms = Vec::new();
    let mut run = String::new();
    for g in unicode_segmentation::UnicodeSegmentation::graphemes(text, true) {
        match crate::emoji::twemoji(g) {
            Some(src) => {
                if !run.is_empty() {
                    atoms.push(Atom::Text {
                        text: std::mem::take(&mut run).into(),
                        look: look.clone(),
                        kind: Kind::Plain,
                    });
                }
                atoms.push(Atom::Image {
                    src: src.into(),
                    size: emoji,
                    drop,
                    tip: None,
                    alt: g.to_string().into(),
                    emoji: false, veil: None,
                });
            }
            None => run.push_str(g),
        }
    }
    if !run.is_empty() {
        atoms.push(Atom::Text {
            text: run.into(),
            look: look.clone(),
            kind: Kind::Plain,
        });
    }
    inline(atoms, look).single_line()
}

/// Bidi embedding levels for every byte of a block, each paragraph resolved at level 0 as a
/// page without `dir` lays it out, or, while the UI reads right to left, at the level its first
/// letter sets (`dir="auto"`). Boxes (emoji, pills) stand in as U+FFFC.
struct Bidi {
    starts: Vec<usize>,
    levels: Vec<u8>,
    /// Byte ranges of the paragraphs that read right to left.
    rtl: Vec<Range<usize>>,
}

impl Bidi {
    fn para_level(&self, at: usize) -> u8 {
        self.rtl.iter().any(|r| r.contains(&at)) as u8
    }
}

/// `None` when nothing in the paragraph runs right to left, which leaves its lines as laid.
fn bidi(atoms: &[Atom], ltr: bool) -> Option<Bidi> {
    let mut text = String::new();
    let mut starts = Vec::with_capacity(atoms.len());
    for a in atoms {
        starts.push(text.len());
        match a {
            Atom::Text { text: t, .. } => text.push_str(t),
            Atom::Break => text.push('\n'),
            Atom::Gap(_) => {}
            // A formula reads left to right wherever it sits.
            Atom::Maths(_) => text.push('a'),
            _ => text.push('\u{FFFC}'),
        }
    }
    if !has_rtl(&text) {
        return None;
    }
    let base = ltr.then(unicode_bidi::Level::ltr);
    let info = unicode_bidi::BidiInfo::new(&text, base);
    let rtl = info.paragraphs.iter().filter(|p| p.level.is_rtl()).map(|p| p.range.clone()).collect();
    Some(Bidi { starts, levels: info.levels.iter().map(|l| l.number()).collect(), rtl })
}

/// A line's pieces cut where their level changes, and spaces apart from words, so each cut
/// shapes in one direction. Returns (index into `line`, byte range, level) in logical order,
/// or `None` when the whole line sits at level 0.
fn bidi_cuts(line: &[Placed], atoms: &[Atom], b: &Bidi) -> Option<Vec<(usize, Range<usize>, u8)>> {
    let level = |atom: usize, at: usize| b.levels.get(b.starts[atom] + at).copied().unwrap_or(0);
    let mut out = Vec::with_capacity(line.len());
    let mut any = false;
    for (i, p) in line.iter().enumerate() {
        let Atom::Text { text, .. } = &atoms[p.atom] else {
            let l = level(p.atom, 0);
            any |= l > 0;
            out.push((i, p.range.clone(), l));
            continue;
        };
        let piece = &text[p.range.clone()];
        if piece.char_indices().all(|(k, _)| level(p.atom, p.range.start + k) == 0) {
            out.push((i, p.range.clone(), 0));
            continue;
        }
        any = true;
        let mut last: Option<(u8, bool)> = None;
        for (k, ch) in piece.char_indices() {
            let at = p.range.start + k;
            let key = (level(p.atom, at), ch.is_whitespace());
            match out.last_mut() {
                Some((j, r, _)) if *j == i && last == Some(key) => r.end = at + ch.len_utf8(),
                _ => out.push((i, at..at + ch.len_utf8(), key.0)),
            }
            last = Some(key);
        }
    }
    if !any {
        return None;
    }
    // L1: spaces ending the line take the paragraph's level.
    let para = line.first().map_or(0, |p| b.para_level(b.starts[p.atom] + p.range.start));
    for (i, r, l) in out.iter_mut().rev() {
        match &atoms[line[*i].atom] {
            Atom::Text { text, .. } if text[r.clone()].chars().all(char::is_whitespace) => *l = para,
            _ => break,
        }
    }
    Some(out)
}

/// L2: from the highest level down to the lowest odd one, each run at that level or above
/// reverses.
pub(crate) fn visual_order(levels: &[u8]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..levels.len()).collect();
    let (Some(&max), Some(&min)) = (levels.iter().max(), levels.iter().min()) else {
        return order;
    };
    let lowest_odd = if min % 2 == 1 { min } else { min + 1 };
    for lvl in (lowest_odd..=max).rev() {
        let mut i = 0;
        while i < order.len() {
            if levels[order[i]] < lvl {
                i += 1;
                continue;
            }
            let mut j = i;
            while j < order.len() && levels[order[j]] >= lvl {
                j += 1;
            }
            order[i..j].reverse();
            i = j;
        }
    }
    order
}

/// A line in visual order: pieces cut by level, measured, reversed run by run, then laid
/// from the line's start.
fn reorder(line: &mut Vec<Placed>, atoms: &[Atom], b: &Bidi, window: &Window) {
    let Some(cuts) = bidi_cuts(line, atoms, b) else {
        return;
    };
    let start = line.first().map_or(0., |p| p.x);
    let levels: Vec<u8> = cuts.iter().map(|c| c.2).collect();
    let mut units: Vec<Placed> = Vec::with_capacity(cuts.len());
    for (k, (i, range, level)) in cuts.iter().enumerate() {
        let p = &line[*i];
        let first = k == 0 || cuts[k - 1].0 != *i;
        let last = k + 1 == cuts.len() || cuts[k + 1].0 != *i;
        let (width, mirror) = match &atoms[p.atom] {
            Atom::Text { text, look, .. } => {
                let piece = &text[range.clone()];
                let mirror = level % 2 == 1 && !has_rtl(piece) && piece.chars().any(unicode_bidi_mirroring::is_mirroring);
                let width = if first && last { p.width } else { f32::from(shape(piece, look, look.color, window).width) };
                (width, mirror)
            }
            _ => (p.width, false),
        };
        units.push(Placed {
            atom: p.atom,
            range: range.clone(),
            x: 0.,
            width,
            lead: if first { p.lead } else { 0. },
            tail: if last { p.tail } else { 0. },
            mirror,
        });
    }
    let mut slots: Vec<Option<Placed>> = units.into_iter().map(Some).collect();
    let mut x = start;
    *line = visual_order(&levels)
        .into_iter()
        .filter_map(|k| slots[k].take())
        .map(|mut p| {
            p.x = x;
            x += p.lead + p.width + p.tail;
            p
        })
        .collect();
}

/// How much of the paragraph's plain text an atom stands for.
fn atom_len(a: &Atom) -> usize {
    match a {
        Atom::Text { text, .. } => text.len(),
        Atom::Image { alt, .. } => alt.len(),
        Atom::Maths(m) => m.alt.len(),
        Atom::Pill(p) => p.parts.iter().map(|p| if let Part::Text { text, .. } = p { text.len() } else { 0 }).sum(),
        Atom::Break => 1,
        Atom::Gap(_) | Atom::Ring(_) => 0,
    }
}

fn plain_len(atoms: &[Atom]) -> usize {
    atoms.iter().map(atom_len).sum()
}

fn starts(atoms: &[Atom]) -> Vec<usize> {
    let mut at = 0;
    atoms
        .iter()
        .map(|a| {
            let s = at;
            at += atom_len(a);
            s
        })
        .collect()
}

/// A paragraph as plain text: an emoji as itself, a pill as its words, a break as a newline.
pub(crate) fn plain(atoms: &[Atom]) -> String {
    let mut out = String::with_capacity(plain_len(atoms));
    for a in atoms {
        match a {
            Atom::Text { text, .. } => out.push_str(text),
            Atom::Image { alt, .. } => out.push_str(alt),
            Atom::Maths(m) => out.push_str(&m.alt),
            Atom::Pill(p) => {
                for part in &p.parts {
                    if let Part::Text { text, .. } = part {
                        out.push_str(text);
                    }
                }
            }
            Atom::Break => out.push('\n'),
            Atom::Gap(_) | Atom::Ring(_) => {}
        }
    }
    out
}

/// [`plain`] without the translation pill that trails a bio.
pub(crate) fn plain_body(atoms: &[Atom]) -> String {
    let tag = |a: &Atom| matches!(a, Atom::Pill(p) if matches!(&p.target, Target::Action(t) if t.starts_with(crate::translation::ACTION)));
    let end = atoms.iter().position(tag).unwrap_or(atoms.len());
    let mut out = plain(&atoms[..end]);
    out.truncate(out.trim_end().len());
    out
}

/// The plain-text offset nearest `local`, a point in the paragraph's own space.
pub(crate) fn hit(atoms: &[Atom], laid: &Laid, local: gpui::Point<Pixels>, window: &Window) -> usize {
    let _face = gpui::force_text_face(needs_arabic_face(atoms));
    let (Some(first), Some(last)) = (laid.lines.first(), laid.lines.last()) else { return 0 };
    let (x, y) = (f32::from(local.x), f32::from(local.y));
    if y < first.top {
        return 0;
    }
    if y >= last.top + last.height {
        return plain_len(atoms);
    }
    let starts = starts(atoms);
    let line = laid.lines.iter().find(|l| y < l.top + l.height).unwrap_or(last);
    for (n, p) in line.items.iter().enumerate() {
        let right = p.x + p.lead + p.width + p.tail;
        if x >= right && n + 1 < line.items.len() {
            continue;
        }
        return match &atoms[p.atom] {
            Atom::Text { text, look, .. } => {
                let shaped = shape(&text[p.range.clone()], look, look.color, window);
                starts[p.atom] + p.range.start + shaped.closest_index_for_x(px(x - p.x - p.lead))
            }
            a => starts[p.atom] + if x < (p.x + right) / 2. { 0 } else { atom_len(a) },
        };
    }
    // An empty line (a break alone): where the next one starts.
    let next = laid.lines.iter().skip_while(|l| !std::ptr::eq(*l, line)).skip(1).find_map(|l| l.items.first());
    next.map_or(plain_len(atoms), |p| starts[p.atom] + p.range.start)
}

/// Where the plain-text span `picked` is drawn, in the paragraph's own space: one box per line,
/// so neighbouring pieces' translucent fills don't overlap into seams.
pub(crate) fn rects(atoms: &[Atom], laid: &Laid, picked: Range<usize>, window: &Window) -> Vec<Bounds<Pixels>> {
    let _face = gpui::force_text_face(needs_arabic_face(atoms));
    let starts = starts(atoms);
    let mut out = Vec::new();
    for line in &laid.lines {
        let mut span: Option<(f32, f32)> = None;
        for p in &line.items {
            let (a0, a1) = match &atoms[p.atom] {
                Atom::Text { .. } => (starts[p.atom] + p.range.start, starts[p.atom] + p.range.end),
                // A formula's later runs light up with its first.
                Atom::Maths(m) if !m.first() => (starts[p.atom].saturating_sub(1), starts[p.atom]),
                a => (starts[p.atom], starts[p.atom] + atom_len(a)),
            };
            let (lo, hi) = (picked.start.max(a0), picked.end.min(a1));
            if lo >= hi {
                continue;
            }
            let (x0, x1) = match &atoms[p.atom] {
                Atom::Text { text, look, .. } => {
                    let shaped = shape(&text[p.range.clone()], look, look.color, window);
                    let base = p.x + p.lead;
                    (base + f32::from(shaped.x_for_index(lo - a0)), base + f32::from(shaped.x_for_index(hi - a0)))
                }
                _ => (p.x, p.x + p.lead + p.width + p.tail),
            };
            if x1 > x0 {
                span = Some(span.map_or((x0, x1), |(a, b)| (a.min(x0), b.max(x1))));
            }
        }
        if let Some((x0, x1)) = span {
            out.push(Bounds::new(point(px(x0), px(line.top)), size(px(x1 - x0), px(line.height))));
        }
    }
    out
}

#[cfg(test)]
mod rtl_tests {
    use super::*;

    /// The pieces of one line of `text`, cut after each space as the line breaker does, in
    /// the order they are drawn left to right.
    fn order(text: &str) -> Vec<String> {
        let atoms = vec![Atom::Text { text: text.to_string().into(), look: Look::new("Rubik", 15., 21., gpui::white()), kind: Kind::Plain }]; // i18n-exempt: font name
        let mut cuts = vec![0];
        cuts.extend(text.match_indices(' ').map(|(i, _)| i + 1));
        cuts.push(text.len());
        cuts.dedup();
        let line: Vec<Placed> =
            cuts.windows(2).map(|w| Placed { atom: 0, range: w[0]..w[1], x: 0., width: 10., lead: 0., tail: 0., mirror: false }).collect();
        let Some(b) = bidi(&atoms, true) else {
            return line.iter().map(|p| text[p.range.clone()].to_string()).collect();
        };
        let Some(cuts) = bidi_cuts(&line, &atoms, &b) else {
            return line.iter().map(|p| text[p.range.clone()].to_string()).collect();
        };
        let levels: Vec<u8> = cuts.iter().map(|c| c.2).collect();
        visual_order(&levels).into_iter().map(|k| text[cuts[k].1.clone()].to_string()).collect()
    }

    #[test]
    fn a_right_to_left_line_reads_right_to_left() {
        assert_eq!(order("שלום עולם יפה").concat(), "יפה עולם שלום");
    }

    #[test]
    fn mixed_lines_reverse_only_the_right_to_left_run() {
        assert_eq!(order("hi שלום עולם there").concat(), "hi עולם שלום there"); // i18n-exempt: fixture
        assert_eq!(order("just english words").concat(), "just english words"); // i18n-exempt: fixture
    }

    #[test]
    fn numbers_between_right_to_left_words_stay_in_the_run() {
        assert_eq!(order("שלום 42 עולם").concat(), "עולם 42 שלום");
    }

    #[test]
    fn punctuation_before_english_stays_after_the_hebrew() {
        // UAX #9 N1/N2: "!" between Hebrew and English takes the paragraph's direction.
        assert_eq!(order("שלום עולם! Hello world.").concat(), "עולם שלום! Hello world."); // i18n-exempt: fixture
        assert_eq!(order("Meet at בית הספר at 5pm.").concat(), "Meet at הספר בית at 5pm."); // i18n-exempt: fixture
    }

    #[test]
    fn a_wrapped_lines_end_space_takes_the_paragraph_level() {
        let atoms = vec![Atom::Text { text: "שלום עולם".into(), look: Look::new("Rubik", 15., 21., gpui::white()), kind: Kind::Plain }]; // i18n-exempt: font name
        let b = bidi(&atoms, true).unwrap();
        let line = vec![Placed { atom: 0, range: 0..9, x: 0., width: 10., lead: 0., tail: 0., mirror: false }];
        let cuts = bidi_cuts(&line, &atoms, &b).unwrap();
        assert_eq!(cuts.iter().map(|c| c.2).collect::<Vec<_>>(), vec![1, 0]);
    }

    #[test]
    fn levels_reverse_from_the_highest_down() {
        assert_eq!(visual_order(&[0, 1, 2, 2, 1, 0]), vec![0, 4, 2, 3, 1, 5]);
        assert_eq!(visual_order(&[1, 1, 1]), vec![2, 1, 0]);
    }

    #[cfg(target_os = "linux")]
    fn platform_text() -> std::sync::Arc<dyn gpui::PlatformTextSystem> {
        std::sync::Arc::new(gpui_wgpu::CosmicTextSystem::new("Rubik")) // i18n-exempt: font name
    }

    #[cfg(target_os = "macos")]
    fn platform_text() -> std::sync::Arc<dyn gpui::PlatformTextSystem> {
        std::sync::Arc::new(gpui_apple::AppleTextSystem::new())
    }

    #[cfg(target_os = "windows")]
    fn platform_text() -> std::sync::Arc<dyn gpui::PlatformTextSystem> {
        gpui_windows::text_system().expect("DirectWrite")
    }

    /// Each OS's shaper sets a Hebrew word inside an English line right to left, between the
    /// words around it, with the glyphs of every run in left-to-right order.
    #[test]
    fn the_platform_shaper_orders_a_right_to_left_run() {
        let ts = platform_text();
        ts.add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Rubik-Regular.ttf"))]).unwrap();
        let id = ts.font_id(&gpui::font("Rubik")).unwrap(); // i18n-exempt: font name
        let text = "ab \u{5d0}\u{5d1}\u{5d2} cd";
        let line = ts.layout_line(text, px(16.), &[gpui::FontRun { len: text.len(), font_id: id }]);
        let glyphs: Vec<_> = line.runs.iter().flat_map(|r| r.glyphs.iter()).collect();
        let x = |i: usize| glyphs.iter().find(|g| g.index == i).map(|g| f32::from(g.position.x)).unwrap_or_else(|| panic!("no glyph at {i}: {glyphs:?}"));
        let order = [x(0), x(1), x(7), x(5), x(3), x(10), x(11)];
        assert!(order.windows(2).all(|w| w[0] < w[1]), "a b \u{5d2} \u{5d1} \u{5d0} c d at {order:?}");
        for run in &line.runs {
            assert!(run.glyphs.windows(2).all(|w| w[0].position.x <= w[1].position.x), "a run out of order: {:?}", run.glyphs);
        }
        assert!(f32::from(line.width) >= x(11), "width {:?} short of the last glyph", line.width);
    }

    /// Every bundled Rubik draws Vietnamese and the other accented Latin alphabets itself, typed
    /// composed or with combining marks, so no word mixes two fonts.
    #[test]
    fn rubik_draws_accented_latin_without_falling_back() {
        let ts = platform_text();
        ts.add_fonts(crate::assets::fonts()).unwrap();
        let text = "\
            aáàảãạăắằẳẵặâấầẩẫậbcdđeéèẻẽẹêếềểễệiíìỉĩịoóòỏõọôốồổỗộơớờởỡợuúùủũụưứừửữựyýỳỷỹỵ\
            AÁÀẢÃẠĂẮẰẲẴẶÂẤẦẨẪẬĐÉÈẺẼẸÊẾỀỂỄỆÍÌỈĨỊÓÒỎÕỌÔỐỒỔỖỘƠỚỜỞỠỢÚÙỦŨỤƯỨỪỬỮỰÝỲỶỸỴ₫ \
            əƏɔƆ ẹọṣẸỌṢịụṅỊỤṄ ǎǐǒǔǖǘǚǜ ṛṇṭḍṣḥṃ ẽỹ";
        // e + circumflex + acute, o + horn + dot below, u + horn + hook above, a + breve + grave.
        let decomposed = "e\u{302}\u{301} o\u{31b}\u{323} u\u{31b}\u{309} a\u{306}\u{300}";
        let composed = "\u{1ebf} \u{1ee3} \u{1eed} \u{1eb1}";
        // Yoruba's toned dotted vowels have no composed letter: the tone must sit over the vowel.
        let stacked = "\u{1ecd}\u{300}\u{1eb9}\u{301}";
        for weight in [300., 400., 500., 600., 700., 800.] {
            for italic in [false, true] {
                let mut font = gpui::font("Rubik"); // i18n-exempt: font name
                font.weight = gpui::FontWeight(weight);
                if italic {
                    font = font.italic();
                }
                let id = ts.font_id(&font).unwrap();
                let shape = |text: &str| ts.layout_line(text, px(16.), &[gpui::FontRun { len: text.len(), font_id: id }]);
                // A mark the shaper offsets has to be drawn there, over its vowel rather than after it.
                for toned in ["\u{1ecd}\u{300}", "\u{1eb9}\u{301}"] {
                    let line = shape(toned);
                    let glyphs: Vec<_> = line.runs.iter().flat_map(|r| r.glyphs.iter()).collect();
                    assert!(glyphs.iter().all(|g| g.position.x < line.width - px(3.)), "tone drawn after its vowel: {glyphs:?} in {:?}", line.width);
                }
                // On a capital the mark has to rise: up is negative y.
                for toned in ["\u{1eb8}\u{300}", "\u{1ecc}\u{301}"] {
                    let line = shape(toned);
                    let ys: Vec<f32> = line.runs.iter().flat_map(|r| r.glyphs.iter()).map(|g| f32::from(g.position.y)).collect();
                    assert!(ys.iter().any(|y| *y < -1.) && ys.iter().all(|y| *y < 0.5), "weight {weight} italic {italic}: tone not raised over {toned}: {ys:?}");
                }
                // Two weights can share a face, which the shaper names by its first id.
                let face = shape("a").runs[0].font_id;
                for text in [text, decomposed, composed, stacked] {
                    for run in &shape(text).runs {
                        let from: Vec<usize> = run.glyphs.iter().map(|g| g.index).collect();
                        assert_eq!(run.font_id, face, "weight {weight} italic {italic}: fallback for bytes {from:?} of {text}");
                    }
                }
                let (a, b) = (shape(decomposed).width, shape(composed).width);
                assert!((f32::from(a) - f32::from(b)).abs() < 1., "combining marks set {a:?}, composed letters {b:?}");
            }
        }
    }

    #[test]
    fn the_platform_shaper_reads_a_hebrew_first_line_right_to_left() {
        let _ = env_logger::builder().is_test(true).try_init();
        let ts = platform_text();
        ts.add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Rubik-Regular.ttf"))]).unwrap();
        let id = ts.font_id(&gpui::font("Rubik")).unwrap(); // i18n-exempt: font name
        let text = "\u{5d0}\u{5d1} ab \u{5d2}\u{5d3}";
        let line = ts.layout_line(text, px(16.), &[gpui::FontRun { len: text.len(), font_id: id }]);
        let glyphs: Vec<_> = line.runs.iter().flat_map(|r| r.glyphs.iter()).collect();
        let x = |i: usize| glyphs.iter().find(|g| g.index == i).map(|g| f32::from(g.position.x)).unwrap_or_else(|| panic!("no glyph at {i}: {glyphs:?}"));
        let order = [x(10), x(8), x(5), x(6), x(2), x(0)];
        assert!(order.windows(2).all(|w| w[0] < w[1]), "\u{5d3} \u{5d2} a b \u{5d1} \u{5d0} at {order:?}");
        assert!(x(10) > -0.5 && f32::from(line.width) >= x(0), "line off its 0..{:?} span: {order:?}", line.width);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod arabic_face_tests {
    use gpui::px;

    /// A line with an Urdu letter sets every Arabic word in one font; Persian stays in Rubik.
    #[test]
    fn arabic_letters_rubik_lacks_move_the_line_to_one_font() {
        let ts: std::sync::Arc<dyn gpui::PlatformTextSystem> =
            std::sync::Arc::new(gpui_wgpu::CosmicTextSystem::new("Rubik")); // i18n-exempt: font name
        ts.add_fonts(crate::assets::fonts()).unwrap();
        gpui::set_text_face(crate::lang::text_face);
        let mut cx = gpui::TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, ts);
        let win = cx.add_empty_window();
        let fonts = |cx: &mut gpui::VisualTestContext, text: &'static str| {
            cx.update(|window, _| {
                let run = gpui::TextRun { len: text.len(), font: gpui::font("Rubik"), color: gpui::white(), background_color: None, underline: None, strikethrough: None }; // i18n-exempt: font name
                let line = window.text_system().shape_line(text.into(), px(16.), &[run], None);
                let mut names: Vec<String> = line
                    .runs
                    .iter()
                    .flat_map(|r| {
                        let family = ["Rubik", "Vector Arabic"].into_iter().find(|f| window.text_system().resolve_font(&gpui::font(*f)) == r.font_id); // i18n-exempt: font names
                        r.glyphs.iter().map(move |g| (family.unwrap_or("another").to_string(), g.index))
                    })
                    .filter(|(_, i)| !text[*i..].starts_with(|c: char| c.is_ascii()))
                    .map(|(family, _)| family)
                    .collect();
                names.sort();
                names.dedup();
                names
            })
        };
        // "How are you, friend" in Urdu, with an English word between.
        assert_eq!(fonts(win, "آپ کیسے ہیں ok دوست پڑھیں"), ["Vector Arabic"]);
        assert_eq!(fonts(win, "سلام دوست، چطوری؟"), ["Rubik"]);
        // A piece of a block that needs the face takes it too.
        let _face = gpui::force_text_face(true);
        assert_eq!(fonts(win, "سلام دوست"), ["Vector Arabic"]);
    }
}

#[cfg(all(test, target_os = "linux"))]
mod emoji_face_tests {
    use gpui::px;

    /// A name with an emoji newer than any system font still draws it, in colour.
    #[test]
    fn new_emoji_are_drawn_from_the_bundled_font() {
        let ts: std::sync::Arc<dyn gpui::PlatformTextSystem> =
            std::sync::Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts("Rubik")); // i18n-exempt: font name
        ts.add_fonts(crate::assets::fonts()).unwrap();
        gpui::set_text_face(crate::lang::text_face);
        let mut cx = gpui::TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, ts);
        let win = cx.add_empty_window();
        for emoji in crate::lang::NEW_EMOJI {
            assert!(crate::emoji::twemoji(&emoji.to_string()).is_some(), "no art for {emoji:?}");
            let text = format!("Soul {emoji} دوست");
            win.update(|window, _| {
                let run = gpui::TextRun { len: text.len(), font: gpui::font("Rubik"), color: gpui::white(), background_color: None, underline: None, strikethrough: None }; // i18n-exempt: font name
                let line = window.text_system().shape_line(text.clone().into(), px(16.), &[run], None);
                let glyphs: Vec<_> = line.runs.iter().flat_map(|r| r.glyphs.iter()).filter(|g| g.index == 5).collect();
                assert!(glyphs.len() == 1 && glyphs[0].id.0 != 0 && glyphs[0].is_emoji, "{emoji:?}: {glyphs:?}");
            });
        }
    }
}

#[cfg(test)]
mod cjk_tests {
    use super::breaks_between;

    #[test]
    fn styled_pieces_join_as_the_text_would_break() {
        assert!(breaks_between("これは", "太字"));
        assert!(breaks_between("今天", "很好"));
        assert!(breaks_between("終わり。", "次"));
        assert!(!breaks_between("太字", "。"));
        assert!(!breaks_between("「", "引用"));
        assert!(!breaks_between("引用", "」です"));
        assert!(!breaks_between("ミーティング", "ー"));
        assert!(!breaks_between("bold", "face"));
        assert!(!breaks_between("word", ","));
        assert!(breaks_between("Vector", "は"));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod huge_tests {
    use super::*;
    use std::time::Instant;

    fn ctx() -> gpui::TestAppContext {
        let ts: std::sync::Arc<dyn gpui::PlatformTextSystem> =
            std::sync::Arc::new(gpui_wgpu::CosmicTextSystem::new("Rubik")); // i18n-exempt: font name
        ts.add_fonts(vec![std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Rubik-Regular.ttf"))]).unwrap();
        gpui::TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, ts)
    }

    fn atoms(text: String) -> Vec<Atom> {
        vec![Atom::Text { text: text.into(), look: Look::new("Rubik", 15., 21., gpui::white()), kind: Kind::Plain }] // i18n-exempt: font name
    }

    /// One unbroken token wraps in time linear in its length.
    #[test]
    fn an_unbroken_token_lays_out_in_linear_time() {
        let mut cx = ctx();
        let win = cx.add_empty_window();
        let mut took = Vec::new();
        for n in [20_000usize, 40_000, 80_000] {
            let text: String = (0..n).map(|i| (b'a' + (i * 7 % 26) as u8) as char).collect();
            let a = atoms(text);
            let base = Look::new("Rubik", 15., 21., gpui::white()); // i18n-exempt: font name
            let t = Instant::now();
            let lines = win.update(|window, _| layout(&a, &base, 400., true, window).lines.len());
            took.push(t.elapsed());
            eprintln!("{n} chars: {} lines in {:?}", lines, t.elapsed());
            assert!(lines > n / 100);
        }
        assert!(took[2] < took[0] * 12, "grows faster than linear: {took:?}");
    }

    /// Scrolling through a megabyte-class message redraws only what shows, at steady cost.
    #[test]
    fn scrolling_a_long_message_draws_at_a_steady_cost() {
        let mut cx = ctx();
        let win = cx.add_empty_window();
        let look = Look::new("Rubik", 15., 21., gpui::white()); // i18n-exempt: font name
        let text: String = (0..60_000).map(|i| if i % 97 == 96 { ' ' } else { (b'a' + (i * 7 % 26) as u8) as char }).collect();
        let long: String = "q".repeat(60_000);
        // i18n-exempt: test case labels
        for (name, text) in [("wrapped words", text), ("one unbroken token", long)] {
            let atoms: Rc<[Atom]> = atoms(text).into();
            let mut ms = Vec::new();
            for frame in 0..40 {
                let t = Instant::now();
                let (a, l) = (atoms.clone(), look.clone());
                win.draw(gpui::point(px(0.), px(-(frame as f32) * 600.)), gpui::size(gpui::AvailableSpace::Definite(px(400.)), gpui::AvailableSpace::MinContent), move |_, _| inline(a, l));
                ms.push(t.elapsed().as_secs_f64() * 1000.);
            }
            let mut rest = ms[1..].to_vec();
            rest.sort_by(|a, b| a.total_cmp(b));
            eprintln!("SCROLL {name}: first frame {:.1} ms, then median {:.2} ms, worst {:.2} ms", ms[0], rest[rest.len() / 2], rest[rest.len() - 1]);
        }
    }

    /// A long paragraph keeps its layout across redraws; a short one is laid out fresh.
    #[test]
    fn a_long_paragraphs_layout_is_kept_between_frames() {
        let base = Look::new("Rubik", 15., 21., gpui::white()); // i18n-exempt: font name
        let long: Rc<[Atom]> = atoms("x".repeat(20_000)).into();
        let short: Rc<[Atom]> = atoms("hi".into()).into();
        let flags = [0; 6];
        assert!(Rc::ptr_eq(&huge::shared(&long, &base, flags), &huge::shared(&long, &base, flags)));
        assert!(!Rc::ptr_eq(&huge::shared(&short, &base, flags), &huge::shared(&short, &base, flags)));
    }
}

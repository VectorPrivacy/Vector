//! The format bar over a selection in the composer: marks, quote and colour as buttons, with a
//! preset palette, a custom picker (wheel or sliders) and a two-ended gradient editor. Every
//! button writes the same markup the shortcuts do, so the text stays what gets sent.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use gpui::prelude::*;
use web_time::Instant;
use gpui::{AnyElement, Anchor, Bounds, Context, Entity, FocusHandle, Focusable, Hsla, MouseButton, Pixels, Point, RenderImage, SharedString, Subscription, Window, div, point, px};

use super::{CancelInput, InputChanged, SendText, TextInput, Undo};
use crate::marks::{self, Paint};
use crate::theme::*;

const CARD_W: f32 = 300.;
/// The card's widest by finger; a phone gives it less.
const TOUCH_W: f32 = 372.;
/// Opening out of the selection bar, and folding back into it.
const UNFOLD_SECS: f32 = 0.34;
const FOLD_SECS: f32 = 0.22;
const ROW_H: f32 = 44.;
/// Clear of the composer's focus glow, which is drawn outside the text field.
const GAP: f32 = 22.;
const TALLEST: f32 = 470.;
const WHEEL: f32 = 132.;
const CARD_BG: u32 = 0x161618;
/// A panel opening, closing or giving way to another; a thumb gliding to a picked colour.
const MOVE_SECS: f32 = 0.2;
const LEAVE_SECS: f32 = 0.12;
/// How far a page slides in from.
const SLIDE: f32 = 24.;

/// The swatches offered first.
const PRESETS: [&str; 12] = [
    "#f75d59", "#fb9437", "#fee252", "#5ed476", "#5fe7d9", "#7ad0fe", "#678dee", "#c59efe", "#fd8ec1", "#feb295", "#ffffff", "#959595",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Bar,
    Colors,
    Custom,
    Gradient,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Wheel,
    Sliders,
}

/// The card's x, and its y: on the composer's top edge (which moves as the composer grows),
/// or fixed above (`true`) or below the selected words.
#[derive(Clone, Copy)]
struct Place {
    x: Pixels,
    at: Option<(Pixels, bool)>,
}

/// A value eased toward its latest target from wherever it stands; the first target is taken as is.
#[derive(Clone, Copy, Default)]
struct Glide {
    from: f32,
    to: f32,
    at: Option<Instant>,
}

impl Glide {
    fn value(&self, secs: f32) -> f32 {
        let t = self.at.map_or(1., |at| progress(at, secs));
        self.from + (self.to - self.from) * t
    }

    /// The value now and whether it is still moving; `secs` of 0 snaps.
    fn toward(&mut self, to: f32, secs: f32) -> (f32, bool) {
        if self.at.is_none() || secs <= 0. || crate::motion::reduced() {
            *self = Self { from: to, to, at: Some(Instant::now()) };
            return (to, false);
        }
        if self.to != to {
            *self = Self { from: self.value(secs), to, at: Some(Instant::now()) };
        }
        let moving = self.from != self.to && progress(self.at.unwrap_or_else(Instant::now), secs) < 1.;
        (if moving { self.value(secs) } else { to }, moving)
    }
}

/// How far a move that started `at` has come, decelerating.
fn progress(at: Instant, secs: f32) -> f32 {
    if crate::motion::reduced() {
        return 1.;
    }
    let left = 1. - (at.elapsed().as_secs_f32() / secs).min(1.);
    1. - left * left * left
}

/// A control's size, `finger` on a phone.
fn sized(pointer: f32, finger: f32) -> f32 {
    if crate::touchsel::touch() { finger } else { pointer }
}

/// A page's depth, for which way it slides.
fn depth(page: Page) -> u8 {
    match page {
        Page::Bar => 0,
        Page::Colors => 1,
        Page::Custom | Page::Gradient => 2,
    }
}

/// `el` sliding in from the side `dir` points to, out of the card's own colour.
fn slide_in(el: AnyElement, dir: f32, t: f32) -> AnyElement {
    if t >= 1. {
        return el;
    }
    div()
        .relative()
        .child(gpui::zoom(el).shift(dir * SLIDE * (1. - t), 0.))
        .child(div().absolute().inset_0().bg(c(CARD_BG).opacity(1. - t)))
        .into_any_element()
}

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    Wheel,
    Value,
    Channel(usize),
}

#[derive(Clone, Copy)]
pub enum Act {
    Mark(&'static str, &'static str),
    Quote,
    Colors,
}

/// A colour code being typed over its label.
struct HexEdit {
    input: Entity<TextInput>,
    focus: FocusHandle,
    /// The colour it opened on, for Escape.
    before: [f32; 3],
    _subs: [Subscription; 3],
}

/// The bar's own state; the selection and text stay the input's.
pub struct Bar {
    pub page: Page,
    pick: Pick,
    /// Hue (degrees), saturation and value of the custom colour and of each gradient end.
    solo: [f32; 3],
    ends: [[f32; 3]; 2],
    end: usize,
    drag: Option<Drag>,
    hex: Option<HexEdit>,
    /// An undo step is already open for the colour being dragged.
    live: bool,
    /// The selection this bar last wrote, so an edit from elsewhere closes the step.
    wrote: Option<Range<usize>>,
    /// Where the card was put when it opened and the selection it was put for: it stays there
    /// while the bar's own writes reflow the text under it.
    placed: Option<(Place, Range<usize>)>,
    /// By finger: standing in for the selection bar, and since when it has been opening or folding.
    unfolded: bool,
    folding: bool,
    turned: Option<Instant>,
    /// A page just opened out of the bar is there at once, not grown from nothing.
    whole: bool,
    /// Where the card stands, for telling its presses from presses outside.
    pub(super) stands: Option<Bounds<Pixels>>,
    /// The field's top the card was laid out over.
    over: Pixels,
    /// The wheel's size and the most a page may take before it scrolls.
    disc: f32,
    cap: f32,
    wheel: Rc<Cell<Bounds<Pixels>>>,
    value: Rc<Cell<Bounds<Pixels>>>,
    channels: [Rc<Cell<Bounds<Pixels>>>; 3],
    motion: Motion,
}

/// What the card's transitions remember between frames.
#[derive(Default)]
struct Motion {
    /// The open panel's height, and the height its page last laid out at.
    height: Glide,
    tall: Rc<Cell<Pixels>>,
    /// The page and picker last drawn: a closing panel keeps drawing its page.
    page: Option<Page>,
    pick: Option<Pick>,
    page_in: Option<(Instant, f32)>,
    pick_in: Option<(Instant, f32)>,
    /// The pill under the Wheel and Sliders tabs, and the boxes it moves between.
    pill: Glide,
    tabs_box: Rc<Cell<Bounds<Pixels>>>,
    tabs: [Rc<Cell<Bounds<Pixels>>>; 2],
    /// Wheel x and y, brightness, then R, G and B.
    thumbs: [Glide; 6],
    /// The card as last drawn, for fading it out once its selection is gone.
    last: Option<Snapshot>,
    left: Option<Instant>,
}

#[derive(Clone)]
struct Snapshot {
    at: Point<Pixels>,
    above: bool,
    content: SharedString,
    sel: Range<usize>,
}

impl Default for Bar {
    fn default() -> Self {
        let cell = || Rc::new(Cell::new(Bounds::default()));
        Self {
            page: Page::Bar,
            pick: Pick::Wheel,
            solo: [170., 0.6, 1.],
            ends: [[330., 0.55, 1.], [200., 0.7, 1.]],
            end: 0,
            drag: None,
            hex: None,
            live: false,
            wrote: None,
            placed: None,
            unfolded: false,
            folding: false,
            turned: None,
            whole: false,
            stands: None,
            over: px(0.),
            disc: WHEEL,
            cap: f32::MAX,
            wheel: cell(),
            value: cell(),
            channels: [cell(), cell(), cell()],
            motion: Motion::default(),
        }
    }
}

impl Bar {
    fn reset(&mut self) {
        self.page = Page::Bar;
        self.drag = None;
        self.hex = None;
        self.live = false;
        self.placed = None;
        self.unfolded = false;
        self.folding = false;
        self.turned = None;
        self.stands = None;
        self.motion = Motion::default();
    }
}

fn rgb_of(hsv: [f32; 3]) -> [u8; 3] {
    let [h, s, v] = hsv;
    let k = |n: f32| {
        let k = (n + h / 60.) % 6.;
        v - v * s * k.min(4. - k).clamp(0., 1.)
    };
    [k(5.), k(3.), k(1.)].map(|x| (x * 255.).round().clamp(0., 255.) as u8)
}

fn hsv_of(rgb: [u8; 3], keep_hue: f32) -> [f32; 3] {
    let [r, g, b] = rgb.map(|x| x as f32 / 255.);
    let max = r.max(g).max(b);
    let d = max - r.min(g).min(b);
    let h = if d == 0. {
        keep_hue
    } else if max == r {
        60. * (((g - b) / d) % 6.)
    } else if max == g {
        60. * ((b - r) / d + 2.)
    } else {
        60. * ((r - g) / d + 4.)
    };
    [(h + 360.) % 360., if max == 0. { 0. } else { d / max }, max]
}

fn hex_of(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

/// A typed or pasted code: `#66ffe6`, `66FFE6`, `#6fe` or `6fe`, as CSS writes them.
fn parse_code(text: &str) -> Option<[u8; 3]> {
    let t = text.trim().trim_end_matches(';').trim_start_matches('#');
    if !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(t, 16).ok()?;
    match t.len() {
        6 => Some([(v >> 16) as u8, (v >> 8) as u8, v as u8]),
        3 => Some([(v >> 8) as u8, (v >> 4) as u8 & 0xf, v as u8 & 0xf].map(|n| (n & 0xf) * 17)),
        _ => None,
    }
}

/// Whether more typing could still make `text` a code.
fn may_be_code(text: &str) -> bool {
    let t = text.trim().trim_end_matches(';').trim_start_matches('#');
    t.len() <= 6 && t.bytes().all(|b| b.is_ascii_hexdigit())
}

fn hsla(rgb: [u8; 3]) -> Hsla {
    ca(rgb[0], rgb[1], rgb[2], 1.)
}

fn rgb_from_hex(h: &str) -> [u8; 3] {
    let v = u32::from_str_radix(h.trim_start_matches('#'), 16).unwrap_or(0xffffff);
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

thread_local! {
    static WHEELS: std::cell::RefCell<std::collections::HashMap<u32, Arc<RenderImage>>> = Default::default();
}

/// A hue/saturation disc at full brightness, `side` device pixels across.
fn wheel_image(side: u32) -> Arc<RenderImage> {
    WHEELS.with(|w| {
        w.borrow_mut()
            .entry(side)
            .or_insert_with(|| {
                let mut img = image::RgbaImage::new(side, side);
                let (mid, r) = (side as f32 / 2., side as f32 / 2.);
                for (x, y, px) in img.enumerate_pixels_mut() {
                    let (dx, dy) = (x as f32 + 0.5 - mid, y as f32 + 0.5 - mid);
                    let d = (dx * dx + dy * dy).sqrt();
                    let edge = (r - d).clamp(0., 1.);
                    if edge > 0. {
                        let hue = dy.atan2(dx).to_degrees().rem_euclid(360.);
                        let [cr, cg, cb] = rgb_of([hue, (d / r).min(1.), 1.]);
                        *px = image::Rgba([cr, cg, cb, (edge * 255.) as u8]);
                    }
                }
                Arc::new(RenderImage::new(vec![image::Frame::new(crate::media::to_bgra(img))]))
            })
            .clone()
    })
}

const THUMB: f32 = 16.;

fn frac_x(b: Bounds<Pixels>, x: Pixels) -> f32 {
    ((x - b.origin.x - px(THUMB / 2.)) / (b.size.width - px(THUMB)).max(px(1.))).clamp(0., 1.)
}

impl TextInput {
    /// Opts this input into the format bar (the rich composer).
    pub fn format_bar(mut self) -> Self {
        self.fmt = Some(Bar::default());
        self
    }

    pub(super) fn fmt_shown(&self, window: &Window) -> bool {
        let Some(_) = &self.fmt else { return false };
        // The edit menu takes the bar's place.
        if self.menu.is_some() || self.menu_picked.as_ref() == Some(&self.selected_range) {
            return false;
        }
        // A phone's keyboard may go on composing a word under the selection.
        (crate::touchsel::touch() || !self.is_selecting && self.marked_range.is_none()) && self.fmt_offered()
            && (self.focus_handle.is_focused(window)
                || self.fmt.as_ref().and_then(|f| f.hex.as_ref()).is_some_and(|h| h.focus.is_focused(window)))
    }

    /// Whether the selection holds anything to style, in a field that styles.
    pub(super) fn fmt_offered(&self) -> bool {
        self.fmt.is_some()
            && !self.look.masked
            && self.content.get(self.picked_words()).is_some_and(|s| s.chars().any(|c| !c.is_whitespace()))
    }

    pub(super) fn fmt_unfolded(&self) -> bool {
        self.fmt.as_ref().is_some_and(|f| f.unfolded)
    }

    /// Whether the field has moved from under the card, as when the keyboard goes.
    pub(super) fn fmt_strayed(&self) -> bool {
        self.fmt.as_ref().is_some_and(|f| f.unfolded && f.over != self.fmt_field().top())
    }

    pub(super) fn fmt_covers(&self, at: Point<Pixels>) -> bool {
        // Mid-morph the card is under the finger that set it off.
        self.fmt.as_ref().is_some_and(|f| f.unfolded && f.stands.is_none_or(|b| b.contains(&at)))
    }

    /// Opens the editor out of the selection bar.
    pub(super) fn fmt_unfold(&mut self, cx: &mut Context<Self>) {
        let colors = self.colors_unlocked;
        if let Some(f) = self.fmt.as_mut() {
            f.reset();
            f.unfolded = true;
            f.whole = true;
            f.page = if colors { Page::Colors } else { Page::Bar };
        }
        cx.notify();
    }

    /// Folds the editor back into the selection bar. False when it isn't out.
    pub(crate) fn fmt_fold(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(f) = self.fmt.as_mut().filter(|f| f.unfolded && !f.folding && !f.whole) else { return false };
        let typing = f.hex.is_some();
        f.folding = true;
        f.stands = None;
        f.drag = None;
        f.turned = Some(Instant::now());
        if typing {
            self.fmt_hex_close(window, cx);
        }
        cx.notify();
        true
    }

    /// The editor by finger: the selection bar's box grown into the card, or on its way back.
    fn fmt_touch(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.fmt_unfolded() {
            return None;
        }
        let shown = self.fmt_shown(window);
        let field = self.fmt_field();
        let sel = self.picked_words();
        let content = self.content.shared();
        let (view, insets) = (window.viewport_size(), window.insets().effective());
        let room = f32::from(view.width - insets.left - insets.right) - 16.;
        let width = room.min(TOUCH_W);
        let foot = field.top() - px(GAP);
        if let Some(f) = self.fmt.as_mut() {
            f.over = field.top();
        }
        let cap = (f32::from(foot - insets.top) - 8. - ROW_H - 3.).max(120.);
        let f = self.fmt.as_mut()?;
        if f.hex.as_ref().is_some_and(|h| !h.focus.is_focused(window)) {
            f.hex = None;
        }
        // What each page needs around its wheel.
        f.disc = match f.page {
            Page::Gradient => cap - 236.,
            _ => cap - 154.,
        }
        .clamp(88., 156.);
        // Few distinct sizes, as each is drawn once and kept.
        f.disc = (f.disc / 4.).floor() * 4.;
        f.cap = cap;
        let gone = if shown {
            let shot = Snapshot { at: Point::default(), above: true, content, sel };
            f.motion.last = Some(shot);
            f.motion.left = None;
            0.
        } else {
            f.stands = None;
            let t = progress(*f.motion.left.get_or_insert_with(Instant::now), LEAVE_SECS);
            if t >= 1. || f.motion.last.is_none() {
                f.reset();
                return None;
            }
            window.request_animation_frame();
            t
        };
        let shot = self.fmt.as_ref()?.motion.last.clone()?;
        let (row, panel) = self.fmt_parts(&shot, window, cx);
        let f = self.fmt.as_mut()?;
        let tall = f32::from(f.motion.tall.get()).min(cap);
        let open_page = f.page != Page::Bar;
        let ready = !open_page || tall > 0.;
        if f.whole && ready {
            f.whole = false;
            f.turned = Some(Instant::now());
        }
        let folding = f.folding;
        let since = f.turned.map_or(0., |at| if crate::motion::reduced() { 1. } else { at.elapsed().as_secs_f32() / if folding { FOLD_SECS } else { UNFOLD_SECS } }).min(1.);
        let t = match (f.whole, folding) {
            (true, _) => 0.,
            (_, true) => 1. - since,
            _ => since,
        };
        if folding && since >= 1. {
            f.reset();
            return None;
        }
        if f.whole || since < 1. {
            window.request_animation_frame();
        }
        let panel_h = f.motion.height.value(MOVE_SECS);
        let height = ROW_H + 2. + if panel.is_some() { panel_h + 1. } else { 0. };
        let left = f32::from(insets.left) + 8. + (room - width) / 2.;
        let card = Bounds::new(point(px(left), foot - px(height)), gpui::size(px(width), px(height)));
        if !folding && !f.whole && gone == 0. {
            f.stands = Some(card);
        }
        let spot = crate::touchsel::spot("field-sel");
        let bar = spot.map_or(card, |s| s.at);
        // The box springs a little past the card and settles.
        let k = if folding { crate::kit::bezier(0.4, 0., 0.2, 1.)(t) } else { crate::kit::bezier(0.3, 1.3, 0.55, 1.)(t) };
        let mix = |a: Pixels, b: Pixels| a + (b - a) * k;
        let (w, h) = (mix(bar.size.width, width.into()), mix(bar.size.height, height.into()));
        let mid = mix(bar.center().x, card.center().x);
        let edge = px(4.);
        let x = (mid - w / 2.).max(edge).min((view.width - w - edge).max(edge));
        let at = point(x, mix(bar.bottom(), card.bottom()));
        let seen = ((t - 0.15) / 0.5).clamp(0., 1.);
        let ghost = (1. - t / 0.35).clamp(0., 1.);
        let bg = |a: u32, b: u32| {
            let part = |s: u32| ((a >> s & 0xff) as f32 + ((b >> s & 0xff) as f32 - (a >> s & 0xff) as f32) * t.min(1.)) as u8;
            ca(part(16), part(8), part(0), 1.)
        };
        let rule = panel.is_some().then(|| div().h(px(1.)).w_full().bg(white_a(0.06)));
        let body = div().w(px(width - 2.)).flex().flex_col().children(panel).children(rule).child(row);
        let body = if seen < 1. { gpui::zoom(body).scale(0.94 + 0.06 * seen).origin(0.5, 1.).opacity(seen).into_any_element() } else { body.into_any_element() };
        let ghost = spot.filter(|_| ghost > 0.).map(|s| {
            let face = crate::touchsel::face(&self.touch_actions(cx), s.pad);
            div()
                .absolute()
                .bottom_0()
                .left((w - s.at.size.width) / 2.)
                .w(s.at.size.width - px(2.))
                .child(gpui::zoom(face).opacity(ghost))
        });
        // Mid-move, nothing in it is where a finger aimed.
        let busy = (t < 1. || gone > 0.).then(|| div().absolute().inset_0().occlude());
        let card = self
            .fmt_box()
            .w(w)
            .h(h)
            .relative()
            .bg(bg(crate::touchsel::BG, CARD_BG))
            .child(div().absolute().bottom_0().left((w - px(width)) / 2.).child(body))
            .children(ghost)
            .children(busy);
        let card = if gone > 0. {
            gpui::zoom(card).scale(1. - 0.04 * gone).shift(0., 6. * gone).opacity(1. - gone).into_any_element()
        } else {
            card.into_any_element()
        };
        let float = gpui::deferred(gpui::anchored().position(at).anchor(Anchor::BottomLeft).child(card)).with_priority(6);
        Some(float.into_any_element())
    }

    /// The selection's first and last rows in window space: (centre x, top, bottom).
    fn fmt_anchor(&self) -> Option<(Pixels, Pixels, Pixels)> {
        let (b, layout) = (self.last_bounds?, self.last_layout.as_ref()?);
        if self.last_content != self.content {
            return None;
        }
        let range = self.to_display(self.selected_range.start)..self.to_display(self.selected_range.end);
        let spans = layout.spans(range, b.size.width);
        let (first, last) = (spans.first()?, spans.last()?);
        let (x0, x1) = (first.0, first.1.min(b.size.width));
        Some((b.origin.x + (x0 + x1) / 2., b.origin.y + first.2, b.origin.y + last.2 + layout.line_height))
    }

    /// The card's height on its tallest page (the gradient editor with the wheel), or the
    /// icon row alone when colours are locked.
    fn fmt_height(&self) -> f32 {
        if self.colors_unlocked { TALLEST } else { ROW_H }
    }

    pub(super) fn fmt_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if crate::touchsel::touch() {
            return self.fmt_touch(window, cx);
        }
        if !self.fmt_shown(window) {
            return self.fmt_leaving(window, cx);
        }
        if let Some(f) = self.fmt.as_mut() {
            if f.motion.left.is_some() {
                f.reset();
            }
            // Focus taken by something else ends the edit.
            if f.hex.as_ref().is_some_and(|h| !h.focus.is_focused(window)) {
                f.hex = None;
            }
        }
        let sel = self.selected_range.clone();
        let mut pinned = None;
        if let Some(f) = self.fmt.as_mut() {
            match &f.placed {
                Some((p, at)) if *at == sel || f.wrote.as_ref() == Some(&sel) => pinned = Some(*p),
                _ => f.placed = None,
            }
        }
        let place = match pinned {
            Some(p) => p,
            None => {
                let Some(p) = self.fmt_place(window) else {
                    // The layout is a frame behind the text: place it once that frame is drawn.
                    let view = cx.entity().downgrade();
                    window.on_next_frame(move |_, cx| {
                        view.update(cx, |_, cx| cx.notify()).ok();
                    });
                    return None;
                };
                if let Some(f) = self.fmt.as_mut() {
                    f.placed = Some((p, sel));
                }
                p
            }
        };
        let (x, (y, above)) = (place.x, place.at.unwrap_or_else(|| (self.fmt_field().top() - px(GAP), true)));
        let content = self.content.shared();
        let sel = self.selected_range.clone();
        let shot = Snapshot { at: point(x, y), above, content, sel };
        if let Some(f) = self.fmt.as_mut() {
            f.motion.last = Some(shot.clone());
        }
        let card = self.fmt_card(&shot, window, cx);
        let lift = if above { 8. } else { -8. };
        let card = crate::kit::rise("fmt-in", card, 160, (0., lift, 0.96), crate::kit::bezier(0.2, 0., 0., 1.));
        Some(fmt_float(&shot, card))
    }

    /// The card fading out where it stood, deaf to the pointer.
    fn fmt_leaving(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.fmt.as_mut()?;
        f.drag = None;
        f.hex = None;
        f.live = false;
        let shot = f.motion.last.clone()?;
        let t = progress(*f.motion.left.get_or_insert_with(Instant::now), LEAVE_SECS);
        if t >= 1. {
            f.reset();
            return None;
        }
        window.request_animation_frame();
        let card = self.fmt_card(&shot, window, cx);
        let drop = if shot.above { 6. } else { -6. };
        let ghost = div().relative().child(card).child(div().absolute().inset_0().occlude());
        let ghost = gpui::zoom(ghost).scale(1. - 0.04 * t).shift(0., drop * t).opacity(1. - t);
        Some(fmt_float(&shot, ghost.into_any_element()))
    }

    /// Where the card goes for the current selection, fitted for its tallest page so that
    /// opening a panel only grows it away from the words.
    fn fmt_field(&self) -> Bounds<Pixels> {
        if self.multiline.is_some() { self.scroll.bounds() } else { self.last_bounds.unwrap_or_default() }
    }

    fn fmt_place(&self, window: &Window) -> Option<Place> {
        let (mid, top, bottom) = self.fmt_anchor()?;
        let height = px(self.fmt_height());
        let view = window.viewport_size();
        let field = self.fmt_field();
        let margin = px(8.);
        // Above the composer when there is room, else above the words, else under them.
        let at = if field.top() - px(GAP) - height >= margin {
            None
        } else if top - px(6.) - height >= margin {
            Some((top - px(6.), true))
        } else if bottom + px(6.) + height <= view.height - margin {
            Some((bottom + px(6.), false))
        } else {
            None
        };
        let x = (mid - px(CARD_W / 2.)).clamp(margin, (view.width - px(CARD_W) - margin).max(margin));
        Some(Place { x, at })
    }

    fn fmt_card(&mut self, shot: &Snapshot, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let above = shot.above;
        let (row, panel) = self.fmt_parts(shot, window, cx);
        let rule = panel.is_some().then(|| div().h(px(1.)).w_full().bg(white_a(0.06)));
        let mut card = self.fmt_box().w(px(CARD_W)).flex().flex_col();
        if above {
            card = card.children(panel).children(rule).child(row);
        } else {
            card = card.child(row).children(rule).children(panel);
        }
        card.into_any_element()
    }

    /// The row of buttons, and the open page if there is one.
    fn fmt_parts(&mut self, shot: &Snapshot, window: &mut Window, cx: &mut Context<Self>) -> (AnyElement, Option<AnyElement>) {
        let Snapshot { ref content, ref sel, .. } = *shot;
        let sel = &marks::around_colour(content, sel);
        let page = self.fmt.as_ref().map_or(Page::Bar, |f| f.page);
        let unlocked = self.colors_unlocked;
        let painted = marks::painted(content, sel);
        let on = [
            marks::is_on(content, sel, "**"),
            marks::is_on(content, sel, "*"),
            marks::is_on_pair(content, sel, "<u>", "</u>"),
            marks::is_on(content, sel, "~~"),
            marks::is_on(content, sel, "`"),
            marks::is_on(content, sel, "||"),
            marks::is_quoted(content, sel),
        ];
        let row = self.fmt_row(on, unlocked, page != Page::Bar, painted.as_ref(), cx);
        let panel = self.fmt_panel(painted.as_ref(), marks::coloured(content, sel), window, cx);
        (row, panel)
    }

    fn fmt_box(&self) -> gpui::Stateful<gpui::Div> {
        div()
            .id("format-bar")
            .rounded(px(12.))
            .bg(c(CARD_BG))
            .border_1()
            .border_color(c(0x393b3c))
            .overflow_hidden()
            .shadow(vec![gpui::BoxShadow {
                color: ca(0, 0, 0, 0.55),
                offset: point(px(0.), px(8.)),
                blur_radius: px(28.),
                spread_radius: px(0.),
                inset: false,
            }])
            .occlude()
            .font_family(INTER)
            .text_size(px(13.))
            .line_height(px(18.))
            .text_color(c(0xb2b2b2))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
    }

    /// The open page at its height of the moment: it grows out of the row, morphs from one page
    /// to the next, and folds back into the row on closing.
    fn fmt_panel(&mut self, painted: Option<&Paint>, coloured: bool, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let f = self.fmt.as_mut()?;
        let open = f.page != Page::Bar;
        let m = &mut f.motion;
        let tall = if open { f32::from(m.tall.get()).min(f.cap) } else { 0. };
        let cap = f.cap;
        let (height, moving) = m.height.toward(tall, if f.whole { 0. } else { MOVE_SECS });
        if moving {
            window.request_animation_frame();
        }
        if open {
            if let Some(was) = m.page.filter(|was| *was != f.page) {
                // Out of the closed row the growth is the entrance; between pages, a slide.
                let dir = if height <= 0. { 0. } else if depth(f.page) > depth(was) { 1. } else { -1. };
                m.page_in = Some((Instant::now(), dir));
                m.pick_in = None;
            } else if m.pick.is_some_and(|was| was != f.pick) {
                m.pick_in = Some((Instant::now(), if f.pick == Pick::Sliders { 1. } else { -1. }));
            }
            m.page = Some(f.page);
            m.pick = Some(f.pick);
        } else if height <= 0.5 {
            m.page = None;
            return None;
        }
        let page = m.page?;
        let mut t = 1.;
        let mut dir = 0.;
        if let Some((at, d)) = m.page_in {
            t = progress(at, MOVE_SECS);
            dir = d;
            if t >= 1. {
                m.page_in = None;
            } else {
                window.request_animation_frame();
            }
        }
        let full = f32::from(m.tall.get()).max(1.);
        let into = m.tall.clone();
        let body = match page {
            Page::Bar => return None,
            Page::Colors => self.fmt_colors(painted, coloured, cx),
            Page::Custom => self.fmt_custom(window, cx),
            Page::Gradient => self.fmt_gradient(window, cx),
        };
        let measure = gpui::canvas(
            move |b, window, _| {
                if into.get() != b.size.height {
                    into.set(b.size.height);
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let inner = div().relative().flex_shrink_0().child(slide_in(body, dir, t)).child(measure);
        // A closing page dims as it goes, and takes no more presses.
        let shut = (!open).then(|| div().absolute().inset_0().occlude().bg(c(CARD_BG).opacity(1. - (height / full).min(1.))));
        let page = div().id("fmt-page").relative().flex().flex_col().h(px(height));
        let page = if full > cap { page.overflow_y_scroll() } else { page.overflow_hidden() };
        Some(page.child(inner).children(shut).into_any_element())
    }

    fn fmt_button(&self, id: &'static str, icon: &'static str, tip: SharedString, on: bool, cx: &mut Context<Self>, act: Act) -> AnyElement {
        let tint = if on { c(0xffffff) } else { c(0xb2b2b2) };
        div()
            .id(id)
            .role(gpui::Role::Button)
            .aria_label(tip.clone())
            .size(px(sized(32., 40.)))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .cursor_pointer()
            .when(on, |d| d.bg(white_a(0.12)))
            .hover(|d| d.bg(white_a(0.08)).text_color(c(0xffffff)))
            .text_color(tint)
            .tooltip(crate::kit::tooltip(tip))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.fmt_act(act, window, cx);
                }),
            )
            .child(gpui::svg().path(icon).size(px(sized(18., 20.))).text_color(if on { c(0xffffff) } else { c(0xb2b2b2) }))
            .into_any_element()
    }

    fn fmt_row(&mut self, on: [bool; 7], unlocked: bool, open: bool, painted: Option<&Paint>, cx: &mut Context<Self>) -> AnyElement {
        let mut b = |id, icon, tip: SharedString, on, act| self.fmt_button(id, icon, tip, on, cx, act);
        let mut row = div()
            .h(px(ROW_H))
            .px(px(sized(10., 6.)))
            .flex()
            .items_center()
            .justify_between()
            .child(b("fmt-bold", "ui/fmt-bold.svg", crate::t::composer_fmt_bold(), on[0], Act::Mark("**", "**")))
            .child(b("fmt-italic", "ui/fmt-italic.svg", crate::t::composer_fmt_italic(), on[1], Act::Mark("*", "*")))
            .child(b("fmt-underline", "ui/fmt-underline.svg", crate::t::composer_fmt_underline(), on[2], Act::Mark("<u>", "</u>")))
            .child(b("fmt-strike", "ui/fmt-strike.svg", crate::t::composer_fmt_strike(), on[3], Act::Mark("~~", "~~")))
            .child(b("fmt-code", "ui/fmt-code.svg", crate::t::composer_fmt_code(), on[4], Act::Mark("`", "`")))
            .child(b("fmt-spoiler", "icons/eye-off.svg", crate::t::composer_fmt_spoiler(), on[5], Act::Mark("||", "||")))
            .child(b("fmt-quote", "ui/fmt-quote.svg", crate::t::composer_fmt_quote(), on[6], Act::Quote));
        // Without colours, the way back to the selection bar still needs a button.
        if !unlocked && crate::touchsel::touch() {
            row = row.child(self.fmt_button("fmt-fold", "ui/x-mark.svg", crate::t::composer_fmt_back(), false, cx, Act::Colors));
        }
        if unlocked {
            let wheel = crate::pic::img_plain(wheel_image(48)).size(px(20.)).rounded_full();
            let ring = painted.is_some();
            row = row.child(div().w(px(1.)).h(px(20.)).bg(white_a(0.1))).child(
                div()
                    .id("fmt-colors")
                    .role(gpui::Role::Button)
                    .aria_label(crate::t::composer_fmt_color())
                    .size(px(sized(32., 40.)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.))
                    .cursor_pointer()
                    .when(open, |d| d.bg(white_a(0.12)))
                    .hover(|d| d.bg(white_a(0.08)))
                    .tooltip(crate::kit::tooltip(crate::t::composer_fmt_color()))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, cx| {
                            cx.stop_propagation();
                            this.fmt_act(Act::Colors, window, cx);
                        }),
                    )
                    .child(div().rounded_full().when(ring, |d| d.border_2().border_color(white_a(0.9))).child(wheel)),
            );
        }
        row.into_any_element()
    }

    fn fmt_act(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        match act {
            Act::Mark(open, shut) => {
                let (text, sel) = marks::toggle_pair(&self.content, marks::around_colour(&self.content, &self.picked_words()), open, shut);
                self.fmt_write(text, sel, window, cx);
            }
            Act::Quote => {
                let (text, sel) = marks::toggle_quote(&self.content, self.selected_range.clone());
                self.fmt_write(text, sel, window, cx);
            }
            Act::Colors if self.fmt_unfolded() => {
                self.fmt_fold(window, cx);
            }
            Act::Colors => {
                if let Some(f) = self.fmt.as_mut() {
                    if f.page == Page::Bar {
                        // Measured afresh, so it grows to this page's height and no other's.
                        f.motion.tall.set(px(0.));
                        f.page = Page::Colors;
                    } else {
                        f.page = Page::Bar;
                    }
                    f.drag = None;
                    f.live = false;
                }
                cx.notify();
            }
        }
    }

    /// One undo step for the edit, the selection kept on the same words.
    fn fmt_write(&mut self, text: String, sel: Range<usize>, window: &mut Window, cx: &mut Context<Self>) {
        let live = self.fmt.as_ref().is_some_and(|f| f.live);
        if !live {
            self.remember(None);
        }
        self.restore((crate::fieldtext::FieldText::of(self.secret(), &text), sel.clone()), window, cx);
        if let Some(f) = self.fmt.as_mut() {
            f.wrote = Some(self.selected_range.clone());
        }
    }

    fn fmt_paint(&mut self, with: Paint, window: &mut Window, cx: &mut Context<Self>) {
        let (text, sel) = marks::paint(&self.content, self.picked_words(), &with);
        self.fmt_write(text, sel, window, cx);
    }

    fn fmt_go(&mut self, page: Page, cx: &mut Context<Self>) {
        if let Some(f) = self.fmt.as_mut() {
            f.page = page;
            f.drag = None;
            f.live = false;
        }
        cx.notify();
    }

    fn fmt_colour(&self) -> [f32; 3] {
        self.fmt.as_ref().map_or([0., 0., 1.], |f| if f.page == Page::Gradient { f.ends[f.end] } else { f.solo })
    }

    /// The paint the picker's colours stand for.
    fn fmt_current(&self) -> Option<Paint> {
        let f = self.fmt.as_ref()?;
        Some(match f.page {
            Page::Gradient => Paint::Gradient(hex_of(rgb_of(f.ends[0])), hex_of(rgb_of(f.ends[1]))),
            _ => Paint::Solid(hex_of(rgb_of(f.solo))),
        })
    }

    fn fmt_set(&mut self, hsv: [f32; 3], window: &mut Window, cx: &mut Context<Self>) {
        if let Some(f) = self.fmt.as_mut() {
            if f.page == Page::Gradient {
                f.ends[f.end] = hsv;
            } else {
                f.solo = hsv;
            }
        }
        if let Some(p) = self.fmt_current() {
            self.fmt_paint(p, window, cx);
        }
    }

    /// Turns a colour code into a field, its text picked so a paste replaces it.
    fn fmt_hex_open(&mut self, end: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = self.fmt.as_mut() else { return };
        if f.page == Page::Gradient {
            f.end = end;
        }
        let before = self.fmt_colour();
        let code = hex_of(rgb_of(before));
        let input = cx.new(|cx| {
            let look = super::Look {
                size: px(11.),
                line_height: px(14.),
                color: c(0xffffff),
                ..crate::kit::field_look()
            };
            let mut t = TextInput::new("#000000", cx).with_look(look).max_chars(16).keep_on_submit();
            t.set_text(&code, cx);
            t.selected_range = 0..t.content.len();
            t.lift_menu = true;
            t
        });
        let typed = cx.subscribe_in(&input, window, |this, input, _: &InputChanged, window, cx| {
            // The short form waits for Enter: it is also the first half of a long one.
            let text = input.read(cx).content.trim().trim_end_matches(';').trim_start_matches('#').to_string();
            if let Some(rgb) = parse_code(&text).filter(|_| text.len() == 6) {
                this.fmt_hex_apply(rgb, window, cx);
            }
        });
        let entered = cx.subscribe_in(&input, window, |this, _, _: &SendText, window, cx| {
            this.fmt_hex_commit(true, window, cx);
            this.fmt_hex_close(window, cx);
        });
        let escaped = cx.subscribe_in(&input, window, |this, _, _: &CancelInput, window, cx| this.fmt_hex_cancel(window, cx));
        let focus = input.focus_handle(cx);
        window.focus(&focus, cx);
        if let Some(f) = self.fmt.as_mut() {
            f.drag = None;
            f.live = false;
            f.hex = Some(HexEdit { input, focus, before, _subs: [typed, entered, escaped] });
        }
        cx.notify();
    }

    /// One edit is one undo step, however many codes it passes through.
    fn fmt_hex_apply(&mut self, rgb: [u8; 3], window: &mut Window, cx: &mut Context<Self>) {
        let hsv = self.fmt_colour();
        self.fmt_set(hsv_of(rgb, hsv[0]), window, cx);
        if let Some(f) = self.fmt.as_mut() {
            f.live = true;
        }
    }

    /// Applies what the field holds. `entered` also paints a code left as it was.
    fn fmt_hex_commit(&mut self, entered: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(h) = self.fmt.as_ref().and_then(|f| f.hex.as_ref()) else { return };
        let Some(rgb) = parse_code(&h.input.read(cx).content) else { return };
        let changed = rgb != rgb_of(self.fmt_colour());
        if changed || (entered && self.fmt_current() != marks::painted(&self.content, &self.selected_range)) {
            self.fmt_hex_apply(rgb, window, cx);
        }
    }

    fn fmt_hex_close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(f) = self.fmt.as_mut() {
            f.hex = None;
            f.live = false;
        }
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn fmt_hex_cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = self.fmt.as_ref() else { return };
        let (Some(before), wrote) = (f.hex.as_ref().map(|h| h.before), f.live) else { return };
        if wrote {
            self.undo(&Undo, window, cx);
        }
        let sel = self.selected_range.clone();
        if let Some(f) = self.fmt.as_mut() {
            if f.page == Page::Gradient {
                f.ends[f.end] = before;
            } else {
                f.solo = before;
            }
            f.wrote = Some(sel);
        }
        self.fmt_hex_close(window, cx);
    }

    /// The code of gradient end `end` (0 for a single colour): a label until pressed.
    fn fmt_code(&self, end: usize, code: String, cx: &mut Context<Self>) -> AnyElement {
        let editing = self.fmt.as_ref().and_then(|f| f.hex.as_ref().filter(|_| f.page != Page::Gradient || f.end == end));
        let Some(h) = editing else {
            return div()
                .id(SharedString::from(format!("fmt-hex-{end}")))
                .role(gpui::Role::Button)
                .aria_label(SharedString::from(format!("{} {code}", crate::t::composer_fmt_hex())))
                .h(px(20.))
                .px(px(5.))
                .flex()
                .items_center()
                .rounded(px(5.))
                .cursor_text()
                .hover(|d| d.bg(white_a(0.08)).text_color(c(0xffffff)))
                .tooltip(crate::kit::tooltip(crate::t::composer_fmt_hex()))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        window.prevent_default();
                        this.fmt_hex_open(end, window, cx);
                    }),
                )
                .child(SharedString::from(code))
                .into_any_element();
        };
        let bad = !may_be_code(&h.input.read(cx).content);
        let out = cx.entity().downgrade();
        div()
            .w(px(66.))
            .h(px(20.))
            .px(px(5.))
            .flex()
            .items_center()
            .rounded(px(5.))
            .bg(c(0x1e1e1e))
            .border_1()
            .border_color(if bad { ca(0xf0, 0x48, 0x48, 1.) } else { c(0x4a4c4e) })
            .on_mouse_down_out(move |_, window, cx| {
                out.update(cx, |this, cx| {
                    let Some(h) = this.fmt.as_ref().and_then(|f| f.hex.as_ref()) else { return };
                    // The field's own edit menu lies outside its box.
                    if h.input.read(cx).menu.is_some() {
                        return;
                    }
                    this.fmt_hex_commit(false, window, cx);
                    this.fmt_hex_close(window, cx);
                })
                .ok();
            })
            .child(h.input.clone())
            .into_any_element()
    }

    fn fmt_drag(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(f) = self.fmt.as_ref() else { return };
        let Some(drag) = f.drag else { return };
        let mut hsv = self.fmt_colour();
        match drag {
            Drag::Wheel => {
                let b = f.wheel.get();
                let (cx0, cy0) = (b.origin.x + b.size.width / 2., b.origin.y + b.size.height / 2.);
                let (dx, dy) = ((at.x - cx0) / (b.size.width / 2.), (at.y - cy0) / (b.size.height / 2.));
                hsv[0] = dy.atan2(dx).to_degrees().rem_euclid(360.);
                hsv[1] = (dx * dx + dy * dy).sqrt().min(1.);
            }
            Drag::Value => hsv[2] = frac_x(f.value.get(), at.x),
            Drag::Channel(i) => {
                let mut rgb = rgb_of(hsv);
                rgb[i] = (frac_x(f.channels[i].get(), at.x) * 255.).round() as u8;
                hsv = hsv_of(rgb, hsv[0]);
            }
        }
        self.fmt_set(hsv, window, cx);
    }

    fn fmt_press(&mut self, drag: Drag, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(f) = self.fmt.as_mut() {
            f.drag = Some(drag);
            f.live = false;
        }
        self.fmt_drag(at, window, cx);
        // The press opened the drag's undo step; its moves write into it.
        if let Some(f) = self.fmt.as_mut() {
            f.live = true;
        }
    }

    /// A finger's drag on the picker control it is put over, from its first touch.
    fn fmt_finger(&self, drag: Drag, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !crate::touchsel::touch() {
            return None;
        }
        let weak = cx.entity().downgrade();
        let key = match drag {
            Drag::Wheel => "fmt-finger-wheel",
            Drag::Value => "fmt-finger-value",
            Drag::Channel(0) => "fmt-finger-r",
            Drag::Channel(1) => "fmt-finger-g",
            Drag::Channel(_) => "fmt-finger-b",
        };
        let claim = crate::kit::touch_claim(key, move |phase, at, window, cx| {
            weak.update(cx, |this, cx| match phase {
                gpui::TouchPhase::Started => this.fmt_press(drag, at, window, cx),
                gpui::TouchPhase::Moved => this.fmt_drag(at, window, cx),
                _ => {
                    if let Some(f) = this.fmt.as_mut() {
                        f.drag = None;
                        f.live = false;
                    }
                    cx.notify();
                }
            })
            .ok();
        });
        Some(claim.into_any_element())
    }

    /// Follows the pointer for a drag that started on a picker control, wherever it goes.
    fn fmt_follow(&self, cx: &mut Context<Self>) -> AnyElement {
        let weak = cx.entity().downgrade();
        gpui::canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let (w, u) = (weak.clone(), weak.clone());
                window.on_hover_change(move |e: &gpui::MouseMoveEvent, phase, window, cx| {
                    if phase != gpui::DispatchPhase::Bubble || !e.dragging() {
                        return;
                    }
                    w.update(cx, |this, cx| this.fmt_drag(e.position, window, cx)).ok();
                });
                window.on_mouse_event(move |_: &gpui::MouseUpEvent, _, _, cx| {
                    u.update(cx, |this, cx| {
                        if let Some(f) = this.fmt.as_mut() {
                            f.drag = None;
                            f.live = false;
                        }
                        cx.notify();
                    })
                    .ok();
                });
            },
        )
        .absolute()
        .size_0()
        .into_any_element()
    }

    fn fmt_swatches(&self, painted: Option<&Paint>, size_px: f32, cx: &mut Context<Self>, pick: fn(&mut Self, &'static str, &mut Window, &mut Context<Self>)) -> Vec<AnyElement> {
        PRESETS
            .iter()
            .map(|&hex| {
                let on = painted == Some(&Paint::Solid(hex.to_string()));
                div()
                    .id(SharedString::from(format!("fmt-sw-{hex}")))
                    .role(gpui::Role::Button)
                    .aria_label(SharedString::from(hex))
                    .size(px(size_px))
                    .flex_shrink_0()
                    .rounded_full()
                    .bg(hsla(rgb_from_hex(hex)))
                    .cursor_pointer()
                    .border_2()
                    .border_color(if on { white_a(0.95) } else { ca(0, 0, 0, 0.) })
                    .hover(|d| d.border_color(white_a(0.5)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            pick(this, hex, window, cx);
                        }),
                    )
                    .into_any_element()
            })
            .collect()
    }

    fn fmt_colors(&mut self, painted: Option<&Paint>, coloured: bool, cx: &mut Context<Self>) -> AnyElement {
        let sw = self.fmt_swatches(painted, sized(28., 36.), cx, |this, hex, window, cx| this.fmt_paint(Paint::Solid(hex.into()), window, cx));
        let mut it = sw.into_iter();
        let mut rows = div().flex().flex_col().gap(px(10.));
        for _ in 0..2 {
            rows = rows.child(div().flex().justify_between().children(it.by_ref().take(6)));
        }
        let wide = |id: &'static str, label: AnyElement, on: bool, cx: &mut Context<Self>, go: fn(&mut Self, &mut Window, &mut Context<Self>)| {
            div()
                .id(id)
                .role(gpui::Role::Button)
                .flex_1()
                .h(px(sized(36., 40.)))
                .flex()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .rounded(px(8.))
                .bg(white_a(if on { 0.1 } else { 0.05 }))
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.1)))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        go(this, window, cx);
                    }),
                )
                .child(label)
        };
        let rainbow = wide("fmt-rainbow", rainbow_label(&crate::t::composer_fmt_rainbow()), painted == Some(&Paint::Rainbow), cx, |this, window, cx| {
            this.fmt_paint(Paint::Rainbow, window, cx)
        });
        let gradient = wide(
            "fmt-gradient",
            gradient_label(&crate::t::composer_fmt_gradient()),
            matches!(painted, Some(Paint::Gradient(..))),
            cx,
            |this, window, cx| {
                if let Some(Paint::Gradient(a, b)) = marks::painted(&this.content, &this.selected_range) {
                    if let Some(f) = this.fmt.as_mut() {
                        f.ends = [hsv_of(rgb_from_hex(&a), 330.), hsv_of(rgb_from_hex(&b), 200.)];
                    }
                }
                this.fmt_open_gradient(window, cx)
            },
        );
        let custom = wide(
            "fmt-custom",
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(crate::pic::img_plain(wheel_image(40)).size(px(16.)).rounded_full())
                .child(crate::t::composer_fmt_custom())
                .into_any_element(),
            false,
            cx,
            |this, window, cx| {
                if let Some(Paint::Solid(h)) = marks::painted(&this.content, &this.selected_range) {
                    let cur = this.fmt.as_ref().map_or(0., |f| f.solo[0]);
                    if let Some(f) = this.fmt.as_mut() {
                        f.solo = hsv_of(rgb_from_hex(&h), cur);
                    }
                }
                this.fmt_go(Page::Custom, cx);
                let _ = window;
            },
        );
        let clear = coloured.then(|| {
            div()
                .id("fmt-clear")
                .role(gpui::Role::Button)
                .aria_label(crate::t::composer_fmt_clear())
                .size(px(sized(36., 40.)))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .bg(white_a(0.05))
                .cursor_pointer()
                .hover(|d| d.bg(white_a(0.1)))
                .tooltip(crate::kit::tooltip(crate::t::composer_fmt_clear()))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        cx.stop_propagation();
                        if let Some((text, sel)) = marks::unpaint(&this.content, this.picked_words()) {
                            this.fmt_write(text, sel, window, cx);
                        }
                    }),
                )
                .child(gpui::svg().path("ui/x-mark.svg").size(px(10.)).text_color(c(0xb2b2b2)))
        });
        div()
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(rows)
            .child(div().flex().gap(px(8.)).child(rainbow).child(gradient))
            .child(div().flex().gap(px(8.)).child(custom).children(clear))
            .into_any_element()
    }

    fn fmt_open_gradient(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.fmt_go(Page::Gradient, cx);
        if let Some(p) = self.fmt_current() {
            self.fmt_paint(p, window, cx);
        }
    }

    fn fmt_header(&self, title: SharedString, extra: Option<AnyElement>, cx: &mut Context<Self>) -> AnyElement {
        let Some(f) = self.fmt.as_ref() else { return div().into_any_element() };
        let pick = f.pick;
        let (boxed, ends) = (f.motion.tabs_box.clone(), f.motion.tabs.clone());
        let slid = f.motion.pill.value(MOVE_SECS);
        let (from, a, b) = (boxed.get(), ends[0].get(), ends[1].get());
        let measured = a.size.width > px(0.) && b.size.width > px(0.);
        let pill = measured.then(|| {
            let mix = |a: Pixels, b: Pixels| a + (b - a) * slid;
            div()
                .absolute()
                .left(mix(a.origin.x, b.origin.x) - from.origin.x)
                .top(a.origin.y - from.origin.y)
                .w(mix(a.size.width, b.size.width))
                .h(a.size.height)
                .rounded(px(6.))
                .bg(white_a(0.12))
        });
        let tab = |id: &'static str, label: SharedString, me: Pick, cx: &mut Context<Self>| {
            // How much of the pill is under this tab.
            let lit = if me == Pick::Sliders { slid } else { 1. - slid };
            let grey = 0xb2 as f32 + (0xff - 0xb2) as f32 * lit;
            let grey = grey.round() as u8;
            div()
                .relative()
                .id(id)
                .role(gpui::Role::Button)
                .px(px(10.))
                .h(px(sized(24., 30.)))
                .flex()
                .items_center()
                .rounded(px(6.))
                .text_size(px(12.))
                .cursor_pointer()
                .text_color(ca(grey, grey, grey, 1.))
                .when(!measured && pick == me, |d| d.bg(white_a(0.12)))
                .child(record_moved(ends[me as usize].clone()))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if let Some(f) = this.fmt.as_mut() {
                            f.pick = me;
                        }
                        cx.notify();
                    }),
                )
                .child(label)
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .id("fmt-back")
                    .role(gpui::Role::Button)
                    .aria_label(crate::t::composer_fmt_back())
                    .flex()
                    .items_center()
                    .h(px(sized(24., 34.)))
                    .gap(px(6.))
                    .cursor_pointer()
                    .text_color(c(0xffffff))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.fmt_go(Page::Colors, cx);
                        }),
                    )
                    .child(gpui::svg().path("icons/chevron-left.svg").size(px(14.)).text_color(c(0xb2b2b2)))
                    .child(title),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .children(extra)
                    .child(
                        div()
                            .relative()
                            .flex()
                            .p(px(2.))
                            .rounded(px(8.))
                            .bg(white_a(0.05))
                            .children(pill)
                            .child(record_moved(boxed))
                            .child(tab("fmt-wheel", crate::t::composer_fmt_wheel(), Pick::Wheel, cx))
                            .child(tab("fmt-sliders", crate::t::composer_fmt_sliders(), Pick::Sliders, cx)),
                    ),
            )
            .into_any_element()
    }

    /// The wheel or the three sliders, for the colour being edited.
    fn fmt_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let hsv = self.fmt_colour();
        let rgb = rgb_of(hsv);
        let Some(f) = self.fmt.as_mut() else { return div().into_any_element() };
        // Thumbs glide to a picked colour and stick to a dragging pointer. Both pickers' are
        // kept current, so switching between them shows no stale travel.
        let secs = if f.drag.is_some() { 0. } else { MOVE_SECS };
        let at = [
            hsv[1] * hsv[0].to_radians().cos(),
            hsv[1] * hsv[0].to_radians().sin(),
            hsv[2],
            rgb[0] as f32 / 255.,
            rgb[1] as f32 / 255.,
            rgb[2] as f32 / 255.,
        ];
        let mut moving = false;
        let at: [f32; 6] = std::array::from_fn(|i| {
            let (v, m) = f.motion.thumbs[i].toward(at[i], secs);
            moving |= m;
            v
        });
        let (_, pill_moving) = f.motion.pill.toward(f.pick as u8 as f32, MOVE_SECS);
        let (mut t, mut dir) = (1., 0.);
        if let Some((since, d)) = f.motion.pick_in {
            (t, dir) = (progress(since, MOVE_SECS), d);
            if t >= 1. {
                f.motion.pick_in = None;
            }
        }
        if moving || pill_moving || t < 1. {
            window.request_animation_frame();
        }
        let body = self.fmt_picker_body(hsv, at, cx);
        slide_in(body, dir, t)
    }

    fn fmt_picker_body(&self, hsv: [f32; 3], at: [f32; 6], cx: &mut Context<Self>) -> AnyElement {
        let Some(f) = self.fmt.as_ref() else { return div().into_any_element() };
        let rgb = rgb_of(hsv);
        if f.pick == Pick::Sliders {
            let mut col = div().flex().flex_col().gap(px(10.));
            for (i, name) in ["R", "G", "B"].into_iter().enumerate() {
                let (lo, hi) = {
                    let (mut a, mut b) = (rgb, rgb);
                    a[i] = 0;
                    b[i] = 255;
                    (hsla(a), hsla(b))
                };
                col = col.child(self.fmt_slider(
                    SharedString::from(name),
                    at[3 + i],
                    SharedString::from(rgb[i].to_string()),
                    gpui::linear_gradient(90., gpui::linear_color_stop(lo, 0.), gpui::linear_color_stop(hi, 1.)).into(),
                    Some(Drag::Channel(i)),
                    f.channels[i].clone(),
                    cx,
                ));
            }
            return col.into_any_element();
        }
        let scale = 2;
        let disc = f.disc;
        let side = (disc as u32) * scale;
        let (cxp, cyp) = (at[0], at[1]);
        let r = disc / 2.;
        let thumb = THUMB;
        let bounds = f.wheel.clone();
        let record = canvas_record(bounds);
        let wheel = div()
            .id("fmt-wheel-disc")
            .relative()
            .size(px(disc))
            .cursor_crosshair()
            .child(crate::pic::img_plain(wheel_image(side)).size(px(disc)).rounded_full())
            .child(div().absolute().inset_0().rounded_full().bg(ca(0, 0, 0, 1. - hsv[2])))
            .child(
                div()
                    .absolute()
                    .left(px(r + cxp * r - thumb / 2.))
                    .top(px(r + cyp * r - thumb / 2.))
                    .size(px(thumb))
                    .rounded_full()
                    .border_2()
                    .border_color(c(0xffffff))
                    .bg(hsla(rgb))
                    .shadow(vec![gpui::BoxShadow {
                        color: ca(0, 0, 0, 0.6),
                        offset: point(px(0.), px(1.)),
                        blur_radius: px(3.),
                        spread_radius: px(0.),
                        inset: false,
                    }]),
            )
            .child(record)
            .children(self.fmt_finger(Drag::Wheel, cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, e: &gpui::MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    this.fmt_press(Drag::Wheel, e.position, window, cx);
                }),
            );
        let full = hsla(rgb_of([hsv[0], hsv[1], 1.]));
        let value = self.fmt_slider(
            crate::t::composer_fmt_brightness(),
            at[2],
            SharedString::from(format!("{}%", (hsv[2] * 100.).round())),
            gpui::linear_gradient(90., gpui::linear_color_stop(c(0x000000), 0.), gpui::linear_color_stop(full, 1.)).into(),
            Some(Drag::Value),
            f.value.clone(),
            cx,
        );
        div().flex().flex_col().items_center().gap(px(12.)).child(wheel).child(div().w_full().child(value)).into_any_element()
    }

    fn fmt_slider(
        &self,
        label: SharedString,
        frac: f32,
        shown: SharedString,
        track: gpui::Background,
        drag: Option<Drag>,
        bounds: Rc<Cell<Bounds<Pixels>>>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(drag) = drag else { return div().into_any_element() };
        let thumb = THUMB;
        let rec = canvas_record(bounds);
        let tall = sized(16., 28.);
        let bar = div()
            .id(SharedString::from(format!("fmt-slider-{label}")))
            .relative()
            .flex_1()
            .h(px(tall))
            .cursor_pointer()
            .child(div().absolute().left_0().right_0().top(px(tall / 2. - 4.)).h(px(8.)).rounded_full().bg(track))
            .child(
                div()
                    .absolute()
                    .top(px((tall - thumb) / 2.))
                    .left(gpui::relative(frac))
                    .ml(px(-thumb * frac))
                    .size(px(thumb))
                    .rounded_full()
                    .border_2()
                    .border_color(c(0xffffff))
                    .bg(ca(0, 0, 0, 0.35)),
            )
            .child(rec)
            .children(self.fmt_finger(drag, cx))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, e: &gpui::MouseDownEvent, window, cx| {
                    cx.stop_propagation();
                    this.fmt_press(drag, e.position, window, cx);
                }),
            );
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(div().w(px(if label.len() == 1 { 12. } else { 66. })).text_size(px(12.)).child(label))
            .child(bar)
            .child(div().w(px(36.)).text_size(px(12.)).text_color(c(0xffffff)).child(shown))
            .into_any_element()
    }

    /// The colour as the people reading it see it, once their readability floor is applied.
    fn fmt_preview(&self, cx: &mut Context<Self>) -> AnyElement {
        let sample = crate::t::composer_fmt_sample();
        let paint = self.fmt_current();
        let (codes, tint) = match &paint {
            Some(Paint::Gradient(a, b)) => (vec![a.clone(), b.clone()], None::<Hsla>),
            Some(Paint::Solid(h)) => (vec![h.clone()], Some(crate::textcolor::swatch(h))),
            _ => (Vec::new(), None),
        };
        let mut shown = div().flex().items_center().text_size(px(11.)).text_color(c(0x757575));
        for (i, code) in codes.into_iter().enumerate() {
            if i > 0 {
                shown = shown.child("→");
            }
            shown = shown.child(self.fmt_code(i, code, cx));
        }
        let body = match (&paint, tint) {
            (_, Some(t)) => div().text_color(t).child(sample).into_any_element(),
            (Some(Paint::Gradient(a, b)), _) => {
                crate::kit::gradient_text_in(&sample, 0., 0., crate::textcolor::swatch(a), crate::textcolor::swatch(b)).into_any_element()
            }
            _ => div().child(sample).into_any_element(),
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(30.))
            .pl(px(10.))
            .pr(px(5.))
            .rounded(px(8.))
            .bg(c(0x101010))
            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(body))
            .child(shown)
            .into_any_element()
    }

    fn fmt_custom(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let picker = self.fmt_picker(window, cx);
        let head = self.fmt_header(crate::t::composer_fmt_custom(), None, cx);
        div()
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(head)
            .child(picker)
            .child(self.fmt_preview(cx))
            .child(self.fmt_follow(cx))
            .into_any_element()
    }

    fn fmt_gradient(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let picker = self.fmt_picker(window, cx);
        let (ends, end) = self.fmt.as_ref().map_or(([[0.; 3]; 2], 0), |f| (f.ends, f.end));
        let rgbs = ends.map(rgb_of);
        let swap = div()
            .id("fmt-swap")
            .role(gpui::Role::Button)
            .aria_label(crate::t::composer_fmt_swap())
            .size(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(6.))
            .cursor_pointer()
            .hover(|d| d.bg(white_a(0.08)))
            .tooltip(crate::kit::tooltip(crate::t::composer_fmt_swap()))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    if let Some(f) = this.fmt.as_mut() {
                        f.ends.swap(0, 1);
                    }
                    if let Some(p) = this.fmt_current() {
                        this.fmt_paint(p, window, cx);
                    }
                }),
            )
            .child(gpui::svg().path("ui/fmt-swap.svg").size(px(14.)).text_color(c(0xb2b2b2)))
            .into_any_element();
        let head = self.fmt_header(crate::t::composer_fmt_gradient(), Some(swap), cx);
        let stop = |i: usize, cx: &mut Context<Self>| {
            let picked = end == i;
            div()
                .id(SharedString::from(format!("fmt-end-{i}")))
                .role(gpui::Role::Button)
                .aria_label(if i == 0 { crate::t::composer_fmt_from() } else { crate::t::composer_fmt_to() })
                .size(px(26.))
                .rounded_full()
                .cursor_pointer()
                .border_2()
                .border_color(if picked { c(0xffffff) } else { white_a(0.3) })
                .bg(hsla(rgbs[i]))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if let Some(f) = this.fmt.as_mut() {
                            f.end = i;
                            f.live = false;
                        }
                        cx.notify();
                    }),
                )
        };
        let bar = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(stop(0, cx))
            .child(
                div()
                    .flex_1()
                    .h(px(12.))
                    .rounded_full()
                    .bg(gpui::linear_gradient(90., gpui::linear_color_stop(hsla(rgbs[0]), 0.), gpui::linear_color_stop(hsla(rgbs[1]), 1.))),
            )
            .child(stop(1, cx));
        let presets = div().flex().justify_between().children(self.fmt_swatches(None, sized(18., 24.), cx, |this, hex, window, cx| {
            let rgb = rgb_from_hex(hex);
            let keep = this.fmt_colour()[0];
            this.fmt_set(hsv_of(rgb, keep), window, cx);
        }));
        div()
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(head)
            .child(bar)
            .child(presets)
            .child(picker)
            .child(self.fmt_preview(cx))
            .child(self.fmt_follow(cx))
            .into_any_element()
    }
}

/// Records the box a control is drawn in, for turning a pointer into a value.
fn canvas_record(into: Rc<Cell<Bounds<Pixels>>>) -> gpui::Canvas<()> {
    gpui::canvas(move |b, _, _| into.set(b), |_, _, _, _| {}).absolute().inset_0()
}

/// [`canvas_record`] for a box others are placed by: a first or changed measure asks for a frame.
fn record_moved(into: Rc<Cell<Bounds<Pixels>>>) -> gpui::Canvas<()> {
    gpui::canvas(
        move |b, window, _| {
            if into.get().size != b.size {
                window.request_animation_frame();
            }
            into.set(b);
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0()
}

/// The card over the window at its spot.
fn fmt_float(shot: &Snapshot, card: AnyElement) -> AnyElement {
    let corner = if shot.above { Anchor::BottomLeft } else { Anchor::TopLeft };
    gpui::deferred(gpui::anchored().position(shot.at).anchor(corner).snap_to_window_with_margin(px(8.)).child(card))
        .with_priority(3)
        .into_any_element()
}

fn rainbow_label(text: &str) -> AnyElement {
    use vector_core::text_color::{ColorSpan, Effect};
    let glyphs: Vec<&str> = unicode_segmentation::UnicodeSegmentation::graphemes(text, true).collect();
    let span = ColorSpan { from: 0, to: glyphs.len() as u32, effect: Effect::Rainbow, colors: Vec::new() };
    let palette = crate::textcolor::Palette::new(&span, glyphs.len());
    div()
        .flex()
        .children(glyphs.into_iter().enumerate().map(|(i, g)| div().text_color(palette.at(i)).child(SharedString::from(g.to_string()))))
        .into_any_element()
}

fn gradient_label(text: &str) -> AnyElement {
    crate::kit::gradient_text_in(text, 0., 0., ca(0xd9, 0x81, 0xe6, 1.), ca(0x4f, 0xb9, 0xf7, 1.)).into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_round_trips_through_rgb() {
        for rgb in [[255, 0, 0], [0, 255, 0], [12, 200, 99], [255, 255, 255], [0, 0, 0], [128, 64, 200]] {
            let back = rgb_of(hsv_of(rgb, 0.));
            for k in 0..3 {
                assert!((back[k] as i32 - rgb[k] as i32).abs() <= 1, "{rgb:?} -> {back:?}");
            }
        }
        assert_eq!(rgb_of([0., 1., 1.]), [255, 0, 0]);
        assert_eq!(rgb_of([120., 1., 1.]), [0, 255, 0]);
        assert_eq!(rgb_of([240., 1., 1.]), [0, 0, 255]);
    }

    #[test]
    fn a_glide_takes_its_first_target_and_moves_to_the_next() {
        let mut g = Glide::default();
        assert_eq!(g.toward(10., 60.), (10., false));
        let (v, moving) = g.toward(20., 60.);
        assert!(moving && (10. ..20.).contains(&v));
        assert_eq!(g.toward(5., 0.), (5., false));
        assert_eq!(g.toward(5., 60.), (5., false));
    }

    #[test]
    fn hex_reads_back() {
        assert_eq!(hex_of([240, 72, 72]), "#f04848");
        assert_eq!(rgb_from_hex("#f04848"), [240, 72, 72]);
    }

    #[test]
    fn typed_codes_read_long_short_and_bare() {
        for text in ["#66ffe6", "66FFE6", "  #66ffe6;\t", "#6fe", "6FE"] {
            let want = if text.trim().trim_start_matches('#').len() == 3 { [0x66, 0xff, 0xee] } else { [0x66, 0xff, 0xe6] };
            assert_eq!(parse_code(text), Some(want), "{text:?}");
        }
        for text in ["", "#", "66ff", "#66ffe6ff", "+6ffe6", "#66ffg6", "teal"] {
            assert_eq!(parse_code(text), None, "{text:?}");
        }
        assert!(may_be_code("#66f") && may_be_code("#66ff") && may_be_code(""));
        assert!(!may_be_code("#66fg") && !may_be_code("#66ffe6f"));
    }

    #[test]
    fn every_code_survives_the_picker() {
        for r in (0..=255).step_by(5) {
            for g in (0..=255).step_by(3) {
                for b in 0..=255u8 {
                    let rgb = [r as u8, g as u8, b];
                    assert_eq!(rgb_of(hsv_of(rgb, 170.)), rgb);
                }
            }
        }
    }

    #[test]
    fn every_preset_is_a_hex() {
        for p in PRESETS {
            assert_eq!(hex_of(rgb_from_hex(p)), p);
        }
    }
}

//! The format bar over a selection in the composer: marks, quote and colour as buttons, with a
//! preset palette, a custom picker (wheel or sliders) and a two-ended gradient editor. Every
//! button writes the same markup the shortcuts do, so the text stays what gets sent.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use gpui::prelude::*;
use gpui::{AnyElement, Anchor, Bounds, Context, Hsla, MouseButton, Pixels, Point, RenderImage, SharedString, Window, div, point, px};

use super::TextInput;
use crate::marks::{self, Paint};
use crate::theme::*;

const CARD_W: f32 = 300.;
const ROW_H: f32 = 44.;
/// Clear of the composer's focus glow, which is drawn outside the text field.
const GAP: f32 = 22.;
const TALLEST: f32 = 470.;
const WHEEL: f32 = 132.;

/// The swatches offered first.
const PRESETS: [&str; 12] = [
    "#f04848", "#f3a93a", "#fbd84a", "#6cf94a", "#3f8a85", "#4fb9f7", "#5b7fdd", "#d981e6", "#ef6fb0", "#f08a5d", "#ffffff", "#bdbdbd",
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

/// The bar's own state; the selection and text stay the input's.
pub struct Bar {
    pub page: Page,
    pick: Pick,
    /// Hue (degrees), saturation and value of the custom colour and of each gradient end.
    solo: [f32; 3],
    ends: [[f32; 3]; 2],
    end: usize,
    drag: Option<Drag>,
    /// An undo step is already open for the colour being dragged.
    live: bool,
    /// The selection this bar last wrote, so an edit from elsewhere closes the step.
    wrote: Option<Range<usize>>,
    /// Where the card was put when it opened and the selection it was put for: it stays there
    /// while the bar's own writes reflow the text under it.
    placed: Option<(Place, Range<usize>)>,
    wheel: Rc<Cell<Bounds<Pixels>>>,
    value: Rc<Cell<Bounds<Pixels>>>,
    channels: [Rc<Cell<Bounds<Pixels>>>; 3],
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
            live: false,
            wrote: None,
            placed: None,
            wheel: cell(),
            value: cell(),
            channels: [cell(), cell(), cell()],
        }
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

    fn fmt_shown(&self, window: &Window) -> bool {
        let Some(_) = &self.fmt else { return false };
        !cfg!(target_os = "android")
            && !self.look.masked
            && !self.selected_range.is_empty()
            && !self.is_selecting
            && self.marked_range.is_none()
            && self.focus_handle.is_focused(window)
            && self.content.get(self.selected_range.clone()).is_some_and(|s| s.chars().any(|c| !c.is_whitespace()))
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
        if !self.fmt_shown(window) {
            if let Some(f) = self.fmt.as_mut() {
                f.page = Page::Bar;
                f.drag = None;
                f.live = false;
                f.placed = None;
            }
            return None;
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
        let margin = px(8.);
        let corner = if above { Anchor::BottomLeft } else { Anchor::TopLeft };
        let card = self.fmt_card(above, cx);
        Some(
            gpui::deferred(gpui::anchored().position(point(x, y)).anchor(corner).snap_to_window_with_margin(margin).child(card))
                .with_priority(3)
                .into_any_element(),
        )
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

    fn fmt_card(&mut self, above: bool, cx: &mut Context<Self>) -> AnyElement {
        let content = self.content.clone();
        let sel = self.selected_range.clone();
        let page = self.fmt.as_ref().map_or(Page::Bar, |f| f.page);
        let unlocked = self.colors_unlocked;
        let painted = marks::painted(&content, &sel);
        let on = [
            marks::is_on(&content, &sel, "**"),
            marks::is_on(&content, &sel, "*"),
            marks::is_on_pair(&content, &sel, "<u>", "</u>"),
            marks::is_on(&content, &sel, "~~"),
            marks::is_on(&content, &sel, "`"),
            marks::is_on(&content, &sel, "||"),
            marks::is_quoted(&content, &sel),
        ];
        let row = self.fmt_row(on, unlocked, page != Page::Bar, painted.as_ref(), cx);
        let panel = match page {
            Page::Bar => None,
            Page::Colors => Some(self.fmt_colors(painted.as_ref(), cx)),
            Page::Custom => Some(self.fmt_custom(cx)),
            Page::Gradient => Some(self.fmt_gradient(cx)),
        };
        let rule = panel.is_some().then(|| div().h(px(1.)).w_full().bg(white_a(0.06)));
        let mut card = div()
            .id("format-bar")
            .w(px(CARD_W))
            .flex()
            .flex_col()
            .rounded(px(12.))
            .bg(c(0x161618))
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
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation());
        if above {
            card = card.children(panel).children(rule).child(row);
        } else {
            card = card.child(row).children(rule).children(panel);
        }
        card.into_any_element()
    }

    fn fmt_button(&self, id: &'static str, icon: &'static str, tip: SharedString, on: bool, cx: &mut Context<Self>, act: Act) -> AnyElement {
        let tint = if on { c(0xffffff) } else { c(0xb2b2b2) };
        div()
            .id(id)
            .role(gpui::Role::Button)
            .aria_label(tip.clone())
            .size(px(32.))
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
            .child(gpui::svg().path(icon).size(px(18.)).text_color(if on { c(0xffffff) } else { c(0xb2b2b2) }))
            .into_any_element()
    }

    fn fmt_row(&mut self, on: [bool; 7], unlocked: bool, open: bool, painted: Option<&Paint>, cx: &mut Context<Self>) -> AnyElement {
        let mut b = |id, icon, tip: SharedString, on, act| self.fmt_button(id, icon, tip, on, cx, act);
        let mut row = div()
            .h(px(ROW_H))
            .px(px(10.))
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
        if unlocked {
            let wheel = crate::pic::img_plain(wheel_image(48)).size(px(20.)).rounded_full();
            let ring = painted.is_some();
            row = row.child(div().w(px(1.)).h(px(20.)).bg(white_a(0.1))).child(
                div()
                    .id("fmt-colors")
                    .role(gpui::Role::Button)
                    .aria_label(crate::t::composer_fmt_color())
                    .size(px(32.))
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
                let (text, sel) = marks::toggle_pair(&self.content, self.selected_range.clone(), open, shut);
                self.fmt_write(text, sel, window, cx);
            }
            Act::Quote => {
                let (text, sel) = marks::toggle_quote(&self.content, self.selected_range.clone());
                self.fmt_write(text, sel, window, cx);
            }
            Act::Colors => {
                if let Some(f) = self.fmt.as_mut() {
                    f.page = if f.page == Page::Bar { Page::Colors } else { Page::Bar };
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
        self.restore((text.into(), sel.clone()), window, cx);
        if let Some(f) = self.fmt.as_mut() {
            f.wrote = Some(self.selected_range.clone());
        }
    }

    fn fmt_paint(&mut self, with: Paint, window: &mut Window, cx: &mut Context<Self>) {
        let (text, sel) = marks::paint(&self.content, self.selected_range.clone(), &with);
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

    /// Follows the pointer for a drag that started on a picker control, wherever it goes.
    fn fmt_follow(&self, cx: &mut Context<Self>) -> AnyElement {
        let weak = cx.entity().downgrade();
        gpui::canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let (w, u) = (weak.clone(), weak.clone());
                window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, window, cx| {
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

    fn fmt_colors(&mut self, painted: Option<&Paint>, cx: &mut Context<Self>) -> AnyElement {
        let sw = self.fmt_swatches(painted, 28., cx, |this, hex, window, cx| this.fmt_paint(Paint::Solid(hex.into()), window, cx));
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
                .h(px(36.))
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
        let clear = painted.is_some().then(|| {
            div()
                .id("fmt-clear")
                .role(gpui::Role::Button)
                .aria_label(crate::t::composer_fmt_clear())
                .size(px(36.))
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
                        if let Some((text, sel)) = marks::unpaint(&this.content, this.selected_range.clone()) {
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
        let pick = self.fmt.as_ref().map_or(Pick::Wheel, |f| f.pick);
        let tab = |id: &'static str, label: SharedString, me: Pick, cx: &mut Context<Self>| {
            div()
                .id(id)
                .role(gpui::Role::Button)
                .px(px(10.))
                .h(px(24.))
                .flex()
                .items_center()
                .rounded(px(6.))
                .text_size(px(12.))
                .cursor_pointer()
                .when(pick == me, |d| d.bg(white_a(0.12)).text_color(c(0xffffff)))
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
                            .flex()
                            .p(px(2.))
                            .rounded(px(8.))
                            .bg(white_a(0.05))
                            .child(tab("fmt-wheel", crate::t::composer_fmt_wheel(), Pick::Wheel, cx))
                            .child(tab("fmt-sliders", crate::t::composer_fmt_sliders(), Pick::Sliders, cx)),
                    ),
            )
            .into_any_element()
    }

    /// The wheel or the three sliders, for the colour being edited.
    fn fmt_picker(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(f) = self.fmt.as_ref() else { return div().into_any_element() };
        let hsv = self.fmt_colour();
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
                    rgb[i] as f32 / 255.,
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
        let side = (WHEEL as u32) * scale;
        let (cxp, cyp) = (hsv[1] * hsv[0].to_radians().cos(), hsv[1] * hsv[0].to_radians().sin());
        let r = WHEEL / 2.;
        let thumb = THUMB;
        let bounds = f.wheel.clone();
        let record = canvas_record(bounds);
        let wheel = div()
            .id("fmt-wheel-disc")
            .relative()
            .size(px(WHEEL))
            .cursor_crosshair()
            .child(crate::pic::img_plain(wheel_image(side)).size(px(WHEEL)).rounded_full())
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
            hsv[2],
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
        let bar = div()
            .id(SharedString::from(format!("fmt-slider-{label}")))
            .relative()
            .flex_1()
            .h(px(16.))
            .cursor_pointer()
            .child(div().absolute().left_0().right_0().top(px(4.)).h(px(8.)).rounded_full().bg(track))
            .child(
                div()
                    .absolute()
                    .top(px(0.))
                    .left(gpui::relative(frac))
                    .ml(px(-thumb * frac))
                    .size(px(thumb))
                    .rounded_full()
                    .border_2()
                    .border_color(c(0xffffff))
                    .bg(ca(0, 0, 0, 0.35)),
            )
            .child(rec)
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
    fn fmt_preview(&self) -> AnyElement {
        let sample = crate::t::composer_fmt_sample();
        let paint = self.fmt_current();
        let (hex, tint) = match &paint {
            Some(Paint::Gradient(a, b)) => (format!("{a} → {b}"), None::<Hsla>),
            Some(Paint::Solid(h)) => (h.clone(), Some(crate::textcolor::swatch(h))),
            _ => (String::new(), None),
        };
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
            .px(px(10.))
            .rounded(px(8.))
            .bg(c(0x101010))
            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(body))
            .child(div().text_size(px(11.)).text_color(c(0x757575)).child(SharedString::from(hex)))
            .into_any_element()
    }

    fn fmt_custom(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let head = self.fmt_header(crate::t::composer_fmt_custom(), None, cx);
        div()
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(head)
            .child(self.fmt_picker(cx))
            .child(self.fmt_preview())
            .child(self.fmt_follow(cx))
            .into_any_element()
    }

    fn fmt_gradient(&mut self, cx: &mut Context<Self>) -> AnyElement {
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
        let presets = div().flex().justify_between().children(self.fmt_swatches(None, 18., cx, |this, hex, window, cx| {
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
            .child(self.fmt_picker(cx))
            .child(self.fmt_preview())
            .child(self.fmt_follow(cx))
            .into_any_element()
    }
}

/// Records the box a control is drawn in, for turning a pointer into a value.
fn canvas_record(into: Rc<Cell<Bounds<Pixels>>>) -> gpui::Canvas<()> {
    gpui::canvas(move |b, _, _| into.set(b), |_, _, _, _| {}).absolute().inset_0()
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
    fn hex_reads_back() {
        assert_eq!(hex_of([240, 72, 72]), "#f04848");
        assert_eq!(rgb_from_hex("#f04848"), [240, 72, 72]);
    }

    #[test]
    fn every_preset_is_a_hex() {
        for p in PRESETS {
            assert_eq!(hex_of(rgb_from_hex(p)), p);
        }
    }
}

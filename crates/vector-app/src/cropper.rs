//! `Cropper`: a square, fixed-aspect or free cut of a picture, moved, resized from a corner (or, when free, an
//! edge) or drawn afresh. It answers with a rectangle in the picture's own pixels.

use std::sync::Arc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{AnimationExt, Bounds, Context, EventEmitter, FocusHandle, Hsla, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Point, RenderImage, SharedString, TouchPhase, Window, canvas, div, point, px};
use crate::pic::img;
use vector_core::image_crop::CropRect;

use crate::theme::{PRIMARY, RUBIK, c};

/// Display px: below this the corner dots crowd out the middle a move grabs.
const MIN_EDGE: f32 = 36.;
/// The dots sit 7px outside the box; the picture is fitted inside this margin so they stay in.
const INSET: f32 = 10.;
/// How far from a corner or side a finger still takes hold of it.
const REACH: f32 = 28.;
const CARD_BG: u32 = 0x0b0b0b;

pub enum Answer {
    Crop(CropRect),
    Cancel,
}

impl EventEmitter<Answer> for Cropper {}

#[derive(Clone, Copy, Default, PartialEq)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

enum Gesture {
    /// The grab point less the box's corner.
    Move(Point<f32>),
    /// The corner that stays put.
    Resize(Point<f32>),
    /// One side follows the pointer: left, right, top or bottom.
    Edge(Side),
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// The shapes a free cropper offers: width over height, None for any.
const SHAPES: [(&str, Option<f32>); 6] = [("free", None), ("original", None), ("1:1", Some(1.)), ("4:3", Some(4. / 3.)), ("16:9", Some(16. / 9.)), ("9:16", Some(9. / 16.))];

pub struct Cropper {
    focus: FocusHandle,
    image: Arc<RenderImage>,
    /// The picture's size, upright.
    natural: (u32, u32),
    title: SharedString,
    hint: SharedString,
    round: bool,
    /// Width over height of the cut; None draws any shape.
    aspect: Option<f32>,
    /// Offers the shapes in `SHAPES`, and shows the stage large instead of the preview chips.
    shapes: Option<&'static str>,
    stage: Bounds<Pixels>,
    /// The fitted picture and the box, in stage px.
    img: Rect,
    crop: Rect,
    gesture: Option<Gesture>,
    /// From the finger to the corner or side it holds, so nothing jumps to it.
    slip: Point<f32>,
}

impl Cropper {
    pub fn new(
        image: Arc<RenderImage>,
        natural: (u32, u32),
        title: impl Into<SharedString>,
        hint: impl Into<SharedString>,
        round: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            focus,
            image,
            natural,
            title: title.into(),
            hint: hint.into(),
            round,
            aspect: Some(1.),
            shapes: None,
            stage: Bounds::default(),
            img: Rect::default(),
            crop: Rect::default(),
            gesture: None,
            slip: Point::default(),
        }
    }

    /// A cut of this width over height instead of a square; never round.
    pub fn aspect(mut self, aspect: f32) -> Self {
        self.aspect = Some(aspect.max(0.05));
        self.round = false;
        self
    }

    /// Any shape, starting from the whole picture, with the shapes offered.
    pub fn free(mut self) -> Self {
        self.aspect = None;
        self.shapes = Some("free");
        self.round = false;
        self
    }

    fn k(&self) -> f32 {
        self.aspect.unwrap_or(1.)
    }

    fn max_w(&self) -> f32 {
        self.img.w.min(self.img.h * self.k())
    }

    fn min_w(&self) -> f32 {
        self.max_w().min(MIN_EDGE * self.k().max(1.))
    }

    fn shape(&mut self, name: &'static str, aspect: Option<f32>) {
        self.shapes = Some(name);
        self.aspect = match name {
            "original" => Some(self.natural.0.max(1) as f32 / self.natural.1.max(1) as f32),
            _ => aspect,
        };
        let i = self.img;
        let (cx, cy) = (self.crop.x + self.crop.w / 2., self.crop.y + self.crop.h / 2.);
        let (w, h) = match self.aspect {
            Some(k) => (self.max_w(), self.max_w() / k),
            None => (i.w, i.h),
        };
        self.crop = Rect {
            x: (cx - w / 2.).clamp(i.x, i.x + i.w - w),
            y: (cy - h / 2.).clamp(i.y, i.y + i.h - h),
            w,
            h,
        };
    }

    fn lay_out(&mut self, stage: Bounds<Pixels>) {
        self.stage = stage;
        let (sw, sh) = (f32::from(stage.size.width), f32::from(stage.size.height));
        let (nw, nh) = (self.natural.0.max(1) as f32, self.natural.1.max(1) as f32);
        let scale = ((sw - INSET * 2.) / nw).min((sh - INSET * 2.) / nh);
        let (w, h) = ((nw * scale).round(), (nh * scale).round());
        self.img = Rect {
            x: ((sw - w) / 2.).round(),
            y: ((sh - h) / 2.).round(),
            w,
            h,
        };
        let (bw, bh) = match self.aspect {
            Some(k) => (self.max_w(), self.max_w() / k),
            None => (w, h),
        };
        self.crop = Rect {
            x: self.img.x + (w - bw) / 2.,
            y: self.img.y + (h - bh) / 2.,
            w: bw,
            h: bh,
        };
    }

    /// The box in the picture's pixels.
    fn rect(&self) -> Option<CropRect> {
        if self.img.w <= 0. {
            return None;
        }
        let (nw, nh) = self.natural;
        let k = nw as f32 / self.img.w;
        let w = ((self.crop.w * k).round() as u32).min(nw).max(1);
        let h = ((self.crop.h * k).round() as u32).min(nh).max(1);
        Some(CropRect {
            x: (((self.crop.x - self.img.x) * k).round().max(0.) as u32).min(nw - w),
            y: (((self.crop.y - self.img.y) * k).round().max(0.) as u32).min(nh - h),
            w,
            h,
            sw: Some(nw),
            sh: Some(nh),
        })
    }

    fn local(&self, p: Point<Pixels>) -> Point<f32> {
        point(
            f32::from(p.x - self.stage.origin.x),
            f32::from(p.y - self.stage.origin.y),
        )
    }

    fn inside_img(&self, p: Point<f32>) -> bool {
        p.x >= self.img.x
            && p.x <= self.img.x + self.img.w
            && p.y >= self.img.y
            && p.y <= self.img.y + self.img.h
    }

    /// What a finger landing on `p` takes hold of. A fingertip hides the dots and bars, so it
    /// needn't land on them.
    fn grab(&mut self, p: Point<f32>) {
        let b = self.crop;
        // Which end of the box along one axis, if either; the middle third always moves the box.
        let end = |p: f32, from: f32, len: f32| {
            let reach = -REACH..=REACH.min(len / 3.);
            if reach.contains(&(p - from)) {
                Some(false)
            } else {
                reach.contains(&(from + len - p)).then_some(true)
            }
        };
        let (x, y) = (end(p.x, b.x, b.w), end(p.y, b.y, b.h));
        let across = p.x >= b.x && p.x <= b.x + b.w;
        let along = p.y >= b.y && p.y <= b.y + b.h;
        let (left, top, right, bottom) = (b.x, b.y, b.x + b.w, b.y + b.h);
        self.slip = Point::default();
        self.gesture = match (x, y) {
            (Some(r), Some(d)) => {
                self.slip = point(if r { right } else { left } - p.x, if d { bottom } else { top } - p.y);
                Some(Gesture::Resize(point(if r { left } else { right }, if d { top } else { bottom })))
            }
            (Some(r), None) if along && self.aspect.is_none() => {
                self.slip.x = if r { right } else { left } - p.x;
                Some(Gesture::Edge(if r { Side::Right } else { Side::Left }))
            }
            (None, Some(d)) if across && self.aspect.is_none() => {
                self.slip.y = if d { bottom } else { top } - p.y;
                Some(Gesture::Edge(if d { Side::Bottom } else { Side::Top }))
            }
            _ if across && along => Some(Gesture::Move(point(p.x - b.x, p.y - b.y))),
            _ if self.inside_img(p) => Some(Gesture::Resize(p)),
            _ => None,
        };
    }

    fn finger(&mut self, phase: TouchPhase, at: Point<Pixels>, cx: &mut Context<Self>) {
        match phase {
            TouchPhase::Started => self.grab(self.local(at)),
            TouchPhase::Moved => self.drag(self.local(at) + self.slip),
            TouchPhase::Ended | TouchPhase::Cancelled => self.gesture = None,
        }
        cx.notify();
    }

    fn drag(&mut self, p: Point<f32>) {
        let i = self.img;
        match self.gesture {
            Some(Gesture::Move(g)) => {
                self.crop.x = (p.x - g.x).clamp(i.x, i.x + i.w - self.crop.w);
                self.crop.y = (p.y - g.y).clamp(i.y, i.y + i.h - self.crop.h);
            }
            Some(Gesture::Resize(a)) if self.aspect.is_none() => {
                let (right, down) = (p.x >= a.x, p.y >= a.y);
                let room_w = if right { i.x + i.w - a.x } else { a.x - i.x };
                let room_h = if down { i.y + i.h - a.y } else { a.y - i.y };
                let w = (p.x - a.x).abs().min(room_w).max(MIN_EDGE.min(room_w));
                let h = (p.y - a.y).abs().min(room_h).max(MIN_EDGE.min(room_h));
                self.crop = Rect {
                    x: if right { a.x } else { a.x - w },
                    y: if down { a.y } else { a.y - h },
                    w,
                    h,
                };
            }
            Some(Gesture::Edge(side)) => {
                let b = self.crop;
                let (right, bottom) = (b.x + b.w, b.y + b.h);
                match side {
                    Side::Left => {
                        let x = p.x.clamp(i.x, right - MIN_EDGE);
                        self.crop = Rect { x, w: right - x, ..b };
                    }
                    Side::Right => self.crop.w = (p.x.clamp(b.x + MIN_EDGE, i.x + i.w)) - b.x,
                    Side::Top => {
                        let y = p.y.clamp(i.y, bottom - MIN_EDGE);
                        self.crop = Rect { y, h: bottom - y, ..b };
                    }
                    Side::Bottom => self.crop.h = (p.y.clamp(b.y + MIN_EDGE, i.y + i.h)) - b.y,
                }
            }
            Some(Gesture::Resize(a)) => {
                let (right, down) = (p.x >= a.x, p.y >= a.y);
                // The anchor stays put; the box grows toward the pointer only as far as the picture allows.
                let room_w = if right { i.x + i.w - a.x } else { a.x - i.x };
                let room_h = if down { i.y + i.h - a.y } else { a.y - i.y };
                let k = self.k();
                let w = (p.x - a.x)
                    .abs()
                    .max((p.y - a.y).abs() * k)
                    .min(room_w)
                    .min(room_h * k)
                    .max(self.min_w());
                self.crop = Rect {
                    x: if right { a.x } else { a.x - w },
                    y: if down { a.y } else { a.y - w / k },
                    w,
                    h: w / k,
                };
                let w = self.crop.w.clamp(self.min_w(), self.max_w());
                let h = w / k;
                self.crop = Rect {
                    x: self.crop.x.clamp(i.x, i.x + i.w - w),
                    y: self.crop.y.clamp(i.y, i.y + i.h - h),
                    w,
                    h,
                };
            }
            None => {}
        }
    }

    fn answer(&mut self, crop: bool, cx: &mut Context<Self>) {
        match crop.then(|| self.rect()).flatten() {
            Some(r) => cx.emit(Answer::Crop(r)),
            None if !crop => cx.emit(Answer::Cancel),
            None => {}
        }
    }
}

/// `area` filled with `color` everywhere but `hole` (a circle, or a square when not `round`).
fn surround(
    area: Bounds<Pixels>,
    hole: Bounds<Pixels>,
    round: bool,
    color: Hsla,
    window: &mut Window,
) {
    let mut b = PathBuilder::fill();
    let (o, s) = (area.origin, area.size);
    b.add_polygon(
        &[
            o,
            point(o.x + s.width, o.y),
            point(o.x + s.width, o.y + s.height),
            point(o.x, o.y + s.height),
        ],
        true,
    );
    let (x, y, w, h) = (
        hole.origin.x,
        hole.origin.y,
        hole.size.width,
        hole.size.height,
    );
    if round {
        let (cx, cy, r) = (x + w / 2., y + h / 2., w / 2.);
        let k = r * 0.552_284_8;
        b.move_to(point(cx + r, cy));
        b.cubic_bezier_to(
            point(cx, cy + r),
            point(cx + r, cy + k),
            point(cx + k, cy + r),
        );
        b.cubic_bezier_to(
            point(cx - r, cy),
            point(cx - k, cy + r),
            point(cx - r, cy + k),
        );
        b.cubic_bezier_to(
            point(cx, cy - r),
            point(cx - r, cy - k),
            point(cx - k, cy - r),
        );
        b.cubic_bezier_to(
            point(cx + r, cy),
            point(cx + k, cy - r),
            point(cx + r, cy - k),
        );
        b.close();
    } else {
        b.add_polygon(
            &[
                point(x, y),
                point(x + w, y),
                point(x + w, y + h),
                point(x, y + h),
            ],
            true,
        );
    }
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn button(id: &'static str, label: SharedString, primary: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px(px(22.))
        .py(px(9.))
        .rounded(px(10.))
        .border_1()
        .text_size(px(13.))
        .line_height(px(15.))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .cursor_pointer()
        .map(|d| {
            if primary {
                d.bg(c(crate::theme::ACCENT).opacity(0.18))
                    .border_color(c(PRIMARY))
                    .text_color(c(PRIMARY))
                    .hover(|s| s.bg(c(crate::theme::ACCENT).opacity(0.3)))
            } else {
                d.bg(c(0x141414).opacity(0.85))
                    .border_color(gpui::white().opacity(0.14))
                    .text_color(c(0xffffff))
                    .hover(|s| s.bg(c(0x2a2a2a)).border_color(gpui::white().opacity(0.28)))
            }
        })
        .child(label)
}

/// A bar on one side of a free box: dragging it moves only that side.
fn edge(id: &'static str, side: Side, cx: &mut Context<Cropper>) -> gpui::Stateful<gpui::Div> {
    let across = matches!(side, Side::Top | Side::Bottom);
    div()
        .id(id)
        .absolute()
        .flex()
        .items_center()
        .justify_center()
        .map(|d| match side {
            Side::Left => d.left(px(-12.)).top(px(18.)).bottom(px(18.)).w(px(24.)),
            Side::Right => d.right(px(-12.)).top(px(18.)).bottom(px(18.)).w(px(24.)),
            Side::Top => d.top(px(-12.)).left(px(18.)).right(px(18.)).h(px(24.)),
            Side::Bottom => d.bottom(px(-12.)).left(px(18.)).right(px(18.)).h(px(24.)),
        })
        .cursor(if across { gpui::CursorStyle::ResizeUpDown } else { gpui::CursorStyle::ResizeLeftRight })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |v, _: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                v.gesture = Some(Gesture::Edge(side));
            }),
        )
        .child(
            div()
                .rounded_full()
                .bg(c(0xffffff))
                .border_1()
                .border_color(gpui::black().opacity(0.55))
                .map(|d| if across { d.w(px(22.)).h(px(5.)) } else { d.w(px(5.)).h(px(22.)) }),
        )
}

impl Render for Cropper {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let narrow = f32::from(window.viewport_size().width) <= 640.;
        let vh = f32::from(window.viewport_size().height);
        let large = self.shapes.is_some();
        let (free, dragging) = (self.aspect.is_none(), self.gesture.is_some());
        let me = cx.entity().downgrade();
        let (i, b, round) = (self.img, self.crop, self.round);
        let ready = i.w > 0.;

        let measure = canvas(
            move |bounds, _, cx| {
                me.update(cx, |v, cx| {
                    if v.stage.size != bounds.size {
                        v.lay_out(bounds);
                        cx.notify();
                    } else {
                        v.stage = bounds;
                    }
                })
                .ok();
            },
            move |bounds, _, window, _| {
                if ready {
                    let hole = Bounds::new(
                        bounds.origin + point(px(b.x), px(b.y)),
                        gpui::size(px(b.w), px(b.h)),
                    );
                    surround(bounds, hole, round, gpui::black().opacity(0.6), window);
                }
            },
        )
        .absolute()
        .inset_0();

        let edges = free.then(|| {
            [
                edge("crop-l", Side::Left, cx),
                edge("crop-r", Side::Right, cx),
                edge("crop-t", Side::Top, cx),
                edge("crop-b", Side::Bottom, cx),
            ]
        });
        let handle = |corner: &'static str, x: bool, y: bool| {
            div()
                .id(corner)
                .absolute()
                .size(px(18.))
                .rounded_full()
                .border_2()
                .border_color(gpui::black().opacity(0.55))
                .child(div().size_full().rounded_full().bg(c(0xffffff)))
                .map(|d| if x { d.right(px(-9.)) } else { d.left(px(-9.)) })
                .map(|d| if y { d.bottom(px(-9.)) } else { d.top(px(-9.)) })
                .cursor(if x == y {
                    gpui::CursorStyle::ResizeUpLeftDownRight
                } else {
                    gpui::CursorStyle::ResizeUpRightDownLeft
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |v, _: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        let c = v.crop;
                        v.gesture = Some(Gesture::Resize(point(
                            if x { c.x } else { c.x + c.w },
                            if y { c.y } else { c.y + c.h },
                        )));
                    }),
                )
        };

        let crop_box = div()
            .id("crop-box")
            .absolute()
            .left(px(b.x))
            .top(px(b.y))
            .w(px(b.w))
            .h(px(b.h))
            .border_2()
            .border_color(c(0xffffff))
            .when(round, |d| d.rounded_full())
            .cursor(gpui::CursorStyle::OpenHand)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let p = v.local(e.position);
                    v.gesture = Some(Gesture::Move(point(p.x - v.crop.x, p.y - v.crop.y)));
                }),
            )
            .when(dragging, |d| {
                d.children([(true, 1. / 3.), (true, 2. / 3.), (false, 1. / 3.), (false, 2. / 3.)].map(|(across, at)| {
                    let line = div().absolute().bg(gpui::white().opacity(0.35));
                    if across {
                        line.left_0().right_0().h(px(1.)).top(gpui::relative(at))
                    } else {
                        line.top_0().bottom_0().w(px(1.)).left(gpui::relative(at))
                    }
                }))
            })
            .when_some(edges, |d, e| d.children(e))
            .child(handle("crop-tl", false, false))
            .child(handle("crop-tr", true, false))
            .child(handle("crop-bl", false, true))
            .child(handle("crop-br", true, true));

        let stage = div()
            .id("crop-stage")
            .relative()
            .keep_ltr()
            .when(large, |d| d.flex_none().w_full().h(px(if narrow { (vh * 0.5).min(420.) } else { (vh * 0.6).min(540.) })))
            .when(!large && narrow, |d| d.flex_none().w_full().h(px(260.)))
            .when(!large && !narrow, |d| d.flex_1().h(px(320.)))
            .min_w_0()
            .overflow_hidden()
            .rounded(px(12.))
            .bg(c(0x050505))
            .cursor(gpui::CursorStyle::Crosshair)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let p = v.local(e.position);
                    if v.inside_img(p) {
                        v.gesture = Some(Gesture::Resize(p));
                    }
                }),
            )
            .when(ready, |d| {
                d.child(
                    img(self.image.clone())
                        .absolute()
                        .left(px(i.x))
                        .top(px(i.y))
                        .w(px(i.w))
                        .h(px(i.h)),
                )
            })
            .child(measure)
            .when(ready, |d| {
                let me = cx.weak_entity();
                d.child(crop_box).child(crate::kit::touch_claim("crop-stage", move |phase, at, _, cx| {
                    me.update(cx, |v, cx| v.finger(phase, at, cx)).ok();
                }))
            });
        // Handles and scrim sit on a picture, so the stage keeps its own colours.
        let stage = crate::kit::lit(stage);

        let aspect = self.k();
        let chip = |size: f32| {
            let size = if aspect > 1. { size * 1.25 } else { size };
            let k = if b.w > 0. { size / b.w } else { 0. };
            div()
                .relative()
                .keep_ltr()
                .w(px(size))
                .h(px(size / aspect))
                .overflow_hidden()
                .rounded(px(6.))
                .bg(c(0x050505))
                .when(ready, |d| {
                    d.child(
                        img(self.image.clone())
                            .absolute()
                            .left(px((i.x - b.x) * k))
                            .top(px((i.y - b.y) * k))
                            .w(px(i.w * k))
                            .h(px(i.h * k)),
                    )
                    .when(round, |d| {
                        d.child(
                            canvas(
                                |_, _, _| {},
                                |bounds, _, window, _| {
                                    surround(bounds, bounds, true, c(CARD_BG), window)
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                    })
                })
        };

        let preview = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .flex_none()
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(px(24.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(gpui::white().opacity(0.4))
                    .child(crate::t::crop_preview().to_uppercase()),
            )
            .child(
                div()
                    .flex()
                    .when(!narrow, |d| d.flex_col().w(px(120.)))
                    .when(narrow, |d| d.justify_center())
                    .items_center()
                    .gap(px(12.))
                    .child(chip(96.))
                    .child(chip(48.))
                    .when(aspect <= 1., |d| d.child(chip(24.))),
            );

        let card = div()
            .id("crop-card")
            .font_family(RUBIK)
            .flex()
            .flex_col()
            .gap(px(16.))
            .w_full()
            .max_w(px(if large { 720. } else { 560. }))
            .p(px(20.))
            .bg(c(CARD_BG))
            .border_1()
            .border_color(c(0x2c2e2f))
            .rounded(px(18.))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .child(
                        div()
                            .text_size(px(17.))
                            .line_height(px(24.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(c(0xffffff))
                            .child(self.title.clone()),
                    )
                    .when(!self.hint.is_empty(), |d| {
                        d.child(
                            div()
                                .mt(px(4.))
                                .text_size(px(12.5))
                                .line_height(px(24.))
                                .text_color(gpui::white().opacity(0.5))
                                .child(self.hint.clone()),
                        )
                    }),
            )
            .child(div().flex().when(narrow, |d| d.flex_col()).gap(px(16.)).child(stage).when(!large, |d| d.child(preview)))
            .when_some(self.shapes, |d, on| {
                d.child(div().flex().flex_wrap().gap(px(6.)).children(SHAPES.iter().map(|&(name, aspect)| {
                    let label: SharedString = match name {
                        "free" => crate::t::crop_shape_free(),
                        "original" => crate::t::crop_shape_original(),
                        _ => name.into(),
                    };
                    let chosen = on == name;
                    div()
                        .id(name)
                        .px(px(12.))
                        .py(px(5.))
                        .rounded(px(8.))
                        .text_size(px(12.5))
                        .line_height(px(16.))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .cursor_pointer()
                        .map(|d| {
                            if chosen {
                                let fill = if crate::theme::on_paper() { c(crate::theme::PRIMARY).into() } else { gpui::white().opacity(0.9) };
                                d.bg(fill).text_color(c(0x000000))
                            } else {
                                d.bg(gpui::white().opacity(0.06))
                                    .text_color(gpui::white().opacity(0.75))
                                    .hover(|s| s.bg(gpui::white().opacity(0.12)))
                            }
                        })
                        .on_click(cx.listener(move |v, _, _, cx| {
                            v.shape(name, aspect);
                            cx.notify();
                        }))
                        .child(label)
                })))
            })
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(10.))
                    .child(
                        button("crop-cancel", crate::t::dialog_cancel(), false)
                            .on_click(cx.listener(|v, _, _, cx| v.answer(false, cx))),
                    )
                    .child(
                        button("crop-confirm", crate::t::crop_confirm(), true)
                            .when(!ready, |d| d.opacity(0.5))
                            .on_click(cx.listener(|v, _, _, cx| v.answer(true, cx))),
                    ),
            )
            .with_animation(
                "crop-pop",
                gpui::Animation::new(Duration::from_millis(160))
                    .with_easing(gpui::ease_out_quint()),
                |d, t| d.opacity(t),
            );

        div()
            .id("crop-overlay")
            .track_focus(&self.focus)
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(px(26.))
            .bg(gpui::black().opacity(0.82))
            .on_key_down(cx.listener(|v, e: &KeyDownEvent, _, cx| {
                match e.keystroke.key.as_str() {
                    "escape" => v.answer(false, cx),
                    "enter" => v.answer(true, cx),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, _, _, cx| v.answer(false, cx)),
            )
            .on_mouse_move(cx.listener(|v, e: &MouseMoveEvent, _, cx| {
                if v.gesture.is_some() {
                    let p = v.local(e.position);
                    v.drag(p);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, _: &MouseUpEvent, _, _| v.gesture = None),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|v, _: &MouseUpEvent, _, _| v.gesture = None),
            )
            .child(card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn a_finger_moves_the_box_and_pulls_a_corner_it_only_landed_near(cx: &mut gpui::TestAppContext) {
        let picture = image::Frame::new(image::RgbaImage::new(400, 400));
        let picture = Arc::new(RenderImage::new(vec![picture]));
        let (view, cx) = cx.add_window_view(|window, cx| Cropper::new(picture, (400, 400), "", "", false, window, cx).free());
        cx.run_until_parked();
        // The first frame measures the stage, the next draws the picture on it.
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let at = |cx: &mut gpui::VisualTestContext, x: f32, y: f32| {
            view.read_with(cx, |v, _| v.stage.origin + point(px(v.crop.x + x), px(v.crop.y + y)))
        };
        let finger = |cx: &mut gpui::VisualTestContext, phase, position| {
            cx.simulate_event(gpui::TouchEvent { id: gpui::TouchId(1), phase, position, ..Default::default() });
            cx.run_until_parked();
        };
        let was = view.read_with(cx, |v, _| v.crop);
        assert!(was.w > 100., "laid out");

        let from = at(cx, 10., 12.);
        finger(cx, TouchPhase::Started, from);
        assert_eq!(view.read_with(cx, |v, _| v.crop.w), was.w, "nothing jumps to the finger");
        finger(cx, TouchPhase::Moved, from + point(px(40.), px(30.)));
        finger(cx, TouchPhase::Ended, from + point(px(40.), px(30.)));
        let cut = view.read_with(cx, |v, _| v.crop);
        assert_eq!((cut.x - was.x, cut.y - was.y), (40., 30.));
        assert_eq!((cut.w, cut.h), (was.w - 40., was.h - 30.));

        let from = at(cx, cut.w / 2., cut.h / 2.);
        finger(cx, TouchPhase::Started, from);
        finger(cx, TouchPhase::Moved, from - point(px(15.), px(10.)));
        finger(cx, TouchPhase::Ended, from - point(px(15.), px(10.)));
        let moved = view.read_with(cx, |v, _| v.crop);
        assert_eq!((moved.x, moved.y, moved.w), (cut.x - 15., cut.y - 10., cut.w));
        assert!(view.read_with(cx, |v, _| v.gesture.is_none()));
    }
}

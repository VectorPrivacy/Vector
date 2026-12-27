//! The video half of `CallOverlay.svelte`: their pictures with ours in a corner, one of theirs
//! filling the window, and each of our pictures' quality controls in the panel.

use crate::kit::Tipped as _;
use std::rc::Rc;
use std::sync::Arc;
use web_time::Instant;

use gpui::{App, AnyElement, Pixels, Point, RenderImage, Window, InteractiveElement, SharedString, IntoElement, ObjectFit, ParentElement, StatefulInteractiveElement, Styled, StyledImage, div, prelude::FluentBuilder, px, svg};
use crate::pic::img;

use crate::call::{Act, Call, OnAct, Quality, Seen, call_btn, dot, label, toggle};
use crate::data::Store;
use crate::t;
use crate::theme::{ACCENT, c, ca, white_a};

type Label = fn() -> SharedString;

const QUALITY: [&[(Label, u32)]; 2] = [
    &[(t::call_rung_low, 1), (t::call_rung_medium, 3), (t::call_rung_high, 5), (t::call_rung_best, 6)],
    &[(t::call_rung_low, 1), (t::call_rung_medium, 3), (t::call_rung_high, 5), (t::call_rung_best, 7), (t::call_rung_ultra, 8)],
];
const FPS: [&[u32]; 2] = [&[15, 30], &[5, 10, 15, 30, 60]];
const BLOCK_TITLE: [Label; 2] = [t::call_camera_quality, t::call_screen_quality];
const WAITING: [Label; 2] = [t::call_waiting_camera, t::call_waiting_screen];

pub fn showing(call: &Call) -> bool {
    call.live() && call.video_mine.iter().chain(call.video_peer.iter()).any(|&b| b)
}

/// Of their pictures the screen leads and the camera sits inset; alone, either leads.
fn lead(call: &Call) -> Option<usize> {
    if call.video_peer[1] {
        Some(1)
    } else if call.video_peer[0] {
        Some(0)
    } else {
        None
    }
}

/// The most the full view zooms into a picture.
pub const MAX_ZOOM: f32 = 4.;
/// The overview's longest side.
const MINI: f32 = 168.;
const MINI_INSET: f32 = 16.;

/// The full view's zoom: its scale over the fitted picture, and the picture point (0 to 1 on
/// each axis) at the middle of the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zoom {
    pub scale: f32,
    pub focus: (f32, f32),
    /// A drag in progress: the overview's (true) or the picture's, and the last point.
    pub drag: Option<(bool, (f32, f32))>,
}

impl Default for Zoom {
    fn default() -> Self {
        Self { scale: 1., focus: (0.5, 0.5), drag: None }
    }
}

/// The full view's area in the window and its picture's natural size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Geom {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub iw: f32,
    pub ih: f32,
}

/// Where a zoomed picture sits in its view: left, top, width and height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Geom {
    fn usable(&self) -> bool {
        self.w > 0. && self.h > 0. && self.iw > 0. && self.ih > 0.
    }

    /// The picture fitted whole into the view, then scaled about `focus`; a side smaller than
    /// the view centres, a larger one never leaves a gap.
    pub fn place(&self, z: &Zoom) -> Placed {
        let fit = (self.w / self.iw).min(self.h / self.ih);
        let (w, h) = (self.iw * fit * z.scale, self.ih * fit * z.scale);
        let axis = |view: f32, size: f32, focus: f32| {
            if size <= view { (view - size) / 2. } else { (view / 2. - focus * size).clamp(view - size, 0.) }
        };
        Placed { x: axis(self.w, w, z.focus.0), y: axis(self.h, h, z.focus.1), w, h }
    }

    /// `z` with its focus pulled back to where the view shows it.
    fn settle(&self, mut z: Zoom) -> Zoom {
        let p = self.place(&z);
        z.focus = ((self.w / 2. - p.x) / p.w, (self.h / 2. - p.y) / p.h);
        z
    }

    /// `z` scaled by `factor`, the picture point under `at` (window) staying under it.
    pub fn zoom_at(&self, z: Zoom, factor: f32, at: (f32, f32)) -> Zoom {
        if !self.usable() {
            return z;
        }
        let p = self.place(&z);
        let (cx, cy) = (at.0 - self.x, at.1 - self.y);
        let u = ((cx - p.x) / p.w, (cy - p.y) / p.h);
        let scale = (z.scale * factor).clamp(1., MAX_ZOOM);
        let grow = scale / z.scale;
        let (w, h) = (p.w * grow, p.h * grow);
        let (x, y) = (cx - u.0 * w, cy - u.1 * h);
        self.settle(Zoom { scale, focus: ((self.w / 2. - x) / w, (self.h / 2. - y) / h), drag: z.drag })
    }

    /// `z` with the picture dragged by `d` pixels.
    pub fn pan(&self, z: Zoom, d: (f32, f32)) -> Zoom {
        if !self.usable() {
            return z;
        }
        let p = self.place(&z);
        self.settle(Zoom { focus: (z.focus.0 - d.0 / p.w, z.focus.1 - d.1 / p.h), ..z })
    }

    /// The overview's box in the window.
    pub fn mini(&self) -> Placed {
        let k = MINI / self.iw.max(self.ih).max(1.);
        let (w, h) = (self.iw * k, self.ih * k);
        Placed { x: self.x + self.w - MINI_INSET - w, y: self.y + self.h - MINI_INSET - h, w, h }
    }

    /// `z` centred on the picture point under `at`, a window point over the overview.
    pub fn look_at(&self, z: Zoom, at: (f32, f32)) -> Zoom {
        if !self.usable() {
            return z;
        }
        let m = self.mini();
        let u = (((at.0 - m.x) / m.w).clamp(0., 1.), ((at.1 - m.y) / m.h).clamp(0., 1.));
        self.settle(Zoom { focus: u, ..z })
    }

    /// The part of the picture the view shows, as fractions of it: left, top, width, height.
    pub fn seen(&self, z: &Zoom) -> Placed {
        let p = self.place(z);
        let a = ((-p.x / p.w).clamp(0., 1.), (-p.y / p.h).clamp(0., 1.));
        let b = (((self.w - p.x) / p.w).clamp(0., 1.), ((self.h - p.y) / p.h).clamp(0., 1.));
        Placed { x: a.0, y: a.1, w: b.0 - a.0, h: b.1 - a.1 }
    }
}

/// Pointer input on a zoomable picture.
#[derive(Clone, Copy, Debug)]
pub enum ZoomAct {
    /// Zoomed by a factor about a window point.
    Zoom(f32, Point<Pixels>),
    /// A press on the picture (false) or its overview (true) at a window point.
    PanStart(bool, Point<Pixels>),
    PanMove(Point<Pixels>),
    /// Moved by a finger's pan, in pixels.
    Pan(f32, f32),
    PanEnd,
}

pub type OnZoom = Rc<dyn Fn(ZoomAct, &mut Window, &mut App)>;

impl Zoom {
    /// `a` applied over `g`; whether anything changed.
    pub fn act(&mut self, g: Geom, a: ZoomAct) -> bool {
        let at = |p: Point<Pixels>| (f32::from(p.x), f32::from(p.y));
        let next = match a {
            ZoomAct::Zoom(factor, p) => g.zoom_at(*self, factor, at(p)),
            ZoomAct::PanStart(_, _) if self.scale <= 1.001 => return false,
            ZoomAct::PanStart(overview, p) => {
                let z = if overview { g.look_at(*self, at(p)) } else { *self };
                Zoom { drag: Some((overview, at(p))), ..z }
            }
            ZoomAct::PanMove(p) => {
                let Some((overview, last)) = self.drag else { return false };
                let p = at(p);
                let z = if overview { g.look_at(*self, p) } else { g.pan(*self, (p.0 - last.0, p.1 - last.1)) };
                Zoom { drag: Some((overview, p)), ..z }
            }
            ZoomAct::Pan(dx, dy) => g.pan(*self, (dx, dy)),
            ZoomAct::PanEnd => Zoom { drag: None, ..*self },
        };
        std::mem::replace(self, next) != next
    }
}

/// `el` filled with `image` as `zoom` places it in `geom`, taking the wheel, a pinch and drags,
/// with an overview of the whole picture while zoomed.
pub fn zoom_view(el: gpui::Stateful<gpui::Div>, overview_id: &'static str, image: Option<Arc<RenderImage>>, geom: Geom, zoom: Zoom, on: OnZoom) -> gpui::Stateful<gpui::Div> {
    let zoomed = zoom.scale > 1.001 && geom.usable();
    let panning = zoom.drag.is_some();
    let (mv, down, up, up_out, wheel, pinch) = (on.clone(), on.clone(), on.clone(), on.clone(), on.clone(), on.clone());
    el.overflow_hidden()
        .when(zoomed, |d| d.cursor(if panning { gpui::CursorStyle::ClosedHand } else { gpui::CursorStyle::OpenHand }))
        .on_mouse_move(move |e, w, cx| {
            if e.pressed_button == Some(gpui::MouseButton::Left) {
                mv(ZoomAct::PanMove(e.position), w, cx);
            }
        })
        .on_mouse_down(gpui::MouseButton::Left, move |e, w, cx| down(ZoomAct::PanStart(false, e.position), w, cx))
        .on_mouse_up(gpui::MouseButton::Left, move |_, w, cx| up(ZoomAct::PanEnd, w, cx))
        .on_mouse_up_out(gpui::MouseButton::Left, move |_, w, cx| up_out(ZoomAct::PanEnd, w, cx))
        .on_scroll(move |e, w, cx| {
            if e.source == gpui::ScrollSource::Touch {
                if zoomed {
                    cx.stop_propagation();
                    let d = e.delta.pixel_delta(px(16.));
                    wheel(ZoomAct::Pan(f32::from(d.x), f32::from(d.y)), w, cx);
                }
                return;
            }
            let dy = match e.delta {
                gpui::ScrollDelta::Pixels(p) => f32::from(p.y),
                gpui::ScrollDelta::Lines(l) => l.y * 50.,
            };
            if dy != 0. {
                cx.stop_propagation();
                wheel(ZoomAct::Zoom((dy * 0.0035).exp().clamp(0.87, 1.15), e.position), w, cx);
            }
        })
        .on_pinch(move |e, w, cx| {
            cx.stop_propagation();
            pinch(ZoomAct::Zoom((1. + e.delta).clamp(0.5, 2.), e.position), w, cx);
        })
        .children(image.clone().map(|i| {
            if !geom.usable() {
                return img(i).absolute().inset_0().size_full().object_fit(ObjectFit::Contain).into_any_element();
            }
            let p = geom.place(&zoom);
            img(i).absolute().left(px(p.x)).top(px(p.y)).w(px(p.w)).h(px(p.h)).object_fit(ObjectFit::Fill).into_any_element()
        }))
        .children(image.filter(|_| zoomed).map(|i| {
            let m = geom.mini();
            let v = geom.seen(&zoom);
            let o = on.clone();
            div()
                .id(overview_id)
                .absolute()
                .left(px(m.x - geom.x))
                .top(px(m.y - geom.y))
                .w(px(m.w))
                .h(px(m.h))
                .rounded(px(6.))
                .border_1()
                .border_color(white_a(0.35))
                .bg(c(0x000000))
                .overflow_hidden()
                .cursor_pointer()
                .on_mouse_down(gpui::MouseButton::Left, move |e, w, cx| {
                    cx.stop_propagation();
                    o(ZoomAct::PanStart(true, e.position), w, cx)
                })
                .child(img(i).size_full().object_fit(ObjectFit::Fill).opacity(0.75))
                .child({
                    let r = view_box(v, m.w - 2., m.h - 2.);
                    div()
                        .absolute()
                        .left(px(r.x))
                        .top(px(r.y))
                        .w(px(r.w))
                        .h(px(r.h))
                        .rounded(px(3.))
                        .border_2()
                        .border_color(c(0xffffff))
                        .shadow(vec![gpui::BoxShadow {
                            color: ca(0, 0, 0, 0.6),
                            offset: gpui::point(px(0.), px(0.)),
                            blur_radius: px(3.),
                            spread_radius: px(0.),
                            inset: false,
                        }])
                })
        }))
}

/// The overview's view box in its `w`×`h` inside (within its 1 px border), kept wholly in it.
fn view_box(v: Placed, w: f32, h: f32) -> Placed {
    let (bw, bh) = ((v.w * w).clamp(4., w), (v.h * h).clamp(4., h));
    Placed { x: (v.x * w).clamp(0., w - bw), y: (v.y * h).clamp(0., h - bh), w: bw, h: bh }
}

pub fn max_open(call: &Call) -> Option<usize> {
    call.maximized.filter(|&k| call.live() && call.video_peer[k])
}

fn picture(seen: &Seen, k: usize, fit: ObjectFit) -> Option<AnyElement> {
    seen.peer[k].as_ref().map(|(image, _, _)| img(image.clone()).absolute().inset_0().size_full().object_fit(fit).into_any_element())
}

fn video_btn(id: &'static str, k: usize, call: &Call, enabled: bool, on: &OnAct) -> impl IntoElement {
    let state = call.video_mine[k];
    let o = on.clone();
    call_btn(id, state)
        .tip(match (k, state) {
            (0, true) => t::call_camera_off(),
            (0, false) => t::call_camera_on(),
            (_, true) => t::call_screen_stop(),
            (_, false) => t::call_screen_share(),
        })
        .when(!enabled, |d| d.opacity(0.35).cursor_default())
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .when(enabled, |d| d.on_click(move |_, w, cx| o(Act::Video(k, !state), w, cx)))
        .child(if k == 0 {
            svg().path("icons/video.svg").size(px(18.7)).text_color(if state { c(ACCENT) } else { white_a(0.88) })
        } else {
            svg().path("ui/call-screen.svg").size(px(20.)).text_color(if state { c(ACCENT) } else { white_a(0.88) })
        })
}

/// The camera and screen buttons, in the pill's row while the call can carry video.
pub fn buttons(call: &Call, seen: &Seen, on: &OnAct) -> Vec<AnyElement> {
    if !call.live() || !seen.can_send {
        return Vec::new();
    }
    let mut row = vec![video_btn("call-camera", 0, call, true, on).into_any_element()];
    if crate::callvideo::can_share_screen() {
        row.push(video_btn("call-screen", 1, call, true, on).into_any_element());
    }
    row
}

fn small_btn(id: &'static str, icon: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .absolute()
        .size(px(34.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(ca(0, 0, 0, 0.55))
        .text_color(white_a(0.88))
        .hover(|d| d.bg(white_a(0.14)).text_color(c(0xffffff)))
        .cursor_pointer()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(svg().path(icon).size(px(20.)).text_color(white_a(0.88)))
}

fn mine(call: &Call, seen: &Seen, k: usize) -> AnyElement {
    let (w, h) = if k == 1 { (112., 70.75) } else { (112., 84.5) };
    let unseen = call.paused_by_peer;
    div()
        .relative()
        .w(px(w))
        .h(px(h))
        .flex_none()
        .rounded(px(8.))
        .border_1()
        .border_color(c(0x444444))
        .bg(c(0x111111))
        .overflow_hidden()
        .children(seen.mine[k].as_ref().map(|image| {
            img(image.clone())
                .size_full()
                .object_fit(if k == 1 { ObjectFit::Contain } else { ObjectFit::Cover })
                .grayscale(unseen)
                .opacity(if unseen { 0.45 } else { 1. })
        }))
        .when(unseen, |d| {
            d.child(crate::kit::lit(svg().path("icons/eye-off.svg").absolute().top(px(6.)).right(px(6.)).size(px(18.)).text_color(white_a(0.9))))
        })
        .into_any_element()
}

/// Their pictures above the panel, ours in the bottom corner.
pub fn pictures(call: &Call, store: &Store, seen: &Seen, w: f32, max_h: f32, on: &OnAct) -> AnyElement {
    let lead = lead(call);
    let inset = (call.video_peer[0] && call.video_peer[1]).then_some(0);
    let aspect = lead
        .and_then(|k| seen.peer[k].as_ref())
        .map(|(_, pw, ph)| *pw as f32 / (*ph).max(1) as f32)
        .unwrap_or(16. / 9.);
    let h = (w / aspect).min(max_h).round();
    let idle = |d: gpui::Div| {
        d.absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.))
            .text_size(px(13.))
            .text_color(c(0xb2b2b2))
    };
    let name = store.name(&call.peer);
    div()
        .id("call-pictures")
        .relative()
        .w(px(w))
        .h(px(h))
        .flex_none()
        .bg(c(0x000000))
        .overflow_hidden()
        .cursor_default()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .map(|d| match lead {
            Some(k) => {
                let o = on.clone();
                d.children(picture(seen, k, ObjectFit::Contain))
                    .when(seen.peer[k].is_none(), |d| d.child(idle(div()).child(WAITING[k]())))
                    .child(small_btn("call-picture-max", "ui/call-max.svg").tip(t::call_fill_window()).top(px(8.)).right(px(8.)).on_click(move |_, w, cx| o(Act::Maximize(Some(k)), w, cx)))
                    .when(k == 1, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top(px(8.))
                                .left(px(8.))
                                .px(px(8.))
                                .py(px(3.))
                                .rounded_full()
                                .bg(ca(0, 0, 0, 0.55))
                                .text_size(px(11.))
                                .line_height(px(24.))
                                .text_color(c(0xdddddd))
                                .child(t::call_sharing_screen(&name)),
                        )
                    })
            }
            None => d.child(idle(div()).child(crate::ui::avatar(store, &call.peer, 64.)).child(t::call_their_camera_off())),
        })
        .children(inset.map(|k| {
            let iw = (w * 0.26).min(150.);
            let o = on.clone();
            div()
                .id("call-picture-inset")
                .tip(t::call_fill_with_camera())
                .absolute()
                .bottom(px(8.))
                .left(px(8.))
                .w(px(iw))
                .h(px(((iw - 2.) * 0.75 + 2.).round()))
                .rounded(px(8.))
                .border_1()
                .border_color(c(0x444444))
                .bg(c(0x111111))
                .overflow_hidden()
                .cursor_pointer()
                .on_click(move |_, w, cx| o(Act::Maximize(Some(k)), w, cx))
                .children(picture(seen, k, ObjectFit::Cover))
        }))
        .child(
            div()
                .absolute()
                .bottom(px(8.))
                .right(px(8.))
                .flex()
                .flex_row_reverse()
                .gap(px(6.))
                .when(call.video_mine[1], |d| d.child(mine(call, seen, 1)))
                .when(call.video_mine[0], |d| d.child(mine(call, seen, 0))),
        )
        .into_any_element()
}

/// One of their pictures over everything; their other one rides along the bottom.
pub fn maximized(call: &Call, seen: &Seen, win: gpui::Size<gpui::Pixels>, chrome: f32, mic: AnyElement, hangup: AnyElement, on: &OnAct) -> Option<AnyElement> {
    let k = max_open(call)?;
    let (image, iw, ih) = seen.peer[k].as_ref().map_or((None, 0, 0), |(i, w, h)| (Some(i.clone()), *w, *h));
    let geom = Geom { x: 0., y: chrome, w: f32::from(win.width), h: f32::from(win.height) - chrome, iw: iw as f32, ih: ih as f32 };
    call.zoom_geom.set(geom);
    let zoom = call.zoom;
    let view = on.clone();
    let view: OnZoom = Rc::new(move |a, w, cx| view(Act::View(a), w, cx));
    let other = 1 - k;
    let other = call.video_peer[other].then_some(other);
    let controls = call.max_controls.is_some_and(|t| t > Instant::now());
    let quality = call.quality().filter(|q| matches!(q, Quality::Fair | Quality::Poor));
    let (wake, back, swap) = (on.clone(), on.clone(), on.clone());
    let restore = on.clone();
    let strip = div()
        .absolute()
        .bottom(px(16.))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(
            div()
                .id("call-max-strip")
                .flex()
                .gap(px(10.))
                .px(px(12.))
                .py(px(8.))
                .rounded_full()
                .bg(ca(20, 20, 20, 0.85))
                .border_1()
                .border_color(c(0x333333))
                .when(!controls, |d| d.opacity(0.))
                .child(video_btn("call-max-camera", 0, call, seen.can_send, on))
                .child(video_btn("call-max-screen", 1, call, seen.can_send, on))
                .child(mic)
                .child(hangup),
        );
    Some(
        div()
            .id("call-max")
            .absolute()
            .top(px(chrome))
            .left_0()
            .right_0()
            .bottom_0()
            .bg(c(0x000000))
            .occlude()
            .map(|d| zoom_view(d, "call-max-overview", image, geom, zoom, view))
            .on_mouse_move(move |_, w, cx| wake(Act::WakeControls, w, cx))
            .on_click(move |e, w, cx| {
                if e.click_count() == 2 {
                    back(Act::Maximize(None), w, cx);
                }
            })
            .children(quality.map(|q| {
                div()
                    .absolute()
                    .top(px(12.))
                    .left(px(12.))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(10.))
                    .py(px(4.))
                    .rounded_full()
                    .bg(ca(0, 0, 0, 0.6))
                    .text_size(px(12.))
                    .text_color(c(0xdddddd))
                    .child(dot(q))
                    .child(q.label())
            }))
            .child(
                div()
                    .id("call-max-restore")
                    .tip(t::call_restore())
                    .absolute()
                    .top(px(12.))
                    .right(px(12.))
                    .size(px(32.))
                    .p(px(6.))
                    .rounded(px(8.))
                    .bg(ca(0, 0, 0, 0.85))
                    .cursor_pointer()
                    .when(!controls, |d| d.opacity(0.))
                    .on_click(move |_, w, cx| restore(Act::Maximize(None), w, cx))
                    .child(svg().path("ui/call-restore.svg").size_full().text_color(c(0xffffff))),
            )
            .children(other.map(|o| {
                div().absolute().bottom(px(if controls { 72. } else { 16. })).left_0().right_0().flex().justify_center().child(
                    div()
                        .id("call-max-other")
                        .tip(t::call_swap())
                        .w(px(320.))
                        .h(px(201.))
                        .rounded(px(10.))
                        .border_1()
                        .border_color(c(0x555555))
                        .bg(c(0x111111))
                        .overflow_hidden()
                        .cursor_pointer()
                        .on_click(move |_, w, cx| swap(Act::Maximize(Some(o)), w, cx))
                        .children(picture(seen, o, ObjectFit::Contain)),
                )
            }))
            .child(strip)
            .into_any_element(),
    )
}

fn compact_select(id: (&'static str, usize), label_text: String, open: bool, choices: Vec<(String, Option<u32>)>, field: (usize, bool), on: &OnAct) -> AnyElement {
    let (o, o2, p) = (on.clone(), on.clone(), on.clone());
    div()
        .relative()
        .child(
            div()
                .id(gpui::ElementId::NamedInteger(id.0.into(), id.1 as u64))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(6.))
                .h(px(22.))
                .min_w(px(96.))
                .px(px(6.))
                .py(px(3.))
                .rounded(px(6.))
                .border_1()
                .border_color(c(0x333333))
                .bg(c(0x262626))
                .text_size(px(12.))
                .line_height(px(14.4))
                .text_color(c(0xffffff))
                .cursor_pointer()
                .on_click(move |_, w, cx| o(Act::PrefOpen(if open { None } else { Some(field) }), w, cx))
                .child(label_text)
                .child(svg().path("ui/caret-down.svg").w(px(8.)).h(px(5.)).text_color(c(0xaaaaaa))),
        )
        .when(open, |d| {
            d.child(
                gpui::deferred(
                    div()
                        .absolute()
                        .top(px(24.))
                        .left_0()
                        .min_w(px(96.))
                        .py(px(4.))
                        .rounded(px(6.))
                        .border_1()
                        .border_color(c(0x333333))
                        .bg(c(0x262626))
                        .occlude()
                        .map(|d| crate::kit::close_on_outside(d, move |w, cx| o2(Act::PrefOpen(None), w, cx)))
                        .children(choices.into_iter().enumerate().map(|(i, (text, v))| {
                            let p = p.clone();
                            div()
                                .id(i)
                                .px(px(8.))
                                .py(px(4.))
                                .text_size(px(12.))
                                .text_color(c(0xffffff))
                                .cursor_pointer()
                                .hover(|d| d.bg(c(0x333333)))
                                .on_click(move |_, w, cx| p(Act::Pref(field.0, field.1, v), w, cx))
                                .child(text)
                        })),
                )
                .with_priority(20),
            )
        })
        .into_any_element()
}

/// Our pictures' quality blocks in the panel, each while it is on.
pub fn panel_blocks(call: &Call, on: &OnAct) -> Vec<AnyElement> {
    (0..2)
        .filter(|&k| call.live() && call.video_mine[k])
        .map(|k| {
            let note = call
                .video_stats(k)
                .filter(|s| s.0 > 0)
                .map(|(w, h, fps, kbps)| t::call_video_stats(fps, kbps, format!("{w}×{h}")))
                .unwrap_or_default();
            let (rung, fps) = call.prefs[k];
            let mut q: Vec<(String, Option<u32>)> = vec![(t::call_adaptive().into(), None)];
            q.extend(QUALITY[k].iter().map(|(l, r)| (l().into(), Some(*r))));
            let q_label = q.iter().find(|(_, v)| *v == rung).map(|(l, _)| l.clone()).unwrap_or_else(|| t::call_adaptive().into());
            let mut f: Vec<(String, Option<u32>)> = vec![(t::call_adaptive().into(), None)];
            f.extend(FPS[k].iter().map(|r| (t::call_fps(*r).into(), Some(*r))));
            let f_label = f.iter().find(|(_, v)| *v == fps).map(|(l, _)| l.clone()).unwrap_or_else(|| t::call_adaptive().into());
            let row = |l: SharedString, v: AnyElement| div().flex().items_center().child(label(l)).child(v);
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    div()
                        .mt(px(6.))
                        .pt(px(10.))
                        .border_t_1()
                        .border_color(c(0x262626))
                        .flex()
                        .items_baseline()
                        .justify_between()
                        .gap(px(8.))
                        .text_size(px(11.))
                        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).text_color(c(ACCENT)).child(BLOCK_TITLE[k]().to_uppercase()))
                        .child(div().truncate().text_color(c(0x8a8a8a)).child(note)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(row(t::call_quality(), compact_select(("call-q", k), q_label, call.pref_open == Some((k, false)), q, (k, false), on)))
                        .child(row(t::call_frame_rate(), compact_select(("call-f", k), f_label, call.pref_open == Some((k, true)), f, (k, true), on)))
                        .when(k == 1, |d| {
                            let change = on.clone();
                            d.child(row(
                                t::call_window(),
                                div()
                                    .id("call-change-screen")
                                    .px(px(10.))
                                    .py(px(3.))
                                    .rounded(px(6.))
                                    .border_1()
                                    .border_color(c(0x333333))
                                    .bg(c(0x262626))
                                    .hover(|d| d.bg(c(0x333333)))
                                    .text_size(px(12.))
                                    .text_color(c(0xffffff))
                                    .cursor_pointer()
                                    .on_click(move |_, w, cx| change(Act::ChangeScreen, w, cx))
                                    .child(t::call_window_change())
                                    .into_any_element(),
                            ))
                            .child(row(
                                t::call_sound(),
                                if call.share_audio_native {
                                    div()
                                        .flex()
                                        .flex_1()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(8.))
                                        .text_size(px(12.5))
                                        .text_color(c(0xf6f6f6))
                                        .child(div().flex().items_center().gap(px(8.)).child(if call.share_audio_mine { t::call_sound_sharing() } else { t::call_sound_not_shared() }).when(
                                            call.share_audio_denied && !call.share_audio_mine,
                                            |d| {
                                                d.child(
                                                    div()
                                                        .px(px(7.))
                                                        .py(px(1.))
                                                        .rounded_full()
                                                        .border_1()
                                                        .border_color(ca(255, 196, 0, 0.45))
                                                        .bg(ca(255, 196, 0, 0.12))
                                                        .text_color(c(0xffc400))
                                                        .text_size(px(10.5))
                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                        .child(t::call_sound_permission()),
                                                )
                                            },
                                        ))
                                        .child(toggle("call-share-audio", call.share_audio_mine, Act::ShareAudio(!call.share_audio_mine), on))
                                        .into_any_element()
                                } else {
                                    div().truncate().text_size(px(12.)).text_color(c(0xb2b2b2)).child(t::call_sound_unavailable()).into_any_element()
                                },
                            ))
                        }),
                )
                .into_any_element()
        })
        .collect()
}

/// The Connection grid's lines for what they send.
pub fn peer_lines(call: &Call, seen: &Seen) -> Vec<AnyElement> {
    [t::call_their_camera(), t::call_their_screen()]
        .into_iter()
        .enumerate()
        .filter_map(|(k, l)| {
            let (_, w, h) = seen.peer[k].as_ref().filter(|_| call.video_peer[k])?;
            Some(
                div()
                    .flex()
                    .items_center()
                    .child(label(l))
                    .child(div().truncate().text_size(px(12.)).text_color(c(0xb2b2b2)).child(t::call_video_size(seen.dec_fps[k], format!("{w}×{h}"))))
                    .into_any_element(),
            )
        })
        .collect()
}

#[cfg(test)]
mod zoom_tests {
    use super::*;

    const G: Geom = Geom { x: 0., y: 40., w: 1600., h: 900., iw: 1920., ih: 1080. };

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn the_view_box_stays_inside_the_overview_at_every_corner() {
        let (w, h) = (166., 92.);
        for z in [Zoom { scale: 4., focus: (0., 0.), drag: None }, Zoom { scale: 4., focus: (1., 1.), drag: None }, Zoom { scale: 1.5, focus: (1., 0.), drag: None }] {
            let r = view_box(G.seen(&G.settle(z)), w, h);
            assert!(r.x >= 0. && r.y >= 0., "{r:?}");
            assert!(r.x + r.w <= w + 0.01 && r.y + r.h <= h + 0.01, "{r:?}");
        }
    }

    #[test]
    fn the_point_under_the_cursor_stays_put() {
        let at = (1200., 340.);
        let before = G.place(&Zoom::default());
        let u = ((at.0 - G.x - before.x) / before.w, (at.1 - G.y - before.y) / before.h);
        let z = G.zoom_at(Zoom::default(), 2., at);
        let p = G.place(&z);
        assert!(close(z.scale, 2.));
        assert!(close(G.x + p.x + u.0 * p.w, at.0) && close(G.y + p.y + u.1 * p.h, at.1));
    }

    #[test]
    fn zoom_stays_between_fit_and_the_cap_and_never_leaves_a_gap() {
        let mut z = Zoom::default();
        for _ in 0..40 {
            z = G.zoom_at(z, 1.15, (1590., 930.));
        }
        assert!(close(z.scale, MAX_ZOOM));
        let p = G.place(&z);
        assert!(p.x <= 0. && p.x + p.w >= G.w - 0.01 && p.y <= 0. && p.y + p.h >= G.h - 0.01);
        let z = G.pan(z, (-1e6, -1e6));
        let p = G.place(&z);
        assert!(close(p.x + p.w, G.w) && close(p.y + p.h, G.h));
        let z = G.zoom_at(z, 0.01, (10., 50.));
        assert!(close(z.scale, 1.) && z == G.settle(Zoom { drag: None, ..z }));
        assert!(close(G.place(&z).x, 0.) && close(z.focus.0, 0.5));
    }

    #[test]
    fn the_overview_shows_and_moves_the_seen_part() {
        let z = G.zoom_at(Zoom::default(), MAX_ZOOM, (800., 490.));
        let v = G.seen(&z);
        assert!(close(v.w, 0.25) && close(v.x, 0.375));
        let m = G.mini();
        let z = G.look_at(z, (m.x, m.y + m.h));
        let v = G.seen(&z);
        assert!(close(v.x, 0.) && close(v.y + v.h, 1.));
    }
}

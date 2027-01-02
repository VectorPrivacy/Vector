//! `ModelViewer.svelte`: a model full screen in the image viewer's frame. Drag to turn, wheel
//! to zoom, double-click to reset; an animated model gets its clips, a scrubber and speed.
//! Free Roam flies the camera instead: keys or an on-screen stick move it, a drag looks.
//! Frames swap in the presented scene, so a turning or flying model costs no render.

use crate::kit::Tipped as _;
use std::time::Duration;

use futures::StreamExt;
use gpui::prelude::*;
use gpui::{AnimationExt, Bounds, Context, EventEmitter, FocusHandle, KeyDownEvent, KeyUpEvent, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PinchEvent, Pixels, ScrollEvent, Window, canvas, div, px, svg};
use web_time::Instant;
use crate::pic::img;

use super::Src;
use super::stage::wheel_y;
use super::view::{Mode, Phase, View};
use crate::theme::{ACCENT, INTER, c, ca};

pub enum Event {
    Closed,
    File,
}

#[derive(Clone, Copy, PartialEq)]
pub enum FileAction {
    Reveal,
    Save,
    /// A phone hands the file to another app.
    Share,
}

pub struct ModelViewer {
    focus: FocusHandle,
    view: View,
    name: String,
    file: Option<FileAction>,
    scrub: Option<Bounds<Pixels>>,
    scrubbing: bool,
    picking: bool,
    /// A step is booked for the next frame.
    armed: bool,
    drawn: Instant,
    /// Free Roam's help shows for a while after it starts; its speed after a change.
    hint_until: Option<Instant>,
    pace_until: Option<Instant>,
    stick_at: Option<Bounds<Pixels>>,
}

impl EventEmitter<Event> for ModelViewer {}

const THUMB: f32 = 16.;
const STICK: f32 = 128.;
const KNOB: f32 = 52.;
/// The scrubber and clock under a playing model redraw at most this often; the model itself
/// swaps frames at the display's rate.
const BAR_EVERY: Duration = Duration::from_millis(33);
const HINT_FOR: Duration = Duration::from_secs(6);
const PACE_FOR: Duration = Duration::from_millis(1200);

fn touch_ui(window: &Window) -> bool {
    cfg!(target_os = "android") || window.last_input_was_touch()
}

fn pace_text(pace: f32) -> String {
    let s = format!("{pace:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn fmt(t: f32) -> String {
    let t = t.max(0.);
    format!("{}:{:02}", (t / 60.).floor() as u32, (t % 60.).floor() as u32)
}

impl ModelViewer {
    pub fn new(src: Src, ext: &str, name: String, file: Option<FileAction>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let (wake, mut rx) = futures::channel::mpsc::unbounded();
        cx.spawn_in(window, async move |this, cx| {
            while rx.next().await.is_some() {
                if crate::kit::update_ended(&this.update_in(cx, |v, window, cx| v.arm(window, cx)), &this) {
                    break;
                }
            }
        })
        .detach();
        Self {
            focus,
            view: View::new(src, ext, true, wake),
            name,
            file,
            scrub: None,
            scrubbing: false,
            picking: false,
            armed: false,
            drawn: Instant::now(),
            hint_until: None,
            pace_until: None,
            stick_at: None,
        }
    }

    /// Books one step on the next frame.
    fn arm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.armed {
            return;
        }
        self.armed = true;
        let me = cx.entity().downgrade();
        window.on_next_frame(move |window, cx| {
            me.update(cx, |v, cx| v.step(window, cx)).ok();
        });
    }

    /// Whether frames swap in the presented scene rather than through a render.
    fn live(&self) -> bool {
        self.view.live.is_some() && self.view.frame.is_some() && self.view.opacity() >= 1.
    }

    /// One display frame: the clock, the camera and the engine's latest picture.
    fn step(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.armed = false;
        let active = window.is_window_active();
        if !active {
            self.view.release();
        }
        self.view.fast = window.modifiers().shift;
        let before = self.view.frame.as_ref().map(std::sync::Arc::as_ptr);
        let was_live = self.live();
        let moving = self.view.tick(active);
        let fresh = self.view.frame.as_ref().map(std::sync::Arc::as_ptr) != before;
        if was_live && self.live() {
            if fresh {
                window.present_live();
            }
        } else if fresh || self.view.frame.is_some() {
            cx.notify();
        }
        for old in self.view.retired.drain(..) {
            let _ = window.drop_image(old);
        }
        let bar = self.view.playing && !self.view.clips.is_empty();
        if bar && self.drawn.elapsed() >= BAR_EVERY {
            cx.notify();
        }
        if moving {
            self.arm(window, cx);
        }
    }

    fn set_mode(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        if mode == self.view.mode {
            return;
        }
        self.view.set_mode(mode);
        self.hint_until = (mode == Mode::Roam).then(|| Instant::now() + HINT_FOR);
        self.pace_until = None;
        if mode == Mode::Roam {
            self.later(HINT_FOR, cx);
        }
        window.focus(&self.focus, cx);
        self.arm(window, cx);
        cx.notify();
    }

    /// Redraws once `after` has passed, for a note that goes away on its own.
    fn later(&self, after: Duration, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(after).await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
    }

    fn stick_to(&mut self, at: gpui::Point<Pixels>) {
        let Some(b) = self.stick_at else { return };
        let c = b.center();
        let r = STICK / 2.;
        let (x, y) = (f32::from(at.x - c.x) / r, f32::from(at.y - c.y) / r);
        let len = x.hypot(y).max(1.);
        self.view.stick = (x / len, -y / len);
    }

    fn mode_toggle(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mode = self.view.mode;
        let seg = |id: &'static str, m: Mode, label: gpui::SharedString| {
            let on = mode == m;
            div()
                .id(id)
                .h(px(30.))
                .px(px(14.))
                .flex()
                .items_center()
                .rounded_full()
                .text_size(px(13.))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(if on { c(0xffffff) } else { ca(255, 255, 255, 0.6) })
                .when(on, |d| d.bg(ca(255, 255, 255, 0.16)))
                .when(!on, |d| d.hover(|d| d.text_color(c(0xffffff))).cursor_pointer())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |v, _, window, cx| v.set_mode(m, window, cx)))
                .child(label)
        };
        div()
            .id("model-viewer-mode")
            .absolute()
            .top(px(20.))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(
                div()
                    .flex()
                    .p(px(5.))
                    .gap(px(2.))
                    .rounded_full()
                    .bg(gpui::rgba(0x171717c0))
                    .border_1()
                    .border_color(ca(255, 255, 255, 0.08))
                    .occlude()
                    .child(seg("model-viewer-orbit", Mode::Orbit, crate::t::model3d_mode_orbit()))
                    .child(seg("model-viewer-roam", Mode::Roam, crate::t::model3d_mode_roam())),
            )
    }

    fn stick(&self, bottom: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.entity().downgrade();
        let (sx, sy) = self.view.stick;
        let r = STICK / 2. - KNOB / 2.;
        let held = self.view.stick != (0., 0.);
        div()
            .id("model-viewer-stick")
            .absolute()
            .left(px(28.))
            .bottom(px(bottom))
            .size(px(STICK))
            .rounded_full()
            .bg(ca(255, 255, 255, if held { 0.12 } else { 0.07 }))
            .border_1()
            .border_color(ca(255, 255, 255, 0.14))
            .occlude()
            .child(
                canvas(
                    {
                        let me = me.clone();
                        move |b, _, cx| {
                            me.update(cx, |v, _| v.stick_at = Some(b)).ok();
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .absolute()
                    .left(px(STICK / 2. - KNOB / 2. + sx * r))
                    .top(px(STICK / 2. - KNOB / 2. - sy * r))
                    .size(px(KNOB))
                    .rounded_full()
                    .bg(ca(255, 255, 255, if held { 0.55 } else { 0.32 })),
            )
            .child(crate::kit::touch_claim("model-viewer-stick", move |phase, at, w, cx| {
                me.update(cx, |v, cx| {
                    match phase {
                        gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled => v.view.stick = (0., 0.),
                        _ => v.stick_to(at),
                    }
                    v.arm(w, cx);
                    cx.notify();
                })
                .ok();
            }))
    }

    fn roam_note(&self, touch: bool, bottom: f32) -> Option<impl IntoElement> {
        let now = Instant::now();
        let text = if self.pace_until.is_some_and(|t| t > now) {
            crate::t::model3d_roam_speed(pace_text(self.view.pace))
        } else if self.hint_until.is_some_and(|t| t > now) && (touch || !crate::pad::in_use()) {
            if touch { crate::t::model3d_roam_hint_touch() } else { crate::t::model3d_roam_hint_keys() }
        } else {
            return None;
        };
        Some(
            div().absolute().bottom(px(bottom)).left_0().right_0().flex().justify_center().px(px(24.)).child(
                div()
                    .max_w(px(960.))
                    .py(px(8.))
                    .px(px(14.))
                    .rounded(px(10.))
                    .bg(ca(20, 20, 20, 0.82))
                    .text_size(px(13.))
                    .text_center()
                    .text_color(ca(255, 255, 255, 0.8))
                    .child(text),
            ),
        )
    }

    /// Every picture it holds, for the atlas to let go of as it closes.
    pub fn images(&mut self) -> Vec<std::sync::Arc<gpui::RenderImage>> {
        self.view.retired.drain(..).chain(self.view.frame.take()).collect()
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        cx.emit(Event::Closed);
    }

    fn scrub_to(&mut self, x: f32) {
        let Some(b) = self.scrub else { return };
        let w = f32::from(b.size.width) - THUMB;
        if w <= 0. {
            return;
        }
        let pos = ((x - f32::from(b.origin.x) - THUMB / 2.) / w).clamp(0., 1.);
        let d = self.view.duration();
        self.view.seek(pos * d);
    }

    fn anim_bar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let v = &self.view;
        let playing = v.playing;
        let duration = v.duration();
        let time = v.time();
        let pos = if duration > 0. { (time / duration).min(1.) } else { 0. };
        let me = cx.entity().downgrade();
        let btn = |id: &'static str| {
            div()
                .id(id)
                .flex_shrink_0()
                .h(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .bg(ca(255, 255, 255, 0.08))
                .hover(|d| d.bg(ca(255, 255, 255, 0.16)))
                .cursor_pointer()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        };
        let scrubber = div()
            .id("model-viewer-scrub")
            .relative()
            .flex_1()
            .min_w(px(60.))
            .h(px(THUMB))
            .cursor_pointer()
            .child(
                canvas(
                    move |b, _, cx| {
                        me.update(cx, |v, _| v.scrub = Some(b)).ok();
                    },
                    move |b, _, window, _| {
                        let w = f32::from(b.size.width) - THUMB;
                        let fill = pos * w + THUMB / 2.;
                        let track = |x0: f32, x1: f32, color| {
                            gpui::fill(
                                Bounds::new(gpui::point(b.origin.x + px(x0), b.origin.y + px(5.)), gpui::size(px((x1 - x0).max(0.)), px(6.))),
                                color,
                            )
                            .corner_radii(px(3.))
                        };
                        window.paint_quad(track(0., f32::from(b.size.width), ca(255, 255, 255, 0.18)));
                        window.paint_quad(track(0., fill, c(ACCENT)));
                        window.paint_quad(
                            gpui::fill(Bounds::new(gpui::point(b.origin.x + px(pos * w), b.origin.y), gpui::size(px(THUMB), px(THUMB))), c(0xffffff)).corner_radii(px(THUMB / 2.)),
                        );
                    },
                )
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(20.))
                .right(px(20.)),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    v.scrubbing = true;
                    v.scrub_to(f32::from(e.position.x));
                    cx.notify();
                }),
            );
        let mut bar = div()
            .absolute()
            .bottom(px(24.))
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .px(px(16.))
            .child(
                div()
                    .id("model-viewer-anim")
                    .w_full()
                    .max_w(px(560.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .py(px(10.))
                    .px(px(12.))
                    .rounded(px(14.))
                    .bg(ca(20, 20, 20, 0.82))
                    .border_1()
                    .border_color(ca(255, 255, 255, 0.08))
                    .text_color(c(0xffffff))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        btn("model-viewer-play")
                            .w(px(32.))
                            .on_click(cx.listener(move |v, _, _, cx| {
                                v.view.set_playing(!playing);
                                cx.notify();
                            }))
                            .child(svg().path(if playing { "ui/m3d-pause.svg" } else { "ui/m3d-play.svg" }).size(px(16.)).text_color(c(0xffffff))),
                    )
                    .child(scrubber)
                    .child(div().flex_shrink_0().text_size(px(12.)).text_color(ca(255, 255, 255, 0.6)).child(format!("{} / {}", fmt(time), fmt(duration))))
                    .child(
                        btn("model-viewer-speed")
                            .min_w(px(44.))
                            .px(px(8.))
                            .text_size(px(13.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .on_click(cx.listener(|v, _, _, cx| {
                                v.view.cycle_speed();
                                cx.notify();
                            }))
                            .child(format!("{}×", self.view.speed)),
                    )
                    .children((self.view.clips.len() > 1).then(|| self.clip_select(cx))),
            );
        bar = bar.occlude();
        bar
    }

    fn clip_select(&mut self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let open = self.picking;
        let name = self.view.clips.get(self.view.clip).map(|c| c.name.clone()).unwrap_or_default();
        let mut root = div().relative().w(px(170.)).min_w_0().flex_shrink_1().child(
            div()
                .id("model-viewer-clip")
                .flex()
                .items_center()
                .gap(px(8.))
                .w_full()
                .h(px(32.))
                .px(px(12.))
                .border_1()
                .border_color(c(if open { 0x474747 } else { 0x333333 }))
                .hover(|s| s.border_color(c(0x474747)))
                .rounded(px(6.))
                .bg(c(0x0a0a0a))
                .text_size(px(14.))
                .cursor_pointer()
                .on_click(cx.listener(|v, _, _, cx| {
                    v.picking = !v.picking;
                    cx.notify();
                }))
                .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(name))
                .child(
                    div().w(px(10.)).h(px(6.)).flex_shrink_0().child(
                        svg().path("ui/caret-down.svg").size_full().text_color(c(0x888888)).when(open, |s| s.with_transformation(gpui::Transformation::rotate(gpui::radians(std::f32::consts::PI)))),
                    ),
                ),
        );
        if open {
            let mut list = div()
                .id("model-viewer-clips")
                .absolute()
                .bottom(px(38.))
                .left_0()
                .right_0()
                .max_h(px(260.))
                .overflow_y_scroll()
                .p(px(4.))
                .border_1()
                .border_color(c(0x2a2a2a))
                .rounded(px(8.))
                .bg(c(0x111111))
                .occlude();
            for (i, clip) in self.view.clips.iter().enumerate() {
                let selected = i == self.view.clip;
                list = list.child(
                    div()
                        .id(("model-viewer-clip-item", i))
                        .px(px(10.))
                        .py(px(7.))
                        .rounded(px(5.))
                        .text_size(px(14.))
                        .text_color(c(if selected { ACCENT } else { 0xffffff }))
                        .hover(|d| d.bg(c(0x1c1c1c)))
                        .cursor_pointer()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .on_click(cx.listener(move |v, _, _, cx| {
                            v.view.set_clip(i);
                            v.picking = false;
                            cx.notify();
                        }))
                        .child(clip.name.clone()),
                );
            }
            root = root.child(list);
        }
        root.into_any_element()
    }
}

fn round_button(id: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .size(px(40.))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(gpui::rgba(0x17171770))
        .hover(|s| s.bg(c(0x171717)))
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

impl Render for ModelViewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Pictures and video keep their own dark surround on every ground.
        crate::kit::true_colors(self.draw(window, cx))
    }
}

impl ModelViewer {
    fn draw(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        self.view.set_size(f32::from(window.viewport_size().width), f32::from(window.viewport_size().height), window.scale_factor());
        self.drawn = Instant::now();
        self.arm(window, cx);
        for old in self.view.retired.drain(..) {
            let _ = window.drop_image(old);
        }
        let roam = self.view.mode == Mode::Roam;
        let touch = touch_ui(window);
        let dragging = self.view.dragging();
        let scrubbing = self.scrubbing;
        let measure = canvas(
            |_, _, _| {},
            {
                let me = cx.entity().downgrade();
                move |_, _, window, _| {
                    if !(dragging || scrubbing) {
                        return;
                    }
                    let m = me.clone();
                    window.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                        if phase.bubble() {
                            m.update(cx, |v, cx| {
                                if v.scrubbing {
                                    v.scrub_to(f32::from(e.position.x));
                                    cx.notify();
                                } else {
                                    v.view.moved(f32::from(e.position.x), f32::from(e.position.y));
                                    v.arm(w, cx);
                                }
                            })
                            .ok();
                        }
                    });
                    let m = me.clone();
                    window.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                        if phase.bubble() && e.button == MouseButton::Left {
                            m.update(cx, |v, cx| {
                                v.scrubbing = false;
                                v.view.up();
                                cx.notify();
                            })
                            .ok();
                        }
                    });
                }
            },
        )
        .absolute()
        .inset_0();

        let note = |text: String, color| div().absolute().inset_0().flex().items_center().justify_center().text_size(px(14.)).text_color(color).child(text);
        let mut root = div()
            .id("model-viewer")
            .track_focus(&self.focus)
            .absolute()
            .inset_0()
            .bg(gpui::black().opacity(0.95))
            .font_family(INTER)
            .occlude()
            .cursor(match (roam, dragging) {
                (true, _) => gpui::CursorStyle::Crosshair,
                (false, true) => gpui::CursorStyle::ClosedHand,
                (false, false) => gpui::CursorStyle::OpenHand,
            })
            .on_key_down(cx.listener(|v, e: &KeyDownEvent, window, cx| {
                cx.stop_propagation();
                let k = &e.keystroke;
                if k.key == "escape" {
                    v.close(cx);
                } else if !(k.modifiers.platform || k.modifiers.control || k.modifiers.alt) && v.view.key(&k.key, true) {
                    v.arm(window, cx);
                }
            }))
            .on_key_up(cx.listener(|v, e: &KeyUpEvent, window, cx| {
                if v.view.key(&e.keystroke.key, false) {
                    v.arm(window, cx);
                }
            }))
            .on_scroll(cx.listener(|v, e: &ScrollEvent, window, cx| {
                cx.stop_propagation();
                v.view.wheel(wheel_y(e));
                if v.view.mode == Mode::Roam {
                    v.pace_until = Some(Instant::now() + PACE_FOR);
                    v.later(PACE_FOR, cx);
                    cx.notify();
                }
                v.arm(window, cx);
            }))
            .on_pinch(cx.listener(|v, e: &PinchEvent, window, cx| {
                cx.stop_propagation();
                v.view.pinch(e.delta);
                v.arm(window, cx);
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|v, e: &MouseDownEvent, _, cx| {
                    v.picking = false;
                    if e.click_count >= 2 {
                        v.view.reset();
                    } else {
                        v.view.down(f32::from(e.position.x), f32::from(e.position.y));
                    }
                    cx.notify();
                }),
            )
            // A click quicker than a frame ends before the frame that follows its drag.
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|v, _, _, cx| {
                    v.scrubbing = false;
                    v.view.up();
                    cx.notify();
                }),
            )
            .child(measure)
            .child({
                let me = cx.entity().downgrade();
                crate::kit::touch_claim("model-viewer-touch", move |phase, at, w, cx| {
                    me.update(cx, |v, cx| {
                        let (x, y) = (f32::from(at.x), f32::from(at.y));
                        match phase {
                            gpui::TouchPhase::Started => v.view.down(x, y),
                            gpui::TouchPhase::Moved => v.view.moved(x, y),
                            gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled => {
                                v.view.up();
                            }
                        }
                        v.picking = false;
                        v.arm(w, cx);
                    })
                    .ok();
                })
            });
        if let Some(frame) = self.view.frame.clone() {
            root = root.child(if self.view.opacity() >= 1. {
                let live = self.view.live.get_or_insert_with(|| std::rc::Rc::new(std::cell::RefCell::new(frame.clone()))).clone();
                *live.borrow_mut() = frame;
                canvas(|_, _, _| {}, move |b, _, window, _| {
                    let _ = window.paint_live_image(b, gpui::Corners::default(), live);
                })
                .absolute()
                .inset_0()
                .size_full()
                .into_any_element()
            } else {
                img(frame).absolute().inset_0().size_full().into_any_element()
            });
        }
        match &self.view.phase {
            Phase::Loading => root = root.child(note(crate::t::model3d_loading().to_string(), ca(255, 255, 255, 0.55))),
            Phase::Failed(t) => root = root.child(note(t.clone(), ca(255, 140, 117, 0.9))),
            Phase::Unavailable => root = root.child(note(crate::t::model3d_viewer_failed().to_string(), ca(255, 140, 117, 0.9))),
            Phase::Ready => {}
        }
        let ready = self.view.ready();
        let name_room = (f32::from(window.viewport_size().width) / 2. - 24. - 130.).max(80.);
        root = root.child(
            div()
                .absolute()
                .top(px(28.))
                .left(px(24.))
                .right(px(90.))
                .when(ready, |d| d.max_w(px(name_room)))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(px(14.))
                .text_color(ca(255, 255, 255, 0.7))
                .child(self.name.clone()),
        );
        root = root.child(
            round_button("model-viewer-close")
                .absolute()
                .top(px(20.))
                .right(px(20.))
                .on_click(cx.listener(|v, _, _, cx| v.close(cx)))
                .child(svg().path("ui/viewer-close.svg").size(px(20.)).text_color(c(0xffffff))),
        );
        let mut controls = div().absolute().top(px(70.)).right(px(20.)).flex().flex_col().gap(px(10.));
        if let Some(f) = self.file {
            controls = controls.child(
                round_button("model-viewer-file")
                    .tip(match f {
                        FileAction::Reveal => crate::t::model3d_show_in_folder(),
                        FileAction::Save => crate::t::dialog_save(),
                        FileAction::Share => crate::t::msg_share(),
                    })
                    .p(px(9.))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Event::File)))
                    .child(
                        svg()
                            .path(match f {
                                FileAction::Reveal => "ui/mv-reveal.svg",
                                FileAction::Save => "ui/mv-save.svg",
                                FileAction::Share => "ui/mv-share.svg",
                            })
                            .size_full()
                            .text_color(c(0xffffff)),
                    ),
            );
        }
        controls = controls.child(
            round_button("model-viewer-reset")
                .tip(crate::t::model3d_reset())
                .p(px(9.))
                .on_click(cx.listener(|v, _, _, cx| {
                    v.view.reset();
                    cx.notify();
                }))
                .child(svg().path("ui/mv-reset.svg").size_full().text_color(c(0xffffff))),
        );
        root = root.child(controls);
        if ready {
            root = root.child(self.mode_toggle(cx));
        }
        let bar = !self.view.clips.is_empty() && ready;
        if bar {
            root = root.child(self.anim_bar(cx));
        }
        if roam && ready {
            let above = if bar { 96. } else { 28. };
            if touch {
                root = root.child(self.stick(above, cx));
            }
            if let Some(note) = self.roam_note(touch, if touch { above + STICK + 16. } else { above }) {
                root = root.child(note);
            }
        }
        root.with_animation("model-viewer-fade", gpui::Animation::new(Duration::from_millis(200)), |d, t| d.opacity(t))
    }
}

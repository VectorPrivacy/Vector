//! `ChatScrollbar.svelte`: the chat's own scrollbar. The timeline holds a run of the history, so
//! a list's bar would only measure that run; this one measures the whole chat. Drag or click to
//! seek, point to read the date there; the wheel falls through to the list.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use web_time::Instant;

use gpui::prelude::*;
use gpui::{AnyElement, App, Bounds, FontWeight, MouseButton, Pixels, Window, div, point, px};

use crate::theme::*;

const MIN_THUMB: f32 = 32.;
/// The date eases after its place over this time constant (ms).
const FOLLOW_MS: f32 = 70.;
const LABEL_H: f32 = 34.;
/// A finger's margin above and below the handle.
const HANDLE_SLOP: f32 = 10.;

#[derive(Default)]
pub struct Bar {
    /// The track, in window coordinates.
    pub track: Rc<Cell<Option<Bounds<Pixels>>>>,
    pub shown: bool,
    /// 0..1: how far through the chat the view sits.
    pub top: f32,
    /// 0..1: how much of the chat the view shows.
    pub size: f32,
    pub total: usize,
    /// Messages the view shows, as last measured: maps a place on the track to a message.
    pub visible: f32,
    /// A running mean of `visible` that sizes the thumb, so rows settling don't resize it.
    pub span: f32,
    pub samples: u32,
    pub dragging: bool,
    /// The pointer's offset into the thumb while dragging.
    pub grab: f32,
    /// Where the drag last sought: a held button repeats its last move every frame.
    pub sought: f32,
    /// The pointer's place on the track while it's over it.
    pub hover: Option<f32>,
    /// The date at the place last pointed at, and at the top of the view.
    pub tip: String,
    pub here: String,
    /// The row at the top of the view and the newest held one it's counted from, as last measured.
    pub sig: Option<(usize, String, usize)>,
    /// Places of the open chat's messages that don't count (pending or failed), for this write of
    /// the store, chat and length: so a scroll never walks the messages it passes.
    pub skips: Option<((u64, String, usize), Vec<usize>)>,
    /// The newest held message of the view's run, with its rank from the newest.
    pub anchor: Option<(String, usize)>,
    pub ranks: HashMap<String, (Option<(usize, usize)>, Instant)>,
    pub asking: Option<String>,
    pub times: HashMap<(String, usize), Option<u64>>,
    pub point_want: Option<f32>,
    pub pointing: bool,
    pub seek_want: Option<f32>,
    pub seeking: bool,
    label: Cell<(f32, bool, bool)>,
    shown_y: Cell<f32>,
    last_frame: Cell<Option<Instant>>,
}

#[derive(Clone, Copy)]
pub enum Ev {
    Down(f32),
    /// A finger on the handle: it is held where it is, and nothing seeks until it moves.
    Grab(f32),
    Move(f32),
    Up(f32),
    Leave,
    /// The wheel, in pixels, for the list beneath.
    Wheel(f32),
}

pub type OnEv = Rc<dyn Fn(Ev, &mut Window, &mut App)>;

impl Bar {
    /// Notes which of `msgs` don't count, once per change of them.
    pub fn note_skips<M>(&mut self, seq: u64, chat: &str, msgs: &[M], skip: impl Fn(&M) -> bool) {
        if self.skips.as_ref().is_some_and(|((s, c, n), _)| *s == seq && *n == msgs.len() && c == chat) {
            return;
        }
        let at = msgs.iter().enumerate().filter(|(_, m)| skip(m)).map(|(i, _)| i).collect();
        self.skips = Some(((seq, chat.to_owned(), msgs.len()), at));
    }

    /// How many messages of `range` count, of those last noted.
    pub fn counted_in(&self, range: std::ops::Range<usize>) -> usize {
        let skips = self.skips.as_ref().map_or(&[][..], |(_, at)| at);
        let before = |i: usize| skips.partition_point(|s| *s < i);
        range.len() - (before(range.end) - before(range.start)).min(range.len())
    }

    pub fn track_h(&self) -> f32 {
        self.track.get().map_or(0., |b| f32::from(b.size.height))
    }

    pub fn thumb(&self) -> (f32, f32) {
        let th = self.track_h();
        let h = th.min((self.size * th).max(MIN_THUMB));
        (h, (th - h) * self.top)
    }

    /// The place a press at `y` would put the view, the thumb held at `offset`.
    pub fn at(&self, y: f32, offset: f32) -> f32 {
        let (h, _) = self.thumb();
        ((y - offset) / (self.track_h() - h).max(1.)).clamp(0., 1.)
    }

    pub fn on_thumb(&self, y: f32) -> bool {
        let (h, top) = self.thumb();
        y >= top && y <= top + h
    }

    /// The message a place on the track puts at the top of the view, counted from the newest.
    pub fn newer_at(&self, p: f32) -> usize {
        let span = (self.total as f32 - self.visible).max(0.);
        (self.total as f32 - 1. - p * span).round().max(0.) as usize
    }

    pub fn reset(&mut self) {
        let track = self.track.clone();
        *self = Self { track, ..Self::default() };
    }
}

/// `Intl.DateTimeFormat([], { dateStyle: 'medium' })`.
pub fn date(ms: u64) -> String {
    crate::dates::at_ms(ms as i64).map(|d| crate::dates::date(&d, crate::dates::DateStyle::Medium)).unwrap_or_default()
}

pub fn render(bar: &Bar, window: &mut Window, on: OnEv) -> AnyElement {
    let (thumb_h, thumb_y) = bar.thumb();
    let hovering = bar.hover.is_some();
    let on_thumb = !bar.dragging && bar.hover.is_some_and(|y| bar.on_thumb(y));
    let text = if on_thumb { &bar.here } else { &bar.tip };
    let tip_on = !text.is_empty() && (hovering || bar.dragging);
    // Where the date shows and how; both stay put while it hides.
    let (mut y, mut here, was_on) = bar.label.get();
    if tip_on {
        here = bar.dragging || on_thumb;
        y = if here { thumb_y + thumb_h / 2. } else { bar.hover.unwrap_or(0.) };
    }
    bar.label.set((y, here, tip_on));
    let now = Instant::now();
    let mut shown = bar.shown_y.get();
    if tip_on && !was_on {
        shown = y;
    } else if (y - shown).abs() >= 0.25 {
        let dt = bar.last_frame.get().map_or(16., |t| (now - t).as_secs_f32() * 1000.).min(64.);
        shown += (y - shown) * (1. - (-dt / FOLLOW_MS).exp());
        window.request_slide_frame();
    } else {
        shown = y;
    }
    bar.shown_y.set(shown);
    bar.last_frame.set(((y - shown).abs() >= 0.25).then_some(now));

    let lit = hovering || bar.dragging;
    let probe = bar.track.clone();
    let (down, mv, leave, wheel, finger) = (on.clone(), on.clone(), on.clone(), on.clone(), on.clone());
    let dragging = bar.dragging;
    // A thumb scrolling the chat often runs down the right edge: only the handle takes a finger.
    let touch = cfg!(target_os = "android") || window.last_input_was_touch();
    let rel = |b: Option<Bounds<Pixels>>, p: gpui::Point<Pixels>| b.map_or(0., |b| f32::from(p.y - b.top()));
    let label = (!text.is_empty()).then(|| {
        div()
            .absolute()
            .right(px(24.))
            .top(px(shown - LABEL_H / 2.))
            .h(px(LABEL_H))
            .flex()
            .items_center()
            .gap(px(6.))
            .px(px(10.))
            .rounded(px(6.))
            .border_1()
            .border_color(if here { ca(0x33, 0xdb, 0x98, 0.45) } else { white_a(0.08) })
            .bg(c(0x141414))
            .shadow(vec![gpui::BoxShadow {
                color: ca(0, 0, 0, 0.5),
                offset: point(px(0.), px(4.)),
                blur_radius: px(14.),
                spread_radius: px(0.),
                inset: false,
            }])
            .font_family(INTER)
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .text_color(if here { c(PRIMARY) } else { c(0xffffff) })
            .when(!tip_on, |d| d.invisible())
            .when(here, |d| d.child(div().size(px(6.)).rounded_full().bg(c(PRIMARY))))
            .child(text.clone())
    });
    div()
        .id("chat-scrollbar")
        .absolute()
        .top(px(4.))
        .bottom(px(4.))
        .right_0()
        // A finger is wider than a pointer: the handle's touch area reaches further into the timeline.
        .w(px(if touch { 36. } else { 22. }))
        .when(!bar.shown, |d| d.invisible())
        .child(
            gpui::canvas(
                move |b, window, _| {
                    // The handle was placed from the last frame's track: a resized one needs another,
                    // or a stale handle stays over whatever now sits below.
                    if probe.replace(Some(b)).is_none_or(|was| was.size.height != b.size.height) {
                        window.request_animation_frame();
                    }
                },
                move |b, _, window, _| {
                    // Held, the thumb follows the pointer anywhere until it lets go.
                    if !dragging {
                        return;
                    }
                    let (on_move, on_up) = (on.clone(), on.clone());
                    window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, window, cx| {
                        if phase == gpui::DispatchPhase::Bubble {
                            on_move(Ev::Move(f32::from(e.position.y - b.top())), window, cx);
                        }
                    });
                    window.on_mouse_event(move |e: &gpui::MouseUpEvent, phase, window, cx| {
                        if phase == gpui::DispatchPhase::Bubble && e.button == MouseButton::Left {
                            on_up(Ev::Up(f32::from(e.position.y - b.top())), window, cx);
                        }
                    });
                },
            )
            .absolute()
            .size_full(),
        )
        // Touch: held from touch-down, so the handle drags instead of the timeline panning.
        .when(bar.shown && touch, |d| {
            let track = bar.track.clone();
            d.child(
                div()
                    .absolute()
                    .right_0()
                    .w_full()
                    .top(px(thumb_y - HANDLE_SLOP))
                    .h(px(thumb_h + HANDLE_SLOP * 2.))
                    .occlude()
                    .child(crate::kit::touch_claim("chat-scrollbar", move |phase, at, w, cx| {
                        let y = rel(track.get(), at);
                        match phase {
                            gpui::TouchPhase::Started => finger(Ev::Grab(y), w, cx),
                            gpui::TouchPhase::Moved => finger(Ev::Move(y), w, cx),
                            gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled => {
                                finger(Ev::Up(y), w, cx);
                                finger(Ev::Leave, w, cx);
                            }
                        }
                    })),
            )
        })
        .when(bar.shown && !touch, |d| {
            d.occlude()
                .on_scroll(move |e, w, cx| wheel(Ev::Wheel(f32::from(e.delta.pixel_delta(w.line_height()).y)), w, cx))
                .on_mouse_down(MouseButton::Left, {
                    let track = bar.track.clone();
                    move |e, w, cx| {
                        cx.stop_propagation();
                        down(Ev::Down(rel(track.get(), e.position)), w, cx)
                    }
                })
                .on_mouse_move({
                    let track = bar.track.clone();
                    move |e, w, cx| {
                        if !dragging {
                            mv(Ev::Move(rel(track.get(), e.position)), w, cx)
                        }
                    }
                })
                .on_hover(move |h, w, cx| {
                    if !*h {
                        leave(Ev::Leave, w, cx)
                    }
                })
        })
        .child(
            div()
                .absolute()
                .top(px(thumb_y))
                .right(px(if lit { 4. } else { 5. }))
                .w(px(if lit { 8. } else { 6. }))
                .h(px(thumb_h))
                .rounded(px(3.))
                .bg(white_a(if lit { 0.4 } else { 0.22 })),
        )
        .children(label)
        .into_any_element()
}

/// `.scroll-return-bar`: back to the newest message, with the count of those waiting below.
pub fn return_button(unread: u32, on: Rc<dyn Fn(&mut Window, &mut App)>) -> AnyElement {
    let lit = unread > 0;
    let label = match unread {
        0 => crate::t::jump_present(),
        n if n > 99 => crate::t::jump_new_many(),
        n => crate::t::jump_new(n),
    };
    let ink = if lit { c(PRIMARY) } else { c(0xffffff) };
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(42.))
        .flex()
        .justify_center()
        .child(
            div()
                .id("chat-scroll-return")
                .block_mouse_except_scroll()
                .h(px(32.))
                .flex()
                .items_center()
                .gap(px(8.))
                .pl(px(12.))
                .pr(px(16.))
                .rounded_full()
                .border_1()
                .border_color(if lit { ca(0x33, 0xdb, 0x98, 0.45) } else { white_a(0.1) })
                .bg(c(0x141414))
                .shadow(vec![gpui::BoxShadow {
                    color: ca(0, 0, 0, 0.5),
                    offset: point(px(0.), px(4.)),
                    blur_radius: px(16.),
                    spread_radius: px(0.),
                    inset: false,
                }])
                .font_family(INTER)
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .text_color(ink)
                .cursor_pointer()
                .hover(move |d| {
                    let d = d.bg(c(0x1c1c1c));
                    if lit { d } else { d.border_color(white_a(0.2)) }
                })
                .active(|d| d.opacity(0.75))
                .on_click(move |_, w, cx| on(w, cx))
                .child(gpui::svg().path("icons/chevron-down.svg").size(px(14.)).text_color(ink))
                .child(label),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Context, PlatformInput, Render, TestAppContext, TouchEvent, TouchId, TouchPhase, VisualTestContext};

    use super::*;

    #[derive(Default)]
    struct Seen {
        bar: Vec<&'static str>,
        chat_pans: usize,
    }

    struct Probe {
        bar: Bar,
        seen: Rc<RefCell<Seen>>,
    }

    impl Render for Probe {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let (bar, chat) = (self.seen.clone(), self.seen.clone());
            let on: OnEv = Rc::new(move |ev, _, _| {
                bar.borrow_mut().bar.push(match ev {
                    Ev::Down(_) => "down",
                    Ev::Grab(_) => "grab",
                    Ev::Move(_) => "move",
                    Ev::Up(_) => "up",
                    Ev::Leave => "leave",
                    Ev::Wheel(_) => "wheel",
                })
            });
            div()
                .size_full()
                .child(div().id("chat").size_full().on_scroll(move |e, _, _| {
                    // A fling still coasting from the last swipe may send its end here too.
                    chat.borrow_mut().chat_pans += usize::from(e.touch_phase == TouchPhase::Started)
                }))
                .child(render(&self.bar, window, on))
        }
    }

    /// A finger dragged up 80px from `from`.
    fn swipe(cx: &mut VisualTestContext, from: gpui::Point<Pixels>) {
        let steps = [(TouchPhase::Started, 0.), (TouchPhase::Moved, 40.), (TouchPhase::Moved, 80.), (TouchPhase::Ended, 80.)];
        for (phase, up) in steps {
            cx.update(|window, cx| {
                let position = point(from.x, from.y - px(up));
                let touch = TouchEvent { id: TouchId(1), phase, position, predicted_position: None, force: None, time: None };
                window.dispatch_event(PlatformInput::Touch(touch), cx);
            });
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn only_the_handle_takes_a_finger(cx: &mut TestAppContext) {
        let seen = Rc::new(RefCell::new(Seen::default()));
        let held = seen.clone();
        let (view, cx) = cx.add_window_view(|_, _| Probe { bar: Bar { shown: true, top: 1., size: 0.2, ..Bar::default() }, seen: held });
        cx.run_until_parked();
        let track = view.read_with(cx, |v, _| v.bar.track.get()).expect("drawn");
        let x = track.right() - px(8.);
        // The first touch turns the bar to its touch layout.
        swipe(cx, point(px(20.), px(200.)));
        view.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        *seen.borrow_mut() = Seen::default();

        swipe(cx, point(x, track.top() + px(150.)));
        assert_eq!(seen.borrow().bar, Vec::<&str>::new(), "a swipe off the handle is the chat's");
        assert!(seen.borrow().chat_pans > 0);

        *seen.borrow_mut() = Seen::default();
        let (thumb_h, thumb_y) = view.read_with(cx, |v, _| v.bar.thumb());
        swipe(cx, point(x, track.top() + px(thumb_y + thumb_h / 2.)));
        assert_eq!(seen.borrow().bar.first(), Some(&"grab"));
        assert!(seen.borrow().bar.contains(&"move"));
        assert_eq!(seen.borrow().chat_pans, 0);
    }

    #[test]
    fn messages_that_dont_count_are_noted_once_per_change() {
        let mut bar = Bar::default();
        let msgs = [1, 0, 1, 1, 0, 0, 1];
        bar.note_skips(1, "chat", &msgs, |m| *m == 0);
        for from in 0..=msgs.len() {
            for to in from..=msgs.len() {
                assert_eq!(bar.counted_in(from..to), msgs[from..to].iter().filter(|m| **m == 1).count(), "{from}..{to}");
            }
        }
        bar.note_skips(1, "chat", &msgs, |_| unreachable!("nothing changed"));
        bar.note_skips(2, "chat", &[1, 1, 1], |m| *m == 0);
        assert_eq!(bar.counted_in(0..3), 3);
    }
}

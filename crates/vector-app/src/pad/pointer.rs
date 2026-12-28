//! The pointer a controller drives: drawn over everything while the controller is what was last
//! used, and fed to the window as mouse input.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Context, IntoElement, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PlatformInput, Render, ScrollDelta,
    ScrollEvent, TouchPhase, WeakEntity, Window, canvas, deferred, div, point, prelude::*, px,
};
use web_time::Instant;

use super::mapper::{Mapper, Out, Phase, Shortcut};
use super::{Pad, source};
use crate::theme::c;
use crate::keybinds::{Action, Keymap};

const SIZE: f32 = 18.;

#[derive(Default)]
pub struct Pointer {
    mapper: Mapper,
    shown: bool,
    held: Option<MouseButton>,
    /// The last frame's time while frames are being asked for.
    ticking: Option<Instant>,
    /// Text fields pressed before the A button's press, to tell whether it landed on one.
    text_presses: u64,
    keys: Option<Rc<RefCell<Keymap>>>,
}

impl Pointer {
    /// Reads controllers for as long as `window` lives.
    pub fn start(&mut self, keys: Rc<RefCell<Keymap>>, window: &mut Window, cx: &mut Context<Self>) {
        self.keys = Some(keys);
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        source::start(tx);
        cx.spawn_in(window, async move |this, cx| {
            while let Some(pad) = rx.recv().await {
                if cx.update(|window, cx| deliver(&this, pad, window, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn change(&mut self, pad: Pad, window: &mut Window, cx: &mut Context<Self>) -> Vec<Out> {
        if !window.is_window_active() {
            return self.mapper.adopt(pad);
        }
        if !self.shown && pad != Pad::default() {
            self.shown = true;
            let size = window.viewport_size();
            let [w, h] = [f32::from(size.width), f32::from(size.height)];
            let mouse = window.mouse_position();
            let [x, y] = [f32::from(mouse.x), f32::from(mouse.y)];
            self.mapper.at = if x > 0. && y > 0. && x < w && y < h { [x, y] } else { [w / 2., h / 2.] };
            cx.notify();
        }
        self.mapper.change(pad, Instant::now())
    }

    fn frame(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<Out> {
        if !window.is_window_active() {
            self.ticking = None;
            return self.mapper.adopt(Pad::default());
        }
        let now = Instant::now();
        let dt = self.ticking.map_or(Duration::from_millis(8), |was| now - was);
        let size = window.viewport_size();
        let out = self.mapper.frame(dt, now, [f32::from(size.width), f32::from(size.height)]);
        self.ticking = self.mapper.moving().then_some(now);
        if out.contains(&Out::Move) {
            cx.notify();
        }
        out
    }
}

/// Sends what a change of state means, then keeps frames coming while anything is held over.
pub fn deliver(this: &WeakEntity<Pointer>, pad: Pad, window: &mut Window, cx: &mut gpui::App) {
    let Ok(out) = this.update(cx, |p, cx| p.change(pad, window, cx)) else { return };
    send(this, out, window, cx);
    let start = this.update(cx, |p, _| {
        let start = p.ticking.is_none() && p.mapper.moving() && window.is_window_active();
        if start {
            p.ticking = Some(Instant::now());
        }
        start
    });
    if start.is_ok_and(|s| s) {
        tick(this.clone(), window);
    }
}

fn tick(this: WeakEntity<Pointer>, window: &mut Window) {
    window.on_next_frame(move |window, cx| {
        let Ok(out) = this.update(cx, |p, cx| p.frame(window, cx)) else { return };
        send(&this, out, window, cx);
        if this.update(cx, |p, _| p.ticking.is_some()).is_ok_and(|t| t) {
            tick(this, window);
        }
    });
}

/// Dispatched with nothing borrowed: a listener may reach back into any view.
fn send(this: &WeakEntity<Pointer>, out: Vec<Out>, window: &mut Window, cx: &mut gpui::App) {
    for o in out {
        let Ok((at, held)) = this.update(cx, |p, _| (p.mapper.at, p.held)) else { return };
        let position = point(px(at[0]), px(at[1]));
        match o {
            Out::Move => input(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: held, modifiers: Default::default() }), window, cx),
            Out::Press { right, clicks } => {
                let button = if right { MouseButton::Right } else { MouseButton::Left };
                this.update(cx, |p, cx| {
                    p.held = Some(button);
                    p.text_presses = crate::composer::text_presses();
                    cx.notify();
                })
                .ok();
                input(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: None, modifiers: Default::default() }), window, cx);
                input(PlatformInput::MouseDown(MouseDownEvent { button, position, click_count: clicks, ..Default::default() }), window, cx);
            }
            Out::Release { right, clicks } => {
                let button = if right { MouseButton::Right } else { MouseButton::Left };
                input(PlatformInput::MouseUp(MouseUpEvent { button, position, click_count: clicks, ..Default::default() }), window, cx);
                let before = this.update(cx, |p, cx| {
                    p.held = None;
                    cx.notify();
                    p.text_presses
                });
                if !right && before.is_ok_and(|b| b != crate::composer::text_presses()) {
                    show_keyboard(cx);
                }
            }
            Out::Scroll { dx, dy, phase } => {
                let touch_phase = match phase {
                    Phase::Started => TouchPhase::Started,
                    Phase::Moved => TouchPhase::Moved,
                    Phase::Ended => TouchPhase::Ended,
                };
                input(PlatformInput::Scroll(ScrollEvent { position, delta: ScrollDelta::Pixels(point(px(dx), px(dy))), touch_phase, ..Default::default() }), window, cx);
            }
            Out::Key(key) => press(key, window, cx),
            Out::Shortcut(s) => {
                let action = match s {
                    Shortcut::Switcher => Action::QuickSwitcher,
                    Shortcut::Previous => Action::PrevChannel,
                    Shortcut::Next => Action::NextChannel,
                };
                let keystroke = this.update(cx, |p, _| p.keys.as_ref().and_then(|k| k.borrow().chord(action).map(|c| c.keystroke())));
                if let Ok(Some(keystroke)) = keystroke {
                    window.dispatch_keystroke(keystroke, cx);
                }
            }
            Out::Keyboard => show_keyboard(cx),
        }
    }
}

fn input(e: PlatformInput, window: &mut Window, cx: &mut gpui::App) {
    window.dispatch_event(e.as_platform(gpui::ui_zoom()), cx);
}

fn press(chord: &'static str, window: &mut Window, cx: &mut gpui::App) {
    if let Ok(keystroke) = Keystroke::parse(chord) {
        window.dispatch_keystroke(keystroke, cx);
    }
}

/// Steam's on-screen keyboard types into the focused window. Without Steam there is none to ask.
fn show_keyboard(cx: &mut gpui::App) {
    let steam = ["SteamDeck", "SteamGameId", "GAMESCOPE_WAYLAND_DISPLAY"].iter().any(|v| std::env::var_os(v).is_some()); // i18n-exempt: environment names
    if steam {
        cx.open_url("steam://open/keyboard"); // i18n-exempt: Steam's address
    }
}

impl Render for Pointer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.shown {
            return div().into_any_element();
        }
        let this = cx.entity().downgrade();
        let [x, y] = self.mapper.at;
        let size = if self.held.is_some() { SIZE - 4. } else { SIZE };
        // The real mouse takes over: a move that is not where the controller put the pointer.
        let watch = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase != gpui::DispatchPhase::Capture {
                        return;
                    }
                    this.update(cx, |p, cx| {
                        let [x, y] = p.mapper.at;
                        if p.shown && (f32::from(e.position.x) - x).hypot(f32::from(e.position.y) - y) > 2. {
                            p.shown = false;
                            cx.notify();
                        }
                    })
                    .ok();
                });
            },
        );
        deferred(
            div()
                .absolute()
                .top_0()
                .left_0()
                .child(watch.size_0())
                .child(
                    div()
                        .absolute()
                        .left(px(x - size / 2.))
                        .top(px(y - size / 2.))
                        .size(px(size))
                        .rounded_full()
                        .border_2()
                        .border_color(c(0xffffff))
                        .bg(gpui::black().opacity(0.45)),
                ),
        )
        .with_priority(1000)
        .into_any_element()
    }
}

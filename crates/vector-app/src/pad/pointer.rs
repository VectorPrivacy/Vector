//! What a controller drives. It works in one window at a time: the overlay open over the game in
//! front, else Vector's own while focused. There it moves a pointer, drawn while the controller is
//! what was last used, and feeds that window as mouse input.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, AppContext, Context, Entity, IntoElement, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    PlatformInput, Render, ScrollDelta, ScrollEvent, TouchPhase, Window, canvas, deferred, div, point, prelude::*, px,
};
use web_time::Instant;

use super::mapper::{Mapper, Out, Phase, Shortcut};
use super::shutter::{HOLD, Press, Shutter};
use super::typing::Typing;
use super::{A, DOWN, LEFT, Pad, PadAction, RIGHT, UP, source};
use crate::keybinds::{Action, Keymap};
use crate::theme::c;

const SIZE: f32 = 18.;

#[derive(Default)]
pub struct Pointer {
    mapper: Mapper,
    shutter: Shutter,
    /// The controller as last reported.
    pad: Pad,
    /// The last kind there was, which stays drawn once it is unplugged.
    seen: super::Kind,
    target: Option<AnyWindowHandle>,
    main: Option<AnyWindowHandle>,
    shown: bool,
    /// The controller was used last, in Vector or in a game over it: what the hints go by.
    used: bool,
    /// The controller asked for the overlay that is about to open or close.
    summoned: bool,
    held: Option<MouseButton>,
    /// The on-screen keyboard has the controller.
    typing: Option<Typing>,
    /// The last frame's time while frames are being asked for.
    ticking: Option<Instant>,
    /// Text fields pressed before the A button's press, to tell whether it landed on one.
    text_presses: u64,
    keys: Option<Rc<RefCell<Keymap>>>,
    /// The action whose button the next press sets, and what has been held for it.
    recording: Option<(PadAction, u32)>,
    /// The controller is drawn on the page being used, so its buttons light there and do nothing
    /// that would leave it.
    pub(super) trying: bool,
}

thread_local!(static IN_USE: RefCell<Option<(super::Kind, super::Binds)>> = const { RefCell::new(None) });

/// Whether a controller is what was last used, so hints name its buttons and not keys.
pub fn connected(cx: &mut App) -> bool {
    cursor(cx).read(cx).pad.kind != super::Kind::None
}

pub fn in_use() -> bool {
    IN_USE.with(|u| u.borrow().is_some())
}

/// The buttons bound to `action` on the controller in use, and what kind it is.
pub(super) fn bound(action: PadAction) -> Option<(u32, super::Kind)> {
    IN_USE.with(|u| u.borrow().as_ref().map(|(kind, binds)| (binds.get(action), *kind))).filter(|(mask, _)| *mask != 0)
}

/// The overlay's buttons by name while a controller is in use.
pub fn summon_hint() -> Vec<gpui::SharedString> {
    bound(PadAction::Overlay).into_iter().flat_map(|(mask, kind)| super::binds::bits(mask).map(move |b| super::binds::button_name(b, kind).into())).collect()
}

/// The controller at every change, for what draws it: the pointer tells only of its buttons.
pub(super) struct Live(pub Pad);

pub(super) struct Shared {
    pointer: Entity<Pointer>,
    pub(super) live: Entity<Live>,
    pub(super) panel: Option<gpui::AnyView>,
}

impl gpui::Global for Shared {}

/// The one driver, which every window that can show the pointer renders.
pub fn cursor(cx: &mut App) -> Entity<Pointer> {
    if !cx.has_global::<Shared>() {
        let pointer = cx.new(|_| {
            let mut p = Pointer::default();
            p.mapper.binds = super::Binds::load();
            p
        });
        let live = cx.new(|_| Live(Pad::default()));
        cx.set_global(Shared { pointer, live, panel: None });
    }
    cx.global::<Shared>().pointer.clone()
}

/// Reads controllers from now on, `main` being Vector's window and `keys` its shortcuts.
pub fn start(keys: Rc<RefCell<Keymap>>, main: AnyWindowHandle, cx: &mut App) {
    cursor(cx).update(cx, |p, _| {
        p.keys = Some(keys);
        p.main = Some(main);
    });
    // Every hint on screen changes between keys and buttons with what is in use.
    // So does the App Store's fit, with what is plugged in.
    let mut was = (in_use(), false);
    let pointer = cursor(cx);
    cx.observe(&pointer, move |p, cx| {
        let now = (in_use(), p.read(cx).pad.kind != super::Kind::None);
        if std::mem::replace(&mut was, now) != now {
            cx.refresh_windows();
        }
    })
    .detach();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    source::start(tx);
    cx.spawn(async move |cx| {
        while let Some(pad) = rx.recv().await {
            #[cfg(feature = "devctl")]
            SIMULATED.set(false);
            cx.update(|cx| drive(pad, cx));
        }
    })
    .detach();
}

/// Puts the pointer on `at` in `window`, as a control selected for the next press of A.
pub fn warp(at: gpui::Point<gpui::Pixels>, window: AnyWindowHandle, cx: &mut App) {
    cursor(cx).update(cx, |p, cx| {
        if p.target == Some(window) {
            p.mapper.at = [f32::from(at.x), f32::from(at.y)];
            p.show(true);
            cx.notify();
        }
    });
}

/// An overlay opened or closed: the controller may belong elsewhere now.
pub fn overlays_changed(cx: &mut App) {
    if cx.has_global::<Shared>() {
        cx.defer(|cx| {
            let pad = cursor(cx).read(cx).pad;
            retarget(pad, cx);
        });
    }
}

impl Pointer {
    fn show(&mut self, on: bool) {
        self.shown = on;
        self.used |= on;
        self.publish();
    }

    /// Tells the hints what is in use now.
    fn publish(&self) {
        let now = self.using(crate::steam::game_mode()).map(|kind| (kind, self.mapper.binds.clone()));
        IN_USE.with(|u| *u.borrow_mut() = now);
    }

    /// The controller while it is what was last used. In Game Mode it always is: a touch there
    /// says nothing of a keyboard.
    fn using(&self, game_mode: bool) -> Option<super::Kind> {
        Some(self.pad.kind).filter(|k| (self.used || game_mode) && *k != super::Kind::None)
    }

    /// The controller to draw: the one connected, the last one that was, or the commonest.
    pub(super) fn face(&self) -> super::Kind {
        if self.seen == super::Kind::None { super::Kind::Xbox } else { self.seen }
    }

    pub(super) fn state(&self) -> (Pad, &super::Binds, Option<PadAction>) {
        (self.pad, &self.mapper.binds, self.recording.map(|r| r.0))
    }

    pub(super) fn record(&mut self, action: PadAction, cx: &mut Context<Self>) {
        self.recording = match self.recording {
            _ if self.pad.kind == super::Kind::None => None,
            Some((a, _)) if a == action => None,
            _ => Some((action, 0)),
        };
        cx.notify();
    }

    pub(super) fn rebind(&mut self, change: impl FnOnce(&mut super::Binds), cx: &mut Context<Self>) {
        change(&mut self.mapper.binds);
        self.mapper.binds.save();
        self.publish();
        self.recording = None;
        cx.notify();
    }

    /// Takes a state for the page setting the buttons; A stays a click, so it can still be used.
    fn capture(&mut self, pad: Pad, cx: &mut Context<Self>) -> Pad {
        let Some((action, mut held)) = self.recording else {
            let stays = if self.trying { A | self.mapper.binds.get(PadAction::Back) | UP | DOWN | LEFT | RIGHT } else { u32::MAX };
            return Pad { buttons: pad.buttons & stays, ..pad };
        };
        for bit in (0..17).map(|i| 1u32 << i) {
            if pad.buttons & !A & bit != 0 && held.count_ones() < 2 {
                held |= bit;
            }
        }
        self.recording = Some((action, held));
        if held != 0 && pad.buttons & held == 0 {
            self.rebind(|b| b.set(action, held), cx);
        }
        Pad { buttons: pad.buttons & A, ..pad }
    }
}

#[cfg(feature = "devctl")]
thread_local! {
    static SIMULATED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A simulated state. It reaches Vector's window in the background too, so a test needn't take
/// the screen from whoever is using it, unless it goes by `focus` as a real one does.
#[cfg(feature = "devctl")]
pub fn inject(pad: Pad, focus: bool, cx: &mut App) {
    SIMULATED.set(!focus);
    drive(pad, cx);
}

/// Takes a new controller state.
fn drive(pad: Pad, cx: &mut App) {
    let this = cursor(cx);
    let live = cx.global::<Shared>().live.clone();
    if live.read(cx).0 != pad {
        live.update(cx, |live, cx| {
            live.0 = pad;
            cx.notify();
        });
    }
    let (was, summon) = this.update(cx, |p, cx| {
        let was = std::mem::replace(&mut p.pad, pad);
        if pad.used_since(&was) {
            crate::presence::pad_input();
        }
        if was.kind != pad.kind || was.share != pad.share {
            if p.mapper.binds.fit(&pad) {
                p.mapper.binds.announce();
            }
            p.publish();
        }
        if pad.kind != super::Kind::None {
            p.seen = pad.kind;
        }
        if was.buttons != pad.buttons || was.kind != pad.kind || was.share != pad.share {
            cx.notify();
        }
        let mask = if p.recording.is_some() { 0 } else { p.mapper.binds.get(PadAction::Overlay) };
        let summon = mask != 0 && pad.buttons & mask == mask && was.buttons & mask != mask;
        if pad.buttons & !was.buttons != 0 {
            p.summoned = summon;
        }
        (was, summon)
    });
    // Works whatever is focused: the game has the screen, not Vector.
    if summon
        && let Some(label) = crate::overlay::front::game()
        && let Some((window, overlay)) = crate::overlay::over(&label, cx)
    {
        window.update(cx, |_, window, cx| overlay.update(cx, |o, cx| o.toggle(window, cx))).ok();
    }
    shutter(pad, cx);
    let target = retarget(was, cx);
    if let Some(target) = target
        && type_with(pad, target, cx)
    {
        return;
    }
    let out = this.update(cx, |p, cx| {
        let pad = p.capture(pad, cx);
        if target.is_none() {
            p.mapper.adopt(pad);
            // A game has it, and what Vector shows over the game names its buttons.
            if !p.used && pad.active() {
                p.used = true;
                p.publish();
                cx.notify();
            }
            return Vec::new();
        }
        if !p.shown && pad.active() {
            p.show(true);
            cx.notify();
        }
        p.mapper.change(pad, Instant::now())
    });
    let Some(target) = target else { return };
    send(out, target, cx);
    let begin = this.update(cx, |p, _| {
        let begin = p.ticking.is_none() && p.mapper.moving();
        if begin {
            p.ticking = Some(Instant::now());
        }
        begin
    });
    if begin {
        tick(cx);
    }
}

/// Hands the controller to the on-screen keyboard while it is open in `target`.
fn type_with(pad: Pad, target: AnyWindowHandle, cx: &mut App) -> bool {
    let this = cursor(cx);
    let open = target.update(cx, |_, window, _| crate::keyboard::is_open(window)).unwrap_or(false);
    if !open {
        this.update(cx, |p, cx| {
            if p.typing.take().is_some() {
                // What closed it is still held, and means nothing to the page.
                p.mapper.adopt(pad);
                p.show(true);
                cx.notify();
            }
        });
        return false;
    }
    let mut typing = match this.read(cx).typing {
        Some(typing) => typing,
        None => {
            let out = this.update(cx, |p, _| p.mapper.adopt(Pad::default()));
            send(out, target, cx);
            target.update(cx, |_, window, cx| crate::keyboard::taken_by(pad.kind, window, cx)).ok();
            Typing::begin(pad)
        }
    };
    target.update(cx, |_, window, cx| typing.change(pad, window, cx)).ok();
    let begin = this.update(cx, |p, cx| {
        // Still the controller's turn, so hints keep its names while the ring is away.
        if p.typing.replace(typing).is_none() || (!p.shown && pad.active()) {
            p.show(true);
            cx.notify();
        }
        let begin = p.ticking.is_none() && typing.moving();
        if begin {
            p.ticking = Some(Instant::now());
        }
        begin
    });
    if begin {
        tick(cx);
    }
    true
}

/// Follows the capture buttons, which work over a game whatever is focused.
fn shutter(pad: Pad, cx: &mut App) {
    let press = cursor(cx).update(cx, |p, _| {
        if p.recording.is_some() {
            p.shutter = Shutter::default();
            return None;
        }
        p.shutter.change(pad.buttons, &p.mapper.binds, Instant::now())
    });
    match press {
        Some(Press::Tapped) => capture(PadAction::Shot, cx),
        Some(Press::Began) if crate::overlay::front::game().is_some() => cx
            .spawn(async move |cx| {
                cx.background_executor().timer(HOLD).await;
                cx.update(|cx| {
                    if cursor(cx).update(cx, |p, _| p.shutter.held(&p.mapper.binds, Instant::now())) {
                        capture(PadAction::Clip, cx);
                    }
                });
            })
            .detach(),
        _ => {}
    }
}

/// Captures the game in front, as its keyboard shortcut would.
fn capture(action: PadAction, cx: &mut App) {
    let Some((window, overlay)) = crate::overlay::front::game().and_then(|label| crate::overlay::over(&label, cx)) else { return };
    let busy = {
        let binds = &cursor(cx).read(cx).mapper.binds;
        binds.single(binds.get(action)).is_some_and(|a| !a.captures())
    };
    // An open overlay has the controller, so a button with a use there does only that.
    if busy && overlay.read(cx).is_open() {
        return;
    }
    let key = if action == PadAction::Clip { crate::overlay::Key::Clip } else { crate::overlay::Key::Shot };
    window.update(cx, |_, window, cx| overlay.update(cx, |o, cx| o.key(key, window, cx))).ok();
}

/// Moves the controller to the window it belongs to now, `held` being what it held until then.
fn retarget(held: Pad, cx: &mut App) -> Option<AnyWindowHandle> {
    let this = cursor(cx);
    let overlay = crate::overlay::front::game()
        .and_then(|label| crate::overlay::over(&label, cx))
        .filter(|(_, o)| o.read(cx).open)
        .map(|(window, _)| window);
    source::grab(overlay.is_some());
    let (main, old) = this.read_with(cx, |p, _| (p.main, p.target));
    let active = |w: AnyWindowHandle, cx: &mut App| w.update(cx, |_, window, _| window.is_window_active()).unwrap_or(false);
    #[cfg(feature = "devctl")]
    let active = |w: AnyWindowHandle, cx: &mut App| SIMULATED.get() || active(w, cx);
    let opened = overlay.is_some();
    let target = overlay.or_else(|| main.filter(|&w| active(w, cx)));
    if target == old {
        return target;
    }
    let out = this.update(cx, |p, _| p.mapper.adopt(Pad::default()));
    if let Some(old) = old {
        send(out, old, cx);
    }
    let size = target.and_then(|w| w.update(cx, |_, window, _| window.viewport_size()).ok());
    this.update(cx, |p, cx| {
        p.mapper.adopt(held);
        p.target = target;
        // An overlay can open after the buttons that asked for it are let go.
        let summoned = std::mem::take(&mut p.summoned);
        // Opened without the controller, so with a key or the mouse.
        p.used &= !opened;
        p.show(summoned);
        p.held = None;
        p.typing = None;
        p.ticking = None;
        if let Some(size) = size {
            p.mapper.at = [f32::from(size.width) / 2., f32::from(size.height) / 2.];
        }
        cx.notify();
    });
    target
}

/// Asks for the next frame of held sticks.
fn tick(cx: &mut App) {
    let Some(target) = cursor(cx).read(cx).target else { return };
    let drawn = target.update(cx, |_, window, _| {
        let active = window.is_window_active();
        if active {
            // Deferred out of the window's update: finding the overlay reads every window.
            window.on_next_frame(|_, cx| cx.defer(step));
        }
        active
    });
    // An overlay drawn off screen has no display to pace it.
    if drawn.is_ok_and(|d| !d) {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_millis(16)).await;
            cx.update(step);
        })
        .detach();
    }
}

fn step(cx: &mut App) {
    let this = cursor(cx);
    let pad = this.read(cx).pad;
    if this.read(cx).ticking.is_none() {
        return;
    }
    let Some(target) = retarget(pad, cx) else {
        this.update(cx, |p, _| p.ticking = None);
        return;
    };
    if let Some(mut typing) = this.read(cx).typing {
        target.update(cx, |_, window, cx| typing.frame(window, cx)).ok();
        let more = this.update(cx, |p, _| {
            p.typing = Some(typing);
            p.ticking = typing.moving().then(Instant::now);
            p.ticking.is_some()
        });
        if more {
            tick(cx);
        }
        return;
    }
    let Ok(size) = target.update(cx, |_, window, _| window.viewport_size()) else { return };
    let out = this.update(cx, |p, cx| {
        let now = Instant::now();
        let dt = p.ticking.map_or(Duration::from_millis(8), |was| now - was);
        let out = p.mapper.frame(dt, now, [f32::from(size.width), f32::from(size.height)]);
        p.ticking = p.mapper.moving().then_some(now);
        if out.contains(&Out::Move) && !hosted(target) {
            cx.notify();
        }
        out
    });
    send(out, target, cx);
    if this.read(cx).ticking.is_some() {
        tick(cx);
    }
}

/// Dispatched with nothing borrowed: a listener may reach back into any view.
fn send(out: Vec<Out>, target: AnyWindowHandle, cx: &mut App) {
    let moved = out.contains(&Out::Move);
    for o in out {
        target.update(cx, |_, window, cx| one(o, window, cx)).ok();
    }
    if moved && hosted(target) {
        target.update(cx, |_, window, cx| cursor(cx).read(cx).host(window)).ok();
    }
}

/// Whether the pointer over `window` is drawn by the process showing it, not in its scene.
fn hosted(window: AnyWindowHandle) -> bool {
    #[cfg(target_os = "linux")]
    return crate::miniapp::overlay::hosts_cursor(window);
    #[cfg(not(target_os = "linux"))]
    {
        let _ = window;
        false
    }
}

fn one(o: Out, window: &mut Window, cx: &mut App) {
    let this = cursor(cx);
    let (at, held) = this.read_with(cx, |p, _| (p.mapper.at, p.held));
    let position = point(px(at[0]), px(at[1]));
    let modifiers = gpui::Modifiers::default();
    match o {
        Out::Move => input(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: held, modifiers }), window, cx),
        Out::Press { right, clicks } => {
            let button = if right { MouseButton::Right } else { MouseButton::Left };
            this.update(cx, |p, cx| {
                p.held = Some(button);
                p.text_presses = crate::composer::text_presses();
                cx.notify();
            });
            input(PlatformInput::MouseMove(MouseMoveEvent { position, pressed_button: None, modifiers }), window, cx);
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
            if !right && before != crate::composer::text_presses() {
                show_keyboard(window, cx);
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
        Out::Key(key) => {
            if let Ok(keystroke) = Keystroke::parse(key) {
                window.dispatch_keystroke(keystroke, cx);
            }
        }
        Out::Shortcut(s) => {
            let action = match s {
                Shortcut::Switcher => Action::QuickSwitcher,
                Shortcut::Previous => Action::PrevChannel,
                Shortcut::Next => Action::NextChannel,
            };
            press_shortcut(action, window, cx);
        }
        Out::Keyboard => show_keyboard(window, cx),
    }
}

/// Presses the shortcut `action` is on.
pub fn press_shortcut(action: Action, window: &mut Window, cx: &mut App) {
    let keystroke = cursor(cx).read(cx).keys.as_ref().and_then(|k| k.borrow().chord(action).map(|c| c.keystroke()));
    if let Some(keystroke) = keystroke {
        window.dispatch_keystroke(keystroke, cx);
    }
}

fn input(e: PlatformInput, window: &mut Window, cx: &mut App) {
    window.dispatch_event(e.as_platform(gpui::ui_zoom()), cx);
}

/// Vector's own keyboard, under Steam too: Steam's is still on Steam + X.
fn show_keyboard(window: &mut Window, cx: &mut App) {
    let kind = cursor(cx).read(cx).pad.kind;
    window.defer(cx, move |window, cx| {
        crate::keyboard::open(Some(kind), window, cx);
        cursor(cx).update(cx, |_, cx| cx.notify());
    });
}

impl Pointer {
    fn size(&self) -> f32 {
        if self.held.is_some() { SIZE - 4. } else { SIZE }
    }

    /// Out of the way while the on-screen keyboard is up.
    fn resting(&self, window: &Window) -> bool {
        self.typing.is_some() || crate::keyboard::is_open(window)
    }

    /// Hands the pointer to the host drawing it over `window`, if one does.
    fn host(&self, window: &Window) -> bool {
        #[cfg(target_os = "linux")]
        {
            // The window's scale already counts the interface zoom.
            let k = window.scale_factor();
            let [x, y] = self.mapper.at;
            let at = (self.shown && !self.resting(window)).then(|| [x, y, self.size(), 2.].map(|v| v * k));
            crate::miniapp::overlay::cursor(window.window_handle(), at)
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = window;
            false
        }
    }
}

impl Render for Pointer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.target != Some(window.window_handle()) {
            return div().into_any_element();
        }
        let hosted = self.host(window);
        if !self.shown && !self.used {
            return div().into_any_element();
        }
        let this = cx.entity().downgrade();
        let [x, y] = self.mapper.at;
        let size = self.size();
        let drawn = self.shown && !hosted && !self.resting(window);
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
                        let apart = !p.shown || (f32::from(e.position.x) - x).hypot(f32::from(e.position.y) - y) > 2.;
                        if (p.shown || p.used) && apart {
                            p.used = false;
                            p.show(false);
                            // The pointer picks up where the mouse left off.
                            p.mapper.at = [f32::from(e.position.x), f32::from(e.position.y)];
                            cx.notify();
                        }
                    })
                    .ok();
                });
            },
        );
        deferred(
            // Whole and unmirrored, as its places are the screen's in every language.
            div()
                .absolute()
                .inset_0()
                .keep_ltr()
                .child(watch.size_0())
                .children(drawn.then(|| {
                    div()
                        .absolute()
                        .left(px(x - size / 2.))
                        .top(px(y - size / 2.))
                        .size(px(size))
                        .rounded_full()
                        .border_2()
                        .border_color(c(0xffffff))
                        .bg(gpui::black().opacity(0.45))
                })),
        )
        .with_priority(1000)
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};

    use super::super::{Kind, Pad};
    use super::*;

    const REST: Pad = Pad { kind: Kind::Deck, buttons: 0, left: [0.; 2], right: [0.; 2], lt: 0., rt: 0., share: false };
    const PRESS: Pad = Pad { buttons: A, ..REST };

    struct Page;

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(cursor(cx))
        }
    }

    /// Vector's window, focused, with a controller connected and untouched.
    fn vector(cx: &mut TestAppContext) -> VisualTestContext {
        crate::backend::fixture_runtime();
        let window = cx.add_window(|_, _| Page);
        let mut cx = VisualTestContext::from_window(window.into(), cx);
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        cx.cx.update(|cx| cursor(cx).update(cx, |p, _| p.main = Some(window.into())));
        say(REST, &mut cx);
        cx
    }

    fn say(pad: Pad, cx: &mut VisualTestContext) {
        cx.cx.update(|cx| drive(pad, cx));
        cx.run_until_parked();
    }

    #[gpui::test]
    fn hints_keep_the_controllers_buttons_as_a_game_takes_the_screen(cx: &mut TestAppContext) {
        let mut cx = vector(cx);
        assert!(!in_use(), "connected is not used");
        say(PRESS, &mut cx);
        say(REST, &mut cx);
        assert!(in_use());
        cx.deactivate_window();
        for pad in [PRESS, REST, PRESS] {
            say(pad, &mut cx);
            assert_eq!(summon_hint(), ["View", "Menu"]);
        }
    }

    #[gpui::test]
    fn a_controller_first_used_in_a_game_names_its_buttons(cx: &mut TestAppContext) {
        let mut cx = vector(cx);
        cx.deactivate_window();
        say(REST, &mut cx);
        assert!(!in_use());
        say(PRESS, &mut cx);
        assert_eq!(summon_hint(), ["View", "Menu"]);
    }

    #[gpui::test]
    fn the_mouse_takes_the_hints_back_to_keys(cx: &mut TestAppContext) {
        let mut cx = vector(cx);
        cx.deactivate_window();
        say(PRESS, &mut cx);
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        say(REST, &mut cx);
        assert!(in_use(), "coming back changes nothing by itself");
        cx.simulate_mouse_move(gpui::point(px(10.), px(10.)), None, gpui::Modifiers::default());
        cx.run_until_parked();
        assert!(!in_use());
    }

    #[test]
    fn in_game_mode_a_connected_controller_is_always_the_one_in_use() {
        let mut p = Pointer::default();
        assert_eq!(p.using(true), None);
        p.pad = REST;
        assert_eq!((p.using(true), p.using(false)), (Some(Kind::Deck), None));
    }
}

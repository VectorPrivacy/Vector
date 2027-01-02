//! Vector's own on-screen keyboard, for a controller, a mouse or a finger. It types into the
//! focused box as key presses made inside the window, so nothing outside Vector sees them; what
//! can see the screen still can. Everything here is in window coordinates.

mod board;
mod layout;
mod view;
mod words;

use std::cell::{Cell, RefCell};
use std::time::Duration;

use gpui::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, DispatchPhase, Entity, FocusHandle, IntoElement, Keystroke,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, SharedString, Styled as _, Subscription, Task, WeakEntity, Window, canvas,
    point, px, size,
};
use web_time::Instant;

pub use board::{Dir, Src};
use board::{Board, Nav, Out, Shift};
use layout::{Key, Letters, Mode, Spec};

use crate::backend::device;
use crate::composer::TextInput;

/// Opens by itself on a PIN or password, so its keys are clicked rather than pressed.
pub const SECRETS_KEY: &str = "keyboard_secrets";
/// Those keys are dealt out in a new order each time.
pub const SHUFFLE_KEY: &str = "keyboard_shuffle";

/// A phone and a browser raise a keyboard of their own.
pub const HERE: bool = !cfg!(any(target_os = "android", target_family = "wasm"));
/// Where it takes PINs and passwords. A phone's own keyboard is an app of someone else's.
pub const SECRETS_HERE: bool = !cfg!(target_family = "wasm");

/// Beside a system keyboard, which has to be kept away from a box this one types into.
fn phone() -> bool {
    SECRETS_HERE && crate::touchsel::touch()
}

/// Whether a phone's secrets are typed here: as last picked under a box, else as the setting says.
fn chosen() -> bool {
    let on = setting(SECRETS_KEY);
    PICKED.get().filter(|p| p.1 == on).map_or(on, |p| p.0)
}

fn setting(key: &str) -> bool {
    device::get(key).is_some_and(|v| v == "true")
}

/// The box being typed into.
#[derive(Clone)]
pub enum Field {
    Text(WeakEntity<TextInput>),
    /// A row of digit boxes.
    Digits,
}

pub struct Keyboard {
    board: Board,
    open: Option<AnyWindowHandle>,
    /// It rose by itself, so it leaves with its box.
    auto: bool,
    glass: bool,
    /// A controller drives it: thumbs, button names and larger keys.
    pad: Option<crate::pad::Kind>,
    frame: Bounds<Pixels>,
    /// Pressed by a finger, which hides the key beneath it.
    finger: bool,
    field: Option<Field>,
    words: words::Words,
    offered: Vec<SharedString>,
    look: view::Look,
    timer: Option<Task<()>>,
    leaving: Option<Task<()>>,
    left: Option<Subscription>,
}

struct Shared(Entity<Keyboard>);
impl gpui::Global for Shared {}

thread_local! {
    /// The window and box last seen taking typing.
    static FIELD: RefCell<Option<(gpui::WindowId, FocusHandle, Field)>> = const { RefCell::new(None) };
    static OPEN: Cell<Option<gpui::WindowId>> = const { Cell::new(None) };
    /// The keyboard picked on a phone for the secret being asked for, and the setting it overrides.
    static PICKED: Cell<Option<(bool, bool)>> = const { Cell::new(None) };
    /// Fingers on the keys, and what each presses as.
    static FINGERS: RefCell<Vec<(gpui::TouchId, Src)>> = const { RefCell::new(Vec::new()) };
}

pub fn keyboard(cx: &mut App) -> Entity<Keyboard> {
    if !cx.has_global::<Shared>() {
        let k = cx.new(|_| Keyboard {
            board: Board::new(Spec { mode: Mode::Text, letters: Letters::Qwerty, symbols: false, split: false, width: 800., key_h: 52., gap: 7. }),
            open: None,
            auto: false,
            glass: false,
            pad: None,
            frame: Bounds::default(),
            finger: false,
            field: None,
            words: Default::default(),
            offered: Vec::new(),
            look: Default::default(),
            timer: None,
            leaving: None,
            left: None,
        });
        cx.set_global(Shared(k));
    }
    cx.global::<Shared>().0.clone()
}

pub fn is_open(window: &Window) -> bool {
    OPEN.get() == Some(window.window_handle().window_id())
}

/// The box `focus` tracks takes typing: told each time one paints while focused.
pub fn field(focus: &FocusHandle, window: &mut Window, cx: &mut App, what: impl Fn() -> Field) {
    let id = window.window_handle().window_id();
    if !focus.is_focused(window) {
        return;
    }
    if phone() {
        let secret = mode(&what(), cx) != Mode::Text;
        if !secret {
            PICKED.set(None);
        }
        window.set_own_keyboard(secret && chosen());
    }
    if FIELD.with_borrow(|f| f.as_ref().is_some_and(|f| f.0 == id && f.1 == *focus)) {
        return;
    }
    // Two windows with a box focused would take the keyboard from each other for ever.
    if !window.is_window_active() && FIELD.with_borrow(|f| f.as_ref().is_some_and(|f| f.0 != id)) {
        return;
    }
    let what = what();
    FIELD.with_borrow_mut(|f| *f = Some((id, focus.clone(), what)));
    window.defer(cx, |window, cx| {
        let secret = current(window).is_some_and(|f| mode(&f, cx) != Mode::Text);
        let (wanted, stays) = if phone() { (secret && chosen(), secret && chosen()) } else { (HERE && secret && setting(SECRETS_KEY), true) };
        if !stays && is_open(window) {
            return close(cx);
        }
        if is_open(window) || wanted {
            let k = keyboard(cx);
            let auto = !is_open(window) || k.read(cx).auto;
            show(None, auto, window, cx);
        }
    });
}

fn current(window: &Window) -> Option<Field> {
    let id = window.window_handle().window_id();
    FIELD.with_borrow(|f| f.as_ref().filter(|f| f.0 == id && f.1.is_focused(window)).map(|f| f.2.clone()))
}

fn mode(field: &Field, cx: &App) -> Mode {
    match field {
        Field::Digits => Mode::Pin,
        Field::Text(t) if t.upgrade().is_some_and(|t| t.read(cx).secret()) => Mode::Secret,
        Field::Text(_) => Mode::Text,
    }
}

/// A box was tapped: raises the keyboard that types into it, this one or the phone's.
pub fn raise(window: &mut Window, cx: &mut App) {
    window.request_virtual_keyboard();
    if phone() {
        window.defer(cx, |window, cx| {
            let secret = current(window).is_some_and(|f| mode(&f, cx) != Mode::Text);
            if secret && chosen() && !is_open(window) {
                show(None, true, window, cx);
            }
        });
    }
}

/// Opens for the focused box. `pad` is the controller asking, if one is.
pub fn open(pad: Option<crate::pad::Kind>, window: &mut Window, cx: &mut App) {
    show(pad, false, window, cx);
}

fn show(pad: Option<crate::pad::Kind>, auto: bool, window: &mut Window, cx: &mut App) {
    let k = keyboard(cx);
    let field = current(window);
    let mode = field.as_ref().map_or(Mode::Text, |f| mode(f, cx));
    let fresh = !is_open(window);
    let panel = crate::picker::open_panel(window, cx).is_some();
    if fresh && OPEN.get().is_some() {
        close(cx);
    }
    k.update(cx, |k, cx| {
        k.leaving = None;
        k.auto = auto;
        k.open = Some(window.window_handle());
        if pad.is_some() || fresh {
            k.pad = pad;
        }
        if fresh {
            k.board = Board::new(*k.board.spec());
            k.look = Default::default();
            k.look.opened = Some(Instant::now());
            if pad.is_some() {
                k.board.nav = Nav::Sticks;
            }
            k.learn(cx);
        }
        if k.pad.is_some() && k.board.nav == Nav::None && !panel {
            k.board.nav = Nav::Sticks;
        }
        k.field = field;
        let was = k.board.spec().mode;
        k.fit(mode, window);
        if mode != Mode::Text && (fresh || was != mode) {
            k.board.shuffle(setting(SHUFFLE_KEY), below);
        }
        k.left = FIELD.with_borrow(|f| f.as_ref().map(|f| f.1.clone())).filter(|f| f.is_focused(window)).map(|focus| {
            cx.on_focus_out(&focus.clone(), window, move |k, _, window, cx| {
                // Another window in front takes focus only for as long as it is there.
                if window.is_window_active() || !focus.is_focused(window) {
                    FIELD.with_borrow_mut(|f| *f = None);
                    PICKED.set(None);
                    k.leave(window, cx);
                }
            })
        });
        k.follow(cx);
        cx.notify();
    });
    OPEN.set(Some(window.window_handle().window_id()));
    lift(window, cx);
}

pub fn close(cx: &mut App) {
    let k = keyboard(cx);
    let Some(open) = k.update(cx, |k, cx| {
        k.board.drop_holds();
        FINGERS.with_borrow_mut(Vec::clear);
        k.words = Default::default();
        k.offered.clear();
        k.board.expect(Vec::new());
        k.field = None;
        k.timer = None;
        k.leaving = None;
        k.left = None;
        cx.notify();
        k.open.take()
    }) else {
        return;
    };
    OPEN.set(None);
    cx.defer(move |cx| {
        open.update(cx, |_, window, cx| lift(window, cx)).ok();
    });
}

/// Makes room for the keyboard, or gives it back.
fn lift(window: &mut Window, cx: &mut App) {
    let k = keyboard(cx);
    let height = if is_open(window) {
        // Like a system keyboard's, it counts from the window's edge.
        k.read(cx).frame.size.height + if k.read(cx).glass { px(2. * MARGIN) } else { window.insets().safe_area.bottom }
    } else {
        px(0.)
    };
    window.set_keyboard_inset(height);
}

/// From the operating system's own randomness: an order that can be guessed hides nothing.
fn below(n: usize) -> usize {
    rand::Rng::gen_range(&mut rand::rngs::OsRng, 0..n)
}

const MARGIN: f32 = 20.;

impl Keyboard {
    /// The size and layout for this window, box and way of typing.
    fn fit(&mut self, mode: Mode, window: &Window) {
        let v = window.viewport_size();
        let safe = window.insets().safe_area;
        let (left, w) = (f32::from(safe.left), f32::from(v.width - safe.left - safe.right));
        let h = f32::from(v.height);
        let touch = crate::touchsel::touch();
        let (mut key_h, gap): (f32, f32) = match (mode, self.glass, self.pad.is_some()) {
            (Mode::Pin, ..) => (58., 8.),
            (_, true, _) => (46., 6.),
            (_, _, true) if w >= 700. => (60., 9.),
            _ if w < 520. => (48., 5.),
            _ => (52., 7.),
        };
        // Never more than about half the window, so what is typed stays in view.
        let chrome = 3. * gap + 2. * (gap + 3.) + if mode == Mode::Pin { 0. } else { layout::BAR + gap };
        key_h = key_h.min((h * 0.52 - chrome) / 4.).max(26.);
        let width = match (mode, self.glass) {
            (Mode::Pin, _) => w.min(340.),
            (_, true) => (w - 2. * MARGIN).min(900.),
            _ => w.min(1180.),
        };
        let split = touch && mode != Mode::Pin && w >= 700.;
        let symbols = self.board.spec().symbols && mode == self.board.spec().mode;
        let lang = vector_i18n::language();
        self.board.turkic = matches!(lang.split(['-', '_']).next(), Some("tr" | "az"));
        self.board.set(Spec { mode, letters: Letters::of(&lang), symbols, split, width, key_h, gap });
        let (width, height) = (self.board.laid.width, self.board.laid.height);
        let floor = safe.bottom;
        let bottom = v.height - floor - if self.glass { px(MARGIN) } else { px(0.) };
        self.frame = Bounds::new(point(px(left + (w - width) / 2.), bottom - px(height)), size(px(width), px(height)));
    }

    /// Whether the deck lies under `at`: docked, it is as wide as the window.
    fn covers(&self, at: gpui::Point<Pixels>) -> bool {
        if self.glass { self.frame.contains(&at) } else { at.y >= self.frame.top() }
    }

    /// Reads this account's recent messages for words, off the main thread.
    fn learn(&mut self, cx: &mut Context<Self>) {
        let rx = crate::backend::run(async move {
            let texts: Vec<(Box<str>, bool)> = {
                let state = vector_core::STATE.lock().await;
                let each = (words::MESSAGES / state.chats.len().max(1)).max(60);
                let recent = |c: &vector_core::Chat| {
                    let mine = |m: &vector_core::compact::CompactMessage| (Box::from(m.content()), m.flags.is_mine());
                    c.messages.iter().rev().take(each).map(mine).collect::<Vec<_>>()
                };
                state.chats.iter().flat_map(recent).take(words::MESSAGES).collect()
            };
            words::Words::learn(texts.iter().map(|t| (&*t.0, t.1)))
        });
        cx.spawn(async move |this, cx| {
            if let Ok(words) = rx.await {
                this.update(cx, |k, cx| {
                    if k.open.is_some() {
                        k.words = words;
                        k.follow(cx);
                        cx.notify();
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    /// The box changed: new suggestions, and a capital where a sentence opens.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let input = match &self.field {
            Some(Field::Text(t)) => t.upgrade(),
            _ => None,
        };
        let Some(input) = input.filter(|_| self.board.spec().mode == Mode::Text) else {
            self.offered.clear();
            self.board.expect(Vec::new());
            return;
        };
        let input = input.read(cx);
        let before = &input.text()[..input.caret().min(input.text().len())];
        let capital = input.holds_words() && words::opens_sentence(before);
        if self.board.shift != Shift::Lock {
            self.board.shift = if capital { Shift::Once } else { Shift::Off };
        }
        let expected = if input.holds_words() && self.pad.is_some() { self.words.letters(before) } else { Vec::new() };
        self.board.expect(expected);
        self.offered = if input.holds_words() {
            let up = |w: String| if capital { capitalised(&w, self.board.turkic) } else { w };
            self.words.suggest(before).into_iter().map(|w| up(w).into()).collect()
        } else {
            Vec::new()
        };
    }

    /// Focus left the box: goes too, unless another box takes it at once.
    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.leaving = Some(cx.spawn_in(window, async move |_, cx| {
            cx.background_executor().timer(Duration::from_millis(120)).await;
            cx.update(|window, cx| {
                if current(window).is_none() {
                    close(cx);
                }
            })
            .ok();
        }));
    }

    /// The suggestion on screen at `place`: the best sits in the middle.
    fn word(&self, place: u8) -> Option<&SharedString> {
        self.offered.get([1, 0, 2][place as usize])
    }
}

fn capitalised(w: &str, turkic: bool) -> String {
    let mut it = w.chars();
    it.next().map_or(String::new(), |c| layout::upper(c, turkic).to_string() + it.as_str())
}

// ---- what drives it

/// Changes the board, then types what came of it.
fn act(window: &mut Window, cx: &mut App, change: impl FnOnce(&mut Board, Instant) -> Vec<Out>) {
    let k = keyboard(cx);
    let out = k.update(cx, |k, cx| {
        let out = change(&mut k.board, Instant::now());
        k.wake(window, cx);
        cx.notify();
        out
    });
    say(out, window, cx);
}

/// Outside the event that caused it: a press is still travelling through the window's listeners.
fn say(out: Vec<Out>, window: &mut Window, cx: &mut App) {
    if out.is_empty() {
        return;
    }
    window.defer(cx, move |window, cx| {
        for o in out {
            one(o, window, cx);
        }
        let k = keyboard(cx);
        k.update(cx, |k, cx| {
            k.field = current(window).or(k.field.take());
            if k.open.is_some() {
                k.follow(cx);
            }
            cx.notify();
        });
    });
}

fn one(o: Out, window: &mut Window, cx: &mut App) {
    let named = |key: &str| Keystroke { key: key.into(), ..Default::default() };
    let word_back = if cfg!(target_os = "macos") { "alt-backspace" } else { "ctrl-backspace" };
    let stroke = match o {
        Out::Type(' ') => Keystroke { key: "space".into(), key_char: Some(" ".into()), ..Default::default() },
        Out::Type(c) => Keystroke { key: c.to_lowercase().to_string(), key_char: Some(c.to_string()), ..Default::default() },
        Out::Back => named("backspace"),
        Out::BackWord => Keystroke::parse(word_back).unwrap_or_default(),
        Out::Enter => named("enter"),
        Out::Left => named("left"),
        Out::Right => named("right"),
        Out::Word(i) => return take_word(i, window, cx),
        Out::Emoji => {
            let handle = window.window_handle();
            return cx.defer(move |cx| {
                if !crate::overlay::emoji(handle, cx) {
                    let press = |window: &mut Window, cx: &mut App| crate::pad::press_shortcut(crate::keybinds::Action::EmojiPicker, window, cx);
                    handle.update(cx, |_, window, cx| press(window, cx)).ok();
                }
            });
        }
        Out::Hide => return close(cx),
        Out::Paste => Keystroke::parse(if cfg!(target_os = "macos") { "cmd-v" } else { "ctrl-v" }).unwrap_or_default(),
    };
    window.dispatch_keystroke(stroke, cx);
}

fn take_word(i: u8, window: &mut Window, cx: &mut App) {
    let k = keyboard(cx);
    let Some(word) = k.read(cx).word(i).cloned() else { return };
    let Some(Field::Text(input)) = k.read(cx).field.clone() else { return };
    input
        .update(cx, |input, cx| {
            let caret = input.caret().min(input.text().len());
            let from = caret - words::partial(&input.text()[..caret]).len();
            input.replace(from..caret, &format!("{word} "), window, cx);
        })
        .ok();
}

impl Keyboard {
    /// Holds, repeats and short presses run on the clock, and only while there are any.
    fn wake(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.timer = self.board.due().map(|due| {
            cx.spawn_in(window, async move |this, cx| {
                let wait = due.saturating_duration_since(Instant::now());
                cx.background_executor().timer(wait).await;
                this.update_in(cx, |k, window, cx| {
                    let out = k.board.tick(Instant::now());
                    k.wake(window, cx);
                    cx.notify();
                    say(out, window, cx);
                })
                .ok();
            })
        });
    }
}

pub fn press(src: Src, cap: usize, x: f32, window: &mut Window, cx: &mut App) {
    act(window, cx, |b, now| b.press(src, cap, x, now));
}

pub fn release(src: Src, window: &mut Window, cx: &mut App) {
    let mut let_go = None;
    act(window, cx, |b, now| {
        let (key, out) = b.release(src, now);
        let_go = key;
        out
    });
    let shuffled = keyboard(cx).read(cx).board.shuffled;
    match let_go {
        // The next digit is somewhere else, so one watched click says nothing of the next.
        Some(Key::Char(_)) if shuffled => keyboard(cx).update(cx, |k, cx| {
            if k.board.spec().mode == Mode::Pin {
                k.board.shuffle(true, below);
                cx.notify();
            }
        }),
        Some(Key::Symbols) if shuffled => act(window, cx, |b, _| {
            b.shuffle(true, below);
            Vec::new()
        }),
        Some(Key::Shuffle) => {
            device::set(SHUFFLE_KEY, if shuffled { "false" } else { "true" });
            act(window, cx, |b, _| {
                b.shuffle(!shuffled, below);
                Vec::new()
            });
        }
        _ => {}
    }
}

/// A stick's tilt, -1..1.
pub fn stick(hand: usize, x: f32, y: f32, window: &mut Window, cx: &mut App) {
    let k = keyboard(cx);
    let before = |b: &Board| (b.nav, b.aim, b.pop.as_ref().map(|p| p.picked));
    let was = before(&k.read(cx).board);
    let out = k.update(cx, |k, cx| {
        let out = k.board.stick(hand, x, y, Instant::now());
        if before(&k.board) != was {
            cx.notify();
        }
        out
    });
    say(out, window, cx);
}

/// A controller took over: its buttons' names, and keys sized for a sofa.
pub fn taken_by(kind: crate::pad::Kind, window: &mut Window, cx: &mut App) {
    keyboard(cx).update(cx, |k, cx| {
        k.pad = Some(kind);
        k.board.nav = Nav::Sticks;
        k.fit(k.board.spec().mode, window);
        cx.notify();
    });
    lift(window, cx);
}

/// The key a trigger presses: the one its thumb aims at.
pub fn press_aimed(hand: usize, window: &mut Window, cx: &mut App) {
    act(window, cx, |b, now| {
        b.nav = Nav::Sticks;
        let src = if hand == 0 { Src::Left } else { Src::Right };
        b.chosen(hand, now).map_or(Vec::new(), |cap| b.press(src, cap, 0., now))
    });
}

/// A trigger started down (`on`), or was let go before it pressed.
pub fn squeeze(hand: usize, on: bool, window: &mut Window, cx: &mut App) {
    act(window, cx, |b, now| {
        if on { b.steady(hand, now) } else { b.ease(hand, now) }
        Vec::new()
    });
}

/// A button that stands for one key.
pub fn press_button(src: Src, window: &mut Window, cx: &mut App) {
    let key = match src {
        Src::Back => Key::Back,
        Src::Space => Key::Space,
        Src::Shift => Key::Shift,
        Src::Symbols => Key::Symbols,
        Src::Hide => return close(cx),
        Src::Word => Key::Word(1),
        Src::Enter => Key::Enter,
        _ => return,
    };
    act(window, cx, |b, now| b.find(key).map_or(Vec::new(), |cap| b.press(src, cap, 0., now)));
}

pub fn step(dir: Dir, window: &mut Window, cx: &mut App) {
    act(window, cx, |b, _| b.step(dir));
}

/// Presses the ringed key. With a ring for each thumb it takes the middle word, or the left one's
/// key where no words are offered.
pub fn press_ring(window: &mut Window, cx: &mut App) {
    let board = &keyboard(cx).read(cx).board;
    let ring = match board.nav {
        Nav::Ring => board.ring,
        Nav::Sticks if board.secret() => board.aim[0],
        _ => None,
    };
    match ring {
        Some(cap) => press(Src::Ring, cap, 0., window, cx),
        None => press_button(Src::Word, window, cx),
    }
}

pub fn release_ring(window: &mut Window, cx: &mut App) {
    release(Src::Ring, window, cx);
    release(Src::Word, window, cx);
}

/// Something else on screen takes the ring, if a controller has the keyboard open here.
pub fn rest(window: &Window, cx: &mut App) -> bool {
    if !is_open(window) {
        return false;
    }
    keyboard(cx).update(cx, |k, cx| {
        let pad = k.pad.is_some() && k.board.nav != Nav::Pointer;
        if pad {
            k.board.nav = Nav::None;
            k.board.resting = true;
            cx.notify();
        }
        pad
    })
}

/// A stick is choosing from a held key, or moving the caret.
pub fn steered(cx: &App) -> bool {
    cx.try_global::<Shared>().is_some_and(|s| s.0.read(cx).board.steered())
}

// ---- in the window

/// A keyboard has left too little height to space a secret's screen out.
pub fn cramped(window: &Window) -> bool {
    let ime = window.insets().ime.bottom;
    ime > px(0.) && window.viewport_size().height - ime < px(400.)
}

/// A keyboard has left a chat room for little more than its message box, as on a phone held sideways.
pub fn tight(window: &Window) -> bool {
    window.insets().ime.bottom > px(0.) && crate::kit::safe_size(window).height < px(240.)
}

/// Under a PIN or password: the way to the keyboard for someone not signed in yet.
pub fn offer(focus: FocusHandle, what: Field, window: &Window) -> Option<gpui::AnyElement> {
    use gpui::prelude::*;
    if !SECRETS_HERE {
        return None;
    }
    let up = if phone() { chosen() } else { is_open(window) };
    let label = match (phone(), up) {
        (true, true) => crate::t::keyboard_use_phone(),
        (true, false) => crate::t::keyboard_use_own(),
        (false, true) => crate::t::keyboard_put_away(),
        (false, false) => crate::t::keyboard_use(),
    };
    Some(
        gpui::div()
            .id("use-keyboard")
            // Sideways over a keyboard, every row counts.
            .mt(px(if cramped(window) { 6. } else { 18. }))
            .h(px(30.))
            .px(px(12.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(8.))
            .cursor_pointer()
            .text_size(px(13.))
            .text_color(crate::theme::c(0xb2b2b2))
            .hover(|d| d.bg(crate::theme::white_a(0.06)).text_color(crate::theme::c(0xffffff)))
            // The box keeps its focus: it is what the keyboard types into.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(move |_, window, cx| {
                // It types into this box, which a press elsewhere may have left.
                if !focus.is_focused(window) {
                    window.focus(&focus, cx);
                    FIELD.with_borrow_mut(|f| *f = Some((window.window_handle().window_id(), focus.clone(), what.clone())));
                }
                if phone() {
                    pick(!up, window, cx)
                } else if up {
                    close(cx)
                } else {
                    open(None, window, cx)
                }
            })
            .child(gpui::svg().path("icons/keyboard.svg").size(px(17.)).flex_none().text_color(crate::theme::c(0xb2b2b2)))
            .child(label)
            .into_any_element(),
    )
}

/// The same under a phone's other PINs and passwords, where a password this keyboard has no
/// letters for must still find its way in.
pub fn offer_phone(focus: FocusHandle, what: Field, window: &Window) -> Option<gpui::AnyElement> {
    if phone() { offer(focus, what, window) } else { None }
}

/// A phone's secret is typed here from now on, or with the phone's keyboard.
fn pick(own: bool, window: &mut Window, cx: &mut App) {
    PICKED.set(Some((own, setting(SECRETS_KEY))));
    window.set_own_keyboard(own);
    if own {
        show(None, true, window, cx);
    } else {
        close(cx);
        window.request_virtual_keyboard();
    }
    window.refresh();
}

/// A finger on the keys: down as it lands, and never waiting for the one before it to lift.
fn touched(e: &gpui::TouchEvent, window: &mut Window, cx: &mut App) -> bool {
    use gpui::TouchPhase::*;
    let k = keyboard(cx);
    let lift = |src: Src, window: &mut Window, cx: &mut App| {
        FINGERS.with_borrow_mut(|f| f.retain(|f| f.1 != src));
        release(src, window, cx);
    };
    match e.phase {
        Started => {
            if !is_open(window) || !k.read(cx).covers(e.position) {
                return false;
            }
            let (p, x) = local(&k, e.position, cx);
            let last = FINGERS.with_borrow(|f| f.last().map(|f| f.1));
            let src = if last == Some(Src::Pointer) { Src::Ring } else { Src::Pointer };
            let cap = k.update(cx, |k, _| {
                k.finger = true;
                k.board.nav = Nav::None;
                k.board.hover = None;
                k.board.at(p)
            });
            if let Some(cap) = cap {
                // Pressed before the other lifts: lifting may deal the keys out again.
                press(src, cap, x, window, cx);
                if let Some(last) = last {
                    lift(last, window, cx);
                }
                FINGERS.with_borrow_mut(|f| f.push((e.id, src)));
            }
        }
        Moved => {
            if FINGERS.with_borrow(|f| f.iter().any(|f| f.0 == e.id && f.1 == Src::Pointer)) {
                let (_, x) = local(&k, e.position, cx);
                act(window, cx, |b, _| b.drag(x));
            }
        }
        Ended | Cancelled => {
            let src = FINGERS.with_borrow(|f| f.iter().find(|f| f.0 == e.id).map(|f| f.1));
            if let Some(src) = src {
                lift(src, window, cx);
            }
        }
    }
    true
}

/// First in a window's root, so it hears the pointer before anything else: a press on a key is
/// no press outside the popover being typed into, and never takes focus from its box.
pub fn catch(glass: bool, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let on = is_open(window);
    // A box that lost focus with nobody watching is a new one when it is focused again.
    let id = window.window_handle().window_id();
    FIELD.with_borrow_mut(|f| {
        if f.as_ref().is_some_and(|f| f.0 == id && !f.1.is_focused(window)) {
            *f = None;
            // The secret it was picked for is no longer being asked for.
            PICKED.set(None);
        }
    });
    if on {
        let k = keyboard(cx);
        k.update(cx, |k, cx| {
            k.glass = glass;
            let (was, mode) = (k.frame, k.board.spec().mode);
            k.fit(mode, window);
            if k.frame != was {
                cx.notify();
            }
        });
        window.defer(cx, |window, cx| lift(window, cx));
    }
    if phone() {
        window.set_raw_touch(on.then(|| std::rc::Rc::new(touched) as gpui::RawTouch));
    }
    canvas(
        |_, _, _| (),
        move |_, _, window, _| {
            if !on {
                return;
            }
            window.on_mouse_event(|e: &MouseDownEvent, phase, window, cx| {
                let k = keyboard(cx);
                if phase != DispatchPhase::Capture || !k.read(cx).covers(e.position) {
                    return;
                }
                cx.stop_propagation();
                window.prevent_default();
                if e.button != MouseButton::Left {
                    return;
                }
                let (p, x) = local(&k, e.position, cx);
                k.update(cx, |k, _| {
                    k.finger = crate::touchsel::touch();
                    k.board.nav = Nav::Pointer;
                    k.board.hover = k.board.at(p);
                });
                if let Some(cap) = k.read(cx).board.hover {
                    press(Src::Pointer, cap, x, window, cx);
                }
            });
            window.on_mouse_event(|e: &MouseMoveEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let k = keyboard(cx);
                let (p, x) = local(&k, e.position, cx);
                let over = k.read(cx).frame.contains(&e.position).then(|| k.read(cx).board.at(p)).flatten();
                let (was, nav) = (k.read(cx).board.hover, k.read(cx).board.nav);
                if over != was {
                    k.update(cx, |k, cx| {
                        k.board.hover = over;
                        if over.is_some() {
                            k.board.nav = Nav::Pointer;
                        } else if nav == Nav::Pointer {
                            k.board.nav = Nav::None;
                        }
                        cx.notify();
                    });
                }
                if e.pressed_button == Some(MouseButton::Left) && k.read(cx).board.down_by(Src::Pointer) {
                    cx.stop_propagation();
                    act(window, cx, |b, _| b.drag(x));
                }
            });
            window.on_mouse_event(|e: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && e.button == MouseButton::Left && keyboard(cx).read(cx).board.down_by(Src::Pointer) {
                    cx.stop_propagation();
                    release(Src::Pointer, window, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

fn local(k: &Entity<Keyboard>, at: gpui::Point<Pixels>, cx: &App) -> ([f32; 2], f32) {
    let o = k.read(cx).frame.origin;
    let x = f32::from(at.x - o.x);
    ([x, f32::from(at.y - o.y)], x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Focusable as _, Modifiers, TestAppContext, VisualTestContext, div, prelude::*};

    /// A window with a text box, keyboard included, that counts presses outside a popover.
    struct Page {
        input: Entity<TextInput>,
        outside: usize,
        offers: bool,
    }

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(catch(false, window, cx))
                .child(div().w(px(300.)).h(px(40.)).child(self.input.clone()).on_mouse_down_out(cx.listener(|p, _, _, _| p.outside += 1)))
                .children(self.offers.then(|| div().debug_selector(|| "offer".into()).children(offer(self.input.focus_handle(cx), Field::Text(self.input.downgrade()), window))))
                .child(keyboard(cx))
        }
    }

    use gpui::Render;

    fn page(cx: &mut TestAppContext, build: fn(TextInput) -> TextInput) -> (Entity<Page>, &mut VisualTestContext) {
        cx.update(crate::composer::bind_keys);
        OPEN.set(None);
        FIELD.with_borrow_mut(|f| *f = None);
        let (page, cx) = cx.add_window_view(|_, cx| Page { input: cx.new(|cx| build(TextInput::new("", cx))), outside: 0, offers: false });
        cx.update(|window, cx| {
            let focus = page.read(cx).input.focus_handle(cx);
            window.focus(&focus, cx);
        });
        cx.run_until_parked();
        (page, cx)
    }

    fn raise(pad: bool, cx: &mut VisualTestContext) {
        cx.update(|window, cx| open(pad.then_some(crate::pad::Kind::Xbox), window, cx));
        cx.run_until_parked();
    }

    fn click(key: Key, cx: &mut VisualTestContext) {
        let at = cx.update(|_, cx| {
            let k = keyboard(cx);
            let k = k.read(cx);
            let m = k.board.laid.caps[k.board.find(key).unwrap()].at.mid();
            k.frame.origin + point(px(m[0]), px(m[1]))
        });
        cx.simulate_click(at, Modifiers::default());
        cx.run_until_parked();
    }

    fn text(page: &Entity<Page>, cx: &mut VisualTestContext) -> String {
        cx.update(|_, cx| page.read(cx).input.read(cx).text().to_string())
    }

    #[gpui::test]
    fn clicked_keys_type_and_the_page_hears_no_click(cx: &mut TestAppContext) {
        let (page, cx) = page(cx, |t| t.assisted());
        raise(false, cx);
        assert!(cx.update(|window, _| window.insets().ime.bottom) > px(100.));
        for key in ["h", "i"] {
            click(Key::Char(key.chars().next().unwrap()), cx);
        }
        click(Key::Space, cx);
        click(Key::Char('q'), cx);
        click(Key::Back, cx);
        click(Key::Char('.'), cx);
        assert_eq!(text(&page, cx), "Hi .");
        assert_eq!(page.read_with(cx, |p, _| p.outside), 0);
        click(Key::Hide, cx);
        assert!(!cx.update(|window, _| is_open(window)));
        assert_eq!(cx.update(|window, _| window.insets().ime.bottom), px(0.));
    }

    #[gpui::test]
    fn two_thumbs_type(cx: &mut TestAppContext) {
        let (page, cx) = page(cx, |t| t);
        raise(true, cx);
        cx.update(|window, cx| {
            stick(0, -1., 0., window, cx);
            press_aimed(0, window, cx);
            // The right thumb lands before the left lets go.
            press_aimed(1, window, cx);
            release(Src::Left, window, cx);
            release(Src::Right, window, cx);
            press_button(Src::Space, window, cx);
            release(Src::Space, window, cx);
        });
        cx.run_until_parked();
        assert_eq!(text(&page, cx), "ak ");
    }

    #[gpui::test]
    fn a_suggestion_finishes_the_word(cx: &mut TestAppContext) {
        let (page, cx) = page(cx, |t| t.assisted());
        raise(true, cx);
        cx.update(|_, cx| {
            keyboard(cx).update(cx, |k, _| k.words = words::Words::learn([("hello there", true), ("hello there", true)].into_iter()))
        });
        click(Key::Char('h'), cx);
        click(Key::Word(1), cx);
        assert_eq!(text(&page, cx), "Hello ");
        cx.update(|window, cx| {
            press_button(Src::Word, window, cx);
            release(Src::Word, window, cx);
        });
        cx.run_until_parked();
        assert_eq!(text(&page, cx), "Hello there ");
    }

    #[gpui::test]
    fn a_password_gets_a_keyboard_that_forgets(cx: &mut TestAppContext) {
        let (page, cx) = page(cx, |t| t.with_look(crate::composer::Look { masked: true, ..Default::default() }));
        raise(false, cx);
        cx.update(|_, cx| {
            let k = keyboard(cx);
            assert_eq!(k.read(cx).board.spec().mode, Mode::Secret);
            k.update(cx, |k, _| k.board.shuffle(true, below));
        });
        for c in "secret".chars() {
            click(Key::Char(c), cx);
        }
        assert_eq!(text(&page, cx), "secret", "a shuffled key types what it shows");
        cx.update(|_, cx| assert!(keyboard(cx).read(cx).offered.is_empty()));
    }

    fn finger(id: u64, phase: gpui::TouchPhase, key: Key, cx: &mut VisualTestContext) {
        let at = cx.update(|_, cx| {
            let k = keyboard(cx);
            let k = k.read(cx);
            let m = k.board.laid.caps[k.board.find(key).unwrap()].at.mid();
            k.frame.origin + point(px(m[0]), px(m[1]))
        });
        cx.simulate_event(gpui::TouchEvent { id: gpui::TouchId(id), phase, position: at, predicted_position: None, force: None, time: None });
        cx.run_until_parked();
    }

    #[gpui::test]
    fn a_phones_keyboard_is_kept_from_a_secret(cx: &mut TestAppContext) {
        crate::touchsel::force_touch();
        PICKED.set(Some((true, setting(SECRETS_KEY))));
        let (page, cx) = page(cx, |t| t.with_look(crate::composer::Look { masked: true, ..Default::default() }));
        cx.update(|window, cx| super::raise(window, cx));
        cx.run_until_parked();
        assert!(cx.update(|window, _| is_open(window) && window.own_keyboard()));
        assert!(!cx.update(|window, _| window.has_platform_input_handler()), "the phone is told of no field");

        use gpui::TouchPhase::*;
        // The second finger lands before the first lifts.
        finger(1, Started, Key::Char('o'), cx);
        assert_eq!(text(&page, cx), "o", "typed as the finger lands");
        finger(2, Started, Key::Char('k'), cx);
        finger(1, Ended, Key::Char('o'), cx);
        finger(2, Ended, Key::Char('k'), cx);
        assert_eq!(text(&page, cx), "ok");
        assert_eq!(page.read_with(cx, |p, _| p.outside), 0);
        cx.simulate_keystrokes("a");
        assert_eq!(text(&page, cx), "oka", "a hardware key still types");

        cx.update(|window, cx| pick(false, window, cx));
        cx.run_until_parked();
        assert!(!cx.update(|window, _| is_open(window) || window.own_keyboard()));
        assert!(cx.update(|window, _| window.has_platform_input_handler()));
        PICKED.set(None);
    }

    #[gpui::test]
    fn a_phones_message_box_keeps_its_own_keyboard(cx: &mut TestAppContext) {
        crate::touchsel::force_touch();
        PICKED.set(Some((true, setting(SECRETS_KEY))));
        let (_page, cx) = page(cx, |t| t.assisted());
        cx.update(|window, cx| super::raise(window, cx));
        cx.run_until_parked();
        assert!(!cx.update(|window, _| is_open(window) || window.own_keyboard()));
        assert!(cx.update(|window, _| window.has_platform_input_handler()));
    }

    fn follow_the_link(cx: &mut TestAppContext) {
        PICKED.set(None);
        let (page, cx) = page(cx, |t| t.with_look(crate::composer::Look { masked: true, ..Default::default() }));
        page.update(cx, |p, cx| {
            p.offers = true;
            cx.notify();
        });
        cx.update(|window, cx| window.blur(cx));
        cx.run_until_parked();
        let at = cx.debug_bounds("offer").unwrap();
        cx.simulate_click(point(at.left() + px(40.), at.bottom() - px(10.)), Modifiers::default());
        cx.run_until_parked();
        assert!(cx.update(|window, cx| is_open(window) && page.read(cx).input.focus_handle(cx).is_focused(window)));
        cx.update(|_, cx| assert_eq!(keyboard(cx).read(cx).board.spec().mode, Mode::Secret));
        click(Key::Char('a'), cx);
        assert_eq!(text(&page, cx), "a");
        PICKED.set(None);
    }

    #[gpui::test]
    fn the_link_under_a_secret_opens_onto_its_box(cx: &mut TestAppContext) {
        follow_the_link(cx);
    }

    #[gpui::test]
    fn a_phones_link_opens_onto_its_box(cx: &mut TestAppContext) {
        crate::touchsel::force_touch();
        follow_the_link(cx);
    }

    #[gpui::test]
    fn a_phones_pick_lasts_only_while_its_box_has_focus(cx: &mut TestAppContext) {
        crate::touchsel::force_touch();
        let (page, cx) = page(cx, |t| t.with_look(crate::composer::Look { masked: true, ..Default::default() }));
        cx.update(|window, cx| pick(true, window, cx));
        cx.run_until_parked();
        assert!(PICKED.get().is_some());
        cx.update(|window, cx| {
            window.blur(cx);
            window.refresh();
        });
        cx.run_until_parked();
        assert!(PICKED.get().is_none());
        drop(page);
    }

    #[gpui::test]
    fn it_leaves_when_its_box_does(cx: &mut TestAppContext) {
        let (_page, cx) = page(cx, |t| t);
        cx.update(|window, _| window.activate_window());
        raise(false, cx);
        cx.update(|window, cx| window.blur(cx));
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(200));
        cx.run_until_parked();
        assert!(!cx.update(|window, _| is_open(window)));
    }
}

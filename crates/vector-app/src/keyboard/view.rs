//! The keyboard as drawn: Tiles that lift under the pointer, sink when pressed, and a ring per
//! thumb gliding between them.

use gpui::{
    BoxShadow, Context, Div, FontWeight, Hsla, IntoElement, Render, SharedString, Window, deferred, div, point, prelude::*, px, svg,
};
use web_time::Instant;

use super::board::{Nav, Shift, Src};
use super::layout::{Cap, Key, Mode, Rect};
use super::{Keyboard, MARGIN};
use crate::kit::bezier;
use crate::theme::{ACCENT, BADGE_INK, PRIMARY, RUBIK, TEXT, c, ca, hex};

/// A value on its way somewhere, picked up from wherever it stands when sent elsewhere.
#[derive(Clone, Copy, Default)]
struct Slide {
    from: f32,
    to: f32,
    at: Option<Instant>,
}

impl Slide {
    fn go(&mut self, to: f32, secs: f32, curve: &dyn Fn(f32) -> f32) -> f32 {
        if to != self.to {
            *self = Slide { from: self.now(secs, curve), to, at: Some(Instant::now()) };
        }
        let now = self.now(secs, curve);
        if self.at.is_some() {
            crate::kit::keep_moving();
        }
        now
    }

    fn now(&mut self, secs: f32, curve: &dyn Fn(f32) -> f32) -> f32 {
        let Some(at) = self.at else { return self.to };
        let t = at.elapsed().as_secs_f32() / secs;
        if t >= 1. || crate::motion::reduced() {
            self.at = None;
            return self.to;
        }
        self.from + (self.to - self.from) * curve(t)
    }
}

#[derive(Clone, Copy, Default)]
struct KeyLook {
    down: Slide,
    lift: Slide,
    ring: Slide,
    bar: Slide,
}

#[derive(Clone, Copy, Default)]
struct RingLook {
    sides: [Slide; 4],
    shown: bool,
}

#[derive(Default)]
pub struct Look {
    pub opened: Option<Instant>,
    keys: Vec<KeyLook>,
    rings: [RingLook; 2],
    caret: Slide,
}

/// Between two theme colours.
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let (a, b, t) = (hex(a), hex(b), t.clamp(0., 1.));
    let part = |s: u32| {
        let (a, b) = ((a >> s & 0xff) as f32, (b >> s & 0xff) as f32);
        ((a + (b - a) * t).round() as u32) << s
    };
    part(16) | part(8) | part(0)
}

fn glow(color: Hsla, blur: f32) -> Vec<BoxShadow> {
    vec![BoxShadow { color, offset: point(px(0.), px(0.)), blur_radius: px(blur), spread_radius: px(0.), inset: false }]
}

fn placed(r: Rect) -> Div {
    div().absolute().left(px(r.x)).top(px(r.y)).w(px(r.w)).h(px(r.h))
}

impl Keyboard {
    fn key(&mut self, i: usize, cap: Cap, caret: f32) -> gpui::AnyElement {
        let b = &self.board;
        let (secret, down) = (b.secret(), b.down(i));
        let hover = b.nav == Nav::Pointer && b.hover == Some(i);
        let ringed = match b.nav {
            Nav::Ring => b.ring == Some(i),
            Nav::Sticks => b.aim[..=b.thumb(1)].contains(&Some(i)),
            _ => false,
        };
        let holdable = b.holdable(&cap);
        let lit = matches!(cap.key, Key::Shift if b.shift != Shift::Off) || matches!(cap.key, Key::Shuffle if b.shuffled);
        let special = !matches!(cap.key, Key::Char(_) | Key::Space);
        let word = matches!(cap.key, Key::Word(_));

        if matches!(cap.key, Key::Word(n) if self.word(n).is_none()) {
            return div().into_any_element();
        }

        let look = &mut self.look.keys[i];
        let pressed = if down {
            look.down.go(1., 0.04, &|t| t)
        } else {
            look.down.go(0., 0.19, &bezier(0.2, 1.6, 0.4, 1.))
        };
        let lift = look.lift.go(if hover && !down { 1. } else { 0. }, 0.17, &|t| 1. - (1. - t) * (1. - t));
        let ring = look.ring.go(if ringed && !down { 1. } else { 0. }, 0.12, &|t| t);
        // Fills while a hold is on its way to more; an ordinary tap is over before it starts.
        let bar = if down && holdable { look.bar.go(1., 0.38, &|t| ((t - 0.34) / 0.66).max(0.)) } else { look.bar.go(0., 0.001, &|t| t) };

        let (base, edge, ink) = match cap.key {
            Key::Enter => (PRIMARY, PRIMARY, BADGE_INK),
            _ if lit => (ACCENT, ACCENT, BADGE_INK),
            Key::Word(1) => (0x1c1c1c, 0x1c1c1c, TEXT),
            Key::Word(_) => (0x090909, 0x090909, TEXT),
            _ if special => (0x0e0e0e, 0x1c1c1c, TEXT),
            _ => (0x161616, 0x202020, TEXT),
        };
        let bright = lit || cap.key == Key::Enter;
        let raised = if bright { ACCENT } else { 0x262626 };
        let aimed = if bright { ACCENT } else { mix(0x161616, ACCENT, 0.09) };
        // A secret's press stays grey: the key must not light up for the room.
        let (sunk, sunk_ink) = if secret && !bright { (0x2c2c2c, TEXT) } else { (ACCENT, BADGE_INK) };
        let paint = |base: u32, raised: u32, aimed: u32, sunk: u32| mix(mix(mix(base, raised, lift), aimed, ring), sunk, pressed);
        let ground = paint(base, raised, aimed, sunk);
        let border = paint(edge, if bright { ACCENT } else { 0x3a3a3a }, aimed, sunk);
        let ink = mix(ink, sunk_ink, pressed);

        let small = self.board.spec().key_h < 40.;
        let font = (self.board.spec().key_h * 0.385).clamp(13., 23.);
        let icon = |path: &'static str| svg().path(path).size(px(if small { 17. } else { 21. })).flex_none().text_color(c(ink)).into_any_element();
        let text = |t: SharedString, size: f32| div().text_size(px(size)).child(t).into_any_element();
        let face = match cap.key {
            Key::Char(ch) => text(self.board.face(ch).to_string().into(), font),
            Key::Space if caret > 0. => text(crate::t::keyboard_caret(), 13.),
            Key::Space if secret => div().into_any_element(),
            Key::Space => div().text_size(px(13.)).text_color(c(mix(0x8f8f8f, sunk_ink, pressed))).child(crate::t::keyboard_space()).into_any_element(),
            Key::Back => icon("ui/kb-back.svg"),
            Key::Enter => icon("ui/kb-enter.svg"),
            Key::Shift if self.board.shift == Shift::Lock => icon("ui/kb-caps.svg"),
            Key::Shift => icon("ui/kb-shift.svg"),
            Key::Symbols => text(if self.board.spec().symbols { "abc" } else { "123" }.into(), 14.), // i18n-exempt: as printed on keyboards
            Key::Emoji => icon("icons/smile-face.svg"),
            Key::Paste => icon("ui/kb-paste.svg"),
            Key::Hide => icon("icons/chevron-down.svg"),
            Key::Shuffle if self.board.spec().mode == Mode::Pin => icon("icons/shuffle.svg"),
            Key::Shuffle => div()
                .flex()
                .items_center()
                .gap(px(6.))
                .text_size(px(13.))
                .child(svg().path("icons/shuffle.svg").size(px(15.)).text_color(c(ink)))
                .child(crate::t::keyboard_shuffle())
                .into_any_element(),
            Key::Word(n) => {
                let word = self.word(n).cloned().unwrap_or_default();
                div().px(px(8.)).max_w_full().truncate().text_size(px(15.)).child(word).into_any_element()
            }
        };
        let fade = if cap.key == Key::Space { 1. } else { 1. - 0.88 * caret };
        let glyph = self.glyph(cap.key);
        let r = cap.at;
        let tile = div()
            .size_full()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(px(if word { 8. } else { 10. }))
            .border_1()
            .border_color(c(border))
            .bg(c(ground))
            .text_color(c(ink))
            .child(div().max_w_full().flex().justify_center().opacity(fade).child(face))
            .children(cap.hint.map(|h| {
                div()
                    .absolute()
                    .top(px(2.))
                    .right(px(6.))
                    .text_size(px(10.))
                    .text_color(c(mix(0x8f8f8f, sunk_ink, pressed)))
                    .opacity(fade)
                    .child(h.to_string())
            }))
            .when(bar > 0., |d| {
                let w = r.w * 0.56;
                d.child(div().absolute().left(px(r.w * 0.22)).bottom(px(4.)).h(px(3.)).w(px(w * bar)).rounded_full().bg(c(sunk_ink)))
            })
            .children(glyph.map(|(name, ink)| {
                div()
                    .absolute()
                    .bottom(px(3.))
                    .right(px(4.))
                    .h(px(15.))
                    .min_w(px(18.))
                    .px(px(4.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(8.))
                    .bg(c(0x2a2a2a))
                    .text_color(c(ink))
                    .text_size(px(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .opacity(fade)
                    .child(name)
            }));
        let scale = 1. - 0.07 * pressed + 0.05 * ring * (1. - pressed);
        let shift = -lift * (1. - pressed);
        if scale == 1. && shift == 0. {
            return placed(r).child(tile).into_any_element();
        }
        placed(r).child(gpui::zoom(tile).scale(scale).shift(0., shift)).into_any_element()
    }

    /// The controller button that presses this key from anywhere.
    fn glyph(&self, key: Key) -> Option<(&'static str, u32)> {
        use crate::pad::{A, B, LB, RB, button_ink, button_name};
        let kind = self.pad.filter(|_| self.board.nav != Nav::Pointer)?;
        let bit = match key {
            Key::Back => LB,
            Key::Space => RB,
            Key::Shift => crate::pad::L3,
            Key::Symbols => crate::pad::R3,
            Key::Hide => B,
            Key::Enter => crate::pad::VIEW,
            Key::Word(1) if self.board.nav == Nav::Sticks && !self.offered.is_empty() => A,
            _ => return None,
        };
        // Lifted, to read on the chip's grey.
        let ink = button_ink(bit, kind).map_or(TEXT, |[r, g, b]| mix(u32::from_be_bytes([0, r, g, b]), 0xffffff, 0.12));
        Some((button_name(bit, kind), ink))
    }

    fn ring(&mut self, slot: usize, cap: Option<usize>, tag: Option<&'static str>, color: Hsla) -> Option<[Div; 2]> {
        let look = &mut self.look.rings[slot];
        let Some(cap) = cap else {
            look.shown = false;
            return None;
        };
        let r = self.board.laid.caps[cap].at;
        let out = if self.board.down(cap) { 0. } else { 4. };
        let to = [r.x - out, r.y - out, r.w + 2. * out, r.h + 2. * out];
        if !std::mem::replace(&mut look.shown, true) {
            look.sides = to.map(|v| Slide { from: v, to: v, at: None });
        }
        let glide = bezier(0.2, 1.25, 0.4, 1.);
        let mut at = to;
        for (side, v) in look.sides.iter_mut().zip(&mut at) {
            *v = side.go(*v, 0.095, &glide);
        }
        let at = Rect { x: at[0], y: at[1], w: at[2], h: at[3] };
        // Under the keys, as a shadow fills its own box too.
        let halo = placed(at).rounded(px(13.)).shadow(glow(color.opacity(0.4), 20.));
        let line = div()
            .absolute()
            .inset_0()
            .rounded(px(13.))
            .border(px(if self.board.spec().key_h > 56. { 3. } else { 2. }))
            .border_color(color);
        // Beside the line and not in it: a border is painted over what its box holds.
        let ring = placed(at).child(line).children(tag.map(|t| {
            div()
                .absolute()
                .top(px(-12.))
                .left(px(-10.))
                .h(px(18.))
                .px(px(6.))
                .flex()
                .items_center()
                .rounded_full()
                .bg(color)
                .text_color(c(0x030303))
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .child(t)
        }));
        Some([halo, ring])
    }

    /// The number and accents over a held key.
    fn choices(&self) -> Option<Div> {
        let p = self.board.pop.as_ref()?;
        let key = self.board.laid.caps[p.cap].at;
        let cell = self.board.option_w(p.cap).min((self.board.laid.width - 20.) / p.options.len() as f32);
        let w = cell * p.options.len() as f32 + 12.;
        let x = (key.mid()[0] - cell / 2. - 6.).min(self.board.laid.width - w - 4.).max(4.);
        let at = Rect { x, y: key.y - key.h - 16., w, h: key.h + 8. };
        let options = p.options.iter().enumerate().map(|(i, o)| {
            div()
                .w(px(cell))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(9.))
                .text_size(px(22.))
                .text_color(c(TEXT))
                .when(i == p.picked, |d| d.bg(c(ACCENT)).text_color(c(BADGE_INK)))
                .child(o.to_string())
        });
        Some(
            placed(at)
                .p(px(5.))
                .flex()
                .rounded(px(14.))
                .bg(c(0x1c1c1c))
                .border_1()
                .border_color(c(0x3a3a3a))
                .shadow(vec![BoxShadow { color: ca(0, 0, 0, 0.5), offset: point(px(0.), px(3.)), blur_radius: px(16.), spread_radius: px(0.), inset: false }])
                .children(options),
        )
    }

    /// The letter above a finger that covers its key; never a secret's.
    fn peek(&self) -> Option<Div> {
        if !self.finger || self.board.secret() || self.board.pop.is_some() {
            return None;
        }
        let i = self.board.held(Src::Pointer)?;
        let cap = self.board.laid.caps[i];
        let Key::Char(ch) = cap.key else { return None };
        let r = cap.at;
        Some(
            placed(Rect { x: r.x - 7., y: r.y - r.h - 12., w: r.w + 14., h: r.h + 6. })
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(12.))
                .bg(c(ACCENT))
                .text_color(c(BADGE_INK))
                .text_size(px(30.))
                .child(self.board.face(ch).to_string()),
        )
    }
}

impl Render for Keyboard {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        if self.open != Some(window.window_handle()) {
            return div().into_any_element();
        }
        let n = self.board.laid.caps.len();
        self.look.keys.resize(n, KeyLook::default());
        let caret = self.look.caret.go(self.board.steering() as u8 as f32, 0.14, &|t| t);
        let caps = self.board.laid.caps.clone();
        let keys: Vec<_> = caps.into_iter().enumerate().map(|(i, cap)| self.key(i, cap, caret)).collect();
        let (mint, white) = (c(ACCENT), c(0xffffff));
        let rings = match self.board.nav {
            Nav::Sticks => {
                use crate::pad::{Kind, trigger_name};
                let [left, right] = self.board.aim;
                let kind = self.pad.unwrap_or(Kind::Xbox);
                let one = self.board.spec().mode == Mode::Pin;
                [self.ring(0, left, Some(trigger_name(false, kind)), mint), self.ring(1, right.filter(|_| !one), Some(trigger_name(true, kind)), white)]
            }
            Nav::Ring => [self.ring(0, self.board.ring, None, mint), self.ring(1, None, None, white)],
            _ => [self.ring(0, None, None, mint), self.ring(1, None, None, white)],
        };
        let (halos, rings): (Vec<_>, Vec<_>) = rings.into_iter().flatten().map(|[halo, ring]| (halo, ring)).unzip();
        let (mode, laid) = (self.board.spec().mode, (self.board.laid.width, self.board.laid.height));
        let keys = div()
            .relative()
            .keep_ltr()
            .w(px(laid.0))
            .h(px(laid.1))
            .children(halos)
            .children(keys)
            .when(mode == Mode::Secret, |d| {
                let gap = self.board.spec().gap;
                d.child(
                    div()
                        .absolute()
                        .left(px(gap + 6.))
                        .top(px(gap + 3.))
                        .h(px(super::layout::BAR))
                        .max_w(px(laid.0 - 150.))
                        .flex()
                        .items_center()
                        .text_size(px(13.))
                        .text_color(c(0x8f8f8f))
                        .child(div().truncate().child(crate::t::keyboard_secret())),
                )
            })
            .children(rings)
            .children(self.choices())
            .children(self.peek());

        let up = self.look.opened.map_or(1., |at| {
            let t = (at.elapsed().as_secs_f32() / 0.22).min(1.);
            if t >= 1. || crate::motion::reduced() {
                self.look.opened = None;
                return 1.;
            }
            crate::kit::keep_moving();
            bezier(0.2, 0.9, 0.3, 1.)(t)
        });
        let safe = window.insets().safe_area;
        let floor = safe.bottom;
        let deck = div().id("vector-keyboard-deck").absolute().left_0().right_0().font_family(RUBIK).flex().justify_center();
        let deck = if self.glass {
            deck.bottom(floor + px(MARGIN)).child(
                div()
                    .id("vector-keyboard")
                    .occlude()
                    .rounded(px(18.))
                    .bg(ca(9, 9, 9, 0.84))
                    .backdrop_blur(px(18.))
                    .shadow(vec![BoxShadow { color: ca(0, 0, 0, 0.6), offset: point(px(0.), px(24.)), blur_radius: px(60.), spread_radius: px(0.), inset: false }])
                    .child(keys)
                    .child(div().absolute().inset_0().rounded(px(18.)).border_1().border_color(c(0x2a2a2a))),
            )
        } else {
            deck.occlude()
                .bottom_0()
                .pb(floor)
                .pl(safe.left)
                .pr(safe.right)
                .bg(c(0x090909))
                .child(
                    div().absolute().top(px(-1.)).left_0().right_0().h(px(1.)).bg(c(crate::theme::DIVIDER)),
                )
                .child(keys)
        };
        if crate::kit::easing() {
            window.request_animation_frame();
        }
        let deck = gpui::zoom(div().absolute().inset_0().child(deck)).shift(0., 40. * (1. - up)).opacity(up);
        deferred(div().absolute().inset_0().child(deck)).with_priority(900).into_any_element()
    }
}

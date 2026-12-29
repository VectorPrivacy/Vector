//! The keyboard's state, without a window: what is aimed at, held down and typed. Every press
//! types at once; holding it offers more and swaps what was typed.

use std::time::Duration;

use web_time::Instant;

use super::layout::{self, Cap, Key, Laid, Mode, Spec};

/// What presses a key. Each holds one at a time, so two thumbs overlap freely.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Src {
    Pointer,
    Left,
    Right,
    Ring,
    /// Controller buttons that stand for one key.
    Back,
    Space,
    Shift,
    Symbols,
    Hide,
    Word,
    Enter,
}

const SRCS: usize = 11;

/// What the box is to be told.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Out {
    Type(char),
    Back,
    BackWord,
    Enter,
    Left,
    Right,
    Word(u8),
    Emoji,
    Paste,
    Hide,
}

/// What shows where the next press lands.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Nav {
    #[default]
    None,
    Pointer,
    Sticks,
    Ring,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dir {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Shift {
    #[default]
    Off,
    Once,
    Lock,
}

struct Hold {
    cap: usize,
    key: Key,
    /// It typed a capital.
    upper: bool,
    at: Instant,
    /// Past [`HOLD`]: it means more than a press now.
    long: bool,
    next: Option<Instant>,
    repeats: u32,
    /// Each stick's tilt when the hold turned long; steering is from there.
    from: [Option<f32>; 2],
    /// The pointer's x at the press, and the steps already taken from it.
    x: f32,
    steps: i32,
    steered: Option<Instant>,
}

/// How a stick came to its key.
#[derive(Clone, Copy, Default)]
struct Thumb {
    since: Option<Instant>,
    /// The furthest it tilted there.
    far: f32,
    typed: bool,
    /// The key it sprang back from, and when.
    slipped: Option<(usize, Instant)>,
    /// Its trigger is on the way down, until then at most.
    still: Option<Instant>,
}

pub struct Pop {
    pub src: Src,
    pub cap: usize,
    pub options: Vec<char>,
    pub picked: usize,
}

const HOLD: Duration = Duration::from_millis(380);
/// A press shows for at least this long, however quick.
const SEEN: Duration = Duration::from_millis(80);
const REPEAT: Duration = Duration::from_millis(70);
const REPEAT_WORD: Duration = Duration::from_millis(210);
const LETTERS_BEFORE_WORDS: u32 = 14;
const DEAD: f32 = 0.14;
/// What a stick's key is worth to it over the others, in sizes of a key, and what the likeliest
/// next letter is. Together under a half less a fair margin, so no key's middle is ever taken.
const GRIP: f32 = 0.32;
const LIKELY: f32 = 0.2;
/// A trigger on its way down holds the aim for this long: squeezing it nudges the thumb.
const STILL: Duration = Duration::from_millis(150);
/// A key pointed at for `RESTED` is still the one meant for `SLIP` after the thumb lets go.
const SLIP: Duration = Duration::from_millis(90);
const RESTED: Duration = Duration::from_millis(60);

pub struct Board {
    spec: Spec,
    pub laid: Laid,
    deal: Vec<char>,
    pub shuffled: bool,
    pub shift: Shift,
    pub turkic: bool,
    pub nav: Nav,
    pub hover: Option<usize>,
    pub ring: Option<usize>,
    /// The key each stick aims at.
    pub aim: [Option<usize>; 2],
    /// Where each stick stands.
    tilt: [[f32; 2]; 2],
    thumbs: [Thumb; 2],
    /// The sticks show nothing until both have been let go.
    pub resting: bool,
    /// How likely each letter is next, 0..1.
    likely: Vec<(char, f32)>,
    holds: [Option<Hold>; SRCS],
    /// Keys let go too soon to have been seen down.
    fading: Vec<(usize, Instant)>,
    pub pop: Option<Pop>,
}

impl Board {
    pub fn new(spec: Spec) -> Self {
        let mut b = Board {
            laid: layout::lay(&spec, &[]),
            spec,
            deal: Vec::new(),
            shuffled: false,
            shift: Shift::Off,
            turkic: false,
            nav: Nav::None,
            hover: None,
            ring: None,
            aim: [None; 2],
            tilt: [[0.; 2]; 2],
            thumbs: Default::default(),
            resting: false,
            likely: Vec::new(),
            holds: Default::default(),
            fading: Vec::new(),
            pop: None,
        };
        b.home();
        b
    }

    pub fn spec(&self) -> &Spec {
        &self.spec
    }

    pub fn secret(&self) -> bool {
        self.spec.mode != Mode::Text
    }

    /// Lays the keys out anew, keeping what is aimed at and held by where it was.
    pub fn set(&mut self, spec: Spec) {
        if spec == self.spec {
            return;
        }
        let same = (spec.mode, spec.symbols, spec.letters) == (self.spec.mode, self.spec.symbols, self.spec.letters);
        if !same {
            self.deal.clear();
        }
        let mode = spec.mode != self.spec.mode;
        if mode {
            self.likely.clear();
            self.shift = Shift::Off;
        }
        let old = std::mem::replace(&mut self.laid, layout::lay(&spec, &self.deal));
        let scale = [spec.width / old.width, self.laid.height / old.height];
        self.spec = spec;
        let moved = |i: usize| {
            let m = old.caps[i].at.mid();
            nearest(&self.laid.caps, [m[0] * scale[0], m[1] * scale[1]])
        };
        self.hover = None;
        self.thumbs = Default::default();
        self.ring = self.ring.and_then(moved);
        self.aim = self.aim.map(|a| a.and_then(moved));
        for h in self.holds.iter_mut().flatten() {
            h.cap = moved(h.cap).unwrap_or(0);
        }
        self.fading.clear();
        if let Some(cap) = self.pop.as_ref().and_then(|p| moved(p.cap)) {
            self.pop.as_mut().unwrap().cap = cap;
        }
        if mode || self.aim.contains(&None) {
            self.home();
        }
    }

    /// Deals the letters or digits out again; `below(n)` picks evenly from `0..n`.
    pub fn shuffle(&mut self, on: bool, mut below: impl FnMut(usize) -> usize) {
        self.shuffled = on;
        self.deal.clear();
        if on && self.secret() {
            self.deal = layout::dealt(&self.spec);
            for i in (1..self.deal.len()).rev() {
                self.deal.swap(i, below(i + 1));
            }
        }
        self.laid = layout::lay(&self.spec, &self.deal);
    }

    fn home(&mut self) {
        self.aim = [self.home_key(0), self.home_key(1)];
    }

    /// Which ring a stick moves: a PIN's few keys have one, for either thumb.
    pub fn thumb(&self, hand: usize) -> usize {
        if self.spec.mode == Mode::Pin { 0 } else { hand }
    }

    /// Where a thumb at rest points: the middle of its half's middle row.
    fn home_key(&self, hand: usize) -> Option<usize> {
        let row: Vec<usize> = (0..self.laid.caps.len()).filter(|&i| self.laid.caps[i].row == Some(1)).collect();
        if self.spec.mode == Mode::Pin {
            return row.get(1).copied();
        }
        row.get(if hand == 0 { 2 } else { 7 }).copied()
    }

    /// What a key types or shows, as shifted now.
    pub fn face(&self, c: char) -> char {
        if self.shift == Shift::Off { c } else { layout::upper(c, self.turkic) }
    }

    pub fn down(&self, cap: usize) -> bool {
        self.holds.iter().flatten().any(|h| h.cap == cap) || self.fading.iter().any(|f| f.0 == cap)
    }

    pub fn held(&self, src: Src) -> Option<usize> {
        self.holds[src as usize].as_ref().map(|h| h.cap)
    }

    pub fn down_by(&self, src: Src) -> bool {
        self.holds[src as usize].is_some()
    }

    /// Whether holding this key does more than pressing it.
    pub fn holdable(&self, cap: &Cap) -> bool {
        match cap.key {
            Key::Char(c) => !self.secret() && !layout::alternates(c, cap.hint).is_empty(),
            Key::Back => true,
            Key::Shift => self.spec.mode != Mode::Pin,
            Key::Space => !self.secret(),
            _ => false,
        }
    }

    /// Space is held, and steers the caret.
    pub fn steering(&self) -> bool {
        self.holds.iter().flatten().any(|h| h.long && h.key == Key::Space)
    }

    pub fn at(&self, p: [f32; 2]) -> Option<usize> {
        let i = nearest(&self.laid.caps, p)?;
        // The gaps belong to the nearest key: no press between two is lost.
        (self.laid.caps[i].at.away(p) <= self.spec.gap).then_some(i)
    }

    pub fn find(&self, key: Key) -> Option<usize> {
        self.laid.caps.iter().position(|c| c.key == key)
    }

    // ---- pressing

    pub fn press(&mut self, src: Src, cap: usize, x: f32, now: Instant) -> Vec<Out> {
        let mut out = Vec::new();
        if self.holds[src as usize].is_some() {
            return out;
        }
        let Some(&c) = self.laid.caps.get(cap) else { return out };
        if self.steering() {
            return out;
        }
        // The other thumb typed on: a choice made stands, a key merely held long stays itself.
        if let Some(p) = self.pop.take()
            && self.holds[p.src as usize].as_ref().is_some_and(|h| h.steered.is_some() || h.steps != 0)
        {
            out.extend([Out::Back, Out::Type(p.options[p.picked])]);
        }
        if let Src::Left | Src::Right = src {
            let hand = self.thumb(src as usize - Src::Left as usize);
            let t = &mut self.thumbs[hand];
            *t = Thumb { typed: true, still: None, slipped: None, ..*t };
        }
        let next = self.holdable(&c).then_some(now + HOLD);
        self.holds[src as usize] =
            Some(Hold { cap, key: c.key, upper: self.shift != Shift::Off, at: now, long: false, next, repeats: 0, from: [None; 2], x, steps: 0, steered: None });
        match c.key {
            Key::Char(ch) => {
                out.push(Out::Type(self.face(ch)));
                if self.shift == Shift::Once {
                    self.shift = Shift::Off;
                }
            }
            Key::Space => out.push(Out::Type(' ')),
            Key::Back => out.push(Out::Back),
            Key::Enter => out.push(Out::Enter),
            Key::Word(i) => out.push(Out::Word(i)),
            Key::Emoji => out.push(Out::Emoji),
            Key::Paste => out.push(Out::Paste),
            Key::Shift => self.shift = if self.shift == Shift::Off { Shift::Once } else { Shift::Off },
            Key::Symbols | Key::Hide | Key::Shuffle => {}
        }
        out
    }

    /// Lets go. The caller deals a PIN's digits out again after one is typed.
    pub fn release(&mut self, src: Src, now: Instant) -> (Option<Key>, Vec<Out>) {
        let Some(h) = self.holds[src as usize].take() else { return (None, Vec::new()) };
        let mut out = Vec::new();
        if now < h.at + SEEN {
            self.fading.push((h.cap, h.at + SEEN));
        }
        if self.pop.as_ref().is_some_and(|p| p.src == src) {
            let p = self.pop.take().unwrap();
            out.extend([Out::Back, Out::Type(p.options[p.picked])]);
        }
        match h.key {
            Key::Symbols => self.set(Spec { symbols: !self.spec.symbols, ..self.spec }),
            Key::Hide => out.push(Out::Hide),
            _ => {}
        }
        // The sticks may have moved while they were steering or their key was held.
        if self.nav == Nav::Sticks {
            self.aim(0, now);
            self.aim(self.thumb(1), now);
        }
        (Some(h.key), out)
    }

    /// Everything let go without effect: the controller or the window went away.
    pub fn drop_holds(&mut self) {
        self.holds = Default::default();
        self.fading.clear();
        self.pop = None;
    }

    /// When [`Board::tick`] next has something to do.
    pub fn due(&self) -> Option<Instant> {
        self.holds.iter().flatten().filter_map(|h| h.next).chain(self.fading.iter().map(|f| f.1)).chain(self.thumbs.iter().filter_map(|t| t.still)).min()
    }

    pub fn tick(&mut self, now: Instant) -> Vec<Out> {
        let mut out = Vec::new();
        self.fading.retain(|f| f.1 > now);
        for hand in 0..2 {
            if self.thumbs[hand].still.is_some_and(|t| t <= now) {
                self.ease(hand, now);
            }
        }
        for i in 0..SRCS {
            let Some(h) = self.holds[i].as_mut().filter(|h| h.next.is_some_and(|n| n <= now)) else { continue };
            h.next = None;
            let first = !std::mem::replace(&mut h.long, true);
            match h.key {
                Key::Back => {
                    h.repeats += 1;
                    // A word deleted from a secret would tell where its words end.
                    let words = h.repeats > LETTERS_BEFORE_WORDS && self.spec.mode == Mode::Text;
                    h.next = Some(now + if words { REPEAT_WORD } else { REPEAT });
                    out.push(if words { Out::BackWord } else { Out::Back });
                }
                Key::Shift if first => self.shift = Shift::Lock,
                Key::Space if first => out.push(Out::Back),
                Key::Char(c) if first && self.pop.is_none() => {
                    let cap = h.cap;
                    let shifted = h.upper;
                    let options = layout::alternates(c, self.laid.caps[cap].hint);
                    let options = options.into_iter().map(|o| if shifted { layout::upper(o, self.turkic) } else { o }).collect();
                    self.pop = Some(Pop { src: SRC[i], cap, options, picked: 0 });
                }
                _ => {}
            }
        }
        out
    }

    // ---- steering a long hold

    fn pick(&mut self, by: i32) {
        if let Some(p) = &mut self.pop {
            p.picked = (p.picked as i32 + by).clamp(0, p.options.len() as i32 - 1) as usize;
        }
    }

    /// The pointer moved to `x` while it holds a key.
    pub fn drag(&mut self, x: f32) -> Vec<Out> {
        let Some((key, cap)) = self.holds[Src::Pointer as usize].as_ref().filter(|h| h.long).map(|h| (h.key, h.cap)) else {
            return Vec::new();
        };
        let unit = if key == Key::Space { 11. } else { self.option_w(cap) };
        let h = self.holds[Src::Pointer as usize].as_mut().unwrap();
        let to = ((x - h.x) / unit).round() as i32;
        let by = to - std::mem::replace(&mut h.steps, to);
        self.steer(key, by)
    }

    fn steer(&mut self, key: Key, by: i32) -> Vec<Out> {
        if key == Key::Space {
            let out = if by > 0 { Out::Right } else { Out::Left };
            return vec![out; by.unsigned_abs() as usize];
        }
        self.pick(by);
        Vec::new()
    }

    pub fn option_w(&self, cap: usize) -> f32 {
        self.laid.caps[cap].at.w.clamp(44., 64.)
    }

    /// Whether a stick is choosing or moving the caret, so it needs asking every frame.
    pub fn steered(&self) -> bool {
        self.pop.is_some() || self.steering()
    }

    /// A stick now stands at `x`, `y`, -1..1.
    pub fn stick(&mut self, hand: usize, x: f32, y: f32, now: Instant) -> Vec<Out> {
        let hand = self.thumb(hand);
        self.tilt[hand] = [x, y];
        self.resting &= self.tilt.iter().any(|t| t[0].hypot(t[1]) > DEAD);
        if x.hypot(y) > DEAD && self.nav != Nav::Sticks && !self.resting {
            self.nav = Nav::Sticks;
        }
        if self.steered() {
            let long = self.holds.iter_mut().flatten().find(|h| h.long && matches!(h.key, Key::Space | Key::Char(_)));
            let Some(h) = long else { return Vec::new() };
            let from = *h.from[hand].get_or_insert(x);
            let by = x - from;
            let wait = if h.key == Key::Space { 170. - (by.abs() * 96.).min(130.) } else { 170. };
            if by.abs() < 0.28 || h.steered.is_some_and(|t| now < t + Duration::from_millis(wait as u64)) {
                return Vec::new();
            }
            h.steered = Some(now);
            let key = h.key;
            return self.steer(key, by.signum() as i32);
        }
        self.aim(hand, now);
        Vec::new()
    }

    fn aim(&mut self, hand: usize, now: Instant) {
        let [x, y] = self.tilt[hand];
        // Latched: the key under a held trigger stays the one being pressed.
        let held = |src: Src| self.holds[src as usize].is_some();
        let latched = if self.spec.mode == Mode::Pin { held(Src::Left) || held(Src::Right) } else { held([Src::Left, Src::Right][hand]) };
        if latched || self.thumbs[hand].still.is_some() {
            return;
        }
        let Some(p) = self.point(hand, x, y) else { return };
        let len = x.hypot(y);
        let was = self.aim[hand];
        self.aim[hand] = self.meant(p, was);
        let t = &mut self.thumbs[hand];
        if self.aim[hand] == was {
            t.far = t.far.max(len);
            return;
        }
        let fresh = |s: &(usize, Instant)| now < s.1 + SLIP;
        let rested = !t.typed && t.since.is_some_and(|s| now >= s + RESTED);
        let slipped = if len >= t.far * 0.8 {
            None
        } else {
            t.slipped.filter(fresh).or(was.filter(|_| rested).map(|i| (i, now)))
        };
        *t = Thumb { since: Some(now), far: len, slipped, ..Default::default() };
    }

    /// The key a thumb at `p` means, `was` being its last.
    fn meant(&self, p: [f32; 2], was: Option<usize>) -> Option<usize> {
        let likely = |k: Key| match k {
            Key::Char(c) if !self.likely.is_empty() => self.likely.iter().filter(|l| layout::base(l.0) == c).map(|l| l.1).fold(0., f32::max),
            _ => 0.,
        };
        let far = |i: usize| {
            let c = &self.laid.caps[i];
            // A wide key is held by as much of itself as a letter is.
            let grip = if was == Some(i) { GRIP * (2.2 * self.spec.key_h / c.at.w).min(1.) } else { 0. };
            c.at.off(p) - grip - LIKELY * likely(c.key)
        };
        (0..self.laid.caps.len()).filter(|&i| self.laid.caps[i].row.is_some()).min_by(|&a, &b| far(a).total_cmp(&far(b)))
    }

    /// Letters that would carry on the word get slightly larger targets, unseen. Never in a secret,
    /// where the aim would tell of what was typed.
    pub fn expect(&mut self, letters: Vec<(char, f32)>) {
        self.likely = if self.secret() { Vec::new() } else { letters };
    }

    /// Its trigger started down: the key aimed at is chosen, whatever the squeeze does to the stick.
    pub fn steady(&mut self, hand: usize, now: Instant) {
        let hand = self.thumb(hand);
        self.thumbs[hand].still = Some(now + STILL);
    }

    /// The trigger was let go, or rests half pulled.
    pub fn ease(&mut self, hand: usize, now: Instant) {
        let hand = self.thumb(hand);
        if self.thumbs[hand].still.take().is_some() && self.nav == Nav::Sticks {
            self.aim(hand, now);
        }
    }

    /// The key a trigger presses now.
    pub fn chosen(&self, hand: usize, now: Instant) -> Option<usize> {
        let hand = self.thumb(hand);
        self.thumbs[hand].slipped.filter(|s| now < s.1 + SLIP).map(|s| s.0).or(self.aim[hand])
    }

    /// Where on the keys a stick points: its rest is the home key, its rim the edges of its half.
    fn point(&self, hand: usize, x: f32, y: f32) -> Option<[f32; 2]> {
        let caps = &self.laid.caps;
        let home = caps[self.home_key(hand)?].at.mid();
        let row = |r: u8| caps.iter().find(|c| c.row == Some(r)).map(|c| c.at.mid()[1]);
        let (top, bottom) = (row(0)?, row(3)?);
        let len = x.hypot(y);
        // The round gate stretched to a square, so a diagonal reaches the corners.
        let k = if len < DEAD { 0. } else { len / x.abs().max(y.abs()) };
        let q = [(x * k * 1.08).clamp(-1., 1.), (y * k * 1.08).clamp(-1., 1.)];
        let w = self.laid.width;
        let [lo, hi] = match (self.spec.mode, hand) {
            (Mode::Pin, _) => [caps.iter().map(|c| c.at.mid()[0]).fold(w, f32::min), caps.iter().map(|c| c.at.mid()[0]).fold(0., f32::max)],
            (_, 0) => [w * 0.05, w * if self.spec.split { 0.36 } else { 0.5 }],
            _ => [w * if self.spec.split { 0.64 } else { 0.54 }, w * 0.95],
        };
        let go = |home: f32, lo: f32, hi: f32, q: f32| home + if q < 0. { (home - lo) * q } else { (hi - home) * q };
        Some([go(home[0], lo, hi, q[0]), go(home[1], top, bottom, q[1])])
    }

    /// The D-pad or the arrow keys: one ring, from the left thumb's key.
    pub fn step(&mut self, dir: Dir) -> Vec<Out> {
        let side = match dir {
            Dir::Left => -1,
            Dir::Right => 1,
            _ => 0,
        };
        if self.steered() {
            let key = if self.pop.is_some() { Key::Char(' ') } else { Key::Space };
            return self.steer(key, side);
        }
        let caps = &self.laid.caps;
        let from = if self.nav == Nav::Sticks { self.aim[0] } else { self.ring.or(self.aim[0]) };
        if self.nav == Nav::Ring || self.nav == Nav::Sticks {
            self.ring = from.map(|i| next(caps, i, dir));
        } else {
            self.ring = from;
        }
        self.nav = Nav::Ring;
        Vec::new()
    }
}

const SRC: [Src; SRCS] =
    [Src::Pointer, Src::Left, Src::Right, Src::Ring, Src::Back, Src::Space, Src::Shift, Src::Symbols, Src::Hide, Src::Word, Src::Enter];

fn nearest(caps: &[Cap], p: [f32; 2]) -> Option<usize> {
    (0..caps.len()).min_by(|&a, &b| caps[a].at.away(p).total_cmp(&caps[b].at.away(p)))
}

/// The key beside `from`; sideways wraps round its row.
fn next(caps: &[Cap], from: usize, dir: Dir) -> usize {
    let a = caps[from].at.mid();
    let flat = matches!(dir, Dir::Left | Dir::Right);
    let sign = if matches!(dir, Dir::Left | Dir::Up) { -1. } else { 1. };
    let score = |i: usize| {
        let b = caps[i].at.mid();
        let (along, off) = if flat { (b[0] - a[0], b[1] - a[1]) } else { (b[1] - a[1], b[0] - a[0]) };
        let along = along * sign;
        if along < 4. || (flat && off.abs() > 8.) { None } else { Some(if flat { along } else { along * 3. + off.abs() }) }
    };
    let best = (0..caps.len()).filter_map(|i| Some((i, score(i)?))).min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((i, _)) = best {
        return i;
    }
    if !flat {
        return from;
    }
    let row = (0..caps.len()).filter(|&i| (caps[i].at.mid()[1] - a[1]).abs() < 8.);
    let x = |i: &usize| caps[*i].at.x * sign;
    row.min_by(|a, b| x(a).total_cmp(&x(b))).unwrap_or(from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keyboard::layout::Letters;

    fn spec(mode: Mode) -> Spec {
        Spec { mode, letters: Letters::Qwerty, symbols: false, split: false, width: 1000., key_h: 60., gap: 9. }
    }

    fn after(t: Instant, ms: u64) -> Instant {
        t + Duration::from_millis(ms)
    }

    fn key(b: &Board, c: char) -> usize {
        b.find(Key::Char(c)).unwrap()
    }

    #[test]
    fn keys_fill_the_deck_without_touching() {
        for mode in [Mode::Text, Mode::Secret, Mode::Pin] {
            for split in [false, true] {
                for letters in [Letters::Qwerty, Letters::Qwertz, Letters::Azerty] {
                    for symbols in [false, true] {
                        for width in [320., 640., 1100.] {
                            let l = layout::lay(&Spec { split, letters, symbols, width, ..spec(mode) }, &[]);
                            for (i, a) in l.caps.iter().enumerate() {
                                let r = a.at;
                                assert!(r.x >= 0. && r.x + r.w <= width + 0.01 && r.y >= 0. && r.y + r.h <= l.height, "{a:?}");
                                assert!(r.w > 8., "{a:?}");
                                for b in &l.caps[i + 1..] {
                                    let apart = r.x + r.w <= b.at.x + 0.01 || b.at.x + b.at.w <= r.x + 0.01;
                                    assert!(apart || r.y + r.h <= b.at.y || b.at.y + b.at.h <= r.y, "{a:?} {b:?}");
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn two_thumbs_reach_every_letter() {
        for letters in [Letters::Qwerty, Letters::Qwertz, Letters::Azerty] {
            for split in [false, true] {
                let mut b = Board::new(Spec { letters, split, ..spec(Mode::Text) });
                let mut seen = std::collections::HashSet::new();
                for hand in 0..2 {
                    for x in -20..=20 {
                        for y in -20..=20 {
                            let (x, y) = (x as f32 / 20., y as f32 / 20.);
                            if x.hypot(y) <= 1. {
                                b.stick(hand, 0., 0., Instant::now());
                                b.stick(hand, x, y, Instant::now());
                                seen.insert(b.aim[hand].unwrap());
                            }
                        }
                    }
                }
                for (i, c) in b.laid.caps.iter().enumerate().filter(|(_, c)| c.row.is_some()) {
                    assert!(seen.contains(&i), "{letters:?} split {split}: {:?}", c.key);
                }
            }
        }
    }

    #[test]
    fn a_slow_thumb_reaches_every_letter_too() {
        for split in [false, true] {
            let mut b = Board::new(Spec { split, ..spec(Mode::Text) });
            let mut seen = std::collections::HashSet::new();
            for (hand, turn) in (0..2).flat_map(|h| (0..72).map(move |t| (h, t as f32 * 5f32.to_radians()))) {
                // A worn stick stops short of its rim.
                for len in 0..=46 {
                    let len = len as f32 / 50.;
                    b.stick(hand, turn.cos() * len, turn.sin() * len, Instant::now());
                    seen.insert(b.aim[hand].unwrap());
                }
                b.stick(hand, 0., 0., Instant::now());
            }
            for (i, c) in b.laid.caps.iter().enumerate().filter(|(_, c)| c.row.is_some()) {
                assert!(seen.contains(&i), "split {split}: {:?}", c.key);
            }
        }
    }

    #[test]
    fn a_squeeze_does_not_move_the_aim() {
        let mut b = Board::new(spec(Mode::Text));
        let t = Instant::now();
        b.stick(0, -1., 0., t);
        b.steady(0, after(t, 200));
        b.stick(0, -0.3, 0.4, after(t, 220));
        assert_eq!(b.chosen(0, after(t, 230)), Some(key(&b, 'a')));
        // Rested on and never pressed, it lets the stick go on.
        assert_eq!(b.due(), Some(after(t, 350)));
        b.tick(after(t, 350));
        assert_ne!(b.aim[0], Some(key(&b, 'a')));
        assert!(b.due().is_none());
    }

    #[test]
    fn letting_go_just_before_the_press_still_types_the_key() {
        let mut b = Board::new(spec(Mode::Text));
        let t = Instant::now();
        b.stick(0, -1., 0., t);
        b.stick(0, -0.5, 0., after(t, 200));
        b.stick(0, 0., 0., after(t, 215));
        assert_eq!(b.chosen(0, after(t, 260)), Some(key(&b, 'a')));
        assert_eq!(b.chosen(0, after(t, 400)), Some(key(&b, 'd')));
        // One already typed was let go on purpose, and one flicked to from rest is meant.
        b.stick(0, -1., 0., after(t, 500));
        b.press(Src::Left, b.aim[0].unwrap(), 0., after(t, 600));
        b.release(Src::Left, after(t, 650));
        b.stick(0, 0., 0., after(t, 660));
        assert_eq!(b.chosen(0, after(t, 670)), Some(key(&b, 'd')));
        b.stick(0, -1., 0., after(t, 900));
        assert_eq!(b.chosen(0, after(t, 901)), Some(key(&b, 'a')));
    }

    #[test]
    fn a_likely_letter_is_easier_but_none_is_out_of_reach() {
        let mut b = Board::new(spec(Mode::Text));
        let p = b.point(0, -0.205, 0.).unwrap();
        let (s, d) = (key(&b, 's'), key(&b, 'd'));
        assert_eq!(b.meant(p, None), Some(s));
        b.expect(vec![('ð', 1.)]);
        assert_eq!(b.meant(p, None), Some(d), "ð is typed from d");
        for was in 0..b.laid.caps.len() {
            b.expect(('a'..='z').map(|c| (c, if Some(was) == b.find(Key::Char(c)) { 1. } else { 0. })).collect());
            for (i, c) in b.laid.caps.iter().enumerate().filter(|(_, c)| c.row.is_some()) {
                assert_eq!(b.meant(c.at.mid(), Some(was)), Some(i), "{:?} beside {:?}", c.key, b.laid.caps[was].key);
            }
        }
        let mut b = Board::new(spec(Mode::Secret));
        b.expect(vec![('d', 1.)]);
        assert!(b.likely.is_empty());
    }

    #[test]
    fn a_trembling_thumb_stays_on_its_key() {
        let mut b = Board::new(spec(Mode::Text));
        let t = Instant::now();
        b.stick(0, -0.45, 0., t);
        let on = b.aim[0];
        for i in 0..40 {
            let by = if i % 2 == 0 { 0.05 } else { -0.05 };
            b.stick(0, -0.45 + by, by, after(t, i * 8));
            assert_eq!(b.aim[0], on);
        }
    }

    #[test]
    fn a_stick_springs_home() {
        let mut b = Board::new(spec(Mode::Text));
        b.stick(0, -1., -1., Instant::now());
        assert_eq!(b.aim[0], Some(key(&b, 'q')));
        b.stick(0, 0., 0., Instant::now());
        b.stick(1, 0., 0., Instant::now());
        assert_eq!(b.aim, [Some(key(&b, 'd')), Some(key(&b, 'k'))]);
    }

    #[test]
    fn a_held_trigger_keeps_its_key() {
        let mut b = Board::new(spec(Mode::Text));
        let t = Instant::now();
        assert_eq!(b.press(Src::Left, b.aim[0].unwrap(), 0., t), [Out::Type('d')]);
        b.stick(0, -1., 0., t);
        assert_eq!(b.aim[0], Some(key(&b, 'd')));
        b.release(Src::Left, after(t, 90));
        b.stick(0, -1., 0., t);
        assert_eq!(b.aim[0], Some(key(&b, 'a')));
    }

    #[test]
    fn holding_offers_the_digit_then_accents() {
        let mut b = Board::new(spec(Mode::Text));
        let t = Instant::now();
        b.shift = Shift::Once;
        assert_eq!(b.press(Src::Left, key(&b, 'e'), 0., t), [Out::Type('E')]);
        assert_eq!(b.shift, Shift::Off);
        assert!(b.tick(after(t, 300)).is_empty() && b.pop.is_none());
        b.tick(after(t, 400));
        assert_eq!(b.pop.as_ref().unwrap().options[..3], ['3', 'É', 'È']);
        b.stick(0, 0.1, 0., after(t, 410));
        b.stick(0, 0.8, 0., after(t, 420));
        assert_eq!(b.release(Src::Left, after(t, 430)).1, [Out::Back, Out::Type('É')]);
        assert_ne!(b.aim[0], Some(key(&b, 'd')), "aims again where the stick stands");
        assert!(b.pop.is_none());
    }

    #[test]
    fn typing_on_with_the_other_thumb_keeps_a_slow_letter() {
        let mut b = Board::new(spec(Mode::Text));
        let t = Instant::now();
        b.press(Src::Left, key(&b, 'e'), 0., t);
        b.tick(after(t, 400));
        assert_eq!(b.press(Src::Right, key(&b, 'o'), 0., after(t, 410)), [Out::Type('o')]);
        assert!(b.release(Src::Left, after(t, 420)).1.is_empty());
    }

    #[test]
    fn delete_speeds_up_to_words_but_never_in_a_secret() {
        for (mode, words) in [(Mode::Text, true), (Mode::Secret, false)] {
            let mut b = Board::new(spec(mode));
            let mut t = Instant::now();
            b.press(Src::Back, b.find(Key::Back).unwrap(), 0., t);
            let mut out = Vec::new();
            for _ in 0..20 {
                t = b.due().unwrap().max(t);
                out.extend(b.tick(t));
            }
            assert_eq!(out.contains(&Out::BackWord), words);
            b.release(Src::Back, t);
            assert!(b.due().is_none());
        }
    }

    #[test]
    fn space_held_moves_the_caret() {
        let mut b = Board::new(spec(Mode::Text));
        let t = Instant::now();
        assert_eq!(b.press(Src::Pointer, b.find(Key::Space).unwrap(), 500., t), [Out::Type(' ')]);
        assert_eq!(b.tick(after(t, 400)), [Out::Back]);
        assert_eq!(b.drag(522.), [Out::Right, Out::Right]);
        assert_eq!(b.drag(500.), [Out::Left, Out::Left]);
        assert!(b.release(Src::Pointer, after(t, 500)).1.is_empty());
    }

    #[test]
    fn secrets_offer_nothing_more() {
        let mut b = Board::new(spec(Mode::Secret));
        let t = Instant::now();
        b.press(Src::Pointer, key(&b, 'e'), 0., t);
        b.tick(after(t, 1000));
        assert!(b.pop.is_none());
        assert!(!b.laid.caps.iter().any(|c| matches!(c.key, Key::Word(_)) || c.hint.is_some()));
    }

    #[test]
    fn shuffling_moves_every_key_once() {
        for mode in [Mode::Secret, Mode::Pin] {
            let mut b = Board::new(spec(mode));
            let chars = |b: &Board| {
                let mut all: Vec<char> = b.laid.caps.iter().filter_map(|c| if let Key::Char(c) = c.key { Some(c) } else { None }).collect();
                all.sort();
                all
            };
            let (was, rects) = (chars(&b), b.laid.caps.iter().map(|c| c.at).collect::<Vec<_>>());
            b.shuffle(true, |_| 0);
            assert_eq!(chars(&b), was);
            assert_eq!(b.laid.caps.iter().map(|c| c.at).collect::<Vec<_>>(), rects);
            assert!(b.laid.caps[b.home_key(0).unwrap()].key != Board::new(spec(mode)).laid.caps[b.home_key(0).unwrap()].key);
            b.shuffle(false, |_| 0);
            assert_eq!(b.laid.caps, Board::new(spec(mode)).laid.caps);
        }
    }

    #[test]
    fn a_pin_pad_starts_on_its_middle_whatever_was_open_before() {
        let mut b = Board::new(spec(Mode::Text));
        b.set(spec(Mode::Pin));
        assert_eq!(b.aim[0], Some(key(&b, '5')));
        b.set(spec(Mode::Secret));
        assert_eq!(b.aim, [Some(key(&b, 'd')), Some(key(&b, 'k'))]);
    }

    #[test]
    fn symbols_and_back_keep_the_thumbs_where_they_were() {
        let mut b = Board::new(spec(Mode::Text));
        let t = Instant::now();
        let aim = b.aim;
        for _ in 0..2 {
            b.press(Src::Symbols, b.find(Key::Symbols).unwrap(), 0., t);
            b.release(Src::Symbols, t);
        }
        assert_eq!(b.aim, aim);
        assert!(!b.spec.symbols);
    }

    #[test]
    fn the_ring_walks_and_wraps() {
        let mut b = Board::new(spec(Mode::Text));
        b.step(Dir::Right);
        assert_eq!(b.ring, Some(key(&b, 'd')), "the first press shows it");
        b.step(Dir::Up);
        assert_eq!(b.ring, Some(key(&b, 'e')));
        for _ in 0..3 {
            b.step(Dir::Left);
        }
        assert_eq!(b.ring, Some(key(&b, 'p')));
    }

    #[test]
    fn capitals_people_type() {
        assert_eq!([layout::upper('i', true), layout::upper('i', false), layout::upper('ß', false)], ['İ', 'I', 'ß']);
    }
}

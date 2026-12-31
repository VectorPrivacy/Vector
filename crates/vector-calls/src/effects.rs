//! The building blocks a voice can be run through, in whatever order whoever owns the space
//! puts them. Only numbers come from outside: the processing is ours, every number is
//! clamped, a voice's chain has a fixed cost ceiling, and nothing in it can make the voice
//! louder than it was spoken.

use crate::{ENGINE_RATE, FRAME};

/// Blocks in one voice's chain.
pub const MAX_BLOCKS: usize = 8;
/// Of the costlier ones, how many a chain may hold: further ones are left out.
pub const MAX_PITCH: usize = 1;
pub const MAX_REVERB: usize = 1;
pub const MAX_DELAY: usize = 2;
pub const MAX_MODULATION: usize = 2;
/// The most [`Effects::gain`] may raise a voice, about 3.5 dB over how it was spoken.
pub const MAX_GAIN: f32 = 1.5;

/// The shapes a [`Block::Filter`] takes, as in Web Audio's `BiquadFilterNode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKind {
    LowPass,
    HighPass,
    BandPass,
    Notch,
    Peak,
    LowShelf,
    HighShelf,
}

/// A reverb's room, for one voice or for everyone round a listener.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reverb {
    /// How far apart the walls are, 0.5 to 2.
    pub size: f32,
    /// Seconds to die away, 0.1 to 8.
    pub decay_s: f32,
    /// How fast the highs die: 0 bare stone, 1 heavy cloth.
    pub damping: f32,
    /// 0 to 1.
    pub mix: f32,
}

impl Default for Reverb {
    fn default() -> Self {
        Self { size: 1.0, decay_s: 1.5, damping: 0.4, mix: 0.5 }
    }
}

/// One stage of a voice's chain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Block {
    /// Level going into whatever follows, -40 to 24 dB.
    Gain { db: f32 },
    /// `hz` 20 to 20,000, `q` 0.1 to 18; `gain_db` -40 to 12, for the peak and shelves.
    Filter { kind: FilterKind, hz: f32, q: f32, gain_db: f32 },
    /// Soft clipping, `amount` 0 to 1.
    Distortion { amount: f32 },
    /// Static riding on the voice, so a silent voice stays silent. Both 0 to 1.
    Noise { hiss: f32, crackle: f32 },
    /// `ratio` 0.5 to 2, 1 as spoken.
    Pitch { ratio: f32 },
    /// A moving delay: vibrato at full `mix`, chorus or flanging part way. `rate_hz` 0.05 to
    /// 12, `depth_ms` 0 to 8.
    Modulation { rate_hz: f32, depth_ms: f32, mix: f32 },
    /// Echoes. `time_ms` 1 to 1,000, `feedback` 0 to 0.9, `mix` 0 to 1 over the voice.
    Delay { time_ms: f32, feedback: f32, mix: f32 },
    Reverb(Reverb),
}

/// `x` within range, or `plain` if it isn't a number.
fn keep(x: f32, low: f32, high: f32, plain: f32) -> f32 {
    if x.is_finite() {
        x.clamp(low, high)
    } else {
        plain
    }
}

impl Reverb {
    pub fn clamped(self) -> Self {
        Self {
            size: keep(self.size, 0.5, 2.0, 1.0),
            decay_s: keep(self.decay_s, 0.1, 8.0, 1.5),
            damping: keep(self.damping, 0.0, 1.0, 0.4),
            mix: keep(self.mix, 0.0, 1.0, 0.0),
        }
    }
}

impl Block {
    /// Every number within range.
    pub fn clamped(self) -> Self {
        match self {
            Block::Gain { db } => Block::Gain { db: keep(db, -40.0, 24.0, 0.0) },
            Block::Filter { kind, hz, q, gain_db } => {
                Block::Filter { kind, hz: keep(hz, 20.0, 20_000.0, 1_000.0), q: keep(q, 0.1, 18.0, 0.707), gain_db: keep(gain_db, -40.0, 12.0, 0.0) }
            }
            Block::Distortion { amount } => Block::Distortion { amount: keep(amount, 0.0, 1.0, 0.0) },
            Block::Noise { hiss, crackle } => Block::Noise { hiss: keep(hiss, 0.0, 1.0, 0.0), crackle: keep(crackle, 0.0, 1.0, 0.0) },
            Block::Pitch { ratio } => Block::Pitch { ratio: keep(ratio, 0.5, 2.0, 1.0) },
            Block::Modulation { rate_hz, depth_ms, mix } => {
                Block::Modulation { rate_hz: keep(rate_hz, 0.05, 12.0, 1.5), depth_ms: keep(depth_ms, 0.0, 8.0, 0.0), mix: keep(mix, 0.0, 1.0, 0.0) }
            }
            Block::Delay { time_ms, feedback, mix } => {
                Block::Delay { time_ms: keep(time_ms, 1.0, 1_000.0, 200.0), feedback: keep(feedback, 0.0, 0.9, 0.0), mix: keep(mix, 0.0, 1.0, 0.0) }
            }
            Block::Reverb(r) => Block::Reverb(r.clamped()),
        }
    }

    /// Whether `next` carries on this block's sound rather than replacing it. A reverb's
    /// walls can't move without a jump, so a new size is a new block.
    fn carries_on(&self, next: &Block) -> bool {
        match (self, next) {
            (Block::Reverb(a), Block::Reverb(b)) => (a.size - b.size).abs() < 0.01,
            _ => std::mem::discriminant(self) == std::mem::discriminant(next),
        }
    }

    /// This block `k` of the way to `next`, which it carries on into.
    fn toward(self, next: Block, k: f32) -> Block {
        let go = |a: f32, b: f32| if (b - a).abs() <= 1e-3 { b } else { a + (b - a) * k };
        match (self, next) {
            (Block::Gain { db }, Block::Gain { db: d }) => Block::Gain { db: go(db, d) },
            (Block::Distortion { amount }, Block::Distortion { amount: a }) => Block::Distortion { amount: go(amount, a) },
            (Block::Noise { hiss, crackle }, Block::Noise { hiss: h, crackle: c }) => Block::Noise { hiss: go(hiss, h), crackle: go(crackle, c) },
            (Block::Pitch { ratio }, Block::Pitch { ratio: r }) => Block::Pitch { ratio: go(ratio, r) },
            (Block::Modulation { rate_hz, depth_ms, mix }, Block::Modulation { rate_hz: r, depth_ms: d, mix: m }) => {
                Block::Modulation { rate_hz: go(rate_hz, r), depth_ms: go(depth_ms, d), mix: go(mix, m) }
            }
            (Block::Delay { time_ms, feedback, mix }, Block::Delay { time_ms: t, feedback: f, mix: m }) => {
                Block::Delay { time_ms: go(time_ms, t), feedback: go(feedback, f), mix: go(mix, m) }
            }
            (Block::Reverb(a), Block::Reverb(b)) => {
                Block::Reverb(Reverb { size: a.size, decay_s: go(a.decay_s, b.decay_s), damping: go(a.damping, b.damping), mix: go(a.mix, b.mix) })
            }
            (Block::Filter { hz, q, gain_db, .. }, Block::Filter { kind, hz: h, q: width, gain_db: g }) => {
                Block::Filter { kind, hz: go(hz, h), q: go(q, width), gain_db: go(gain_db, g) }
            }
            (_, next) => next,
        }
    }
}

/// What is done to one voice for whoever hears it, on top of where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effects {
    /// Louder or quieter, 1.0 as spoken, never past [`MAX_GAIN`].
    pub gain: f32,
    /// Run in order, first to last.
    pub chain: [Option<Block>; MAX_BLOCKS],
    /// How much of the voice rings round the listener's room, 0 to 1.
    pub room: f32,
    /// How long a change to anything about this voice takes to settle, 0 to 5,000 ms.
    pub glide_ms: f32,
}

impl Effects {
    pub const NONE: Effects = Effects { gain: 1.0, chain: [None; MAX_BLOCKS], room: 0.0, glide_ms: 60.0 };

    /// These blocks in this order, and nothing else changed. Past [`MAX_BLOCKS`] are left out.
    pub fn chain(blocks: &[Block]) -> Self {
        let mut fx = Self::NONE;
        for (slot, block) in fx.chain.iter_mut().zip(blocks) {
            *slot = Some(*block);
        }
        fx
    }

    /// Everything within range, and no more of the costly blocks than a voice may have.
    pub fn clamped(self) -> Self {
        let mut left = [MAX_PITCH, MAX_REVERB, MAX_DELAY, MAX_MODULATION];
        let chain = self.chain.map(|slot| {
            let block = slot?.clamped();
            let counted = match block {
                Block::Pitch { .. } => Some(0),
                Block::Reverb(_) => Some(1),
                Block::Delay { .. } => Some(2),
                Block::Modulation { .. } => Some(3),
                _ => None,
            };
            if let Some(i) = counted {
                left[i] = left[i].checked_sub(1)?;
            }
            Some(block)
        });
        Self { gain: keep(self.gain, 0.0, MAX_GAIN, 1.0), chain, room: keep(self.room, 0.0, 1.0, 0.0), glide_ms: keep(self.glide_ms, 0.0, 5_000.0, 60.0) }
    }

    /// Whether it leaves a voice as it was, whatever its glide.
    pub(crate) fn is_none(&self) -> bool {
        self.gain == 1.0 && self.room == 0.0 && self.chain.iter().all(Option::is_none)
    }
}

impl Default for Effects {
    fn default() -> Self {
        Self::NONE
    }
}

/// A one-pole low-pass coefficient for `hz`.
pub(crate) fn pole(hz: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * hz / ENGINE_RATE as f32).exp()
}

/// Back into 0..1 from at most one turn outside it.
fn wrapped(x: f32) -> f32 {
    if x >= 1.0 {
        x - 1.0
    } else if x < 0.0 {
        // A hair under 0 would round to 1.0 itself, which a tap must never see as a full grain.
        (x + 1.0).min(1.0 - f32::EPSILON)
    } else {
        x
    }
}

/// The read `delay` samples behind `at` in a ring whose length is a power of two.
fn tap(ring: &[f32], at: usize, delay: f32) -> f32 {
    let whole = delay as usize;
    let frac = delay - whole as f32;
    let mask = ring.len() - 1;
    let a = ring[at.wrapping_sub(whole) & mask];
    let b = ring[at.wrapping_sub(whole + 1) & mask];
    a + (b - a) * frac
}

/// Each sample of a frame with its place along it, up to 1, for sliding a number.
fn along(frame: &mut [f32]) -> impl Iterator<Item = (f32, &mut f32)> {
    let step = 1.0 / frame.len() as f32;
    frame.iter_mut().enumerate().map(move |(i, s)| ((i + 1) as f32 * step, s))
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// `b0 b1 b2 a1 a2`, already divided through by `a0`.
type Coefficients = [f32; 5];

/// Robert Bristow-Johnson's Audio EQ Cookbook.
fn coefficients(kind: FilterKind, hz: f32, q: f32, gain_db: f32) -> Coefficients {
    let w = std::f32::consts::TAU * hz / ENGINE_RATE as f32;
    let (sin, cos) = w.sin_cos();
    let alpha = sin / (2.0 * q);
    let a = 10f32.powf(gain_db / 40.0);
    let shelf = 2.0 * a.sqrt() * alpha;
    let (b0, b1, b2, a0, a1, a2) = match kind {
        FilterKind::LowPass => ((1.0 - cos) / 2.0, 1.0 - cos, (1.0 - cos) / 2.0, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
        FilterKind::HighPass => ((1.0 + cos) / 2.0, -(1.0 + cos), (1.0 + cos) / 2.0, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
        FilterKind::BandPass => (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
        FilterKind::Notch => (1.0, -2.0 * cos, 1.0, 1.0 + alpha, -2.0 * cos, 1.0 - alpha),
        FilterKind::Peak => (1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a, 1.0 + alpha / a, -2.0 * cos, 1.0 - alpha / a),
        FilterKind::LowShelf => (
            a * ((a + 1.0) - (a - 1.0) * cos + shelf),
            2.0 * a * ((a - 1.0) - (a + 1.0) * cos),
            a * ((a + 1.0) - (a - 1.0) * cos - shelf),
            (a + 1.0) + (a - 1.0) * cos + shelf,
            -2.0 * ((a - 1.0) + (a + 1.0) * cos),
            (a + 1.0) + (a - 1.0) * cos - shelf,
        ),
        FilterKind::HighShelf => (
            a * ((a + 1.0) + (a - 1.0) * cos + shelf),
            -2.0 * a * ((a - 1.0) + (a + 1.0) * cos),
            a * ((a + 1.0) + (a - 1.0) * cos - shelf),
            (a + 1.0) - (a - 1.0) * cos + shelf,
            2.0 * ((a - 1.0) - (a + 1.0) * cos),
            (a + 1.0) - (a - 1.0) * cos - shelf,
        ),
    };
    [b0 / a0, b1 / a0, b2 / a0, a1 / a0, a2 / a0]
}

const PITCH_RING: usize = 2048;
/// The grain the pitch shifter reads twice over, half a grain apart: 30 ms.
const GRAIN: f32 = ENGINE_RATE as f32 * 0.030;
const MOD_RING: usize = 1024;
/// Comb and all-pass lengths at size 1, in samples, mutually prime enough not to ring at
/// one note.
const COMBS: [usize; 4] = [1549, 1621, 1693, 1759];
const PASSES: [[usize; 2]; 2] = [[556, 441], [579, 464]];
const TANK_IN: f32 = 0.5;
const TANK_OUT: f32 = 0.24;

struct Line {
    buf: Box<[f32]>,
    at: usize,
    /// A comb's damping: highs die first, as they do in a real room.
    held: f32,
}

impl Line {
    fn new(len: usize) -> Self {
        Self { buf: vec![0.0; len].into_boxed_slice(), at: 0, held: 0.0 }
    }

    fn step(&mut self, keep: impl FnOnce(f32, &mut f32) -> f32) -> f32 {
        let out = self.buf[self.at];
        self.buf[self.at] = keep(out, &mut self.held);
        self.at += 1;
        if self.at == self.buf.len() {
            self.at = 0;
        }
        out
    }
}

/// Parallel combs into all-passes, a set of all-passes for each ear.
struct Tank {
    size: f32,
    combs: [Line; 4],
    passes: [[Line; 2]; 2],
}

impl Tank {
    fn new(size: f32) -> Self {
        let sized = |n: usize| Line::new((n as f32 * size) as usize);
        Self { size, combs: COMBS.map(sized), passes: PASSES.map(|p| p.map(sized)) }
    }

    /// What each comb keeps of itself each time round, for 60 dB gone in `decay_s`.
    fn feedback(&self, decay_s: f32) -> [f32; 4] {
        std::array::from_fn(|i| 10f32.powf(-3.0 * self.combs[i].buf.len() as f32 / (decay_s * ENGINE_RATE as f32)))
    }

    fn body(&mut self, input: f32, feedback: &[f32; 4], damping: f32) -> f32 {
        let damp = 0.05 + 0.7 * damping;
        let input = input * TANK_IN;
        let mut body = 0.0;
        for (comb, g) in self.combs.iter_mut().zip(feedback) {
            body += comb.step(|back, held| {
                *held = back * (1.0 - damp) + *held * damp;
                input + *held * g
            });
        }
        body
    }

    fn ear(&mut self, ear: usize, body: f32) -> f32 {
        let mut x = body;
        for p in self.passes[ear].iter_mut() {
            let back = p.step(|back, _| x + back * 0.5);
            x = back - x;
        }
        x * TANK_OUT
    }
}

/// The room round a listener: one reverb that all the voices share, so it costs the same for
/// one speaker as for forty.
#[derive(Default)]
pub struct Room {
    tank: Option<Box<Tank>>,
    /// A room of another size, ringing out after we left it.
    last: Option<Box<Tank>>,
    /// The mix the last frame ended on.
    level: f32,
    /// A long room rings louder than what feeds it on some notes.
    cap: Cap,
}

impl Room {
    /// Whether it still sounds, so playout goes on after the last voice stops.
    pub fn ringing(&self) -> bool {
        self.tank.is_some() || self.last.is_some()
    }

    /// Adds the room's answer to `send` into an interleaved stereo mix.
    pub fn mix(&mut self, send: &[f32; FRAME], room: Reverb, mix: &mut [i32; FRAME * 2]) {
        let room = room.clamped();
        let fed = room.mix > 0.0 && send.iter().any(|s| s.abs() >= 1.0);
        if fed {
            if !self.ringing() {
                (self.level, self.cap) = (room.mix, Cap::default());
            }
            if self.tank.as_ref().is_some_and(|t| (t.size - room.size).abs() >= 0.01) {
                self.last = self.tank.take();
            }
            self.tank.get_or_insert_with(|| Box::new(Tank::new(room.size)));
        }
        if !self.ringing() {
            return;
        }
        let (from, mut wet) = (self.level, [0.0f32; FRAME * 2]);
        self.level = room.mix;
        for (slot, input) in [(&mut self.tank, fed), (&mut self.last, false)] {
            let Some(tank) = slot else { continue };
            let feedback = tank.feedback(room.decay_s);
            let mut loudest = 0.0f32;
            for (i, (s, out)) in send.iter().zip(wet.chunks_exact_mut(2)).enumerate() {
                let level = lerp(from, room.mix, (i + 1) as f32 / FRAME as f32);
                let body = tank.body(if input { *s } else { 0.0 }, &feedback, room.damping);
                for (ear, out) in out.iter_mut().enumerate() {
                    let answer = tank.ear(ear, body) * level;
                    loudest = loudest.max(answer.abs());
                    *out += answer;
                }
            }
            // The first answer comes a comb's length late, so only an unfed room can have died.
            if !input && loudest < 1.0 {
                *slot = None;
            }
        }
        self.cap.apply(&mut wet, levels(send));
        for (out, w) in mix.iter_mut().zip(wet) {
            *out += w as i32;
        }
    }
}

/// One block and the sound it is holding.
enum Running {
    Gain { gain: f32 },
    Filter { now: Coefficients, z: [f32; 2] },
    Distortion { amount: f32 },
    Noise { hiss: f32, crackle: f32, loud: f32, seed: u32 },
    Pitch { ratio: f32, ring: Box<[f32; PITCH_RING]>, at: usize, phase: f32 },
    Modulation { rate: f32, depth: f32, mix: f32, ring: Box<[f32; MOD_RING]>, at: usize, phase: f32 },
    Delay { time: f32, feedback: f32, mix: f32, ring: Vec<f32>, at: usize },
    Reverb { room: Reverb, tank: Box<Tank> },
}

/// Delay in samples for `time_ms`.
fn samples(time_ms: f32) -> f32 {
    time_ms * ENGINE_RATE as f32 / 1000.0
}

impl Running {
    fn new(block: Block) -> Self {
        match block {
            Block::Gain { db } => Running::Gain { gain: 10f32.powf(db / 20.0) },
            Block::Filter { kind, hz, q, gain_db } => Running::Filter { now: coefficients(kind, hz, q, gain_db), z: [0.0; 2] },
            Block::Distortion { amount } => Running::Distortion { amount },
            Block::Noise { hiss, crackle } => Running::Noise { hiss, crackle, loud: 0.0, seed: 1 },
            Block::Pitch { ratio } => Running::Pitch { ratio, ring: Box::new([0.0; PITCH_RING]), at: 0, phase: 0.0 },
            Block::Modulation { rate_hz, depth_ms, mix } => {
                Running::Modulation { rate: rate_hz, depth: samples(depth_ms), mix, ring: Box::new([0.0; MOD_RING]), at: 0, phase: 0.0 }
            }
            Block::Delay { time_ms, feedback, mix } => Running::Delay { time: samples(time_ms), feedback, mix, ring: Vec::new(), at: 0 },
            Block::Reverb(room) => Running::Reverb { room, tank: Box::new(Tank::new(room.size)) },
        }
    }

    /// Colours a frame in place, sliding from where it was to `to`, a block it carries on into.
    fn run(&mut self, frame: &mut [f32], to: Block) {
        match (self, to) {
            (Running::Gain { gain }, Block::Gain { db }) => {
                let next = 10f32.powf(db / 20.0);
                for (t, s) in along(frame) {
                    *s *= lerp(*gain, next, t);
                }
                *gain = next;
            }
            // Every step between two stable filters' coefficients is itself stable.
            (Running::Filter { now, z }, Block::Filter { kind, hz, q, gain_db }) => {
                let next = coefficients(kind, hz, q, gain_db);
                let from = *now;
                let [mut z1, mut z2] = *z;
                if from == next {
                    let [b0, b1, b2, a1, a2] = next;
                    for s in frame.iter_mut() {
                        let y = b0 * *s + z1;
                        z1 = b1 * *s - a1 * y + z2;
                        z2 = b2 * *s - a2 * y;
                        *s = y;
                    }
                } else {
                    for (t, s) in along(frame) {
                        let [b0, b1, b2, a1, a2] = std::array::from_fn(|i| lerp(from[i], next[i], t));
                        let y = b0 * *s + z1;
                        z1 = b1 * *s - a1 * y + z2;
                        z2 = b2 * *s - a2 * y;
                        *s = y;
                    }
                }
                *now = next;
                *z = [z1, z2];
            }
            (Running::Distortion { amount }, Block::Distortion { amount: next }) => {
                const CEILING: f32 = 12_000.0;
                for (t, s) in along(frame) {
                    let a = lerp(*amount, next, t);
                    let driven = *s * (1.0 + 15.0 * a);
                    let wet = driven / (1.0 + driven.abs() / CEILING);
                    *s = lerp(*s, wet, (a * 8.0).min(1.0));
                }
                *amount = next;
            }
            (Running::Noise { hiss, crackle, loud, seed }, Block::Noise { hiss: h, crackle: c }) => {
                for (t, s) in along(frame) {
                    *loud = (*loud * 0.999).max(s.abs());
                    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let white = (*seed >> 16) as f32 / 32768.0 - 1.0;
                    // Up to about a hundred pops a second, each a single loud sample or two.
                    let pop = ((*seed >> 8) % ENGINE_RATE) as f32 <= lerp(*crackle, c, t) * 100.0 && lerp(*crackle, c, t) > 0.0;
                    let burst = if pop { 0.4 * white.signum() } else { 0.0 };
                    *s += (white * 0.2 * lerp(*hiss, h, t) + burst) * *loud;
                }
                (*hiss, *crackle) = (h, c);
            }
            (Running::Pitch { ratio, ring, at, phase }, Block::Pitch { ratio: next }) => {
                for (t, s) in along(frame) {
                    let r = lerp(*ratio, next, t);
                    *at = at.wrapping_add(1);
                    ring[*at & (PITCH_RING - 1)] = *s;
                    // A delay that shrinks reads faster, so higher. Each tap jumps back only
                    // while its weight is nothing.
                    *phase = wrapped(*phase + (1.0 - r) / GRAIN);
                    let other = wrapped(*phase + 0.5);
                    let weight = 1.0 - (2.0 * *phase - 1.0).abs();
                    let wet = tap(&ring[..], *at, *phase * GRAIN) * weight + tap(&ring[..], *at, other * GRAIN) * (1.0 - weight);
                    // At exactly 1 the grains would sit still and comb, so the voice passes.
                    *s = lerp(*s, wet, ((r - 1.0).abs() * 50.0).min(1.0));
                }
                *ratio = next;
            }
            (Running::Modulation { rate, depth, mix, ring, at, phase }, Block::Modulation { rate_hz, depth_ms, mix: m }) => {
                let deep = samples(depth_ms);
                for (t, s) in along(frame) {
                    *at = at.wrapping_add(1);
                    ring[*at & (MOD_RING - 1)] = *s;
                    *phase = wrapped(*phase + lerp(*rate, rate_hz, t) / ENGINE_RATE as f32);
                    // Two parabolas, near enough a sine for this and far cheaper.
                    let x = 2.0 * *phase - 1.0;
                    let wave = 4.0 * x * (1.0 - x.abs());
                    let wet = tap(&ring[..], *at, lerp(*depth, deep, t) * 0.5 * (1.0 + wave));
                    *s = lerp(*s, wet, lerp(*mix, m, t));
                }
                (*rate, *depth, *mix) = (rate_hz, deep, m);
            }
            (Running::Delay { time, feedback, mix, ring, at }, Block::Delay { time_ms, feedback: f, mix: m }) => {
                let next = samples(time_ms);
                let need = (time.max(next) as usize + 2).next_power_of_two();
                if ring.len() < need {
                    // Longer echoes than the line holds: keep what it has, oldest first.
                    let mut grown = vec![0.0; need];
                    let held = ring.len();
                    for back in 0..held {
                        grown[(*at).wrapping_sub(back) & (need - 1)] = ring[(*at).wrapping_sub(back) & (held - 1)];
                    }
                    *ring = grown;
                }
                let mask = ring.len() - 1;
                for (t, s) in along(frame) {
                    let echo = tap(ring, (*at).wrapping_add(1), lerp(*time, next, t).max(1.0));
                    *at = at.wrapping_add(1);
                    ring[*at & mask] = *s + echo * lerp(*feedback, f, t);
                    *s += echo * lerp(*mix, m, t);
                }
                (*time, *feedback, *mix) = (next, f, m);
            }
            (Running::Reverb { room, tank }, Block::Reverb(next)) => {
                let feedback = tank.feedback(next.decay_s);
                for (t, s) in along(frame) {
                    let body = tank.body(*s, &feedback, next.damping);
                    let wet = tank.ear(0, body);
                    *s = lerp(*s, wet, lerp(room.mix, next.mix, t));
                }
                *room = next;
            }
            _ => {}
        }
    }
}

struct Slot {
    /// The block as it sounds now, part way to what was last asked.
    now: Block,
    running: Running,
}

impl Slot {
    fn new(block: Block) -> Self {
        Self { now: block, running: Running::new(block) }
    }

    fn run(&mut self, frame: &mut [f32]) {
        self.running.run(frame, self.now);
    }
}

/// The loudness each voice may reach after its blocks: what it came in at, held a while so
/// that echoes and tails keep their room to die away in.
struct Cap {
    rms: f32,
    peak: f32,
    gain: f32,
}

impl Default for Cap {
    fn default() -> Self {
        Self { rms: 0.0, peak: 0.0, gain: 1.0 }
    }
}

/// Per frame: the held level falls about 2 dB a second.
const HELD_RELEASE: f32 = 0.995;
/// How much a turned-down voice comes back each frame.
const CAP_RECOVER: f32 = 0.05;
/// Samples over which the cap turns a voice down: fast, without a click.
const CAP_ATTACK: usize = 96;

pub(crate) fn levels(frame: &[f32]) -> (f32, f32) {
    let (mut sum, mut peak) = (0.0f32, 0.0f32);
    for s in frame {
        sum += s * s;
        peak = peak.max(s.abs());
    }
    ((sum / frame.len() as f32).sqrt(), peak)
}

impl Cap {
    fn apply(&mut self, frame: &mut [f32], spoken: (f32, f32)) {
        self.rms = spoken.0.max(self.rms * HELD_RELEASE);
        self.peak = spoken.1.max(self.peak * HELD_RELEASE);
        let (rms, peak) = levels(frame);
        let under = |held: f32, now: f32| if now > held { held / now } else { 1.0 };
        let want = under(self.rms, rms).min(under(self.peak, peak));
        let from = self.gain;
        let (to, over) = if want < from { (want, CAP_ATTACK) } else { (want.min(from + CAP_RECOVER), frame.len()) };
        self.gain = to;
        if from == 1.0 && to == 1.0 {
            return;
        }
        // The clamp holds the peak through the attack.
        for (i, s) in frame.iter_mut().enumerate() {
            *s = (*s * lerp(from, to, ((i + 1) as f32 / over as f32).min(1.0))).clamp(-self.peak, self.peak);
        }
    }
}

/// One voice's blocks, made as they are asked for.
#[derive(Default)]
pub(crate) struct Chain {
    slots: [Option<Box<Slot>>; MAX_BLOCKS],
    cap: Cap,
}

impl Chain {
    /// Runs one frame through `blocks` in order, each `glide` of the way to what is asked. A
    /// block that arrives, leaves or changes kind crossfades across the frame.
    pub fn run(&mut self, frame: &mut [f32; FRAME], blocks: &[Option<Block>; MAX_BLOCKS], glide: f32) {
        if self.slots.iter().all(Option::is_none) && blocks.iter().all(Option::is_none) {
            self.cap = Cap::default();
            return;
        }
        let spoken = levels(frame);
        for (slot, asked) in self.slots.iter_mut().zip(blocks) {
            match (slot.as_mut(), asked) {
                (None, None) => {}
                (Some(s), Some(block)) if s.now.carries_on(block) => {
                    s.now = s.now.toward(*block, glide);
                    s.run(frame);
                }
                _ => {
                    let mut before = *frame;
                    if let Some(mut old) = slot.take() {
                        old.run(&mut before);
                    }
                    if let Some(block) = asked {
                        let mut new = Box::new(Slot::new(*block));
                        new.run(frame);
                        *slot = Some(new);
                    }
                    for ((t, s), b) in along(frame).zip(before) {
                        *s = lerp(b, *s, t);
                    }
                }
            }
        }
        self.cap.apply(frame, spoken);
    }

    /// Moves every block on toward what is asked without running it, for a voice with nothing
    /// to colour.
    pub fn idle(&mut self, blocks: &[Option<Block>; MAX_BLOCKS], glide: f32) {
        for (slot, asked) in self.slots.iter_mut().zip(blocks) {
            match (slot.as_mut(), asked) {
                (Some(s), Some(block)) if s.now.carries_on(block) => s.now = s.now.toward(*block, glide),
                _ => *slot = asked.map(|block| Box::new(Slot::new(block))),
            }
        }
    }

    /// The longest silence, in frames, that can still be followed by an echo: 0 when nothing
    /// here outlasts the voice.
    pub fn tail_frames(&self) -> u32 {
        self.slots
            .iter()
            .flatten()
            .map(|s| match s.now {
                Block::Delay { time_ms, .. } => time_ms as u32 / crate::FRAME_MS + 1,
                Block::Reverb(_) => 5,
                _ => 0,
            })
            .sum()
    }

    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, from: usize) -> [f32; FRAME] {
        std::array::from_fn(|i| ((i + from * FRAME) as f32 * hz * std::f32::consts::TAU / ENGINE_RATE as f32).sin() * 8000.0)
    }

    /// Upward zero crossings and RMS over a second of `hz` through `blocks`, once settled.
    fn through(hz: f32, blocks: &[Block]) -> (usize, f32) {
        let fx = Effects::chain(blocks).clamped();
        let mut chain = Chain::default();
        let (mut crossings, mut power, mut last) = (0, 0.0f64, 0.0f32);
        for n in 0..60 {
            let mut frame = tone(hz, n);
            chain.run(&mut frame, &fx.chain, 1.0);
            for s in frame {
                if n >= 10 {
                    crossings += (last < 0.0 && s >= 0.0) as usize;
                    power += (s as f64) * (s as f64);
                }
                last = s;
            }
        }
        (crossings, (power / ENGINE_RATE as f64).sqrt() as f32)
    }

    fn filter(kind: FilterKind, hz: f32, q: f32, gain_db: f32) -> Block {
        Block::Filter { kind, hz, q, gain_db }
    }

    /// The tone above goes in at this.
    const SPOKEN: f32 = 5657.0;

    #[test]
    fn every_filter_shapes_what_it_says() {
        use FilterKind::*;
        let level = |kind, hz, q, gain_db, at| through(at, &[filter(kind, hz, q, gain_db)]).1 / SPOKEN;
        assert!(level(LowPass, 500.0, 0.707, 0.0, 100.0) > 0.9 && level(LowPass, 500.0, 0.707, 0.0, 5000.0) < 0.05);
        assert!(level(HighPass, 500.0, 0.707, 0.0, 5000.0) > 0.9 && level(HighPass, 500.0, 0.707, 0.0, 60.0) < 0.05);
        assert!(level(BandPass, 1000.0, 2.0, 0.0, 1000.0) > 0.9 && level(BandPass, 1000.0, 2.0, 0.0, 100.0) < 0.1);
        assert!(level(Notch, 1000.0, 2.0, 0.0, 1000.0) < 0.05 && level(Notch, 1000.0, 2.0, 0.0, 100.0) > 0.9);
        assert!(level(Peak, 1000.0, 1.0, -12.0, 1000.0) < 0.3 && level(Peak, 1000.0, 1.0, -12.0, 60.0) > 0.9);
        assert!(level(LowShelf, 500.0, 0.707, -20.0, 60.0) < 0.15 && level(LowShelf, 500.0, 0.707, -20.0, 6000.0) > 0.9);
        assert!(level(HighShelf, 2000.0, 0.707, -20.0, 10_000.0) < 0.15 && level(HighShelf, 2000.0, 0.707, -20.0, 100.0) > 0.9);
    }

    #[test]
    fn pitch_moves_the_note() {
        for (ratio, expect) in [(0.5, 200), (2.0, 800), (1.25, 500)] {
            let (heard, level) = through(400.0, &[Block::Pitch { ratio }]);
            assert!(heard.abs_diff(expect) <= expect / 10, "{ratio}: {heard}");
            assert!(level > 3500.0, "{ratio}: {level}");
        }
    }

    #[test]
    fn a_delay_answers_after_its_time() {
        let fx = Effects::chain(&[Block::Delay { time_ms: 100.0, feedback: 0.5, mix: 1.0 }]);
        let mut chain = Chain::default();
        let mut out = Vec::new();
        for n in 0..16 {
            let mut frame = [0.0; FRAME];
            if n == 0 {
                frame[0] = 10_000.0;
            }
            chain.run(&mut frame, &fx.chain, 1.0);
            out.extend_from_slice(&frame);
        }
        let echoes: Vec<usize> = out.iter().enumerate().filter(|(_, s)| s.abs() > 100.0).map(|(i, _)| i).collect();
        assert_eq!(echoes[..3], [0, 4800, 9600]);
        assert!(out[9600] < out[4800]);
    }

    #[test]
    fn the_order_of_the_blocks_is_heard() {
        let drive = Block::Distortion { amount: 1.0 };
        let low = filter(FilterKind::LowPass, 600.0, 0.707, 0.0);
        let render = |blocks: &[Block]| {
            let fx = Effects::chain(blocks);
            let mut chain = Chain::default();
            let mut frame = tone(400.0, 0);
            for n in 0..10 {
                frame = tone(400.0, n);
                chain.run(&mut frame, &fx.chain, 1.0);
            }
            frame
        };
        let (a, b) = (render(&[drive, low]), render(&[low, drive]));
        assert!(a.iter().zip(&b).any(|(a, b)| (a - b).abs() > 500.0));
    }

    #[test]
    fn no_chain_makes_a_voice_louder_than_it_was_spoken() {
        use FilterKind::*;
        let loud = [
            Block::Gain { db: 24.0 },
            filter(Peak, 400.0, 18.0, 12.0),
            filter(LowShelf, 2000.0, 0.707, 12.0),
            Block::Distortion { amount: 1.0 },
            Block::Delay { time_ms: 10.0, feedback: 0.9, mix: 1.0 },
            Block::Noise { hiss: 1.0, crackle: 1.0 },
            Block::Reverb(Reverb { decay_s: 8.0, mix: 1.0, ..Reverb::default() }),
            Block::Gain { db: 24.0 },
        ];
        let fx = Effects::chain(&loud).clamped();
        let mut chain = Chain::default();
        for n in 0..100 {
            let mut frame = tone(400.0, n);
            chain.run(&mut frame, &fx.chain, 1.0);
            let (rms, peak) = levels(&frame);
            // The first frame has the attack still to run.
            assert!(n == 0 || (rms <= SPOKEN * 1.05 && peak <= 8400.0), "frame {n}: {rms} {peak}");
        }
    }

    #[test]
    fn a_block_coming_or_going_makes_no_step() {
        let plain = Effects::NONE;
        let deep = Effects::chain(&[filter(FilterKind::LowPass, 300.0, 0.707, 0.0), Block::Pitch { ratio: 0.8 }]);
        let mut chain = Chain::default();
        let mut out = Vec::new();
        for (n, fx) in [plain, deep, deep, plain, plain].iter().enumerate() {
            let mut frame = tone(200.0, n);
            chain.run(&mut frame, &fx.chain, 1.0);
            out.extend_from_slice(&frame);
        }
        // A 200 Hz tone at this level moves about 210 a sample.
        let step = out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(step < 700.0, "{step}");
        assert!(chain.is_empty());
        assert_eq!(out[4 * FRAME..], tone(200.0, 4), "and leave nothing behind");
    }

    #[test]
    fn a_change_glides_at_the_pace_asked() {
        let mut chain = Chain::default();
        let fx = |db| Effects::chain(&[Block::Gain { db }]);
        let mut frame = tone(400.0, 0);
        chain.run(&mut frame, &fx(0.0).chain, 1.0);
        let mut frame = tone(400.0, 1);
        chain.run(&mut frame, &fx(-40.0).chain, 0.5);
        // Gain slides across the frame, so the end of it shows where it got to.
        let part = levels(&frame[FRAME * 3 / 4..]).0;
        assert!(part > SPOKEN * 0.08 && part < SPOKEN * 0.6, "{part}");
    }

    #[test]
    fn a_filter_opens_at_the_pace_asked() {
        let fx = |hz| Effects::chain(&[filter(FilterKind::LowPass, hz, 0.707, 0.0)]);
        let mut chain = Chain::default();
        let mut run = |n, hz, glide| {
            let mut frame = tone(5000.0, n);
            chain.run(&mut frame, &fx(hz).chain, glide);
            levels(&frame).0
        };
        run(0, 500.0, 1.0);
        let shut = run(1, 500.0, 1.0);
        let part = run(2, 18_000.0, 0.05);
        assert!(part > shut && part < SPOKEN * 0.4, "{shut} {part}");
    }

    #[test]
    fn a_room_rings_after_the_voice_and_then_falls_quiet() {
        let small = Reverb { size: 0.5, decay_s: 0.5, ..Reverb::default() };
        let hall = Reverb { size: 2.0, decay_s: 3.0, ..Reverb::default() };
        let mut room = Room::default();
        let mut mix = [0i32; FRAME * 2];
        room.mix(&[0.0; FRAME], small, &mut mix);
        assert!(!room.ringing(), "nothing to answer costs nothing");
        for n in 0..10 {
            room.mix(&tone(300.0, n), hall, &mut mix);
        }
        room.mix(&tone(300.0, 10), small, &mut mix);
        assert!(room.last.is_some(), "the hall rings on after we step out of it");
        let mut after = [0i32; FRAME * 2];
        room.mix(&[0.0; FRAME], hall, &mut after);
        assert!(after.iter().any(|s| s.abs() > 500));
        let frames = (0..1000).take_while(|_| {
            after.fill(0);
            room.mix(&[0.0; FRAME], small, &mut after);
            room.ringing()
        });
        assert!(frames.count() < 900, "it must die away");
    }

    #[test]
    fn the_longest_room_is_no_louder_than_what_feeds_it() {
        let long = Reverb { size: 1.0, decay_s: 8.0, damping: 0.0, mix: 1.0 };
        let mut room = Room::default();
        for n in 0..150 {
            let mut mix = [0i32; FRAME * 2];
            // A note the first comb rings on.
            room.mix(&tone(ENGINE_RATE as f32 / COMBS[0] as f32 * 10.0, n), long, &mut mix);
            assert!(mix.iter().all(|s| s.abs() <= 8000), "frame {n}");
        }
    }

    #[test]
    fn nothing_out_of_range_or_over_the_budget_gets_through() {
        let nan = f32::NAN;
        let fx = Effects {
            gain: 50.0,
            chain: [
                Some(Block::Filter { kind: FilterKind::LowPass, hz: nan, q: 900.0, gain_db: f32::INFINITY }),
                Some(Block::Pitch { ratio: 9.0 }),
                Some(Block::Pitch { ratio: 0.5 }),
                Some(Block::Delay { time_ms: 1e9, feedback: 2.0, mix: -1.0 }),
                Some(Block::Delay { time_ms: 5.0, feedback: 0.0, mix: 1.0 }),
                Some(Block::Delay { time_ms: 5.0, feedback: 0.0, mix: 1.0 }),
                None,
                None,
            ],
            room: nan,
            glide_ms: -5.0,
        }
        .clamped();
        assert_eq!((fx.gain, fx.room, fx.glide_ms), (MAX_GAIN, 0.0, 0.0));
        assert_eq!(fx.chain[0], Some(Block::Filter { kind: FilterKind::LowPass, hz: 1000.0, q: 18.0, gain_db: 0.0 }));
        assert_eq!(fx.chain[1], Some(Block::Pitch { ratio: 2.0 }));
        assert_eq!(fx.chain[2], None, "one pitch a voice");
        assert_eq!(fx.chain[3], Some(Block::Delay { time_ms: 1000.0, feedback: 0.9, mix: 0.0 }));
        assert_eq!(fx.chain[5], None, "two delays");
        let widest = Effects::chain(&[filter(FilterKind::Peak, 20.0, 0.1, -40.0), filter(FilterKind::HighShelf, 20_000.0, 18.0, 12.0)]).clamped();
        let mut chain = Chain::default();
        for n in 0..50 {
            let mut frame = tone(20_000.0, n);
            chain.run(&mut frame, &widest.chain, 1.0);
            assert!(frame.iter().all(|s| s.is_finite()));
        }
    }
}

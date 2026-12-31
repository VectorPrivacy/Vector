//! The voice effects a space can ask for. Whoever owns the space picks amounts and the
//! processing stays ours: nothing outside touches the audio, and every number is clamped.

use crate::{ENGINE_RATE, FRAME};

/// How one voice is coloured for whoever hears it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effects {
    /// Louder or quieter, 1.0 as spoken, never past [`MAX_GAIN`].
    pub gain: f32,
    /// Highs taken off without the voice getting quieter, 0 to 1: a mask, a helmet.
    pub muffle: f32,
    /// 1.0 as spoken, 0.5 an octave down, 2.0 an octave up.
    pub pitch: f32,
    /// A small, crackling loudspeaker, 0 to 1.
    pub radio: f32,
    /// A slow waver in pitch, 0 to 1: under water, or dazed.
    pub wobble: f32,
    /// How much of the voice rings round the listener's room, 0 to 1.
    pub echo: f32,
}

/// The loudest a space may make anyone, about 3.5 dB over their own voice.
pub const MAX_GAIN: f32 = 1.5;
pub const PITCH_RANGE: (f32, f32) = (0.5, 2.0);

impl Default for Effects {
    fn default() -> Self {
        Self { gain: 1.0, muffle: 0.0, pitch: 1.0, radio: 0.0, wobble: 0.0, echo: 0.0 }
    }
}

impl Effects {
    /// Within range, with anything that isn't a number left as spoken.
    pub fn clamped(self) -> Self {
        let keep = |x: f32, low: f32, high: f32, plain: f32| if x.is_finite() { x.clamp(low, high) } else { plain };
        Self {
            gain: keep(self.gain, 0.0, MAX_GAIN, 1.0),
            muffle: keep(self.muffle, 0.0, 1.0, 0.0),
            pitch: keep(self.pitch, PITCH_RANGE.0, PITCH_RANGE.1, 1.0),
            radio: keep(self.radio, 0.0, 1.0, 0.0),
            wobble: keep(self.wobble, 0.0, 1.0, 0.0),
            echo: keep(self.echo, 0.0, 1.0, 0.0),
        }
    }
}

/// A one-pole low-pass coefficient for `hz`.
pub(crate) fn pole(hz: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * hz / ENGINE_RATE as f32).exp()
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

/// The share of an effect in each sample of a frame where it starts or stops.
fn fade(on_from: bool, on_to: bool, i: usize) -> f32 {
    let t = (i + 1) as f32 / FRAME as f32;
    match (on_from, on_to) {
        (true, true) => 1.0,
        (false, true) => t,
        (true, false) => 1.0 - t,
        (false, false) => 0.0,
    }
}

const PITCH_RING: usize = 2048;
/// The grain the pitch shifter reads twice over, half a grain apart: 30 ms.
const GRAIN: f32 = ENGINE_RATE as f32 * 0.030;

struct Pitch {
    ring: [f32; PITCH_RING],
    at: usize,
    phase: f32,
}

impl Pitch {
    fn run(&mut self, frame: &mut [f32], from: f32, to: f32) {
        let (on_from, on_to) = (from != 1.0, to != 1.0);
        for (i, s) in frame.iter_mut().enumerate() {
            let ratio = from + (to - from) * ((i + 1) as f32 / FRAME as f32);
            self.at = self.at.wrapping_add(1);
            self.ring[self.at & (PITCH_RING - 1)] = *s;
            // A delay that shrinks reads faster, so higher. Each tap jumps back only while
            // its weight is nothing.
            self.phase = wrapped(self.phase + (1.0 - ratio) / GRAIN);
            let other = wrapped(self.phase + 0.5);
            let weight = 1.0 - (2.0 * self.phase - 1.0).abs();
            let wet = tap(&self.ring, self.at, self.phase * GRAIN) * weight + tap(&self.ring, self.at, other * GRAIN) * (1.0 - weight);
            *s += (wet - *s) * fade(on_from, on_to, i);
        }
    }
}

#[derive(Default)]
struct Radio {
    low_cut: [f32; 2],
    top: [f32; 2],
    loud: f32,
    noise: u32,
}

/// The band a small loudspeaker passes.
const RADIO_LOW_HZ: f32 = 400.0;
const RADIO_HIGH_HZ: f32 = 2_800.0;
const RADIO_DRIVE: f32 = 2.5;
const RADIO_CEILING: f32 = 12_000.0;

impl Radio {
    fn run(&mut self, frame: &mut [f32], from: f32, to: f32) {
        let (low, high) = (pole(RADIO_LOW_HZ), pole(RADIO_HIGH_HZ));
        for (i, s) in frame.iter_mut().enumerate() {
            let amount = from + (to - from) * ((i + 1) as f32 / FRAME as f32);
            self.low_cut[0] += low * (*s - self.low_cut[0]);
            let once = *s - self.low_cut[0];
            self.low_cut[1] += low * (once - self.low_cut[1]);
            self.top[0] += high * (once - self.low_cut[1] - self.top[0]);
            self.top[1] += high * (self.top[0] - self.top[1]);
            let driven = self.top[1] * RADIO_DRIVE;
            // Static rides on the voice, so a silent channel is silent.
            self.loud = (self.loud * 0.999).max(s.abs());
            self.noise = self.noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let hiss = (self.noise >> 16) as f32 / 32768.0 - 1.0;
            let pop = if self.noise >> 22 == 0 { 0.25 } else { 0.03 };
            let wet = driven / (1.0 + driven.abs() / RADIO_CEILING) + hiss * pop * self.loud;
            *s += (wet - *s) * amount;
        }
    }
}

const WOBBLE_RING: usize = 512;
const WOBBLE_HZ: f32 = 1.5;
/// Half the sweep of the delay at full wobble, in samples: about a 3% waver.
const WOBBLE_DEPTH: f32 = 144.0;

struct Wobble {
    ring: [f32; WOBBLE_RING],
    at: usize,
    phase: f32,
}

impl Wobble {
    fn run(&mut self, frame: &mut [f32], from: f32, to: f32) {
        for (i, s) in frame.iter_mut().enumerate() {
            let amount = from + (to - from) * ((i + 1) as f32 / FRAME as f32);
            self.at = self.at.wrapping_add(1);
            self.ring[self.at & (WOBBLE_RING - 1)] = *s;
            self.phase = wrapped(self.phase + WOBBLE_HZ / ENGINE_RATE as f32);
            // Two parabolas, near enough a sine for a waver and far cheaper.
            let x = 2.0 * self.phase - 1.0;
            let wave = 4.0 * x * (1.0 - x.abs());
            // No delay at no wobble, so the effect slides in rather than jumping.
            *s = tap(&self.ring, self.at, WOBBLE_DEPTH * amount * (1.0 + wave));
        }
    }
}

/// The effects that keep sound between frames, made when a voice first asks for one.
#[derive(Default)]
pub(crate) struct Chain {
    pitch: Option<Box<Pitch>>,
    radio: Option<Box<Radio>>,
    wobble: Option<Box<Wobble>>,
}

impl Chain {
    /// Colours one frame in place, sliding from the last frame's amounts to these.
    pub fn run(&mut self, frame: &mut [f32], from: (f32, f32, f32), to: (f32, f32, f32)) {
        let (pitch, radio, wobble) = (from.0 != 1.0 || to.0 != 1.0, from.1 > 0.0 || to.1 > 0.0, from.2 > 0.0 || to.2 > 0.0);
        if pitch {
            self.pitch.get_or_insert_with(|| Box::new(Pitch { ring: [0.0; PITCH_RING], at: 0, phase: 0.0 })).run(frame, from.0, to.0);
        } else {
            self.pitch = None;
        }
        if wobble {
            self.wobble.get_or_insert_with(|| Box::new(Wobble { ring: [0.0; WOBBLE_RING], at: 0, phase: 0.0 })).run(frame, from.2, to.2);
        } else {
            self.wobble = None;
        }
        if radio {
            self.radio.get_or_insert_default().run(frame, from.1, to.1);
        } else {
            self.radio = None;
        }
    }
}

/// Comb and all-pass lengths in samples, mutually prime enough not to ring at one note.
const COMBS: [usize; 4] = [1549, 1621, 1693, 1759];
const PASSES: [[usize; 2]; 2] = [[556, 441], [579, 464]];
const ECHO_IN: f32 = 0.5;
const ECHO_OUT: f32 = 0.24;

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

struct Tank {
    combs: [Line; 4],
    passes: [[Line; 2]; 2],
}

/// The room round the listener: one reverb all the voices share, so it costs the same for
/// one speaker as for forty.
#[derive(Default)]
pub struct Room {
    tank: Option<Box<Tank>>,
}

impl Room {
    /// Whether it still sounds, so playout goes on after the last voice stops.
    pub fn ringing(&self) -> bool {
        self.tank.is_some()
    }

    /// Adds the room's answer to `send` into an interleaved stereo mix. `size` 0 is a cabin,
    /// 1 a cavern.
    pub fn mix(&mut self, send: &[f32; FRAME], size: f32, mix: &mut [i32; FRAME * 2]) {
        let fed = send.iter().any(|s| s.abs() >= 1.0);
        if !fed && self.tank.is_none() {
            return;
        }
        let tank = self.tank.get_or_insert_with(|| {
            Box::new(Tank { combs: COMBS.map(Line::new), passes: PASSES.map(|p| p.map(Line::new)) })
        });
        let size = if size.is_finite() { size.clamp(0.0, 1.0) } else { 0.0 };
        let feedback = 0.70 + 0.22 * size;
        let damp = 0.45 - 0.25 * size;
        let mut loudest = 0.0f32;
        for (s, out) in send.iter().zip(mix.chunks_exact_mut(2)) {
            let input = s * ECHO_IN;
            let mut body = 0.0;
            for comb in tank.combs.iter_mut() {
                body += comb.step(|back, held| {
                    *held = back * (1.0 - damp) + *held * damp;
                    input + *held * feedback
                });
            }
            for (ear, passes) in out.iter_mut().zip(tank.passes.iter_mut()) {
                let mut x = body;
                for p in passes.iter_mut() {
                    let back = p.step(|back, _| x + back * 0.5);
                    x = back - x;
                }
                let wet = x * ECHO_OUT;
                loudest = loudest.max(wet.abs());
                *ear += wet as i32;
            }
        }
        // The first answer comes a comb's length late, so only an unfed room can have died.
        if !fed && loudest < 1.0 {
            self.tank = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, from: usize) -> [f32; FRAME] {
        std::array::from_fn(|i| ((i + from * FRAME) as f32 * hz * std::f32::consts::TAU / ENGINE_RATE as f32).sin() * 8000.0)
    }

    /// Upward zero crossings and RMS over a second of `hz` through the chain, once settled.
    fn pitch_of(hz: f32, amounts: (f32, f32, f32)) -> (usize, f32) {
        let mut chain = Chain::default();
        let (mut crossings, mut power, mut last) = (0, 0.0f64, 0.0f32);
        for n in 0..55 {
            let mut frame = tone(hz, n);
            chain.run(&mut frame, amounts, amounts);
            for s in frame {
                if n >= 5 {
                    crossings += (last < 0.0 && s >= 0.0) as usize;
                    power += (s as f64) * (s as f64);
                }
                last = s;
            }
        }
        (crossings, (power / ENGINE_RATE as f64).sqrt() as f32)
    }

    #[test]
    fn pitch_moves_the_note_and_keeps_its_level() {
        for (ratio, expect) in [(0.5, 200), (2.0, 800), (1.25, 500)] {
            let (heard, level) = pitch_of(400.0, (ratio, 0.0, 0.0));
            assert!(heard.abs_diff(expect) <= expect / 10, "{ratio}: {heard}");
            // The tone goes in at 5657 RMS; crossfading two grains costs a little.
            assert!(level > 3500.0 && level < 5800.0, "{ratio}: {level}");
        }
    }

    #[test]
    fn the_radio_passes_the_middle_and_drops_the_bass() {
        let (_, mid) = pitch_of(1200.0, (1.0, 1.0, 0.0));
        let (_, bass) = pitch_of(60.0, (1.0, 1.0, 0.0));
        assert!(mid > bass * 3.0 && mid < 12_000.0, "{mid} {bass}");
    }

    #[test]
    fn effects_slide_in_and_out_without_a_step() {
        let plain = (1.0, 0.0, 0.0);
        let deep = (0.7, 0.0, 1.0);
        let mut chain = Chain::default();
        let mut out = Vec::new();
        for (n, (from, to)) in [(plain, plain), (plain, deep), (deep, deep), (deep, plain), (plain, plain)].into_iter().enumerate() {
            let mut frame = tone(200.0, n);
            chain.run(&mut frame, from, to);
            out.extend_from_slice(&frame);
        }
        // A 200 Hz tone at this level moves about 210 a sample.
        let step = out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(step < 700.0, "{step}");
        assert_eq!(out[4 * FRAME..], tone(200.0, 4), "and leave nothing behind");
    }

    #[test]
    fn a_room_rings_after_the_voice_and_then_falls_quiet() {
        let mut room = Room::default();
        let mut mix = [0i32; FRAME * 2];
        room.mix(&[0.0; FRAME], 0.5, &mut mix);
        assert!(!room.ringing(), "nothing to answer costs nothing");
        for n in 0..10 {
            room.mix(&tone(300.0, n), 0.5, &mut mix);
        }
        let mut after = [0i32; FRAME * 2];
        room.mix(&[0.0; FRAME], 0.5, &mut after);
        assert!(after.iter().any(|s| s.abs() > 500));
        let frames = (0..1000).take_while(|_| {
            after.fill(0);
            room.mix(&[0.0; FRAME], 1.0, &mut after);
            room.ringing()
        });
        assert!(frames.count() < 900, "it must die away");
    }

    #[test]
    fn nothing_out_of_range_gets_through() {
        let wild = Effects { gain: 50.0, muffle: -1.0, pitch: f32::NAN, radio: f32::INFINITY, wobble: 9.0, echo: 2.0 }.clamped();
        assert_eq!(wild, Effects { gain: MAX_GAIN, muffle: 0.0, pitch: 1.0, radio: 0.0, wobble: 1.0, echo: 1.0 });
    }
}

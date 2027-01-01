//! Voices placed in a space: how loud, from which side and how muffled each one reaches a
//! listener, and who is near enough to be sent anything. Whoever owns the space supplies the
//! positions; nothing here knows whether that is a game or a room.

use crate::effects::{levels, pole, Chain, Effects, Reverb};
use crate::gate::Pause;
use crate::{ENGINE_RATE, FRAME};
use std::collections::HashMap;

/// A speaker or a listener, by the 32 bytes the transport knows them as.
pub type Key = [u8; 32];

/// Where we hear from, in the space's own units, facing as Web Audio's listener does:
/// right is `forward × up`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Listener {
    pub position: [f32; 3],
    pub forward: [f32; 3],
    pub up: [f32; 3],
}

impl Default for Listener {
    fn default() -> Self {
        Self { position: [0.0; 3], forward: [0.0, 0.0, -1.0], up: [0.0, 1.0, 0.0] }
    }
}

/// How one voice sits in the space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    /// Somewhere in it. `reach` stretches the distance curve for a voice that carries: 1.0 for
    /// speech, more for a shout.
    At { position: [f32; 3], reach: f32 },
    /// Heard as it was sent, wherever anyone stands: a radio, a lobby.
    Everywhere,
    /// Not heard, and not sent to.
    Nowhere,
}

/// Points along a [`Curve`].
pub const CURVE_POINTS: usize = 8;

/// Loudness over distance, in straight lines between points, as a game engine's rolloff
/// curve. Holds the first loudness before the first point and the last after the last.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve {
    points: [(f32, f32); CURVE_POINTS],
    len: usize,
}

impl Curve {
    /// `(distance, loudness)` in order of distance, loudness 0 to 1. Points past
    /// [`CURVE_POINTS`] are left out, and a curve that isn't one is silent.
    pub fn new(points: &[(f32, f32)]) -> Self {
        let mut curve = Self { points: [(0.0, 0.0); CURVE_POINTS], len: 0 };
        let mut last = 0.0;
        for &(distance, loudness) in points.iter().take(CURVE_POINTS) {
            if !(distance.is_finite() && loudness.is_finite() && distance >= last) {
                return Self { len: 0, ..curve };
            }
            curve.points[curve.len] = (distance, loudness.clamp(0.0, 1.0));
            curve.len += 1;
            last = distance;
        }
        curve
    }

    /// Full within `near`, silent from `far`, falling fast at first as sound does.
    pub fn between(near: f32, far: f32) -> Self {
        if !(near < far) {
            return Self::new(&[]);
        }
        let near = near.max(0.0);
        let at = |t: f32| (near + (far - near) * t, (1.0 - t) * (1.0 - t));
        Self::new(&[at(0.0), at(0.25), at(0.5), at(0.75), at(1.0)])
    }

    fn points(&self) -> &[(f32, f32)] {
        &self.points[..self.len]
    }

    pub fn loudness(&self, distance: f32) -> f32 {
        let points = self.points();
        let Some(&first) = points.first() else { return 0.0 };
        if distance <= first.0 {
            return first.1;
        }
        for pair in points.windows(2) {
            let ((a, x), (b, y)) = (pair[0], pair[1]);
            if distance <= b {
                return if b > a { x + (y - x) * (distance - a) / (b - a) } else { y };
            }
        }
        points[points.len() - 1].1
    }

    /// The distance from which it is silent for good: infinite if it never is.
    pub fn end(&self) -> f32 {
        let points = self.points();
        let silent = points.iter().rev().take_while(|p| p.1 == 0.0).count();
        match silent {
            0 if points.is_empty() => 0.0,
            0 => f32::INFINITY,
            n => points[points.len() - n].0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub listener: Listener,
    /// Loudness over distance, for every voice.
    pub curve: Curve,
    /// How far our own voice carries, as a [`Spot::At`] `reach`.
    pub my_reach: f32,
    /// Anyone without a spot.
    pub unplaced: Spot,
    pub spots: HashMap<Key, Spot>,
    /// Voices coloured beyond what their place does, wherever they are.
    pub effects: HashMap<Key, Effects>,
    /// The room round us, for voices that send into it.
    pub room: Reverb,
    /// How far apart left and right are pushed: 0 not at all, 1 all the way.
    pub width: f32,
    /// How much a voice behind us is muffled, 0 to 1.
    pub behind: f32,
    /// How much the air takes off the highs by the end of the curve, 0 to 1.
    pub air: f32,
}

/// A voice starts being sent a little before it would be heard, and stops a little further
/// out, so it is already flowing when it fades in and doesn't flap at the edge.
const ENTER: f32 = 1.1;
const LEAVE: f32 = 1.25;
/// The `width` at which the ears are as far apart in time as they get, and the default.
const WIDTH: f32 = 0.75;
/// The far ear's delay at most, in samples: about 0.66 ms.
const MAX_DELAY: f32 = ENGINE_RATE as f32 * 0.00066;
/// The spatial low-pass with nothing to muffle, and the lowest it goes.
const OPEN_HZ: f32 = 18_000.0;
const FLOOR_HZ: f32 = 300.0;

/// What one voice should sound like now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub left: f32,
    pub right: f32,
    delay_left: f32,
    delay_right: f32,
    /// One-pole low-pass coefficient, 1.0 for none.
    open: f32,
    fx: Effects,
}

impl Cue {
    pub const FLAT: Cue = Cue { left: 1.0, right: 1.0, delay_left: 0.0, delay_right: 0.0, open: 1.0, fx: Effects::NONE };
    pub const SILENT: Cue = Cue { left: 0.0, right: 0.0, ..Cue::FLAT };

    /// Whether it leaves the voice exactly as sent.
    pub fn flat(&self) -> bool {
        self.left == 1.0 && self.right == 1.0 && self.delay_left == 0.0 && self.delay_right == 0.0 && self.open == 1.0 && self.fx.is_none()
    }

    /// With `fx` over it.
    fn with(self, fx: Effects) -> Cue {
        Cue { left: self.left * fx.gain, right: self.right * fx.gain, fx, ..self }
    }
}

impl Scene {
    /// Full volume within `near`, silent from `far` on, in the space's own units.
    pub fn new(near: f32, far: f32) -> Self {
        Self {
            listener: Listener::default(),
            curve: Curve::between(near, far),
            my_reach: 1.0,
            unplaced: Spot::Everywhere,
            spots: HashMap::new(),
            effects: HashMap::new(),
            room: Reverb::default(),
            width: WIDTH,
            behind: 0.6,
            air: 0.5,
        }
    }

    fn spot(&self, key: &Key) -> Spot {
        self.spots.get(key).copied().unwrap_or(self.unplaced)
    }

    /// Positions come from outside, so anything not finite reaches nobody.
    fn distance(&self, position: [f32; 3], reach: f32) -> Option<f32> {
        let rel = sub(position, self.listener.position);
        let d = dot(rel, rel).sqrt();
        (d.is_finite() && reach.is_finite() && reach > 0.0).then(|| d / reach)
    }

    pub fn cue(&self, key: &Key) -> Cue {
        let fx = self.effects.get(key).map_or(Effects::NONE, |fx| fx.clamped());
        let (position, reach) = match self.spot(key) {
            Spot::Everywhere => return Cue::FLAT.with(fx),
            Spot::Nowhere => return Cue::SILENT,
            Spot::At { position, reach } => (position, reach),
        };
        let Some(scaled) = self.distance(position, reach) else { return Cue::SILENT };
        let gain = self.curve.loudness(scaled);
        if gain <= 0.0 {
            return Cue::SILENT;
        }
        let share = |x: f32, plain: f32| if x.is_finite() { x.clamp(0.0, 1.0) } else { plain };
        let (width, behind_muffle, air) = (share(self.width, WIDTH), share(self.behind, 0.0), share(self.air, 0.0));

        let rel = sub(position, self.listener.position);
        let d = dot(rel, rel).sqrt();
        let forward = unit(self.listener.forward);
        let right = unit(cross(forward, self.listener.up));
        // Someone at our shoulder is all round us: direction comes in as they step away.
        let near = self.curve.points().first().map_or(0.0, |p| p.0);
        let apart = if near > 0.0 { (d / (0.5 * near)).min(1.0) } else { 1.0 };
        let dir = if d > 1e-6 { [rel[0] / d, rel[1] / d, rel[2] / d] } else { [0.0; 3] };
        let pan = (dot(dir, right) * apart).clamp(-1.0, 1.0);
        let behind = (-dot(dir, forward) * apart).clamp(0.0, 1.0);
        let end = self.curve.end();
        let far = if end.is_finite() && end > near { ((scaled - near) / (end - near)).clamp(0.0, 1.0) } else { 0.0 };

        let hz = OPEN_HZ * (1.0 - behind_muffle * behind) * (1.0 - air * far);
        let late = MAX_DELAY * (width / WIDTH).min(1.0);
        Cue {
            left: gain * (1.0 - width * pan.max(0.0)),
            right: gain * (1.0 - width * (-pan).max(0.0)),
            delay_left: late * pan.max(0.0),
            delay_right: late * (-pan).max(0.0),
            open: if hz >= OPEN_HZ { 1.0 } else { pole(hz.max(FLOOR_HZ)) },
            fx: Effects::NONE,
        }
        .with(fx)
    }

    /// Whether our voice goes to them. `was` is the last answer, for the hysteresis.
    /// What is done to a voice is left to whoever hears it.
    pub fn in_earshot(&self, key: &Key, was: bool) -> bool {
        match self.spot(key) {
            Spot::Everywhere => true,
            Spot::Nowhere => false,
            Spot::At { position, .. } => {
                let Some(scaled) = self.distance(position, self.my_reach) else { return false };
                scaled <= self.curve.end() * if was { LEAVE } else { ENTER }
            }
        }
    }
}

/// The sending side of one peer: whether they're near enough for our voice, and their pause.
#[derive(Default)]
pub struct Ear {
    inside: bool,
    pause: Pause,
}

impl Ear {
    /// Once per frame, before it is encoded: whether our voice goes to them.
    pub fn listens(&mut self, scene: Option<&Scene>, key: &Key) -> bool {
        self.inside = scene.is_none_or(|s| s.in_earshot(key, self.inside));
        self.inside
    }

    pub fn inside(&self) -> bool {
        self.inside
    }

    /// Then, `silent` when we have nothing to say: whether this frame goes to them if they
    /// take a sparse stream. Out of earshot is a pause of their own.
    pub fn due(&mut self, silent: bool) -> bool {
        self.pause.due(silent || !self.inside)
    }
}

const HISTORY: usize = MAX_DELAY as usize + 2;
/// Silent frames after which filters and delay lines hold nothing audible.
const SETTLED: u32 = 3;

/// Where a voice's sliding numbers have got to.
#[derive(Clone, Copy)]
struct Now {
    left: f32,
    right: f32,
    delay_left: f32,
    delay_right: f32,
    open: f32,
    room: f32,
    volume: f32,
}

impl Now {
    fn of(cue: &Cue, volume: f32) -> Self {
        Now { left: cue.left, right: cue.right, delay_left: cue.delay_left, delay_right: cue.delay_right, open: cue.open, room: cue.fx.room, volume }
    }

    /// `k` of the way to `to`, arriving once close.
    fn toward(self, to: Now, k: f32) -> Now {
        let go = |a: f32, b: f32| if (b - a).abs() <= 1e-3 { b } else { a + (b - a) * k };
        Now {
            left: go(self.left, to.left),
            right: go(self.right, to.right),
            delay_left: go(self.delay_left, to.delay_left),
            delay_right: go(self.delay_right, to.delay_right),
            open: go(self.open, to.open),
            room: go(self.room, to.room),
            volume: go(self.volume, to.volume),
        }
    }

    fn flat(&self) -> bool {
        self.left == 1.0 && self.right == 1.0 && self.delay_left == 0.0 && self.delay_right == 0.0 && self.open == 1.0 && self.room == 0.0
    }

    fn gain(&self) -> (f32, f32) {
        (self.left * self.volume, self.right * self.volume)
    }
}

/// How far a sliding number gets in one frame for a glide of `ms`.
fn pace(ms: f32) -> f32 {
    if ms > 0.0 {
        1.0 - (-(crate::FRAME_MS as f32) / ms).exp()
    } else {
        1.0
    }
}

/// One voice's blocks, filter and delay line, kept between frames.
pub struct Renderer {
    last: Option<Now>,
    low: [f32; 2],
    buf: [f32; HISTORY + FRAME],
    chain: Chain,
    ringing: bool,
    /// Frames since the blocks last made a sound.
    quiet: u32,
}

impl Default for Renderer {
    fn default() -> Self {
        Self { last: None, low: [0.0; 2], buf: [0.0; HISTORY + FRAME], chain: Chain::default(), ringing: false, quiet: 0 }
    }
}

impl Renderer {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether the last frame came out as sent, so a flat cue may skip this altogether.
    pub fn flat(&self) -> bool {
        self.chain.is_empty() && self.last.is_none_or(|n| n.flat())
    }

    /// Whether echoes of the voice still sound, so it should be fed silence until they stop.
    pub fn ringing(&self) -> bool {
        self.ringing
    }

    /// Adds one voice's interleaved stereo frame to the mix. A voice nothing places keeps its
    /// stereo and costs nothing more.
    pub fn mix_voice(own: &mut Option<Box<Self>>, pcm: &[i16; FRAME * 2], cue: Cue, volume: f32, mix: &mut [i32; FRAME * 2], send: &mut [f32; FRAME]) {
        if cue.flat() && own.as_ref().is_none_or(|r| r.flat()) {
            for (m, s) in mix.iter_mut().zip(pcm.iter()) {
                *m += (*s as f32 * volume) as i32;
            }
            return;
        }
        let mut mono = [0i16; FRAME];
        for (m, lr) in mono.iter_mut().zip(pcm.chunks_exact(2)) {
            *m = ((lr[0] as i32 + lr[1] as i32) / 2) as i16;
        }
        own.get_or_insert_default().mix(&mono, cue, volume, mix, send);
    }

    /// Adds one mono frame to an interleaved stereo mix, and its share for the listener's
    /// room to `send`, sliding toward `cue` so that nothing clicks.
    pub fn mix(&mut self, mono: &[i16; FRAME], cue: Cue, volume: f32, mix: &mut [i32; FRAME * 2], send: &mut [f32; FRAME]) {
        let target = Now::of(&cue, volume);
        let glide = pace(cue.fx.glide_ms);
        let from = self.last.unwrap_or(target);
        let to = from.toward(target, glide);
        self.last = Some(to);
        if from.left <= 0.0 && from.right <= 0.0 && to.left <= 0.0 && to.right <= 0.0 {
            self.reset();
            self.last = Some(to);
            return;
        }
        // Most voices are silent most of the time, and then there is nothing to work on.
        if self.quiet >= SETTLED && !self.ringing && mono.iter().all(|s| *s == 0) {
            self.chain.idle(&cue.fx.chain, glide);
            return;
        }
        let step = 1.0 / FRAME as f32;
        let mut frame: [f32; FRAME] = std::array::from_fn(|i| mono[i] as f32);
        self.chain.run(&mut frame, &cue.fx.chain, glide);
        self.quiet = if levels(&frame).1 >= 8.0 { 0 } else { self.quiet.saturating_add(1) };
        self.ringing = self.quiet < self.chain.tail_frames();
        self.buf[HISTORY..].copy_from_slice(&frame);
        if from.open >= 1.0 && to.open >= 1.0 {
            self.low = [self.buf[HISTORY + FRAME - 1]; 2];
        } else {
            let [mut a, mut b] = self.low;
            for (i, s) in self.buf[HISTORY..].iter_mut().enumerate() {
                let k = from.open + (to.open - from.open) * (i as f32 * step);
                a += k * (*s - a);
                b += k * (a - b);
                *s = b;
            }
            self.low = [a, b];
        }
        if from.room > 0.0 || to.room > 0.0 {
            let share = |n: Now| n.room * (n.gain().0 + n.gain().1) * 0.5;
            let (a, b) = (share(from), share(to));
            for (i, (dst, s)) in send.iter_mut().zip(&self.buf[HISTORY..]).enumerate() {
                *dst += s * (a + (b - a) * ((i + 1) as f32 * step));
            }
        }
        self.ear(mix, 0, (from.gain().0, to.gain().0), (from.delay_left, to.delay_left));
        self.ear(mix, 1, (from.gain().1, to.gain().1), (from.delay_right, to.delay_right));
        self.buf.copy_within(FRAME.., 0);
    }

    /// One side of the stereo mix: the filtered frame, `delay` samples late at `gain`.
    fn ear(&self, mix: &mut [i32; FRAME * 2], side: usize, gain: (f32, f32), delay: (f32, f32)) {
        let step = 1.0 / FRAME as f32;
        let out = mix[side..].iter_mut().step_by(2);
        let slope = (gain.1 - gain.0) * step;
        if delay.0 == delay.1 {
            // A voice holding its bearing, the usual case, reads one straight run.
            let whole = delay.0 as usize;
            let frac = delay.0 - whole as f32;
            let run = &self.buf[HISTORY - whole - 1..][..FRAME + 1];
            for (i, (out, s)) in out.zip(run.windows(2)).enumerate() {
                *out += ((s[1] + (s[0] - s[1]) * frac) * (gain.0 + slope * (i + 1) as f32)) as i32;
            }
        } else {
            for (i, out) in out.enumerate() {
                let t = (i + 1) as f32 * step;
                let at = (HISTORY + i) as f32 - (delay.0 + (delay.1 - delay.0) * t);
                let n = at as usize;
                let s = self.buf[n] + (self.buf[(n + 1).min(HISTORY + FRAME - 1)] - self.buf[n]) * (at - n as f32);
                *out += (s * (gain.0 + slope * (i + 1) as f32)) as i32;
            }
        }
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// A direction of length one, or nothing when it has none.
fn unit(v: [f32; 3]) -> [f32; 3] {
    let len = dot(v, v).sqrt();
    if len.is_finite() && len > 1e-6 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0; 3]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::{Block, FilterKind};

    const A: Key = [1; 32];

    fn scene(position: [f32; 3]) -> Scene {
        reaching(position, 1.0)
    }

    fn reaching(position: [f32; 3], reach: f32) -> Scene {
        let mut s = Scene::new(2.0, 20.0);
        s.spots.insert(A, Spot::At { position, reach });
        s
    }

    #[test]
    fn loudness_falls_from_full_to_nothing_between_near_and_far() {
        let ahead = |d: f32| scene([0.0, 0.0, -d]).cue(&A);
        assert_eq!((ahead(1.0).left, ahead(1.0).right), (1.0, 1.0));
        let mut last = 1.0;
        for d in [3.0, 6.0, 11.0, 17.0, 19.9] {
            let g = ahead(d).left;
            assert!(g < last && g > 0.0, "{d}: {g}");
            last = g;
        }
        assert_eq!(ahead(20.0), Cue::SILENT);
        assert!(reaching([0.0, 0.0, -25.0], 2.0).cue(&A).left > 0.0, "a voice that carries");
    }

    #[test]
    fn a_curve_is_followed_point_to_point_and_earshot_ends_with_it() {
        let curve = Curve::new(&[(1.0, 1.0), (5.0, 0.2), (30.0, 0.0), (40.0, 0.0)]);
        assert_eq!((curve.loudness(0.0), curve.loudness(1.0), curve.loudness(3.0)), (1.0, 1.0, 0.6));
        assert_eq!((curve.loudness(100.0), curve.end()), (0.0, 30.0));
        let flat = Curve::new(&[(0.0, 1.0), (10.0, 0.5)]);
        assert_eq!((flat.loudness(1000.0), flat.end()), (0.5, f32::INFINITY));
        let mut s = scene([500.0, 0.0, 0.0]);
        s.curve = flat;
        assert!(s.cue(&A).right > 0.4 && s.in_earshot(&A, false), "never out of reach");
        for bad in [&[(5.0, 1.0), (1.0, 0.0)][..], &[(f32::NAN, 1.0)], &[]] {
            assert_eq!(Curve::new(bad).loudness(0.0), 0.0);
        }
    }

    #[test]
    fn a_voice_to_the_right_is_louder_and_sooner_on_the_right() {
        // Facing -z with y up, +x is to the right.
        let c = scene([5.0, 0.0, 0.0]).cue(&A);
        assert!(c.right > c.left * 2.0 && c.left > 0.0);
        assert!(c.delay_left > 30.0 && c.delay_right == 0.0);
        let mut turned = scene([5.0, 0.0, 0.0]);
        turned.listener.forward = [1.0, 0.0, 0.0];
        let c = turned.cue(&A);
        assert_eq!(c.left, c.right, "facing them, they are centred");
    }

    #[test]
    fn backs_and_distance_muffle_and_their_strength_is_the_scenes() {
        assert_eq!(scene([0.0, 0.0, -1.5]).cue(&A).open, 1.0);
        let behind = scene([0.0, 0.0, 1.5]).cue(&A).open;
        let far = scene([0.0, 0.0, -18.0]).cue(&A).open;
        assert!(behind < 1.0 && far < 1.0);
        let mut plain = scene([15.0, 0.0, 10.0]);
        (plain.behind, plain.air, plain.width) = (0.0, 0.0, 0.0);
        let c = plain.cue(&A);
        assert_eq!((c.open, c.left, c.delay_left), (1.0, c.right, 0.0), "distance alone");
    }

    #[test]
    fn earshot_starts_before_hearing_and_holds_a_little_past_it() {
        let at = |d: f32| scene([d, 0.0, 0.0]);
        assert!(at(21.0).in_earshot(&A, false), "sent before they can hear it");
        assert!(!at(23.0).in_earshot(&A, false));
        assert!(at(23.0).in_earshot(&A, true), "no flapping at the edge");
        assert!(!at(26.0).in_earshot(&A, true));
        let mut s = at(30.0);
        s.my_reach = 2.0;
        assert!(s.in_earshot(&A, false), "a shout goes further");
    }

    #[test]
    fn unplaced_follows_the_scene_and_bad_positions_reach_nobody() {
        let b = [2; 32];
        let mut s = Scene::new(2.0, 20.0);
        assert_eq!(s.cue(&b), Cue::FLAT);
        assert!(s.in_earshot(&b, false));
        s.unplaced = Spot::Nowhere;
        assert_eq!(s.cue(&b), Cue::SILENT);
        assert!(!s.in_earshot(&b, true));
        for bad in [f32::NAN, f32::INFINITY] {
            let s = scene([bad, 0.0, 0.0]);
            assert_eq!(s.cue(&A), Cue::SILENT);
            assert!(!s.in_earshot(&A, true));
        }
        assert_eq!(reaching([1.0, 0.0, 0.0], f32::NAN).cue(&A), Cue::SILENT);
        assert_eq!(Curve::between(2.0, f32::NAN).loudness(0.0), 0.0);
        let mut s = scene([1.0, 0.0, 0.0]);
        s.listener.forward = [f32::NAN; 3];
        (s.width, s.behind, s.air) = (f32::NAN, f32::NAN, f32::NAN);
        let c = s.cue(&A);
        assert!(c.left.is_finite() && c.right.is_finite() && c.delay_left.is_finite() && c.open.is_finite());
        s.effects.insert(A, Effects { gain: f32::NAN, ..Effects::NONE });
        assert!(s.cue(&A).left.is_finite());
    }

    fn render(r: &mut Renderer, frame: &[i16; FRAME], cue: Cue) -> [i32; FRAME * 2] {
        let mut mix = [0; FRAME * 2];
        r.mix(frame, cue, 1.0, &mut mix, &mut [0.0; FRAME]);
        mix
    }

    fn tone(hz: f32) -> [i16; FRAME] {
        std::array::from_fn(|i| ((i as f32 * hz * std::f32::consts::TAU / ENGINE_RATE as f32).sin() * 8000.0) as i16)
    }

    #[test]
    fn effects_colour_a_voice_wherever_it_is() {
        let lows = Block::Filter { kind: FilterKind::LowPass, hz: 300.0, q: 0.7, gain_db: 0.0 };
        let fx = Effects { gain: 9.0, room: 0.5, ..Effects::chain(&[lows]) };
        let mut s = Scene::new(2.0, 20.0);
        s.effects.insert(A, fx);
        let c = s.cue(&A);
        assert_eq!((c.left, c.right, c.fx.room, c.flat()), (1.5, 1.5, 0.5, false), "a lobby voice, coloured");
        let mut send = [0.0; FRAME];
        let mut r = Renderer::default();
        assert!(r.flat());
        r.mix(&tone(200.0), c, 1.0, &mut [0; FRAME * 2], &mut send);
        assert!(!r.flat() && send.iter().any(|s| s.abs() > 1000.0));
    }

    #[test]
    fn echoes_outlast_the_voice_and_then_stop() {
        let fx = Effects::chain(&[Block::Delay { time_ms: 100.0, feedback: 0.5, mix: 1.0 }]);
        let mut s = Scene::new(2.0, 20.0);
        s.effects.insert(A, fx);
        let cue = s.cue(&A);
        let mut r = Renderer::default();
        r.mix(&tone(440.0), cue, 1.0, &mut [0; FRAME * 2], &mut [0.0; FRAME]);
        let mut heard = 0;
        let fed = (1..2000)
            .take_while(|_| {
                let mix = render(&mut r, &[0; FRAME], cue);
                heard += mix.iter().any(|s| s.abs() > 500) as usize;
                // The first echo is five frames away, and the line must not be let go before it.
                r.ringing() || heard == 0
            })
            .count();
        assert!(heard >= 3 && fed < 1000, "{heard} {fed}");
    }

    #[test]
    fn a_change_made_in_silence_has_arrived_by_the_next_word() {
        let coloured = |hz| {
            let low = Block::Filter { kind: FilterKind::LowPass, hz, q: 0.7, gain_db: 0.0 };
            Cue { fx: Effects { glide_ms: 200.0, ..Effects::chain(&[low]) }, ..Cue::FLAT }
        };
        let mut moved = Renderer::default();
        render(&mut moved, &tone(3000.0), coloured(200.0));
        for _ in 0..200 {
            render(&mut moved, &[0; FRAME], coloured(8000.0));
        }
        let mut fresh = Renderer::default();
        render(&mut fresh, &[0; FRAME], coloured(8000.0));
        let (a, b) = (render(&mut moved, &tone(3000.0), coloured(8000.0)), render(&mut fresh, &tone(3000.0), coloured(8000.0)));
        let level = |m: &[i32; FRAME * 2]| m[FRAME..].iter().map(|s| (*s as i64).abs()).sum::<i64>();
        assert!(level(&a).abs_diff(level(&b)) < level(&b) as u64 / 10);
    }

    #[test]
    fn a_cue_glides_to_where_it_is_asked() {
        let mut r = Renderer::default();
        let flat = [8000i16; FRAME];
        render(&mut r, &flat, Cue::FLAT);
        let slow = Cue { left: 0.0, right: 0.0, fx: Effects { glide_ms: 500.0, ..Effects::NONE }, ..Cue::FLAT };
        let mix = render(&mut r, &flat, slow);
        assert!(mix[FRAME * 2 - 2] > 7000, "barely started");
        for _ in 0..300 {
            render(&mut r, &flat, slow);
        }
        assert_eq!(render(&mut r, &flat, slow)[0], 0);
    }

    #[test]
    fn a_flat_cue_passes_the_voice_untouched() {
        let frame = tone(440.0);
        let mix = render(&mut Renderer::default(), &frame, Cue::FLAT);
        assert!(mix.chunks_exact(2).zip(frame).all(|(lr, s)| lr == [s as i32, s as i32]));
    }

    #[test]
    fn the_far_ear_hears_it_later_across_frames() {
        let frame = tone(440.0);
        let cue = Cue { delay_left: 20.0, ..Cue::FLAT };
        let mut r = Renderer::default();
        render(&mut r, &frame, cue);
        let second = render(&mut r, &frame, cue);
        assert_eq!(second[0], frame[FRAME - 20] as i32, "the end of the last frame");
        assert_eq!(second[40], frame[0] as i32);
        assert_eq!(second[41], frame[20] as i32, "the near ear is on time");
    }

    #[test]
    fn spatial_muffling_takes_the_highs_and_leaves_the_lows() {
        let walled = Cue { open: pole(700.0), ..Cue::FLAT };
        let peak = |hz: f32| {
            let mut r = Renderer::default();
            render(&mut r, &tone(hz), walled);
            render(&mut r, &tone(hz), walled).iter().map(|s| s.unsigned_abs()).max().unwrap()
        };
        let (low, high) = (peak(200.0), peak(6000.0));
        assert!(low > 3000 && high < low / 8, "{low} {high}");
    }

    #[test]
    fn a_peer_out_of_earshot_gets_the_pause_stream() {
        let mut ear = Ear::default();
        let near = scene([1.0, 0.0, 0.0]);
        let gone = scene([100.0, 0.0, 0.0]);
        assert!(ear.listens(Some(&near), &A));
        assert!((0..500).all(|_| ear.due(false)));
        assert!(!ear.listens(Some(&gone), &A));
        let sent = (0..500).filter(|_| ear.due(false)).count();
        assert!((100..=130).contains(&sent), "a two-second tail, then a beat: {sent}");
        assert!(ear.listens(None, &A), "no scene: everyone hears");
        assert!(ear.due(false));
    }

    #[test]
    fn a_sudden_move_slides_rather_than_steps() {
        let flat = [8000i16; FRAME];
        let mut r = Renderer::default();
        render(&mut r, &flat, Cue::FLAT);
        let gone = Cue { fx: Effects { glide_ms: 0.0, ..Effects::NONE }, ..Cue::SILENT };
        let mix = render(&mut r, &flat, gone);
        let step = mix.chunks_exact(2).map(|lr| lr[0]).collect::<Vec<_>>().windows(2).map(|w| (w[0] - w[1]).abs()).max().unwrap();
        assert!(step <= 10, "{step}");
        assert_eq!(mix[FRAME * 2 - 2], 0);
    }
}

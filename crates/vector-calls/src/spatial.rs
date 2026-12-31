//! Voices placed in a space: how loud, from which side and how muffled each one reaches a
//! listener, and who is near enough to be sent anything. Whoever owns the space supplies the
//! positions; nothing here knows whether that is a game or a room.

use crate::effects::{pole, Chain, Effects};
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
    /// Somewhere in it. `occlusion` is how much stands between us, 0 open air to 1 a solid
    /// bulkhead; `reach` stretches the range for a voice that carries, 1.0 for speech.
    At { position: [f32; 3], occlusion: f32, reach: f32 },
    /// Heard as it was sent, wherever anyone stands: a radio, a lobby.
    Everywhere,
    /// Not heard, and not sent to.
    Nowhere,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub listener: Listener,
    /// Full volume within this distance.
    pub near: f32,
    /// Silent from this distance on.
    pub far: f32,
    /// How far our own voice carries, as a [`Spot::At`] `reach`.
    pub my_reach: f32,
    /// Anyone without a spot.
    pub unplaced: Spot,
    pub spots: HashMap<Key, Spot>,
    /// Voices coloured beyond what their place does, wherever they are.
    pub effects: HashMap<Key, Effects>,
    /// The size of the room round us, for voices that echo: 0 a cabin, 1 a cavern.
    pub room: f32,
}

/// A voice starts being sent a little before it would be heard, and stops a little further
/// out, so it is already flowing when it fades in and doesn't flap at the edge.
const ENTER: f32 = 1.1;
const LEAVE: f32 = 1.25;
/// The far ear's share of a voice hard to one side: never nothing, as round a real head.
const SHADOW: f32 = 0.75;
/// The far ear's delay at most, in samples: about 0.66 ms.
const MAX_DELAY: f32 = ENGINE_RATE as f32 * 0.00066;
/// Low-pass cutoffs: open (no filtering), and through a solid obstacle or a full muffle.
const OPEN_HZ: f32 = 18_000.0;
const SOLID_HZ: f32 = 700.0;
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
    pitch: f32,
    radio: f32,
    wobble: f32,
    echo: f32,
}

impl Cue {
    pub const FLAT: Cue = Cue { left: 1.0, right: 1.0, delay_left: 0.0, delay_right: 0.0, open: 1.0, pitch: 1.0, radio: 0.0, wobble: 0.0, echo: 0.0 };
    pub const SILENT: Cue = Cue { left: 0.0, right: 0.0, ..Cue::FLAT };

    fn colours(&self) -> (f32, f32, f32) {
        (self.pitch, self.radio, self.wobble)
    }

    /// Coloured by `fx`, with its highs cut to `hz`.
    fn coloured(self, fx: Effects, hz: f32) -> Cue {
        let hz = hz * (SOLID_HZ / OPEN_HZ).powf(fx.muffle);
        let open = if hz >= OPEN_HZ { 1.0 } else { pole(hz.max(FLOOR_HZ)) };
        Cue { left: self.left * fx.gain, right: self.right * fx.gain, open, pitch: fx.pitch, radio: fx.radio, wobble: fx.wobble, echo: fx.echo, ..self }
    }

    fn silent(&self) -> bool {
        self.left <= 0.0 && self.right <= 0.0
    }
}

impl Scene {
    pub fn new(near: f32, far: f32) -> Self {
        Self { listener: Listener::default(), near, far, my_reach: 1.0, unplaced: Spot::Everywhere, spots: HashMap::new(), effects: HashMap::new(), room: 0.5 }
    }

    fn spot(&self, key: &Key) -> Spot {
        self.spots.get(key).copied().unwrap_or(self.unplaced)
    }

    /// Positions come from outside, so anything not finite reaches nobody.
    fn range(&self, reach: f32) -> Option<(f32, f32)> {
        let (near, far) = (self.near.max(0.0) * reach, self.far * reach);
        (near.is_finite() && far.is_finite() && far > near).then_some((near, far))
    }

    pub fn cue(&self, key: &Key) -> Cue {
        let fx = self.effects.get(key).map_or_else(Effects::default, |fx| fx.clamped());
        let (position, occlusion, reach) = match self.spot(key) {
            Spot::Everywhere => return Cue::FLAT.coloured(fx, OPEN_HZ),
            Spot::Nowhere => return Cue::SILENT,
            Spot::At { position, occlusion, reach } => (position, occlusion, reach),
        };
        let rel = sub(position, self.listener.position);
        let d = dot(rel, rel).sqrt();
        let Some((near, far)) = self.range(reach) else { return Cue::SILENT };
        if !d.is_finite() || d >= far {
            return Cue::SILENT;
        }
        let occlusion = if occlusion.is_finite() { occlusion.clamp(0.0, 1.0) } else { 1.0 };
        let t = ((d - near) / (far - near)).clamp(0.0, 1.0);
        let gain = (1.0 - t) * (1.0 - t) * (1.0 - 0.5 * occlusion);

        let forward = unit(self.listener.forward);
        let right = unit(cross(forward, self.listener.up));
        // Someone at our shoulder is all round us: direction comes in as they step away.
        let apart = if near > 0.0 { (d / (0.5 * near)).min(1.0) } else { 1.0 };
        let dir = if d > 1e-6 { [rel[0] / d, rel[1] / d, rel[2] / d] } else { [0.0; 3] };
        let pan = (dot(dir, right) * apart).clamp(-1.0, 1.0);
        let behind = (-dot(dir, forward) * apart).clamp(0.0, 1.0);

        let hz = OPEN_HZ * (SOLID_HZ / OPEN_HZ).powf(occlusion) * (1.0 - 0.6 * behind) * (1.0 - 0.5 * t);
        let placed = Cue {
            left: gain * (1.0 - SHADOW * pan.max(0.0)),
            right: gain * (1.0 - SHADOW * (-pan).max(0.0)),
            delay_left: MAX_DELAY * pan.max(0.0),
            delay_right: MAX_DELAY * (-pan).max(0.0),
            ..Cue::FLAT
        };
        placed.coloured(fx, hz)
    }

    /// Whether our voice goes to them. `was` is the last answer, for the hysteresis.
    /// What muffles a voice is left to whoever hears it: a wall may open any moment.
    pub fn in_earshot(&self, key: &Key, was: bool) -> bool {
        match self.spot(key) {
            Spot::Everywhere => true,
            Spot::Nowhere => false,
            Spot::At { position, .. } => {
                let rel = sub(position, self.listener.position);
                let Some((_, far)) = self.range(self.my_reach) else { return false };
                dot(rel, rel).sqrt() <= far * if was { LEAVE } else { ENTER }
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

/// One voice's effects, filter and delay line, kept between frames.
pub struct Renderer {
    last: Option<(Cue, f32)>,
    low: [f32; 2],
    buf: [f32; HISTORY + FRAME],
    chain: Chain,
}

impl Default for Renderer {
    fn default() -> Self {
        Self { last: None, low: [0.0; 2], buf: [0.0; HISTORY + FRAME], chain: Chain::default() }
    }
}

impl Renderer {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Whether the last frame came out as sent, so the next may skip this altogether.
    pub fn flat(&self) -> bool {
        self.last.is_none_or(|(cue, _)| cue == Cue::FLAT)
    }

    /// Adds one mono frame to an interleaved stereo mix, and its share of echo to `send`,
    /// sliding from the last frame's cue to this one so a moving voice doesn't click.
    pub fn mix(&mut self, mono: &[i16; FRAME], cue: Cue, volume: f32, mix: &mut [i32; FRAME * 2], send: &mut [f32; FRAME]) {
        let scaled = |(c, v): (Cue, f32)| Cue { left: c.left * v, right: c.right * v, ..c };
        let to = scaled((cue, volume));
        let from = self.last.replace((cue, volume)).map_or(to, scaled);
        if from.silent() && to.silent() {
            self.reset();
            self.last = Some((cue, volume));
            return;
        }
        let step = 1.0 / FRAME as f32;
        for (dst, s) in self.buf[HISTORY..].iter_mut().zip(mono) {
            *dst = *s as f32;
        }
        self.chain.run(&mut self.buf[HISTORY..], from.colours(), to.colours());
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
        if from.echo > 0.0 || to.echo > 0.0 {
            let (a, b) = (from.echo * (from.left + from.right) * 0.5, to.echo * (to.left + to.right) * 0.5);
            for (i, (dst, s)) in send.iter_mut().zip(&self.buf[HISTORY..]).enumerate() {
                *dst += s * (a + (b - a) * ((i + 1) as f32 * step));
            }
        }
        self.ear(mix, 0, (from.left, to.left), (from.delay_left, to.delay_left));
        self.ear(mix, 1, (from.right, to.right), (from.delay_right, to.delay_right));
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

    const A: Key = [1; 32];

    fn scene(position: [f32; 3]) -> Scene {
        placed(position, 0.0, 1.0)
    }

    fn placed(position: [f32; 3], occlusion: f32, reach: f32) -> Scene {
        let mut s = Scene::new(2.0, 20.0);
        s.spots.insert(A, Spot::At { position, occlusion, reach });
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
        assert!(placed([0.0, 0.0, -25.0], 0.0, 2.0).cue(&A).left > 0.0, "a voice that carries");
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
    fn walls_and_backs_muffle_and_open_air_ahead_does_not() {
        let ahead = scene([0.0, 0.0, -1.5]).cue(&A);
        assert_eq!(ahead.open, 1.0);
        let behind = scene([0.0, 0.0, 1.5]).cue(&A);
        let walled = placed([0.0, 0.0, -1.5], 1.0, 1.0).cue(&A);
        assert!(behind.open < 1.0 && walled.open < behind.open);
        assert!(walled.left < ahead.left);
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
        let mut s = scene([1.0, 0.0, 0.0]);
        s.far = f32::NAN;
        assert_eq!(s.cue(&A), Cue::SILENT);
        s.far = 20.0;
        s.listener.forward = [f32::NAN; 3];
        let c = s.cue(&A);
        assert!(c.left.is_finite() && c.right.is_finite() && c.delay_left.is_finite() && c.open.is_finite());
        s.effects.insert(A, Effects { gain: f32::NAN, muffle: f32::NAN, ..Effects::default() });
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
        let fx = Effects { gain: 9.0, muffle: 1.0, pitch: 0.7, echo: 0.5, ..Effects::default() };
        let mut s = Scene::new(2.0, 20.0);
        s.effects.insert(A, fx);
        let c = s.cue(&A);
        assert_eq!((c.left, c.right, c.pitch, c.echo), (1.5, 1.5, 0.7, 0.5), "a lobby voice, coloured");
        assert!(c.open < 0.2);
        let mut send = [0.0; FRAME];
        let mut r = Renderer::default();
        assert!(r.flat());
        r.mix(&tone(200.0), c, 1.0, &mut [0; FRAME * 2], &mut send);
        assert!(!r.flat() && send.iter().any(|s| s.abs() > 1000.0));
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
    fn muffling_takes_the_highs_and_leaves_the_lows() {
        let walled = placed([0.0, 0.0, -1.0], 1.0, 1.0).cue(&A);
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
        let mix = render(&mut r, &flat, Cue::SILENT);
        let step = mix.chunks_exact(2).map(|lr| lr[0]).collect::<Vec<_>>().windows(2).map(|w| (w[0] - w[1]).abs()).max().unwrap();
        assert!(step <= 10, "{step}");
        assert_eq!(mix[FRAME * 2 - 2], 0);
    }
}

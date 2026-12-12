//! Damped springs on the frame clock: four sub-steps a frame, a frame counted as at most 1/30 s,
//! so a slow frame slows the motion rather than throwing it.

use std::time::Duration;
use web_time::Instant;

#[derive(Clone, Copy, Debug)]
pub struct Spring {
    pub x: f32,
    pub v: f32,
    pub t: f32,
    k: f32,
    c: f32,
}

impl Spring {
    /// At rest on `x`, with stiffness `k` and damping `c`.
    pub const fn new(x: f32, k: f32, c: f32) -> Self {
        Spring { x, v: 0., t: x, k, c }
    }

    pub fn tune(&mut self, k: f32, c: f32) {
        self.k = k;
        self.c = c;
    }

    pub fn snap(&mut self, x: f32) {
        self.x = x;
        self.t = x;
        self.v = 0.;
    }

    fn step(&mut self, dt: f32) {
        let a = -self.k * (self.x - self.t) - self.c * self.v;
        self.v += a * dt;
        self.x += self.v * dt;
    }

    /// Within `eps` of its target and barely moving: put it there.
    fn settle(&mut self, eps: f32) -> bool {
        let rest = (self.x - self.t).abs() < eps && self.v.abs() < eps * 10.;
        if rest {
            self.snap(self.t);
        }
        rest
    }
}

const SUBSTEPS: u32 = 4;
const LONGEST_FRAME: f32 = 1. / 30.;
/// Unpainted this long, it was off screen: it lands where it was going instead of resuming.
const AWAY: Duration = Duration::from_millis(250);

/// A highlight that slides from box to box behind text. Its two edges are separate springs,
/// the one facing the move quick and the other slow, so it stretches in flight and settles
/// to the box's width; on a new line it opens from the box's start instead of sliding across.
#[derive(Debug)]
pub struct Glide {
    l: Spring,
    r: Spring,
    y: Spring,
    o: Spring,
    /// The line it last landed on.
    line: Option<f32>,
    aim: Option<[f32; 3]>,
    /// Font size of the text under it, which its height and corners follow.
    pub em: f32,
    painted: Option<Instant>,
}

const LEAD: (f32, f32) = (520., 40.);
const TRAIL: (f32, f32) = (210., 26.);

impl Default for Glide {
    fn default() -> Self {
        Glide {
            l: Spring::new(0., LEAD.0, LEAD.1),
            r: Spring::new(0., LEAD.0, LEAD.1),
            y: Spring::new(0., 600., 48.),
            o: Spring::new(0., 300., 30.),
            line: None,
            aim: None,
            em: 15.,
            painted: None,
        }
    }
}

impl Glide {
    /// Heads for the box `left..right` whose top is `top` (in the text's own pixels), or fades
    /// out on `None`.
    pub fn aim(&mut self, to: Option<[f32; 3]>) {
        let same = match (to, self.aim) {
            (Some(a), Some(b)) => a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.25),
            (None, None) => true,
            _ => false,
        };
        if same {
            return;
        }
        self.aim = to;
        let Some([left, right, top]) = to else {
            self.o.t = 0.;
            self.line = None;
            return;
        };
        self.o.t = 1.;
        let rightward = left >= self.l.t;
        if self.line.is_none_or(|l| (top - l).abs() > 2.) || self.o.x < 0.05 {
            self.l.snap(left);
            self.r.x = left;
            self.r.v = 0.;
            self.y.snap(top);
        }
        self.line = Some(top);
        let (lead, trail) = if rightward { (&mut self.r, &mut self.l) } else { (&mut self.l, &mut self.r) };
        lead.tune(LEAD.0, LEAD.1);
        trail.tune(TRAIL.0, TRAIL.1);
        self.l.t = left;
        self.r.t = right;
        self.y.t = top;
    }

    /// Steps to `now`; true while it still moves.
    pub fn advance(&mut self, now: Instant) -> bool {
        let gap = self.painted.map(|p| now.saturating_duration_since(p));
        self.painted = Some(now);
        let springs = [&mut self.l, &mut self.r, &mut self.y, &mut self.o];
        match gap {
            None => {}
            Some(g) if g > AWAY => springs.into_iter().for_each(|s| s.snap(s.t)),
            Some(g) => {
                let dt = g.as_secs_f32().min(LONGEST_FRAME) / SUBSTEPS as f32;
                for s in springs {
                    for _ in 0..SUBSTEPS {
                        s.step(dt);
                    }
                }
            }
        }
        !self.resting()
    }

    fn resting(&mut self) -> bool {
        let still = [self.l.settle(0.05), self.r.settle(0.05), self.y.settle(0.05), self.o.settle(0.002)];
        still.iter().all(|&s| s)
    }

    /// Whether it wants frames: still moving and painted lately (a closed view never asks).
    pub fn moving(&self) -> bool {
        let springs = [self.l, self.r, self.y, self.o];
        self.painted.is_some_and(|p| p.elapsed() < AWAY) && springs.iter().any(|s| s.x != s.t || s.v != 0.)
    }

    /// 0 hidden to 1 shown.
    pub fn shown(&self) -> f32 {
        self.o.x.clamp(0., 1.)
    }

    /// Left, top and width, in the text's own pixels.
    pub fn rect(&self) -> (f32, f32, f32) {
        (self.l.x, self.y.x, (self.r.x - self.l.x).max(0.))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(g: &mut Glide, t0: Instant, frames: u32) -> Instant {
        let mut t = t0;
        for _ in 0..frames {
            t += Duration::from_micros(8_333);
            g.advance(t);
        }
        t
    }

    #[test]
    fn it_stretches_in_flight_and_lands_on_the_box() {
        let mut g = Glide::default();
        let t = Instant::now();
        g.aim(Some([0., 40., 0.]));
        g.advance(t);
        let t = run(&mut g, t, 120);
        assert!((g.rect().2 - 40.).abs() < 0.1 && g.shown() > 0.99);
        g.aim(Some([100., 140., 0.]));
        let mut widest: f32 = 0.;
        let mut t = t;
        for _ in 0..120 {
            t = run(&mut g, t, 1);
            widest = widest.max(g.rect().2);
        }
        assert!(widest > 60., "the slow edge lags, so it stretches: {widest}");
        let (x, _, w) = g.rect();
        assert!((x - 100.).abs() < 0.1 && (w - 40.).abs() < 0.1);
        assert!(!g.advance(t + Duration::from_millis(8)));
    }

    #[test]
    fn a_new_line_opens_from_the_box_start() {
        let mut g = Glide::default();
        let t = Instant::now();
        g.aim(Some([200., 240., 0.]));
        g.advance(t);
        let t = run(&mut g, t, 120);
        g.aim(Some([0., 30., 22.]));
        assert_eq!(g.rect(), (0., 22., 0.));
        run(&mut g, t, 1);
        assert!(g.rect().0.abs() < 0.5, "no slide back across the line");
    }

    #[test]
    fn a_view_left_unpainted_lands_where_it_was_going() {
        let mut g = Glide::default();
        let t = Instant::now();
        g.aim(Some([0., 40., 0.]));
        g.advance(t);
        g.aim(Some([100., 140., 0.]));
        g.advance(t + Duration::from_secs(1));
        assert_eq!(g.rect(), (100., 0., 40.));
    }
}

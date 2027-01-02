//! The drawn controller as a solid: every part a distance field, meshed into a scene for the 3D
//! engine. A unit is about 5 cm; x runs right, y up its face, z out of it.

use std::sync::LazyLock;

use glam::{Vec2, Vec3, vec2, vec3};
use rayon::prelude::*;

use crate::model3d::scene::{Image, Material, Mesh, Node, Prim, Scene, TexRef, Wrap};

type Field = Box<dyn Fn(Vec3) -> f32 + Send + Sync>;

/// Parts that move or light on their own, in node order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Piece {
    Body,
    /// A pad's glossy panel between the bumpers, a handheld's trackpads.
    Trim,
    Rings,
    StickLeft,
    StickRight,
    Cross,
    South,
    East,
    West,
    North,
    BumperLeft,
    BumperRight,
    TriggerLeft,
    TriggerRight,
    View,
    Menu,
    /// The middle button, or a handheld's screen.
    Guide,
    /// On the pads that have one, so it comes last.
    Share,
}

pub const PIECES: usize = Piece::Share as usize + 1;

/// The body a controller is drawn with, and where it puts its controls.
#[derive(Clone, Copy)]
pub struct Layout {
    /// A slab with a screen between the controls, rather than a pad with two grips.
    pub handheld: bool,
    /// The controls' size next to a pad's.
    pub size: f32,
    pub sticks: [Vec2; 2],
    pub cross: Vec2,
    pub face: Vec2,
    pub small: Vec2,
    pub guide: Vec2,
    pub share: Option<Vec2>,
}

pub const OFFSET: Layout = Layout {
    handheld: false,
    size: 1.,
    sticks: [vec2(-0.742, 0.115), vec2(0.379, -0.345)],
    cross: vec2(-0.379, -0.345),
    face: vec2(0.742, 0.095),
    small: vec2(0.208, 0.112),
    guide: vec2(0., 0.445),
    share: None,
};
pub const LEVEL: Layout = Layout { sticks: [vec2(-0.379, -0.345), vec2(0.379, -0.345)], cross: vec2(-0.742, 0.115), ..OFFSET };
pub const HANDHELD: Layout = Layout {
    handheld: true,
    size: 0.66,
    sticks: [vec2(-1.01, 0.20), vec2(1.01, 0.20)],
    cross: vec2(-1.36, 0.22),
    face: vec2(1.37, 0.22),
    small: vec2(0.90, 0.46),
    guide: vec2(0., 0.),
    share: None,
};
/// Where a pad's Share button goes.
pub const SHARE_AT: Vec2 = vec2(0., 0.006);

/// Sizes that differ between a pad and a handheld, which draws its own at `Layout::size`.
#[derive(Clone, Copy)]
struct Sizes {
    /// From the middle of the face buttons to each.
    spread: f32,
    cap: f32,
    /// A stick's well.
    well: f32,
    dish: f32,
}

const PAD: Sizes = Sizes { spread: 0.199, cap: 0.087, well: 0.200, dish: 0.214 };
const HAND: Sizes = Sizes { spread: 0.180, cap: 0.102, well: 0.250, dish: 0.235 };
const GUIDE: f32 = 0.104;

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.) / k;
    a.min(b) - h * h * k * 0.25
}

fn smax(a: f32, b: f32, k: f32) -> f32 {
    -smin(-a, -b, k)
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn round_box(p: Vec3, half: Vec3, r: f32) -> f32 {
    let q = p.abs() - half + r;
    q.max(Vec3::ZERO).length() + q.max_element().min(0.) - r
}

fn round_rect(p: Vec2, half: Vec2, r: f32) -> f32 {
    let q = p.abs() - half + r;
    q.max(Vec2::ZERO).length() + q.max_element().min(0.) - r
}

fn segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let (pa, ba) = (p - a, b - a);
    (pa - ba * (pa.dot(ba) / ba.length_squared()).clamp(0., 1.)).length()
}

/// Distances to a drawn line, kept on a grid and read back smoothly.
struct Traced {
    lo: Vec2,
    n: [usize; 2],
    d: Vec<f32>,
}

impl Traced {
    const CELL: f32 = 0.035;

    /// The shape inside `half` and its mirror image, a curve run through the points.
    fn new(half: &[Vec2]) -> Self {
        let ring: Vec<Vec2> = half.iter().copied().chain(half.iter().rev().filter(|p| p.x > 0.).map(|p| vec2(-p.x, p.y))).collect();
        let n = ring.len();
        let mut line = Vec::with_capacity(n * 8);
        for i in 0..n {
            let [a, b, c, d] = [n - 1, 0, 1, 2].map(|k| ring[(i + k) % n]);
            for t in (0..8).map(|t| t as f32 / 8.) {
                line.push(0.5 * (2. * b + (c - a) * t + (2. * a - 5. * b + 4. * c - d) * t * t + (3. * b - a - 3. * c + d) * t * t * t));
            }
        }
        let lo = vec2(-0.2, -2.0);
        let n = [((2.2 - lo.x) / Self::CELL) as usize, ((1.4 - lo.y) / Self::CELL) as usize];
        let d = (0..n[0] * n[1])
            .map(|i| {
                let p = lo + vec2((i % n[0]) as f32, (i / n[0]) as f32) * Self::CELL;
                let (mut near, mut inside) = (f32::MAX, false);
                for k in 0..line.len() {
                    let (a, b) = (line[k], line[(k + 1) % line.len()]);
                    near = near.min(segment(p, a, b));
                    if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                        inside = !inside;
                    }
                }
                if inside { -near } else { near }
            })
            .collect();
        Self { lo, n, d }
    }

    fn at(&self, p: Vec2) -> f32 {
        let q = (vec2(p.x.abs(), p.y) - self.lo) / Self::CELL;
        let q = q.clamp(Vec2::ONE, vec2(self.n[0] as f32 - 3.01, self.n[1] as f32 - 3.01));
        let (i, f) = (q.floor(), q.fract());
        let weigh = |t: f32| {
            let (a, b) = (1. - t, t * t);
            [a * a * a / 6., (3. * b * t - 6. * b + 4.) / 6., (3. * t + 3. * b - 3. * b * t + 1.) / 6., b * t / 6.]
        };
        let (wx, wy) = (weigh(f.x), weigh(f.y));
        let mut sum = 0.;
        for (j, wy) in wy.iter().enumerate() {
            let row = (i.y as usize + j - 1) * self.n[0] + i.x as usize - 1;
            sum += wy * wx.iter().zip(&self.d[row..]).map(|(w, d)| w * d).sum::<f32>();
        }
        sum
    }
}

/// A pad's outline as if its grips had no gap between them.
static OUTER: LazyLock<Traced> = LazyLock::new(|| {
    Traced::new(&[
        vec2(0., 0.660),
        vec2(0.20, 0.660),
        vec2(0.38, 0.663),
        vec2(0.47, 0.700),
        vec2(0.58, 0.728),
        vec2(0.71, 0.712),
        vec2(0.86, 0.635),
        vec2(0.99, 0.530),
        vec2(1.09, 0.380),
        vec2(1.16, 0.180),
        vec2(1.255, -0.080),
        vec2(1.355, -0.360),
        vec2(1.44, -0.640),
        vec2(1.478, -0.880),
        vec2(1.455, -1.085),
        vec2(1.365, -1.235),
        vec2(1.215, -1.300),
        vec2(1.02, -1.305),
        vec2(0.75, -1.305),
        vec2(0.35, -1.305),
        vec2(0., -1.305),
    ])
});

/// That gap, turned inside out.
static GAP: LazyLock<Traced> = LazyLock::new(|| {
    Traced::new(&[
        vec2(0., 1.9),
        vec2(1., 1.9),
        vec2(2.1, 1.9),
        vec2(2.1, 0.),
        vec2(2.1, -1.9),
        vec2(1.80, -1.86),
        vec2(1.45, -1.55),
        vec2(1.12, -1.245),
        vec2(0.86, -1.005),
        vec2(0.70, -0.845),
        vec2(0.60, -0.765),
        vec2(0.47, -0.735),
        vec2(0.25, -0.728),
        vec2(0., -0.728),
    ])
});

/// Where a pad's matte shell stops, from its middle out: under the panel, then along the bumper.
const EDGE: [Vec2; 10] = [
    vec2(-0.5, 0.292),
    vec2(0.275, 0.292),
    vec2(0.475, 0.500),
    vec2(0.545, 0.562),
    vec2(0.620, 0.575),
    vec2(0.750, 0.552),
    vec2(0.870, 0.495),
    vec2(0.980, 0.415),
    vec2(1.090, 0.290),
    vec2(1.60, -0.30),
];

/// Above that edge, how far; below it negative.
fn past_edge(p: Vec2) -> f32 {
    let p = vec2(p.x.abs(), p.y);
    let near = EDGE.windows(2).map(|w| segment(p, w[0], w[1])).fold(f32::MAX, f32::min);
    let i = EDGE.windows(2).position(|w| p.x < w[1].x).unwrap_or(EDGE.len() - 2);
    let (a, b) = (EDGE[i], EDGE[i + 1]);
    if p.y > a.y + (b.y - a.y) * (p.x - a.x) / (b.x - a.x) { near } else { -near }
}

/// Past the slit between the panel and a bumper.
fn past_slit(p: Vec2) -> f32 {
    (p.x.abs() - 0.452 + (p.y - 0.5) * 0.32) * 0.95
}

/// How far in front of a pad's middle: its grips swing back on their way down, and its face falls
/// away to the sides and top.
fn depth(p: Vec3) -> f32 {
    let down = (-0.10 - p.y).max(0.);
    p.z + 0.07 * p.x * p.x + 0.46 * down * down / (0.45 + down) + 0.12 * (p.y - 0.30).max(0.).powi(2)
}

/// How far back a pad's bumpers reach, and where its triggers begin.
const REAR: f32 = -0.172;
/// What a pad's trigger turns about, out from the middle.
const HINGE: Vec3 = vec3(0.78, 0.50, -0.20);

/// Across a pad's trigger, seen from behind: the notch it fills in the shell's shoulder.
fn notch(x: f32, y: f32, k: f32) -> f32 {
    smax(smax(0.615 - x, 0.390 - 0.10 * (0.84 - x).max(0.) - y, k), x - 1.015, 0.09)
}

/// The solid everything else is cut into or set on. Both halves mirror each other.
#[derive(Clone, Copy)]
struct Shell {
    handheld: bool,
}

impl Shell {
    fn outline(self, p: Vec2) -> f32 {
        if self.handheld { round_rect(vec2(p.x.abs(), p.y), vec2(1.62, 0.66), 0.36) } else { OUTER.at(p) }
    }

    /// Before anything is cut into it.
    fn hull(self, p: Vec3) -> f32 {
        // Rounded over at its edge, `round` wide and `deep` high.
        let slab = |d: f32, z: f32, round: f32, deep: f32| {
            let k = round / deep;
            (vec2((d + round).max(0.), z * k).length() - round) / k.max(1.)
        };
        // Straight down its side, then rounded over by `r`.
        let block = |d: f32, z: f32, r: f32, deep: f32| {
            let q = vec2(d + r, z.abs() - deep + r);
            q.max(Vec2::ZERO).length() + q.max_element().min(0.) - r
        };
        if self.handheld {
            let rim = self.outline(p.truncate());
            if p.z > 0. {
                return slab(rim, p.z, 0.20, 0.15);
            }
            // Thin behind its screen, swelling into a grip at each end, wider towards the bottom.
            let from = 1.12 - 0.22 * smoothstep(-0.15, -0.66, p.y);
            let grip = smoothstep(from, from + 0.27, p.x.abs());
            let deep = 0.105 + 0.175 * grip;
            let (flat, full) = (block(rim, p.z, 0.05, deep), slab(rim, p.z, 0.24, deep));
            return (flat + (full - flat) * grip) * 0.85;
        }
        let at = p.truncate();
        let z = depth(p);
        let grip = smoothstep(-0.45, -1.15, p.y);
        // Fuller behind than in front: where a hand closes round it, and up top, where the triggers sit.
        let top = smoothstep(-0.45, 0.10, p.y);
        let deep = if z > 0. { 0.27 - 0.02 * grip } else { 0.30 + 0.14 * smoothstep(-0.20, -0.90, p.y) + 0.15 * top };
        // Broad down the sides, crisper along the top, where the panel stays flat to its edge.
        let round = 0.34 - 0.08 * grip - 0.20 * smoothstep(0.10, 0.50, p.y);
        let rim = OUTER.at(at);
        let outer = slab(rim, z, round, deep);
        let outer = if z < 0. { outer + (block(rim, z, 0.15, deep) - outer) * top } else { outer };
        let inner = slab(GAP.at(at), z, 0.13 + 0.10 * grip, deep);
        smax(outer, inner, 0.10) * 0.85
    }

    /// The front face's height at a point.
    fn face(self, at: Vec2) -> f32 {
        let mut z = 0.3;
        for _ in 0..24 {
            z -= self.hull(at.extend(z));
        }
        z
    }

    /// The band a handheld's bumper takes along the shoulder.
    fn bumper(self, p: Vec3) -> f32 {
        let band = smax(smax(-(self.outline(p.truncate()) + 0.075), 1.06 - p.x.abs(), 0.05), 0.47 - p.y, 0.02);
        smax(band, split(p.x.abs()) - p.z, 0.02)
    }

    /// The notch behind that, which its trigger fills.
    fn hollow(self, p: Vec3) -> f32 {
        smax(smax(1.30 - p.x.abs(), 0.475 - p.y, 0.10), p.z - split(p.x.abs()), 0.02)
    }
}

/// Where a handheld's bumper ends and its trigger begins, on the way out along the shoulder.
fn split(x: f32) -> f32 {
    let slant = -0.040 - 0.18 * (1.62 - x);
    -0.030 + (slant + 0.030) * smoothstep(1.22, 1.32, x)
}

fn well(p: Vec3, at: Vec2, r: f32, floor: f32) -> f32 {
    ((p.truncate() - at).length() - r).max(floor - p.z)
}

fn cut(base: f32, tool: f32, k: f32) -> f32 {
    smax(base, -tool, k)
}

struct Part {
    piece: Piece,
    pivot: Vec3,
    lo: Vec3,
    hi: Vec3,
    cell: f32,
    material: usize,
    /// How far around the pivot the texture spans, for parts that carry one.
    span: f32,
    field: Field,
}

/// A control modelled around its pivot at a pad's size, set in place at the layout's.
fn control(piece: Piece, pivot: Vec3, size: f32, (lo, hi): (Vec3, Vec3), cell: f32, (material, span): (usize, f32), f: impl Fn(Vec3) -> f32 + Send + Sync + 'static) -> Part {
    Part {
        piece,
        pivot,
        lo: pivot + lo * size,
        hi: pivot + hi * size,
        cell: cell * size,
        material,
        span: span * size,
        field: Box::new(move |p| f((p - pivot) / size) * size),
    }
}

const SHELL: usize = 0;
const GLOSS: usize = 1;
const CAPS: usize = 2;
const METAL: usize = 3;
const LETTERS: usize = 4;
const MARK: usize = LETTERS + 4;
const SIGNS: usize = MARK + 1;
const LACQUER: usize = SIGNS + 3;

/// Each button's place around the cluster: south, east, west, north.
fn around(i: usize) -> Vec2 {
    [vec2(0., -1.), vec2(1., 0.), vec2(-1., 0.), vec2(0., 1.)][i]
}

const SCREEN: Vec2 = vec2(0.80, 0.51);

/// The two buttons behind each of a handheld's grips.
fn paddles(p: Vec2) -> f32 {
    let q = vec2(p.x.abs() - 1.228, (p.y + 0.045).abs() - 0.127);
    round_rect(q, vec2(0.135, 0.114), 0.035)
}

/// The middle of a handheld's top edge.
const TOP: Vec2 = vec2(0., -0.012);

/// Power, and the volume pair, along that edge.
fn top_keys(q: Vec2) -> f32 {
    [0.87, -0.81, -0.94].into_iter().map(|x| q.distance(vec2(x, 0.))).fold(1., f32::min) - 0.040
}

/// A trackpad's place under each stick, on a handheld.
const TRACK: Vec2 = vec2(1.09, -0.26);

fn handheld_parts(l: Layout) -> Vec<Part> {
    let shell = Shell { handheld: true };
    let (k, m) = (l.size, HAND);
    let sticks = l.sticks.map(|at| at.extend(shell.face(at)));
    let cross = l.cross.extend(shell.face(l.cross));
    let caps: [Vec3; 4] = std::array::from_fn(|i| {
        let at = l.face + around(i) * m.spread * k;
        at.extend(shell.face(at))
    });
    let small = [vec2(-l.small.x, l.small.y), l.small].map(|at| at.extend(shell.face(at)));
    let guide = l.guide.extend(shell.face(l.guide));
    let pill = |q: Vec3| segment(q.truncate(), vec2(-0.034, 0.), vec2(0.034, 0.)) - 0.031;
    let both = |lo: Vec3, hi: Vec3| (lo, hi);

    let body = move |p: Vec3| {
        let mut d = shell.hull(p);
        if d.abs() > 0.4 {
            return d;
        }
        if p.x.abs() > 1. && p.y > 0.4 {
            d = cut(d, (shell.bumper(p) - 0.012).max(-0.07 - d), 0.012);
            d = cut(d, shell.hollow(p) - 0.012, 0.014);
        }
        if p.z < 0. {
            let q = p.truncate();
            let grille = segment(vec2((q.x - 0.647).abs() % 0.107 - 0.0535, q.y + 0.20), vec2(0., -0.095), vec2(0., 0.095)) - 0.030;
            d = cut(d, grille.max((q.x - 0.647).abs() - 0.321).max(-0.030 - d), 0.008);
            d = cut(d, (paddles(q) - 0.012).max(-0.030 - d), 0.010);
            let screws = [vec2(1.02, 0.585), vec2(0.30, 0.50), vec2(1.10, -0.53), vec2(0.33, -0.56)];
            let screw = screws.iter().map(|&at| vec2(q.x.abs(), q.y).distance(at)).fold(1., f32::min) - 0.020;
            d = cut(d, screw.max(-0.016 - d), 0.006);
        }
        if p.y > 0.5 && p.x.abs() < 1.05 {
            // Along its top: the fan's outlet, power and volume, and the sockets.
            let q = vec2(p.x, p.z) - TOP;
            let fan = segment(vec2((q.x.abs() % 0.075) - 0.0375, q.y), vec2(0., -0.026), vec2(0., 0.026)) - 0.021;
            let fan = fan.max(q.x.abs() - 0.30);
            let usb = segment(q, vec2(0.545, 0.), vec2(0.615, 0.)) - 0.019;
            let jack = q.distance(vec2(-0.59, 0.)) - 0.022;
            d = cut(d, fan.min(usb).min(jack).max(-0.030 - d), 0.006);
            d = cut(d, (top_keys(q) - 0.011).max(-0.024 - d), 0.006);
        }
        for at in sticks {
            d = cut(d, well(p, at.truncate(), m.well * k, at.z - 0.17 * k), 0.05 * k);
        }
        d = cut(d, well(p, cross.truncate(), m.dish * k, cross.z - 0.045 * k), 0.05 * k);
        for at in caps {
            d = cut(d, well(p, at.truncate(), (m.cap + 0.019) * k, at.z - 0.06 * k), 0.024 * k);
        }
        for at in small {
            d = cut(d, (pill((p - at) / k) * k - 0.014).max(at.z - 0.05 - p.z), 0.012);
        }
        d = cut(d, round_rect(p.truncate(), SCREEN + 0.012, 0.05).max(guide.z - 0.04 - p.z), 0.012);
        let track = vec2(p.x.abs(), p.y) - TRACK;
        cut(d, round_rect(track, Vec2::splat(0.187), 0.045).max(guide.z - 0.03 - p.z), 0.012)
    };
    let (lo, hi) = (vec3(-1.68, -0.72, -0.34), vec3(1.68, 0.72, 0.2));
    let mut out = vec![
        Part { piece: Piece::Body, pivot: Vec3::ZERO, lo, hi, cell: 0.0105, material: SHELL, span: 1., field: Box::new(body) },
        Part {
            piece: Piece::Rings,
            pivot: Vec3::ZERO,
            lo: vec3(-1.3, -0.5, 0.02),
            hi: vec3(1.3, 0.6, 0.4),
            cell: 0.0085,
            material: METAL,
            span: 1.,
            field: Box::new(move |p| {
                let skin = shell.hull(p);
                let ring = |at: Vec2, r: f32, w: f32| vec2((p.truncate() - at).length() - r, skin + 0.006).length() - w;
                l.sticks.iter().map(|&at| ring(at, m.well * k, 0.013 * k)).fold(1., f32::min).max(-p.z)
            }),
        },
    ];
    out.push(Part {
        piece: Piece::Trim,
        pivot: Vec3::ZERO,
        lo: vec3(-1.3, -0.48, 0.05),
        hi: vec3(1.3, -0.05, 0.2),
        cell: 0.009,
        material: CAPS,
        span: 1.,
        field: Box::new(move |p| {
            let track = vec2(p.x.abs(), p.y) - TRACK;
            smax(round_rect(track, Vec2::splat(0.175), 0.04), (p.z - guide.z + 0.03).abs() - 0.024, 0.012)
        }),
    });
    out.push(Part {
        piece: Piece::Trim,
        pivot: Vec3::ZERO,
        lo: vec3(-1.40, -0.34, -0.32),
        hi: vec3(1.40, 0.24, -0.04),
        cell: 0.009,
        material: GLOSS,
        span: 1.,
        field: Box::new(move |p| smax(paddles(p.truncate()), (shell.hull(p) + 0.010).abs() - 0.020, 0.014)),
    });
    out.push(Part {
        piece: Piece::Trim,
        pivot: Vec3::ZERO,
        lo: vec3(-1.0, 0.60, -0.07),
        hi: vec3(0.93, 0.69, 0.05),
        cell: 0.007,
        material: GLOSS,
        span: 1.,
        field: Box::new(move |p| if p.y < 0.5 { 1. } else { smax(top_keys(vec2(p.x, p.z) - TOP), (shell.hull(p) + 0.008).abs() - 0.016, 0.008) }),
    });
    out.push(Part {
        piece: Piece::Guide,
        pivot: guide,
        lo: vec3(-0.85, -0.56, 0.05),
        hi: vec3(0.85, 0.56, 0.2),
        cell: 0.012,
        material: MARK,
        span: 0.34,
        field: Box::new(move |p| smax(round_rect(p.truncate(), SCREEN, 0.04), (p.z - guide.z + 0.03).abs() - 0.026, 0.014)),
    });
    for (piece, at) in [(Piece::StickLeft, sticks[0]), (Piece::StickRight, sticks[1])] {
        out.push(control(piece, at - Vec3::Z * 0.16 * k, k, both(vec3(-0.27, -0.27, -0.1), vec3(0.27, 0.27, 0.42)), 0.009, (CAPS, 0.25), |q| {
            let r = q.truncate().length();
            let dome = (q + vec3(0., 0., 0.13)).length() - 0.265;
            let dome = smax(dome, -0.06 - q.z, 0.02);
            let neck = (r - 0.09).max((q.z - 0.15).abs() - 0.15);
            let ridge = 0.0035 * (q.y.atan2(q.x) * 44.).cos() * smoothstep(0.02, 0., (q.z - 0.275).abs() - 0.018);
            let edge = vec2((r - 0.176 + 0.03 - ridge).max(0.), ((q.z - 0.275).abs() - 0.045 + 0.03).max(0.)).length() - 0.03;
            let cap = smax(edge, 0.62 - (q - vec3(0., 0., 0.915)).length(), 0.02);
            let lip = vec2(r - 0.138, q.z - 0.312).length() - 0.010;
            smin(smin(dome, neck, 0.05), smin(cap, lip, 0.012), 0.03)
        }));
    }
    out.push(control(Piece::Cross, cross, k, both(vec3(-0.23, -0.23, -0.08), vec3(0.23, 0.23, 0.08)), 0.008, (GLOSS, 0.22), |q| {
        let bars = round_box(q, vec3(0.068, 0.205, 0.045), 0.016).min(round_box(q, vec3(0.205, 0.068, 0.045), 0.016));
        let bars = smax(bars, 0.95 - (q - vec3(0., 0., 0.972)).length(), 0.012);
        smin(bars, (q - vec3(0., 0., 0.012)).length() - 0.02, 0.02)
    }));
    for (i, piece) in [Piece::South, Piece::East, Piece::West, Piece::North].into_iter().enumerate() {
        out.push(control(piece, caps[i], k, both(vec3(-0.12, -0.12, -0.07), vec3(0.12, 0.12, 0.08)), 0.006, (LETTERS + i, m.cap), move |q| {
            let side = (q.truncate().length() - m.cap).max(-0.06 - q.z);
            smax(side, (q - vec3(0., 0., -0.39)).length() - 0.45, 0.03)
        }));
    }
    for (piece, side) in [(Piece::BumperLeft, -1.), (Piece::BumperRight, 1.)] {
        let span = |x: f32, y: f32, z: f32| if side < 0. { vec3(-x, y, z) } else { vec3(x, y, z) };
        let (a, b) = (span(0.34, 0.2, -0.3), span(1.68, 0.8, 0.3));
        out.push(Part {
            piece,
            pivot: vec3(side * 1.3, 0.5, 0.),
            lo: a.min(b),
            hi: a.max(b),
            cell: 0.009,
            material: GLOSS,
            span: 1.,
            field: Box::new(move |p| {
                if p.x * side < 0. {
                    return 1.;
                }
                // Flat along the top, then a bevel down to the face.
                let o = shell.outline(p.truncate());
                let form = smax(o - 0.006, o * 0.77 + p.z * 0.64 - 0.028, 0.022);
                smax(form.max(-0.075 - o), shell.bumper(p), 0.012)
            }),
        });
    }
    let hinge = vec3(1.45, 0.48, -0.04);
    for (piece, side) in [(Piece::TriggerLeft, -1f32), (Piece::TriggerRight, 1.)] {
        let (a, b) = (vec3(1.24 * side, 0.38, -0.36), vec3(1.68 * side, 0.74, 0.02));
        out.push(Part {
            piece,
            pivot: vec3(hinge.x * side, hinge.y, hinge.z),
            lo: a.min(b),
            hi: a.max(b),
            cell: 0.008,
            material: GLOSS,
            span: 1.,
            field: Box::new(move |p| {
                // Level with the bumper, dipping a little on the way back, and round about its hinge.
                let far = (-0.08 - p.z).max(0.);
                let lip = 0.002 - 1.6 * far * (0.17 - far).max(0.);
                let x = p.x * side;
                let top = shell.outline(p.truncate()) - lip;
                let end = (x - 1.545) * 0.85 - (p.z + 0.16) * 0.40;
                let back = vec2(p.y - hinge.y, p.z - hinge.z).length() - 0.245;
                let form = smax(smax(top, back, 0.05), end, 0.08);
                smax(form, shell.hollow(p) + 0.004, 0.03) * 0.8
            }),
        });
    }
    for (i, piece) in [Piece::View, Piece::Menu].into_iter().enumerate() {
        out.push(control(piece, small[i], k, both(vec3(-0.085, -0.05, -0.06), vec3(0.085, 0.05, 0.05)), 0.005, (GLOSS, 0.07), move |q| {
            smax(pill(q), (q.z + 0.015).abs() - 0.032, 0.02)
        }));
    }
    out
}

/// A pad in the shape most of them share: one matte shell, with the panel, bumpers and triggers
/// that wrap its top in black gloss.
fn pad_parts(l: Layout) -> Vec<Part> {
    let shell = Shell { handheld: false };
    let m = PAD;
    let stand = |at: Vec2| at.extend(shell.face(at));
    let sticks = l.sticks.map(stand);
    let cross = stand(l.cross);
    let caps: [Vec3; 4] = std::array::from_fn(|i| stand(l.face + around(i) * m.spread));
    let small = [vec2(-l.small.x, l.small.y), l.small].map(stand);
    let guide = stand(l.guide) - Vec3::Z * 0.014;
    let share = l.share.map(stand);
    let bar = |q: Vec2, r: f32| segment(q, vec2(-0.043, 0.), vec2(0.043, 0.)) - r;

    // The shell's two halves meet in a fine step round its side, and it swells into a collar around each stick.
    let skin = move |p: Vec3| {
        let halves = shell.hull(p) + 0.011 * smoothstep(-0.025, -0.070, depth(p));
        sticks.iter().fold(halves, |d, at| {
            let q = p - *at;
            smin(d, vec2(q.truncate().length() - 0.222, q.z).length() - 0.036, 0.10)
        })
    };
    let body = move |p: Vec3| {
        let mut d = skin(p);
        if d.abs() > 0.3 {
            return d;
        }
        if p.y > 0.1 {
            d = cut(d, (-past_edge(p.truncate())).max(-0.08 - d).max(REAR - 0.016 - p.z), 0.024);
            d = cut(d, (notch(p.x.abs(), p.y, 0.16) - 0.015).max(p.z - REAR - 0.02), 0.020);
        }
        let behind = depth(p);
        if behind < 0. {
            let x = p.x.abs();
            let door = round_rect(vec2(x, p.y - 0.24), vec2(0.535, 0.50), 0.06).abs();
            let seam = (x - 0.93 - 0.115 * (0.35 - p.y).max(0.).powi(2)).abs() * 0.8;
            let slot = segment(vec2(x, p.y + 0.44), Vec2::ZERO, vec2(0.05, 0.)) - 0.012;
            d = cut(d, (door.max(p.z + 0.1).min(seam.max(behind + 0.05)) - 0.006).max(-0.014 - d), 0.008);
            d = cut(d, slot.max(p.z + 0.1).max(-0.03 - d), 0.006);
        }
        for at in sticks {
            d = cut(d, well(p, at.truncate(), m.well, at.z - 0.19), 0.026);
        }
        d = cut(d, well(p, cross.truncate(), m.dish, cross.z - 0.034), 0.035);
        for at in caps {
            d = cut(d, well(p, at.truncate(), m.cap + 0.012, at.z - 0.06), 0.014);
        }
        for at in small {
            d = cut(d, well(p, at.truncate(), 0.069, at.z - 0.05), 0.012);
        }
        if let Some(at) = share {
            d = cut(d, bar(p.truncate() - at.truncate(), 0.050).max(at.z - 0.05 - p.z), 0.012);
        }
        d
    };
    let whole = |piece, material, cell, lo, hi, field: Field| Part { piece, pivot: Vec3::ZERO, lo, hi, cell, material, span: 1., field };
    let mut out = vec![
        whole(Piece::Body, SHELL, 0.0105, vec3(-1.53, -1.38, -1.15), vec3(1.53, 0.78, 0.40), Box::new(body)),
        whole(
            Piece::Trim,
            LACQUER,
            0.010,
            vec3(-0.56, 0.24, -0.30),
            vec3(0.56, 0.74, 0.35),
            Box::new(move |p| {
                let d = shell.hull(p) + 0.014;
                let at = p.truncate();
                let d = smax(d, (0.012 - past_edge(at)).max(past_slit(at) + 0.007).max(REAR - p.z).max(-0.14 - d), 0.016);
                // The socket for its cable.
                let d = cut(d, (segment(vec2(p.x, p.z + 0.075), vec2(-0.05, 0.), vec2(0.05, 0.)) - 0.026).max(0.60 - p.y), 0.008);
                cut(d, well(p, l.guide, GUIDE + 0.008, guide.z - 0.05), 0.012)
            }),
        ),
        whole(
            Piece::Rings,
            METAL,
            0.006,
            vec3(-0.14, 0.30, 0.),
            vec3(0.14, 0.60, 0.35),
            Box::new(move |p| vec2((p.truncate() - l.guide).length() - GUIDE - 0.006, shell.hull(p) + 0.013).length() - 0.0075),
        ),
        control(Piece::Guide, guide, 1., (vec3(-0.13, -0.13, -0.06), vec3(0.13, 0.13, 0.05)), 0.006, (MARK, GUIDE * 0.78), |q| {
            smax((q.truncate().length() - GUIDE).max(-0.05 - q.z), (q - vec3(0., 0., -0.55)).length() - 0.562, 0.012)
        }),
        control(Piece::Cross, cross, 1., (vec3(-0.21, -0.21, -0.08), vec3(0.21, 0.21, 0.10)), 0.007, (GLOSS, 0.22), |q| {
            let bars = round_box(q, vec3(0.064, 0.190, 0.080), 0.026).min(round_box(q, vec3(0.190, 0.064, 0.080), 0.026));
            smax(bars, 0.56 - (q - vec3(0., 0., 0.588)).length(), 0.020)
        }),
    ];
    for (piece, at) in [(Piece::StickLeft, sticks[0]), (Piece::StickRight, sticks[1])] {
        let pivot = at - Vec3::Z * 0.16;
        out.push(control(piece, pivot, 1., (vec3(-0.16, -0.16, 0.27), vec3(0.16, 0.16, 0.42)), 0.0065, (CAPS, 0.25), |q| {
            let r = q.truncate().length();
            let turn = q.y.atan2(q.x) * 40.;
            let knurl = 0.0032 * ((turn + q.z * 300.).cos() + (turn - q.z * 300.).cos()) * smoothstep(0.034, 0.022, (q.z - 0.345).abs());
            let edge = vec2((r - 0.138 + 0.026 - knurl).max(0.), ((q.z - 0.345).abs() - 0.040 + 0.026).max(0.)).length() - 0.026;
            let cap = smax(edge, 0.60 - (q - vec3(0., 0., 0.971)).length(), 0.010);
            // The thumb's own ring, a shallow step.
            smin(cap, vec2(r - 0.104, q.z - 0.376).length() - 0.006, 0.010)
        }));
        out.push(control(piece, pivot, 1., (vec3(-0.19, -0.19, -0.05), vec3(0.19, 0.19, 0.34)), 0.009, (LACQUER, 0.25), |q| {
            let r = q.truncate().length();
            let dome = smax((q + vec3(0., 0., 0.005)).length() - 0.178, -0.03 - q.z, 0.02);
            smin(dome, (r - 0.078).max((q.z - 0.2).abs() - 0.13), 0.06)
        }));
    }
    for (i, piece) in [Piece::South, Piece::East, Piece::West, Piece::North].into_iter().enumerate() {
        out.push(control(piece, caps[i], 1., (vec3(-0.1, -0.1, -0.07), vec3(0.1, 0.1, 0.08)), 0.0055, (LETTERS + i, m.cap * 1.32), move |q| {
            let side = (q.truncate().length() - m.cap).max(-0.06 - q.z);
            smax(side, (q - vec3(0., 0., -0.19)).length() - 0.236, 0.022)
        }));
    }
    for (i, piece) in [Piece::View, Piece::Menu].into_iter().enumerate() {
        out.push(control(piece, small[i], 1., (vec3(-0.07, -0.07, -0.06), vec3(0.07, 0.07, 0.05)), 0.0045, (SIGNS + i, 0.058), |q| {
            smax((q.truncate().length() - 0.058).max(-0.05 - q.z), (q - vec3(0., 0., -0.14)).length() - 0.162, 0.014)
        }));
    }
    let half = |side: f32, lo: Vec3, hi: Vec3| if side < 0. { (vec3(-hi.x, lo.y, lo.z), vec3(-lo.x, hi.y, hi.z)) } else { (lo, hi) };
    for (piece, side) in [(Piece::BumperLeft, -1f32), (Piece::BumperRight, 1.)] {
        let (lo, hi) = half(side, vec3(0.36, 0.0, -0.34), vec3(1.30, 0.80, 0.35));
        let mut part = whole(
            piece,
            LACQUER,
            0.009,
            lo,
            hi,
            Box::new(move |p| {
                let at = p.truncate();
                let o = OUTER.at(at);
                let near = smoothstep(1.02, 0.70, p.x.abs());
                // A face, a bevel, and a top that falls away behind its crest, each to a clean edge.
                let face = depth(p) - 0.274;
                let bevel = (o + 0.62 * p.z - 0.105) * 0.85;
                let top = o - 0.010 + 0.34 * near * (-0.045 - p.z).max(0.);
                let d = smax(smax(face, bevel, 0.05), top, 0.05);
                // Its far end sinks into the shell's own curve.
                let d = smax(d, shell.hull(p) - 0.004 - 0.07 * near, 0.03);
                smax(d, (0.012 - past_edge(at)).max(0.007 - past_slit(at)).max(REAR - p.z).max(-0.16 - d), 0.018)
            }),
        );
        part.pivot = vec3(side * 0.8, 0.5, 0.);
        out.push(part);
    }
    for (piece, side) in [(Piece::TriggerLeft, -1f32), (Piece::TriggerRight, 1.)] {
        let (lo, hi) = half(side, vec3(0.55, 0.28, -0.68), vec3(1.22, 0.80, -0.14));
        let mut part = whole(
            piece,
            LACQUER,
            0.012,
            lo,
            hi,
            Box::new(move |p| {
                let x = p.x * side;
                let o = OUTER.at(p.truncate());
                // Its top dips behind the bumper and lifts to a lip, narrowing on the way.
                let far = (REAR - p.z).max(0.);
                let lip = -0.045 - 0.70 * far * (0.26 - far).max(0.) + 0.75 * (far - 0.16).max(0.).powi(2);
                let inner = (0.725 - x) * 0.741 + (p.y - 0.655) * 0.672 - 0.09 + 0.16 * far;
                let outer = (x - 1.00) * 0.93 + (p.y - 0.50) * 0.37 - 0.03 + 0.16 * far;
                let plan = smax(smax(o - lip, inner, 0.05), outer, 0.07);
                // Round its hinge, so it slides into the shell as it is pressed.
                let back = vec2(p.y - HINGE.y, p.z - HINGE.z).length() - 0.40;
                let plan = smax(plan, back, 0.045);
                smax(smax(plan, notch(x, p.y, 0.14), 0.03), p.z - REAR + 0.016, 0.02) * 0.85
            }),
        );
        part.pivot = vec3(side * HINGE.x, HINGE.y, HINGE.z);
        out.push(part);
    }
    out.extend(share.map(|at| {
        control(Piece::Share, at, 1., (vec3(-0.10, -0.06, -0.06), vec3(0.10, 0.06, 0.05)), 0.0045, (SIGNS + 2, 0.050), move |q| {
            smax(bar(q.truncate(), 0.040).max(-0.05 - q.z), (q - vec3(0., 0., -0.29)).length() - 0.306, 0.014)
        })
    }));
    out
}

fn parts(l: Layout) -> Vec<Part> {
    let mut out = if l.handheld { handheld_parts(l) } else { pad_parts(l) };
    out.sort_by_key(|p| p.piece as usize);
    out
}

/// Where each piece turns and moves about.
pub fn places(l: Layout) -> [Vec3; PIECES] {
    let mut at = [Vec3::ZERO; PIECES];
    parts(l).iter().for_each(|p| at[p.piece as usize] = p.pivot);
    at
}

fn gradient(f: &Field, p: Vec3, e: f32) -> Vec3 {
    let (x, y, z) = (Vec3::X * e, Vec3::Y * e, Vec3::Z * e);
    vec3(f(p + x) - f(p - x), f(p + y) - f(p - y), f(p + z) - f(p - z)) / (2. * e)
}

/// Surface nets: a vertex in each cell the surface crosses, pulled onto it.
fn net(f: &Field, lo: Vec3, hi: Vec3, cell: f32) -> (Vec<Vec3>, Vec<Vec3>, Vec<u32>) {
    let n = ((hi - lo) / cell).ceil().as_uvec3() + 1;
    let (nx, ny, nz) = (n.x as usize, n.y as usize, n.z as usize);
    let at = |x: usize, y: usize, z: usize| lo + vec3(x as f32, y as f32, z as f32) * cell;
    let grid: Vec<f32> = (0..nz)
        .into_par_iter()
        .flat_map_iter(|z| {
            let mut slab = vec![f32::MAX; nx * ny];
            for y in 0..ny {
                let mut x = 0;
                while x < nx {
                    let d = f(at(x, y, z));
                    slab[y * nx + x] = d;
                    // The surface is at least this far, so the samples between can't touch it.
                    let skip = ((d.abs() * 0.6 / cell) as usize).max(1);
                    for s in slab[y * nx + x..].iter_mut().take(skip.min(nx - x)).skip(1) {
                        *s = d;
                    }
                    x += skip;
                }
            }
            slab
        })
        .collect();
    let id = |x: usize, y: usize, z: usize| (z * ny + y) * nx + x;
    let mut index = vec![u32::MAX; grid.len()];
    let mut start = Vec::new();
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let c = |k: usize| grid[id(x + (k & 1), y + (k >> 1 & 1), z + (k >> 2))];
                let inside = (0..8).filter(|&k| c(k) < 0.).count();
                if inside == 0 || inside == 8 {
                    continue;
                }
                let (mut sum, mut count) = (Vec3::ZERO, 0.);
                for a in 0..8usize {
                    for bit in [1, 2, 4] {
                        let b = a | bit;
                        if b == a || (c(a) < 0.) == (c(b) < 0.) {
                            continue;
                        }
                        let t = c(a) / (c(a) - c(b));
                        let corner = |k: usize| vec3((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32);
                        sum += corner(a).lerp(corner(b), t);
                        count += 1.;
                    }
                }
                index[id(x, y, z)] = start.len() as u32;
                start.push(at(x, y, z) + sum / count * cell);
            }
        }
    }
    let (pos, nrm): (Vec<Vec3>, Vec<Vec3>) = start
        .into_par_iter()
        .map(|mut p| {
            let home = p;
            for _ in 0..2 {
                let g = gradient(f, p, cell * 0.1);
                p -= g * (f(p) / g.length_squared().max(0.05));
            }
            if p.distance(home) > cell {
                p = home;
            }
            (p, gradient(f, p, cell * 0.35).normalize_or(Vec3::Z))
        })
        .unzip();
    let mut idx = Vec::with_capacity(pos.len() * 6);
    for z in 1..nz - 1 {
        for y in 1..ny - 1 {
            for x in 1..nx - 1 {
                let here = grid[id(x, y, z)] < 0.;
                for (next, quad) in [
                    (id(x + 1, y, z), [id(x, y - 1, z - 1), id(x, y, z - 1), id(x, y, z), id(x, y - 1, z)]),
                    (id(x, y + 1, z), [id(x - 1, y, z - 1), id(x - 1, y, z), id(x, y, z), id(x, y, z - 1)]),
                    (id(x, y, z + 1), [id(x - 1, y - 1, z), id(x, y - 1, z), id(x, y, z), id(x - 1, y, z)]),
                ] {
                    if here == (grid[next] < 0.) {
                        continue;
                    }
                    let [a, b, c, d] = quad.map(|q| index[q]);
                    if [a, b, c, d].contains(&u32::MAX) {
                        continue;
                    }
                    idx.extend(if here { [a, b, c, a, c, d] } else { [a, c, b, a, d, c] });
                }
            }
        }
    }
    (pos, nrm, idx)
}

/// How open a point is to the light, felt along its normal.
fn open(scene: &[&Part], p: Vec3, n: Vec3) -> f32 {
    let mut shade = 0.;
    for (h, w) in [(0.02, 0.30), (0.05, 0.28), (0.10, 0.24), (0.18, 0.18), (0.30, 0.12)] {
        let q = p + n * h;
        let d = scene.iter().filter(|s| (q - q.clamp(s.lo, s.hi)).length() < h).map(|s| (s.field)(q)).fold(h, f32::min);
        shade += w * (1. - d.max(0.) / h);
    }
    (1. - shade).clamp(0.08, 1.)
}

/// A button's letter in strokes, over -1..1.
fn strokes(name: &str) -> Vec<Vec<Vec2>> {
    let arc = |c: Vec2, r: Vec2, from: f32, to: f32| (0..=24).map(|i| c + r * Vec2::from_angle((from + (to - from) * i as f32 / 24.).to_radians())).collect::<Vec<_>>();
    match name {
        "A" => vec![vec![vec2(-0.36, -0.46), vec2(0., 0.46), vec2(0.36, -0.46)], vec![vec2(-0.23, -0.16), vec2(0.23, -0.16)]],
        "B" => {
            let mut top = vec![vec2(-0.28, 0.46)];
            top.extend(arc(vec2(0.06, 0.24), vec2(0.21, 0.22), 90., -90.));
            top.push(vec2(-0.28, 0.02));
            let mut low = vec![vec2(-0.28, 0.02)];
            low.extend(arc(vec2(0.08, -0.22), vec2(0.24, 0.24), 90., -90.));
            low.push(vec2(-0.28, -0.46));
            vec![vec![vec2(-0.28, -0.46), vec2(-0.28, 0.46)], top, low]
        }
        "X" => vec![vec![vec2(-0.33, -0.46), vec2(0.33, 0.46)], vec![vec2(-0.33, 0.46), vec2(0.33, -0.46)]],
        "Y" => vec![vec![vec2(-0.35, 0.46), vec2(0., 0.02), vec2(0.35, 0.46)], vec![vec2(0., 0.02), vec2(0., -0.46)]],
        "✕" => vec![vec![vec2(-0.40, -0.40), vec2(0.40, 0.40)], vec![vec2(-0.40, 0.40), vec2(0.40, -0.40)]],
        "○" => vec![arc(Vec2::ZERO, vec2(0.46, 0.46), 0., 360.)],
        "□" => vec![vec![vec2(-0.40, -0.40), vec2(0.40, -0.40), vec2(0.40, 0.40), vec2(-0.40, 0.40), vec2(-0.40, -0.40)]],
        "△" => vec![vec![vec2(-0.46, -0.34), vec2(0.46, -0.34), vec2(0., 0.46), vec2(-0.46, -0.34)]],
        VIEW_SIGN => vec![
            vec![vec2(-0.10, 0.02), vec2(-0.42, 0.02), vec2(-0.42, 0.42), vec2(0.10, 0.42), vec2(0.10, 0.20)],
            vec![vec2(-0.10, 0.20), vec2(0.42, 0.20), vec2(0.42, -0.34), vec2(-0.10, -0.34), vec2(-0.10, 0.20)],
        ],
        MENU_SIGN => [-0.30, 0., 0.30].map(|y| vec![vec2(-0.40, y), vec2(0.40, y)]).to_vec(),
        SHARE_SIGN => vec![
            vec![vec2(0., -0.14), vec2(0., 0.50)],
            vec![vec2(-0.24, 0.26), vec2(0., 0.50), vec2(0.24, 0.26)],
            vec![vec2(-0.44, 0.02), vec2(-0.44, -0.46), vec2(0.44, -0.46), vec2(0.44, 0.02)],
        ],
        _ => Vec::new(),
    }
}

const VIEW_SIGN: &str = "⧉";
const SHARE_SIGN: &str = "⎙";
const MENU_SIGN: &str = "≡";

const TEXELS: u32 = 128;

/// The cap's colour with its letter in `ink`, and where the cap glows when pressed.
fn lettered(name: &str, cap: u8, ink: [u8; 3]) -> [Image; 2] {
    let lines = strokes(name);
    let drawn: Vec<f32> = (0..TEXELS * TEXELS)
        .map(|i| {
            let p = vec2((i % TEXELS) as f32 + 0.5, (i / TEXELS) as f32 + 0.5) / TEXELS as f32 * 2. - 1.;
            let p = vec2(p.x, -p.y);
            let d = lines.iter().flat_map(|l| l.windows(2)).map(|w| segment(p, w[0], w[1])).fold(f32::MAX, f32::min);
            (0.5 - (d - 0.085) * TEXELS as f32 / 2.).clamp(0., 1.)
        })
        .collect();
    let paint = |f: &dyn Fn(f32, usize) -> f32| Image { w: TEXELS, h: TEXELS, rgba: drawn.iter().flat_map(|&a| [f(a, 0) as u8, f(a, 1) as u8, f(a, 2) as u8, 255]).collect() };
    let cap = cap as f32;
    [paint(&|a, i| cap + (ink[i] as f32 - cap) * a), paint(&|a, _| 255. * (1. - a))]
}

/// Builds the controller: `names` are what its face buttons say, south, east, west and north, and
/// in which colour, and `mark` the picture its middle button glows with.
pub fn build(layout: Layout, names: [(&str, [u8; 3]); 4], mark: Image) -> Scene {
    let parts = parts(layout);
    let all: Vec<&Part> = parts.iter().collect();
    let grey = |v: f32, rough: f32| Material { base: [v, v, v * 1.06, 1.], metallic: 0., roughness: rough, baked_ao: true, vertex_colors: false, ..Material::default() };
    let mut images = Vec::new();
    let mut picture = |i: Image| {
        images.push(i);
        Some(TexRef { image: images.len() - 1, wrap: [Wrap::Clamp; 2], nearest: false })
    };
    let shell = if layout.handheld { grey(0.050, 0.46) } else { grey(0.040, 0.42) };
    let mut materials = vec![shell, grey(0.016, 0.26), grey(0.015, 0.58), Material { metallic: 1., ..grey(0.30, 0.28) }];
    let (cap, rough) = if layout.handheld { (34, 0.24) } else { (16, 0.10) };
    let mut worded = |name: &str, ink| {
        let [base, glow] = lettered(name, cap, ink);
        Material { base_tex: picture(base), emissive_tex: picture(glow), base: [1.; 4], ..grey(1., rough) }
    };
    materials.extend(names.map(|(name, ink)| worded(name, ink)));
    let signs = [VIEW_SIGN, MENU_SIGN, SHARE_SIGN].map(|sign| worded(sign, [205; 3]));
    materials.push(Material { emissive_tex: picture(mark), ..grey(0.010, 0.16) });
    materials.extend(signs);
    materials.push(grey(0.008, 0.13));
    let prims: Vec<Prim> = parts
        .par_iter()
        .map(|part| {
            let (pos, nrm, idx) = net(&part.field, part.lo, part.hi, part.cell);
            let color = pos.par_iter().zip(&nrm).map(|(p, n)| [1., 1., 1., open(&all, *p, *n)]).collect();
            let uv = pos.iter().map(|p| {
                let q = (*p - part.pivot) / part.span;
                [q.x * 0.5 + 0.5, 0.5 - q.y * 0.5]
            });
            Prim {
                uv: uv.collect(),
                pos: pos.iter().map(|p| (*p - part.pivot).to_array()).collect(),
                nrm: nrm.iter().map(|n| n.to_array()).collect(),
                color: Some(color),
                idx,
                material: Some(part.material),
                ..Prim::default()
            }
        })
        .collect();
    let mut nodes: Vec<Node> = Vec::new();
    let mut meshes: Vec<Mesh> = Vec::new();
    for (part, prim) in parts.iter().zip(prims) {
        // Parts of one piece lie next to each other and move as one.
        if part.piece as usize == nodes.len() {
            nodes.push(Node { t: part.pivot, mesh: Some(meshes.len()), ..Node::default() });
            meshes.push(Mesh { prims: vec![prim], weights: Vec::new() });
        } else if let Some(mesh) = meshes.last_mut() {
            mesh.prims.push(prim);
        }
    }
    Scene { nodes, meshes, materials, images, ..Scene::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_layout_has_each_piece_whole_and_facing_out() {
        for layout in [OFFSET, LEVEL, HANDHELD, Layout { share: Some(SHARE_AT), ..OFFSET }] {
            let scene = build(layout, ["A", "B", "X", "Y"].map(|n| (n, [234; 3])), Image { w: 1, h: 1, rgba: vec![255; 4] });
            assert_eq!(scene.nodes.len(), PIECES - usize::from(layout.share.is_none()));
            for (i, prim) in scene.meshes.iter().enumerate().flat_map(|(i, m)| m.prims.iter().map(move |p| (i, p))) {
                assert!(prim.idx.len() > 300, "piece {i} is empty");
                let agree = prim.idx.chunks_exact(3).filter(|t| {
                    let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(prim.pos[t[k] as usize]));
                    (b - a).cross(c - a).dot(Vec3::from(prim.nrm[t[0] as usize])) >= 0.
                });
                assert!(agree.count() * 3 > prim.idx.len() * 95 / 100, "piece {i} is inside out");
            }
        }
    }
}

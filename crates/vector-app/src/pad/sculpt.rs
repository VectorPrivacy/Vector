//! The drawn controller as a solid: every part a distance field, meshed into a scene for the 3D
//! engine. Units are half its width or so; x runs right, y up its face, z out of it.

use glam::{Vec2, Vec3, vec2, vec3};
use rayon::prelude::*;

use crate::model3d::scene::{Image, Material, Mesh, Node, Prim, Scene, TexRef, Wrap};

type Field = Box<dyn Fn(Vec3) -> f32 + Send + Sync>;

/// Parts that move or light on their own, in node order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Piece {
    Body,
    /// A pad's rubber sleeves, a handheld's trackpads.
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
}

pub const PIECES: usize = Piece::Guide as usize + 1;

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
}

pub const OFFSET: Layout = Layout {
    handheld: false,
    size: 1.,
    sticks: [vec2(-0.72, 0.24), vec2(0.36, -0.20)],
    cross: vec2(-0.36, -0.20),
    face: vec2(0.72, 0.25),
    small: vec2(0.19, 0.24),
    guide: vec2(0., 0.45),
};
pub const LEVEL: Layout =
    Layout { sticks: [vec2(-0.38, -0.20), vec2(0.38, -0.20)], cross: vec2(-0.74, 0.25), small: vec2(0.40, 0.46), guide: vec2(0., -0.06), ..OFFSET };
pub const HANDHELD: Layout = Layout {
    handheld: true,
    size: 0.66,
    sticks: [vec2(-1.01, 0.20), vec2(1.01, 0.20)],
    cross: vec2(-1.36, 0.22),
    face: vec2(1.37, 0.22),
    small: vec2(0.90, 0.46),
    guide: vec2(0., 0.),
};

const SPREAD: f32 = 0.180;
const CAP: f32 = 0.102;
/// A stick's well.
const WELL: f32 = 0.250;
const GUIDE: f32 = 0.118;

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

/// Two balls and the straight sides that touch both.
fn cone(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let axis = b - a;
    let h = axis.length();
    let along = (p - a).dot(axis / h);
    let q = vec2((p - a - axis / h * along).length(), along);
    let slope = (ra - rb) / h;
    let rise = (1. - slope * slope).sqrt();
    let k = q.dot(vec2(-slope, rise));
    if k < 0. {
        q.length() - ra
    } else if k > rise * h {
        (q - vec2(0., h)).length() - rb
    } else {
        q.dot(vec2(rise, slope)) - ra
    }
}

/// The solid everything else is cut into or set on. Both halves mirror each other.
#[derive(Clone, Copy)]
struct Shell {
    handheld: bool,
}

impl Shell {
    fn outline(self, p: Vec2) -> f32 {
        let p = vec2(p.x.abs(), p.y);
        if self.handheld {
            return round_rect(p, vec2(1.62, 0.66), 0.36);
        }
        let core = segment(p, vec2(-0.5, 0.04), vec2(0.45, 0.04)) - 0.70;
        smin(core, (p - vec2(0.66, 0.20)).length() - 0.51, 0.16)
    }

    /// Before anything is cut into it.
    fn hull(self, p: Vec3) -> f32 {
        let (round, deep) = if self.handheld { (0.20, 0.15) } else { (0.46, 0.28) };
        let k = round / deep;
        let d = self.outline(p.truncate());
        let slab = (vec2((d + round).max(0.), p.z * k).length() - round) / k;
        if self.handheld {
            return slab;
        }
        // Each grip is as wide as a hand needs but shallower, and swings back on its way down.
        let t = smoothstep(0.10, -1.05, p.y);
        let flat = 1.62 - 0.52 * t;
        let q = vec3(p.x.abs(), p.y, (p.z + 0.20 * t * t) * flat);
        let grip = cone(q, vec3(0.74, 0.00, 0.), vec3(1.25, -1.00, 0.), 0.52, 0.27) / flat;
        smin(slab, grip, 0.20)
    }

    /// The front face's height at a point.
    fn face(self, at: Vec2) -> f32 {
        let mut z = 0.3;
        for _ in 0..24 {
            z -= self.hull(at.extend(z));
        }
        z
    }

    /// The band a bumper takes along the shoulder.
    fn bumper(self, p: Vec3) -> f32 {
        let x = p.x.abs();
        let d = self.outline(p.truncate());
        let (wide, inner, low) = if self.handheld { (0.085, 0.98, 0.42) } else { (0.145 - 0.08 * smoothstep(0.6, 1.15, x), 0.34, 0.26) };
        let band = smax(smax(-(d + wide), inner - x, 0.06), low - p.y, 0.05);
        band.max((p.z + 0.04).abs() - 0.2)
    }

    /// The part of a grip that rubber covers.
    fn sleeve(self, p: Vec3) -> f32 {
        if self.handheld {
            return 1.;
        }
        let q = (vec2(p.x.abs(), p.y) - vec2(0.05, 0.36)) / vec2(1.10, 1.10);
        smax((1. - q.length()) * 0.9, p.y + 0.02, 0.12)
    }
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
const RUBBER: usize = 1;
const GLOSS: usize = 2;
const CAPS: usize = 3;
const METAL: usize = 4;
const LETTERS: usize = 5;
const MARK: usize = LETTERS + 4;

/// Each button's place around the cluster: south, east, west, north.
fn around(i: usize) -> Vec2 {
    [vec2(0., -1.), vec2(1., 0.), vec2(-1., 0.), vec2(0., 1.)][i] * SPREAD
}

const SCREEN: Vec2 = vec2(0.80, 0.51);
/// A trackpad's place under each stick, on a handheld.
const TRACK: Vec2 = vec2(1.09, -0.26);

fn parts(l: Layout) -> Vec<Part> {
    let shell = Shell { handheld: l.handheld };
    let k = l.size;
    let sticks = l.sticks.map(|at| at.extend(shell.face(at)));
    let cross = l.cross.extend(shell.face(l.cross));
    let caps: [Vec3; 4] = std::array::from_fn(|i| {
        let at = l.face + around(i) * k;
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
        d = cut(d, (shell.bumper(p) - 0.020).max(-0.07 - d), 0.024);
        d = cut(d, shell.sleeve(p) - 0.010, 0.018);
        for at in sticks {
            d = cut(d, well(p, at.truncate(), WELL * k, at.z - 0.17 * k), 0.05 * k);
        }
        d = cut(d, well(p, cross.truncate(), 0.235 * k, cross.z - 0.045 * k), 0.05 * k);
        for at in caps {
            d = cut(d, well(p, at.truncate(), (CAP + 0.019) * k, at.z - 0.06 * k), 0.024 * k);
        }
        for at in small {
            d = cut(d, (pill((p - at) / k) * k - 0.014).max(at.z - 0.05 - p.z), 0.012);
        }
        if !l.handheld {
            return cut(d, well(p, l.guide, GUIDE + 0.009, guide.z - 0.05), 0.014);
        }
        d = cut(d, round_rect(p.truncate(), SCREEN + 0.012, 0.05).max(guide.z - 0.04 - p.z), 0.012);
        let track = vec2(p.x.abs(), p.y) - TRACK;
        cut(d, round_rect(track, Vec2::splat(0.187), 0.045).max(guide.z - 0.03 - p.z), 0.012)
    };
    let (lo, hi) = if l.handheld { (vec3(-1.68, -0.72, -0.2), vec3(1.68, 0.72, 0.2)) } else { (vec3(-1.62, -1.36, -0.75), vec3(1.62, 0.78, 0.42)) };
    let mut out = vec![
        Part { piece: Piece::Body, pivot: Vec3::ZERO, lo, hi, cell: 0.012, material: SHELL, span: 1., field: Box::new(body) },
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
                let sticks = l.sticks.iter().map(|&at| ring(at, WELL * k, 0.013 * k)).fold(1., f32::min);
                if l.handheld { sticks } else { sticks.min(ring(l.guide, GUIDE + 0.007, 0.009)) }.max(-p.z)
            }),
        },
    ];
    if l.handheld {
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
            piece: Piece::Guide,
            pivot: guide,
            lo: vec3(-0.85, -0.56, 0.05),
            hi: vec3(0.85, 0.56, 0.2),
            cell: 0.012,
            material: MARK,
            span: 0.34,
            field: Box::new(move |p| smax(round_rect(p.truncate(), SCREEN, 0.04), (p.z - guide.z + 0.03).abs() - 0.026, 0.014)),
        });
    } else {
        out.push(Part {
            piece: Piece::Trim,
            pivot: Vec3::ZERO,
            lo: vec3(-1.62, -1.36, -0.78),
            hi: vec3(1.62, 0.34, 0.42),
            cell: 0.018,
            material: RUBBER,
            span: 0.021,
            field: Box::new(move |p| smax(shell.hull(p) - 0.003, shell.sleeve(p), 0.022)),
        });
        out.push(control(Piece::Guide, guide, 1., both(vec3(-0.14, -0.14, -0.06), vec3(0.14, 0.14, 0.05)), 0.007, (MARK, GUIDE), |q| {
            smax((q.truncate().length() - GUIDE).max(-0.05 - q.z), (q - vec3(0., 0., -0.5)).length() - 0.512, 0.012)
        }));
    }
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
        out.push(control(piece, caps[i], k, both(vec3(-0.12, -0.12, -0.07), vec3(0.12, 0.12, 0.08)), 0.006, (LETTERS + i, CAP), |q| {
            let side = (q.truncate().length() - CAP).max(-0.06 - q.z);
            smax(side, (q - vec3(0., 0., -0.39)).length() - 0.45, 0.03)
        }));
    }
    for (piece, side) in [(Piece::BumperLeft, -1.), (Piece::BumperRight, 1.)] {
        let span = |x: f32, y: f32, z: f32| if side < 0. { vec3(-x, y, z) } else { vec3(x, y, z) };
        let (a, b) = (span(0.34, 0.2, -0.3), span(1.68, 0.8, 0.3));
        out.push(Part {
            piece,
            pivot: vec3(side * if l.handheld { 1.3 } else { 0.8 }, 0.5, 0.),
            lo: a.min(b),
            hi: a.max(b),
            cell: 0.009,
            material: GLOSS,
            span: 1.,
            field: Box::new(move |p| if p.x * side < 0. { 1. } else { smax(shell.hull(p) - 0.008, shell.bumper(p), 0.03) }),
        });
    }
    let (inner, outer, back) = if l.handheld { (1.04, 1.40, -0.16) } else { (0.44, 1.06, -0.24) };
    for (piece, side) in [(Piece::TriggerLeft, -1f32), (Piece::TriggerRight, 1.)] {
        let (a, b) = (vec3((inner - 0.05) * side, 0.2, back - 0.42), vec3((outer + 0.12) * side, 1.05, back + 0.24));
        out.push(Part {
            piece,
            pivot: vec3((inner + outer) * 0.5 * side, 0.46, back - 0.16),
            lo: a.min(b),
            hi: a.max(b),
            cell: 0.013,
            material: GLOSS,
            span: 1.,
            // It follows the shoulder's own curve, its lip rising towards the back.
            field: Box::new(move |p| {
                let x = p.x * side;
                let z = p.z - back;
                let lip = 0.135 - 1.6 * z.max(-0.16).powi(2) - 0.55 * (z + 0.05).max(0.);
                let plan = smax(shell.outline(p.truncate()) - lip, smax(inner - x, x - outer, 0.05), 0.12);
                smax(smax(plan, z - 0.16, 0.05), smax(-0.34 - z, 0.40 - p.y, 0.05), 0.06) * 0.8
            }),
        });
    }
    for (i, piece) in [Piece::View, Piece::Menu].into_iter().enumerate() {
        out.push(control(piece, small[i], k, both(vec3(-0.085, -0.05, -0.06), vec3(0.085, 0.05, 0.05)), 0.005, (GLOSS, 0.07), move |q| {
            smax(pill(q), (q.z + 0.015).abs() - 0.032, 0.02)
        }));
    }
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
        _ => Vec::new(),
    }
}

const TEXELS: u32 = 128;

/// The cap's colour with its letter, and where the cap glows when pressed.
fn lettered(name: &str) -> [Image; 2] {
    let lines = strokes(name);
    let ink: Vec<f32> = (0..TEXELS * TEXELS)
        .map(|i| {
            let p = vec2((i % TEXELS) as f32 + 0.5, (i / TEXELS) as f32 + 0.5) / TEXELS as f32 * 2. - 1.;
            let p = vec2(p.x, -p.y);
            let d = lines.iter().flat_map(|l| l.windows(2)).map(|w| segment(p, w[0], w[1])).fold(f32::MAX, f32::min);
            (0.5 - (d - 0.085) * TEXELS as f32 / 2.).clamp(0., 1.)
        })
        .collect();
    let paint = |f: &dyn Fn(f32) -> u8| Image { w: TEXELS, h: TEXELS, rgba: ink.iter().flat_map(|&a| [f(a), f(a), f(a), 255]).collect() };
    [paint(&|a| (34. + 200. * a) as u8), paint(&|a| (255. * (1. - a)) as u8)]
}

/// One tile of the grips' texture, raised dots as heights.
fn dimples() -> Image {
    let n = 32;
    let dot = |x: u32, y: u32| {
        let p = (vec2(x as f32, y as f32) + 0.5) / n as f32;
        let near = [vec2(0.5, 0.5), vec2(0., 0.), vec2(1., 0.), vec2(0., 1.), vec2(1., 1.)].into_iter().map(|c| p.distance(c)).fold(1., f32::min);
        (255. * smoothstep(0.30, 0.14, near)) as u8
    };
    Image { w: n, h: n, rgba: (0..n * n).flat_map(|i| [dot(i % n, i / n); 4]).collect() }
}

/// Builds the controller: `names` are what its face buttons say, south, east, west and north, and
/// `mark` the picture its middle button glows with.
pub fn build(layout: Layout, names: [&str; 4], mark: Image) -> Scene {
    let parts = parts(layout);
    let all: Vec<&Part> = parts.iter().collect();
    let grey = |v: f32, rough: f32| Material { base: [v, v, v * 1.06, 1.], metallic: 0., roughness: rough, baked_ao: true, vertex_colors: false, ..Material::default() };
    let mut images = vec![dimples()];
    let dots = Some(TexRef { image: 0, wrap: [Wrap::Repeat; 2], nearest: false });
    let mut materials = vec![grey(0.050, 0.46), Material { normal_tex: dots, bump: Some(1.2), ..grey(0.014, 0.7) }, grey(0.016, 0.26), grey(0.015, 0.58), Material { metallic: 1., ..grey(0.30, 0.28) }];
    let mut picture = |i: Image| {
        images.push(i);
        Some(TexRef { image: images.len() - 1, wrap: [Wrap::Clamp; 2], nearest: false })
    };
    for name in names {
        let [base, glow] = lettered(name);
        materials.push(Material { base_tex: picture(base), emissive_tex: picture(glow), base: [1.; 4], ..grey(1., 0.24) });
    }
    materials.push(Material { emissive_tex: picture(mark), ..grey(0.010, 0.16) });
    let meshes: Vec<Mesh> = parts
        .par_iter()
        .map(|part| {
            let (pos, nrm, idx) = net(&part.field, part.lo, part.hi, part.cell);
            let color = pos.par_iter().zip(&nrm).map(|(p, n)| [1., 1., 1., open(&all, *p, *n)]).collect();
            let uv = pos.iter().map(|p| {
                let q = (*p - part.pivot) / part.span;
                [q.x * 0.5 + 0.5, 0.5 - q.y * 0.5]
            });
            let prim = Prim {
                uv: uv.collect(),
                pos: pos.iter().map(|p| (*p - part.pivot).to_array()).collect(),
                nrm: nrm.iter().map(|n| n.to_array()).collect(),
                color: Some(color),
                idx,
                material: Some(part.material),
                ..Prim::default()
            };
            Mesh { prims: vec![prim], weights: Vec::new() }
        })
        .collect();
    let nodes = parts.iter().enumerate().map(|(i, p)| Node { t: p.pivot, mesh: Some(i), ..Node::default() }).collect();
    Scene { nodes, meshes, materials, images, ..Scene::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_layout_has_each_piece_whole_and_facing_out() {
        for layout in [OFFSET, LEVEL, HANDHELD] {
            let scene = build(layout, ["A", "B", "X", "Y"], Image { w: 1, h: 1, rgba: vec![255; 4] });
            assert_eq!(scene.nodes.len(), PIECES);
            for (i, mesh) in scene.meshes.iter().enumerate() {
                let prim = &mesh.prims[0];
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

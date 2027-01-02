//! The 3D controller of the Keybinds page. It moves and lights with the real one, turns to show
//! whichever control is pointed at or pressed, and a line joins each control to what it does.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use futures::StreamExt;
use glam::{EulerRot, Quat, Vec2, Vec3, vec2, vec3};
use gpui::{
    Bounds, Context, Corners, CursorStyle, Entity, FontWeight, HighlightStyle, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent, PathBuilder, Pixels,
    Render, RenderImage, SharedString, StyledText, Window, canvas, div, point, prelude::*, px, relative,
};
use web_time::Instant;

use super::binds::{button_ink, button_name, mask_name, trigger_name};
use super::pointer::{Live, Pointer};
use super::sculpt::{self, HANDHELD, LEVEL, Layout, OFFSET, PIECES, Piece, SHARE_AT};
use super::*;
use crate::model3d::gpu::{FOV, Lamp};
use crate::model3d::scene::{Image, Trs, srgb_to_linear};
use crate::model3d::{Made, Out, Shot, Staged};
use crate::theme::{ACCENT, c, white_a};

const W: f32 = 588.;
const H: f32 = 350.;
/// Narrower pages show the controller without its callouts, which may hang a little into the margins.
const LABELLED: f32 = 550.;
const COLUMN: f32 = 134.;
const ROW: f32 = 28.;

/// The triggers have no button bit of their own.
const LT: u32 = 1 << 14;
const RT: u32 = 1 << 15;
const CROSS: u32 = UP | DOWN | LEFT | RIGHT;


const LEFT_SIDE: [u32; 4] = [LT, LB, L3, UP];
const RIGHT_SIDE: [u32; 7] = [RT, RB, Y, X, B, A, R3];

fn piece_of(bit: u32) -> Piece {
    match bit {
        LT => Piece::TriggerLeft,
        RT => Piece::TriggerRight,
        LB => Piece::BumperLeft,
        RB => Piece::BumperRight,
        L3 => Piece::StickLeft,
        R3 => Piece::StickRight,
        A => Piece::South,
        B => Piece::East,
        X => Piece::West,
        Y => Piece::North,
        VIEW => Piece::View,
        START => Piece::Menu,
        SHARE => Piece::Share,
        _ => Piece::Cross,
    }
}

/// How far each control turns the controller to be seen: about its height, then its width. A
/// handheld's triggers hide behind its shoulders, so it leans further for them.
fn turn_to(bit: u32, handheld: bool) -> Vec2 {
    match bit {
        LT if handheld => vec2(0.32, 0.70),
        RT if handheld => vec2(-0.32, 0.70),
        LT => vec2(0.32, 0.50),
        RT => vec2(-0.32, 0.50),
        LB => vec2(0.26, 0.22),
        RB => vec2(-0.26, 0.22),
        L3 => vec2(0.20, -0.06),
        VIEW | START | SHARE => vec2(0., -0.14),
        R3 => vec2(-0.12, -0.12),
        A | B | X | Y => vec2(-0.20, -0.06),
        _ => vec2(0.14, -0.12),
    }
}

fn what(bit: u32, binds: &Binds) -> Option<SharedString> {
    match bit {
        A => Some(crate::t::keys_pad_click()),
        L3 => Some(crate::t::keys_pad_move()),
        R3 => Some(crate::t::keys_pad_scroll()),
        LT => Some(crate::t::keys_pad_slow()),
        RT => Some(crate::t::keys_pad_fast()),
        UP => Some(crate::t::keys_pad_arrows()),
        SHARE if binds.get(PadAction::Clip) == SHARE && binds.get(PadAction::Shot) == SHARE => Some(crate::t::keys_pad_capture()),
        _ => binds.single(bit).map(PadAction::label),
    }
}

/// What is printed by a control, where that isn't plain from the drawing.
fn printed(bit: u32, kind: Kind) -> Option<&'static str> {
    match (bit, kind) {
        (LT | RT, _) => Some(trigger_name(bit == RT, kind)),
        (LB | RB | VIEW | START | SHARE, _) => Some(button_name(bit, kind)),
        _ => None,
    }
}

fn layout_of(kind: Kind, share: bool) -> Layout {
    match kind {
        Kind::PlayStation => LEVEL,
        Kind::Deck => HANDHELD,
        _ => Layout { share: share.then_some(SHARE_AT), ..OFFSET },
    }
}

#[derive(Clone, Copy, Default)]
struct Spring {
    x: f32,
    v: f32,
}

impl Spring {
    /// True if it moved, or is still to.
    fn step(&mut self, to: f32, stiff: f32, damp: f32, dt: f32) -> bool {
        if self.x == to && self.v == 0. {
            return false;
        }
        let steps = (dt / 0.004).ceil().max(1.);
        let h = dt / steps;
        for _ in 0..steps as u32 {
            self.v += ((to - self.x) * stiff * stiff - self.v * 2. * damp * stiff) * h;
            self.x += self.v * h;
        }
        if (to - self.x).abs() < 4e-4 && self.v.abs() < 4e-3 {
            *self = Spring { x: to, v: 0. };
        }
        true
    }
}

/// Eases towards `to`, quicker on the way up. True if it moved, or is still to.
fn ease(x: &mut f32, to: f32, up: f32, down: f32, dt: f32) -> bool {
    if *x == to {
        return false;
    }
    *x += (to - *x) * (1. - (-dt / if to > *x { up } else { down }).exp());
    if (to - *x).abs() < 0.004 {
        *x = to;
    }
    true
}

/// Moves rows apart until none is nearer than `gap` to the next, each as little as that takes.
fn spread(mut rows: Vec<f32>, gap: f32, top: f32, bottom: f32) -> Vec<f32> {
    for _ in 0..200 {
        let mut moved = 0f32;
        for i in 1..rows.len() {
            let short = gap - (rows[i] - rows[i - 1]);
            if short > 0.01 {
                rows[i - 1] -= short * 0.5;
                rows[i] += short * 0.5;
                moved = moved.max(short);
            }
        }
        rows.iter_mut().for_each(|y| *y = y.clamp(top, bottom));
        if moved < 0.05 {
            break;
        }
    }
    rows
}

/// How a trigger sinks and turns about its hinge when pressed `v` of the way.
fn squeezed(v: f32) -> (Vec3, Quat) {
    (Vec3::NEG_Y * 0.012 * v, Quat::from_rotation_x(-0.21 * v))
}

struct Drag {
    from: Vec2,
    base: Vec2,
    moved: bool,
}

pub struct Stage {
    pointer: Entity<Pointer>,
    live: Entity<Live>,
    kind: Kind,
    layout: Layout,
    places: [Vec3; PIECES],
    made: Option<Made>,
    center: Vec3,
    ready: bool,
    /// No GPU to draw with: the page lists the buttons alone.
    failed: bool,
    born: Option<Instant>,
    last: Option<Instant>,
    /// Which controls the page's rows, the callouts and the mouse over the drawing point at.
    row: u32,
    label: u32,
    over: u32,
    origin: Rc<Cell<gpui::Point<Pixels>>>,
    /// How wide the page is.
    room: Rc<Cell<f32>>,
    drag: Option<Drag>,
    lean: [Spring; 2],
    sticks: [[Spring; 2]; 2],
    cross: [Spring; 2],
    push: [f32; PIECES],
    glow: [f32; PIECES],
    frame: Option<Arc<RenderImage>>,
    /// How the frame shown, and the one being drawn, are turned.
    shown: Quat,
    drawing: Option<Quat>,
    dirty: bool,
}

impl Stage {
    /// `room` is about how wide the page will be, until it has been laid out.
    pub fn new(pointer: Entity<Pointer>, live: Entity<Live>, room: Pixels, cx: &mut Context<Self>) -> Self {
        cx.observe(&live, |_, _, cx| cx.notify()).detach();
        cx.observe(&pointer, |_, _, cx| cx.notify()).detach();
        pointer.update(cx, |p, _| p.trying = true);
        cx.on_release(|this, cx| {
            this.pointer.update(cx, |p, _| p.trying = false);
            if let Some(frame) = this.frame.take() {
                cx.drop_image(frame, None);
            }
        })
        .detach();
        Self {
            pointer,
            live,
            kind: Kind::None,
            layout: OFFSET,
            places: [Vec3::ZERO; PIECES],
            made: None,
            center: Vec3::ZERO,
            ready: false,
            failed: false,
            born: None,
            last: None,
            row: 0,
            label: 0,
            over: 0,
            origin: Default::default(),
            room: Rc::new(Cell::new(room.into())),
            drag: None,
            lean: Default::default(),
            sticks: Default::default(),
            cross: Default::default(),
            push: [0.; PIECES],
            glow: [0.; PIECES],
            frame: None,
            shown: Quat::IDENTITY,
            drawing: None,
            dirty: false,
        }
    }

    /// Sculpts the controller that is connected, unless it already stands here.
    fn sculpt(&mut self, kind: Kind, share: bool, cx: &mut Context<Self>) {
        let layout = layout_of(kind, share);
        if kind == Kind::None || (self.kind == kind && self.layout.share == layout.share) {
            return;
        }
        self.kind = kind;
        self.layout = layout;
        self.places = sculpt::places(self.layout);
        self.ready = false;
        self.drawing = None;
        // The last body must not stand under this one's labels.
        if let Some(frame) = self.frame.take() {
            cx.drop_image(frame, None);
        }
        self.born = None;
        self.lean[0] = Spring { x: if cx.reduce_motion() { 0. } else { -1.1 }, v: 0. };
        let (wake, mut woken) = futures::channel::mpsc::unbounded();
        let layout = self.layout;
        let names = [A, B, X, Y].map(|b| (button_name(b, kind), button_ink(b, kind).unwrap_or([234; 3])));
        // Tests lay the stage out without a GPU.
        self.made = (!cfg!(test)).then(|| Made::new(move || sculpt::build(layout, names, mark()), wake));
        cx.spawn(async move |this, cx| {
            while woken.next().await.is_some() {
                if this.update(cx, |s, cx| s.take(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    fn take(&mut self, cx: &mut Context<Self>) {
        while let Some(out) = self.made.as_ref().and_then(Made::take) {
            match out {
                Out::Ready { center, .. } => {
                    self.center = center;
                    self.ready = true;
                    self.dirty = true;
                    self.last = None;
                }
                Out::Failed(_) | Out::Unavailable => {
                    self.failed = true;
                    self.pointer.update(cx, |p, _| p.trying = false);
                }
                Out::Frame { w, h, bgra } => {
                    if let Some(pivot) = self.drawing.take() {
                        self.shown = pivot;
                    }
                    let Some(buf) = image::RgbaImage::from_raw(w, h, bgra) else { continue };
                    self.born.get_or_insert_with(Instant::now);
                    if let Some(old) = self.frame.replace(Arc::new(RenderImage::new(vec![image::Frame::new(buf)]))) {
                        cx.drop_image(old, None);
                    }
                }
            }
        }
        cx.notify();
    }

    /// Moves everything `dt` on towards what is held and pointed at. True while it still moves.
    fn step(&mut self, pad: &Pad, hint: u32, beat: Option<f32>, calm: bool, dt: f32) -> bool {
        let on = |mask: u32| (pad.buttons & mask != 0) as u8 as f32;
        let axis = |plus: u32, minus: u32| on(plus) - on(minus);
        let tilt = [pad.left, pad.right].map(|[x, y]| x.hypot(y).min(1.));
        let mut moving = false;

        let (mut turn, mut weight) = (Vec2::ZERO, 0.);
        for bit in [LT, RT, LB, RB, L3, R3, UP, VIEW, START, SHARE, A, B, X, Y] {
            let bits = if bit == UP { CROSS } else { bit };
            let pressed = match bit {
                LT => pad.lt,
                RT => pad.rt,
                _ => on(bits),
            };
            let hinted = hint & bits != 0;
            let piece = piece_of(bit) as usize;
            let lit = match bit {
                LT | RT if pressed > 0. => 0.3 + 0.7 * pressed,
                L3 => pressed.max(tilt[0] * 0.3),
                R3 => pressed.max(tilt[1] * 0.3),
                _ => pressed,
            };
            let lit = if hinted { lit.max(beat.unwrap_or(0.55)) } else { lit };
            moving |= ease(&mut self.glow[piece], lit, 0.025, 0.12, dt);
            moving |= ease(&mut self.push[piece], pressed, 0.016, 0.05, dt);
            let pull = if hinted { 1. } else { pressed * 0.55 };
            turn += turn_to(bit, self.layout.handheld) * pull;
            weight += pull;
        }
        turn /= weight.max(1.);
        let steer = vec2(pad.left[0] + pad.right[0] * 0.5, pad.left[1] + pad.right[1] * 0.5) * vec2(0.15, 0.11);
        let mut to = if calm { Vec2::ZERO } else { turn + steer };
        if let Some(drag) = self.drag.as_ref().filter(|d| d.moved) {
            to = drag.base;
        }
        let (stiff, damp) = if self.drag.is_some() { (26., 1.) } else { (8.5, 0.72) };
        moving |= self.lean[0].step(to.x, stiff, damp, dt);
        moving |= self.lean[1].step(to.y, stiff, damp, dt);
        for (stick, at) in self.sticks.iter_mut().zip([pad.left, pad.right]) {
            moving |= stick[0].step(at[0], 55., 0.7, dt);
            moving |= stick[1].step(at[1], 55., 0.7, dt);
        }
        moving |= self.cross[0].step(axis(RIGHT, LEFT), 60., 0.8, dt);
        moving |= self.cross[1].step(axis(DOWN, UP), 60., 0.8, dt);
        moving
    }

    fn pivot(&self) -> Quat {
        Quat::from_euler(EulerRot::XYZ, self.rest() + self.lean[1].x, self.lean[0].x, 0.)
    }

    /// How far it leans at rest: enough for the triggers to show over the bumpers.
    fn rest(&self) -> f32 {
        if self.layout.handheld { 0.46 } else { 0.44 }
    }

    /// Where it is seen from. A handheld is less tall, so it stands nearer the callouts above it.
    fn eye(&self) -> Vec3 {
        if self.layout.handheld { vec3(0., -0.3, 6.1) } else { vec3(0., 0., 5.15) }
    }

    fn staged(&self) -> Staged {
        let mut pose: Vec<Trs> = self.places.iter().map(|&t| Trs { t, r: Quat::IDENTITY, s: Vec3::ONE }).collect();
        for (piece, travel) in [
            (Piece::South, 0.034),
            (Piece::East, 0.034),
            (Piece::West, 0.034),
            (Piece::North, 0.034),
            (Piece::StickLeft, 0.03),
            (Piece::StickRight, 0.03),
            (Piece::View, 0.016),
            (Piece::Menu, 0.016),
            (Piece::Share, 0.016),
        ] {
            pose[piece as usize].t.z -= travel * self.layout.size * self.push[piece as usize];
        }
        for piece in [Piece::BumperLeft, Piece::BumperRight] {
            pose[piece as usize].t -= vec3(0., 0.024, 0.02) * self.push[piece as usize];
        }
        for piece in [Piece::TriggerLeft, Piece::TriggerRight] {
            let (sink, turn) = squeezed(self.push[piece as usize]);
            pose[piece as usize].r = turn;
            pose[piece as usize].t += sink;
        }
        for (piece, [x, y], most) in [(Piece::StickLeft, self.sticks[0], 0.36), (Piece::StickRight, self.sticks[1], 0.36), (Piece::Cross, self.cross, 0.12)] {
            pose[piece as usize].r = Quat::from_rotation_x(y.x * most) * Quat::from_rotation_y(x.x * most);
        }

        let ink = c(ACCENT).to_rgb();
        // Light mixes on top of the shell's own, so a pale accent has to be deepened to keep its hue.
        let ink = [ink.r, ink.g, ink.b].map(|v| (srgb_to_linear(v) - 0.15).max(0.) * 0.7);
        let mut glow = vec![[0.; 4]; PIECES];
        let mut lamps: Vec<(f32, Lamp)> = Vec::new();
        for (i, &lit) in self.glow.iter().enumerate().filter(|(_, lit)| **lit > 0.) {
            // A stick lights its well more than itself, or its shape is lost.
            let own = if i == Piece::StickLeft as usize || i == Piece::StickRight as usize { lit * 0.45 } else { lit };
            glow[i] = [ink[0] * own, ink[1] * own, ink[2] * own, own];
            let (off, reach, power) = if i == Piece::BumperLeft as usize || i == Piece::BumperRight as usize {
                (vec3(0., 0., 0.3), 0.8, 5.)
            } else if i == Piece::TriggerLeft as usize || i == Piece::TriggerRight as usize {
                (vec3(0., 0.22, 0.42), 0.6, 2.5)
            } else {
                (Vec3::Z * 0.13, 0.44, 5.)
            };
            lamps.push((lit, Lamp { at: self.places[i] + off, reach: reach * self.layout.size.sqrt(), rgb: ink.map(|v| v * power * lit) }));
        }
        let guide = Piece::Guide as usize;
        glow[guide] = [ink[0] * 1.4, ink[1] * 1.4, ink[2] * 1.4, 0.];
        lamps.sort_by(|a, b| b.0.total_cmp(&a.0));
        lamps.truncate(4);
        if lamps.len() < 4 && !self.layout.handheld {
            lamps.push((0., Lamp { at: self.places[guide] + Vec3::Z * 0.10, reach: 0.34, rgb: ink.map(|v| v * 1.4) }));
        }
        let mut lit = [Lamp::default(); 4];
        for (to, (_, lamp)) in lit.iter_mut().zip(lamps) {
            *to = lamp;
        }
        Staged { pose, glow, lamps: lit }
    }

    fn submit(&mut self, scale: f32) {
        let Some(made) = self.made.as_ref().filter(|_| self.ready && self.dirty && self.drawing.is_none()) else { return };
        let scale = scale.clamp(1., 2.);
        let pivot = self.pivot();
        made.draw(Shot {
            w: (W * scale) as u32,
            h: (H * scale) as u32,
            pivot,
            distance: 0.,
            cam: Some((self.eye(), Vec3::NEG_Z)),
            clip: None,
            staged: Some(self.staged()),
        });
        self.drawing = Some(pivot);
        self.dirty = false;
    }

    /// Where a point of the controller is on the stage, as the frame shown has it turned.
    fn project(&self, p: Vec3) -> Vec2 {
        self.seen(self.shown * (p - self.center))
    }

    fn seen(&self, turned: Vec3) -> Vec2 {
        let q = turned - self.eye();
        let k = H * 0.5 / (FOV.to_radians() * 0.5).tan() / -q.z;
        vec2(W * 0.5 + q.x * k, H * 0.5 - q.y * k)
    }

    /// The point of a control its line ends on, clear of what is printed there.
    fn anchor(&self, bit: u32) -> Vec3 {
        let k = self.layout.size;
        let off = match bit {
            LT | RT if self.layout.handheld => vec3(0., 0.12, -0.17),
            LT | RT => vec3(0., 0.16, -0.33),
            LB if self.layout.handheld => vec3(-0.06, 0.10, 0.09),
            RB if self.layout.handheld => vec3(0.06, 0.10, 0.09),
            LB => vec3(-0.12, 0.06, 0.14),
            RB => vec3(0.12, 0.06, 0.14),
            // A handheld's sticks have the other controls beside them, so their lines come from below.
            L3 if self.layout.handheld => vec3(-0.17, -0.18, 0.17) * k,
            R3 if self.layout.handheld => vec3(0.17, -0.18, 0.17) * k,
            L3 => vec3(-0.205, 0., 0.16),
            R3 => vec3(0.185, -0.09, 0.16),
            UP => vec3(-0.19, 0., 0.05) * k,
            A | B => vec3(0.085, -0.03, 0.05) * k,
            X => vec3(0.07, 0.05, 0.05) * k,
            Y => vec3(0.085, 0.03, 0.05) * k,
            _ if self.layout.handheld => vec3(0., 0.02, 0.02) * k,
            _ => vec3(0., 0.058, 0.02),
        };
        let off = if matches!(bit, LT | RT) {
            let (sink, turn) = squeezed(self.push[piece_of(bit) as usize]);
            sink + turn * off
        } else {
            off
        };
        self.places[piece_of(bit) as usize] + off
    }

    /// The control under a point of the stage.
    fn at(&self, p: Vec2) -> u32 {
        let near = |bit: &u32| self.project(self.places[piece_of(*bit) as usize]).distance(p);
        let reach = |bit: u32| match bit {
            L3 | R3 | UP => 24. * self.layout.size,
            LT | RT | LB | RB => 24.,
            _ => 13. * self.layout.size.max(0.9),
        };
        let share = self.layout.share.map(|_| SHARE);
        [A, B, X, Y, VIEW, START, UP, L3, R3, LB, RB, LT, RT].into_iter().chain(share).find(|b| near(b) < reach(*b)).unwrap_or(0)
    }

    fn callouts(&self, binds: &Binds) -> Vec<Callout> {
        let mut calls = Vec::new();
        for (side, bits) in [(Side::Left, &LEFT_SIDE[..]), (Side::Right, &RIGHT_SIDE[..])] {
            let mut named: Vec<(u32, SharedString)> = bits.iter().filter_map(|&b| Some((b, what(b, binds)?))).collect();
            named.sort_by(|a, b| self.home(a.0).total_cmp(&self.home(b.0)));
            let edge = if side == Side::Left { COLUMN + 4. } else { W - COLUMN - 4. };
            let inward = if side == Side::Left { 14. } else { -14. };
            // Rows sit level with their controls where they can, and never on top of each other.
            let rows = spread(named.iter().map(|(b, _)| self.home(*b)).collect(), 31., 46., H - 44.);
            for ((bit, text), y) in named.into_iter().zip(rows) {
                let end = self.project(self.anchor(bit));
                let mut path = vec![vec2(edge, y), vec2(edge + inward, y)];
                if bit == X {
                    // Between the two buttons in its way.
                    let mid = self.places[Piece::North as usize].midpoint(self.places[Piece::East as usize]);
                    let out = (mid - self.places[Piece::West as usize].midpoint(self.places[Piece::East as usize])) * vec3(1., 1., 0.);
                    path.push(self.project(mid + out * 1.2 + Vec3::Z * 0.05));
                    path.push(self.project(mid - out * 0.45 + Vec3::Z * 0.05));
                }
                path.push(end);
                let left = if side == Side::Left { 0. } else { W - COLUMN };
                calls.push(Callout { mask: bit, text, side, at: vec2(left, y), wide: COLUMN, lines: vec![path] });
            }
        }
        // A pad leaves the space between its grips to a pair's callout.
        let up = self.layout.handheld;
        for (bit, side) in [(VIEW, Side::Left), (START, Side::Right)] {
            let Some(text) = what(bit, binds) else { continue };
            let end = self.project(self.anchor(bit));
            let out = if side == Side::Left { -1. } else { 1. };
            let room = if up { 96. } else { 24. };
            let x = W * 0.5 + out * ((end.x - W * 0.5) * out).max(room);
            let left = if side == Side::Left { x - 8. - 190. } else { x + 8. };
            calls.push(Callout { mask: bit, text, side, at: vec2(left, 12.), wide: 190., lines: vec![vec![vec2(x + out * 5., 12.), vec2(x, 12.), vec2(x, 30.), end]] });
        }
        // Two held together share one line; the rows below the drawing list any other pairs.
        let pair = binds.pairs().next();
        let share = self.layout.share.and_then(|_| what(SHARE, binds));
        let y = H - 12.;
        // With a button of its own between them to tell of, each keeps to its side below.
        let slot = |out: f32| [vec2(W * 0.5 + out * 10., y - 20.), vec2(W * 0.5 + out * 10., y), vec2(W * 0.5 + out * 15., y)];
        let beside = |out: f32| vec2(if out < 0. { W * 0.5 - 18. - 250. } else { W * 0.5 + 18. }, y);
        if let Some((action, mask)) = pair {
            let (text, bits) = (action.label(), super::binds::bits(mask).collect::<Vec<_>>());
            let low = |b: &u32| self.anchor(*b) - if !up && matches!(*b, VIEW | START) { Vec3::Y * 0.116 } else { Vec3::ZERO };
            let ends = [self.project(low(&bits[0])), self.project(low(&bits[1]))];
            let middle = low(&bits[0]).midpoint(low(&bits[1]));
            let (side, at, wide, lines) = if up {
                let join = vec2(W * 0.5, ends[0].y.min(ends[1].y) - 28.);
                (Side::Middle, vec2(W * 0.5 - 88., 12.), 176., vec![vec![ends[0], join, vec2(W * 0.5, 24.)], vec![ends[1], join]])
            } else if share.is_none() {
                let join = self.project(middle - vec3(0., 0.17, 0.));
                (Side::Middle, vec2(W * 0.5 - 150., y), 300., vec![vec![ends[0], join, vec2(W * 0.5, y - 11.)], vec![ends[1], join]])
            } else {
                // Across above the Share button and down past its side, so no line crosses its own.
                let (view, menu) = (self.places[Piece::View as usize], self.places[Piece::Menu as usize]);
                let small = mask == VIEW | START;
                let bend = self.project(if small { view + vec3(0.135, -0.25, 0.) } else { middle - vec3(0.07, 0.17, 0.) });
                let over = if small { vec![self.project(menu - Vec3::X * 0.062), self.project(view + Vec3::X * 0.062)] } else { vec![ends[1], bend] };
                (Side::Left, beside(-1.), 250., vec![[vec![ends[0], bend], slot(-1.).to_vec()].concat(), over])
            };
            calls.push(Callout { mask, text, side, at, wide, lines });
        }
        if let Some(text) = share {
            let at = self.places[Piece::Share as usize];
            let [low, corner, end] = slot(1.);
            let line = vec![end, corner, low, self.project(at + vec3(0.073, -0.144, 0.)), self.project(at - Vec3::Y * 0.045)];
            calls.push(Callout { mask: SHARE, text, side: Side::Right, at: beside(1.), wide: 250., lines: vec![line] });
        }
        calls
    }

    /// A control's height on the stage at rest, which its callout keeps while the rest turns.
    fn home(&self, bit: u32) -> f32 {
        let q = Quat::from_rotation_x(self.rest()) * (self.anchor(bit) - self.center);
        let lift = match bit {
            X => 0.13,
            Y => 0.10,
            L3 | R3 if self.layout.handheld => -0.3,
            _ => 0.,
        };
        self.seen(q + Vec3::Y * lift).y
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Left,
    Right,
    Middle,
}

struct Callout {
    mask: u32,
    text: SharedString,
    side: Side,
    at: Vec2,
    wide: f32,
    lines: Vec<Vec<Vec2>>,
}

/// Whether a callout's control is in use, and for a pair both halves of it.
fn held(pad: &Pad, mask: u32) -> bool {
    match mask {
        LT => pad.lt > 0.,
        RT => pad.rt > 0.,
        L3 => pad.left != [0.; 2],
        R3 => pad.right != [0.; 2],
        UP => pad.buttons & CROSS != 0,
        _ => pad.buttons & mask == mask,
    }
}

/// Vector's mark as light: how brightly each pixel of the middle button glows.
fn mark() -> Image {
    const SIZE: u32 = 256;
    let rgba = crate::tray::mark(SIZE).chunks_exact(4).flat_map(|p| [p[3], p[3], p[3], 255]).collect();
    Image { w: SIZE, h: SIZE, rgba }
}

fn stroke(window: &mut Window, o: gpui::Point<Pixels>, points: &[Vec2], width: f32, color: gpui::Hsla) {
    let at = |p: Vec2| o + point(px(p.x), px(p.y));
    let mut b = PathBuilder::stroke(px(width));
    b.move_to(at(points[0]));
    points[1..].iter().for_each(|&p| b.line_to(at(p)));
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let runs = window.animations_run();
        let (kind, binds, recording) = {
            let pointer = self.pointer.read(cx);
            let (_, binds, recording) = pointer.state();
            (pointer.face(), binds.clone(), recording)
        };
        self.sculpt(kind, binds.shares(), cx);
        if self.failed {
            return div().into_any_element();
        }
        // Another window's input is none of this one's business.
        let pad = if window.is_window_active() { self.live.read(cx).0 } else { Pad::default() };
        let hint = recording.map_or(self.row | self.label | self.over, |a| binds.get(a));
        let now = Instant::now();
        let dt = self.last.map_or(0., |l| (now - l).as_secs_f32()).min(0.1);
        let calm = cx.reduce_motion();
        let beat = (recording.is_some() && !calm).then(|| 0.5 + 0.3 * (self.born.map_or(0., |b| b.elapsed().as_secs_f32()) * 5.).sin());
        if self.ready && runs {
            let moving = self.step(&pad, hint, beat, calm, dt) || beat.is_some();
            self.dirty |= moving;
            // Each frame drawn asks for the next; at rest the clock stops with them.
            self.last = moving.then_some(now);
        }
        self.submit(window.scale_factor());
        let fade = self.born.map_or(0., |b| (b.elapsed().as_secs_f32() / 0.3).min(1.));
        if self.born.is_some() && fade < 1. {
            window.request_animation_frame();
        }

        let (room, stage) = (self.room.clone(), cx.entity_id());
        let measure = canvas(
            move |bounds, _, cx| {
                let wide = f32::from(bounds.size.width);
                if (room.replace(wide) >= LABELLED) != (wide >= LABELLED) {
                    cx.defer(move |cx| cx.notify(stage));
                }
            },
            |_, _, _, _| {},
        );
        let labelled = self.room.get() >= LABELLED;
        let (top, tall) = self.crop(labelled);
        // Out of the flow, so a page narrower than the stage isn't stretched by it.
        let place = div().debug_selector(|| "pad-stage".into()).relative().w_full().h(px(tall)).mb(px(12.)).child(measure.absolute().size_full());
        let mut el = div().absolute().top(px(-top)).left(relative(0.5)).ml(px(-W / 2.)).w(px(W)).h(px(H)).opacity(fade);
        let Some(frame) = self.frame.clone() else { return place.into_any_element() };
        let calls = if labelled { self.callouts(&binds) } else { Vec::new() };
        let lit = |mask: u32| hint == mask || held(&pad, mask);
        let lines: Vec<(Vec<Vec<Vec2>>, bool)> = calls.iter().map(|call| (call.lines.clone(), lit(call.mask))).collect();
        let origin = self.origin.clone();
        el = el.child(
            canvas(
                move |bounds, _, _| origin.set(bounds.origin),
                move |bounds: Bounds<Pixels>, _, window, _| {
                    let _ = window.paint_image(bounds, bounds, Corners::default(), frame, 0, false);
                    for (paths, lit) in &lines {
                        let color = if *lit { c(ACCENT) } else { white_a(0.34) };
                        for path in paths {
                            stroke(window, bounds.origin, path, if *lit { 1.5 } else { 1. }, color);
                        }
                    }
                    for (paths, lit) in &lines {
                        for path in paths {
                            // The end on the controller: a pair's lines start there.
                            let pair = paths.len() == 2;
                            let Some(end) = (if pair { path.first() } else { path.last() }) else { continue };
                            let r = if *lit { 3. } else { 2.25 };
                            let dot = Bounds::centered_at(bounds.origin + point(px(end.x), px(end.y)), gpui::size(px(r * 2.), px(r * 2.)));
                            window.paint_quad(gpui::fill(dot, if *lit { c(ACCENT) } else { c(0xd8d8d8) }).corner_radii(px(r)));
                        }
                    }
                },
            )
            .absolute()
            .size_full(),
        );
        for (i, call) in calls.into_iter().enumerate() {
            let on = lit(call.mask);
            let mask = call.mask;
            let name = if mask.count_ones() == 1 { printed(mask, kind).unwrap_or_default().into() } else if call.wide > 176. { mask_name(mask, kind) } else { String::new() };
            let words = if name.is_empty() { call.text } else { format!("{name}  {}", call.text).into() };
            let faint = HighlightStyle { color: Some(if on { c(ACCENT) } else { white_a(0.45) }), font_weight: Some(FontWeight::BOLD), ..Default::default() };
            let words = StyledText::new(words).with_highlights((!name.is_empty()).then_some((0..name.len(), faint)));
            el = el.child(
                div()
                    .id(("pad-call", i))
                    .debug_selector(move || format!("pad-call-{i}"))
                    .absolute()
                    .left(px(call.at.x))
                    .top(px(call.at.y - ROW / 2.))
                    .w(px(call.wide))
                    .h(px(ROW))
                    .flex()
                    .items_center()
                    .map(|d| match call.side {
                        Side::Left => d.justify_end(),
                        Side::Right => d,
                        Side::Middle => d.justify_center(),
                    })
                    .text_size(px(11.5))
                    .line_height(px(13.))
                    .text_color(if on { c(ACCENT) } else { white_a(0.78) })
                    .on_hover(cx.listener(move |s, over: &bool, _, cx| {
                        s.label = if *over { mask } else { 0 };
                        cx.notify();
                    }))
                    .child(div().min_w_0().line_clamp(2).when(call.side == Side::Left, |d| d.text_right()).child(words)),
            );
        }
        let from = top.max(28.);
        el = el.child(
            div()
                .id("pad-model")
                .debug_selector(|| "pad-model".into())
                .absolute()
                .left(px(COLUMN))
                .top(px(from))
                .w(px(W - COLUMN * 2.))
                .h(px(if labelled && !self.layout.handheld { H - 50. } else { top + tall - from }))
                .cursor(if self.over != 0 { CursorStyle::PointingHand } else { CursorStyle::OpenHand })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|s, e: &MouseDownEvent, _, _| {
                        s.drag = Some(Drag { from: s.local(e.position), base: vec2(s.lean[0].x, s.lean[1].x), moved: false });
                    }),
                )
                .on_mouse_move(cx.listener(|s, e: &MouseMoveEvent, _, cx| s.follow(s.local(e.position), cx)))
                .on_mouse_up(MouseButton::Left, cx.listener(|s, _, _, cx| s.let_go(cx)))
                .on_hover(cx.listener(|s, over: &bool, _, cx| {
                    if !over {
                        s.drag = None;
                        s.over = 0;
                        cx.notify();
                    }
                })),
        );
        place.child(el).into_any_element()
    }
}

impl Stage {
    /// The part of the stage's height the page makes room for, from its top and how much: a
    /// handheld has nothing below its body, and without callouts there is only the body.
    fn crop(&self, labelled: bool) -> (f32, f32) {
        match (labelled, self.layout.handheld) {
            (true, false) => (0., H),
            (true, true) => (0., 262.),
            (false, false) => (30., 260.),
            (false, true) => (50., 190.),
        }
    }

    /// Where the mouse is on the stage.
    fn local(&self, at: gpui::Point<Pixels>) -> Vec2 {
        let o = self.origin.get();
        vec2(f32::from(at.x - o.x), f32::from(at.y - o.y))
    }

    /// Points at the control under the mouse, or turns the controller with a drag.
    fn follow(&mut self, at: Vec2, cx: &mut Context<Self>) {
        if let Some(drag) = self.drag.as_mut() {
            let by = at - drag.from;
            if drag.moved || by.length() > 4. {
                drag.moved = true;
                drag.from = at;
                drag.base = (drag.base + by * 0.009).clamp(vec2(-1.3, -0.9), vec2(1.3, 0.9));
                self.over = 0;
                cx.notify();
            }
            return;
        }
        let bit = self.at(at);
        if self.over != bit {
            self.over = bit;
            cx.notify();
        }
    }

    /// A click on a control sets the button of what it does.
    fn let_go(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else { return };
        cx.notify();
        if drag.moved {
            return;
        }
        let action = self.pointer.read(cx).state().1.single(self.at(drag.from));
        if let Some(action) = action {
            self.pointer.update(cx, |p, cx| p.record(action, cx));
        }
    }

    /// A row of the page was pointed at, or left.
    pub fn row(&mut self, mask: u32, over: bool, cx: &mut Context<Self>) {
        if over || self.row == mask {
            self.row = if over { mask } else { 0 };
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_spread_in_order_and_kept_on_the_stage() {
        let rows = spread(vec![50., 52., 53., 200., 300.], 30., 46., 306.);
        assert!(rows.windows(2).all(|w| w[1] - w[0] > 29.), "{rows:?}");
        assert!(rows[0] >= 46. && rows[4] <= 306., "{rows:?}");
        assert_eq!(rows[3], 200.);
    }

    #[test]
    fn springs_settle_exactly_and_then_rest() {
        let mut s = Spring::default();
        let frames = (0..600).take_while(|_| s.step(1., 8.5, 0.72, 0.016)).count();
        assert!((10..200).contains(&frames), "{frames}");
        assert_eq!((s.x, s.v), (1., 0.));
        let mut x = 0.;
        while ease(&mut x, 1., 0.025, 0.12, 0.016) {}
        assert_eq!(x, 1.);
    }

    /// The margins the settings page keeps around its column at its narrowest.
    struct Page(gpui::AnyView);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().px(px(18.)).flex().flex_col().child(self.0.clone())
        }
    }

    const WIDTHS: [f32; 6] = [1360., 1024., 712., 588., 480., 360.];

    #[gpui::test]
    fn the_controller_tab_draws_its_controller_in_a_window_of_any_width(cx: &mut gpui::TestAppContext) {
        crate::backend::fixture_runtime();
        let panel = cx.update(crate::pad::panel);
        let window = cx.add_window(|_, _| Page(panel));
        let mut cx = gpui::VisualTestContext::from_window(window.into(), cx);
        for wide in WIDTHS {
            cx.simulate_resize(gpui::size(px(wide), px(640.)));
            cx.run_until_parked();
            let stage = cx.debug_bounds("pad-stage").unwrap_or_else(|| panic!("no controller at {wide}"));
            assert_eq!(stage.size.width, px(wide - 36.));
            assert_eq!(stage.size.height, px(if wide - 36. >= LABELLED { H } else { 260. }));
        }
    }

    #[gpui::test]
    fn callouts_stand_beside_the_controller_only_where_they_fit(cx: &mut gpui::TestAppContext) {
        crate::backend::fixture_runtime();
        let stage = cx.update(|cx| {
            let pointer = crate::pad::cursor(cx);
            let live = cx.new(|_| Live(Pad::default()));
            cx.new(|cx| Stage::new(pointer, live, px(0.), cx))
        });
        let window = cx.add_window(|_, _| Page(stage.clone().into()));
        let mut cx = gpui::VisualTestContext::from_window(window.into(), cx);
        cx.run_until_parked();
        stage.update(&mut cx, |s, cx| {
            s.frame = Some(Arc::new(RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(1, 1))])));
            cx.notify();
        });
        for wide in WIDTHS.into_iter().chain([1024.]) {
            cx.simulate_resize(gpui::size(px(wide), px(640.)));
            cx.run_until_parked();
            let within = |b: Bounds<Pixels>| b.left() >= px(0.) && b.right() <= px(wide);
            let model = cx.debug_bounds("pad-model").unwrap();
            assert!(within(model) && (f32::from(model.center().x) - wide / 2.).abs() < 1., "{wide} {model:?}");
            let call = cx.debug_bounds("pad-call-0");
            assert_eq!(call.is_some(), wide - 36. >= LABELLED, "{wide}");
            assert!(call.is_none_or(within), "{wide} {call:?}");
        }
    }
}

//! One model on screen: its turntable (a drag turns the model about the view's own axes, a
//! flick coasts, the wheel zooms), its pedestal spin, its animation clock, and the last frame
//! the engine drew for it.

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use web_time::Instant;

use glam::{Quat, Vec3};
use gpui::RenderImage;

use super::{Clip, Job, Out, Shot, Src};

const SPIN_PER_PX: f32 = 0.01;
/// Per ms: a flick coasts for about half a second.
const SPIN_DECAY: f32 = 0.0045;
/// The pedestal: an untouched model turns about its vertical axis, a turn in about 18 s, at 30 fps.
const PEDESTAL_SPEED: f32 = 0.35;
const PEDESTAL_FRAME: f32 = 1. / 30.;
pub const SPEEDS: [f32; 4] = [0.25, 0.5, 1., 2.];
const FADE: f32 = 0.25;
/// Free Roam: radians per pixel dragged, and model radii flown per second at pace 1.
const LOOK_PER_PX: f32 = 0.004;
const FLY: f32 = 0.9;
const FAST: f32 = 4.;
const PACE: (f32, f32) = (1. / 16., 16.);
const PITCH: f32 = 1.55;

pub const FWD: u8 = 1;
pub const BACK: u8 = 2;
pub const LEFT: u8 = 4;
pub const RIGHT: u8 = 8;
pub const UP: u8 = 16;
pub const DOWN: u8 = 32;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Mode {
    /// The camera circles the model; a drag turns the model.
    #[default]
    Orbit,
    /// The camera flies: keys or the stick move it, a drag looks around.
    Roam,
}

#[derive(Clone, Copy)]
struct Roam {
    eye: Vec3,
    yaw: f32,
    pitch: f32,
}

impl Roam {
    fn facing(&self) -> Vec3 {
        Vec3::new(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), -self.yaw.cos() * self.pitch.cos())
    }
}

#[derive(Clone, PartialEq)]
pub enum Phase {
    Loading,
    Ready,
    Failed(String),
    Unavailable,
}

struct Press {
    last: (f32, f32),
    travel: f32,
    at: Instant,
    vel: (f32, f32),
    vel_at: Instant,
}

pub struct View {
    id: u64,
    rx: Receiver<Out>,
    pub phase: Phase,
    pub clips: Vec<Clip>,
    pivot: Quat,
    home: (Quat, f32),
    distance: f32,
    limits: (f32, f32),
    pub playing: bool,
    pub clip: usize,
    time: f32,
    pub speed: f32,
    spinning: bool,
    spun: f32,
    press: Option<Press>,
    coast: Option<((f32, f32), Instant)>,
    pub frame: Option<Arc<RenderImage>>,
    /// The frame as the screen shows it, swapped without a redraw once the view has faded in.
    pub live: Option<gpui::LiveImage>,
    ready_at: Option<Instant>,
    inflight: bool,
    dirty: bool,
    css: (f32, f32),
    px: (u32, u32),
    last: Option<Instant>,
    pub fullscreen: bool,
    pub retired: Vec<Arc<RenderImage>>,
    pub seen: Option<Instant>,
    pub mode: Mode,
    roam: Roam,
    roam_home: Roam,
    radius: f32,
    /// Free Roam's held directions, `FWD`…`DOWN`.
    pub keys: u8,
    pub fast: bool,
    /// The on-screen stick, -1 to 1 each way: x strafes, y flies forward.
    pub stick: (f32, f32),
    /// Free Roam's speed, a multiple of the model's size per second.
    pub pace: f32,
}

fn eye_dir() -> Vec3 {
    Vec3::new(0.6, 0.45, 1.).normalize()
}

fn axes() -> (Vec3, Vec3) {
    let fwd = -eye_dir();
    let right = fwd.cross(Vec3::Y).normalize();
    (right, right.cross(fwd))
}

impl View {
    pub fn new(src: Src, ext: &str, fullscreen: bool, wake: futures::channel::mpsc::UnboundedSender<()>) -> Self {
        let id = super::next_id();
        let (out, rx) = std::sync::mpsc::channel();
        let _ = super::engine().send(Job::Load { id, src, ext: ext.to_string(), out, wake });
        Self {
            id,
            rx,
            phase: Phase::Loading,
            clips: Vec::new(),
            pivot: Quat::IDENTITY,
            home: (Quat::IDENTITY, 1.),
            distance: 1.,
            limits: (0.2, 4.),
            playing: false,
            clip: 0,
            time: 0.,
            speed: 1.,
            spinning: false,
            spun: 0.,
            press: None,
            coast: None,
            frame: None,
            ready_at: None,
            inflight: false,
            dirty: false,
            css: (0., 0.),
            px: (0, 0),
            last: None,
            fullscreen,
            retired: Vec::new(),
            seen: None,
            live: None,
            mode: Mode::Orbit,
            roam: Roam { eye: Vec3::ZERO, yaw: 0., pitch: 0. },
            roam_home: Roam { eye: Vec3::ZERO, yaw: 0., pitch: 0. },
            radius: 1.,
            keys: 0,
            fast: false,
            stick: (0., 0.),
            pace: 1.,
        }
    }

    pub fn ready(&self) -> bool {
        self.phase == Phase::Ready
    }

    /// The canvas fades in over its first quarter second.
    pub fn opacity(&self) -> f32 {
        self.ready_at.map_or(0., |t| (t.elapsed().as_secs_f32() / FADE).min(1.))
    }

    pub fn duration(&self) -> f32 {
        self.clips.get(self.clip).map_or(0., |c| c.duration)
    }

    pub fn time(&self) -> f32 {
        let d = self.duration();
        if d > 0. { self.time.rem_euclid(d) } else { 0. }
    }

    /// Sharp up to about 4 MP: a full screen at 2x would otherwise be 16.
    pub fn set_size(&mut self, w: f32, h: f32, scale: f32) {
        if w < 1. || h < 1. {
            return;
        }
        let dpr = scale.min(2.).min((4e6 / (w * h)).sqrt());
        let px = (((w * dpr).round() as u32).max(1), ((h * dpr).round() as u32).max(1));
        self.css = (w, h);
        if px != self.px {
            self.px = px;
            self.dirty = true;
        }
    }

    fn poll(&mut self) {
        while let Ok(o) = self.rx.try_recv() {
            match o {
                Out::Ready { clips, radius, .. } => {
                    let aspect = if self.css.1 > 0. { self.css.0 / self.css.1 } else { 1. };
                    let fit = super::fit(radius, aspect);
                    self.distance = fit;
                    self.limits = (radius * 1.05, fit * 4.);
                    self.home = (self.pivot, fit);
                    self.radius = radius;
                    self.clips = clips;
                    self.phase = Phase::Ready;
                    self.spinning = true;
                    if self.fullscreen && !self.clips.is_empty() {
                        self.playing = true;
                    }
                    self.dirty = true;
                }
                Out::Failed(text) => self.phase = Phase::Failed(text),
                Out::Unavailable => self.phase = Phase::Unavailable,
                Out::Frame { w, h, bgra } => {
                    self.inflight = false;
                    if let Some(buf) = image::RgbaImage::from_raw(w, h, bgra) {
                        let img = Arc::new(RenderImage::new(vec![image::Frame::new(buf)]));
                        if let Some(live) = &self.live {
                            *live.borrow_mut() = img.clone();
                        }
                        if let Some(old) = self.frame.replace(img) {
                            self.retired.push(old);
                        }
                        self.ready_at.get_or_insert_with(Instant::now);
                    }
                }
            }
        }
    }

    fn submit(&mut self) {
        if !self.dirty || self.inflight || self.phase != Phase::Ready || self.px.0 == 0 {
            return;
        }
        self.dirty = false;
        self.inflight = true;
        let clip = (!self.clips.is_empty()).then(|| (self.clip, self.time()));
        let cam = (self.mode == Mode::Roam).then(|| (self.roam.eye, self.roam.facing()));
        let shot = Shot { w: self.px.0, h: self.px.1, pivot: self.pivot, distance: self.distance, cam, clip, staged: None };
        let _ = super::engine().send(Job::Render { id: self.id, shot });
    }

    /// One frame: true while it moves on its own. `runs` is false while it is off screen, the
    /// window is in the background or idle, or a full-screen view stands in front of it.
    pub fn tick(&mut self, runs: bool) -> bool {
        self.poll();
        let now = Instant::now();
        let dt = self.last.map_or(0., |l| (now - l).as_secs_f32()).min(0.1);
        self.last = Some(now);
        let mut moving = false;
        if runs && self.ready() {
            if self.playing && self.duration() > 0. {
                self.time = (self.time + dt * self.speed).rem_euclid(self.duration());
                self.dirty = true;
                moving = true;
            }
            if self.spinning {
                moving = true;
                self.spun += dt;
                if self.spun >= self.pedestal_frame() {
                    self.pivot = Quat::from_rotation_y(self.spun * PEDESTAL_SPEED) * self.pivot;
                    self.spun = 0.;
                    self.dirty = true;
                }
            }
            if let Some(((vx, vy), t0)) = self.coast {
                let ms = ((now - t0).as_secs_f32() * 1000.).min(50.);
                let k = (-SPIN_DECAY * ms).exp();
                let (vx, vy) = (vx * k, vy * k);
                if vx.hypot(vy) < 0.02 {
                    self.coast = None;
                } else {
                    self.turn(vx * ms, vy * ms);
                    self.coast = Some(((vx, vy), now));
                    moving = true;
                }
            }
        }
        if runs && self.ready() && self.fly(dt) {
            moving = true;
        }
        self.submit();
        moving || (self.ready_at.is_some() && self.opacity() < 1.)
    }

    /// Full screen, the pedestal turns every display frame: its steps would show at that size.
    fn pedestal_frame(&self) -> f32 {
        if self.fullscreen { 0. } else { PEDESTAL_FRAME }
    }

    fn flying(&self) -> bool {
        self.mode == Mode::Roam && (self.keys != 0 || self.stick != (0., 0.))
    }

    /// Free Roam's camera moves `dt` seconds along what is held: true while something is.
    fn fly(&mut self, dt: f32) -> bool {
        if !self.flying() {
            return false;
        }
        let axis = |plus: u8, minus: u8| (self.keys & plus != 0) as i8 as f32 - (self.keys & minus != 0) as i8 as f32;
        let ahead = (axis(FWD, BACK) + self.stick.1).clamp(-1., 1.);
        let side = (axis(RIGHT, LEFT) + self.stick.0).clamp(-1., 1.);
        let rise = axis(UP, DOWN);
        let fwd = self.roam.facing();
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let dir = fwd * ahead + right * side + Vec3::Y * rise;
        if dir != Vec3::ZERO && dt > 0. {
            let speed = self.radius * FLY * self.pace * if self.fast { FAST } else { 1. };
            self.roam.eye = (self.roam.eye + dir.clamp_length_max(1.) * speed * dt).clamp_length_max(self.radius * 50.);
            self.dirty = true;
        }
        true
    }

    /// Orbit or Free Roam. Free Roam starts where the orbit camera stands, facing the model;
    /// Orbit comes back turning on its pedestal.
    pub fn set_mode(&mut self, mode: Mode) {
        if mode == self.mode {
            return;
        }
        self.mode = mode;
        self.keys = 0;
        self.stick = (0., 0.);
        self.coast = None;
        self.press = None;
        if mode == Mode::Roam {
            self.spinning = false;
            let f = -eye_dir();
            self.roam_home = Roam { eye: eye_dir() * self.distance, yaw: f.x.atan2(-f.z), pitch: f.y.asin() };
            self.roam = self.roam_home;
        } else {
            self.spinning = true;
            self.spun = 0.;
        }
        self.dirty = true;
    }

    /// A held direction pressed or let go; false for a key Free Roam doesn't fly with.
    pub fn key(&mut self, key: &str, down: bool) -> bool {
        let bit = match key {
            "w" | "up" => FWD,
            "s" | "down" => BACK,
            "a" | "left" => LEFT,
            "d" | "right" => RIGHT,
            "e" | "space" => UP,
            "q" => DOWN,
            _ => return false,
        };
        if self.mode != Mode::Roam {
            return false;
        }
        if down {
            self.keys |= bit;
        } else {
            self.keys &= !bit;
        }
        true
    }

    /// Everything held lets go, as when the window loses the keyboard.
    pub fn release(&mut self) {
        self.keys = 0;
        self.stick = (0., 0.);
    }

    fn look(&mut self, dx: f32, dy: f32) {
        self.roam.yaw = (self.roam.yaw + dx * LOOK_PER_PX).rem_euclid(std::f32::consts::TAU);
        self.roam.pitch = (self.roam.pitch - dy * LOOK_PER_PX).clamp(-PITCH, PITCH);
        self.dirty = true;
    }

    /// A pinch: Orbit zooms, Free Roam steps along where it faces.
    pub fn pinch(&mut self, delta: f32) {
        if !self.ready() {
            return;
        }
        if self.mode == Mode::Roam {
            let step = self.radius * 2. * delta;
            self.roam.eye = (self.roam.eye + self.roam.facing() * step).clamp_length_max(self.radius * 50.);
            self.dirty = true;
        } else {
            self.touched();
            self.zoom(1. / (1. + delta).max(0.1));
        }
    }

    fn turn(&mut self, dx: f32, dy: f32) {
        let (right, up) = axes();
        self.pivot = Quat::from_axis_angle(up, dx * SPIN_PER_PX) * self.pivot;
        self.pivot = Quat::from_axis_angle(right, dy * SPIN_PER_PX) * self.pivot;
        self.dirty = true;
    }

    fn zoom(&mut self, f: f32) {
        self.distance = (self.distance * f).clamp(self.limits.0, self.limits.1.max(self.limits.0));
        self.dirty = true;
    }

    fn touched(&mut self) {
        self.spinning = false;
    }

    pub fn down(&mut self, x: f32, y: f32) {
        self.coast = None;
        let now = Instant::now();
        self.press = Some(Press { last: (x, y), travel: 0., at: now, vel: (0., 0.), vel_at: now });
    }

    pub fn css_size(&self) -> (f32, f32) {
        self.css
    }

    /// When it next wants a frame, if it moves: its paint asks for one, as ticks stop off screen.
    pub fn moving_hint(&self) -> Option<Duration> {
        if !self.ready() {
            return None;
        }
        if self.playing || self.coast.is_some() || self.flying() || (self.ready_at.is_some() && self.opacity() < 1.) {
            return Some(Duration::ZERO);
        }
        self.spinning.then(|| self.due())
    }

    /// A pedestal turn steps at its own rate, not the display's.
    pub fn due(&self) -> Duration {
        if self.playing || self.coast.is_some() || self.press.is_some() || self.flying() || (self.ready_at.is_some() && self.opacity() < 1.) {
            return Duration::ZERO;
        }
        Duration::from_secs_f32((self.pedestal_frame() - self.spun).max(0.))
    }

    pub fn dragging(&self) -> bool {
        self.press.is_some()
    }

    pub fn moved(&mut self, x: f32, y: f32) {
        let Some(p) = &mut self.press else { return };
        let (dx, dy) = (x - p.last.0, y - p.last.1);
        if dx == 0. && dy == 0. {
            return;
        }
        p.last = (x, y);
        p.travel += dx.hypot(dy);
        let now = Instant::now();
        let dt = ((now - p.vel_at).as_secs_f32() * 1000.).max(1.);
        p.vel = (dx / dt, dy / dt);
        p.vel_at = now;
        // A press only takes the model over once it moves: a tap is a tap.
        if p.travel > 4. {
            self.touched();
        }
        if self.mode == Mode::Roam {
            self.look(dx, dy);
        } else {
            self.turn(dx, dy);
        }
    }

    /// The press ends: true when it was a tap.
    pub fn up(&mut self) -> bool {
        let Some(p) = self.press.take() else { return false };
        let now = Instant::now();
        // A flick still moving when released coasts; a drag that stopped first doesn't.
        if self.mode == Mode::Orbit && (now - p.vel_at).as_millis() < 60 && p.travel > 4. {
            self.coast = Some((p.vel, now));
        }
        p.travel <= 4. && (now - p.at).as_millis() < 500
    }

    /// Browser wheel units: positive zooms out.
    pub fn wheel(&mut self, delta_y: f32) {
        if !self.ready() {
            return;
        }
        if self.mode == Mode::Roam {
            self.pace = (self.pace * (-delta_y * 0.002).exp()).clamp(PACE.0, PACE.1);
            return;
        }
        self.touched();
        self.zoom((delta_y * 0.01).exp());
    }

    pub fn reset(&mut self) {
        self.coast = None;
        if self.mode == Mode::Roam {
            self.roam = self.roam_home;
            self.pace = 1.;
            self.dirty = true;
            return;
        }
        self.pivot = self.home.0;
        self.distance = self.home.1;
        self.spinning = true;
        self.dirty = true;
    }

    pub fn set_playing(&mut self, on: bool) -> bool {
        if self.clips.is_empty() {
            return false;
        }
        self.playing = on;
        on
    }

    pub fn set_clip(&mut self, i: usize) {
        if i >= self.clips.len() || i == self.clip {
            return;
        }
        self.clip = i;
        self.time = 0.;
        self.dirty = true;
    }

    pub fn seek(&mut self, t: f32) {
        self.time = t.clamp(0., self.duration());
        self.dirty = true;
    }

    pub fn cycle_speed(&mut self) {
        let i = SPEEDS.iter().position(|&s| s == self.speed).unwrap_or(2);
        self.speed = SPEEDS[(i + 1) % SPEEDS.len()];
    }
}

impl Drop for View {
    fn drop(&mut self) {
        let _ = super::engine().send(Job::Drop { id: self.id });
    }
}

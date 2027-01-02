//! Video attachments (`VideoAttachment.svelte`): FFmpeg decodes off the UI thread at the size
//! the clip draws, the audio engine sounds its track and keeps the time, one plays at a time.

#![cfg_attr(not(feature = "video"), allow(dead_code))]

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use web_time::Instant;

use crate::kit::Tipped;
use gpui::{AnyElement, App, Bounds, CursorStyle, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit, Pixels, RenderImage, SharedString, Window, canvas, div, prelude::*, px, svg};
use crate::pic::img;
use vector_media::audio_engine::AudioInput;

use crate::audio::AudioInputSpec;
use crate::captionview::{Cc, CcAct, Page};
use crate::theme::*;

pub const EXTENSIONS: &[&str] = &["mp4", "webm", "mov", "mkv", "m4v", "3gp", "3g2"];

/// `.dmsg-attachments video`: fitted inside this box, never upscaled.
pub const MAX_W: f32 = 450.;
pub const MAX_H: f32 = 350.;
const QUEUE: usize = 4;
/// Controls fade this long after the pointer stops while a clip plays.
const IDLE: Duration = Duration::from_millis(2200);
/// Starts the key of a clip the upload preview plays: its card ticks it, as the panes it covers
/// would redraw without it.
pub const CARD: &str = "fp:";
/// The picture follows the sound; drift past this snaps it back.
const DRIFT_MS: i64 = 60;
/// A wait on the network this short passes unseen: the spinner would only flicker.
const STARVE_GRACE: Duration = Duration::from_millis(150);

pub fn fit(w: u32, h: u32) -> (f32, f32) {
    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
    let s = (MAX_W / w).min(MAX_H / h).min(1.);
    ((w * s).round(), (h * s).round())
}

/// The longest side frames are made at: a large display's.
const MOST: f32 = 2560.;

/// The device pixels a `w` by `h` clip shows inside `within` of them, never past its own.
fn pixels_in(within: (f32, f32), w: u32, h: u32) -> (u32, u32) {
    let (fw, fh) = (w.max(1) as f32, h.max(1) as f32);
    let s = (within.0.min(MOST) / fw).min(within.1.min(MOST) / fh).min(1.);
    (((fw * s).round() as u32).max(1), ((fh * s).round() as u32).max(1))
}

/// Whether two sizes are the same but for how part pixels rounded.
fn near(a: (u32, u32), b: (u32, u32)) -> bool {
    a.0.abs_diff(b.0) <= 1 && a.1.abs_diff(b.1) <= 1
}

/// The size frames are made at, changed while their decoder runs.
#[derive(Clone)]
struct Target(Arc<AtomicU64>);

impl Target {
    fn new(size: (u32, u32)) -> Self {
        let t = Target(Arc::default());
        t.set(size);
        t
    }

    fn set(&self, (w, h): (u32, u32)) {
        self.0.store((w as u64) << 32 | h as u64, Ordering::Relaxed);
    }

    fn get(&self) -> (u32, u32) {
        let v = self.0.load(Ordering::Relaxed);
        ((v >> 32) as u32, v as u32)
    }
}

#[derive(Clone)]
pub struct Info {
    /// As it shows: turned already when the file says to.
    pub w: u32,
    pub h: u32,
    pub duration: u64,
    pub audio: bool,
    pub poster: Option<Arc<RenderImage>>,
}

#[derive(Clone, Debug)]
pub enum Act {
    Toggle,
    /// A finger on a started clip's picture: its controls show, or hide.
    Tap,
    /// A finger's tap on one side of a started clip's picture: forward or back, and how many
    /// taps in a row. The second onwards skips.
    SideTap(bool, usize),
    /// The controls come up for their usual while.
    Reveal,
    /// A scrub to this fraction; `done` on release.
    Seek(f32, bool),
    Mute,
    /// The volume slider to this level; `done` on release.
    Volume(f32, bool),
    /// Fill the window, or leave it.
    Fullscreen,
    /// The next playback speed.
    Speed,
    /// What the browser's own menu asks for, on Vector Web.
    Set(Set),
    Hover(bool),
    Moved,
    /// The pointer on the volume button (0) or the level that pops up over it (1).
    LevelHover(usize, bool),
    /// Into a window of its own, or that window to the front.
    PopOut,
    /// Captions: the buttons and their panel.
    Captions(CcAct),
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(target_family = "wasm"), allow(dead_code))]
pub enum Set {
    Playing(bool),
    Muted(bool),
    Speed(f32),
    Loop(bool),
    /// This many milliseconds in, playing on or not.
    At(u64, bool),
}

pub enum Work {
    /// The last is where the clip stands: its picture is the one made.
    Probe(String, AudioInputSpec, (f32, f32), u64),
}

pub enum WorkDone {
    Probed(String, Option<Info>),
}

enum Cmd {
    /// Play on from this moment.
    Seek(u64, u32),
    /// Show the picture at this moment and hold, while the seek bar is dragged.
    Scrub(u64, u32),
    Stop,
}

/// A decoded frame: BGRA, or a decoder's picture the GPU converts as it draws.
enum Frame {
    Rgba(image::RgbaImage),
    #[cfg(target_os = "macos")]
    Yuv(gpui::YuvFrame),
}

enum Out {
    Frame { epoch: u32, pts: u64, image: Frame },
    End { epoch: u32 },
    /// The picture a [`Cmd::Scrub`] asked for has been sent.
    Reached { epoch: u32, ms: u64 },
}

#[derive(Clone, Copy)]
struct Clock {
    anchor: u64,
    at: Option<Instant>,
    /// Clip time per real time: the playback speed.
    rate: f32,
}

impl Clock {
    fn now(&self) -> u64 {
        self.anchor + self.at.map_or(0, |t| (t.elapsed().as_millis() as f32 * self.rate) as u64)
    }
}

/// The speeds a clip plays at, in the order the button steps through them.
const SPEEDS: [f32; 6] = [1., 1.25, 1.5, 2., 0.5, 0.75];

/// A clip time in the stretched track the engine plays.
fn on_track(ms: u64, speed: f32) -> u64 {
    (ms as f32 / speed) as u64
}

/// The decoded track, mono, and its rate: kept once read so another speed needs no decode.
type Track = Arc<Mutex<Option<Arc<(Vec<f32>, u32)>>>>;

/// A clip being played: its decoder and its sound.
struct Play {
    cmd: Sender<Cmd>,
    target: Target,
    frames: Receiver<Out>,
    next: Option<Out>,
    epoch: u32,
    /// A seek landed and its first frame shows whatever the clock says.
    fresh: bool,
    /// The scrub target whose picture is still to come.
    aim: Option<u64>,
    clock: Clock,
    started: bool,
    audio: Arc<Mutex<Option<Result<u32, String>>>>,
    source: Option<u32>,
    /// The speed the engine's track was stretched for.
    speed: f32,
    track: Track,
    /// The track would not load: the picture goes on alone.
    silent: bool,
    heard: Option<u64>,
    ended: bool,
    /// A web video still downloading: playback waits on it.
    net: Option<Arc<crate::backend::stream::Stream<crate::backend::stream::Web>>>,
    /// Paused on an empty buffer, to go on once a little is back.
    rebuffering: bool,
    /// Restarting after a seek, which wants less in hand than a first play.
    resumed: bool,
    /// Since when the picture's reader has been waiting, before the clock holds for it.
    starved: Option<Instant>,
}

impl Drop for Play {
    fn drop(&mut self) {
        let _ = self.cmd.send(Cmd::Stop);
        if let (Some(id), Ok(e)) = (self.source, crate::audio::engine()) {
            let _ = e.stop(id);
        }
    }
}

/// What a finger last asked of the controls; a pointer's move clears it.
#[derive(Clone, Copy)]
enum Touched {
    Hidden,
    Shown(Instant),
}

pub struct Clip {
    /// Where its bytes are read from, for the browser's menu.
    #[cfg(target_family = "wasm")]
    source: Option<AudioInputSpec>,
    touched: Option<Touched>,
    pub info: Option<Info>,
    play: Option<Play>,
    pub playing: bool,
    pub loading: bool,
    position: u64,
    frame: Option<Arc<RenderImage>>,
    pub muted: bool,
    /// The level it sounds at when not muted.
    pub volume: f32,
    /// How fast it plays, the pitch kept.
    pub speed: f32,
    /// The volume slider is held.
    leveling: bool,
    /// The pointer on the volume button, and on the level popped up over it.
    level_hover: [bool; 2],
    /// It fills a window rather than its row.
    pub big: bool,
    /// The box, in device pixels, its frames and poster are made for.
    within: (f32, f32),
    drawn: Cell<Option<Drawn>>,
    hovered: bool,
    moved: Option<Instant>,
    scrub: Option<f32>,
    /// The stretches of a stream in hand, as fractions of the clip, for the seek bar.
    held: Vec<(f32, f32)>,
    held_rev: u64,
    held_at: Option<Instant>,
    /// Since when it has sat paused or ended with its decoder held.
    still: Option<Instant>,
    /// Since when it has been loading: a wait too short to notice shows no spinner.
    waiting: Option<Instant>,
    pub(crate) cc: Cc,
    /// Starts over at its end.
    looped: bool,
    skipped: Option<Skipped>,
}

/// The last double tap's skip, shown over that side of the picture for a moment.
#[derive(Clone, Copy)]
struct Skipped {
    at: Instant,
    forward: bool,
    secs: u64,
}

const SKIP_SECS: u64 = 10;
const SKIP_SHOWN: Duration = Duration::from_millis(600);

/// The box, in device pixels, a clip was drawn in.
#[derive(Clone, Copy)]
struct Drawn {
    within: (f32, f32),
    /// Drawn there first, and last.
    since: Instant,
    last: Instant,
}

/// Drawn in two places, the larger counts; it counts for this long after its last draw.
const LARGER_HOLDS: Duration = Duration::from_millis(250);
/// How long a new size holds before frames are made at it.
const GROWS_AFTER: Duration = Duration::from_millis(120);
const SHRINKS_AFTER: Duration = Duration::from_millis(750);

impl Default for Clip {
    fn default() -> Self {
        Self {
            #[cfg(target_family = "wasm")]
            source: None,
            looped: false,
            touched: None,
            info: None,
            play: None,
            playing: false,
            loading: false,
            position: 0,
            frame: None,
            muted: false,
            volume: 1.,
            speed: 1.,
            leveling: false,
            level_hover: [false; 2],
            big: false,
            within: (0., 0.),
            drawn: Cell::default(),
            hovered: false,
            moved: None,
            scrub: None,
            held: Vec::new(),
            held_rev: 0,
            held_at: None,
            still: None,
            waiting: None,
            skipped: None,
            cc: Cc::default(),
        }
    }
}

impl Clip {
    fn pixels(&self, within: (f32, f32)) -> (u32, u32) {
        self.info.as_ref().map_or((0, 0), |i| pixels_in(within, i.w, i.h))
    }

    /// Notes the box it is drawn in; when to look again, while its frames are not that size.
    fn draws_in(&self, within: (f32, f32)) -> Option<Duration> {
        let now = Instant::now();
        let new = Drawn { within, since: now, last: now };
        let drawn = match self.drawn.get() {
            Some(was) if near(self.pixels(within), self.pixels(was.within)) => Drawn { last: now, ..was },
            Some(was) if self.pixels(within).0 < self.pixels(was.within).0 => {
                if self.big {
                    return None;
                }
                if let Some(left) = LARGER_HOLDS.checked_sub(was.last.elapsed()).filter(|l| !l.is_zero()) {
                    return Some(left);
                }
                new
            }
            _ => new,
        };
        self.drawn.set(Some(drawn));
        self.unsettled()
    }

    /// How long until frames are to be made at the size drawn: zero when that is due.
    fn unsettled(&self) -> Option<Duration> {
        let drawn = self.drawn.get()?;
        let (to, from) = (self.pixels(drawn.within), self.pixels(self.within));
        if near(to, from) {
            return None;
        }
        let after = if to.0 > from.0 { GROWS_AFTER } else { SHRINKS_AFTER };
        Some(after.saturating_sub(drawn.since.elapsed()))
    }

    /// How far the loading spinner has faded in.
    pub fn spinner(&self) -> f32 {
        match self.waiting {
            Some(t) if self.loading => ((t.elapsed().as_secs_f32() - SPIN_AFTER) / SPIN_FADE).clamp(0., 1.),
            _ => 0.,
        }
    }

    pub fn position(&self) -> u64 {
        if let Some(f) = self.scrub
            && let Some(i) = &self.info
        {
            return (f * i.duration as f32) as u64;
        }
        match &self.play {
            Some(p) if self.playing && p.started => p.clock.now().min(self.info.as_ref().map_or(u64::MAX, |i| i.duration)),
            _ => self.position,
        }
    }

    /// What shows: the frame it is on, else the poster.
    pub fn picture(&self) -> Option<Arc<RenderImage>> {
        self.frame.clone().or_else(|| self.info.as_ref().and_then(|i| i.poster.clone()))
    }

    pub fn aspect(&self) -> f32 {
        self.info.as_ref().map_or(16. / 9., |i| i.w.max(1) as f32 / i.h.max(1) as f32)
    }

    pub fn duration(&self) -> u64 {
        self.info.as_ref().map_or(0, |i| i.duration)
    }

    /// What the engine is told to sound at.
    fn gain(&self) -> f32 {
        if self.muted { 0. } else { self.volume }
    }

    fn controls(&self) -> bool {
        if self.scrub.is_some() || self.cc.page.is_some() || self.level_open() {
            return true;
        }
        match self.touched {
            Some(Touched::Hidden) => false,
            Some(Touched::Shown(at)) => !self.playing || at.elapsed() < IDLE,
            None => !self.playing || (self.hovered && self.moved.is_some_and(|t| t.elapsed() < IDLE)),
        }
    }

    /// What is left of the skip mark's time.
    fn skip_mark(&self) -> Option<(Skipped, Duration)> {
        let s = self.skipped?;
        SKIP_SHOWN.checked_sub(s.at.elapsed()).filter(|d| !d.is_zero()).map(|left| (s, left))
    }

    /// A finger's controls stay up a while longer.
    fn linger(&mut self) {
        if matches!(self.touched, Some(Touched::Shown(_))) {
            self.touched = Some(Touched::Shown(Instant::now()));
        }
    }

    /// Where the bar has no room for the level, it pops up over the volume button.
    fn level_open(&self) -> bool {
        self.leveling || self.level_hover.contains(&true)
    }
}

#[derive(Default)]
pub struct Videos {
    clips: HashMap<String, Clip>,
    /// Being read, and the box each poster is made for.
    probing: HashMap<String, ((f32, f32), u64)>,
    failed: HashSet<String>,
    pub queue: Vec<Work>,
    active: Option<String>,
    /// Frames off screen, for the app to take out of the atlas.
    pub retired: Vec<Arc<RenderImage>>,
    /// Retired frames out of the atlas, their buffers going back to the decoders once ours alone.
    spent: Vec<Arc<RenderImage>>,
    pub scale: f32,
    /// The clip filling the window, and where it reads from.
    pub full: Option<(String, Option<AudioInputSpec>)>,
    /// When each clip was last drawn.
    seen: HashMap<String, Instant>,
    /// Where a clip let go for memory stood, restored when it is probed again.
    resume: HashMap<String, Resume>,
    /// A poster landed since the media cache last looked.
    landed: bool,
    /// Clips whose probe failed, by how often they were probed again.
    retried: HashMap<String, u8>,
    /// Clips in windows of their own, each ticked and drawn by its window alone.
    popped: HashSet<String>,
}

struct Resume {
    position: u64,
    muted: bool,
    volume: f32,
    speed: f32,
}

impl Videos {
    /// `within`: the box, in points, `att` is about to be shown in.
    pub fn want_probe(&mut self, att: &str, input: &AudioInputSpec, within: (f32, f32)) {
        match self.seen.get_mut(att) {
            Some(at) => *at = Instant::now(),
            None => {
                self.seen.insert(att.to_string(), Instant::now());
            }
        }
        if self.clips.contains_key(att) {
            #[cfg(target_family = "wasm")]
            if let Some(c) = self.clips.get_mut(att)
                && (c.source.is_none() || matches!(input, AudioInputSpec::Stream(_)))
            {
                c.source = Some(input.clone());
            }
            self.follow(att, Some(input));
            return;
        }
        if self.failed.contains(att) || self.probing.contains_key(att) {
            return;
        }
        let scale = self.scale.max(1.);
        self.probe(att, input, (within.0 * scale, within.1 * scale));
    }

    fn probe(&mut self, att: &str, input: &AudioInputSpec, within: (f32, f32)) {
        let at = self.clips.get(att).map(|c| c.position).or_else(|| self.resume.get(att).map(|r| r.position)).unwrap_or(0);
        if self.probing.insert(att.to_string(), (within, at)).is_none() {
            self.queue.push(Work::Probe(att.to_string(), input.clone(), within, at));
        }
    }

    /// Once the size `att` is drawn at has settled, its frames and poster are made at that size.
    pub fn follow(&mut self, att: &str, input: Option<&AudioInputSpec>) {
        let Some(c) = self.clips.get_mut(att) else { return };
        if c.info.is_none() || c.unsettled() != Some(Duration::ZERO) {
            return;
        }
        let Some(drawn) = c.drawn.get().map(|d| d.within) else { return };
        let size = c.pixels(drawn);
        let grown = size.0 > c.pixels(c.within).0;
        if let Some(p) = &mut c.play {
            c.within = drawn;
            p.target.set(size);
            // At rest its picture is made again; playing, the next frame is. A stream would
            // download again only to hold less.
            if !c.playing && !c.loading && c.scrub.is_none() && c.frame.is_some() && (grown || p.net.is_none()) {
                let at = c.position;
                seek(c, at, None);
            }
        } else if let Some(input) = input {
            c.within = drawn;
            if !grown && matches!(input, AudioInputSpec::Stream(_)) {
                return;
            }
            if c.frame.is_some() {
                let at = c.position;
                seek(c, at, Some(input.clone()));
            } else {
                self.probe(att, input, drawn);
            }
        }
    }

    #[cfg(test)]
    pub fn drawn(&self, att: &str) -> bool {
        self.seen.contains_key(att)
    }

    pub fn probed(&mut self, att: String, info: Option<Info>) {
        let (within, at) = self.probing.remove(&att).unzip();
        match info {
            Some(mut i) => {
                self.landed = true;
                let back = self.resume.remove(&att);
                let c = self.clips.entry(att).or_default();
                c.within = within.unwrap_or(c.within);
                // Read partway in: that picture is the clip's frame, not its poster.
                if at.is_some_and(|at| at > 0) && c.frame.is_none() {
                    c.frame = i.poster.take();
                }
                self.retired.extend(c.info.replace(i).and_then(|old| old.poster));
                if let Some(r) = back {
                    (c.position, c.muted, c.volume, c.speed) = (r.position, r.muted, r.volume, r.speed);
                }
            }
            // Read before: what it has stays.
            None if self.clips.contains_key(&att) => {}
            // Bytes let go meanwhile: the next sight probes again, a couple of times.
            None => {
                let tries = self.retried.entry(att.clone()).or_default();
                if *tries < 2 {
                    *tries += 1;
                } else {
                    self.failed.insert(att);
                }
            }
        }
    }

    /// Unreadable here: drawn as a file instead.
    pub fn failed(&self, att: &str) -> bool {
        self.failed.contains(att)
    }

    /// The box, in points, `att` decodes for from its next decoder on.
    pub fn size_for(&mut self, att: &str, within: (f32, f32)) {
        let scale = self.scale.max(1.);
        if let Some(c) = self.clips.get_mut(att) {
            c.within = (within.0 * scale, within.1 * scale);
        }
    }

    pub fn clip(&self, att: &str) -> Option<&Clip> {
        self.clips.get(att).filter(|c| c.info.is_some())
    }

    /// Returns true when this started a clip, so other sound stops.
    pub fn act(&mut self, att: &str, input: Option<AudioInputSpec>, act: Act) -> bool {
        let sync = matches!(act, Act::Set(_) | Act::Toggle | Act::Seek(_, true) | Act::SideTap(_, 2..) | Act::Speed | Act::Captions(_));
        let held = if sync { input.clone() } else { None };
        if matches!(act, Act::Set(_) | Act::Toggle | Act::Seek(..) | Act::Mute | Act::Volume(..) | Act::Speed)
            && let Some(c) = self.clips.get_mut(att)
        {
            c.linger();
        }
        let started = self.act_inner(att, input, act);
        if sync {
            self.cc_sync(att, held);
        }
        started
    }

    fn act_inner(&mut self, att: &str, input: Option<AudioInputSpec>, act: Act) -> bool {
        match act {
            Act::Toggle => {
                // A click on the picture shuts an open panel rather than playing.
                if let Some(c) = self.clips.get_mut(att)
                    && c.cc.page.take().is_some()
                {
                    return false;
                }
                let playing = self.clips.get(att).is_some_and(|c| c.playing || c.loading);
                if playing {
                    self.pause(att);
                    false
                } else if let Some(input) = input {
                    self.play(att, input);
                    true
                } else {
                    false
                }
            }
            Act::Tap => {
                if let Some(c) = self.clips.get_mut(att)
                    && c.cc.page.take().is_none()
                {
                    c.touched = Some(if c.controls() {
                        c.leveling = false;
                        c.level_hover = [false; 2];
                        Touched::Hidden
                    } else {
                        Touched::Shown(Instant::now())
                    });
                }
                false
            }
            Act::SideTap(forward, taps) => {
                if taps < 2 {
                    return self.act_inner(att, input, Act::Tap);
                }
                let Some(c) = self.clips.get_mut(att) else { return false };
                let duration = c.duration();
                if duration == 0 {
                    return false;
                }
                let step = SKIP_SECS * 1000;
                let at = c.position();
                let ms = if forward { (at + step).min(duration) } else { at.saturating_sub(step) };
                // The first tap moved the controls: a playing clip goes back to its bare picture.
                c.touched = Some(if c.playing { Touched::Hidden } else { Touched::Shown(Instant::now()) });
                c.skipped = Some(Skipped { at: Instant::now(), forward, secs: (taps as u64 - 1) * SKIP_SECS });
                self.land(att, input, ms);
                false
            }
            Act::Reveal => {
                if let Some(c) = self.clips.get_mut(att) {
                    c.touched = Some(Touched::Shown(Instant::now()));
                }
                false
            }
            Act::Seek(f, done) => {
                let Some(ms) = self.clips.get(att).map(|c| (f.clamp(0., 1.) * c.duration() as f32) as u64) else { return false };
                if done {
                    self.land(att, input, ms);
                } else {
                    self.drag_seek(att, input, ms);
                }
                false
            }
            Act::Mute => {
                if let Some(c) = self.clips.get_mut(att) {
                    c.muted = !c.muted;
                    if !c.muted && c.volume <= 0.01 {
                        c.volume = 1.;
                    }
                    if let (Some(id), Ok(e)) = (c.play.as_ref().and_then(|p| p.source), crate::audio::engine()) {
                        let _ = e.set_volume(id, c.gain());
                    }
                }
                false
            }
            Act::Volume(v, done) => {
                if let Some(c) = self.clips.get_mut(att)
                    && (!done || c.leveling)
                {
                    c.volume = v.clamp(0., 1.);
                    c.muted = c.volume <= 0.01;
                    c.leveling = !done;
                    if let (Some(id), Ok(e)) = (c.play.as_ref().and_then(|p| p.source), crate::audio::engine()) {
                        let _ = e.set_volume(id, c.gain());
                    }
                }
                false
            }
            Act::Speed => {
                if let Some(c) = self.clips.get_mut(att) {
                    let at = SPEEDS.iter().position(|s| (s - c.speed).abs() < 1e-3).unwrap_or(0);
                    c.speed = SPEEDS[(at + 1) % SPEEDS.len()];
                    respeed(c, input);
                }
                false
            }
            Act::Set(set) => {
                let Some(c) = self.clips.get(att) else { return false };
                let (playing, muted) = (c.playing || c.loading, c.muted);
                match set {
                    Set::Playing(on) if on != playing => {
                        // Asked of the clip itself, past any open panel.
                        if let Some(c) = self.clips.get_mut(att) {
                            c.cc.page = None;
                        }
                        return self.act_inner(att, input, Act::Toggle);
                    }
                    Set::Muted(on) if on != muted => return self.act_inner(att, input, Act::Mute),
                    Set::Speed(speed) => {
                        if let Some(c) = self.clips.get_mut(att) {
                            c.speed = speed;
                            respeed(c, input);
                        }
                    }
                    Set::Loop(on) => {
                        if let Some(c) = self.clips.get_mut(att) {
                            c.looped = on;
                        }
                    }
                    Set::At(ms, on) => {
                        self.land(att, input.clone(), ms);
                        return self.act_inner(att, input, Act::Set(Set::Playing(on)));
                    }
                    Set::Playing(_) | Set::Muted(_) => {}
                }
                false
            }
            Act::Fullscreen => {
                let leaving = self.full.as_ref().is_some_and(|(a, _)| a == att);
                let input = input.or_else(|| self.full.as_ref().filter(|(a, _)| a == att).and_then(|(_, i)| i.clone()));
                if let Some((prev, _)) = self.full.take()
                    && prev != att
                {
                    self.enlarge(&prev, false);
                }
                if !leaving {
                    self.full = Some((att.to_string(), input.clone()));
                }
                self.enlarge(att, !leaving);
                false
            }
            Act::LevelHover(part, on) => {
                if let Some(c) = self.clips.get_mut(att) {
                    c.level_hover[part.min(1)] = on;
                }
                false
            }
            Act::Hover(on) => {
                if let Some(c) = self.clips.get_mut(att) {
                    c.hovered = on;
                    if !on {
                        c.level_hover = [false; 2];
                    }
                    c.moved = on.then(Instant::now);
                }
                false
            }
            Act::Moved => {
                if let Some(c) = self.clips.get_mut(att) {
                    c.hovered = true;
                    c.moved = Some(Instant::now());
                    c.touched = None;
                }
                false
            }
            Act::PopOut => false,
            Act::Captions(a) => {
                self.captions_act(att, a);
                false
            }
        }
    }

    /// The seek bar is held at `ms`: the picture there shows as soon as it decodes, in silence.
    /// Call it on every move; a web video shows only what has downloaded.
    #[cfg_attr(not(all(feature = "video", not(target_family = "wasm"))), allow(dead_code))]
    pub fn scrub_to(&mut self, att: &str, input: Option<AudioInputSpec>, ms: u64) {
        self.drag_seek(att, input, ms);
    }

    /// The seek bar let go at `ms`: playback carries on from there if it was playing.
    #[cfg_attr(not(all(feature = "video", not(target_family = "wasm"))), allow(dead_code))]
    pub fn scrub_end(&mut self, att: &str, input: Option<AudioInputSpec>, ms: u64) {
        let held = input.clone();
        self.land(att, input, ms);
        self.cc_sync(att, held);
    }

    fn drag_seek(&mut self, att: &str, input: Option<AudioInputSpec>, ms: u64) {
        let Some(c) = self.clips.get_mut(att) else { return };
        let duration = c.duration();
        if duration == 0 {
            return;
        }
        let ms = ms.min(duration);
        let frac = ms as f32 / duration as f32;
        let begin = c.scrub.is_none();
        if begin {
            c.position = c.position();
        }
        c.scrub = Some(frac);
        if begin && let Some(p) = &mut c.play {
            hold(p, c.position);
        }
        // Reading where nothing has downloaded would stall the decoder on the network.
        let stream = match (&c.play, &input) {
            (Some(p), _) => p.net.clone(),
            (None, Some(AudioInputSpec::Stream(s))) => Some(s.clone()),
            _ => None,
        };
        if let Some(s) = stream
            && !downloaded(&s.held(), frac, duration)
        {
            return;
        }
        if c.play.is_none()
            && let (Some(info), Some(input)) = (&c.info, input)
        {
            c.play = start(input, info, ms, c.within, c.speed);
            if let Some(p) = &mut c.play {
                hold(p, c.position);
            }
        }
        if let Some(p) = &mut c.play {
            p.aim = Some(ms);
            let _ = p.cmd.send(Cmd::Scrub(ms, p.epoch));
        }
    }

    fn land(&mut self, att: &str, input: Option<AudioInputSpec>, ms: u64) {
        let Some(c) = self.clips.get_mut(att) else { return };
        c.scrub = None;
        seek(c, ms.min(c.duration()), input);
    }

    fn captions_act(&mut self, att: &str, a: CcAct) {
        use crate::captions::set;
        let Some(c) = self.clips.get_mut(att) else { return };
        match a {
            CcAct::Toggle => set(|p| p.on = !p.on),
            CcAct::Sounds => set(|p| p.sounds = !p.sounds),
            CcAct::Panel => c.cc.page = if c.cc.page.is_some() { None } else { Some(Page::Main) },
            CcAct::Page(p) => c.cc.page = Some(p),
            CcAct::Size(s) => {
                set(|p| p.size = s);
                c.cc.page = Some(Page::Main);
            }
            CcAct::Background(b) => {
                set(|p| p.background = b);
                c.cc.page = Some(Page::Main);
            }
            CcAct::Translate(to) => {
                if let Some(l) = &to {
                    crate::backend::translate::set_target(l);
                }
                set(|p| p.translate = to.is_some());
                c.cc.page = Some(Page::Main);
            }
            CcAct::Retry => {
                crate::captions::clear_slow();
                c.cc.page = None;
            }
            CcAct::Spoken(l) => {
                set(|p| p.spoken = l);
                c.cc.page = Some(Page::Main);
            }
        }
    }

    /// Captions heard for a clip while they are on and it plays; the worker leaves with them.
    fn cc_sync(&mut self, att: &str, input: Option<AudioInputSpec>) {
        let prefs = crate::captions::prefs();
        let Some(c) = self.clips.get_mut(att) else { return };
        if !prefs.on || !crate::captions::available() {
            c.cc.worker = None;
            return;
        }
        let Some(info) = c.info.as_ref().filter(|i| i.audio) else { return };
        if c.cc.worker.as_ref().is_some_and(|w| w.finished()) {
            c.cc.worker = None;
        }
        c.cc.slow = crate::captions::effective_model(&crate::backend::transcribe::choice().0).is_none();
        if c.cc.slow {
            return;
        }
        #[cfg(not(target_family = "wasm"))]
        if c.cc.worker.is_none()
            && let Some(input) = input
        {
            let track = crate::captions::track(att);
            let pos = c.position();
            let here = c.playing
                || c.loading
                || c.play.is_some()
                || !track.covers(pos)
                || (prefs.translate && track.at(pos, true).is_none() && track.at(pos, false).is_some());
            if !here {
                return;
            }
            c.cc.track = Some(track.clone());
            c.cc.ask_at = None;
            c.cc.worker = Some(crate::captions::Worker::start(track, info.duration, move || caption_sound(&input), crate::captions::Models::default()));
        }
        #[cfg(target_family = "wasm")]
        let _ = (info, input);
    }

    /// Hands the worker where the clip stands, and asks for a redraw when its cues changed.
    fn cc_feed(c: &mut Clip, want: &mut impl FnMut(Duration)) {
        if c.cc.worker.is_none() && c.cc.track.is_none() && c.cc.page.is_none() {
            return;
        }
        let seq = crate::captions::seq();
        if c.cc.ask_at != Some(seq) {
            let p = crate::captions::prefs();
            c.cc.ask = crate::captions::Ask { target: p.translate.then(crate::backend::translate::target), spoken: p.spoken, sounds: p.sounds };
            c.cc.ask_at = Some(seq);
            c.cc.slow = crate::captions::effective_model(&crate::backend::transcribe::choice().0).is_none();
        }
        let (pos, speed, playing) = (c.position(), c.speed, c.playing || c.loading);
        if let Some(w) = &c.cc.worker {
            w.feed(pos, speed, playing, c.cc.ask.clone());
        }
        if let Some(t) = &c.cc.track {
            let s = t.seq();
            if s != c.cc.seen.0 || seq != c.cc.seen.1 {
                c.cc.seen = (s, seq);
                want(Duration::ZERO);
            }
            if matches!(t.phase(), crate::captions::Phase::Working | crate::captions::Phase::Model | crate::captions::Phase::Fetching) {
                want(Duration::from_millis(250));
            }
        }
    }

    /// Into a window of its own, carrying on from where it is.
    pub fn pop(&mut self, att: &str) {
        if !self.popped.insert(att.to_string()) {
            return;
        }
        if self.full.as_ref().is_some_and(|(a, _)| a == att) {
            self.full = None;
        }
        if let Some(c) = self.clips.get_mut(att) {
            c.hovered = false;
            c.moved = None;
            c.level_hover = [false; 2];
        }
        self.enlarge(att, true);
    }

    /// Its window closed: back to its row's size, playing or paused where it was.
    pub fn unpop(&mut self, att: &str) {
        if !self.popped.remove(att) {
            return;
        }
        self.enlarge(att, false);
        if let Some(c) = self.clips.get_mut(att) {
            c.big = false;
            c.hovered = false;
            c.moved = None;
            c.scrub = None;
            c.leveling = false;
        }
    }

    pub fn popped(&self, att: &str) -> bool {
        self.popped.contains(att)
    }

    fn enlarge(&mut self, att: &str, big: bool) {
        if let Some(c) = self.clips.get_mut(att) {
            c.big = big;
        }
    }

    fn play(&mut self, att: &str, input: AudioInputSpec) {
        if let Some(prev) = self.active.replace(att.to_string())
            && prev != att
        {
            self.stop(&prev);
        }
        let Some(c) = self.clips.get_mut(att) else { return };
        let Some(info) = c.info.clone() else { return };
        if c.scrub.is_some() {
            let at = c.position();
            c.scrub = None;
            seek(c, at, None);
        }
        if c.play.as_ref().is_some_and(|p| p.ended) || (info.duration > 0 && c.position + 50 >= info.duration) {
            c.position = 0;
            if let Some(p) = &mut c.play {
                p.ended = false;
                restart(p, 0);
            }
        }
        c.playing = true;
        match &mut c.play {
            // Not yet under way: the start gate runs the clock and the sound together.
            Some(p) if !p.started => c.loading = true,
            Some(p) => {
                p.clock = Clock { anchor: c.position, at: Some(Instant::now()), rate: p.speed };
                if let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
                    let _ = e.seek(id, on_track(c.position, p.speed));
                    let _ = e.play(id);
                }
            }
            None => {
                c.loading = true;
                c.play = start(input, &info, c.position, c.within, c.speed);
            }
        }
    }

    pub fn pause(&mut self, att: &str) {
        if self.active.as_deref() == Some(att) {
            self.active = None;
        }
        let Some(c) = self.clips.get_mut(att) else { return };
        c.position = c.position();
        c.playing = false;
        c.loading = false;
        // Stopped from elsewhere while bare: the controls come back.
        if matches!(c.touched, Some(Touched::Hidden)) {
            c.touched = None;
        }
        if let Some(p) = &mut c.play {
            p.rebuffering = false;
            p.clock = Clock { anchor: c.position, at: None, rate: p.speed };
            if let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
                let _ = e.pause(id);
            }
        }
    }

    /// The clip playing now, if any.
    pub fn playing(&self) -> Option<&str> {
        let a = self.active.as_deref()?;
        self.clips.get(a).is_some_and(|c| c.playing || c.loading).then_some(a)
    }

    /// Every clip but `keep` stopped.
    pub fn stop_except(&mut self, keep: Option<&str>) {
        let ids: Vec<String> = self.clips.keys().filter(|a| Some(a.as_str()) != keep && !self.popped.contains(*a)).cloned().collect();
        for a in ids {
            self.stop(&a);
        }
    }

    /// Paused, its decoder and sound let go; the frame it was on stays.
    pub fn stop(&mut self, att: &str) {
        self.pause(att);
        if let Some(c) = self.clips.get_mut(att) {
            c.play = None;
        }
    }

    /// Decoders of clips paused or ended for [`LET_GO`] dropped, and the frame buffers kept for
    /// playback too once nothing plays.
    pub fn let_go(&mut self) -> bool {
        let mut any = false;
        for c in self.clips.values_mut() {
            let resting = !c.playing && !c.loading && c.scrub.is_none() && !c.big && c.play.as_ref().is_some_and(|p| !p.fresh);
            if !resting {
                c.still = None;
            } else if c.still.get_or_insert_with(Instant::now).elapsed() >= LET_GO {
                c.still = None;
                c.play = None;
                any = true;
            }
        }
        if !self.clips.values().any(|c| c.playing || c.loading) {
            let mut pool = BUFFERS.lock().unwrap_or_else(|e| e.into_inner());
            any |= !pool.is_empty();
            pool.clear();
        }
        any
    }

    /// Dropped with its frames, so the next sight of it probes its source afresh.
    pub fn forget(&mut self, att: &str) {
        self.stop(att);
        self.failed.remove(att);
        self.seen.remove(att);
        self.resume.remove(att);
        if let Some(c) = self.clips.remove(att) {
            self.retired.extend(c.frame);
            self.retired.extend(c.info.and_then(|i| i.poster));
        }
    }

    /// Clips at rest (stopped, not filling the window), when each was last drawn, and the bytes
    /// [`Videos::shed`] would free. A clip stopped partway keeps its picture, up to [`PAUSED_FRAMES`].
    pub fn at_rest(&self) -> Vec<(String, Instant, usize)> {
        let full = self.full.as_ref().map(|(a, _)| a.as_str());
        let mut rest: Vec<_> = self
            .clips
            .iter()
            .filter(|(a, c)| {
                c.play.is_none() && !c.playing && !c.loading && c.scrub.is_none() && Some(a.as_str()) != full && self.active.as_deref() != Some(a.as_str()) && !self.popped.contains(*a)
            })
            .filter_map(|(a, c)| Some((a, *self.seen.get(a)?, c)))
            .collect();
        rest.sort_unstable_by_key(|r| std::cmp::Reverse(r.1));
        let mut kept = 0;
        rest.into_iter()
            .filter_map(|(a, seen, c)| {
                let poster = c.info.as_ref().and_then(|i| i.poster.as_ref()).map_or(0, |i| crate::media::image_bytes(i));
                let frame = c.frame.as_ref().map_or(0, |i| crate::media::image_bytes(i));
                let keep = c.position > 0 && c.frame.is_some() && kept + frame <= PAUSED_FRAMES;
                let bytes = if keep {
                    kept += frame;
                    if poster == 0 {
                        return None;
                    }
                    poster
                } else {
                    poster + frame
                };
                Some((a.clone(), seen, bytes))
            })
            .collect()
    }

    pub fn take_landed(&mut self) -> bool {
        std::mem::take(&mut self.landed)
    }

    /// The bytes every clip's pictures hold.
    pub fn held(&self) -> usize {
        self.clips
            .values()
            .flat_map(|c| c.frame.iter().chain(c.info.as_ref().and_then(|i| i.poster.as_ref())))
            .map(|i| crate::media::image_bytes(i))
            .sum()
    }

    /// A clip at rest let go with its pictures, keeping where it stood for its next sight. One
    /// stopped partway lets its poster go first: the first frame is no stand-in for where it is.
    pub fn shed(&mut self, att: &str) {
        if let Some(c) = self.clips.get_mut(att)
            && c.position > 0
            && c.frame.is_some()
            && let Some(poster) = c.info.as_mut().and_then(|i| i.poster.take())
        {
            self.retired.push(poster);
            return;
        }
        self.seen.remove(att);
        let Some(c) = self.clips.remove(att) else { return };
        if c.position > 0 || c.muted || c.volume != 1. || c.speed != 1. {
            self.resume.insert(att.to_string(), Resume { position: c.position, muted: c.muted, volume: c.volume, speed: c.speed });
        }
        self.retired.extend(c.frame);
        self.retired.extend(c.info.and_then(|i| i.poster));
    }

    /// Advances every clip; when the next redraw is wanted: at once (a scrub, a hover, a spinner,
    /// a frame not decoded yet) or when the next decoded frame falls due. None when all are still.
    pub fn tick(&mut self) -> Option<Duration> {
        self.tick_where(None)
    }

    /// [`Videos::tick`] for the clips one window draws: `Some(att)` for a clip's own window,
    /// None for the app, which leaves popped-out clips to theirs and an upload preview's to its
    /// card unless it fills the window. Its frames retire to the caller.
    pub fn tick_where(&mut self, only: Option<&str>) -> Option<Duration> {
        let mut next: Option<Duration> = None;
        let mut want = |d: Duration| next = Some(next.map_or(d, |n: Duration| n.min(d)));
        let mut follow = Vec::new();
        let popped = &self.popped;
        let full = self.full.as_ref().map(|(att, _)| att);
        for (att, c) in self.clips.iter_mut() {
            if match only {
                Some(only) => only != att,
                None => popped.contains(att) || (att.starts_with(CARD) && full != Some(att)),
            } {
                continue;
            }
            if let Some(left) = c.unsettled() {
                if left.is_zero() && c.play.is_some() {
                    follow.push(att.clone());
                } else {
                    want(left.max(Duration::from_millis(16)));
                }
            }
            let fading = |t: Instant| t.elapsed() < IDLE + Duration::from_millis(200);
            let up = match c.touched {
                Some(Touched::Shown(at)) => fading(at),
                Some(Touched::Hidden) => false,
                None => c.hovered && c.moved.is_some_and(fading),
            };
            if c.playing && up {
                want(Duration::ZERO);
            }
            if c.skipped.is_some() {
                match c.skip_mark() {
                    Some((_, left)) => want(left),
                    None => {
                        c.skipped = None;
                            want(Duration::ZERO);
                    }
                }
            }
            c.waiting = if c.loading { c.waiting.or_else(|| Some(Instant::now())) } else { None };
            Self::cc_feed(c, &mut want);
            let gain = c.gain();
            let Some(p) = &mut c.play else { continue };
            if let Some(s) = &p.net {
                // Recomputed at most 4 times a second, and polled for 2 s past the last change,
                // so a settled or paused stream asks for no redraw.
                let rev = s.rev();
                if rev != c.held_rev && c.held_at.is_none_or(|t| t.elapsed() >= HELD_EVERY) {
                    (c.held, c.held_rev, c.held_at) = (s.held(), rev, Some(Instant::now()));
                    want(Duration::ZERO);
                }
                if rev != c.held_rev || c.held_at.is_some_and(|t| t.elapsed() < HELD_SETTLE) {
                    want(HELD_EVERY);
                }
            }
            let duration = c.info.as_ref().map_or(0, |i| i.duration);
            if p.source.is_none()
                && let Some(res) = p.audio.lock().ok().and_then(|mut s| s.take())
            {
                p.source = res.ok();
                p.silent = p.source.is_none();
                if let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
                    let _ = e.set_volume(id, gain);
                    let _ = e.seek(id, on_track(c.position, p.speed));
                }
            }
            let scrubbing = c.scrub.is_some();
            let audio_ready = c.info.as_ref().is_none_or(|i| !i.audio) || p.source.is_some() || p.silent;
            // A stream starts with a few seconds in hand, and holds (spinner up) when they run out.
            let buffered = |secs: f64| p.net.as_ref().is_none_or(|s| s.error().is_some() || s.complete_ahead() || s.ahead_secs().is_some_and(|a| a >= secs));
            if let Some(e) = p.net.as_ref().and_then(|s| s.error()) {
                log::warn!("[video] stream: {e}");
                c.playing = false;
                c.loading = false;
            }
            let starving = p.net.as_ref().is_some_and(|s| s.starving());
            let since = *p.starved.get_or_insert_with(Instant::now);
            if !starving {
                p.starved = None;
            }
            if !scrubbing && c.playing && p.started && !p.rebuffering && starving && since.elapsed() >= STARVE_GRACE {
                p.rebuffering = true;
                c.loading = true;
                p.clock = Clock { anchor: p.clock.now(), at: None, rate: p.speed };
                if let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
                    let _ = e.pause(id);
                }
            } else if !scrubbing && p.rebuffering && !starving && buffered(1.) {
                p.rebuffering = false;
                c.loading = false;
                p.clock = Clock { anchor: p.clock.now(), at: Some(Instant::now()), rate: p.speed };
                if let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
                    let _ = e.play(id);
                }
            }
            // Wait for a picture and the sound before the clock starts.
            if !scrubbing && c.playing && !p.started && !p.fresh && audio_ready && buffered(if p.resumed { 1. } else { 2.5 }) {
                p.started = true;
                p.resumed = false;
                c.loading = false;
                p.clock = Clock { anchor: c.position, at: Some(Instant::now()), rate: p.speed };
                if let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
                    let _ = e.play(id);
                }
            }
            if !scrubbing && c.playing && p.started && let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
                // Only a moving engine clock leads: a device that is not sounding holds still.
                if let Ok(heard) = e.get_position(id)
                    && p.heard.replace(heard).is_some_and(|prev| prev != heard)
                {
                    let a = (heard as f32 * p.speed) as u64;
                    let v = p.clock.now();
                    if a + 100 < duration && (a as i64 - v as i64).abs() > DRIFT_MS {
                        p.clock = Clock { anchor: a, at: Some(Instant::now()), rate: p.speed };
                    }
                }
            }
            let now = if c.playing && p.started { p.clock.now() } else { c.position };
            loop {
                if p.next.is_none() {
                    match p.frames.try_recv() {
                        Ok(o) => p.next = Some(o),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            p.ended = true;
                            p.aim = None;
                            break;
                        }
                    }
                }
                match p.next.take() {
                    Some(Out::Frame { epoch, .. }) if epoch != p.epoch => {}
                    Some(Out::Frame { pts, image, .. }) if scrubbing || p.fresh || pts <= now => {
                        p.fresh = false;
                        let fresh = Arc::new(match image {
                            Frame::Rgba(image) => RenderImage::new(vec![image::Frame::new(image)]),
                            #[cfg(target_os = "macos")]
                            Frame::Yuv(f) => RenderImage::from_frames(vec![gpui::ImageFrame::Yuv(f)].into()),
                        });
                        if let Some(old) = c.frame.replace(fresh) {
                            self.retired.push(old);
                        }
                    }
                    Some(Out::End { epoch }) if epoch == p.epoch => p.ended = true,
                    Some(Out::End { .. }) => {}
                    Some(Out::Reached { epoch, ms }) => {
                        if epoch == p.epoch && p.aim == Some(ms) {
                            p.aim = None;
                        }
                    }
                    next => {
                        p.next = next;
                        break;
                    }
                }
            }
            let over = (duration > 0 && now >= duration)
                || (p.ended && p.next.is_none() && (duration == 0 || now + 40 >= duration));
            if !scrubbing && c.playing && p.started && over && c.looped {
                c.position = 0;
                p.ended = false;
                restart(p, 0);
                p.clock = Clock { anchor: 0, at: Some(Instant::now()), rate: p.speed };
                if let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
                    let _ = e.seek(id, 0);
                    let _ = e.play(id);
                }
            } else if !scrubbing && c.playing && p.started && over {
                c.playing = false;
                c.touched = None;
                c.position = duration;
                p.clock = Clock { anchor: duration, at: None, rate: p.speed };
                p.ended = true;
                if let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
                    let _ = e.pause(id);
                }
            }
            if scrubbing {
                // A held bar that has its picture asks for nothing more.
                if p.aim.is_some() {
                    want(Duration::ZERO);
                }
            } else if c.loading || p.fresh {
                want(Duration::ZERO);
            } else if c.playing {
                // A clip redraws at its own rate: when its next decoded frame falls due.
                match &p.next {
                    Some(Out::Frame { pts, epoch, .. }) if *epoch == p.epoch && p.started && !p.rebuffering => {
                        let ms = pts.saturating_sub(now) as f32 / p.speed.max(0.01);
                        want(Duration::from_secs_f32(ms / 1000.));
                    }
                    _ => want(Duration::from_millis(8)),
                }
            }
        }
        for att in follow {
            self.follow(&att, None);
            next = Some(Duration::ZERO);
        }
        if self.let_go() {
            crate::trim::soon();
        }
        if self.active.as_ref().is_some_and(|a| self.clips.get(a).is_some_and(|c| !c.playing && !c.loading)) {
            self.active = None;
        }
        next
    }
}

fn restart(p: &mut Play, ms: u64) {
    p.epoch = p.epoch.wrapping_add(1);
    p.fresh = true;
    p.next = None;
    p.heard = None;
    let _ = p.cmd.send(Cmd::Seek(ms, p.epoch));
}

/// Stops the clock and the sound for a drag, and drops the frames decoded ahead.
fn hold(p: &mut Play, at: u64) {
    p.epoch = p.epoch.wrapping_add(1);
    p.next = None;
    p.fresh = false;
    p.ended = false;
    p.heard = None;
    p.clock = Clock { anchor: at, at: None, rate: p.speed };
    if let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
        let _ = e.pause(id);
    }
}

/// Whether a stream has the moment at `frac` in hand, with the couple of seconds before it
/// that its keyframe may sit in.
fn downloaded(held: &[(f32, f32)], frac: f32, duration: u64) -> bool {
    let from = (frac - 2000. / duration.max(1) as f32).max(0.);
    held.iter().any(|&(a, b)| a <= from && frac <= b)
}

fn seek(c: &mut Clip, ms: u64, input: Option<AudioInputSpec>) {
    c.position = ms;
    if let Some(p) = &mut c.play {
        p.ended = false;
        restart(p, ms);
        // A stream starts over from the new spot: the clock waits for its bytes like a first play.
        let wait = p.net.as_ref().inspect(|s| s.sought()).is_some() && c.playing;
        if wait {
            p.started = false;
            p.rebuffering = false;
            p.resumed = true;
            c.loading = true;
        }
        let sounding = c.playing && !wait && p.started;
        p.clock = Clock { anchor: ms, at: (c.playing && !wait).then(Instant::now), rate: p.speed };
        if let (Some(id), Ok(e)) = (p.source, crate::audio::engine()) {
            let _ = e.seek(id, on_track(ms, p.speed));
            if wait {
                let _ = e.pause(id);
            } else if sounding {
                let _ = e.play(id);
            }
        }
    } else if let (Some(info), Some(input)) = (&c.info, input) {
        // Never played: a decoder for the frame there, kept for the play that follows.
        c.play = start(input, info, ms, c.within, c.speed);
    }
}

const HELD_EVERY: Duration = Duration::from_millis(250);
const HELD_SETTLE: Duration = Duration::from_secs(2);

/// Seconds of loading before its spinner shows, and then fades in over.
const SPIN_AFTER: f32 = 0.3;
const SPIN_FADE: f32 = 0.15;

/// Another speed while playing: the clock carries on from the same moment, and the sound waits
/// for its track stretched to match, the picture holding with it.
fn respeed(c: &mut Clip, input: Option<AudioInputSpec>) {
    let at = c.position();
    let (speed, playing, audio) = (c.speed, c.playing, c.info.as_ref().is_some_and(|i| i.audio));
    let duration = c.info.as_ref().map_or(0, |i| i.duration);
    let Some(p) = &mut c.play else { return };
    if (p.speed - speed).abs() < 1e-3 {
        return;
    }
    p.speed = speed;
    c.position = at;
    p.clock = Clock { anchor: at, at: (playing && !audio).then(Instant::now), rate: speed };
    if !audio {
        return;
    }
    if let (Some(id), Ok(e)) = (p.source.take(), crate::audio::engine()) {
        let _ = e.stop(id);
    }
    p.silent = false;
    p.heard = None;
    p.started = false;
    c.loading = playing;
    p.audio = Arc::new(Mutex::new(None));
    let (slot, track) = (p.audio.clone(), p.track.clone());
    #[cfg(target_family = "wasm")]
    {
        let _ = (track, duration);
        // spawn-detached: loads bytes in hand into the page's engine; owns no account state.
        wasm_bindgen_futures::spawn_local(async move {
            let res = match input {
                Some(i) => web_track(i, speed).await,
                None => Err("no source".into()), // i18n-exempt: developer error
            };
            if let Ok(mut s) = slot.lock() {
                *s = Some(res);
            }
        });
    }
    // spawn-detached: stretches samples in hand for the engine; owns no account state.
    #[cfg(not(target_family = "wasm"))]
    crate::thread::spawn(move || {
        let res = stretched(&track, input.as_ref(), speed, duration);
        if let Ok(mut s) = slot.lock() {
            *s = Some(res);
        }
    });
}

/// A playlist's sound is read through FFmpeg: the engine's own reader would fetch every segment.
fn segmented(input: &AudioInputSpec) -> bool {
    matches!(input, AudioInputSpec::Stream(s) if s.segmented())
}

/// Past this, a clip's track is stretched as the engine reads it rather than whole first.
const STRETCH_WHOLE_MAX_MS: u64 = 30_000;

/// The track at `speed` in the engine. A web video's, or a long one's, is made as the engine
/// reads it; a short one's is read once (then kept), stretched and loaded.
fn stretched(track: &Track, input: Option<&AudioInputSpec>, speed: f32, duration: u64) -> Result<u32, String> {
    let net = matches!(input, Some(AudioInputSpec::Stream(_)));
    if let Some(spec) = input.filter(|_| net || duration > STRETCH_WHOLE_MAX_MS)
        && duration > 0
    {
        if (speed - 1.).abs() < 1e-3 && !segmented(spec) {
            return spec.open().and_then(|i| load_audio(i, duration));
        }
        let wav = stretched::open(spec.open()?, speed, duration)?;
        return crate::audio::engine()?.load_from_file(&AudioInput::Held(wav)).map(|r| r.id);
    }
    let kept = track.lock().ok().and_then(|t| t.clone());
    let pcm = match kept {
        Some(t) => t,
        None => {
            let i = input.ok_or("no source")?.open()?; // i18n-exempt: developer error
            let t = Arc::new(decode_audio(&i, WHOLE_MAX_SAMPLES)?);
            if let Ok(mut slot) = track.lock() {
                *slot = Some(t.clone());
            }
            t
        }
    };
    let e = crate::audio::engine()?;
    e.load_from_samples(crate::stretch::stretch(&pcm.0, pcm.1, speed), pcm.1).map(|r| r.id)
}

fn start(input: AudioInputSpec, info: &Info, from: u64, within: (f32, f32), speed: f32) -> Option<Play> {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel();
    let (tx, rx) = std::sync::mpsc::sync_channel(QUEUE);
    let target = Target::new(pixels_in(within, info.w, info.h));
    let made_at = target.clone();
    let slot = Arc::new(Mutex::new(None));
    let track: Track = Arc::default();
    let net = match &input {
        AudioInputSpec::Stream(s) => Some(s.clone()),
        _ => None,
    };
    #[cfg(target_family = "wasm")]
    {
        if info.audio {
            let (slot, input) = (slot.clone(), input.clone());
            // spawn-detached: loads bytes in hand into the page's engine; owns no account state.
            wasm_bindgen_futures::spawn_local(async move {
                let res = web_track(input, speed).await;
                if let Ok(mut s) = slot.lock() {
                    *s = Some(res);
                }
            });
        }
        // spawn-detached: the page's player reads one file and answers only its channel.
        wasm_bindgen_futures::spawn_local(async move {
            let stream = match &input {
                AudioInputSpec::Stream(s) => Some(Arc::downgrade(s)),
                _ => None,
            };
            if let Ok(i) = crate::audio::resident(&input).await {
                web::decode(i, stream, made_at, from, cmd_rx, tx).await;
            }
        });
    }
    #[cfg(not(target_family = "wasm"))]
    if info.audio {
        let (slot, input, track, duration) = (slot.clone(), input.clone(), track.clone(), info.duration);
        // spawn-detached: decodes bytes in hand into the engine; owns no account state.
        crate::thread::spawn(move || {
            let res = if (speed - 1.).abs() < 1e-3 && !segmented(&input) {
                input.open().and_then(|i| load_audio(i, duration))
            } else {
                stretched(&track, Some(&input), speed, duration)
            };
            if let Ok(mut s) = slot.lock() {
                *s = Some(res);
            }
        });
    }
    // spawn-detached: the decoder reads one file and answers only its channel.
    #[cfg(not(target_family = "wasm"))]
    let decoder = crate::thread::Builder::new()
        .name("video-decode".into())
        .spawn(move || {
            if let Ok(i) = input.open() {
                let _ = decode(i, made_at, from, cmd_rx, tx, true);
            }
        })
        .ok()?;
    // The picture's reader leads the stream: the sound's can sit lower in the file yet ahead.
    #[cfg(not(target_family = "wasm"))]
    if let Some(n) = &net {
        n.lead(decoder.thread().id());
    }
    Some(Play {
        cmd: cmd_tx,
        target,
        frames: rx,
        next: None,
        epoch: 0,
        fresh: true,
        aim: None,
        clock: Clock { anchor: from, at: None, rate: speed },
        started: false,
        audio: slot,
        source: None,
        speed,
        track,
        silent: false,
        heard: None,
        ended: false,
        net,
        rebuffering: false,
        resumed: false,
        starved: None,
    })
}

/// A clip's sound as captions read it: 16 kHz mono from any moment.
#[cfg(all(feature = "video", not(target_family = "wasm")))]
struct Hearing(ff::AudioReader);

#[cfg(all(feature = "video", not(target_family = "wasm")))]
impl crate::captions::Sound for Hearing {
    fn read(&mut self, from: u64, to: u64) -> Vec<f32> {
        let rate = self.0.rate();
        let raw = self.0.window(from, to);
        if rate == 16_000 {
            return raw;
        }
        if rate % 16_000 == 0 {
            let n = (rate / 16_000) as usize;
            return raw.chunks(n).map(|c| c.iter().sum::<f32>() / c.len() as f32).collect();
        }
        crate::simd::audio::linear_resample_mono(&raw, rate, 16_000)
    }
}

#[cfg(not(target_family = "wasm"))]
fn caption_sound(input: &AudioInputSpec) -> Result<Box<dyn crate::captions::Sound>, String> {
    #[cfg(feature = "video")]
    {
        return Ok(Box::new(Hearing(ff::AudioReader::open(&input.open()?)?)));
    }
    #[cfg(not(feature = "video"))]
    {
        let _ = input;
        Err("no decoder".into()) // i18n-exempt: developer error
    }
}

/// A track decoded whole stops here (half an hour at 48 kHz): its container's duration can lie.
const WHOLE_MAX_SAMPLES: usize = 48_000 * 60 * 30;

/// The track through the engine: streamed where it reads the container, made as the engine
/// reads it where the clip is long, decoded whole where neither.
fn load_audio(input: AudioInput, duration: u64) -> Result<u32, String> {
    let e = crate::audio::engine()?;
    let mp4 = input.extension().is_some_and(|x| matches!(x.as_str(), "mp4" | "mov" | "m4v" | "3gp" | "3g2"));
    // A stream decodes as it plays: reading all of it first would download the whole video.
    if (mp4 || input.is_remote()) && let Ok(r) = e.load_from_file(&input) {
        return Ok(r.id);
    }
    if duration > STRETCH_WHOLE_MAX_MS {
        let wav = stretched::open(input, 1., duration)?;
        return e.load_from_file(&AudioInput::Held(wav)).map(|r| r.id);
    }
    let (samples, rate) = decode_audio(&input, WHOLE_MAX_SAMPLES)?;
    e.load_from_samples(samples, rate).map(|r| r.id)
}

#[cfg(target_family = "wasm")]
pub fn run(work: Work) -> futures::channel::oneshot::Receiver<WorkDone> {
    let (tx, rx) = futures::channel::oneshot::channel();
    // spawn-detached: the page reads the file's header and first frame; owns no account state.
    wasm_bindgen_futures::spawn_local(async move {
        let done = match work {
            Work::Probe(att, input, within, at) => {
                let info = match crate::audio::resident(&input).await {
                    Ok(i) => web::probe(i, within, at).await,
                    Err(_) => None,
                };
                WorkDone::Probed(att, info)
            }
        };
        let _ = tx.send(done);
    });
    rx
}

/// A clip's sound in the page's engine: the player itself keeps the pitch at another speed.
#[cfg(target_family = "wasm")]
async fn web_track(input: AudioInputSpec, speed: f32) -> Result<u32, String> {
    let i = crate::audio::resident(&input).await?;
    let e = crate::audio::engine()?;
    let id = e.load_track(&i).await?;
    e.set_rate(id, speed);
    Ok(id)
}

#[cfg(not(target_family = "wasm"))]
pub fn run(work: Work) -> futures::channel::oneshot::Receiver<WorkDone> {
    let (tx, rx) = futures::channel::oneshot::channel();
    // spawn-detached: reads the file's header and first frame; owns no account state.
    crate::thread::spawn(move || {
        let done = match work {
            Work::Probe(att, input, within, at) => {
                let mut info = input.open().ok().and_then(|i| probe(i, within, at));
                if let (AudioInputSpec::Stream(s), Some(i)) = (&input, &mut info)
                    && let Some(ms) = s.playlist_ms()
                {
                    i.duration = ms;
                }
                if let (AudioInputSpec::Stream(s), Some(i)) = (&input, &info) {
                    s.set_duration(i.duration);
                }
                WorkDone::Probed(att, info)
            }
        };
        let _ = tx.send(done);
    });
    rx
}

/// Decoded frames' buffers for the next ones: playback fills the same few instead of
/// allocating (and the allocator keeping) a fresh one per frame.
static BUFFERS: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());
const BUFFERS_KEPT: usize = 8;
/// A clip paused or ended this long lets its decoder go; the frame it shows stays.
const LET_GO: Duration = Duration::from_secs(15);
/// Pictures of clips stopped partway kept for their next sight; past this they decode again.
const PAUSED_FRAMES: usize = 8 << 20;

#[cfg_attr(not(feature = "video"), allow(dead_code))]
fn frame_buffer(len: usize) -> Vec<u8> {
    let mut pool = BUFFERS.lock().unwrap_or_else(|e| e.into_inner());
    match pool.iter().rposition(|b| b.len() == len) {
        Some(i) => pool.swap_remove(i),
        None => vec![0; len],
    }
}

impl Videos {
    pub fn dev_clips(&self) -> serde_json::Value {
        serde_json::json!({
            "clips": self.clips.len(),
            "playing": self.clips.values().filter(|c| c.play.is_some()).count(),
            "spent": self.spent.len(),
            "pooled_buffers": BUFFERS.lock().map_or(0, |p| p.len()),
        })
    }

    /// A retired frame, after the app has handed it to `drop_image`.
    pub fn recycle(&mut self, frame: Arc<RenderImage>) {
        let mut pool = BUFFERS.lock().unwrap_or_else(|e| e.into_inner());
        // Nothing playing needs a buffer next: these go back to the allocator.
        if !self.clips.values().any(|c| c.playing || c.loading) {
            pool.clear();
            self.spent.clear();
            return;
        }
        self.spent.push(frame);
        let mut held = Vec::new();
        for frame in self.spent.drain(..) {
            match Arc::try_unwrap(frame) {
                Ok(image) => {
                    for buffer in image.into_buffers() {
                        // A new size (the window filled or left) never takes the old ones.
                        pool.retain(|b| b.len() == buffer.len());
                        if pool.len() >= BUFFERS_KEPT {
                            pool.remove(0);
                        }
                        pool.push(buffer);
                    }
                }
                Err(frame) => held.push(frame),
            }
        }
        // Still drawn: kept a few frames for its buffer, then left to whoever holds it.
        let over = held.len().saturating_sub(BUFFERS_KEPT);
        self.spent = held.split_off(over);
    }
}

/// A video file's pictures at each of `at`, for a filmstrip; a slot can be sent twice, the
/// second the better. Blocking.
#[cfg(all(feature = "video", not(target_family = "wasm")))]
pub fn stills(path: &std::path::Path, size: (u32, u32), at: &[u64], each: &(dyn Fn(usize, image::RgbaImage) -> bool + Sync)) {
    let open = || crate::audio::AudioInputSpec::File(path.to_path_buf()).open().ok();
    ff::stills(&open, size, at, each);
}

/// A video file's first frame fitted inside `max`; None without FFmpeg.
pub fn poster_within(path: &std::path::Path, max: (u32, u32)) -> Option<Arc<RenderImage>> {
    ff::poster_within(crate::audio::AudioInputSpec::File(path.to_path_buf()).open().ok()?, max)
}

/// A video file's first frame, `scale` of its shown size; None without FFmpeg.
pub fn poster(path: &std::path::Path, scale: f32) -> Option<Arc<RenderImage>> {
    let input = crate::audio::AudioInputSpec::File(path.to_path_buf()).open().ok()?;
    ff::probe(input, (MAX_W * scale, MAX_H * scale), 0)?.poster
}

/// The preview a video is sent with: its shown size and its first frame's thumbhash, so
/// whoever receives it sees the picture before fetching a byte.
pub fn send_preview(path: &std::path::Path) -> Option<vector_core::types::ImageMetadata> {
    let input = crate::audio::AudioInputSpec::File(path.to_path_buf()).open().ok()?;
    preview_of(&ff::probe(input, PREVIEW, 0)?)
}

/// [`send_preview`] of a video held in memory.
pub fn send_preview_of(bytes: Arc<Vec<u8>>) -> Option<vector_core::types::ImageMetadata> {
    preview_of(&ff::probe_bytes(bytes, PREVIEW)?)
}

/// A thumbhash reads 100 pixels a side at most.
const PREVIEW: (f32, f32) = (MAX_W / 4., MAX_H / 4.);

pub fn preview_of(info: &Info) -> Option<vector_core::types::ImageMetadata> {
    let poster = info.poster.as_ref()?;
    let size = poster.size(0);
    let mut bytes = poster.as_bytes(0)?.to_vec();
    crate::media::swap_red_blue(&mut bytes);
    let rgba = image::RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, bytes)?;
    let thumbhash = crate::util::generate_thumbhash_from_image(&image::DynamicImage::ImageRgba8(rgba))?;
    Some(vector_core::types::ImageMetadata { thumbhash, width: info.w, height: info.h })
}

#[cfg(feature = "video")]
#[path = "video_ffmpeg.rs"]
mod ff;

/// Built without FFmpeg: every clip draws as a file.
#[cfg(not(feature = "video"))]
mod ff {
    use super::*;
    pub fn probe_bytes(_: std::sync::Arc<Vec<u8>>, _: (f32, f32)) -> Option<Info> {
        None
    }
    pub fn probe(_: AudioInput, _: (f32, f32), _: u64) -> Option<Info> {
        None
    }
    pub fn poster_within(_: AudioInput, _: (u32, u32)) -> Option<std::sync::Arc<gpui::RenderImage>> {
        None
    }
    pub fn decode(_: AudioInput, _: Target, _: u64, _: Receiver<Cmd>, _: std::sync::mpsc::SyncSender<Out>, _: bool) -> Option<()> {
        None
    }
    pub fn decode_audio(_: &AudioInput, _: usize) -> Result<(Vec<f32>, u32), String> {
        Err("no decoder".into()) // i18n-exempt: developer error
    }
    pub struct AudioReader;
    impl AudioReader {
        pub fn open(_: &AudioInput) -> Result<Self, String> {
            Err("no decoder".into()) // i18n-exempt: developer error
        }
        pub fn rate(&self) -> u32 {
            0
        }
        pub fn seek(&mut self, _: u64) {}
        pub fn window(&mut self, _: u64, _: u64) -> Vec<f32> {
            Vec::new()
        }
        pub fn next(&mut self, _: &mut Vec<f32>) -> Option<Option<f64>> {
            None
        }
    }
}

use ff::{decode, decode_audio, probe};
#[cfg(feature = "video")]
pub use ff::{Sequence, ready as ffmpeg_ready};

#[path = "video_stretched.rs"]
mod stretched;

#[cfg(target_family = "wasm")]
#[path = "webvideo.rs"]
mod web;

// ── The player ──────────────────────────────────────────────────────────────────────────

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

/// The clip at its fitted size, its controls over it while paused or pointed at.
/// `radius`: the top corners' and the bottom corners'.
pub fn view(id: &str, clip: &Clip, dim: bool, size: Option<(f32, f32)>, radius: (f32, f32), on: OnAct) -> AnyElement {
    view_with(id, clip, dim, size, radius, on, Bar { pop: false, full: clip.big })
}

/// What the control bar offers beyond the row's.
#[derive(Clone, Copy)]
pub struct Bar {
    /// A button that pops the clip out into a window of its own.
    pub pop: bool,
    /// The full screen button shows as leaving it.
    pub full: bool,
}

pub fn view_with(id: &str, clip: &Clip, dim: bool, size: Option<(f32, f32)>, radius: (f32, f32), on: OnAct, extra: Bar) -> AnyElement {
    // Its frames, clock and captions move on their own.
    if clip.play.is_some() || clip.loading || clip.hovered || clip.cc.track.is_some() {
        gpui::keyed_volatile();
    }
    let (top, bottom) = (px(radius.0), px(radius.1));
    let info = clip.info.as_ref();
    let (w, h) = size.unwrap_or_else(|| info.map_or((MAX_W, MAX_H * 0.6), |i| fit(i.w, i.h)));
    #[cfg(feature = "devctl")]
    let w = std::env::var("VECTOR_VIDEO_W").ok().and_then(|v| v.parse().ok()).unwrap_or(w);
    let scale = crate::media::scale();
    if let Some(left) = clip.draws_in((w * scale, h * scale)) {
        gpui::keyed_for(left.max(Duration::from_millis(16)));
    }
    let picture = clip.picture();
    let duration = info.map_or(0, |i| i.duration);
    let pos = clip.position().min(duration);
    let shown = clip.controls() && !dim;
    let frac = if duration > 0 { pos as f32 / duration as f32 } else { 0. };
    let playing = clip.playing || clip.loading;
    let started = playing || pos > 0;
    let (o1, o2, o3, o4, o5) = (on.clone(), on.clone(), on.clone(), on.clone(), on.clone());
    let (o6, o7, o8) = (on.clone(), on.clone(), on.clone());
    let speed_label = if (clip.speed - clip.speed.round()).abs() < 1e-3 {
        format!("{}×", clip.speed as u32)
    } else {
        format!("{}×", clip.speed)
    };
    let level = if clip.muted { 0. } else { clip.volume };
    let full = extra.full;
    let o9 = on.clone();
    #[cfg(target_family = "wasm")]
    let menu_on = on.clone();
    #[cfg(target_family = "wasm")]
    let menu = crate::nativemenu::Clip {
        source: clip.source.clone(),
        at: pos,
        playing: clip.playing,
        muted: clip.muted,
        rate: clip.speed,
        looped: clip.looped,
    };
    let time: SharedString = format!("{} / {}", crate::audio::format_time(pos), crate::audio::format_time(duration)).into();
    // A clip past an hour has a longer time readout; the seek bar keeps its room.
    let long = if duration >= 3_600_000 { 60. } else { 0. };
    // A silent clip has nothing to turn down; until the probe lands the button holds its place.
    let sounds = info.is_none_or(|i| i.audio);
    let narrow_level = w < 380. + long && info.is_some_and(|i| i.audio);
    let cc_able = crate::captions::available() && info.is_some_and(|i| i.audio);
    // Where the bar has room the captions sit in it; else at the picture's top right.
    let cc_in_bar = cc_able && w >= 420. + long;
    let prefs = crate::captions::prefs();
    let cc_buttons = || crate::captionview::buttons(id, prefs.on, clip.cc.page.is_some(), clip.cc.slow, w < 180., &on);
    let button = |icon: &'static str, key: &'static str, label: SharedString, act: Act, on: OnAct| {
        div()
            .id(SharedString::from(format!("{key}-{id}")))
            .aria_label(label)
            .size(px(28.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(14.))
            .cursor_pointer()
            .hover(|s| s.bg(white_a(0.12)))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                on(act.clone(), w, cx)
            })
            .child(svg().path(icon).size(px(16.)).text_color(gpui::white()))
    };
    let held_up = on.clone();
    let bar = div()
        .id(SharedString::from(format!("vbar-{id}")))
        // A finger that misses a button must not clear the bar away.
        .on_click(move |_, w, cx| {
            if w.last_input_was_touch() {
                cx.stop_propagation();
                held_up(Act::Reveal, w, cx)
            }
        })
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(44.))
        .px(px(6.))
        .pb(px(4.))
        .flex()
        .items_end()
        .bg(gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(gpui::black().opacity(0.), 0.),
            gpui::linear_color_stop(gpui::black().opacity(0.55), 1.),
        ))
        .child(
            div()
                .w_full()
                .h(px(28.))
                .flex()
                .items_center()
                .gap(px(4.))
                .keep_ltr()
                .child(button(
                    if playing { "icons/pause.svg" } else { "icons/play.svg" },
                    "vplay",
                    if playing { crate::t::audio_pause() } else { crate::t::audio_play() },
                    Act::Toggle,
                    o2,
                ))
                // A narrow clip gives its time's room to the buttons.
                .when(w >= 260., |d| {
                    d.child(time_readout(format!("vtime-{id}"), pos, duration).text_size(px(12.)).text_color(gpui::white()))
                })
                .child(scrubber(id, frac, &clip.held, time.clone(), duration > 0, clip.scrub.is_some(), o3))
                .when(w >= 290., |d| {
                    d.child(
                        div()
                            .id(SharedString::from(format!("vspeed-{id}")))
                            .aria_label(crate::t::video_speed())
                            .aria_value(speed_label.clone())
                            .h(px(22.))
                            .min_w(px(34.))
                            .px(px(5.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(11.))
                            .cursor_pointer()
                            .text_size(px(12.))
                            .text_color(gpui::white())
                            .hover(|s| s.bg(white_a(0.12)))
                            .on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                o8(Act::Speed, w, cx)
                            })
                            .child(speed_label),
                    )
                })
                .when(sounds, |d| d.child({
                    let mute = button(
                        if clip.muted { "icons/volume-mute.svg" } else { "icons/volume-max.svg" },
                        "vmute",
                        if clip.muted { crate::t::video_unmute() } else { crate::t::video_mute() },
                        Act::Mute,
                        o4,
                    );
                    if narrow_level {
                        let (hover_button, hover_level, set_level) = (on.clone(), on.clone(), on.clone());
                        let track = (h - 70.).clamp(36., 96.);
                        div()
                            .relative()
                            .flex_none()
                            .child(mute.on_hover(move |on, w, cx| hover_button(Act::LevelHover(0, *on), w, cx)))
                            .when(clip.level_open(), |d| {
                                d.child(
                                    div()
                                        .id(SharedString::from(format!("vvolpop-{id}")))
                                        .absolute()
                                        .left_0()
                                        // Overlapping the button, so the pointer never crosses a gap.
                                        .bottom(px(26.))
                                        .w(px(28.))
                                        .pt(px(16.))
                                        .pb(px(16.))
                                        .rounded(px(14.))
                                        .bg(gpui::black().opacity(0.48))
                                        .on_hover(move |on, w, cx| hover_level(Act::LevelHover(1, *on), w, cx))
                                        .on_click(|_, _, cx| cx.stop_propagation())
                                        .child(div().w_full().h(px(track)).child(slider(
                                            &format!("vvol-{id}"),
                                            crate::t::video_volume(),
                                            format!("{}%", (level * 100.).round()).into(),
                                            level,
                                            &[],
                                            true,
                                            clip.leveling,
                                            true,
                                            set_level,
                                            Act::Volume,
                                        ))),
                                )
                            })
                            .into_any_element()
                    } else {
                        mute.into_any_element()
                    }
                }))
                // The seek bar keeps its room: the level, then the speed, then the time give way.
                .when(w >= 380. + long && info.is_some_and(|i| i.audio), |d| {
                    // Room for the knob, which overhangs the track's ends.
                    d.child(div().w(px(56.)).flex_none().h(px(20.)).mx(px(6.)).child(slider(
                        &format!("vvol-{id}"),
                        crate::t::video_volume(),
                        format!("{}%", (level * 100.).round()).into(),
                        level,
                        &[],
                        true,
                        clip.leveling,
                        false,
                        o6,
                        Act::Volume,
                    )))
                })
                .when(extra.pop && w >= 220., |d| {
                    d.child(button("ui/media-popout.svg", "vpop", crate::t::media_pop_out(), Act::PopOut, o9))
                })
                .when(cc_in_bar, |d| {
                    let (a, b) = cc_buttons();
                    d.child(a).child(b)
                })
                .child(button(
                    if full { "ui/video-exit-full.svg" } else { "ui/video-full.svg" },
                    "vfull",
                    if full { crate::t::video_exit_full_screen() } else { crate::t::video_full_screen() },
                    Act::Fullscreen,
                    o7,
                )),
        );
    let veil = (!playing && pos == 0 && !dim).then(|| {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .size(px(52.))
                    .rounded(px(26.))
                    .bg(gpui::black().opacity(0.45))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(svg().path("icons/play.svg").size(px(22.)).text_color(gpui::white())),
            )
    });
    let spun = clip.spinner();
    let spin = (spun > 0. && !dim).then(|| {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(div().size(px(36.)).child(crate::attachments::spinner(36., 3., 1., 0.25, white_a(0.2 * spun), white_a(spun))))
    });
    let cc_bottom = if shown { 52. } else { 14. };
    let cc_line = cc_able.then(|| match clip.cc.line(pos, &prefs) {
        Some(line) => Some(crate::captionview::overlay(line.into(), w, h, cc_bottom, &prefs)),
        None => clip.cc.status(pos, &prefs, true).map(|h| match h {
            crate::captionview::Hold::Say(t) => crate::captionview::note(t, cc_bottom),
            crate::captionview::Hold::Busy => crate::captionview::busy(cc_bottom),
        }),
    });
    let cc_corner = (cc_able && !cc_in_bar && shown).then(|| {
        let (a, b) = cc_buttons();
        div().absolute().top(px(8.)).right(px(8.)).flex().gap(px(2.)).p(px(2.)).rounded(px(18.)).bg(gpui::black().opacity(0.45)).child(a).child(b)
    });
    let cc_panel = clip.cc.page.filter(|_| cc_able && shown).map(|page| {
        let heard = clip.cc.track.as_ref().and_then(|t| t.language());
        let pw = (w - 12.).clamp(120., 270.);
        let room = if cc_in_bar { h - 60. } else { h - 92. };
        let panel = crate::captionview::panel(id, page, &prefs, heard.as_deref(), clip.cc.slow, pw, room.max(70.), &on);
        div().absolute().right(px(6.)).when(cc_in_bar, |d| d.bottom(px(52.))).when(!cc_in_bar, |d| d.top(px(46.))).child(panel)
    });
    // Under the controls, so a button or the seek bar takes its own taps.
    let sides = (started && !dim).then(|| {
        [false, true].map(|forward| {
            let on = on.clone();
            div()
                .id(SharedString::from(format!("vside-{forward}-{id}")))
                .absolute()
                .top_0()
                .bottom_0()
                .w(gpui::relative(0.35))
                .map(|d| if forward != gpui::layout_rtl() { d.right_0() } else { d.left_0() })
                .on_click(move |e, w, cx| {
                    if w.last_input_was_touch() {
                        cx.stop_propagation();
                        on(Act::SideTap(forward, e.click_count()), w, cx)
                    }
                })
        })
    });
    let mark = clip.skip_mark().filter(|_| !dim).map(|(s, left)| {
        gpui::keyed_for(left);
        let sign = if s.forward { '+' } else { '\u{2212}' };
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .w(gpui::relative(0.35))
            .map(|d| if s.forward != gpui::layout_rtl() { d.right_0() } else { d.left_0() })
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .px(px(10.))
                    .py(px(5.))
                    .rounded(px(14.))
                    .bg(gpui::black().opacity(0.55))
                    .text_size(px(13.))
                    .text_color(gpui::white())
                    .whitespace_nowrap()
                    .child(format!("{sign}{}", crate::audio::format_time(s.secs * 1000))),
            )
    });
    let player = div()
        .id(SharedString::from(format!("video-{id}")))
        .relative()
        .w(px(w))
        .h(px(h))
        .rounded_t(top)
        .rounded_b(bottom)
        .overflow_hidden()
        .bg(gpui::black())
        .cursor_pointer()
        .when(dim, |d| d.opacity(0.25))
        .on_hover(move |on, w, cx| o5(Act::Hover(*on), w, cx))
        .on_mouse_move(move |_: &MouseMoveEvent, w, cx| o1(Act::Moved, w, cx))
        .on_click(move |_, w, cx| {
            cx.stop_propagation();
            // By finger, a started clip pauses only from its button.
            match (w.last_input_was_touch(), started) {
                (false, _) => on(Act::Toggle, w, cx),
                (true, true) => on(Act::Tap, w, cx),
                (true, false) => {
                    on(Act::Toggle, w, cx);
                    on(Act::Reveal, w, cx)
                }
            }
        })
        .children(picture.map(|p| img(p).size_full().object_fit(ObjectFit::Contain).rounded_t(top).rounded_b(bottom)))
        .children(veil)
        .children(spin)
        .children(cc_line.flatten())
        .children(sides.into_iter().flatten())
        .children(mark)
        .when(shown, |d| d.child(bar))
        .children(cc_corner)
        .children(cc_panel);
    #[cfg(target_family = "wasm")]
    let player = crate::nativemenu::video(player, menu, move |said, w, cx| {
        use crate::nativemenu::Said;
        let act = match said {
            Said::Play(on) => Act::Set(Set::Playing(on)),
            Said::Muted(on) => Act::Set(Set::Muted(on)),
            Said::Rate(speed) => Act::Set(Set::Speed(speed)),
            Said::Loop(on) => Act::Set(Set::Loop(on)),
            Said::Controls => Act::Reveal,
            // The browser's element plays on, full screen, until it is left.
            Said::Full => Act::Set(Set::Playing(false)),
            Said::Left(ms, playing) => Act::Set(Set::At(ms, playing)),
        };
        menu_on(act, w, cx)
    });
    player
        .into_any_element()
}

/// A clip playing in a window of its own: its poster, dimmed, and a press brings the window up.
pub fn popped_view(id: &str, clip: &Clip, size: Option<(f32, f32)>, radius: (f32, f32), on: OnAct) -> AnyElement {
    let info = clip.info.as_ref();
    let (w, h) = size.unwrap_or_else(|| info.map_or((MAX_W, MAX_H * 0.6), |i| fit(i.w, i.h)));
    let (top, bottom) = (px(radius.0), px(radius.1));
    let poster = info.and_then(|i| i.poster.clone()).or_else(|| clip.picture());
    div()
        .id(SharedString::from(format!("video-popped-{id}")))
        .relative()
        .w(px(w))
        .h(px(h))
        .rounded_t(top)
        .rounded_b(bottom)
        .overflow_hidden()
        .bg(gpui::black())
        .cursor_pointer()
        .aria_label(crate::t::video_popped_out())
        .on_click(move |_, w, cx| {
            cx.stop_propagation();
            on(Act::PopOut, w, cx)
        })
        .children(poster.map(|p| img(p).size_full().object_fit(ObjectFit::Contain).opacity(0.3)))
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .px(px(12.))
                .child(svg().path("ui/media-popout.svg").size(px(22.)).text_color(white_a(0.85)))
                .child(div().text_size(px(13.)).text_color(white_a(0.85)).text_center().child(crate::t::video_popped_out())),
        )
        .into_any_element()
}

fn scrubber(id: &str, frac: f32, held: &[(f32, f32)], time: SharedString, seekable: bool, dragging: bool, on: OnAct) -> impl IntoElement {
    div().flex_1().h(px(20.)).mx(px(6.)).child(slider(&format!("vseek-{id}"), crate::t::audio_seek(), time, frac, held, seekable, dragging, false, on, Act::Seek))
}

thread_local! {
    static PRESSED: std::cell::RefCell<Option<SharedString>> = const { std::cell::RefCell::new(None) };
}

/// A track's press, held apart from the frame that paints it: its release can arrive first.
pub(crate) fn press(key: &SharedString) {
    PRESSED.with_borrow_mut(|p| *p = Some(key.clone()));
}

pub(crate) fn is_pressed(key: &SharedString) -> bool {
    PRESSED.with_borrow(|p| p.as_ref() == Some(key))
}

/// Whether this release ends a press on `key`.
pub(crate) fn release(key: &SharedString) -> bool {
    PRESSED.with_borrow_mut(|p| p.take_if(|k| *k == *key).is_some())
}

/// "pos / total" at a width that holds while `pos` counts: tabular digits, and `pos` right-aligned
/// in the room `total` takes.
pub fn time_readout(key: String, pos: u64, total: u64) -> gpui::Stateful<gpui::Div> {
    let (pos, total) = (crate::audio::format_time(pos), crate::audio::format_time(total));
    div()
        .id(SharedString::from(key))
        .flex_none()
        .flex()
        .whitespace_nowrap()
        .font_features(crate::kit::tabular())
        // One label for the screen reader, rather than the room-holding copy and both halves.
        .role(gpui::Role::Label)
        .aria_label(format!("{pos} / {total}"))
        .child(div().relative().child(div().invisible().child(total.clone())).child(div().absolute().top_0().right_0().child(pos)))
        .child(format!(" / {total}"))
}

/// A track with a knob: `act(fraction, done)` as it is pressed, dragged and let go. A `vertical`
/// one fills from the bottom.
#[allow(clippy::too_many_arguments)]
fn slider(key: &str, label: SharedString, value: SharedString, frac: f32, held: &[(f32, f32)], live: bool, dragging: bool, vertical: bool, on: OnAct, act: fn(f32, bool) -> Act) -> impl IntoElement {
    let seekable = live;
    let held = held.to_vec();
    let key = SharedString::from(key.to_string());
    let name = key.clone();
    // A click glides the knob there; a drag it follows exactly.
    let shown = if vertical {
        crate::kit::ease(format!("{key}-at").into(), frac, if dragging { 0. } else { 0.15 }, crate::kit::bezier(0.22, 1., 0.36, 1.))
    } else {
        frac
    };
    let halo_key = SharedString::from(format!("{key}-halo"));
    div()
        .id(key)
        .as_slider(label, value, frac)
        .when(live, |d| {
            let on = on.clone();
            d.seek_keys(frac, 0.05, move |f, w, cx| on(act(f, true), w, cx))
        })
        .size_full()
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            canvas(
                move |bounds, window, _| {
                    // The vertical knob overhangs the track's ends by half its size.
                    let reach = if vertical { px(10.) } else { px(0.) };
                    let reach = Bounds::new(gpui::point(bounds.origin.x, bounds.origin.y - reach), gpui::size(bounds.size.width, bounds.size.height + reach * 2.));
                    window.insert_hitbox(reach, HitboxBehavior::Normal)
                },
                move |bounds: Bounds<Pixels>, hitbox, window, _| {
                    let (track, done, knob) = if vertical {
                        let mid = bounds.center().x;
                        let (y0, h) = (bounds.origin.y, bounds.size.height);
                        let top = y0 + h * (1. - shown);
                        let center = gpui::point(mid, top);
                        // The halo answers the knob itself, not the track around it.
                        let on_knob = move |p: gpui::Point<Pixels>| {
                            let (dx, dy) = (f32::from(p.x - center.x), f32::from(p.y - center.y));
                            dx * dx + dy * dy <= 12. * 12.
                        };
                        let hot = dragging || (hitbox.is_hovered(window) && on_knob(window.mouse_position()));
                        let grow = crate::kit::ease(halo_key.clone(), hot as u8 as f32, 0.25, crate::kit::bezier(0.22, 1., 0.36, 1.));
                        let line = |from, len| Bounds::new(gpui::point(mid - px(2.), from), gpui::size(px(4.), len));
                        let round = |d: f32| Bounds::new(gpui::point(mid - px(d / 2.), top - px(d / 2.)), gpui::size(px(d), px(d)));
                        window.paint_quad(gpui::fill(line(y0, h), white_a(0.35)).corner_radii(px(2.)));
                        window.paint_quad(gpui::fill(line(top, h * shown), gpui::white()).corner_radii(px(2.)));
                        if grow > 0. {
                            let d = 16. + 15. * grow;
                            let alpha = if dragging { 0.28 } else { 0.22 };
                            window.paint_quad(gpui::fill(round(d), white_a(alpha * grow)).corner_radii(px(d / 2.)));
                        }
                        window.paint_quad(gpui::fill(round(16.), gpui::white()).corner_radii(px(8.)));
                        if shown != frac || grow != hot as u8 as f32 {
                            window.request_animation_frame();
                        }
                        // Crossing the knob's edge redraws, through the player's own hover act.
                        let (was, on, hitbox) = (hot, on.clone(), hitbox.clone());
                        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                            if phase.bubble() && !e.dragging() && (hitbox.is_hovered(window) && on_knob(e.position)) != was {
                                on(Act::LevelHover(1, true), window, cx);
                            }
                        });
                        (None, None, None)
                    } else {
                        let mid = bounds.center().y;
                        let (x0, w) = (bounds.origin.x, bounds.size.width);
                        (
                            Some(Bounds::new(gpui::point(x0, mid - px(2.)), gpui::size(w, px(4.)))),
                            Some(Bounds::new(gpui::point(x0, mid - px(2.)), gpui::size(w * frac, px(4.)))),
                            Some(Bounds::new(gpui::point(x0 + w * frac - px(6.), mid - px(6.)), gpui::size(px(12.), px(12.)))),
                        )
                    };
                    if let (Some(track), Some(done), Some(knob)) = (track, done, knob) {
                        window.paint_quad(gpui::fill(track, white_a(0.3)).corner_radii(px(2.)));
                        for &(a, b) in &held {
                            let (x0, w) = (track.origin.x, track.size.width);
                            let part = Bounds::new(gpui::point(x0 + w * a, track.origin.y), gpui::size((w * (b - a)).max(px(2.)), track.size.height));
                            window.paint_quad(gpui::fill(part, white_a(0.5)).corner_radii(px(2.)));
                        }
                        window.paint_quad(gpui::fill(done, gpui::white()).corner_radii(px(2.)));
                        window.paint_quad(gpui::fill(knob, gpui::white()).corner_radii(px(6.)));
                    }
                    if !seekable {
                        return;
                    }
                    window.set_cursor_style(CursorStyle::PointingHand, &hitbox);
                    let at = move |p: gpui::Point<Pixels>| {
                        if vertical {
                            1. - f32::from(p.y - bounds.origin.y) / f32::from(bounds.size.height).max(1.)
                        } else {
                            f32::from(p.x - bounds.origin.x) / f32::from(bounds.size.width).max(1.)
                        }
                    };
                    {
                        let (on, hitbox, name) = (on.clone(), hitbox.clone(), name.clone());
                        window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                            if phase.bubble() && e.button == MouseButton::Left && hitbox.is_hovered(window) {
                                cx.stop_propagation();
                                press(&name);
                                on(act(at(e.position).clamp(0., 1.), false), window, cx);
                            }
                        });
                    }
                    if dragging {
                        // One clip can show several tracks at once (inline and fullscreen): only the pressed one follows.
                        let (on, name) = (on.clone(), name.clone());
                        window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                            if phase.bubble() && e.dragging() && is_pressed(&name) {
                                on(act(at(e.position).clamp(0., 1.), false), window, cx);
                            }
                        });
                    }
                    {
                        // Held by name, not per frame: the press redraws this bar before the finger moves.
                        let (on, hitbox, name) = (on.clone(), hitbox.clone(), name.clone());
                        window.on_mouse_event(move |e: &gpui::TouchDragEvent, phase, window, cx| {
                            if !phase.bubble() {
                                return;
                            }
                            match e.phase {
                                gpui::TouchPhase::Started if !window.default_prevented() && hitbox.is_hovered(window) => {
                                    window.prevent_default();
                                    press(&name);
                                }
                                gpui::TouchPhase::Moved if is_pressed(&name) => {}
                                gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled if release(&name) => {}
                                _ => return,
                            }
                            let done = matches!(e.phase, gpui::TouchPhase::Ended | gpui::TouchPhase::Cancelled);
                            on(act(at(e.position).clamp(0., 1.), done), window, cx);
                        });
                    }
                    window.on_mouse_event(move |e: &MouseUpEvent, phase, window, cx| {
                        if phase.bubble() && release(&name) {
                            on(act(at(e.position).clamp(0., 1.), true), window, cx);
                        }
                    });
                },
            )
            .size_full(),
        )
}

#[cfg(feature = "video")]
#[path = "../shared/src/video.rs"]
mod encode;

#[cfg(feature = "video")]
pub use encode::{Quality, compress};

/// Hardware H.264 only: a system FFmpeg's own `mpeg4` encoder makes clips phones play badly.
#[cfg(feature = "video")]
pub fn available() -> bool {
    static OK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *OK.get_or_init(|| {
        let test = std::env::var_os("VECTOR_VIDEO_TEST_ENCODER").is_some();
        encode::available()
            && (test
                || ["h264_videotoolbox", "h264_mediacodec", "h264_mf"]
                    .iter()
                    .any(|n| ffmpeg_next::encoder::find_by_name(n).is_some()))
    })
}

#[cfg(not(feature = "video"))]
pub fn available() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clip_let_go_comes_back_where_it_stood() {
        let mut v = Videos::default();
        let poster = Arc::new(RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(512, 512))]));
        let info = |poster| Info { w: 16, h: 9, duration: 10_000, audio: false, poster };
        let spec = AudioInputSpec::File(std::path::PathBuf::from("/nonexistent.mp4"));
        v.want_probe("a", &spec, (MAX_W, MAX_H));
        v.probed("a".into(), Some(info(Some(poster))));
        let c = v.clips.get_mut("a").unwrap();
        (c.muted, c.position) = (true, 4_000);
        let rest = v.at_rest();
        assert_eq!(rest.len(), 1);
        assert_eq!(rest[0].2, 512 * 512 * 4);
        v.shed("a");
        assert!(v.clip("a").is_none());
        assert_eq!(v.retired.len(), 1);
        v.probed("a".into(), Some(info(None)));
        assert!(v.clip("a").is_some_and(|c| c.muted && c.position == 4_000));
    }
    #[test]
    fn frames_follow_the_largest_place_a_clip_is_drawn_once_it_settles() {
        let ago = |ms: u64| Instant::now().checked_sub(Duration::from_millis(ms)).unwrap();
        let mut v = Videos::default();
        let spec = AudioInputSpec::File(std::path::PathBuf::from("/nonexistent.mp4"));
        let info = || Some(Info { w: 1920, h: 1080, duration: 10_000, audio: false, poster: None });
        v.scale = 2.;
        v.want_probe("a", &spec, (290., 350.));
        assert!(matches!(v.queue.pop(), Some(Work::Probe(_, _, (w, h), _)) if (w, h) == (580., 700.)));
        v.probed("a".into(), info());
        let c = &v.clips["a"];
        assert_eq!(c.pixels(c.within), (580, 326));
        // Drawn as asked, a pixel of rounding aside: nothing to do.
        assert_eq!(c.draws_in((579.4, 326.)), None);
        // The row got wider: asked again once it holds that size.
        assert!(c.draws_in((900., 506.)).is_some_and(|left| !left.is_zero()));
        v.want_probe("a", &spec, (450., 350.));
        assert!(v.queue.is_empty());
        let wide = Drawn { within: (900., 506.), since: ago(500), last: ago(0) };
        v.clips["a"].drawn.set(Some(wide));
        v.want_probe("a", &spec, (450., 350.));
        assert!(matches!(v.queue.pop(), Some(Work::Probe(_, _, (900., 506.), _))));
        v.probed("a".into(), info());
        // Drawn small as well, the large one counts until it has gone.
        let c = &v.clips["a"];
        assert!(c.draws_in((300., 169.)).is_some());
        assert_eq!(c.drawn.get().unwrap().within, (900., 506.));
        c.drawn.set(Some(Drawn { last: ago(300), ..wide }));
        c.draws_in((300., 169.));
        assert_eq!(c.drawn.get().unwrap().within, (300., 169.));
        // One that can't be read again keeps what it shows.
        v.probing.insert("a".into(), ((300., 169.), 0));
        v.probed("a".into(), None);
        assert!(v.clip("a").is_some() && !v.failed("a"));
    }
    #[test]
    fn an_upload_previews_clip_ticks_in_its_card_unless_it_fills_the_window() {
        let mut v = Videos::default();
        let key = format!("{CARD}/a.mp4");
        v.clips.insert(key.clone(), Clip { playing: true, hovered: true, moved: Some(Instant::now()), ..Clip::default() });
        assert!(v.tick().is_none());
        assert!(v.tick_where(Some(&key)).is_some());
        v.full = Some((key, None));
        assert!(v.tick().is_some());
    }
    #[test]
    fn a_tap_shows_and_hides_the_controls_without_pausing() {
        let mut v = Videos::default();
        v.clips.insert("a".into(), Clip { playing: true, ..Clip::default() });
        let up = |v: &Videos| v.clips["a"].controls();
        v.act("a", None, Act::Reveal);
        assert!(up(&v));
        v.act("a", None, Act::Tap);
        assert!(!up(&v) && v.clips["a"].playing);
        v.act("a", None, Act::Tap);
        assert!(up(&v) && v.clips["a"].playing);
        // The button pauses, and a paused clip's controls can still be tapped away.
        v.act("a", None, Act::Toggle);
        assert!(up(&v) && !v.clips["a"].playing);
        v.act("a", None, Act::Tap);
        assert!(!up(&v) && !v.clips["a"].playing);
        // A pointer takes over again.
        v.act("a", None, Act::Moved);
        assert!(up(&v));
    }

    #[test]
    fn a_double_tap_on_a_side_skips_and_more_taps_add_up() {
        let mut v = Videos::default();
        let info = Info { w: 16, h: 9, duration: 60_000, audio: false, poster: None };
        v.clips.insert("a".into(), Clip { info: Some(info), position: 15_000, ..Clip::default() });
        let at = |v: &Videos| v.clips["a"].position();
        v.act("a", None, Act::SideTap(true, 1));
        assert_eq!(at(&v), 15_000);
        v.act("a", None, Act::SideTap(true, 2));
        v.act("a", None, Act::SideTap(true, 3));
        assert_eq!(at(&v), 35_000);
        assert_eq!(v.clips["a"].skip_mark().unwrap().0.secs, 20);
        for taps in 2..=5 {
            v.act("a", None, Act::SideTap(false, taps));
        }
        assert_eq!(at(&v), 0);
        for taps in 2..=9 {
            v.act("a", None, Act::SideTap(true, taps));
        }
        assert_eq!(at(&v), 60_000);
    }

    #[test]
    fn a_clip_stopped_partway_never_comes_back_as_its_first_frame() {
        let picture = |side: u32| Arc::new(RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(side, side))]));
        let info = |poster: &Arc<RenderImage>| Info { w: 640, h: 360, duration: 10_000, audio: false, poster: Some(poster.clone()) };
        let input = || AudioInputSpec::Held([0; 32]);
        let mut v = Videos::default();
        let (first, there) = (picture(64), picture(64));
        v.want_probe("a", &input(), (320., 180.));
        v.probed("a".into(), Some(info(&first)));
        let c = v.clips.get_mut("a").unwrap();
        (c.position, c.frame) = (5_000, Some(there.clone()));

        // Only the poster is offered while the frame fits.
        assert_eq!(v.at_rest()[0].2, crate::media::image_bytes(&first));
        v.shed("a");
        assert!(v.at_rest().is_empty() && Arc::ptr_eq(&v.clips["a"].picture().unwrap(), &there));

        // Too big to keep: it goes, and the next read is of where it stood.
        let side = ((PAUSED_FRAMES / 4) as f64).sqrt() as u32 + 16;
        v.clips.get_mut("a").unwrap().frame = Some(picture(side));
        let over = v.at_rest().remove(0).0;
        v.shed(&over);
        assert!(!v.clips.contains_key("a"));
        v.queue.clear();
        v.want_probe("a", &input(), (320., 180.));
        assert!(matches!(v.queue.pop(), Some(Work::Probe(_, _, _, 5_000))));
        let read = picture(64);
        v.probed("a".into(), Some(info(&read)));
        let c = &v.clips["a"];
        assert!(c.position == 5_000 && Arc::ptr_eq(c.frame.as_ref().unwrap(), &read) && c.info.as_ref().unwrap().poster.is_none());
    }

    #[test]
    fn frames_retired_with_nothing_playing_go_back_to_the_allocator() {
        let mut v = Videos::default();
        let frame = || Arc::new(RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(64, 36))]));
        v.clips.insert("a".into(), Clip { playing: true, ..Clip::default() });
        v.recycle(frame());
        assert_eq!(BUFFERS.lock().unwrap_or_else(|e| e.into_inner()).len(), 1);
        v.clips.get_mut("a").unwrap().playing = false;
        v.recycle(frame());
        assert!(BUFFERS.lock().unwrap_or_else(|e| e.into_inner()).is_empty() && v.spent.is_empty());
    }
}

#[cfg(all(test, feature = "video", not(target_family = "wasm")))]
mod scrub_tests {
    use super::*;
    use openh264::OpenH264API;
    use openh264::encoder::{Encoder, EncoderConfig};
    use openh264::formats::YUVSlices;

    const W: usize = 320;
    const H: usize = 240;

    /// A 30 fps clip as instant replay writes one, a keyframe every `gop` pictures.
    fn clip(name: &str, count: usize, gop: usize) -> std::path::PathBuf {
        let mut enc = Encoder::with_api_config(OpenH264API::from_source(), EncoderConfig::new()).unwrap();
        let frames: Vec<(Vec<u8>, u64, bool)> = (0..count)
            .map(|n| {
                if n % gop == 0 {
                    enc.force_intra_frame();
                }
                let y: Vec<u8> = (0..W * H).map(|i| ((i % W + i / W + n * 3) % 200) as u8 + 20).collect();
                let c = vec![128u8; W * H / 4];
                let mut au = Vec::new();
                enc.encode(&YUVSlices::new((&y, &c, &c), (W, H), (W, W / 2, W / 2))).unwrap().write_vec(&mut au);
                (au, n as u64 * 1_000_000 / 30, n % gop == 0)
            })
            .collect();
        let path = std::env::temp_dir().join(format!("vector-scrub-{name}-{}.mp4", std::process::id()));
        let mut bytes = Vec::new();
        crate::capture::replay::mux(&frames, (W, H), None, &mut bytes).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }

    struct Player {
        cmd: Sender<Cmd>,
        out: Receiver<Out>,
        size: Target,
    }

    impl Player {
        fn open(path: &std::path::Path) -> Player {
            let (cmd, cmds) = std::sync::mpsc::channel();
            let (tx, out) = std::sync::mpsc::sync_channel(QUEUE);
            let input = AudioInputSpec::File(path.to_path_buf()).open().unwrap();
            let size = Target::new((W as u32, H as u32));
            let made_at = size.clone();
            // spawn-detached: a test's decoder over one file.
            std::thread::spawn(move || decode(input, made_at, 0, cmds, tx, false));
            Player { cmd, out, size }
        }

        fn next(&self) -> Out {
            self.out.recv_timeout(Duration::from_secs(20)).expect("the decoder answers")
        }

        /// The times of the pictures a scrub to `ms` showed, ending with the one it holds.
        fn scrubbed(&self, epoch: u32, ms: u64) -> Vec<u64> {
            let mut shown = Vec::new();
            loop {
                match self.next() {
                    Out::Frame { epoch: e, pts, .. } if e == epoch => shown.push(pts),
                    Out::Reached { epoch: e, ms: m } if e == epoch && m == ms => return shown,
                    _ => {}
                }
            }
        }

        fn frames(&self, epoch: u32, n: usize) -> Vec<u64> {
            let mut shown = Vec::new();
            while shown.len() < n {
                if let Out::Frame { epoch: e, pts, .. } = self.next()
                    && e == epoch
                {
                    shown.push(pts);
                }
            }
            shown
        }
    }

    /// The time of the picture on screen at `ms`.
    fn at(ms: u64) -> u64 {
        let n = (ms * 30 + 29) / 1000;
        n * 1000 / 30
    }

    #[test]
    fn a_probe_partway_in_reads_that_moment() {
        let path = clip("probe", 300, 100);
        let read = |ms: u64| {
            let input = AudioInputSpec::File(path.clone()).open().unwrap();
            probe(input, (W as f32, H as f32), ms).unwrap().poster.unwrap().as_bytes(0).unwrap().to_vec()
        };
        let player = Player::open(&path);
        let shown = |epoch: u32, ms: u64| {
            player.cmd.send(Cmd::Seek(ms, epoch)).unwrap();
            loop {
                if let Out::Frame { epoch: e, image: Frame::Rgba(i), .. } = player.next()
                    && e == epoch
                {
                    return RenderImage::new(vec![image::Frame::new(i)]).as_bytes(0).unwrap().to_vec();
                }
            }
        };
        assert!(read(0) != read(5_000));
        for (epoch, ms) in [(1, 5_000), (2, 8_333), (3, 9_900)] {
            assert!(read(ms) == shown(epoch, ms), "at {ms}");
        }
        // Stopped at its very end, or past it: the last picture.
        assert!(read(10_000) == read(9_980) && read(60_000) == read(9_980));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_drag_holds_the_picture_under_the_bar_both_ways() {
        let path = clip("both", 300, 60);
        let p = Player::open(&path);
        let mut held = None;
        // Forward within a run, past keyframes, back within a run, back across them.
        for ms in [500, 900, 5_000, 4_800, 4_790, 1_234, 9_999, 0, 2_000, 2_001] {
            p.cmd.send(Cmd::Scrub(ms, 1)).unwrap();
            let shown = p.scrubbed(1, ms);
            held = shown.last().copied().or(held);
            assert_eq!(held, Some(at(ms)), "at {ms}: {shown:?}");
        }
        assert!(p.out.recv_timeout(Duration::from_millis(200)).is_err(), "a held bar decodes nothing more");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_running_decoder_follows_the_size_it_is_drawn_at() {
        let path = clip("sized", 120, 60);
        let p = Player::open(&path);
        let mut sizes = Vec::new();
        let mut last = None;
        while sizes.len() < 3 {
            let Out::Frame { pts, image: Frame::Rgba(image), .. } = p.next() else { continue };
            assert!(last.is_none_or(|l| pts > l), "no picture is shown twice or skipped back to");
            last = Some(pts);
            if sizes.last() != Some(&image.dimensions()) {
                sizes.push(image.dimensions());
                p.size.set(if sizes.len() == 1 { (160, 120) } else { (300, 225) });
            }
        }
        assert_eq!(sizes, [(W as u32, H as u32), (160, 120), (300, 225)]);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_drag_never_shows_a_picture_farther_from_the_bar() {
        let path = clip("near", 300, 300);
        let p = Player::open(&path);
        p.cmd.send(Cmd::Scrub(8_000, 1)).unwrap();
        p.scrubbed(1, 8_000);
        p.cmd.send(Cmd::Scrub(7_900, 1)).unwrap();
        let shown = p.scrubbed(1, 7_900);
        assert_eq!(shown.last(), Some(&at(7_900)));
        assert!(shown.iter().all(|&t| t.abs_diff(7_900) < at(8_000).abs_diff(7_900)), "{shown:?}");
        let _ = std::fs::remove_file(path);
    }

    /// Pictures kept from the way there answer small steps back; each must still be the one.
    #[test]
    fn small_steps_back_and_forth_stay_exact() {
        let path = clip("steps", 300, 100);
        let p = Player::open(&path);
        let mut held = None;
        let steps = (0..90u64).map(|i| 9_000 - i * 37).chain([5_700, 5_710, 5_690, 5_900, 5_600, 5_601, 5_599, 3_000, 2_990, 3_010, 2_000]);
        for ms in steps {
            p.cmd.send(Cmd::Scrub(ms, 1)).unwrap();
            held = p.scrubbed(1, ms).last().copied().or(held);
            assert_eq!(held, Some(at(ms)), "at {ms}");
        }
        p.cmd.send(Cmd::Seek(2_000, 2)).unwrap();
        assert_eq!(p.frames(2, 3), (60..63).map(|n| n * 1000 / 30).collect::<Vec<_>>());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_fast_drag_ends_on_its_last_word() {
        let path = clip("fast", 300, 60);
        let p = Player::open(&path);
        let last = 6_100;
        for ms in (0..60).map(|i| 9_000 - i * 150).chain((0..40).map(|i| 150 + i * 150)) {
            p.cmd.send(Cmd::Scrub(ms, 1)).unwrap();
            std::thread::sleep(Duration::from_millis(1));
            while p.out.try_recv().is_ok() {}
        }
        p.cmd.send(Cmd::Scrub(last, 1)).unwrap();
        let mut shown = p.scrubbed(1, last);
        while let Ok(o) = p.out.recv_timeout(Duration::from_millis(200)) {
            if let Out::Frame { pts, .. } = o {
                shown.push(pts);
            }
        }
        assert_eq!(shown.last(), Some(&at(last)), "{shown:?}");
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn playback_carries_on_from_where_the_bar_was_let_go() {
        let path = clip("release", 300, 60);
        let p = Player::open(&path);
        p.cmd.send(Cmd::Scrub(3_500, 1)).unwrap();
        p.scrubbed(1, 3_500);
        p.cmd.send(Cmd::Seek(3_500, 2)).unwrap();
        let n = 3_500 * 30 / 1000;
        assert_eq!(p.frames(2, 4), (n..n + 4).map(|n| n * 1000 / 30).collect::<Vec<_>>());
        // And a seek elsewhere, from mid-playback.
        p.cmd.send(Cmd::Seek(200, 3)).unwrap();
        assert_eq!(p.frames(3, 3), (6..9).map(|n| n * 1000 / 30).collect::<Vec<_>>());
        let _ = std::fs::remove_file(path);
    }
}

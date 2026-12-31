//! `CallOverlay.svelte`: a ring card while a call comes in, otherwise a pill that floats above
//! every pane, drags anywhere, remembers where it was left, and opens into volume, the voice
//! meter, the processing switches and a plain-language view of the connection.

use crate::kit::Tipped as _;
use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

use gpui::{
    AnimationExt, AnyElement, App, Bounds, BoxShadow, Hsla, InteractiveElement, IntoElement,
    ParentElement, Pixels, Point, SharedString, StatefulInteractiveElement, Styled, Window, canvas,
    div, point, prelude::FluentBuilder, px, svg, RenderImage,
};
use serde_json::Value;

use crate::data::Store;
use crate::float::{Float, Grab, OnGrab};
use crate::t;
use crate::theme::{ACCENT, c, ca, white_a};

const HISTORY: usize = 60;
/// The level under which a voice lights no glow.
const GLOW_FLOOR: f32 = 0.3;
/// The Vector theme's `--danger-color`.
pub(crate) const DANGER: u32 = crate::theme::DANGER;
const OPEN_W: f32 = 300.;
const PILL_MAX_W: f32 = 320.;
/// How long an ended call stays up to read why.
pub const ENDED_LINGER: Duration = Duration::from_millis(2500);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Ringing,
    Connecting,
    Active,
    Ended,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Quality {
    Excellent,
    Good,
    Fair,
    Poor,
}

impl Quality {
    pub(crate) fn color(self) -> Hsla {
        match self {
            Quality::Excellent => c(crate::theme::ACCENT),
            Quality::Good => c(0xfce459),
            Quality::Fair => c(0xfca559),
            Quality::Poor => c(DANGER),
        }
    }

    pub(crate) fn label(self) -> SharedString {
        match self {
            Quality::Excellent => t::call_quality_excellent(),
            Quality::Good => t::call_quality_good(),
            Quality::Fair => t::call_quality_fair(),
            Quality::Poor => t::call_quality_poor(),
        }
    }
}

pub(crate) fn grade(lost: f32, rtt: f32) -> Quality {
    if lost < 0.5 && rtt < 150. {
        Quality::Excellent
    } else if lost < 2. && rtt < 300. {
        Quality::Good
    } else if lost < 5. && rtt < 500. {
        Quality::Fair
    } else {
        Quality::Poor
    }
}

#[derive(Clone, Default)]
pub struct Stats {
    pub rtt_ms: u32,
    pub path: String,
    pub bitrate_kbps: u32,
    pub net_loss: f32,
    pub received: u64,
    pub concealed: u64,
}

#[derive(Clone, Copy)]
struct Sample {
    rtt: f32,
    lost: f32,
}

#[derive(Clone, Copy)]
pub struct Target {
    /// 0 keeps the source's own height.
    pub height: u32,
    pub fps: u32,
    pub kbps: u32,
    pub limited: bool,
}

/// The one call, mirrored from the backend's `call_state` events.
pub struct Call {
    pub id: Option<String>,
    pub peer: String,
    pub outgoing: bool,
    pub phase: Option<Phase>,
    pub reason: Option<String>,
    pub muted: bool,
    pub peer_muted: bool,
    pub mic_off: bool,
    pub volume: f32,
    active_ms: u64,
    received_at: Instant,
    pub video_offered: bool,
    peer_away: bool,
    stalled: bool,
    stats: Option<Stats>,
    history: VecDeque<Sample>,
    quality: Option<Quality>,
    levels: (f32, f32),
    /// The peer's speaking glow, eased every frame from their live level.
    pub glow: std::cell::RefCell<crate::voice::Glow>,
    /// Ours, drawn only over a game.
    pub own_glow: std::cell::RefCell<crate::voice::Glow>,
    /// The panel's mic meter, eased every frame from the live level and painted live.
    pub meter: Rc<Cell<f32>>,
    meter_at: Cell<Option<Instant>>,
    pub expanded: bool,
    pub pos: Option<Point<Pixels>>,
    pub ended_at: Option<Instant>,
    /// The graph sample under the pointer.
    pub hover: Option<usize>,
    slider: Rc<Cell<Option<Bounds<Pixels>>>>,
    graph: Rc<Cell<Option<Bounds<Pixels>>>>,
    float: Rc<Float>,
    sliding: Rc<Cell<bool>>,
    /// What each side sends on video, camera then screen.
    pub video_mine: [bool; 2],
    pub video_peer: [bool; 2],
    /// The peer named a decoder, so video can go their way at all.
    pub peer_decodes: bool,
    pub paused_by_peer: bool,
    pub(crate) video_stats: [Option<(u32, u32, u32, u32)>; 2],
    /// One of their pictures filling the window.
    pub maximized: Option<usize>,
    /// The full view's controls show until then.
    pub max_controls: Option<Instant>,
    /// How far the full view is zoomed into its picture, and where.
    pub zoom: crate::callpics::Zoom,
    /// The full view as last laid out, for turning pointer input into zoom and pan.
    pub zoom_geom: Cell<crate::callpics::Geom>,
    /// What each of our pictures is set to send.
    video_targets: [Option<Target>; 2],
    /// The panel's open dropdown: the picture, and whether it is the frame rate.
    pub share_audio_mine: bool,
    /// This platform captures a screen's sound itself.
    pub share_audio_native: bool,
    pub share_audio_denied: bool,
    /// Their screen's sound comes with their share; it has a volume of its own.
    pub share_audio_peer: bool,
    pub share_volume: f32,
    share_slider: Rc<Cell<Option<Bounds<Pixels>>>>,
    share_sliding: Rc<Cell<bool>>,
}

impl Default for Call {
    fn default() -> Self {
        Self {
            id: None,
            peer: String::new(),
            outgoing: false,
            phase: None,
            reason: None,
            muted: false,
            peer_muted: false,
            mic_off: false,
            volume: 1.,
            active_ms: 0,
            received_at: Instant::now(),
            video_offered: false,
            peer_away: false,
            stalled: false,
            stats: None,
            history: VecDeque::new(),
            quality: None,
            levels: (0., 0.),
            glow: Default::default(),
            own_glow: Default::default(),
            meter: Rc::default(),
            meter_at: Cell::new(None),
            expanded: false,
            pos: None,
            ended_at: None,
            hover: None,
            slider: Rc::default(),
            graph: Rc::default(),
            float: Rc::default(),
            sliding: Rc::default(),
            video_mine: [false; 2],
            video_peer: [false; 2],
            peer_decodes: false,
            paused_by_peer: false,
            video_stats: [None; 2],
            maximized: None,
            zoom: Default::default(),
            zoom_geom: Cell::default(),
            max_controls: None,
            video_targets: [None; 2],
            share_audio_mine: false,
            share_audio_native: false,
            share_audio_denied: false,
            share_audio_peer: false,
            share_volume: 1.,
            share_slider: Rc::default(),
            share_sliding: Rc::default(),
        }
    }
}

fn phase_of(s: &str) -> Option<Phase> {
    Some(match s {
        "ringing" => Phase::Ringing,
        "connecting" => Phase::Connecting,
        "active" => Phase::Active,
        "ended" => Phase::Ended,
        _ => return None,
    })
}

impl Call {
    /// `s` is the backend's CallState, or null when there is no call.
    pub fn apply_state(&mut self, s: &Value) {
        if s.is_null() {
            self.clear();
            return;
        }
        let str_of = |k: &str| {
            s.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let bool_of = |k: &str| s.get(k).and_then(Value::as_bool).unwrap_or(false);
        let id = str_of("id");
        if self.id.as_deref() != Some(id.as_str()) {
            self.stats = None;
            self.history.clear();
            self.quality = None;
            self.levels = (0., 0.);
            self.hover = None;
            self.video_stats = [None; 2];
            self.maximized = None;
            self.video_targets = [None; 2];
        }
        self.id = Some(id);
        self.peer = str_of("peer");
        self.outgoing = bool_of("outgoing");
        let was = self.phase;
        self.phase = s.get("phase").and_then(Value::as_str).and_then(phase_of);
        self.reason = s.get("reason").and_then(Value::as_str).map(str::to_string);
        self.muted = bool_of("muted");
        self.peer_muted = bool_of("peer_muted");
        self.mic_off = bool_of("mic_off");
        self.volume = s.get("volume").and_then(Value::as_f64).unwrap_or(1.) as f32;
        self.active_ms = s.get("active_ms").and_then(Value::as_u64).unwrap_or(0);
        self.received_at = Instant::now();
        self.video_offered = bool_of("video_offered");
        self.peer_away = bool_of("peer_away");
        self.stalled = bool_of("stalled");
        let tracks = |k: &str| {
            let t = s.get(k);
            let on = |n: &str| t.and_then(|t| t.get(n)).and_then(Value::as_bool).unwrap_or(false);
            [on("camera"), on("screen")]
        };
        self.video_mine = tracks("video_mine");
        self.video_peer = tracks("video_peer");
        self.peer_decodes = s.get("peer_decodes").and_then(Value::as_array).is_some_and(|a| !a.is_empty());
        self.paused_by_peer = bool_of("paused_by_peer");
        self.share_audio_mine = bool_of("share_audio_mine");
        self.share_audio_native = bool_of("share_audio_native");
        self.share_audio_denied = bool_of("share_audio_denied");
        self.share_audio_peer = bool_of("share_audio_peer");
        self.share_volume = s.get("share_volume").and_then(Value::as_f64).unwrap_or(1.) as f32;
        if self.maximized.is_some_and(|k| !self.video_peer[k]) {
            self.maximized = None;
        }
        self.ended_at = (self.phase == Some(Phase::Ended)).then(Instant::now);
        // On a phase change only: a mute or volume update mid-ring keeps the details open.
        if self.phase != was && self.phase != Some(Phase::Active) && self.phase != Some(Phase::Ended) {
            self.expanded = false;
        }
    }

    pub fn clear(&mut self) {
        self.id = None;
        self.video_mine = [false; 2];
        self.video_peer = [false; 2];
        self.maximized = None;
        self.phase = None;
        self.stats = None;
        self.history.clear();
        self.quality = None;
        self.expanded = false;
        self.ended_at = None;
    }

    /// An ended call is gone once it has been up long enough to read.
    pub fn expire(&mut self) -> bool {
        if self.ended_at.is_some_and(|t| t.elapsed() >= ENDED_LINGER) {
            self.clear();
            return true;
        }
        false
    }

    /// The mic's level while a call is up, for the audio settings' meter.
    pub fn live_mic(&self) -> Option<f32> {
        (self.id.is_some() && self.phase.is_some_and(|p| p != Phase::Ended)).then_some(self.levels.0)
    }

    /// Steps the peer's glow toward their level, read live (fixtures: the last event's);
    /// whether another frame is wanted.
    pub fn tick_glow(&self, live: bool) -> bool {
        let level = if !self.live() || self.peer_muted {
            0.
        } else if live {
            vector_core::calls::session::levels_now().map_or(0., |l| l.1)
        } else {
            self.levels.1
        };
        let target = ((level - GLOW_FLOOR) / 0.55).clamp(0., 1.);
        let now = Instant::now();
        let lit = self.glow.borrow_mut().step(&[("peer".to_string(), target)], now);
        lit | self.tick_meter(live, now)
    }

    /// Steps both speaking glows for the game overlay; whether another frame is wanted.
    pub fn tick_overlay_glows(&self, live: bool) -> bool {
        let (mic, peer) = match (self.live(), live) {
            (false, _) => (0., 0.),
            (true, true) => vector_core::calls::session::levels_now().unwrap_or_default(),
            (true, false) => self.levels,
        };
        let target = |level: f32| ((level - GLOW_FLOOR) / 0.55).clamp(0., 1.);
        let mic = if self.muted || self.mic_off { 0. } else { target(mic) };
        let peer = if self.peer_muted { 0. } else { target(peer) };
        let now = Instant::now();
        let lit = self.glow.borrow_mut().step(&[("peer".to_string(), peer)], now);
        self.own_glow.borrow_mut().step(&[("me".to_string(), mic)], now) | lit
    }

    /// Whether the last levels are loud enough to light a glow.
    pub fn speaking(&self) -> bool {
        self.live() && (self.levels.0 > GLOW_FLOOR && !self.muted && !self.mic_off || self.levels.1 > GLOW_FLOOR && !self.peer_muted)
    }

    /// Steps the mic meter toward the live level while the panel shows it; whether it moved.
    fn tick_meter(&self, live: bool, now: Instant) -> bool {
        let target = if !self.live() || !self.expanded || self.muted || self.mic_off {
            0.
        } else if live {
            vector_core::calls::session::levels_now().map_or(0., |l| l.0)
        } else {
            self.levels.0
        }
        .clamp(0., 1.);
        let dt = self.meter_at.replace(Some(now)).map_or(1., |a| now.saturating_duration_since(a).as_secs_f32()).min(1.);
        let was = self.meter.get();
        let v = crate::voice::ease_glow(was, target, dt);
        let v = if (v - target).abs() < 0.002 { target } else { v };
        self.meter.set(v);
        v != was
    }

    pub fn apply_level(&mut self, l: &Value) {
        if l.get("id").and_then(Value::as_str) != self.id.as_deref() {
            return;
        }
        let f = |k: &str| l.get(k).and_then(Value::as_f64).unwrap_or(0.) as f32;
        self.levels = (f("mic"), f("peer"));
    }

    /// One stats line a second: lost audio for this second is what the speaker filled in, over what arrived.
    pub fn apply_stats(&mut self, st: &Value) {
        if st.get("id").and_then(Value::as_str) != self.id.as_deref() {
            return;
        }
        let u = |k: &str| st.get(k).and_then(Value::as_u64).unwrap_or(0);
        let next = Stats {
            rtt_ms: u("rtt_ms") as u32,
            path: st
                .get("path")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            bitrate_kbps: u("bitrate_kbps") as u32,
            net_loss: st.get("net_loss").and_then(Value::as_f64).unwrap_or(0.) as f32,
            received: u("received"),
            concealed: u("concealed"),
        };
        let mut lost = 0.;
        if let Some(prev) = &self.stats
            && next.received > prev.received
        {
            lost = 100. * next.concealed.saturating_sub(prev.concealed) as f32
                / (next.received - prev.received) as f32;
        }
        self.history.push_back(Sample {
            rtt: next.rtt_ms as f32,
            lost: lost.max(0.),
        });
        if self.history.len() > HISTORY {
            self.history.pop_front();
        }
        self.stats = Some(next);
        for (i, k) in ["camera", "screen"].iter().enumerate() {
            let t = st.get("video").and_then(|v| v.get(k));
            let n = |f: &str| t.and_then(|t| t.get(f)).and_then(Value::as_u64).unwrap_or(0) as u32;
            self.video_stats[i] = t.map(|_| (n("width"), n("height"), n("fps"), n("kbps")));
            self.video_targets[i] = t.filter(|_| n("target_kbps") > 0).map(|t| Target {
                height: n("target_height"),
                fps: n("target_fps"),
                kbps: n("target_kbps"),
                limited: t.get("limited").and_then(Value::as_bool).unwrap_or(false),
            });
        }
        let recent: Vec<_> = self.history.iter().rev().take(10).collect();
        let n = recent.len() as f32;
        self.quality = (n > 0.).then(|| {
            grade(
                recent.iter().map(|r| r.lost).sum::<f32>() / n,
                recent.iter().map(|r| r.rtt).sum::<f32>() / n,
            )
        });
    }

    pub fn quality(&self) -> Option<Quality> {
        self.quality
    }

    /// Why the connection is bad enough to mark on the peer; None while it holds up.
    pub(crate) fn trouble(&self) -> Option<SharedString> {
        if !self.live() {
            None
        } else if self.stalled {
            Some(t::call_reconnecting().into())
        } else {
            matches!(self.quality, Some(Quality::Fair | Quality::Poor)).then(|| t::call_weak_connection().into())
        }
    }

    pub fn video_target(&self, k: usize) -> Option<Target> {
        self.video_targets[k]
    }

    pub fn video_stats(&self, k: usize) -> Option<(u32, u32, u32, u32)> {
        self.video_stats[k]
    }

    pub fn live(&self) -> bool {
        self.phase == Some(Phase::Active)
    }

    /// Ringing for us, which takes the ring card rather than the pill.
    pub fn incoming(&self) -> bool {
        self.id.is_some() && self.phase == Some(Phase::Ringing) && !self.outgoing
    }

    pub(crate) fn status(&self) -> String {
        match self.phase {
            Some(Phase::Ringing) => if self.outgoing { t::call_calling() } else { t::call_incoming() }.into(),
            Some(Phase::Connecting) => t::call_connecting().into(),
            Some(Phase::Active) if self.peer_away => t::call_peer_away().into(),
            Some(Phase::Active) if self.stalled => t::call_reconnecting().into(),
            Some(Phase::Active) => {
                clock(self.active_ms + self.received_at.elapsed().as_millis() as u64)
            }
            Some(Phase::Ended) => reason_text(self.reason.as_deref()).into(),
            None => String::new(),
        }
    }

    fn lost_pct(&self) -> f32 {
        let recent: Vec<_> = self.history.iter().rev().take(10).collect();
        if recent.is_empty() {
            return 0.;
        }
        recent.iter().map(|r| r.lost).sum::<f32>() / recent.len() as f32
    }
}

fn reason_text(reason: Option<&str>) -> SharedString {
    match reason {
        Some("rejected") => t::call_ended_declined(),
        Some("busy") => t::call_ended_busy(),
        Some("no_answer") => t::call_ended_no_answer(),
        Some("missed") => t::call_ended_missed(),
        Some("connect_failed") => t::call_ended_connect_failed(),
        Some("disconnected") => t::call_ended_disconnected(),
        Some("audio_failed") => t::call_ended_audio_failed(),
        Some("send_failed") => t::call_ended_send_failed(),
        Some("answered_elsewhere") => t::call_ended_elsewhere(),
        _ => t::call_ended(),
    }
}

pub fn clock(ms: u64) -> String {
    let s = ms / 1000;
    let m = s / 60;
    let h = m / 60;
    crate::lang::digits(if h > 0 {
        format!("{h}:{:02}:{:02}", m % 60, s % 60)
    } else {
        format!("{:02}:{:02}", m % 60, s % 60)
    })
}

fn lost_word(v: f32) -> SharedString {
    if v < 0.05 {
        t::call_graph_lost_none()
    } else if v < 1. {
        t::call_graph_lost_under_one()
    } else {
        t::call_graph_lost_percent(shown_pct(v))
    }
}

/// One decimal under 10, whole above.
fn shown_pct(v: f32) -> f64 {
    let v = f64::from(v);
    if v < 10. { (v * 10.).round() / 10. } else { v.round() }
}

#[derive(Clone, Copy, Debug)]
pub enum Switch {
    AutoGain,
    EchoCancel,
    NoiseSuppress,
}

#[derive(Clone, Debug)]
pub enum Act {
    Accept,
    Reject,
    Hangup,
    Mic,
    Toggle,
    Move(Point<Pixels>),
    Moved,
    Volume(f32),
    ShareVolume(f32),
    Audio(Switch, bool),
    Hover(Option<usize>),
    /// One of our pictures on or off: camera 0, screen 1.
    Video(usize, bool),
    Maximize(Option<usize>),
    WakeControls,
    /// Pointer input on the full view's picture.
    View(crate::callpics::ZoomAct),
    /// Open the stream quality sheet on a picture.
    Quality(usize),
    ChangeScreen,
    ShareAudio(bool),
    /// Where a phone plays the call.
    Route(String),
}

/// The pictures this frame shows, from the video worker.
#[derive(Default)]
pub struct Seen {
    pub peer: [Option<(Arc<RenderImage>, u32, u32)>; 2],
    pub mine: [Option<Arc<RenderImage>>; 2],
    pub dec_fps: [u32; 2],
    /// This device encodes and the peer decodes.
    pub can_send: bool,
}

pub type OnAct = Rc<dyn Fn(Act, &mut Window, &mut App)>;

/// The processing switches as the panel shows them.
pub struct Processing {
    pub auto_gain: bool,
    pub echo_cancel: bool,
    pub noise_suppress: bool,
}

pub(crate) fn accent_mix(pct: f32) -> Hsla {
    let mut a = c(ACCENT);
    a.a = pct.clamp(0., 1.);
    a
}

/// The phone glyph; hung up, it turns about its own box.
pub(crate) fn phone(size: f32, color: Hsla, down: bool) -> impl IntoElement {
    let s = svg().path("ui/call.svg").size(px(size)).text_color(color);
    if down {
        s.with_transformation(gpui::Transformation::rotate(gpui::radians(
            135f32.to_radians(),
        )))
    } else {
        s
    }
}

pub(crate) fn round_btn(id: &'static str, size: f32) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
}

/// `.call-btn`: 34px, a faint wash; on, the accent's.
pub(crate) fn call_btn(id: &'static str, on_state: bool) -> gpui::Stateful<gpui::Div> {
    round_btn(id, 34.)
        .bg(if on_state {
            accent_mix(0.22)
        } else {
            white_a(0.08)
        })
        .text_color(if on_state { c(ACCENT) } else { white_a(0.88) })
        .hover(move |d| {
            d.bg(if on_state {
                accent_mix(0.30)
            } else {
                white_a(0.14)
            })
            .text_color(if on_state { c(ACCENT) } else { c(0xffffff) })
        })
}

pub(crate) fn mic_btn(call: &Call, on: &OnAct) -> impl IntoElement {
    let off = call.muted || call.mic_off;
    let o = on.clone();
    call_btn("call-mic", off)
        .tip(if call.mic_off {
            t::call_mic_off()
        } else if call.muted {
            t::call_unmute()
        } else {
            t::call_mute()
        })
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, w, cx| o(Act::Mic, w, cx))
        .child(
            svg()
                .path(if off {
                    "icons/mic-off.svg"
                } else {
                    "icons/mic-on.svg"
                })
                .size(px(18.7))
                .text_color(if off { c(ACCENT) } else { white_a(0.88) }),
        )
}

fn route_btn(id: &'static str, on: &OnAct) -> Option<impl IntoElement> {
    let o = on.clone();
    crate::route::button(id, move |r, w, cx| o(Act::Route(r), w, cx))
}

pub(crate) fn hangup_btn(on: &OnAct) -> impl IntoElement {
    let o = on.clone();
    round_btn("call-hangup", 34.)
        .tip(t::call_hang_up())
        .bg(c(DANGER))
        .hover(|d| d.bg(c(0xff4db6)))
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, w, cx| o(Act::Hangup, w, cx))
        .child(phone(20., c(0xffffff), true))
}

/// The ring card over everything while a call comes in.
fn ring(call: &Call, store: &Store, on: &OnAct) -> AnyElement {
    let (decline, accept) = (on.clone(), on.clone());
    let pulse = round_btn("call-accept", 60.)
        .tip(t::call_accept())
        .bg(c(ACCENT))
        .on_click(move |_, w, cx| accept(Act::Accept, w, cx))
        .child(phone(28., c(0x111111), false))
        .with_animation(
            "call-ring-pulse",
            gpui::Animation::new(Duration::from_millis(1200)).repeat(),
            |d, t| {
                let (spread, alpha) = if t < 0.5 {
                    let k = ease_in_out(t * 2.);
                    (12. * k, 0.45 * (1. - k))
                } else {
                    let k = ease_in_out((t - 0.5) * 2.);
                    (12. * (1. - k), 0.45 * k)
                };
                d.shadow(vec![BoxShadow {
                    color: accent_mix(alpha),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(spread),
                    inset: false,
                }])
            },
        );
    div()
        .id("call-ring-overlay")
        .absolute()
        .inset_0()
        .occlude()
        .bg(ca(0, 0, 0, 0.7))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .min_w(px(306.))
                .pt(px(28.))
                .px(px(32.))
                .pb(px(24.))
                .rounded(px(20.))
                .bg(c(0x1b1b1b))
                .border_1()
                .border_color(white_a(0.08))
                .child(crate::ui::avatar(store, &call.peer, 84.))
                .child(
                    div()
                        .mt(px(8.))
                        .max_w(px(400.))
                        .truncate()
                        .text_size(px(18.))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(c(0xffffff))
                        .child(store.name(&call.peer)),
                )
                .child(div().text_size(px(13.)).text_color(c(0xb2b2b2)).child(
                    if call.video_offered { t::call_incoming_video() } else { t::call_incoming() },
                ))
                .child(
                    div()
                        .flex()
                        .gap(px(40.))
                        .mt(px(18.))
                        .child(
                            round_btn("call-decline", 60.)
                                .tip(t::call_decline())
                                .bg(c(DANGER))
                                .on_click(move |_, w, cx| decline(Act::Reject, w, cx))
                                .child(phone(28., c(0xffffff), true)),
                        )
                        .child(pulse),
                ),
        )
        .into_any_element()
}

fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn section(title: SharedString) -> impl IntoElement {
    div()
        .mt(px(6.))
        .pt(px(10.))
        .border_t_1()
        .border_color(c(0x262626))
        .text_size(px(11.))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(c(ACCENT))
        .child(title.to_uppercase())
}

pub(crate) fn label(text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .w(px(84.))
        .flex_shrink_0()
        .text_size(px(12.5))
        .text_color(white_a(0.8))
        .child(text.into())
}

fn value(text: impl Into<SharedString>) -> gpui::Div {
    let text = text.into();
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(13.))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(c(0xffffff))
        .when(!text.is_empty(), |d| d.child(text))
}

pub(crate) fn hint(text: impl Into<SharedString>) -> impl IntoElement {
    div()
        .text_size(px(11.))
        .font_weight(gpui::FontWeight::NORMAL)
        .text_color(c(0x8a8a8a))
        .child(text.into())
}

pub(crate) fn dot(q: Quality) -> impl IntoElement {
    div()
        .size(px(7.))
        .flex_shrink_0()
        .rounded_full()
        .bg(q.color())
}

/// The neon toggle at the panel's 0.8 scale.
fn switch(
    id: &'static str,
    label_text: SharedString,
    on_state: bool,
    which: Switch,
    on: &OnAct,
) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .py(px(2.))
        .text_size(px(12.5))
        .text_color(c(0xf6f6f6))
        .child(label_text)
        .child(toggle(id, on_state, Act::Audio(which, !on_state), on))
}

/// The neon toggle itself; a tap sends `act`.
pub(crate) fn toggle(id: &'static str, on_state: bool, act: Act, on: &OnAct) -> impl IntoElement {
    let o = on.clone();
    div()
        .id(id)
        .relative()
        .flex_shrink_0()
        .w(px(40.))
        .h(px(19.2))
        .rounded(px(9.6))
        .cursor_pointer()
        .bg(if on_state {
            gpui::linear_gradient(
                90.,
                gpui::linear_color_stop(c(crate::theme::TOGGLE_FROM), 0.),
                gpui::linear_color_stop(c(crate::theme::TOGGLE_TO), 1.),
            )
        } else {
            c(0x1a1a1a).into()
        })
        .on_click(move |_, w, cx| o(act.clone(), w, cx))
        .child(
            div()
                .absolute()
                .top(px(1.6))
                .left(px(if on_state { 22.4 } else { 1.6 }))
                .size(px(16.))
                .rounded_full()
                .bg(if on_state { c(crate::theme::TOGGLE_KNOB) } else { c(0x333333) }),
        )
}

/// `VoiceMeter`: the gradient spans the track, the level uncovers as much as it reaches.
/// The track's own colour slides over the full gradient as an inset shadow, so the level moves
/// every frame in the presented scene with no render.
/// `tag` tells apart two meters on screen at once.
pub(crate) fn meter(level: Rc<Cell<f32>>, active: bool, height: f32, tag: u64) -> impl IntoElement {
    const TRACK: u32 = 0x1a1a1a;
    div()
        .relative()
        .flex_1()
        .h(px(height))
        .rounded(px(height / 2.))
        .bg(c(TRACK))
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                // Short of the cap: an edge pixel the cover only half covers would show it.
                .right(px(1.5))
                .flex()
                .when(!active, |d| d.opacity(0.35))
                .child(
                    div()
                        .h_full()
                        .w(gpui::relative(0.8))
                        .rounded_l(px(height / 2.))
                        .bg(gpui::linear_gradient(
                            90.,
                            gpui::linear_color_stop(c(0x6ed99e), 0.),
                            gpui::linear_color_stop(c(0xf7e470), 1.),
                        )),
                )
                .child(div().h_full().flex_1().rounded_r(px(height / 2.)).bg(gpui::linear_gradient(
                    90.,
                    gpui::linear_color_stop(c(0xf7e470), 0.),
                    gpui::linear_color_stop(c(0xea6662), 1.),
                ))),
        )
        .child(
            gpui::canvas(
                |_, _, _| {},
                move |b, _, window, _| {
                    // The cover slides off toward the track's start, which RTL mirrors.
                    let width = if gpui::layout_rtl() { b.size.width } else { -b.size.width };
                    let make: Rc<dyn Fn(f32) -> [gpui::BoxShadow; 2]> = Rc::new(move |l| {
                        let cover = |color| gpui::BoxShadow {
                            color,
                            offset: gpui::point(width * (1. - l.clamp(0., 1.)), px(0.)),
                            blur_radius: px(0.),
                            spread_radius: px(0.),
                            inset: true,
                        };
                        [cover(c(TRACK)), cover(gpui::transparent_black())]
                    });
                    window.paint_live_inset_shadows(b, gpui::Corners::all(px(height / 2.)), tag, gpui::LiveShadow { level: level.clone(), make });
                },
            )
            .absolute()
            .inset_0(),
        )
}

/// Their volume, 0 to 200%: an 8px track, the accent to the value, a 14px thumb.
fn volume_slider(call: &Call, on: &OnAct) -> impl IntoElement {
    slider("call-volume", t::call_their_volume(), call.volume, call.slider.clone(), call.sliding.clone(), Act::Volume, on)
}

/// The sound of their shared screen, 0 to 200%, while it comes with the share.
fn share_slider(call: &Call, on: &OnAct) -> impl IntoElement {
    slider("call-share-volume", t::call_their_screen(), call.share_volume, call.share_slider.clone(), call.share_sliding.clone(), Act::ShareVolume, on)
}

fn slider(
    id: &'static str,
    name: gpui::SharedString,
    volume: f32,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    dragging: Rc<Cell<bool>>,
    act: fn(f32) -> Act,
    on: &OnAct,
) -> impl IntoElement {
    let pct = (volume / 2.).clamp(0., 1.);
    let at = |b: Bounds<Pixels>, x: Pixels| {
        let v = crate::kit::track_frac(b, x, px(0.)) * 200.;
        (v / 5.).round() * 5. / 100.
    };
    let down = {
        let (on, bounds, dragging) = (on.clone(), bounds.clone(), dragging.clone());
        move |e: &gpui::MouseDownEvent, w: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            let Some(b) = bounds.get() else { return };
            dragging.set(true);
            on(act(at(b, e.position.x)), w, cx);
        }
    };
    let track = {
        let (on, bounds, dragging) = (on.clone(), bounds.clone(), dragging.clone());
        let record = bounds.clone();
        canvas(
            move |b, _, _| record.set(Some(b)),
            move |_, _, window, _| {
                if !dragging.get() {
                    return;
                }
                let (on, bounds, d) = (on.clone(), bounds.clone(), dragging.clone());
                window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, w, cx| {
                    if phase != gpui::DispatchPhase::Bubble || !d.get() {
                        return;
                    }
                    if !e.dragging() {
                        d.set(false);
                        return;
                    }
                    if let Some(b) = bounds.get() {
                        on(act(at(b, e.position.x)), w, cx);
                    }
                });
                let d = dragging.clone();
                window.on_mouse_event(move |_: &gpui::MouseUpEvent, _, _, _| d.set(false));
            },
        )
        .absolute()
        .inset_0()
    };
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .pt(px(8.))
        .child(label(name.clone()))
        .child(
            div()
                .id(id)
                .as_slider(name, t::percent((volume * 100.).round()), pct)
                .slider_keys(pct, 0.025, {
                    let on = on.clone();
                    move |f, w, cx| on(act((f * 40.).round() / 20.), w, cx)
                })
                .relative()
                .flex_1()
                .min_w_0()
                .h(px(16.))
                .cursor_pointer()
                .on_mouse_down(gpui::MouseButton::Left, down)
                .child(track)
                .child(crate::kit::touch_slide(id, {
                    let (on, bounds) = (on.clone(), bounds.clone());
                    move |p, _, w, cx| {
                        if let Some(b) = bounds.get() {
                            on(act(at(b, p.x)), w, cx);
                        }
                    }
                }))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(4.))
                        .h(px(8.))
                        .rounded(px(4.))
                        .bg(white_a(0.1))
                        .child(
                            div()
                                .h_full()
                                .rounded_l(px(4.))
                                .bg(c(ACCENT))
                                .w(gpui::relative(pct)),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(1.))
                        .left(gpui::relative(pct))
                        .child(
                            div()
                                .ml(px(-14. * pct))
                                .size(px(14.))
                                .rounded_full()
                                .bg(c(0xffffff))
                                .shadow(vec![BoxShadow {
                                    color: ca(0, 0, 0, 0.3),
                                    offset: point(px(0.), px(1.)),
                                    blur_radius: px(4.),
                                    spread_radius: px(0.),
                                    inset: false,
                                }]),
                        ),
                ),
        )
        .child(
            value(format!("{}%", (volume * 100.).round() as i32))
                .w(px(40.))
                .flex_shrink_0()
                .justify_end(),
        )
}

const GRAPH_H: f32 = 72.;
const GRAPH_HEAD: f32 = 34.;

/// Delay as a line, lost audio as bars, over the last minute; the sample under the pointer reads out.
fn graph(call: &Call, on: &OnAct) -> AnyElement {
    let hist: Vec<Sample> = call.history.iter().copied().collect();
    if hist.len() < 2 {
        return div()
            .h(px(GRAPH_H))
            .rounded(px(8.))
            .bg(white_a(0.04))
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(11.5))
            .text_color(c(0x8a8a8a))
            .child(t::call_graph_measuring())
            .into_any_element();
    }
    let max_rtt = hist.iter().map(|r| r.rtt).fold(200f32, f32::max);
    let hover = call.hover.filter(|i| *i < hist.len());
    let n = 60usize;
    let off = n - hist.len();
    let record = call.graph.clone();
    let samples = hist.clone();
    let plot = canvas(
        move |b, _, _| record.set(Some(b)),
        move |b, _, window, _| {
            let w = f32::from(b.size.width);
            let step = w / (n - 1) as f32;
            let at = |i: usize, r: &Sample| {
                let x = (off + i) as f32 * step;
                let y = GRAPH_H - 2. - (r.rtt / max_rtt) * (GRAPH_H - GRAPH_HEAD - 6.);
                (x, y)
            };
            let mut lost = c(0xfca559);
            lost.a = 0.85;
            for (i, r) in samples.iter().enumerate() {
                let hgt =
                    ((r.lost / 10.) * (GRAPH_H - GRAPH_HEAD - 4.)).min(GRAPH_H - GRAPH_HEAD - 4.);
                if hgt <= 0.5 {
                    continue;
                }
                let (x, _) = at(i, r);
                let bw = (step - 0.5).max(1.5);
                window.paint_quad(gpui::fill(
                    Bounds::new(
                        b.origin + point(px(x - step / 2.), px(GRAPH_H - 2. - hgt)),
                        gpui::size(px(bw), px(hgt)),
                    ),
                    lost,
                ));
            }
            let mut path = gpui::PathBuilder::stroke(px(1.5));
            for (i, r) in samples.iter().enumerate() {
                let (x, y) = at(i, r);
                let p = b.origin + point(px(x), px(y));
                if i == 0 {
                    path.move_to(p)
                } else {
                    path.line_to(p)
                }
            }
            if let Ok(p) = path.build() {
                window.paint_path(p, c(ACCENT));
            }
            if let Some(i) = hover {
                let (x, y) = at(i, &samples[i]);
                window.paint_quad(
                    gpui::fill(
                        Bounds::new(
                            b.origin + point(px(x - 3.), px(y - 3.)),
                            gpui::size(px(6.), px(6.)),
                        ),
                        c(0xffffff),
                    )
                    .corner_radii(px(3.)),
                );
            }
        },
    )
    .size_full();
    let pick = {
        let (on, bounds) = (on.clone(), call.graph.clone());
        let len = hist.len();
        move |e: &gpui::MouseMoveEvent, w: &mut Window, cx: &mut App| {
            let Some(b) = bounds.get() else { return };
            let step = f32::from(b.size.width) / (n - 1) as f32;
            let x = f32::from(e.position.x - b.origin.x);
            let i =
                ((x / step).round() as isize - off as isize).clamp(0, len as isize - 1) as usize;
            on(Act::Hover(Some(i)), w, cx);
        }
    };
    let leave = {
        let on = on.clone();
        move |hovered: &bool, w: &mut Window, cx: &mut App| {
            if !*hovered {
                on(Act::Hover(None), w, cx);
            }
        }
    };
    let readout = |i: usize| {
        let r = hist[i];
        let ago = hist.len() - 1 - i;
        div()
            .flex()
            .gap(px(3.))
            .child(
                div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(c(ACCENT))
                    .child(t::call_delay_ms(r.rtt as u32)),
            )
            .child(format!(
                "· {} · {}",
                lost_word(r.lost),
                if ago == 0 { t::call_graph_now() } else { t::call_graph_ago(ago) }
            ))
    };
    let legend = match hover {
        Some(i) => div()
            .text_size(px(11.5))
            .text_color(c(0xf6f6f6))
            .child(readout(i))
            .into_any_element(),
        None => div()
            .flex()
            .justify_between()
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(div().w(px(10.)).h(px(3.)).rounded(px(2.)).bg(c(ACCENT)))
                    .child(t::call_graph_delay(max_rtt as u32)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(div().w(px(10.)).h(px(7.)).rounded(px(2.)).bg(c(0xfca559)))
                    .child(t::call_graph_lost()),
            )
            .into_any_element(),
    };
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .id("call-graph")
                .relative()
                .h(px(GRAPH_H))
                .rounded(px(8.))
                .bg(white_a(0.04))
                .on_mouse_move(pick)
                .on_hover(leave)
                .child(plot),
        )
        .child(
            div()
                .flex()
                .min_h(px(14.))
                .text_size(px(10.5))
                .text_color(c(0x8a8a8a))
                .child(legend),
        )
        .into_any_element()
}

fn panel(call: &Call, proc_: &Processing, seen: &Seen, on: &OnAct) -> impl IntoElement {
    let live = call.live();
    let stats = call.stats.as_ref();
    let lost = call.lost_pct();
    let lost_text = if lost < 0.05 {
        t::call_lost_none()
    } else if lost < 1. {
        t::call_lost_under_one()
    } else {
        t::percent(shown_pct(lost))
    };
    let path = match stats.map(|s| s.path.as_str()) {
        Some("relay") => t::call_via_relay(),
        Some("direct") => t::call_direct(),
        _ => SharedString::default(),
    };
    let bitrate = stats.map(|s| s.bitrate_kbps).filter(|b| *b > 0);
    let bitrate_hint = match (stats.map(|s| s.net_loss).unwrap_or(0.), bitrate) {
        (l, _) if l >= 4. => t::call_bitrate_lowered(),
        (_, Some(b)) if b >= 64 => t::call_bitrate_full(),
        _ => SharedString::default(),
    };
    let row = |id: &'static str, l: SharedString, tip: Option<SharedString>, v: AnyElement| {
        div()
            .flex()
            .items_center()
            .child(div().id(id).when_some(tip, |d, t| d.tip(t)).child(label(l)))
            .child(v)
    };
    div()
        .id("call-panel")
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(10.))
        .pt(px(6.))
        .px(px(14.))
        .pb(px(14.))
        .cursor_default()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(volume_slider(call, on))
        .when(call.share_audio_peer, |d| d.child(share_slider(call, on)))
        .when(!call.muted && !call.mic_off, |d| {
            d.child(
                div()
                    .flex()
                    .items_center()
                    .child(label(t::call_your_voice()))
                    .child(meter(call.meter.clone(), live, 8., 0x6d69_635f_6d65_7472)),
            )
        })
        .children(crate::callpics::panel_blocks(call, on))
        .child(section(t::call_processing()))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(switch(
                    "call-agc",
                    t::call_auto_gain(),
                    proc_.auto_gain,
                    Switch::AutoGain,
                    on,
                ))
                .child(switch(
                    "call-aec",
                    t::call_echo_cancel(),
                    proc_.echo_cancel,
                    Switch::EchoCancel,
                    on,
                ))
                .child(switch(
                    "call-ns",
                    t::call_noise_suppress(),
                    proc_.noise_suppress,
                    Switch::NoiseSuppress,
                    on,
                )),
        )
        .child(section(t::call_connection()))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(row(
                    "call-row-quality",
                    t::call_quality(),
                    None,
                    match call.quality {
                        Some(q) => value("").child(dot(q)).child(q.label()).into_any_element(),
                        None => value(t::call_measuring()).into_any_element(),
                    },
                ))
                .child(row(
                    "call-row-delay",
                    t::call_delay(),
                    None,
                    value(stats.map(|s| t::call_delay_ms(s.rtt_ms)).unwrap_or_else(|| "…".into()))
                        .when(!path.is_empty(), |d| d.child(hint(path)))
                        .into_any_element(),
                ))
                .child(row("call-row-lost", t::call_lost(), Some(t::call_lost_tip()), value(lost_text).into_any_element()))
                .child(row(
                    "call-row-bitrate",
                    t::call_bitrate(),
                    Some(t::call_bitrate_tip()),
                    value(bitrate.map(|b| t::call_bitrate_kbps(b)).unwrap_or_else(|| "…".into()))
                    .when(!bitrate_hint.is_empty(), |d| d.child(hint(bitrate_hint)))
                    .into_any_element(),
                ))
                .children(crate::callpics::peer_lines(call, seen)),
        )
        .child(graph(call, on))
}

/// The pill: its row drags or, tapped, opens the panel.
fn pill(call: &Call, store: &Store, proc_: &Processing, seen: &Seen, win: gpui::Size<Pixels>, chrome: f32, on: &OnAct) -> AnyElement {
    let live = call.live();
    let ended = call.phase == Some(Phase::Ended);
    // The resting ring; the voice's glow lights over it live.
    let ring = vec![BoxShadow {
        color: accent_mix(0.12),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(2.),
        inset: false,
    }];
    let status = div()
        .flex()
        .items_center()
        .gap(px(5.))
        .h(px(13.2))
        .text_size(px(11.5))
        .line_height(px(13.2))
        .text_color(c(0xb2b2b2))
        .font_features(crate::kit::tabular())
        .when_some(call.quality.filter(|_| live), |d, q| d.child(div().id("call-pill-quality").tip(q.label()).child(dot(q))))
        .child(div().truncate().child(if live && call.peer_muted {
            t::call_status_muted(call.status())
        } else {
            call.status().into()
        }));
    let grab: OnGrab = {
        let on = on.clone();
        Rc::new(move |g, w, cx| {
            on(
                match g {
                    Grab::Move(p) => Act::Move(p),
                    Grab::Dropped => Act::Moved,
                    Grab::Tap => Act::Toggle,
                },
                w,
                cx,
            )
        })
    };
    let row = div()
        .id("call-pill-row")
        .tip(t::call_open_channel())
        .relative()
        .flex()
        .flex_shrink_0()
        .items_center()
        .gap(px(8.))
        .pt(px(6.))
        .pb(px(6.))
        .pl(px(6.))
        .pr(px(8.))
        .bg(c(0x181818))
        .rounded_t(px(17.))
        .when(!call.expanded, |d| d.rounded_b(px(17.)))
        .cursor_grab()
        .when(call.expanded, |d| d.border_b_1().border_color(c(0x232425)))
        .on_mouse_down(gpui::MouseButton::Left, call.float.grip())
        .child(
            div()
                .relative()
                .flex()
                .flex_1()
                .items_center()
                .gap(px(8.))
                .min_w_0()
                .my(px(-6.))
                .ml(px(-6.))
                .py(px(6.))
                .pl(px(6.))
                .child(call.float.touch_grip("call-pill-grip", &grab))
                .child(
                    div()
                        .flex()
                        .flex_shrink_0()
                        .relative()
                        .rounded_full()
                        .shadow(ring)
                        .child(crate::voice::glow_layer(call.glow.borrow_mut().cell("peer"), 2., None, "call-pill"))
                        .child(crate::ui::avatar(store, &call.peer, 30.)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .line_height(px(15.))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(c(0xf6f6f6))
                                .child(store.name(&call.peer)),
                        )
                        .child(status),
                )
        )
        .when(!ended, |d| d.children(crate::callpics::buttons(call, seen, on)).children(route_btn("call-route", on)).child(mic_btn(call, on)).child(hangup_btn(on)));
    let pictures = crate::callpics::showing(call);
    let wide = (f32::from(win.width) - 24.).min(480.);
    let body = div()
        .id("call-pill")
        .relative()
        .flex()
        .flex_col()
        .min_h_0()
        .max_w_full()
        .when(pictures, |d| d.w(px(wide + 2.)))
        .when(!pictures && call.expanded, |d| d.w(px(OPEN_W)))
        .when(!pictures && !call.expanded, |d| d.max_w(px(PILL_MAX_W)))
        .rounded(px(18.))
        .bg(c(0x101010))
        .border_1()
        .border_color(c(0x2c2e2f))
        .shadow(vec![BoxShadow {
            color: ca(0, 0, 0, 0.4),
            offset: point(px(0.), px(8.)),
            blur_radius: px(32.),
            spread_radius: px(0.),
            inset: false,
        }])
        .overflow_hidden()
        .occlude()
        .when(ended, |d| d.opacity(0.7))
        .child(row)
        .when(pictures && crate::callpics::max_open(call).is_none(), |d| {
            let max_h = (f32::from(win.height) * 0.5).min(420.);
            d.child(crate::kit::lit(crate::callpics::pictures(call, store, seen, wide, max_h, on)))
        })
        .when(call.expanded && !ended, |d| d.child(panel(call, proc_, seen, on)));
    call.float.place(call.pos, chrome, body, grab)
}

impl Call {
    pub fn at(pos: Option<Point<Pixels>>) -> Self {
        Self {
            pos,
            ..Default::default()
        }
    }
}

/// The overlay for the call in progress, if there is one.
pub fn render(
    call: &Call,
    store: &Store,
    proc_: &Processing,
    seen: &Seen,
    win: gpui::Size<Pixels>,
    room: gpui::Size<Pixels>,
    chrome: f32,
    on: &OnAct,
) -> Option<AnyElement> {
    call.id.as_ref()?;
    call.phase?;
    Some(if call.incoming() {
        gpui::deferred(ring(call, store, on))
            .with_priority(15)
            .into_any_element()
    } else if let Some(max) = crate::callpics::maximized(call, seen, room, chrome, mic_btn(call, on).into_any_element(), hangup_btn(on).into_any_element(), on).map(crate::kit::lit) {
        gpui::deferred(div().absolute().inset_0().child(max)).with_priority(7).into_any_element()
    } else {
        gpui::deferred(
            div()
                .absolute()
                .inset_0()
                .child(pill(call, store, proc_, seen, room, chrome, on)),
        )
        .with_priority(7)
        .into_any_element()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_reads_like_the_desktop() {
        assert_eq!(clock(0), "00:00");
        assert_eq!(clock(65_000), "01:05");
        assert_eq!(clock(3_725_000), "1:02:05");
    }

    #[test]
    fn lost_audio_is_concealed_over_received() {
        let mut call = Call::default();
        call.apply_state(&serde_json::json!({ "id": "a", "peer": "p", "phase": "active" }));
        call.apply_stats(
            &serde_json::json!({ "id": "a", "rtt_ms": 40, "received": 100, "concealed": 0 }),
        );
        call.apply_stats(
            &serde_json::json!({ "id": "a", "rtt_ms": 40, "received": 150, "concealed": 5 }),
        );
        assert!((call.history.back().unwrap().lost - 10.).abs() < 1e-4);
        assert_eq!(call.quality, Some(Quality::Poor));
        assert_eq!(call.trouble().is_some(), call.live(), "a poor link is marked only during the call");
        call.apply_stats(&serde_json::json!({ "id": "other", "rtt_ms": 900 }));
        assert_eq!(call.history.len(), 2);
    }
}

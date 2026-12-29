//! Bitrate control for the encoder, fed by QUIC's own loss accounting: every
//! datagram rides in a packet the peer acknowledges, so the sender learns what
//! went missing without a report channel. A lossy link steps the ladder down at
//! once; a clean one climbs back a rung at a time.
//!
//! Loss is not the whole story. A relay carries QUIC inside TCP, where a full pipe
//! shows as delay and never as loss, so the round trip's growth over the path's
//! floor counts as trouble too.

/// Bitrates the encoder may use, in kbit/s. Opus picks the audio bandwidth to
/// match: narrowband at the bottom, fullband from the middle up.
pub const LADDER: [u32; 8] = [12, 16, 20, 24, 32, 40, 48, 64];
pub const START_KBPS: u32 = 32;
/// Loss in one second that costs a rung.
const DOWN_AT_PCT: f32 = 4.0;
/// Loss a second must stay under to count towards climbing.
const CLEAN_PCT: f32 = 1.0;
/// Clean seconds in a row before the next rung up.
const CLIMB_AFTER_SECS: u32 = 8;
/// Seconds a rung down is held before loss may take another. Loss is reported
/// about a round trip late, so a step needs time to show in the numbers.
const HOLD_SECS: u32 = 3;
/// The FEC budget follows the loss actually seen, within these bounds.
const FEC_MIN_PCT: u32 = 5;
const FEC_MAX_PCT: u32 = 30;
/// Round trip over the path's floor that reads as a standing queue: at least this
/// much and at least the floor again, so an intercontinental path's ordinary swing
/// is not mistaken for one.
const QUEUE_MIN_MS: u32 = 300;
/// A queue this deep, or this much loss in a second, is past a rung at a time.
const SEVERE_QUEUE_MS: u32 = 1500;
const SEVERE_LOSS_PCT: f32 = 15.0;
/// Where a severe second puts the voice at once: still wideband.
const SEVERE_KBPS: u32 = 32;

/// Round trip over its floor at which a link is building a backlog: it stops being fed audio
/// until it falls back under the lower mark, so the queue drains instead of growing.
const HOLD_ABOVE_MS: u32 = 1_000;
const RESUME_ABOVE_MS: u32 = 400;
/// A held link still gets one muted frame in this many, so its round trip keeps being measured.
pub const HOLD_PROBE_EVERY: u16 = 10;
/// Held this long without draining: the path is slower now, not backed up. Let go and relearn its floor.
const HOLD_MAX_SECS: u32 = 15;

/// Whether a link is held, with hysteresis.
#[derive(Default)]
struct Backlog {
    held: bool,
    secs: u32,
}

impl Backlog {
    /// Once a second, with the round trip (0 when unknown) and the path's floor. True when the
    /// floor is stale and should be learned again.
    fn update(&mut self, rtt_ms: u32, floor: Option<u32>) -> bool {
        match floor {
            None => self.held = false,
            Some(_) if rtt_ms == 0 => {}
            Some(f) => self.held = rtt_ms > f.saturating_add(if self.held { RESUME_ABOVE_MS } else { HOLD_ABOVE_MS }),
        }
        self.secs = if self.held { self.secs + 1 } else { 0 };
        if self.secs > HOLD_MAX_SECS {
            *self = Self::default();
            return true;
        }
        false
    }
}

/// Seconds per bucket of a round-trip floor, and how many buckets it keeps.
const FLOOR_BUCKET_SECS: u32 = 10;
const FLOOR_BUCKETS: usize = 30;

/// The lowest round trip a path has shown over the last few minutes: what it costs
/// with no queue of ours in it. Kept per path kind, so falling back to a relay
/// neither borrows the direct path's floor nor relearns its own from a queue we filled.
#[derive(Default)]
pub struct RttFloor {
    paths: [FloorWindow; 2],
}

#[derive(Clone, Copy)]
struct FloorWindow {
    buckets: [u32; FLOOR_BUCKETS],
    at: usize,
    secs: u32,
}

impl Default for FloorWindow {
    fn default() -> Self {
        Self { buckets: [u32::MAX; FLOOR_BUCKETS], at: 0, secs: 0 }
    }
}

impl RttFloor {
    /// Starts this path kind's floor over.
    fn forget(&mut self, relay: bool) {
        self.paths[relay as usize] = FloorWindow::default();
    }

    /// Once a second, with the selected path's round trip (0 when unknown). Returns
    /// that path's floor once it has one.
    pub fn observe(&mut self, rtt_ms: u32, relay: bool) -> Option<u32> {
        let w = &mut self.paths[relay as usize];
        if rtt_ms > 0 {
            if w.secs == FLOOR_BUCKET_SECS {
                w.at = (w.at + 1) % FLOOR_BUCKETS;
                w.buckets[w.at] = u32::MAX;
                w.secs = 0;
            }
            w.buckets[w.at] = w.buckets[w.at].min(rtt_ms);
            w.secs += 1;
        }
        let floor = w.buckets.iter().copied().min().unwrap_or(u32::MAX);
        (floor != u32::MAX).then_some(floor)
    }
}

/// A round trip that has grown past what the path's ordinary swing explains.
pub fn queued(rtt_ms: u32, floor: Option<u32>) -> bool {
    floor.is_some_and(|f| rtt_ms > f.saturating_add(QUEUE_MIN_MS.max(f)))
}

fn severe(rtt_ms: u32, floor: Option<u32>, loss_pct: f32) -> bool {
    loss_pct >= SEVERE_LOSS_PCT || floor.is_some_and(|f| rtt_ms > f.saturating_add(SEVERE_QUEUE_MS))
}

/// A link's loss from QUIC's cumulative counts, a sample at a time, smoothed over a few.
#[derive(Default)]
pub struct LossMeter {
    last_sent: u64,
    last_lost: u64,
    avg: f32,
}

impl LossMeter {
    /// Sets the baseline so the first sample covers only what comes after.
    pub fn prime(&mut self, sent_packets: u64, lost_packets: u64) {
        self.last_sent = sent_packets;
        self.last_lost = lost_packets;
    }

    /// The loss since the last sample, in percent, once enough went out to judge it.
    pub fn sample(&mut self, sent_packets: u64, lost_packets: u64) -> Option<f32> {
        let sent = sent_packets.saturating_sub(self.last_sent);
        let lost = lost_packets.saturating_sub(self.last_lost);
        self.last_sent = sent_packets;
        self.last_lost = lost_packets;
        // Too few packets to judge: a call sends fifty a second.
        if sent < 10 {
            return None;
        }
        let loss = 100.0 * lost as f32 / sent as f32;
        self.avg += (loss - self.avg) * 0.3;
        Some(loss)
    }

    /// Recent loss, smoothed, in percent.
    pub fn pct(&self) -> f32 {
        self.avg
    }
}

pub struct RateControl {
    rung: usize,
    /// The highest rung this ladder may climb to.
    top: usize,
    clean_secs: u32,
    hold: u32,
    /// Smoothed over a few seconds, for the FEC budget.
    loss: LossMeter,
    floor: RttFloor,
    backlog: Backlog,
}

/// What the encoder should be set to after an observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setting {
    pub kbps: u32,
    pub fec_pct: u32,
}

impl RateControl {
    pub fn new() -> Self {
        Self::with_ceiling(LADDER[LADDER.len() - 1])
    }

    /// A ladder that never climbs past `kbps`, so loss takes it down from there at once.
    pub fn with_ceiling(kbps: u32) -> Self {
        let top = LADDER.iter().rposition(|&k| k <= kbps).unwrap_or(0);
        let rung = LADDER.iter().position(|&k| k == START_KBPS).unwrap_or(0).min(top);
        Self { rung, top, clean_secs: 0, hold: 0, loss: LossMeter::default(), floor: RttFloor::default(), backlog: Backlog::default() }
    }

    /// Sets the baseline so the first observation covers only the next second.
    pub fn prime(&mut self, sent_packets: u64, lost_packets: u64) {
        self.loss.prime(sent_packets, lost_packets);
    }

    pub fn kbps(&self) -> u32 {
        LADDER[self.rung]
    }

    /// Loss seen in the last observed second, in percent.
    pub fn loss_pct(&self) -> f32 {
        self.loss.pct()
    }

    /// Once a second, with the path's cumulative packet counts and the selected
    /// path's round trip (0 when unknown). Returns a new setting when the encoder
    /// should change.
    pub fn observe(&mut self, sent_packets: u64, lost_packets: u64, rtt_ms: u32, relay: bool) -> Option<Setting> {
        let loss = self.loss.sample(sent_packets, lost_packets);
        let floor = self.floor.observe(rtt_ms, relay);
        // Before the packet count is judged: a held link sends next to nothing.
        if self.backlog.update(rtt_ms, floor) {
            self.floor.forget(relay);
        }
        let loss = loss?;
        let before = self.setting();
        if self.hold > 0 {
            self.hold -= 1;
        }
        let severe = severe(rtt_ms, floor, loss);
        if severe && self.kbps() > SEVERE_KBPS {
            self.rung = LADDER.iter().position(|&k| k == SEVERE_KBPS).unwrap_or(0);
            self.clean_secs = 0;
            self.hold = HOLD_SECS;
        } else if severe || loss >= DOWN_AT_PCT || queued(rtt_ms, floor) {
            self.clean_secs = 0;
            if self.hold == 0 && self.rung > 0 {
                self.rung -= 1;
                self.hold = HOLD_SECS;
            }
        } else if loss < CLEAN_PCT {
            self.clean_secs += 1;
            if self.clean_secs >= CLIMB_AFTER_SECS && self.rung < self.top {
                self.rung += 1;
                self.clean_secs = 0;
            }
        } else {
            self.clean_secs = 0;
        }
        let after = self.setting();
        (after != before).then_some(after)
    }

    /// The link's round trip shows a backlog: hold audio back until it drains.
    pub fn held(&self) -> bool {
        self.backlog.held
    }

    /// The encoder setting this ladder stands at now.
    pub fn setting(&self) -> Setting {
        let fec = (self.loss.pct().round() as u32).clamp(FEC_MIN_PCT, FEC_MAX_PCT);
        Setting { kbps: self.kbps(), fec_pct: fec }
    }
}

/// One link's cumulative counts and path, once a second.
#[derive(Debug, Clone, Copy)]
pub struct LinkSample {
    pub id: u64,
    pub sent_packets: u64,
    pub lost_packets: u64,
    pub rtt_ms: u32,
    pub relay: bool,
}

/// What a voice Channel encodes: `main` for every link that carries it, and `lean` for
/// the links that can't. Each peer receives one of them, never both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tiers {
    pub main: Setting,
    pub lean: Option<Lean>,
    /// Links fed nothing but a probe now, by [`LinkSample::id`], sorted.
    pub held: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lean {
    pub setting: Setting,
    /// The links it goes to, by [`LinkSample::id`], sorted.
    pub links: Vec<u64>,
}

/// A voice Channel's encoder settings across its links. Each link keeps its own ladder under
/// a ceiling a mesh's upload can afford. The links at the highest rung share the main
/// encoder; any below it share a second, lean one at the lowest of their rungs, so one
/// weak link costs the rest nothing.
pub struct MeshRate {
    links: Vec<(u64, RateControl)>,
    ceiling_kbps: u32,
    current: Option<Tiers>,
}

impl MeshRate {
    pub fn new(ceiling_kbps: u32) -> Self {
        Self { links: Vec::new(), ceiling_kbps, current: None }
    }

    /// Once a second, with every live link. Returns the tiers when either encoder should
    /// change; a link seen for the first time only sets its baseline.
    pub fn observe(&mut self, samples: &[LinkSample]) -> Option<Tiers> {
        self.links.retain(|(id, _)| samples.iter().any(|s| s.id == *id));
        for s in samples {
            match self.links.iter_mut().find(|(id, _)| *id == s.id) {
                Some((_, rc)) => {
                    rc.observe(s.sent_packets, s.lost_packets, s.rtt_ms, s.relay);
                }
                None => {
                    let mut rc = RateControl::with_ceiling(self.ceiling_kbps);
                    rc.prime(s.sent_packets, s.lost_packets);
                    self.links.push((s.id, rc));
                }
            }
        }
        let settings: Vec<(u64, Setting)> = self.links.iter().map(|(id, rc)| (*id, rc.setting())).collect();
        let top = settings.iter().map(|(_, s)| s.kbps).max()?;
        let fold = |a: Setting, b: Setting| Setting { kbps: a.kbps.min(b.kbps), fec_pct: a.fec_pct.max(b.fec_pct) };
        let main = settings.iter().filter(|(_, s)| s.kbps == top).map(|(_, s)| *s).reduce(fold)?;
        let weak: Vec<&(u64, Setting)> = settings.iter().filter(|(_, s)| s.kbps < top).collect();
        let lean = weak.iter().map(|(_, s)| *s).reduce(fold).map(|setting| {
            let mut links: Vec<u64> = weak.iter().map(|(id, _)| *id).collect();
            links.sort_unstable();
            Lean { setting, links }
        });
        let mut held: Vec<u64> = self.links.iter().filter(|(_, rc)| rc.held()).map(|(id, _)| *id).collect();
        held.sort_unstable();
        let next = Tiers { main, lean, held };
        (self.current.as_ref() != Some(&next)).then(|| {
            self.current = Some(next.clone());
            next
        })
    }

    /// The worst link's recent loss, in percent.
    pub fn loss_pct(&self) -> f32 {
        self.links.iter().map(|(_, rc)| rc.loss_pct()).fold(0.0, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loss_steps_down_at_once_and_a_clean_link_climbs_slowly() {
        let mut rc = RateControl::new();
        assert_eq!(rc.kbps(), 32);
        // 10% loss for one second: one rung, then held.
        assert_eq!(rc.observe(50, 5, 0, false).map(|s| s.kbps), Some(24));
        assert_eq!(rc.observe(100, 10, 0, false), None);
        assert_eq!(rc.observe(150, 15, 0, false), None);
        assert_eq!(rc.observe(200, 20, 0, false).map(|s| s.kbps), Some(20));
        // Clean seconds climb one rung every CLIMB_AFTER_SECS.
        let mut sent = 200;
        let mut changes = vec![];
        for _ in 0..(CLIMB_AFTER_SECS * 4) {
            sent += 50;
            if let Some(s) = rc.observe(sent, 20, 0, false) {
                changes.push(s.kbps);
            }
        }
        assert_eq!(changes, vec![24, 32, 40, 48]);
    }

    #[test]
    fn the_fec_budget_follows_the_loss_and_a_quiet_second_is_ignored() {
        let mut rc = RateControl::new();
        assert_eq!(rc.observe(5, 0, 0, false), None);
        assert_eq!(rc.observe(55, 10, 0, false).map(|s| s.fec_pct), Some(6));
        let mut sent = 55;
        let mut last = None;
        for _ in 0..6 {
            sent += 50;
            if let Some(s) = rc.observe(sent, 10 + (sent - 55) / 5, 0, false) {
                last = Some(s);
            }
        }
        assert_eq!(last.map(|s| s.fec_pct), Some(18));
    }

    /// Seconds of a clean call at `rtt`, from `sent` packets on; returns the packet count.
    fn clean_secs(rc: &mut RateControl, mut sent: u64, secs: u32, rtt: u32, relay: bool) -> u64 {
        for _ in 0..secs {
            sent += 50;
            rc.observe(sent, 0, rtt, relay);
        }
        sent
    }

    #[test]
    fn a_queue_on_a_relay_steps_the_voice_down_without_any_loss() {
        let mut rc = RateControl::new();
        let sent = clean_secs(&mut rc, 0, 3, 400, true);
        // TCP under the relay turns a full pipe into delay: no packet is ever lost.
        assert_eq!(rc.observe(sent + 50, 0, 900, true).map(|s| s.kbps), Some(24));
    }

    #[test]
    fn an_intercontinental_swing_is_not_a_queue() {
        let mut rc = RateControl::new();
        let mut sent = 0;
        let mut kbps = vec![];
        for i in 0..(CLIMB_AFTER_SECS * 3) {
            sent += 50;
            let rtt = if i % 2 == 0 { 300 } else { 550 };
            if let Some(s) = rc.observe(sent, 0, rtt, true) {
                kbps.push(s.kbps);
            }
        }
        assert_eq!(kbps, vec![40, 48, 64], "300 to 550 ms with no loss is a clean call");
        // A slow path's floor widens its own tolerance: double the floor before it's a queue.
        assert!(!queued(1400, Some(800)));
        assert!(queued(1700, Some(800)));
    }

    #[test]
    fn a_severe_queue_drops_the_voice_to_wideband_at_once_and_keeps_stepping() {
        let mut rc = RateControl::new();
        let sent = clean_secs(&mut rc, 0, CLIMB_AFTER_SECS * 3, 400, true);
        assert_eq!(rc.kbps(), 64);
        assert_eq!(rc.observe(sent + 50, 0, 6000, true).map(|s| s.kbps), Some(SEVERE_KBPS));
        let mut sent = sent + 50;
        for _ in 0..HOLD_SECS {
            sent += 50;
            rc.observe(sent, 0, 6000, true);
        }
        assert_eq!(rc.kbps(), 24, "a queue that stays keeps costing rungs");
        // Severe loss is the same emergency without the delay.
        let mut lossy = RateControl::new();
        let sent = clean_secs(&mut lossy, 0, CLIMB_AFTER_SECS * 3, 0, false);
        assert_eq!(lossy.observe(sent + 50, 10, 0, false).map(|s| s.kbps), Some(SEVERE_KBPS));
    }

    #[test]
    fn the_floor_is_kept_per_path_and_forgets_after_its_window() {
        let mut f = RttFloor::default();
        assert_eq!(f.observe(0, false), None, "an unknown round trip teaches nothing");
        assert_eq!(f.observe(50, false), Some(50));
        assert_eq!(f.observe(400, true), Some(400), "a relay never borrows the direct path's floor");
        assert_eq!(f.observe(6000, true), Some(400), "nor relearns its own from a queue");
        assert_eq!(f.observe(80, false), Some(50));
        for _ in 0..(FLOOR_BUCKET_SECS * FLOOR_BUCKETS as u32) {
            f.observe(700, true);
        }
        assert_eq!(f.observe(700, true), Some(700), "a path that really got slower is relearned");
    }
}

/// One step of a video ladder. `height` caps the picture: a camera is asked for
/// `width` by `height`, a screen is scaled to at most `height` tall (0 keeps it native).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rung {
    pub kbps: u32,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
}

pub static CAMERA_LADDER: [Rung; 7] = [
    Rung { kbps: 150, width: 320, height: 180, fps: 15 },
    Rung { kbps: 300, width: 480, height: 270, fps: 15 },
    Rung { kbps: 500, width: 640, height: 360, fps: 24 },
    Rung { kbps: 800, width: 640, height: 360, fps: 30 },
    Rung { kbps: 1200, width: 960, height: 540, fps: 30 },
    Rung { kbps: 1800, width: 1280, height: 720, fps: 30 },
    Rung { kbps: 2500, width: 1280, height: 720, fps: 30 },
];
/// The top three are for games: 60 frames a second, and enough bits to keep them crisp.
pub static SCREEN_LADDER: [Rung; 9] = [
    Rung { kbps: 300, width: 0, height: 720, fps: 5 },
    Rung { kbps: 600, width: 0, height: 1080, fps: 8 },
    Rung { kbps: 1000, width: 0, height: 1080, fps: 10 },
    Rung { kbps: 1500, width: 0, height: 1440, fps: 15 },
    Rung { kbps: 2500, width: 0, height: 0, fps: 30 },
    Rung { kbps: 4000, width: 0, height: 0, fps: 30 },
    Rung { kbps: 6000, width: 0, height: 1080, fps: 60 },
    Rung { kbps: 10000, width: 0, height: 0, fps: 60 },
    Rung { kbps: 16000, width: 0, height: 0, fps: 60 },
];
/// The screen ladder for moving pictures: the same bitrate at every step, spent on frames.
pub static SCREEN_MOTION_LADDER: [Rung; 9] = [
    Rung { kbps: 300, width: 0, height: 480, fps: 15 },
    Rung { kbps: 600, width: 0, height: 540, fps: 30 },
    Rung { kbps: 1000, width: 0, height: 720, fps: 30 },
    Rung { kbps: 1500, width: 0, height: 720, fps: 30 },
    Rung { kbps: 2500, width: 0, height: 1080, fps: 30 },
    Rung { kbps: 4000, width: 0, height: 1080, fps: 60 },
    Rung { kbps: 6000, width: 0, height: 1080, fps: 60 },
    Rung { kbps: 10000, width: 0, height: 1440, fps: 60 },
    Rung { kbps: 16000, width: 0, height: 0, fps: 60 },
];

pub fn screen_ladder(motion: bool) -> &'static [Rung; 9] {
    if motion { &SCREEN_MOTION_LADDER } else { &SCREEN_LADDER }
}

/// The rungs a person may choose as the most to send: low, medium, high, best (and ultra).
pub const CAMERA_CHOICES: [usize; 4] = [1, 3, 5, 6];
pub const SCREEN_CHOICES: [usize; 5] = [1, 3, 5, 7, 8];

/// Where a fresh camera or screen starts, and the most a relayed path may carry:
/// the relays are not ours yet, and a video call must not be what fills them.
pub const CAMERA_START: usize = 4;
pub const CAMERA_RELAY_CAP: usize = 4;
pub const SCREEN_START: usize = 3;
pub const SCREEN_RELAY_CAP: usize = 3;

/// Video steps down sooner than audio, since both share one congestion window and
/// the voice must never be what gives.
const VIDEO_DOWN_AT_PCT: f32 = 2.0;
/// Round-trip growth over the call's floor that reads as a filling buffer.
const VIDEO_RTT_BLOAT_MS: u32 = 50;
/// Clean seconds before video takes the next rung: sooner than the voice, since a
/// rung of video is worth more and costs less to give back.
const VIDEO_CLIMB_AFTER_SECS: u32 = 5;

/// The round trip the video's in-flight budget is sized to: the path's, but never
/// past twice its floor. Beyond that the round trip is our own queue, and a budget
/// that grew with it would keep it full.
pub fn budget_rtt(rtt_ms: u32, floor: Option<u32>) -> u32 {
    floor.map_or(rtt_ms, |f| rtt_ms.min(f.saturating_mul(2)))
}

/// What the video controller sees once a second.
#[derive(Debug, Clone, Copy, Default)]
pub struct VideoObservation {
    pub sent_packets: u64,
    pub lost_packets: u64,
    pub rtt_ms: u32,
    /// The selected path's [`RttFloor`], once it has one.
    pub floor_ms: Option<u32>,
    /// Audio datagrams the connection refused, cumulative: any growth is a step down.
    pub audio_send_dropped: u64,
    /// Frames still on the wire at the cap, or a frame reset, in the last second.
    pub backlog: bool,
}

pub struct VideoRate {
    ladder: &'static [Rung],
    camera: bool,
    rung: usize,
    cap: usize,
    clean_secs: u32,
    hold: u32,
    last_sent: u64,
    last_lost: u64,
    last_audio_dropped: u64,
    primed: bool,
    /// The most the user wants sent. It never outranks the path's cap or the voice.
    pin: Option<usize>,
}

impl VideoRate {
    pub fn camera(cap: usize) -> Self {
        Self::new(&CAMERA_LADDER, true, CAMERA_START, cap)
    }

    pub fn screen(cap: usize, motion: bool) -> Self {
        Self::new(screen_ladder(motion), false, SCREEN_START, cap)
    }

    pub fn new(ladder: &'static [Rung], camera: bool, start: usize, cap: usize) -> Self {
        let cap = cap.min(ladder.len() - 1);
        Self {
            ladder,
            camera,
            rung: start.min(cap),
            cap,
            clean_secs: 0,
            hold: 0,
            last_sent: 0,
            last_lost: 0,
            last_audio_dropped: 0,
            primed: false,
            pin: None,
        }
    }

    pub fn rung(&self) -> Rung {
        self.ladder[self.rung]
    }

    pub fn index(&self) -> usize {
        self.rung
    }

    pub fn rungs(&self) -> usize {
        self.ladder.len()
    }

    /// The highest rung the ladder may stand on now.
    fn ceiling(&self) -> usize {
        self.pin.map_or(self.cap, |p| p.min(self.cap))
    }

    /// Whether the path holds the user's choice back.
    pub fn limited(&self) -> bool {
        self.pin.is_some_and(|p| p > self.cap)
    }

    /// Take the user's choice and go straight to it, or let the ladder run again. Returns
    /// the rung when it moved.
    pub fn set_pin(&mut self, pin: Option<usize>) -> Option<Rung> {
        let before = self.rung;
        self.pin = pin.map(|p| p.min(self.ladder.len() - 1));
        self.rung = match self.pin {
            Some(_) => self.ceiling(),
            None => self.rung.min(self.cap),
        };
        self.clean_secs = 0;
        (self.rung != before).then(|| self.rung())
    }

    /// The same bitrates spent another way. Returns the rung now standing.
    pub fn set_screen_motion(&mut self, motion: bool) -> Rung {
        if !self.camera {
            self.ladder = screen_ladder(motion);
        }
        self.rung()
    }

    pub fn is_camera(&self) -> bool {
        self.camera
    }

    /// A new ceiling (the path changed, or the peer said how much it can take).
    /// Returns the rung when the ceiling pushed it down.
    pub fn set_cap(&mut self, cap: usize) -> Option<Rung> {
        self.cap = cap.min(self.ladder.len() - 1);
        if self.rung > self.cap {
            self.rung = self.cap;
            return Some(self.rung());
        }
        None
    }

    /// Once a second. Returns the rung to switch to when it changed.
    pub fn observe(&mut self, obs: VideoObservation) -> Option<Rung> {
        let sent = obs.sent_packets.saturating_sub(self.last_sent);
        let lost = obs.lost_packets.saturating_sub(self.last_lost);
        let audio_dropped = obs.audio_send_dropped.saturating_sub(self.last_audio_dropped);
        self.last_sent = obs.sent_packets;
        self.last_lost = obs.lost_packets;
        self.last_audio_dropped = obs.audio_send_dropped;
        if !self.primed {
            // The first call sets the baselines; the history before it is not this second's.
            self.primed = true;
            return None;
        }
        let loss = if sent >= 10 { 100.0 * lost as f32 / sent as f32 } else { 0.0 };
        let bloated = obs.floor_ms.is_some_and(|f| obs.rtt_ms > f.saturating_add(VIDEO_RTT_BLOAT_MS));
        // A queue this deep is already costing the voice, which rides behind it.
        let severe = severe(obs.rtt_ms, obs.floor_ms, loss);
        // A chosen rung shrugs off video's own loss, never a queue the voice stands in.
        let trouble = if self.pin.is_some() {
            audio_dropped > 0 || severe || queued(obs.rtt_ms, obs.floor_ms)
        } else {
            loss >= VIDEO_DOWN_AT_PCT || audio_dropped > 0 || bloated || obs.backlog || severe
        };
        let ceiling = self.ceiling();
        let before = self.rung;
        if self.hold > 0 {
            self.hold -= 1;
        }
        if severe && self.rung > 0 {
            // Past what a rung at a time can drain.
            self.rung = 0;
            self.clean_secs = 0;
            self.hold = HOLD_SECS;
        } else if trouble {
            self.clean_secs = 0;
            if self.hold == 0 && self.rung > 0 {
                self.rung -= 1;
                self.hold = HOLD_SECS;
            }
        } else if loss < CLEAN_PCT {
            self.clean_secs += 1;
            if self.clean_secs >= VIDEO_CLIMB_AFTER_SECS && self.rung < ceiling {
                self.rung += 1;
                self.clean_secs = 0;
            }
        } else {
            self.clean_secs = 0;
        }
        (self.rung != before).then(|| self.rung())
    }
}

#[cfg(test)]
mod video_tests {
    use super::*;

    fn clean(sent: u64) -> VideoObservation {
        VideoObservation { sent_packets: sent, lost_packets: 0, rtt_ms: 40, floor_ms: Some(40), audio_send_dropped: 0, backlog: false }
    }

    #[test]
    fn a_clean_link_climbs_to_the_cap_and_no_further() {
        let mut r = VideoRate::camera(CAMERA_RELAY_CAP);
        assert_eq!(r.rung(), CAMERA_LADDER[4]);
        let mut sent = 0;
        let mut changes = 0;
        for _ in 0..40 {
            sent += 100;
            if r.observe(clean(sent)).is_some() {
                changes += 1;
            }
        }
        assert_eq!(changes, 0, "a relayed camera never passes the relay cap");
        assert_eq!(r.set_cap(6), None);
        for _ in 0..VIDEO_CLIMB_AFTER_SECS {
            sent += 100;
            r.observe(clean(sent));
        }
        assert_eq!(r.rung(), CAMERA_LADDER[5]);
    }

    #[test]
    fn audio_drops_and_bufferbloat_step_down_at_once_and_a_cap_pulls_down() {
        let mut r = VideoRate::camera(6);
        r.observe(clean(100));
        r.observe(clean(200));
        let dropped = VideoObservation { sent_packets: 300, lost_packets: 0, rtt_ms: 40, floor_ms: Some(40), audio_send_dropped: 3, backlog: false };
        assert_eq!(r.observe(dropped), Some(CAMERA_LADDER[3]));
        // Held for a few seconds: one bad second costs one rung, not the ladder.
        let bloat = VideoObservation { sent_packets: 400, lost_packets: 0, rtt_ms: 140, floor_ms: Some(40), audio_send_dropped: 3, backlog: false };
        assert_eq!(r.observe(bloat), None);
        let mut sent = 400;
        for _ in 0..HOLD_SECS {
            sent += 100;
            r.observe(VideoObservation { sent_packets: sent, lost_packets: 0, rtt_ms: 140, floor_ms: Some(40), audio_send_dropped: 3, backlog: false });
        }
        assert_eq!(r.rung(), CAMERA_LADDER[2]);
        assert_eq!(r.set_cap(0), Some(CAMERA_LADDER[0]));
    }

    #[test]
    fn a_pinned_rung_ignores_loss_but_still_yields_to_the_voice() {
        let mut r = VideoRate::camera(6);
        assert_eq!(r.set_pin(Some(6)), Some(CAMERA_LADDER[6]));
        r.observe(clean(100));
        let lossy = VideoObservation { sent_packets: 200, lost_packets: 10, rtt_ms: 40, floor_ms: Some(40), audio_send_dropped: 0, backlog: true };
        assert_eq!(r.observe(lossy), None);
        let voice = VideoObservation { sent_packets: 300, lost_packets: 10, rtt_ms: 40, floor_ms: Some(40), audio_send_dropped: 1, backlog: true };
        assert_eq!(r.observe(voice), Some(CAMERA_LADDER[5]));
        let mut sent = 300;
        for _ in 0..(HOLD_SECS + VIDEO_CLIMB_AFTER_SECS) {
            sent += 100;
            r.observe(VideoObservation { sent_packets: sent, lost_packets: 10, rtt_ms: 40, floor_ms: Some(40), audio_send_dropped: 1, backlog: true });
        }
        assert_eq!(r.rung(), CAMERA_LADDER[6], "climbs back to the pin once the voice is fine");
        assert_eq!(r.set_pin(None), None, "unpinning where the ladder already stands changes nothing");
        let queue = VideoObservation { sent_packets: sent + 100, lost_packets: 10, rtt_ms: 500, floor_ms: Some(40), audio_send_dropped: 1, backlog: false };
        let mut r = VideoRate::camera(6);
        r.set_pin(Some(6));
        r.observe(clean(sent));
        assert_eq!(r.observe(queue), Some(CAMERA_LADDER[5]), "a queue the voice stands in costs a chosen rung too");
    }

    #[test]
    fn a_choice_never_passes_the_paths_cap() {
        let mut r = VideoRate::screen(SCREEN_RELAY_CAP, false);
        assert_eq!(r.set_pin(Some(8)), None, "already on the cap");
        assert_eq!(r.rung(), SCREEN_LADDER[SCREEN_RELAY_CAP]);
        assert!(r.limited());
        r.set_cap(8);
        assert!(!r.limited());
        let mut sent = 0;
        for _ in 0..(VIDEO_CLIMB_AFTER_SECS * 6 + 1) {
            sent += 100;
            r.observe(clean(sent));
        }
        assert_eq!(r.rung(), SCREEN_LADDER[8], "a direct path climbs to the choice");
        assert_eq!(r.set_cap(SCREEN_RELAY_CAP), Some(SCREEN_LADDER[SCREEN_RELAY_CAP]));
    }

    #[test]
    fn smooth_motion_spends_the_same_bits_on_frames() {
        for (sharp, smooth) in SCREEN_LADDER.iter().zip(&SCREEN_MOTION_LADDER) {
            assert_eq!(sharp.kbps, smooth.kbps);
            assert!(smooth.fps >= sharp.fps);
        }
        let mut r = VideoRate::screen(SCREEN_RELAY_CAP, false);
        assert_eq!(r.set_screen_motion(true), SCREEN_MOTION_LADDER[SCREEN_RELAY_CAP]);
        let mut camera = VideoRate::camera(6);
        assert_eq!(camera.set_screen_motion(true), CAMERA_LADDER[CAMERA_START], "a camera has one ladder");
    }

    #[test]
    fn a_severe_queue_drops_video_to_the_bottom_even_when_pinned() {
        let deep = |sent| VideoObservation { sent_packets: sent, lost_packets: 0, rtt_ms: 6000, floor_ms: Some(400), audio_send_dropped: 0, backlog: false };
        let mut r = VideoRate::screen(SCREEN_RELAY_CAP, false);
        r.observe(clean(100));
        assert_eq!(r.observe(deep(200)), Some(SCREEN_LADDER[0]));
        let mut pinned = VideoRate::screen(SCREEN_RELAY_CAP, false);
        pinned.set_pin(Some(5));
        pinned.observe(clean(100));
        assert_eq!(pinned.observe(deep(200)), Some(SCREEN_LADDER[0]), "the queue is already costing the voice");
        let mut sent = 200;
        for _ in 0..(HOLD_SECS + VIDEO_CLIMB_AFTER_SECS * 2) {
            sent += 100;
            assert_eq!(pinned.observe(deep(sent)), None, "no climbing back while the queue stands");
        }
    }

    #[test]
    fn the_in_flight_budget_stops_growing_at_twice_the_floor() {
        assert_eq!(budget_rtt(6000, Some(400)), 800);
        assert_eq!(budget_rtt(550, Some(400)), 550);
        assert_eq!(budget_rtt(550, None), 550);
    }

    #[test]
    fn two_percent_loss_is_enough_for_video() {
        let mut r = VideoRate::screen(5, false);
        r.observe(clean(100));
        let lossy = VideoObservation { sent_packets: 200, lost_packets: 3, rtt_ms: 40, floor_ms: Some(40), audio_send_dropped: 0, backlog: false };
        assert_eq!(r.observe(lossy), Some(SCREEN_LADDER[2]));
    }
}

/// Which links of a one-stream mesh are held: for a sender with no ladder per link.
#[derive(Default)]
pub struct LinkHolds {
    links: Vec<(u64, RttFloor, Backlog)>,
    held: Vec<u64>,
}

impl LinkHolds {
    /// Once a second, with every live link's `(id, round trip in ms or 0, relayed)`.
    pub fn observe(&mut self, samples: &[(u64, u32, bool)]) {
        self.links.retain(|(id, _, _)| samples.iter().any(|s| s.0 == *id));
        for &(id, rtt, relay) in samples {
            if !self.links.iter().any(|l| l.0 == id) {
                self.links.push((id, RttFloor::default(), Backlog::default()));
            }
            let link = self.links.iter_mut().find(|l| l.0 == id).expect("just added");
            let floor = link.1.observe(rtt, relay);
            if link.2.update(rtt, floor) {
                link.1.forget(relay);
            }
        }
        self.held = self.links.iter().filter(|l| l.2.held).map(|l| l.0).collect();
        self.held.sort_unstable();
    }

    pub fn held(&self, id: u64) -> bool {
        self.held.binary_search(&id).is_ok()
    }
}

#[cfg(test)]
mod mesh_tests {
    use super::*;

    fn sample(id: u64, sent: u64, lost: u64) -> LinkSample {
        LinkSample { id, sent_packets: sent, lost_packets: lost, rtt_ms: 80, relay: true }
    }

    #[test]
    fn a_lossy_link_gets_the_lean_stream_and_the_rest_keep_theirs() {
        let mut mesh = MeshRate::new(START_KBPS);
        let start = mesh.observe(&[sample(1, 0, 0), sample(2, 0, 0), sample(3, 0, 0)]).expect("a first setting");
        assert_eq!((start.main.kbps, start.lean), (START_KBPS, None));
        // Link 3 loses a fifth of a second's fifty frames; links 1 and 2 are clean.
        let split = mesh.observe(&[sample(1, 50, 0), sample(2, 50, 0), sample(3, 50, 10)]).expect("a lossy link moves");
        assert_eq!(split.main, Setting { kbps: START_KBPS, fec_pct: FEC_MIN_PCT }, "the clean links keep their rate and FEC");
        let lean = split.lean.expect("the lossy link gets its own stream");
        assert_eq!(lean.links, vec![3]);
        assert!(lean.setting.kbps < START_KBPS, "the lean stream follows the lossy link down");
        assert!(lean.setting.fec_pct > FEC_MIN_PCT, "and spends more on FEC");
        let healed = mesh.observe(&[sample(1, 100, 0), sample(2, 100, 0)]).expect("the lossy link left");
        assert_eq!((healed.main.kbps, healed.lean), (START_KBPS, None), "the second encoder goes with it");
    }

    #[test]
    fn a_link_long_clean_still_leaves_the_main_stream_on_its_first_lossy_second() {
        let mut mesh = MeshRate::new(START_KBPS);
        for sec in 0..120u64 {
            mesh.observe(&[sample(1, sec * 50, 0), sample(2, sec * 50, 0)]);
        }
        let split = mesh.observe(&[sample(1, 120 * 50, 0), sample(2, 120 * 50, 10)]).expect("a lossy second moves it");
        assert_eq!(split.main.kbps, START_KBPS);
        assert_eq!(split.lean.map(|l| l.links), Some(vec![2]), "no headroom above the ceiling to burn first");
    }

    #[test]
    fn when_every_link_suffers_one_encoder_serves_them_all() {
        let mut mesh = MeshRate::new(START_KBPS);
        mesh.observe(&[sample(1, 0, 0), sample(2, 0, 0)]);
        let down = mesh.observe(&[sample(1, 50, 10), sample(2, 50, 10)]).expect("both links lossy");
        assert!(down.main.kbps < START_KBPS, "our own trouble lowers the one stream");
        assert_eq!(down.lean, None, "with nobody to spare, there is no second encoder");
    }

    #[test]
    fn a_backed_up_link_is_held_until_it_drains() {
        let mut holds = LinkHolds::default();
        for _ in 0..12 {
            holds.observe(&[(1, 100, true), (2, 90, true)]);
        }
        holds.observe(&[(1, 1_400, true), (2, 95, true)]);
        assert!(holds.held(1) && !holds.held(2), "only the backed-up link");
        holds.observe(&[(1, 700, true), (2, 95, true)]);
        assert!(holds.held(1), "still draining: not fed again yet");
        holds.observe(&[(1, 300, true), (2, 95, true)]);
        assert!(!holds.held(1), "drained");
    }

    #[test]
    fn a_hold_that_never_drains_lets_go_and_takes_the_new_floor() {
        let mut holds = LinkHolds::default();
        for _ in 0..12 {
            holds.observe(&[(1, 100, true)]);
        }
        let mut held_secs = 0;
        for _ in 0..40 {
            holds.observe(&[(1, 1_600, true)]);
            held_secs += holds.held(1) as u32;
        }
        assert!((14..=17).contains(&held_secs), "held about {HOLD_MAX_SECS} s, then the slower path is the path: {held_secs}");
        assert!(!holds.held(1));
    }

    #[test]
    fn a_held_link_in_a_mesh_still_updates_on_its_probes_alone() {
        let mut mesh = MeshRate::new(START_KBPS);
        let at = |sec: u64, rtt: u32, rate: u64| LinkSample { id: 1, sent_packets: sec * rate, lost_packets: 0, rtt_ms: rtt, relay: true };
        for sec in 0..12 {
            mesh.observe(&[at(sec, 100, 50)]);
        }
        let held = mesh.observe(&[at(12, 1_500, 50)]).expect("the hold changes the tiers");
        assert_eq!(held.held, vec![1]);
        // Five probes a second from here on: too few for the ladder, enough for the hold.
        let freed = (13..20).find_map(|sec| mesh.observe(&[LinkSample { sent_packets: 600 + (sec - 12) * 5, ..at(sec, 150, 0) }]));
        assert_eq!(freed.map(|t| t.held), Some(vec![]), "drained on probes alone");
    }

    #[test]
    fn a_clean_mesh_never_climbs_past_its_ceiling() {
        let mut mesh = MeshRate::new(START_KBPS);
        let mut changes = Vec::new();
        for sec in 0..120u64 {
            if let Some(t) = mesh.observe(&[sample(7, sec * 50, 0)]) {
                changes.push(t.main.kbps);
            }
        }
        assert!(changes.iter().all(|k| *k <= START_KBPS), "climbing stops at the ceiling: {changes:?}");
    }

    #[test]
    fn a_new_link_counts_from_when_it_joined() {
        let mut mesh = MeshRate::new(START_KBPS);
        mesh.observe(&[sample(1, 0, 0)]);
        // A link whose connection already lost packets before the call saw it.
        assert_eq!(mesh.observe(&[sample(1, 50, 0), sample(3, 9_000, 900)]), None, "its history is not this second's loss");
    }
}

#[cfg(test)]
mod extreme_tests {
    use super::*;

    #[test]
    fn an_absurd_round_trip_is_no_overflow() {
        let mut call = RateControl::new();
        for sent in 1..40 {
            call.observe(sent * 50, 0, u32::MAX - 2, false);
        }
    }
}

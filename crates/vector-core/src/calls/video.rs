//! The video of a call: frames from the link go out one QUIC stream each, frames
//! from the peer's streams go back to the webview, and per-track latches keep a lost
//! or reset frame from ever painting a corrupt picture. A side may send its camera
//! and its screen at once; every frame's flags say which one it belongs to.

use super::link::{control, parse, FromLink, LinkMsg, ToLink, KIND_FRAME};
use super::platform::{CallPlatform, LinkConn};
use super::rate::{budget_rtt, RttFloor, Rung, VideoObservation, VideoRate, CAMERA_LADDER, CAMERA_RELAY_CAP, SCREEN_LADDER, SCREEN_RELAY_CAP};
use super::settings::VideoChoice;
use super::share::ShareInput;
use super::stats::MediaStats;
use super::wire::{write_control, Control, Tracks, VideoCodec, VideoHeader, VideoKind, MAX_VIDEO_FRAME, VIDEO_HEADER_LEN};
use bytes::{Bytes, BytesMut};
use iroh::endpoint::{Connection, SendStream, VarInt};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use web_time::Instant;

use crate::rt::time::timeout;
use crate::rt::JoinHandle;

/// Frames on the wire at once before captures are skipped, at a zero round trip. A
/// frame counts as on the wire until the peer has acknowledged all of it, so the
/// cap grows with the round trip: what a path holds in one RTT, and a little over.
const IN_FLIGHT_MIN: usize = 4;
/// Time past the round trip before a frame's stream is acknowledged: the peer's ACK
/// delay and the read on its side.
const ACK_SLACK_MS: usize = 60;
/// Captures skipped in a second, as a share of the rung's rate, that read as a wire
/// too full for the rung. A skip now and then is the cap doing its job.
const BACKLOG_SKIP_SHARE: u64 = 4;
/// Video bytes unacknowledged before captures are held: what the sending rate puts out over
/// a round trip and this much more. A relay queues instead of dropping, and whatever queues
/// there delays the voice behind it.
const QUEUE_SLACK_MS: usize = 300;
const QUEUE_MIN_BYTES: usize = 32 * 1024;
/// Over a relay a frame is fed to the stream at this multiple of the sending rate, past a first
/// burst, and never over longer than the maximum (older receivers give a frame two seconds).
/// Handed over at once, a large one stands in the relay's queue with the voice behind it.
const PACE_RATE: usize = 2;
const PACE_BURST: usize = 16 * 1024;
const PACE_CHUNK: usize = 8 * 1024;
const PACE_MAX_MS: usize = 1000;
/// Held this long within a second reads as a wire too full for the rung.
const BACKLOG_HELD: Duration = Duration::from_millis(400);
/// A delta the peer has not acknowledged by then is reset: it is a picture of the
/// past. Also scaled by the round trip, and a keyframe gets longer. A reset costs a
/// keyframe, which on a slow path costs more than waiting did.
const STALE_MIN: Duration = Duration::from_secs(2);
const STALE_KEY_MIN: Duration = Duration::from_secs(4);
/// Keyframes cost tens of kilobytes; requests coalesce to this many, in both directions.
const KEYFRAME_MIN_GAP: Duration = Duration::from_secs(1);
/// An incoming frame is abandoned when nothing of it arrives for this long, or it is still
/// unfinished after the longer one; the next keyframe restarts.
const INBOUND_STALL: Duration = Duration::from_secs(2);
const INBOUND_FRAME_TIMEOUT: Duration = Duration::from_secs(8);
/// How long a received frame waits for the webview before it is dropped.
const TO_WEB_WAIT: Duration = Duration::from_millis(250);
/// With the screen on as well, the camera is a thumbnail: it gets this rung at most.
const CAMERA_BESIDE_SCREEN_CAP: usize = 2;

const KINDS: [VideoKind; 2] = [VideoKind::Camera, VideoKind::Screen];

/// One encoder's own numbers, as the webview reports them.
#[derive(Default)]
pub struct TrackStats {
    pub fps: AtomicU32,
    pub kbps: AtomicU32,
    pub width: AtomicU32,
    pub height: AtomicU32,
}

#[derive(Default)]
pub struct VideoStats {
    pub sent: AtomicU64,
    pub bytes_out: AtomicU64,
    pub skipped: AtomicU64,
    pub stale: AtomicU64,
    pub received: AtomicU64,
    pub bytes_in: AtomicU64,
    pub dropped: AtomicU64,
    pub key_requests: AtomicU64,
    pub camera: TrackStats,
    pub screen: TrackStats,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct TrackSnapshot {
    pub fps: u32,
    pub kbps: u32,
    pub width: u32,
    pub height: u32,
    /// The rung the ladder is on, and how many it has; the panel's quality control.
    pub rung: u32,
    pub rungs: u32,
    /// The path holds the user's choice back.
    pub limited: bool,
    /// What the rung asks of the encoder.
    pub target_height: u32,
    pub target_fps: u32,
    pub target_kbps: u32,
}

/// The stats line's view of the video.
#[derive(Serialize, Clone, Debug, Default)]
pub struct VideoSnapshot {
    pub sent: u64,
    pub bytes_out: u64,
    pub skipped: u64,
    pub stale: u64,
    pub received: u64,
    pub bytes_in: u64,
    pub dropped: u64,
    pub key_requests: u64,
    /// The path's round trip at rest, and how long the last second's captures were held back:
    /// with the call's own round trip and loss, why the ladder stands where it does.
    pub floor_ms: u32,
    pub held_ms: u32,
    pub camera: TrackSnapshot,
    pub screen: TrackSnapshot,
}

impl VideoStats {
    fn track(&self, kind: VideoKind) -> &TrackStats {
        match kind {
            VideoKind::Camera => &self.camera,
            VideoKind::Screen => &self.screen,
        }
    }
}

/// What the track needs from the session while it runs.
pub struct Hooks {
    pub call_id: String,
    /// The call's control stream, for keyframe requests.
    pub control: Arc<tokio::sync::Mutex<SendStream>>,
    /// The webview's socket went away: the session tells the peer our video is off.
    pub on_link_closed: Arc<dyn Fn(&str) + Send + Sync>,
    /// The webview reported what it can encode and decode.
    pub on_caps: Arc<dyn Fn(Vec<String>, Vec<String>) + Send + Sync>,
    /// The audio track's counters: its refused datagrams are video's first alarm.
    pub audio: Arc<MediaStats>,
    /// The peer declared decoders in its offer or answer. A peer that did not runs a
    /// build whose control reader stops at the first message it does not know, so
    /// it is never sent one.
    pub peer_video: bool,
    /// Where the shared screen's sound goes on its way to the engine.
    pub share: Arc<ShareInput>,
}

struct Shared {
    stats: Arc<VideoStats>,
    to_web: Mutex<Option<mpsc::Sender<Bytes>>>,
    in_flight: AtomicUsize,
    bytes_in_flight: AtomicUsize,
    /// Since when captures have been held, and the time held before that not yet counted.
    hold: Mutex<(Option<Instant>, Duration)>,
    /// That track's next outgoing frame must be a keyframe: a delta was reset.
    need_key_out: [AtomicBool; 2],
    /// Drop that track's incoming deltas until a keyframe: the chain broke, or the
    /// webview just reconnected.
    need_key_in: [AtomicBool; 2],
    last_key_request: [Mutex<Option<Instant>>; 2],
    /// The peer's keyframe requests are honoured this often at most.
    last_key_forced: [Mutex<Option<Instant>>; 2],
    codec: Mutex<Option<VideoCodec>>,
    peer: Mutex<Tracks>,
    /// The peer declared decoders, so it runs a build that knows the video messages.
    peer_video: AtomicBool,
    conn: Connection,
    /// One ladder per track we send; None while that track is off.
    rate: Mutex<[Option<VideoRate>; 2]>,
    choice: Mutex<VideoChoice>,
    /// The selected path's round-trip floor, in ms (0 until it has one).
    floor_ms: AtomicU32,
    held_ms: AtomicU32,
}

impl Shared {
    fn tell_web(&self, msg: &ToLink) {
        let tx = self.to_web.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if let Some(tx) = tx {
            let _ = tx.try_send(Bytes::from(control(msg)));
        }
    }

    /// Whether the selected path goes through a relay, and its round trip.
    fn path(&self) -> (bool, u32) {
        let paths = self.conn.paths();
        match paths.iter().find(|p| p.is_selected()).or_else(|| paths.iter().next()) {
            Some(p) => (p.is_relay(), p.rtt().as_millis() as u32),
            None => (true, 0),
        }
    }

    fn tell_rung(&self, kind: VideoKind, r: Rung) {
        self.tell_web(&ToLink::Rate { kind, kbps: r.kbps, width: r.width, height: r.height, fps: r.fps });
    }

    /// Frames per second across everything we send, for the in-flight cap.
    fn sending_fps(&self) -> usize {
        let rates = self.rate.lock().unwrap_or_else(|e| e.into_inner());
        rates.iter().flatten().map(|r| r.rung().fps as usize).sum::<usize>().max(1)
    }

    /// How many frames may be unacknowledged before captures are skipped: one
    /// acknowledgement's worth at the sending rate, plus a little, never under the
    /// floor. An acknowledgement takes the round trip plus the peer's ACK delay and
    /// its read, so a cap sized to the round trip alone sits full on a clean link.
    fn in_flight_cap(&self, rtt_ms: u32) -> usize {
        let floor = Some(self.floor_ms.load(Ordering::Relaxed)).filter(|&f| f > 0);
        let rtt = budget_rtt(rtt_ms, floor) as usize;
        ((rtt + ACK_SLACK_MS) * self.sending_fps() / 1000 + 2).max(IN_FLIGHT_MIN)
    }

    /// Bits a second across everything we send, in thousands.
    fn sending_kbps(&self) -> usize {
        let rates = self.rate.lock().unwrap_or_else(|e| e.into_inner());
        rates.iter().flatten().map(|r| r.rung().kbps as usize).sum()
    }

    fn queue_budget(&self) -> usize {
        let kbps = self.sending_kbps();
        let floor = (self.floor_ms.load(Ordering::Relaxed) as usize).min(1000);
        (kbps * (floor + QUEUE_SLACK_MS) / 8).max(QUEUE_MIN_BYTES)
    }

    /// Holds or releases captures as the bytes on the wire cross the budget.
    fn hold_if_full(&self) {
        let full = self.bytes_in_flight.load(Ordering::Relaxed) > self.queue_budget();
        let mut hold = self.hold.lock().unwrap_or_else(|e| e.into_inner());
        if hold.0.is_some() == full {
            return;
        }
        match hold.0.take() {
            Some(since) => hold.1 += since.elapsed(),
            None => hold.0 = Some(Instant::now()),
        }
        // Told under the lock, so two frames finishing at once cannot cross their answers.
        self.tell_web(&ToLink::Hold { on: full });
    }

    /// Whether captures are held now, and for how long they were since the last ask.
    fn take_held(&self) -> (bool, Duration) {
        let mut hold = self.hold.lock().unwrap_or_else(|e| e.into_inner());
        let mut held = std::mem::take(&mut hold.1);
        if let Some(since) = hold.0 {
            held += since.elapsed();
            hold.0 = Some(Instant::now());
        }
        (hold.0.is_some(), held)
    }

    /// The ceiling a track gets on this path, and beside its sibling.
    fn cap_for(&self, kind: VideoKind, relay: bool, both: bool) -> usize {
        match kind {
            VideoKind::Camera => {
                let cap = if relay { CAMERA_RELAY_CAP } else { CAMERA_LADDER.len() - 1 };
                if both { cap.min(CAMERA_BESIDE_SCREEN_CAP) } else { cap }
            }
            VideoKind::Screen => {
                if relay { SCREEN_RELAY_CAP } else { SCREEN_LADDER.len() - 1 }
            }
        }
    }
}

fn chosen(choice: VideoChoice, kind: VideoKind) -> Option<usize> {
    match kind {
        VideoKind::Camera => choice.camera,
        VideoKind::Screen => choice.screen,
    }
    .map(usize::from)
}

pub struct VideoTrack {
    shared: Arc<Shared>,
    platform: Arc<dyn CallPlatform>,
    tasks: Vec<JoinHandle<()>>,
    pub stats: Arc<VideoStats>,
}

impl VideoTrack {
    pub fn start(conn: Connection, hooks: Hooks, platform: Arc<dyn CallPlatform>) -> Self {
        let stats = Arc::new(VideoStats::default());
        let hooks = Arc::new(hooks);
        let shared = Arc::new(Shared {
            stats: Arc::clone(&stats),
            to_web: Mutex::new(None),
            in_flight: AtomicUsize::new(0),
            bytes_in_flight: AtomicUsize::new(0),
            hold: Mutex::new((None, Duration::ZERO)),
            need_key_out: [AtomicBool::new(false), AtomicBool::new(false)],
            need_key_in: [AtomicBool::new(true), AtomicBool::new(true)],
            last_key_request: [Mutex::new(None), Mutex::new(None)],
            last_key_forced: [Mutex::new(None), Mutex::new(None)],
            codec: Mutex::new(None),
            peer: Mutex::new(Tracks::default()),
            peer_video: AtomicBool::new(hooks.peer_video),
            conn: conn.clone(),
            rate: Mutex::new([None, None]),
            choice: Mutex::new(super::settings::video_choice()),
            floor_ms: AtomicU32::new(0),
            held_ms: AtomicU32::new(0),
        });
        let (taker_tx, taker_rx) = mpsc::channel::<LinkConn>(1);
        platform.set_video_taker(Some(taker_tx));

        let out = {
            let shared = Arc::clone(&shared);
            let hooks = Arc::clone(&hooks);
            let conn = conn.clone();
            crate::db::spawn_bound(async move { outbound(conn, shared, hooks, taker_rx).await })
        };
        let inn = {
            let shared = Arc::clone(&shared);
            let hooks = Arc::clone(&hooks);
            let conn = conn.clone();
            crate::db::spawn_bound(async move { inbound(conn, shared, hooks).await })
        };
        let rate = {
            let shared = Arc::clone(&shared);
            let hooks = Arc::clone(&hooks);
            crate::db::spawn_bound(async move { rate_loop(conn, shared, hooks).await })
        };
        Self { shared, platform, tasks: vec![out, inn, rate], stats }
    }

    /// What we send from now on. A track that turns on gets a fresh ladder on a rung
    /// the path allows (and the user's pin, if any), and the webview hears its size
    /// and rate before any frame; a sibling's ceiling moves when the pair changes.
    pub fn set_sending(&self, tracks: Tracks) {
        let (relay, _) = self.shared.path();
        let choice = *self.shared.choice.lock().unwrap_or_else(|e| e.into_inner());
        let mut rates = self.shared.rate.lock().unwrap_or_else(|e| e.into_inner());
        let both = tracks.camera && tracks.screen;
        for kind in KINDS {
            let i = kind.index();
            let cap = self.shared.cap_for(kind, relay, both);
            match (tracks.has(kind), rates[i].as_mut()) {
                (false, _) => rates[i] = None,
                (true, Some(rate)) => {
                    if let Some(r) = rate.set_cap(cap) {
                        self.shared.tell_rung(kind, r);
                    }
                }
                (true, None) => {
                    let mut rate = match kind {
                        VideoKind::Camera => VideoRate::camera(cap),
                        VideoKind::Screen => VideoRate::screen(cap, choice.motion),
                    };
                    rate.set_pin(chosen(choice, kind));
                    self.shared.tell_rung(kind, rate.rung());
                    self.shared.need_key_out[i].store(true, Ordering::Relaxed);
                    rates[i] = Some(rate);
                }
            }
        }
    }

    /// A new choice for what we send, applied to a track already running.
    pub fn set_choice(&self, choice: VideoChoice) {
        *self.shared.choice.lock().unwrap_or_else(|e| e.into_inner()) = choice;
        let mut rates = self.shared.rate.lock().unwrap_or_else(|e| e.into_inner());
        for kind in KINDS {
            if let Some(rate) = rates[kind.index()].as_mut() {
                let before = rate.rung();
                rate.set_screen_motion(choice.motion);
                rate.set_pin(chosen(choice, kind));
                if rate.rung() != before {
                    self.shared.tell_rung(kind, rate.rung());
                }
            }
        }
    }

    /// The codec the peer decodes; told to the webview whenever it connects.
    pub fn set_codec(&self, codec: VideoCodec) {
        *self.shared.codec.lock().unwrap_or_else(|e| e.into_inner()) = Some(codec);
        self.shared.tell_web(&ToLink::Codec { codec });
    }

    pub fn set_peer(&self, tracks: Tracks) {
        let before = std::mem::replace(&mut *self.shared.peer.lock().unwrap_or_else(|e| e.into_inner()), tracks);
        for kind in KINDS {
            // A track that went off and comes back starts a fresh chain.
            if before.has(kind) && !tracks.has(kind) {
                self.shared.need_key_in[kind.index()].store(true, Ordering::Relaxed);
            }
        }
        self.shared.tell_web(&ToLink::Peer { tracks });
    }

    /// The peer cannot see us (or can again).
    pub fn set_paused(&self, on: bool) {
        self.shared.tell_web(&ToLink::Pause { on });
    }

    /// The peer asked for a keyframe on that track. Honoured once a second: a peer
    /// asking at wire rate would otherwise turn every frame into a keyframe.
    pub fn force_keyframe(&self, kind: VideoKind) {
        let i = kind.index();
        {
            let mut last = self.shared.last_key_forced[i].lock().unwrap_or_else(|e| e.into_inner());
            if last.is_some_and(|t| t.elapsed() < KEYFRAME_MIN_GAP) {
                return;
            }
            *last = Some(Instant::now());
        }
        self.shared.need_key_out[i].store(true, Ordering::Relaxed);
        self.shared.tell_web(&ToLink::Keyframe { kind });
    }

    /// The panel's view of each track's ladder.
    pub fn snapshot(&self) -> VideoSnapshot {
        let l = |a: &AtomicU64| a.load(Ordering::Relaxed);
        let rates = self.shared.rate.lock().unwrap_or_else(|e| e.into_inner());
        let track = |kind: VideoKind| {
            let i = kind.index();
            let t = self.stats.track(kind);
            let rate = rates[i].as_ref();
            let target = rate.map(|r| r.rung());
            TrackSnapshot {
                fps: t.fps.load(Ordering::Relaxed),
                kbps: t.kbps.load(Ordering::Relaxed),
                width: t.width.load(Ordering::Relaxed),
                height: t.height.load(Ordering::Relaxed),
                rung: rate.map_or(0, |r| r.index() as u32),
                rungs: rate.map_or(0, |r| r.rungs() as u32),
                limited: rate.is_some_and(|r| r.limited()),
                target_height: target.map_or(0, |r| r.height),
                target_fps: target.map_or(0, |r| r.fps),
                target_kbps: target.map_or(0, |r| r.kbps),
            }
        };
        VideoSnapshot {
            sent: l(&self.stats.sent),
            bytes_out: l(&self.stats.bytes_out),
            skipped: l(&self.stats.skipped),
            stale: l(&self.stats.stale),
            received: l(&self.stats.received),
            bytes_in: l(&self.stats.bytes_in),
            dropped: l(&self.stats.dropped),
            key_requests: l(&self.stats.key_requests),
            floor_ms: self.shared.floor_ms.load(Ordering::Relaxed),
            held_ms: self.shared.held_ms.load(Ordering::Relaxed),
            camera: track(VideoKind::Camera),
            screen: track(VideoKind::Screen),
        }
    }
}

impl Drop for VideoTrack {
    fn drop(&mut self) {
        self.platform.set_video_taker(None);
        for t in self.tasks.drain(..) {
            t.abort();
        }
        // Dropping the sender closes the webview's socket, which stops its captures.
        self.shared.to_web.lock().unwrap_or_else(|e| e.into_inner()).take();
    }
}

/// Sockets from the webview, one at a time; each one's frames go out on the connection.
async fn outbound(conn: Connection, shared: Arc<Shared>, hooks: Arc<Hooks>, mut taker: mpsc::Receiver<LinkConn>) {
    while let Some(mut link) = taker.recv().await {
        *shared.to_web.lock().unwrap_or_else(|e| e.into_inner()) = Some(link.to_web.clone());
        // Fresh decoders on the other side of the socket need keyframes to start on.
        for kind in KINDS {
            shared.need_key_in[kind.index()].store(true, Ordering::Relaxed);
            request_keyframe(&shared, &hooks, kind).await;
        }
        let codec = *shared.codec.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(codec) = codec {
            shared.tell_web(&ToLink::Codec { codec });
        }
        let tracks = *shared.peer.lock().unwrap_or_else(|e| e.into_inner());
        shared.tell_web(&ToLink::Peer { tracks });
        let holding = shared.hold.lock().unwrap_or_else(|e| e.into_inner()).0.is_some();
        shared.tell_web(&ToLink::Hold { on: holding });
        {
            let rates = shared.rate.lock().unwrap_or_else(|e| e.into_inner());
            for kind in KINDS {
                if let Some(r) = rates[kind.index()].as_ref() {
                    shared.tell_rung(kind, r.rung());
                }
            }
        }

        while let Some(msg) = link.from_web.recv().await {
            match parse(&msg) {
                Some(LinkMsg::Frame { header, .. }) => {
                    ship(&conn, &shared, msg.slice(1..), header).await;
                }
                Some(LinkMsg::Pcm { rate, channels, samples }) => {
                    let pcm: Vec<f32> = samples.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
                    hooks.share.push(rate, channels, &pcm);
                }
                Some(LinkMsg::Control(c)) => match c {
                    FromLink::Caps { encode, decode } => (hooks.on_caps)(encode, decode),
                    FromLink::Stats { kind, fps, kbps, width, height } => {
                        let t = shared.stats.track(kind);
                        t.fps.store(fps, Ordering::Relaxed);
                        t.kbps.store(kbps, Ordering::Relaxed);
                        t.width.store(width, Ordering::Relaxed);
                        t.height.store(height, Ordering::Relaxed);
                    }
                    FromLink::Lost { kind } => {
                        shared.need_key_in[kind.index()].store(true, Ordering::Relaxed);
                        request_keyframe(&shared, &hooks, kind).await;
                    }
                    FromLink::Unsupported { codec, .. } => {
                        if shared.peer_video.load(Ordering::Relaxed) {
                            let mut send = hooks.control.lock().await;
                            let _ = timeout(Duration::from_secs(1), write_control(&mut *send, &Control::VideoUnsupported { codec })).await;
                        }
                    }
                    FromLink::LostFrom { .. } | FromLink::Unknown => {}
                },
                None => {}
            }
        }
        shared.to_web.lock().unwrap_or_else(|e| e.into_inner()).take();
        (hooks.on_link_closed)(&hooks.call_id);
    }
}

/// One frame onto one stream. The stream is opened here, in frame order, because
/// the peer reads streams in the order their ids were issued and a delta that
/// overtakes its predecessor reads as a gap; only the write and the wait for the
/// acknowledgement run on a task of their own, so a slow frame never holds the next.
async fn ship(conn: &Connection, shared: &Arc<Shared>, frame: Bytes, header: VideoHeader) {
    let kind = VideoKind::from_flags(header.flags);
    let i = kind.index();
    if shared.need_key_out[i].load(Ordering::Relaxed) {
        if header.is_key() {
            shared.need_key_out[i].store(false, Ordering::Relaxed);
        } else {
            shared.stats.skipped.fetch_add(1, Ordering::Relaxed);
            return;
        }
    }
    let (relay, rtt_ms) = shared.path();
    let cap = shared.in_flight_cap(rtt_ms);
    // An encoded frame is never dropped: a delta the peer never sees breaks the chain.
    // Instead the webview is told to skip captures while the wire is this full, so
    // what it drops was never encoded.
    if shared.in_flight.load(Ordering::Relaxed) + 1 >= cap {
        shared.stats.skipped.fetch_add(1, Ordering::Relaxed);
        shared.tell_web(&ToLink::Skip { kind });
    }
    shared.in_flight.fetch_add(1, Ordering::Relaxed);
    shared.bytes_in_flight.fetch_add(frame.len(), Ordering::Relaxed);
    shared.hold_if_full();
    let conn = conn.clone();
    let shared = Arc::clone(shared);
    let len = frame.len() as u64;
    let key = header.is_key();
    let rtt = Duration::from_millis(rtt_ms as u64);
    let stale = if key { STALE_KEY_MIN.max(rtt * 4) } else { STALE_MIN.max(rtt * 3) };
    let t0 = Instant::now();
    let opened = timeout(stale, conn.open_uni()).await;
    let mut s = match opened {
        Ok(Ok(s)) => s,
        other => {
            crate::log_info!("[VIDEO] stale: open_uni {} after {} ms, key {key}, {len} bytes", if other.is_err() { "timed out" } else { "failed" }, t0.elapsed().as_millis());
            shared.in_flight.fetch_sub(1, Ordering::Relaxed);
            shared.bytes_in_flight.fetch_sub(len as usize, Ordering::Relaxed);
            shared.hold_if_full();
            shared.stats.stale.fetch_add(1, Ordering::Relaxed);
            shared.need_key_out[i].store(true, Ordering::Relaxed);
            shared.tell_web(&ToLink::Keyframe { kind });
            return;
        }
    };
    let _ = s.set_priority(if key { 1 } else { 0 });
    let pace = relay.then(|| (shared.sending_kbps() * 125 * PACE_RATE).max(frame.len() * 1000 / PACE_MAX_MS).max(1));
    crate::db::spawn_bound(async move {
        let result = async {
            let paced = Duration::from_millis(if pace.is_some() { PACE_MAX_MS as u64 } else { 0 });
            if !matches!(timeout(stale + paced, write_paced(&mut s, frame, pace)).await, Ok(true)) {
                let _ = s.reset(VarInt::from_u32(1));
                return Err("write");
            }
            if s.finish().is_err() {
                return Err("finish");
            }
            if timeout(stale, s.stopped()).await.is_err() {
                let _ = s.reset(VarInt::from_u32(1));
                return Err("stale");
            }
            Ok(())
        }
        .await;
        shared.in_flight.fetch_sub(1, Ordering::Relaxed);
        shared.bytes_in_flight.fetch_sub(len as usize, Ordering::Relaxed);
        shared.hold_if_full();
        match result {
            Ok(()) => {
                shared.stats.sent.fetch_add(1, Ordering::Relaxed);
                shared.stats.bytes_out.fetch_add(len, Ordering::Relaxed);
            }
            Err(reason) => {
                crate::log_info!("[VIDEO] stale: {reason} after {} ms, key {key}, {len} bytes", t0.elapsed().as_millis());
                shared.stats.stale.fetch_add(1, Ordering::Relaxed);
                shared.need_key_out[i].store(true, Ordering::Relaxed);
                shared.tell_web(&ToLink::Keyframe { kind });
            }
        }
    });
}

/// The frame onto its stream, no faster than `pace` bytes a second when there is one. False
/// when the stream refused it.
async fn write_paced(s: &mut SendStream, mut frame: Bytes, pace: Option<usize>) -> bool {
    let Some(rate) = pace else { return s.write_chunk(frame).await.is_ok() };
    let started = Instant::now();
    let mut written = 0;
    while !frame.is_empty() {
        let due = Duration::from_micros((written as u64).saturating_sub(PACE_BURST as u64) * 1_000_000 / rate as u64);
        if let Some(wait) = due.checked_sub(started.elapsed()).filter(|w| !w.is_zero()) {
            crate::rt::time::sleep(wait).await;
        }
        let chunk = frame.split_to(frame.len().min(PACE_CHUNK));
        written += chunk.len();
        if s.write_chunk(chunk).await.is_err() {
            return false;
        }
    }
    true
}

/// Once a second while we send: the connection's own loss and round trip, the audio
/// track's refused datagrams and our own backlog decide each rung; the path's kind
/// decides the ceilings.
async fn rate_loop(conn: Connection, shared: Arc<Shared>, hooks: Arc<Hooks>) {
    let mut last_stale = 0u64;
    let mut last_skipped = 0u64;
    let mut last_sent = 0u64;
    let mut last_received = 0u64;
    let mut tick = 0u32;
    let mut was_relay: Option<bool> = None;
    let mut floor = RttFloor::default();
    loop {
        crate::rt::time::sleep(Duration::from_secs(1)).await;
        let (relay, rtt_ms) = shared.path();
        let floor_ms = floor.observe(rtt_ms, relay);
        shared.floor_ms.store(floor_ms.unwrap_or(0), Ordering::Relaxed);
        let stale = shared.stats.stale.load(Ordering::Relaxed);
        let skipped = shared.stats.skipped.load(Ordering::Relaxed);
        let sent = shared.stats.sent.load(Ordering::Relaxed);
        let in_flight = shared.in_flight.load(Ordering::Relaxed);
        let cap = shared.in_flight_cap(rtt_ms);
        // Backlog is a frame that timed out, or a second in which the cap turned away a
        // real share of the captures; a sample of the in-flight count is the cap working.
        let fps = shared.sending_fps() as u64;
        let (holding, held) = shared.take_held();
        shared.held_ms.store(held.as_millis() as u32, Ordering::Relaxed);
        let backlog = stale > last_stale || held > BACKLOG_HELD || (skipped - last_skipped) * BACKLOG_SKIP_SHARE > fps;
        tick += 1;
        let received = shared.stats.received.load(Ordering::Relaxed);
        if tick.is_multiple_of(2) && (sent != last_sent || received != last_received) {
            let net = conn.stats();
            let (cwnd, cong) = {
                let paths = conn.paths();
                paths
                    .iter()
                    .find(|p| p.is_selected())
                    .or_else(|| paths.iter().next())
                    .map(|p| {
                        let s = p.stats();
                        (s.cwnd, s.congestion_events)
                    })
                    .unwrap_or((0, 0))
            };
            let rung = {
                let rates = shared.rate.lock().unwrap_or_else(|e| e.into_inner());
                rates.iter().flatten().map(|r| r.rung()).map(|r| format!("{}fps/{}kbps", r.fps, r.kbps)).collect::<Vec<_>>().join("+")
            };
            crate::log_info!(
                "[VIDEO] rtt {rtt_ms} ms (floor {floor_ms:?}) {} cwnd {} lost {} cong {} | blocked: data {} stream_data {} streams_uni {} | out: sent {} skipped {} stale {} in_flight {in_flight}/{cap} rung {rung} | in: received {received} dropped {} key_req {}",
                if relay { "relay" } else { "direct" },
                cwnd,
                net.lost_packets,
                cong,
                net.frame_tx.data_blocked,
                net.frame_tx.stream_data_blocked,
                net.frame_tx.streams_blocked_uni,
                sent - last_sent,
                skipped - last_skipped,
                stale - last_stale,
                shared.stats.dropped.load(Ordering::Relaxed),
                shared.stats.key_requests.load(Ordering::Relaxed),
            );
            last_sent = sent;
            last_received = received;
        }
        last_stale = stale;
        last_skipped = skipped;
        let net = conn.stats();
        let obs = VideoObservation {
            sent_packets: net.udp_tx.datagrams,
            lost_packets: net.lost_packets,
            rtt_ms,
            floor_ms,
            audio_send_dropped: hooks.audio.send_dropped.load(Ordering::Relaxed),
            backlog,
        };
        let path_changed = was_relay != Some(relay);
        was_relay = Some(relay);
        // A latch must not wait forever on a message that was lost or never answered:
        // a track we send that still owes a keyframe is told again, and a track we
        // receive that is still waiting for one asks again.
        shared.tell_web(&ToLink::Hold { on: holding });
        let peer = *shared.peer.lock().unwrap_or_else(|e| e.into_inner());
        for kind in KINDS {
            let i = kind.index();
            if shared.need_key_out[i].load(Ordering::Relaxed) {
                shared.tell_web(&ToLink::Keyframe { kind });
            }
            if peer.has(kind) && shared.need_key_in[i].load(Ordering::Relaxed) {
                request_keyframe(&shared, &hooks, kind).await;
            }
        }
        let mut changes: Vec<(VideoKind, Rung)> = Vec::new();
        {
            let mut rates = shared.rate.lock().unwrap_or_else(|e| e.into_inner());
            let both = rates.iter().all(|r| r.is_some());
            for kind in KINDS {
                let Some(rate) = rates[kind.index()].as_mut() else { continue };
                let capped = if path_changed { rate.set_cap(shared.cap_for(kind, relay, both)) } else { None };
                if let Some(r) = rate.observe(obs).or(capped) {
                    changes.push((kind, r));
                }
            }
        }
        for (kind, r) in changes {
            shared.tell_rung(kind, r);
        }
    }
}

async fn request_keyframe(shared: &Shared, hooks: &Hooks, kind: VideoKind) {
    if !shared.peer_video.load(Ordering::Relaxed) {
        return;
    }
    {
        let mut last = shared.last_key_request[kind.index()].lock().unwrap_or_else(|e| e.into_inner());
        if last.is_some_and(|t| t.elapsed() < KEYFRAME_MIN_GAP) {
            return;
        }
        *last = Some(Instant::now());
    }
    shared.stats.key_requests.fetch_add(1, Ordering::Relaxed);
    let mut send = hooks.control.lock().await;
    let _ = timeout(Duration::from_secs(1), write_control(&mut *send, &Control::KeyframeRequest { kind })).await;
}

/// The peer's streams, in order, each one a frame for the webview.
async fn inbound(conn: Connection, shared: Arc<Shared>, hooks: Arc<Hooks>) {
    let mut next_seq: [Option<u32>; 2] = [None, None];
    loop {
        let Ok(mut stream) = conn.accept_uni().await else { break };
        let mut buf = BytesMut::with_capacity(VIDEO_HEADER_LEN + 1 + 64 * 1024);
        buf.extend_from_slice(&[KIND_FRAME]);
        let mut whole = true;
        let deadline = Instant::now() + INBOUND_FRAME_TIMEOUT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now()).min(INBOUND_STALL);
            let read = match timeout(left, stream.read_chunk(MAX_VIDEO_FRAME)).await {
                Ok(r) => r,
                Err(_) => {
                    let _ = stream.stop(VarInt::from_u32(3));
                    whole = false;
                    break;
                }
            };
            match read {
                Ok(Some(chunk)) => {
                    if buf.len() + chunk.len() > MAX_VIDEO_FRAME + 1 {
                        let _ = stream.stop(VarInt::from_u32(2));
                        whole = false;
                        break;
                    }
                    buf.extend_from_slice(&chunk);
                }
                Ok(None) => break,
                Err(_) => {
                    whole = false;
                    break;
                }
            }
        }
        // A reset or oversized frame still says which track it was if its header
        // arrived; without one, both chains restart on their next keyframe.
        let Some(header) = VideoHeader::parse(&buf[1..]) else {
            shared.stats.dropped.fetch_add(1, Ordering::Relaxed);
            for kind in KINDS {
                shared.need_key_in[kind.index()].store(true, Ordering::Relaxed);
                request_keyframe(&shared, &hooks, kind).await;
            }
            continue;
        };
        let kind = VideoKind::from_flags(header.flags);
        let i = kind.index();
        if !whole {
            shared.stats.dropped.fetch_add(1, Ordering::Relaxed);
            shared.need_key_in[i].store(true, Ordering::Relaxed);
            request_keyframe(&shared, &hooks, kind).await;
            continue;
        }
        if let Some(expected) = next_seq[i] {
            if header.seq != expected && !header.is_key() {
                shared.need_key_in[i].store(true, Ordering::Relaxed);
            }
        }
        next_seq[i] = Some(header.seq.wrapping_add(1));
        if shared.need_key_in[i].load(Ordering::Relaxed) {
            if header.is_key() {
                shared.need_key_in[i].store(false, Ordering::Relaxed);
            } else {
                shared.stats.dropped.fetch_add(1, Ordering::Relaxed);
                request_keyframe(&shared, &hooks, kind).await;
                continue;
            }
        }
        let len = buf.len() as u64;
        let tx = shared.to_web.lock().unwrap_or_else(|e| e.into_inner()).clone();
        // Wait for the webview rather than drop: a dropped delta costs a keyframe, and
        // a keyframe a second is a slideshow. Waiting holds the stream unread, which
        // holds the sender's acknowledgement, which is what makes it skip captures.
        let delivered = match tx {
            Some(tx) => timeout(TO_WEB_WAIT, tx.send(buf.freeze())).await.is_ok_and(|r| r.is_ok()),
            None => false,
        };
        if delivered {
            shared.stats.received.fetch_add(1, Ordering::Relaxed);
            shared.stats.bytes_in.fetch_add(len, Ordering::Relaxed);
        } else {
            // The webview is not keeping up (or is not there): resume on a keyframe.
            shared.stats.dropped.fetch_add(1, Ordering::Relaxed);
            shared.need_key_in[i].store(true, Ordering::Relaxed);
        }
    }
}

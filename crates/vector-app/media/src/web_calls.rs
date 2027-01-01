//! Calls in the browser. The session is core's (`vector_core::calls::session`);
//! this is the platform under it. The worker's Iroh endpoint carries the call.
//! The page captures and plays on AudioWorklets, where its browser cancels the
//! echo. Opus runs through WebCodecs in this worker's JS (`web/calls-media.js`).
//! The datagrams, the jitter buffer and the rate ladder stay here.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use iroh::endpoint::Connection;
use iroh::{Endpoint, EndpointAddr};
use serde_json::{json, Value};
use tokio::sync::{mpsc, oneshot};
use vector_core::calls::gate::{Pause, SpeechGate};
use vector_core::calls::jitter::{Jitter, Pop, MAX_PLC_RUN};
use vector_core::calls::platform::{AudioStart, CallAudio, CallPlatform, LinkConn};
use vector_core::calls::rate::{LinkHolds, RateControl, HOLD_PROBE_EVERY};
use vector_core::calls::settings;
use vector_core::calls::effects::{Reverb, Room};
use vector_core::calls::spatial::{Cue, Ear, Renderer, Scene};
use vector_core::calls::stats::MediaStats;
use vector_core::calls::voice::{Chime, VoiceMedia};
use vector_core::calls::wire::{pack_voice, unpack, FLAG_MUTED, FLAG_SHARE, FLAG_SPARSE_OK};
use vector_core::calls::FRAME_MS;
use vector_core::rt::JoinHandle;
use wasm_bindgen::prelude::*;
use web_time::Instant;

/// Time the page has to bring its microphone up once the call connects.
const AUDIO_START_TIMEOUT: Duration = Duration::from_secs(20);

pub struct WebCalls;

#[async_trait::async_trait(?Send)]
impl CallPlatform for WebCalls {
    async fn endpoint(&self) -> Result<Endpoint, String> {
        Ok(vector_core::xdc::mesh::mesh().await?.endpoint().clone())
    }

    async fn local_addr(&self) -> Result<String, String> {
        vector_core::xdc::wire::encode_node_addr(&vector_core::xdc::mesh::mesh().await?.node_addr())
    }

    fn decode_addr(&self, addr: &str) -> Option<EndpointAddr> {
        vector_core::xdc::wire::decode_node_addr(addr).ok().map(vector_core::xdc::wire::dialable)
    }

    async fn start_audio(&self, conn: Connection, start: AudioStart) -> Result<Box<dyn CallAudio>, String> {
        WebAudio::start(conn, start).await
    }

    async fn start_voice(&self) -> Result<Box<dyn VoiceMedia>, String> {
        WebVoice::start().await
    }

    fn set_video_taker(&self, taker: Option<mpsc::Sender<LinkConn>>) {
        let closing = taker.is_none();
        *TAKER.lock().unwrap_or_else(|e| e.into_inner()) = taker;
        if closing {
            LINK.lock().unwrap_or_else(|e| e.into_inner()).take();
        }
    }

    fn ended(&self) {
        tell("ended", Value::Null);
    }
}

pub fn install() {
    vector_core::calls::platform::install(Arc::new(WebCalls));
}

// --- The worker's media half ----------------------------------------------------

thread_local! {
    static SINK: RefCell<Option<js_sys::Function>> = const { RefCell::new(None) };
}

/// `web/calls-media.js` hears the engine's instructions through this.
#[wasm_bindgen]
pub fn set_call_sink(sink: js_sys::Function) {
    SINK.with(|s| *s.borrow_mut() = Some(sink));
}

pub(crate) fn tell(op: &str, payload: Value) {
    SINK.with(|s| {
        if let Some(f) = s.borrow().as_ref() {
            let _ = f.call2(&JsValue::NULL, &JsValue::from_str(op), &JsValue::from_str(&payload.to_string()));
        }
    });
}

fn tell_bytes(op: &str, payload: Value, bytes: &[u8]) {
    SINK.with(|s| {
        if let Some(f) = s.borrow().as_ref() {
            let data = js_sys::Uint8Array::from(bytes);
            let _ = f.call3(&JsValue::NULL, &JsValue::from_str(op), &JsValue::from_str(&payload.to_string()), &data);
        }
    });
}

struct Engine {
    conn: Connection,
    stats: Arc<MediaStats>,
    muted: AtomicBool,
    started: Instant,
    jitter: Mutex<Jitter>,
    plc_run: AtomicU32,
    rate: Mutex<(RateControl, Instant)>,
    pause: Mutex<Pause>,
}

/// The page keeps a speaker per line and one microphone for them all: a 1:1 call is line 0,
/// each voice call (a Channel's, a game's party) has its own.
const DM_LINE: u32 = 0;

static ENGINE: Mutex<Option<Arc<Engine>>> = Mutex::new(None);
static READY: Mutex<Vec<(u32, oneshot::Sender<Result<(), String>>)>> = Mutex::new(Vec::new());

/// Resolves once the page has `line`'s audio up.
fn awaiting(line: u32) -> oneshot::Receiver<Result<(), String>> {
    let (tx, rx) = oneshot::channel();
    let mut ready = READY.lock().unwrap_or_else(|e| e.into_inner());
    ready.retain(|(l, _)| *l != line);
    ready.push((line, tx));
    rx
}

fn engine() -> Option<Arc<Engine>> {
    ENGINE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn now_ms() -> u64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

struct WebAudio {
    engine: Arc<Engine>,
    rx: JoinHandle<()>,
}

impl WebAudio {
    async fn start(conn: Connection, start: AudioStart) -> Result<Box<dyn CallAudio>, String> {
        let stats = start.stats.unwrap_or_default();
        let mut rate = RateControl::new();
        let net = conn.stats();
        rate.prime(net.udp_tx.datagrams, net.lost_packets);
        stats.bitrate_kbps.store(rate.kbps(), Ordering::Relaxed);
        let kbps = rate.kbps();
        let engine = Arc::new(Engine {
            conn: conn.clone(),
            stats,
            muted: AtomicBool::new(false),
            started: Instant::now(),
            jitter: Mutex::new(Jitter::default()),
            plc_run: AtomicU32::new(0),
            rate: Mutex::new((rate, Instant::now())),
            pause: Mutex::default(),
        });

        let rx = awaiting(DM_LINE);
        *ENGINE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::clone(&engine));
        tell("start", json!({ "line": DM_LINE, "kbps": kbps, "fec": 10, "volume": start.volume, "settings": settings::load() }));
        let ready = vector_core::rt::time::timeout(AUDIO_START_TIMEOUT, rx).await;
        let failure = match ready {
            Ok(Ok(Ok(()))) => None,
            Ok(Ok(Err(e))) => Some(e),
            _ => Some("The microphone did not start".to_string()),
        };
        if let Some(e) = failure {
            release(&engine);
            return Err(e);
        }

        let rx_engine = Arc::clone(&engine);
        let rx = vector_core::db::spawn_bound(async move {
            while let Ok(datagram) = rx_engine.conn.read_datagram().await {
                let Some(frame) = unpack(&datagram) else { continue };
                if frame.flags & FLAG_SHARE != 0 {
                    // A screen's sound: counted, not yet played here.
                    rx_engine.stats.share_received.fetch_add(1, Ordering::Relaxed);
                    continue;
                }
                rx_engine.stats.received.fetch_add(1, Ordering::Relaxed);
                if frame.flags & FLAG_SPARSE_OK != 0 {
                    rx_engine.stats.peer_sparse.store(true, Ordering::Relaxed);
                }
                let mut j = rx_engine.jitter.lock().unwrap_or_else(|e| e.into_inner());
                j.push(frame.seq, frame.ts_ms, frame.flags & FLAG_MUTED != 0, frame.payload, now_ms(), &rx_engine.stats);
            }
        });
        Ok(Box::new(WebAudio { engine, rx }))
    }
}

/// Takes the engine down, if it is still the live one, and tells the page.
fn release(engine: &Arc<Engine>) {
    let mut slot = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
    if slot.as_ref().is_some_and(|e| Arc::ptr_eq(e, engine)) {
        *slot = None;
        drop(slot);
        tell("stop", json!({ "line": DM_LINE }));
    }
}

impl CallAudio for WebAudio {
    fn stats(&self) -> Arc<MediaStats> {
        Arc::clone(&self.engine.stats)
    }

    fn set_muted(&self, on: bool) {
        self.engine.muted.store(on, Ordering::Relaxed);
    }

    fn set_volume(&self, volume: f32) {
        tell("volume", json!({ "volume": volume }));
    }

    fn set_share_volume(&self, _volume: f32) {}
}

impl Drop for WebAudio {
    fn drop(&mut self) {
        self.rx.abort();
        release(&self.engine);
    }
}

/// The page's microphone and `line`'s speaker are up, or could not be.
#[wasm_bindgen]
pub fn call_audio_ready(line: u32, error: Option<String>) {
    let waiting = {
        let mut ready = READY.lock().unwrap_or_else(|e| e.into_inner());
        ready.iter().position(|(l, _)| *l == line).map(|i| ready.swap_remove(i))
    };
    if let Some((_, tx)) = waiting {
        let _ = tx.send(error.map_or(Ok(()), Err));
    }
}

/// One encoded 20 ms frame from the microphone. `ok` false means the encoder had
/// nothing: a muted frame keeps the peer's liveness count moving.
#[wasm_bindgen]
pub fn call_audio_frame(packet: &[u8], ok: bool) {
    // One encode for every call: each takes the frame on its own terms.
    for v in voices() {
        v.send(packet, ok);
    }
    let Some(e) = engine() else { return };
    let seq = e.stats.next_seq.load(Ordering::Relaxed) as u16;
    let ts = e.started.elapsed().as_millis() as u32;
    let quiet = !ok || e.muted.load(Ordering::Relaxed);
    let datagram = pack_voice(seq, ts, (!quiet).then_some(packet));
    let due = e.pause.lock().unwrap_or_else(|e| e.into_inner()).due(quiet) || !e.stats.peer_sparse.load(Ordering::Relaxed);
    let held = e.rate.lock().unwrap_or_else(|e| e.into_inner()).0.held();
    if if held { seq % HOLD_PROBE_EVERY == 0 } else { due } {
        let datagram = if held { pack_voice(seq, ts, None) } else { datagram };
        match e.conn.send_datagram(datagram) {
            Ok(()) => e.stats.sent.fetch_add(1, Ordering::Relaxed),
            Err(_) => e.stats.send_dropped.fetch_add(1, Ordering::Relaxed),
        };
    }
    e.stats.next_seq.store(seq.wrapping_add(1) as u32, Ordering::Relaxed);

    let mut rate = e.rate.lock().unwrap_or_else(|e| e.into_inner());
    if rate.1.elapsed() >= Duration::from_secs(1) {
        rate.1 = Instant::now();
        // Every QUIC packet goes out as one UDP datagram, so this is packets sent.
        let net = e.conn.stats();
        let rtt_ms = selected_rtt(&e.conn);
        // A browser has no UDP: every path it holds is a relay.
        if let Some(setting) = rate.0.observe(net.udp_tx.datagrams, net.lost_packets, rtt_ms, true) {
            e.stats.bitrate_kbps.store(setting.kbps, Ordering::Relaxed);
            tell("rate", json!({ "kbps": setting.kbps, "fec": setting.fec_pct }));
        }
        e.stats.net_loss.store(rate.0.loss_pct().to_bits(), Ordering::Relaxed);
    }
}

/// The speaker ran dry for `frames` frames' worth: gaps the listener heard,
/// counted with the concealed frames the call's quality readout is built on.
#[wasm_bindgen]
pub fn call_audio_starved(frames: u32) {
    if let Some(e) = engine() {
        e.stats.concealed.fetch_add(frames as u64, Ordering::Relaxed);
    }
}

/// Loudness for the meters, 0 to 1: `peer` false is the microphone.
#[wasm_bindgen]
pub fn call_audio_level(peer: bool, level: f32) {
    if !peer {
        for v in voices() {
            v.mic_level.store(level.to_bits(), Ordering::Relaxed);
        }
    }
    let Some(e) = engine() else { return };
    let slot = if peer { &e.stats.peer_level } else { &e.stats.mic_level };
    slot.store(level.to_bits(), Ordering::Relaxed);
}

/// The speaker wants its next 20 ms. `ahead_ms` is what it still holds. Returns
/// `{k}`: 0 nothing yet, 1 a packet in `d`, 2 silence, 3 a gap to conceal.
#[wasm_bindgen]
pub fn call_audio_pull(ahead_ms: u32) -> JsValue {
    let Some(e) = engine() else { return JsValue::NULL };
    let plc_run = e.plc_run.load(Ordering::Relaxed);
    let next = {
        let mut j = e.jitter.lock().unwrap_or_else(|e| e.into_inner());
        let next = j.pop(plc_run, now_ms(), &e.stats);
        e.stats.depth_ms.store(j.buffered() as u32 * FRAME_MS + ahead_ms, Ordering::Relaxed);
        next
    };
    let out = js_sys::Object::new();
    let set = |k: &str, v: &JsValue| {
        let _ = js_sys::Reflect::set(&out, &JsValue::from_str(k), v);
    };
    let kind = match next {
        Pop::Frame(p) => {
            e.plc_run.store(0, Ordering::Relaxed);
            set("d", &js_sys::Uint8Array::from(p.as_slice()).into());
            1
        }
        Pop::Muted => {
            e.plc_run.store(0, Ordering::Relaxed);
            2
        }
        // WebCodecs can neither run Opus's concealment nor decode a frame from its
        // successor's FEC, so both fade out the last frame instead.
        Pop::Fec(_) | Pop::Conceal => {
            e.plc_run.store((plc_run + 1).min(MAX_PLC_RUN), Ordering::Relaxed);
            e.stats.concealed.fetch_add(1, Ordering::Relaxed);
            set("run", &JsValue::from(plc_run + 1));
            3
        }
        Pop::Wait => 0,
    };
    set("k", &JsValue::from(kind));
    out.into()
}

// --- A voice Channel's call ----------------------------------------------------------
//
// A 1:1 call's microphone and a speaker line of its own; here each peer has its own jitter
// buffer, and the worker decodes every peer's frame and mixes them by the gains given here.

/// A priority speaker counts as talking above this level; everyone else then plays at the duck.
const PRIORITY_TALKING: f32 = 0.35;
const DUCK_GAIN: f32 = 0.3;
const DUCK_ATTACK: f32 = 0.5;
const DUCK_RELEASE: f32 = 0.1;
const DUCK_HOLD: Duration = Duration::from_millis(300);
/// What a voice call's microphone sends, as desktop's.
const VOICE_KBPS: u32 = 32;

struct VoicePeer {
    slot: u32,
    endpoint: [u8; 32],
    ear: Mutex<Ear>,
    /// Their filter and delay line, once the call has placed them.
    placed: Mutex<Option<Box<Renderer>>>,
    /// Their echoes still sound, so their pauses are fed silence.
    ringing: AtomicBool,
    conn: Connection,
    jitter: Mutex<Jitter>,
    stats: MediaStats,
    plc_run: AtomicU32,
    gain: AtomicU32,
    audible: AtomicBool,
    priority: AtomicBool,
    level: AtomicU32,
    rx: Mutex<Option<JoinHandle<()>>>,
}

struct VoiceEngine {
    /// Its speaker line on the page.
    line: u32,
    /// False once the call went ahead without a microphone.
    mic: AtomicBool,
    peers: Mutex<HashMap<[u8; 32], Arc<VoicePeer>>>,
    muted: AtomicBool,
    deafened: AtomicBool,
    mic_level: AtomicU32,
    seq: AtomicU32,
    started: Instant,
    duck: Mutex<f32>,
    priority_heard: Mutex<Option<Instant>>,
    gate: Mutex<SpeechGate>,
    /// Where peers are, when the call places them.
    scene: Mutex<Option<Arc<Scene>>>,
    room: Mutex<Room>,
    /// Links with a backlog building, fed only a probe, and when they were last judged.
    holds: Mutex<(LinkHolds, Instant)>,
}

static VOICE: Mutex<Vec<Arc<VoiceEngine>>> = Mutex::new(Vec::new());
/// Peer slots are the page's names for them, unique across every line.
static NEXT_SLOT: AtomicU32 = AtomicU32::new(1);

fn voices() -> Vec<Arc<VoiceEngine>> {
    VOICE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn voice(line: u32) -> Option<Arc<VoiceEngine>> {
    voices().into_iter().find(|v| v.line == line)
}

impl VoiceEngine {
    /// One encoded microphone frame to every peer; muted, deafened, not speaking or empty goes
    /// as a muted frame, which keeps each peer's liveness count moving. The page meters each
    /// frame as it hands it to the encoder, so the level read here is this frame's or just after.
    fn send(&self, packet: &[u8], ok: bool) {
        let seq = self.seq.fetch_add(1, Ordering::Relaxed) as u16;
        let ts = self.started.elapsed().as_millis() as u32;
        let speaking = self.gate.lock().unwrap_or_else(|e| e.into_inner()).open(f32::from_bits(self.mic_level.load(Ordering::Relaxed)));
        let quiet = !ok || !speaking || self.muted.load(Ordering::Relaxed) || self.deafened.load(Ordering::Relaxed);
        let datagram = pack_voice(seq, ts, (!quiet).then_some(packet));
        let empty = pack_voice(seq, ts, None);
        let scene = self.scene();
        let peers: Vec<Arc<VoicePeer>> = self.peers.lock().unwrap_or_else(|e| e.into_inner()).values().cloned().collect();
        let mut holds = self.holds.lock().unwrap_or_else(|e| e.into_inner());
        if holds.1.elapsed() >= Duration::from_secs(1) {
            holds.1 = Instant::now();
            // A browser has no UDP: every path it holds is a relay.
            let samples: Vec<(u64, u32, bool)> = peers.iter().map(|p| (p.conn.stable_id() as u64, selected_rtt(&p.conn), true)).collect();
            holds.0.observe(&samples);
        }
        let probe = (seq % HOLD_PROBE_EVERY == 0).then(|| empty.clone());
        for peer in peers {
            let conn = &peer.conn;
            // Out of earshot is a pause of their own: nothing of our voice leaves for them.
            let (inside, due) = {
                let mut ear = peer.ear.lock().unwrap_or_else(|e| e.into_inner());
                (ear.listens(scene.as_deref(), &peer.endpoint), ear.due(quiet))
            };
            if !holds.0.held(conn.stable_id() as u64) {
                if due || !peer.stats.peer_sparse.load(Ordering::Relaxed) {
                    let _ = conn.send_datagram(if inside { datagram.clone() } else { empty.clone() });
                }
            } else if let Some(p) = &probe {
                let _ = conn.send_datagram(p.clone());
            }
        }
    }

    fn scene(&self) -> Option<Arc<Scene>> {
        self.scene.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn peer_by_slot(&self, slot: u32) -> Option<Arc<VoicePeer>> {
        self.peers.lock().unwrap_or_else(|e| e.into_inner()).values().find(|p| p.slot == slot).cloned()
    }
}

struct WebVoice(Arc<VoiceEngine>);

impl WebVoice {
    async fn start() -> Result<Box<dyn VoiceMedia>, String> {
        static NEXT_LINE: AtomicU32 = AtomicU32::new(DM_LINE + 1);
        let v = Arc::new(VoiceEngine {
            line: NEXT_LINE.fetch_add(1, Ordering::Relaxed),
            mic: AtomicBool::new(true),
            peers: Mutex::new(HashMap::new()),
            muted: AtomicBool::new(false),
            deafened: AtomicBool::new(false),
            mic_level: AtomicU32::new(0),
            seq: AtomicU32::new(0),
            started: Instant::now(),
            duck: Mutex::new(1.0),
            priority_heard: Mutex::new(None),
            gate: Mutex::new(SpeechGate::default()),
            scene: Mutex::new(None),
            room: Mutex::default(),
            holds: Mutex::new((LinkHolds::default(), Instant::now())),
        });
        let rx = awaiting(v.line);
        VOICE.lock().unwrap_or_else(|e| e.into_inner()).push(Arc::clone(&v));
        tell("start", json!({ "line": v.line, "kbps": VOICE_KBPS, "fec": 10, "volume": 1.0, "settings": settings::load(), "voice": true }));
        let failure = match vector_core::rt::time::timeout(AUDIO_START_TIMEOUT, rx).await {
            Ok(Ok(Ok(()))) => None,
            Ok(Ok(Err(e))) => Some(e),
            _ => Some("The microphone did not start".to_string()),
        };
        if let Some(e) = failure {
            release_voice(&v);
            return Err(e);
        }
        Ok(Box::new(WebVoice(v)))
    }
}

/// Takes the voice engine down, if it is still the live one, and tells the page.
fn release_voice(v: &Arc<VoiceEngine>) {
    let mut all = VOICE.lock().unwrap_or_else(|e| e.into_inner());
    let before = all.len();
    all.retain(|e| !Arc::ptr_eq(e, v));
    if all.len() < before {
        drop(all);
        tell("stop", json!({ "line": v.line }));
    }
}

impl VoiceMedia for WebVoice {
    fn add_peer(&self, endpoint: [u8; 32], conn: Connection) {
        let peer = Arc::new(VoicePeer {
            slot: NEXT_SLOT.fetch_add(1, Ordering::Relaxed),
            endpoint,
            ear: Mutex::default(),
            placed: Mutex::new(None),
            ringing: AtomicBool::new(false),
            conn: conn.clone(),
            jitter: Mutex::new(Jitter::default()),
            stats: MediaStats::default(),
            plc_run: AtomicU32::new(0),
            gain: AtomicU32::new(1f32.to_bits()),
            audible: AtomicBool::new(true),
            priority: AtomicBool::new(false),
            level: AtomicU32::new(0),
            rx: Mutex::new(None),
        });
        let reader = Arc::clone(&peer);
        let rx = vector_core::db::spawn_bound(async move {
            while let Ok(datagram) = reader.conn.read_datagram().await {
                let Some(frame) = unpack(&datagram) else { continue };
                if frame.flags & FLAG_SHARE != 0 {
                    continue;
                }
                reader.stats.received.fetch_add(1, Ordering::Relaxed);
                if frame.flags & FLAG_SPARSE_OK != 0 {
                    reader.stats.peer_sparse.store(true, Ordering::Relaxed);
                }
                reader.jitter.lock().unwrap_or_else(|e| e.into_inner()).push(frame.seq, frame.ts_ms, frame.flags & FLAG_MUTED != 0, frame.payload, now_ms(), &reader.stats);
            }
        });
        *peer.rx.lock().unwrap_or_else(|e| e.into_inner()) = Some(rx);
        let old = self.0.peers.lock().unwrap_or_else(|e| e.into_inner()).insert(endpoint, peer);
        if let Some(old) = old {
            drop_peer(&old);
        }
    }

    fn remove_peer(&self, endpoint: &[u8; 32]) {
        let gone = self.0.peers.lock().unwrap_or_else(|e| e.into_inner()).remove(endpoint);
        if let Some(p) = gone {
            drop_peer(&p);
        }
    }

    fn set_scene(&self, scene: Option<Arc<Scene>>) {
        *self.0.scene.lock().unwrap_or_else(|e| e.into_inner()) = scene;
    }

    fn set_muted(&self, on: bool) {
        self.0.muted.store(on, Ordering::Relaxed);
    }

    fn set_deafened(&self, on: bool) {
        self.0.deafened.store(on, Ordering::Relaxed);
    }

    fn has_mic(&self) -> bool {
        self.0.mic.load(Ordering::Relaxed)
    }

    fn set_audible(&self, endpoint: &[u8; 32], on: bool) {
        if let Some(p) = self.0.peers.lock().unwrap_or_else(|e| e.into_inner()).get(endpoint) {
            p.audible.store(on, Ordering::Relaxed);
        }
    }

    fn set_volume(&self, endpoint: &[u8; 32], gain: f32) {
        if let Some(p) = self.0.peers.lock().unwrap_or_else(|e| e.into_inner()).get(endpoint) {
            p.gain.store(gain.to_bits(), Ordering::Relaxed);
        }
    }

    fn set_priority(&self, endpoint: &[u8; 32], on: bool) {
        if let Some(p) = self.0.peers.lock().unwrap_or_else(|e| e.into_inner()).get(endpoint) {
            p.priority.store(on, Ordering::Relaxed);
        }
    }

    fn levels(&self) -> Vec<(Option<[u8; 32]>, f32)> {
        let mut out = vec![(None, f32::from_bits(self.0.mic_level.load(Ordering::Relaxed)))];
        out.extend(self.0.peers.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|(ep, p)| (Some(*ep), f32::from_bits(p.level.load(Ordering::Relaxed)))));
        out
    }

    fn stop(&self) {
        let peers: Vec<Arc<VoicePeer>> = self.0.peers.lock().unwrap_or_else(|e| e.into_inner()).drain().map(|(_, p)| p).collect();
        for p in peers {
            drop_peer(&p);
        }
        release_voice(&self.0);
    }

    fn chime(&self, cue: Chime) {
        let cue = match cue {
            Chime::Joined => "joined",
            Chime::Left => "left",
            Chime::PeerJoined => "peer_joined",
            Chime::PeerLeft => "peer_left",
            Chime::Muted => "muted",
            Chime::Unmuted => "unmuted",
        };
        tell("chime", json!({ "cue": cue }));
    }
}

fn drop_peer(p: &VoicePeer) {
    if let Some(rx) = p.rx.lock().unwrap_or_else(|e| e.into_inner()).take() {
        rx.abort();
    }
    tell("voice-peer-gone", json!({ "slot": p.slot }));
}

impl Drop for WebVoice {
    fn drop(&mut self) {
        VoiceMedia::stop(self);
    }
}

/// The page could not open a microphone: the voice call plays, and sends nothing.
#[wasm_bindgen]
pub fn voice_set_mic(on: bool) {
    for v in voices() {
        v.mic.store(on, Ordering::Relaxed);
    }
}

/// A peer's decoded loudness, 0 to 1, from the worker's decoder for `slot`.
#[wasm_bindgen]
pub fn voice_audio_level(slot: u32, level: f32) {
    if let Some(p) = voices().iter().find_map(|v| v.peer_by_slot(slot)) {
        p.level.store(level.to_bits(), Ordering::Relaxed);
    }
}

/// The speaker wants its next 20 ms of a voice call: every peer's next frame and the gain to mix
/// it at. `{ e: [{ s, k, d, run, g }], quiet, scene }`, with `k` as in `call_audio_pull`, and 4 a
/// frame of silence for a voice still echoing; `quiet` is a frame of silence (deafened, or nobody
/// audible). No entries and not quiet: nothing yet. With `scene`, the decoded frames go back
/// through `voice_audio_place`.
#[wasm_bindgen]
pub fn voice_audio_pull(line: u32, _ahead_ms: u32) -> JsValue {
    let Some(v) = voice(line) else { return JsValue::NULL };
    let peers: Vec<Arc<VoicePeer>> = v.peers.lock().unwrap_or_else(|e| e.into_inner()).values().cloned().collect();
    // Every peer's next frame first: whether a priority speaker is talking is judged only on one
    // heard now, so one whose packets stopped can't hold the room down.
    let popped: Vec<(Arc<VoicePeer>, Pop, u32)> = peers
        .into_iter()
        .map(|p| {
            let run = p.plc_run.load(Ordering::Relaxed);
            let next = p.jitter.lock().unwrap_or_else(|e| e.into_inner()).pop(run, now_ms(), &p.stats);
            (p, next, run)
        })
        .collect();
    let talking = popped.iter().any(|(p, next, _)| {
        matches!(next, Pop::Frame(_)) && p.audible.load(Ordering::Relaxed) && p.priority.load(Ordering::Relaxed) && f32::from_bits(p.level.load(Ordering::Relaxed)) > PRIORITY_TALKING
    });
    let duck = {
        let mut duck = v.duck.lock().unwrap_or_else(|e| e.into_inner());
        let mut heard = v.priority_heard.lock().unwrap_or_else(|e| e.into_inner());
        if talking {
            *heard = Some(Instant::now());
        }
        let target = if heard.is_some_and(|t| t.elapsed() < DUCK_HOLD) { DUCK_GAIN } else { 1.0 };
        *duck += (target - *duck) * if target < *duck { DUCK_ATTACK } else { DUCK_RELEASE };
        *duck
    };
    let deafened = v.deafened.load(Ordering::Relaxed);
    let placing = v.scene().is_some();
    let mut any = placing && v.room.lock().unwrap_or_else(|e| e.into_inner()).ringing();
    let entries = js_sys::Array::new();
    for (p, next, run) in popped {
        let entry = js_sys::Object::new();
        let set = |k: &str, val: &JsValue| {
            let _ = js_sys::Reflect::set(&entry, &JsValue::from_str(k), val);
        };
        let kind = match next {
            Pop::Frame(d) => {
                p.plc_run.store(0, Ordering::Relaxed);
                set("d", &js_sys::Uint8Array::from(d.as_slice()).into());
                1
            }
            Pop::Muted => {
                p.plc_run.store(0, Ordering::Relaxed);
                p.level.store(0f32.to_bits(), Ordering::Relaxed);
                any = true;
                if !placing || !p.ringing.load(Ordering::Relaxed) {
                    continue;
                }
                4
            }
            Pop::Fec(_) | Pop::Conceal => {
                p.plc_run.store((run + 1).min(MAX_PLC_RUN), Ordering::Relaxed);
                if run + 1 > 1 {
                    p.level.store(0f32.to_bits(), Ordering::Relaxed);
                }
                set("run", &JsValue::from(run + 1));
                3
            }
            Pop::Wait => {
                p.level.store(0f32.to_bits(), Ordering::Relaxed);
                // Echoes go on through their pauses.
                if !placing || !p.ringing.load(Ordering::Relaxed) {
                    continue;
                }
                4
            }
        };
        any = true;
        // Deafened, or a peer who may not speak: drained, never played.
        if deafened || !p.audible.load(Ordering::Relaxed) {
            continue;
        }
        let gain = f32::from_bits(p.gain.load(Ordering::Relaxed)) * if p.priority.load(Ordering::Relaxed) { 1.0 } else { duck };
        set("s", &JsValue::from(p.slot));
        set("k", &JsValue::from(kind));
        set("g", &JsValue::from(gain));
        entries.push(&entry);
    }
    let out = js_sys::Object::new();
    // A frame taken but nothing to play (everyone muted, or deafened) is silence, not "nothing yet":
    // the speaker would otherwise run dry and widen its margin.
    let quiet = deafened || (any && entries.length() == 0);
    let _ = js_sys::Reflect::set(&out, &JsValue::from_str("e"), &entries);
    let _ = js_sys::Reflect::set(&out, &JsValue::from_str("quiet"), &JsValue::from(quiet));
    let _ = js_sys::Reflect::set(&out, &JsValue::from_str("scene"), &JsValue::from(placing));
    out.into()
}

/// Mixes a placed frame's voices into `mix` as the call's scene has them, then the room. `pcm`
/// is one stereo frame per entry of `slots`, in order. Called once per frame, in play order.
#[wasm_bindgen]
pub fn voice_audio_place(line: u32, mut mix: Vec<f32>, slots: Vec<u32>, gains: Vec<f32>, pcm: Vec<f32>) -> Vec<f32> {
    const OUT: usize = vector_core::calls::FRAME * 2;
    let Some(v) = voice(line) else { return mix };
    if mix.len() != OUT || pcm.len() != slots.len() * OUT || gains.len() != slots.len() {
        return mix;
    }
    let scene = v.scene();
    let mut sum = [0i32; OUT];
    for (s, m) in sum.iter_mut().zip(&mix) {
        *s = (m * 32768.0) as i32;
    }
    let mut echo = [0f32; OUT / 2];
    let mut voice_pcm = [0i16; OUT];
    for ((slot, gain), frame) in slots.iter().zip(&gains).zip(pcm.chunks_exact(OUT)) {
        let Some(p) = v.peer_by_slot(*slot) else { continue };
        for (i, f) in voice_pcm.iter_mut().zip(frame) {
            *i = (f * 32768.0) as i16;
        }
        let cue = scene.as_ref().map_or(Cue::FLAT, |s| s.cue(&p.endpoint));
        let mut placed = p.placed.lock().unwrap_or_else(|e| e.into_inner());
        Renderer::mix_voice(&mut placed, &voice_pcm, cue, *gain, &mut sum, &mut echo);
        p.ringing.store(placed.as_ref().is_some_and(|r| r.ringing()), Ordering::Relaxed);
    }
    let walls = scene.as_ref().map_or_else(|| Reverb { mix: 0.0, ..Reverb::default() }, |s| s.room);
    v.room.lock().unwrap_or_else(|e| e.into_inner()).mix(&echo, walls, &mut sum);
    let deafened = v.deafened.load(Ordering::Relaxed);
    for (m, s) in mix.iter_mut().zip(sum) {
        *m = if deafened { 0.0 } else { s as f32 / 32768.0 };
    }
    mix
}

// --- The video link ----------------------------------------------------------------
//
// The page's video worker captures, encodes, decodes and paints, as on desktop; its
// link is a MessagePort to this worker instead of a loopback socket.

/// Frames queued toward the page before the track's own wait gives up on them.
const TO_WEB_DEPTH: usize = 8;
/// Frames queued from the page; a port cannot stall its sender, so this is roomier.
const FROM_WEB_DEPTH: usize = 32;

/// Where a new link goes: the video track of the call in progress, if any.
static TAKER: Mutex<Option<mpsc::Sender<LinkConn>>> = Mutex::new(None);
/// The open link's id and its inbound half; dropping it closes the link.
static LINK: Mutex<Option<(u32, mpsc::Sender<bytes::Bytes>)>> = Mutex::new(None);
static NEXT_LINK: AtomicU32 = AtomicU32::new(0);

/// Hands an in-process link to the running track (the GPUI client's); false when no call wants one.
#[allow(dead_code)]
pub fn connect_link(conn: LinkConn) -> bool {
    let taker = TAKER.lock().unwrap_or_else(|e| e.into_inner()).clone();
    taker.is_some_and(|t| t.try_send(conn).is_ok())
}

/// The page opened a link; 0 when no call is taking one. A new link replaces the old.
#[wasm_bindgen]
pub fn call_link_open() -> u32 {
    let Some(taker) = TAKER.lock().unwrap_or_else(|e| e.into_inner()).clone() else { return 0 };
    let (to_web, mut to_page) = mpsc::channel::<bytes::Bytes>(TO_WEB_DEPTH);
    let (from_page, from_web) = mpsc::channel::<bytes::Bytes>(FROM_WEB_DEPTH);
    let id = NEXT_LINK.fetch_add(1, Ordering::Relaxed) + 1;
    *LINK.lock().unwrap_or_else(|e| e.into_inner()) = Some((id, from_page));
    if taker.try_send(LinkConn { to_web, from_web }).is_err() {
        LINK.lock().unwrap_or_else(|e| e.into_inner()).take();
        return 0;
    }
    vector_core::db::spawn_bound(async move {
        while let Some(frame) = to_page.recv().await {
            tell_bytes("link-frame", json!({ "id": id }), &frame);
        }
        tell("link-close", json!({ "id": id }));
    });
    id
}

/// One message from the page's end of link `id`.
#[wasm_bindgen]
pub fn call_link_send(id: u32, bytes: &[u8]) {
    let link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((open, tx)) = link.as_ref() {
        if *open == id && tx.try_send(bytes::Bytes::copy_from_slice(bytes)).is_err() {
            vector_core::log_warn!("[CALLS] video link full, a message from the page was dropped");
        }
    }
}

/// The page closed link `id`.
#[wasm_bindgen]
pub fn call_link_close(id: u32) {
    let mut link = LINK.lock().unwrap_or_else(|e| e.into_inner());
    if link.as_ref().is_some_and(|(open, _)| *open == id) {
        link.take();
    }
}

// --- Commands ---------------------------------------------------------------------

/// The selected path's round trip, in ms; 0 while there is none.
fn selected_rtt(conn: &Connection) -> u32 {
    let paths = conn.paths();
    paths.iter().find(|p| p.is_selected()).or_else(|| paths.iter().next()).map_or(0, |p| p.rtt().as_millis() as u32)
}
